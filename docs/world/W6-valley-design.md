# W6: Monastery Valley as a place to play

> **Carried into the repository on 2026-12-27 as it stood on 2026-12-24**, with the paths of
> the machine it was written on taken out (`docs/world/README.md`). It is the design study
> the valley was built from and **a proposal of its day, not the contract**: `docs/WORLD.md`
> 16 and `docs/START.md` are, and they win. It is here because the switch-over's files
> (`docs/world/switch-over/READY.md`, `NOTES.md`, `valley-part.toml`) name its sections,
> above all its checklist, 8.2. What is known to have been decided otherwise since, from
> those files:
>
> - **D5** (the camps and the Captain made for one newcomer alone) was decided against on
>   2026-12-27: the valley's three fights are a commander's with a lent squad, lent to a
>   bound character only. The stages' tasks, lessons and words of 4.1 are superseded by
>   `valley-part.toml`; 4.8's measure was not run as written.
> - **The Captain's row** (4.3) is on `main` with 1000 health, might 1.5, stagger 400 and
>   the frame `striker`, not the 500 / 1.0 / 250 and `colossus` proposed here.
> - **Words**: `journey.part_valley` is "Monastery Valley" (4.1 has "The valley");
>   `use.door_town` is to be "Back to the valley" (1.3 has "Return to the valley").
> - **The Rite's trial** (1.3: `map = "dungeon"` kept) moves to `map = "town"` with the
>   stage's zone (`READY.md` row 2).
> - **D1 to D4, D6, D8 and D9** were taken as recommended and **E3 to E9** built
>   (`docs/WORLD.md` 16). The built land has thirteen rest places, not eleven, and two more
>   signposts (S12, S13): the audit `docs/world/audit/VALLEY-2026-12-27.md` has the land
>   as built, and the land's tables (`assets/land/valley/`) have every coordinate.
> - **Decided otherwise on 2026-12-30** (Josip's orders of that day; `docs/world/monastery/`,
>   `docs/START.md` 2 and 5, `docs/WORLD.md` 16): the start and the whole training ground move
>   into the monastery, so section 1's walk from the Gateway and its first frame are
>   superseded; the Green comes after the Rite; 0.2's "no giver" no longer holds (brother Toma
>   asks six questions that teach the kit, offered; still no count, no fetch and no log); and
>   the valley's floor and woods of sections 2 and 3 become a ground with hills and a forest
>   with clearings.
>
> Its sections 6 (sound) and 7 (the asks E1 to E20, A1 to A15) are the source of the keys
> other pages use (E5, E10, A12).

A proposal to Josip that amends the start-phase contract (`docs/START.md`). Team World, designer
seat (its brief is kept outside the repository). Written 2026-12-24 against `main` at
`01c8fb99`. Nothing in the repository was changed, built or run. Everything here was read from
the committed files, from W3's plan data (in the repository since: `assets/land/pair/world-plan.json`
and `world-curves.json`, `docs/WORLD.md` 12) and W4's look study, or computed from them with two
scripts of my own (`walk.py`: path lengths along W3's sampled curves; `figure.py`: a picture
of this design drawn over W3's data: the journey 1 to 5, the valley's stages A to C, the eleven
rest places, the two gates, the additions of D2). The scripts, that picture and two pictures of
the owner's map as its page draws it are kept outside the repository.

**Units and frames.** Positions are W3's plan metres (origin at the Great Square, x east, y north)
unless marked *local*: local metres are east and north of the Gateway (2430, 2131), the frame the
map draws the heart in. 32 engine units are a metre. Times on foot are given at two speeds: 300
units a second (9.4 m/s: a Soldier, a caster at 10 Agility) and 270 (8.4 m/s: the Brute and the
Veteran, colossus bodies at 0.92 mobility, `gm-core/src/matrix.rs:373`). An infiltrator runs about
325.

**What binds this design** (the team's rules page, the brief): no levels, no experience, no trash mobs, only a
boss drops anything, scarce coin (docs/ECONOMY.md 12.1), no minimap, no quest log, no chore sinks,
combat numbers frozen, the journey's stages and numbers unchanged, today's Town working until the
switch-over. Where this page changes a written rule, it says so and puts the change to Josip
(section 9).

---

## 0. In short

### 0.1 What Josip must decide

Each with my recommendation; the design below is written for the recommendation and says what the
other answer would change.

| # | Decision | Recommended | Why, in one line | Section |
|---|---|---|---|---|
| D1 | Where the journey's last stage, the Rite, is pointed to | **The altar in the monastery's church** (his map's badge 5). The Dungeon's altar room stays a second altar, unpointed | The rite lands under the valley's landmark, which the newcomer has seen since its first frame; the Dungeon's room is kept for whoever binds at once | 1.1, 1.3 |
| D2 | Two small additions to his map | **A cart track from the Dungeon's door to the monastery's gate (about 700 m) and an east gate in the monastery's wall with a footbridge over the stream** | Without them the walk to the altar is 2.6 km instead of 1.15 km (7.5 instead of 4.9 minutes of running in the first thirty), and the first leg after the rite 3.3 km instead of 1.35 | 1.2, 4.1 |
| D3 | What opens the two ways out | **The Narrows at the Rite; the West Pass when the Captain at the Spring is dead** (and the character is bound) | The rite promises the Arena, whose door is in the City down the Narrows; the pass is the reward of the valley's own fights and the place the City's tower is first seen | 4.4 |
| D4 | Fights between players in the valley | **Today's rule is the default and is written down here. Recommended change: peace for the unbound** (before the Rite no player's blow hurts a character and its blows hurt no player) | Today any player can kill a newcomer at the Gateway; the first minute is the one the game cannot afford to lose | 5.5 |
| D5 | Who the valley's camps and boss are made for | **One bound newcomer alone, without a lent squad**; easier for two | Playable at any hour without new squad machinery on land; to be measured before anything ships | 4.2, 4.8 |
| D6 | Travel into a map behind a door | **On land, taken at its door** (the menu's card says where the door is) | Today the menu's Travel works from anywhere in a zone (`gm-server/src/zone/travel.rs`): the Dungeon Road, the whole walk, can be skipped with two clicks | 1.2, 9 |
| D7 | The Captain's coin | **The Warden's rule, whatever Josip decides for him** (ECONOMY.md 12.1: every kill, or once a character a day) | One rule for the two bosses of the start | 4.7 |
| D8 | The id the valley is served under at the switch-over | **Keep `town`** and rename what players read in the words table | Every file that names `town` stays as it is; a new id costs the lines listed in 8.2 | 8 |
| D9 | How the valley's stages sit in the data | **More `[[stage]]` rows in `journey.toml`, appended after the Rite, each with `part = "valley"`** | The hub, the tracker and the journey tab read stages already; "stage n of total" counts within a part | 4.1 |

### 0.2 The design in one page

- **The first thirty minutes keep their seven stages and their numbers**, re-placed on Josip's map:
  the Gateway (arrival, a blow on a dummy 40 m ahead), the Yard and its three rings (the Sparring
  Master), the Green (smith, market, signpost), the Dungeon Road north to the Old Quarry (1.09 km),
  the Dungeon behind its door (unchanged), then out and along the slope to the monastery's church
  for the Rite. From the Gateway, facing north, the first frame holds all of it: the Yard, the
  rings, the arch, the Green, the road running on north to the quarry 1.3 km away and, a third of
  the frame to the right, the monastery's tower 1.7 km up the slope. In `journey.toml` two
  `place` texts, the Rite's `zone` and the `hire` pointer's zone change; every key, task, lesson,
  trial, opening and reward stays byte for byte. Running in the journey: 2.75 km, 4.9 to 5.4 minutes, against 0.25 km in
  today's Town (section 1.2).
- **The way is found by the stream, the tower and the paths.** The stream runs the length of the
  valley from the Spring past the monastery and the mill to the Narrows; the monastery's tower is
  in sight from every point of the valley floor W3 tried; every path ends at the Green. Eleven
  signposts name what lies each way, the HUD shows their words within 20 m (it does today), and
  each named place says its name when one walks into it (new). Section 2.
- **People**: today's (three Sparring Masters, the partner, the smith, the sellers on the Green's
  eight market tiles) and four more, each named by trade and wearing a look of the cast: a
  Watchman at each watch post (the Ironclad's look), a Miller, a Farmer at the Upper Farm, a Porter
  at the monastery's gate. Each says one plain line about its place. Section 3.
- **After the rite, three stages**, each a place and a trial: **Orchard Wood** (a camp of a
  shield-bearer and two cutthroats in the wood past the orchard; 1 silver), **the Spring** (the
  Captain, the valley's one boss, at the stream's head; he drops iron, oak and a quartz, the parts
  of one standard piece, and 2 silver split; his fall opens the West Pass), **Ridge Wood** (a camp
  of a sentinel and two venomers on a rock shelf under the western ridge; 1 silver). Leaving the
  valley a character has about 4 silver more (9 in all, alone), the parts of a first piece of gear
  it chooses and forges on the Green for 5 silver, the West Pass, and the lessons of open ground.
  No count, no fetch, no giver, no log. Section 4.
- **Life and death**: a body gets up 3 s after it is released, as today, at the **nearest of eleven
  rest places** (campfires, shrines, the Green, the monastery's court, the two watch posts) to
  where it died; no camp is more than 320 m from one. A body that comes back from the Dungeon
  stands at the Dungeon's door. Nothing is paid for dying; the cost is the walk back and the fight
  that resets. Section 5.
- **Sound**: the air changes by place (the Green's murmur, the stream's banks, the woods, the
  gorge's falls, the church's stone quiet), which needs per-place air and four new loops, and does
  not fit today's 2 MiB of rendered sound without shorter or slower loops; the valley's piece plays
  on its land, its holy layer inside the monastery's walls, its danger layer while one's party is
  in a fight. Section 6.
- **Engine and art**: twenty one-line asks (section 7). **Switch-over**: a checklist of every file
  of HANDOVER.md 1.4 and the others that name the Town (section 8).

### 0.3 Facts the reading turned up that the brief or the docs had otherwise

- **Travel needs no door.** `FromClient::Travel` is honoured from anywhere in a zone
  (`gm-server/src/zone/travel.rs` 7 to 40), and the card opened from the menu preselects "the place
  of the journey's next stage" (CLIENT.md 4.7). In today's Town that saves 88 m; in the valley it
  would let a newcomer skip the Dungeon Road. Hence D6.
- **A death puts the body at a random spawn of its team** (`gm-core/src/sim/zone.rs`
  `free_spawn`, a random start index), 3 s later (`RESPAWN_MS`). And **a position is saved for one
  zone only** (HUB.md 3.2, `pos_zone`): a body that comes back from the Dungeon gets up at a random
  spawn of the Town today. On land both need a rule (5.1, E3 and E4).
- **No client draws the name of the `gm_area` a body is in.** The vocabulary says the corner's
  label is `place.<key>.name` (BUILDING.md, HANDOVER.md 1.3), but the client reads areas for their
  fog only; the banner names a zone newly come to (`notice.rs` `arrive`). On land the places need
  it (E6).
- **Signposts do speak**: the HUD draws each board's words as a tag within sight and 20 m
  (`gm-client/src/app/hud_view/world.rs` `mark_tags`), though the boards themselves are blank. Good
  enough for way-finding; a distance on the tag would help (E17).
- **Creature health in COMPANIONS.md is stale**: it gives the Warden 7,500, the content 1,500 at
  might 2.0 (`creatures.toml`). Players have 70 to 150 (50 + 4 CON). I sized everything on the
  content.
- **The map's journey badges are the journey**: 1 to 3 in the heart, 4 at the Dungeon's door, 5 at
  the church's altar, 6 at the two ways out (`world-plan.json` `valley.journey`). D1 follows it.
- **The Spring is drawn 57 m outside the mountain line** (W3 proposal 4); the Captain's post below
  it is inside. This design assumes W3's fix: the stream comes out of the face as a fall into a
  pool inside the line.

---

## 1. The first thirty minutes, re-placed

### 1.1 Stage by stage

The order, the stages, what each opens and pays are START.md 5 and `journey.toml`, unchanged. Only
where they happen changes.

**Beat 4, Arrival (stage `arrival`).**
- *Where*: eight first spawns (`gm_spawn first "1"`) just inside the Gateway, round local (0, 6),
  in the town's pattern (one on the axis, two at 2 m, two at 4 m and 1 m back, two at 1.25 m and
  1.75 m forward, one at 1.75 m back), facing north (angle 90). The Gateway is the Yard's south
  gate, a 21 m opening between two posts (local −14 and 14, −2), where the road up from the
  Narrows ends.
- *What it sees* (W4 view V01): the Yard, 106 by 84 m behind a low wall a newcomer sees over;
  three straw dummies ahead on the left (local (−35, 26), (−23, 38), (−35, 50)); the long rack
  ahead on the right (local 26 to 44, 23 to 28) and the range's three targets beyond it; the gap
  in the north wall 86 m ahead and through it the three sand rings with their masters at ease; the
  arch at 138 m; the Green's well and roofs; the road running on north to the Old Quarry 1.3 km
  off, 7 degrees left of the axis, its crane on the rim; and a third of the frame to the right, on
  the slope 80 to 100 m above, the monastery and its tower, 1.7 km away. The whole journey is in
  the first view, as it was in the Town.
- *What leads on*: the objective ("Strike a training dummy.") and the waypoint on the middle dummy
  (goal `arrival` at local (−23, 34)). First dummy 40 m away: 4 to 5 s.
- *What the Town did that must not be lost*: the first view holds the line of the whole journey; a
  weapon in hand; the first blow inside the first minute (START.md 2.3); **no signpost in the first
  view** (BUILDING.md rejected one on the axis); nothing behind the newcomer invites it: in the Town
  the south gate was shut, here the road behind runs down 506 m to the Narrows' watch post, whose
  gate is shut until the Rite and whose Watchman says so.

**Beat 6, the Yard (stage `yard`).**
- *Where*: the Yard is the practice ground: its west part `gm_area yard practice "1"` (local
  −53..26, 0..84) and the range's lane on its east side `range`, practice too (local 26..53, 0..84;
  firing line at local y 36, targets 12, 24 and 36 m out as the map draws them, side by side so
  none hides the next). The two boxes touch and do not overlap, as the Town's two do. The three
  Sparring Masters stand in the rings north of the Yard's north wall, local (−28, 114), (0, 114),
  (28, 114), radius 9 m, encounters `yard`, `yard#2`, `yard#3`, facing south:
  **outside every practice box** (the Town's test, `a_post_of_a_trial_stands_outside_every_practice_box`,
  carried over). The partner (`spar`, proves nothing) inside the practice ground at local (−42, 62)
  facing east; the crouch course in the Yard's south-west corner (local −53..−33, 0..20).
- *What leads on*: after the first blow the objective turns to the master ("Beat the Sparring
  Master.") and the waypoint to the middle ring (goal `yard` at local (0, 107), at the edge of his
  220-unit sight). Dummies to ring: 71 m, 8 s.
- *What the Town did*: three masters so newcomers need not wait; the master on the axis, whose sight
  the way north crosses (a traveller who walks round the ring's sand, 9 m from him, is not pulled);
  the rack within a stall's reach of the `gm_rack`; the range's lanes side by side.

**Beat 7, the town (no stage: the smith, the market and the purse get a line each; the road is
signed).**
- *Where*: through the arch (local −10..10, 135..141) onto the Green (local −42..42, 150..246):
  the well in its middle (local (0, 194)), the signpost beside it (local (14, 200)), the smithy on
  the west side (its plot local −88..−50, 182..212, the map's; on it W4's open-fronted shed of 10 by
  7 m against the plot's east edge; the smith at its open front, local (−48, 197), facing east; the
  `gm_forge` at the hearth on its back wall, local (−56, 197), 8 m from him and so out of his
  reach, so that E by him is his shop and E at the hearth the forge, as in the Town), the market on
  the east side (local 50..92, 154..240: a `gm_stall_grid` of 2 by 4 tiles centred on local x 61
  and 79, y 168, 188, 208, 228, keepers facing west to the Green). Ring to well: 91 m, 10 s; the smithy and the market are 50 and
  60 m off it.
- *What leads on*: the stage now is the Gate, in the Dungeon: the objective says "In the Dungeon:
  ..." and the waypoint points `to:dungeon`, the Dungeon's door; the Green's signpost names the
  Dungeon Road north.
- *What the Town did*: the smith's shop and his forge apart; the market facing the way people come;
  the well as the middle; the spawns of the dead round it (here the Green is one of eleven rest
  places, section 5).

**Beat 8, the descent (stages `gate`, `hall`, `antechamber`; beat 9 `warden`).**
- *Where*: the Dungeon Road leaves the Green's north end (local (0, 247.5)) and runs 1,086 m north
  and then north-west, rising 46 m (204 to 250 m), to the Dungeon's door low in the Old Quarry's
  east face, (2257.5, 3450). A campfire with a signpost stands on it 768 m out, 318 m before the
  door. At the door: a portal of the Dungeon's own stone (`dng_block`, the Town's sign for its
  mouth), two braziers and two torches with their flames, the portcullis raised over a dark mouth,
  the `gm_travel` to `dungeon` (radius 96) and the goal `to:dungeon` at the path's end, 7 m before
  it.
- *What it sees on the road*: the pale road; the crane on the quarry's rim ahead the whole way; the
  monastery on the slope to the right the whole way (the place of the Rite, in sight while it walks
  to the fight that earns it); the campfire halfway; then the quarry's mouth, open to the south,
  its three benches, spoil heaps and cut blocks, and the door. Green to door: 1,086 m, 116 to 129 s.
- *The Dungeon is unchanged*: its five rooms, its lent squad at the threshold, its numbers, its
  altar room behind the Warden.
- *What the Town did*: the door is a prompt, nobody walks through a gate; the road is signed and
  torch-lit at its end.

**Beat 10, the Rite (stage `rite`).**
- *Where*: the altar (`gm_altar`, goal `rite`) at the east end of the monastery's church (W4 4.2:
  the church at true scale, nave and crossing and choir about 84 m, the altar on a dais of three
  steps, two to four candle flames; in the drawn block's terms near (3280, 3630)). The Dungeon's
  altar room is not pointed to and still works: START.md 3.2's two altars become the Dungeon's and
  the monastery's (D1).
- *How it gets there*: from the Warden's fall the tracker says "In Monastery Valley: Go to the
  monastery's altar and begin the Rite." and points to the Dungeon's way out (the threshold's goal
  `to:town`), 128 m back up the rooms; a body that leaves the Dungeon stands at its door in the
  quarry (5.1, E4). From the door the proposed cart track (D2) runs about 700 m east along the slope,
  rising 31 m, to the monastery's gate; the Porter stands inside it; the outer court leads 375 m up
  to the church's west door (W4's view V09), the nave 80 m to the altar (V10). Door to altar: 1.15 km,
  123 to 137 s.
- *What it sees*: climbing out of the quarry onto its rim, the monastery due east at its own height
  (the gate at 281 m, the rim at 249 to 288 m) and its tower; the track along the slope with the
  whole valley below to the right; the precinct's wall and gate; the church's west front; inside,
  the nave's own dim air (W4 5.3: a place fog of 0.00015) and the candles at the far end. The
  music's holy layer rises inside the walls (section 6).
- *What the Town did*: its altar stood under its tallest thing (the Bell Tower); this one stands
  under the valley's.

### 1.2 The walk

Lengths along W3's curves (`walk.py`) and the heart's true-size plan; the off-path legs are straight
lines through open ground.

| Leg | From, to | Metres | s at 300 u/s | s at 270 u/s |
|---|---|---|---|---|
| 1 | first spawn, the nearest dummy | 40 | 4 | 5 |
| 2 | the dummies, the middle ring's edge | 71 | 8 | 8 |
| 3 | the ring, the well | 91 | 10 | 11 |
| 4 | the well, the Green's north end | 53 | 6 | 6 |
| 5 | the Green's north end, the Dungeon's door (the Dungeon Road) | 1,086 | 116 | 129 |
| 6 | inside the Dungeon: the entry to the Warden, and back to the threshold | 256 | 27 | 30 |
| 7 | the door, the monastery's gate (the cart track, D2) | 700 | 75 | 83 |
| 8 | the gate, the altar (the court, the nave) | 455 | 49 | 54 |
| | **The journey's running, with the track** | **2,752** | **294 (4.9 min)** | **326 (5.4 min)** |
| 7' | without the track: back down the Dungeon Road and up the abbey path | 2,148 | 229 | 255 |
| | **The journey's running, without the track** | **4,200** | **448 (7.5 min)** | **498 (8.3 min)** |
| | for comparison: the rite in the Dungeon's altar room (not D1) | 1,504 | 160 | 178 |
| | for comparison: today's Town (gateway to the Dungeon Gate 88 m, the Dungeon, the altar room) | 251 | 27 | 30 |

Detours the newcomer is invited to take (the rack, the range, the smithy, the market) add 150 to 300
m. **The check**: the thirty minutes were the creation (1 to 2 min), the Yard (1 to 5 min), the
Green (1 to 3 min), the Dungeon (4 to 10 min for a person; bots fell the Warden 246 to 276 s after
the door, ECONOMY.md 12.1) and the Rite's card (1 min). The valley adds 4.4 minutes of running with
the track and 7 without, every leg past something to look at (the Yard's things, the Green's people,
the campfire and its signpost, the crane ahead, the quarry, the monastery ahead). With the track
the first thirty minutes stay thirty; without it about a quarter of them is running, which is why
D2 is asked. If the menu's Travel stays usable from anywhere (D6 refused), legs 5 and 7 can be
skipped by whoever opens the menu; nothing else here changes.

The journey gate's limit for a try in the Town (`budgets.toml` `town_limit_s = 300`) holds the walk
to the door (the bots beat the master 5 to 16 s after arriving, then 1.34 km: about 160 s); it must
be measured again with the walk to the altar (8.4).

### 1.3 What changes in the data

**`assets/content/journey.toml`**

| Row | Changes | Stays byte for byte |
|---|---|---|
| `[start]` | nothing | all |
| `arrival` | `place = "Town, the Yard's gateway"` → `"Monastery Valley, the Gateway"`; `zone` only if the id is not kept (D8) | key, name, task, lesson, trial |
| `yard` | `place = "Town, the training ground"` → `"Monastery Valley, the Training Yard"`; `zone` as above | key, name, task, lesson, trial, opens, reward |
| `gate`, `hall`, `antechamber`, `warden` | nothing | all |
| `rite` | `zone = "dungeon"` → `"town"` (the valley's zone, D8), so that the tracker leads out of the Dungeon to the church; `place = "An altar"` stays true | key, name, place, task, lesson, trial, opens |
| `[[after]]` | `smith`: zone stays `town` (the valley's); `hire`: the City's zone once it exists (the Tavern stands there) | `arena` |
| new | three `[[stage]]` rows with `part = "valley"`, appended after `rite` (4.1) | |

The header comment gains a paragraph on the valley's part. One rule of the client must hold for the
Rite's pointer: **a goal of a stage's own key counts only in that stage's zone** (`goal_of` in
`gm-client/src/app/hud_view/facts.rs` today takes the key in whatever map the body is in, so in the
Dungeon it would find the altar room's goal `rite`). The other way is to rename the Dungeon's goal
`rite` to `altar` and rebuild the Dungeon; the client rule leaves the Dungeon's map byte for byte.

**`assets/content/trials.toml`**: the five journey trials, the four role trials and the two acts
stay byte for byte, except `map = "town"` of `yard` and `arrival` if the land's map name is not
`town` (a trial's `map` is compared with the zone's map name, `gm-hub/src/hub/zones.rs` 61). The
act `rite` keeps `map = "dungeon"` until the rite's package (J5) says how one act is written for two
altars in two maps. Three trials are added (4.1).

**`assets/words/en.toml`** (WORDS.md): `place.town` names the valley if the id is kept ("Monastery
Valley", "Monastery Valley", "A closed valley with a monastery. You arrive here, train and set
out."); the re-sited rows keep their keys and change their lines where they name the Square
(`place.well`: "The middle of the Green."; `place.dungeon_road`: "The road from the Green to the
Dungeon's door in the Old Quarry."; `place.yard_ring`: "Three rings of sand north of the Yard, a
Sparring Master in each."); `stage.rite.do` becomes "Go to the monastery's altar and begin the Rite."
(47 characters); `journey.route_town_to_dungeon` "Take the Dungeon Road north from the Green.";
`journey.route_dungeon_to_town` "The way out is by the campfire at the entry."; `use.door_town` "Return
to the valley". The new rows are in sections 2 to 4. `place.square`, `place.tavern`,
`place.arena_road` and `place.arena_gate` go to the City with the Town's other parts (W3's D3).

---

## 2. Places and the way

### 2.1 The valley's spine and its marks

There is no minimap and no quest log, ever. A traveller in this valley has five things to steer by,
all of them in the land:

1. **The stream.** It runs the valley's length: out of the mountain at the Spring (340 m), steeply
   past the monastery's east wall, gently past the mill and the heart's east side, into the
   Narrows' gorge (175 m at its top). *Up the stream* is the monastery and the Spring; *down the
   stream* is the mill, the heart and the Narrows. It is heard on its banks (section 6) and crossed
   at the mill's bridge (and at the proposed footbridge by the monastery, D2).
2. **The monastery's tower** (W4: 42 m; W3's name for it, Monastery Tower): in sight from the
   Gateway, the Yard, the Green, the bridge, the mill, the Lower Farm, the orchard and the top of
   the Narrows (W3 elevation 6), hidden only down in the quarry. It is north-east of the heart and
   80 to 100 m above it.
3. **The quarry's crane** (W4 4.3, a recipe), on the Old Quarry's rim 1.3 km north-north-west of the
   Gateway: the mark of the Dungeon Road, which runs at it.
4. **The mountains**: the ring is everywhere and has two gaps, the West Pass (a 252 m gap in the
   western ridge, its watch post on the road) and the Narrows (the stream's gorge in the south).
5. **The paths**: every road and path of the valley ends at the Green or the Gateway (the West Pass
   road at the Green's west side, the bridge path at its east side, the Dungeon Road and the abbey
   path at its north end, the Narrows road at the Gateway). **The way back from anywhere is: find a
   path and follow it downhill.**

### 2.2 The named places

Each is a `gm_area` (a box: name in the corner, said once on coming in, E6) with a words row `place.<key>`
(name at most 20 characters, `the` for a sentence, a line of at most 80). Areas do not overlap where
a label matters (the first box that holds the eye wins, as for fog).

| Key | Name | In a sentence | Line | Where (box or middle) | New or re-sited |
|---|---|---|---|---|---|
| `town` | Monastery Valley | Monastery Valley | A closed valley with a monastery. You arrive here, train and set out. | the zone (D8) | renamed |
| `gateway` | Gateway | the Gateway | Where new arrivals come in. | local −14..14, −16..0, outside the gate | re-sited, line kept |
| `yard` | Training Yard | the Yard | Dummies, a weapon rack, a range and the Sparring Master. Try anything here. | local −53..26, 0..84, practice | re-sited |
| `range` | Range | the Range | Targets at a distance, for arrows, bolts and shot. | local 26..53, 0..84, practice | re-sited |
| `yard_ring` | Sparring Ring | the Ring | Three rings of sand north of the Yard, a Sparring Master in each. | local −40..40, 100..130 | re-sited, new line |
| `green` | The Green | the Green | The middle of the valley's houses: the well, the smithy and the market. | local −42..42, 150..246 | new |
| `smithy` | Smithy | the Smithy | The smith sells parts and forges them. | local −88..−50, 182..212 | re-sited |
| `market` | Market | the Market | Stalls for weapons, armour and supplies. Players sell here too. | local 50..92, 154..240 | re-sited (8 tiles, not 30) |
| `dungeon_road` | Dungeon Road | the Dungeon Road | The road from the Green to the Dungeon's door in the Old Quarry. | (no box: a road is no box; a sign names it) | re-sited, new line |
| `old_quarry` | Old Quarry | the Old Quarry | A stone pit under the western ridge. The Dungeon's door is in its face. | the drawn pit, (1875..2340, 3360..3780) | new |
| `monastery` | Monastery | the Monastery | Walled, on the slope above the valley. Its church holds an altar. | the precinct, (2850..3345, 3330..3795) | new |
| `church` | Church | the church | The Rite is performed at its altar. | the church's own box (W4's plan), its fog | new |
| `cloister` | Cloister | the cloister | Covered walks round a garden court. | W4's plan | new |
| `mill` | Mill | the mill | A water mill on the stream, by the bridge to the farms. | (2905..3010, 2600..2700) | new |
| `upper_farm` | Upper Farm | the Upper Farm | A farm under the eastern slope, beside the orchard. | (3715..3820, 2700..2775) | new |
| `lower_farm` | Lower Farm | the Lower Farm | A farm by the small fields south of the mill. | (3200..3310, 2110..2170) | new |
| `terraces` | Terraces | the terraces | Fields cut into the eastern slope in steps. | (3345..3990, 2805..3315) | new |
| `orchard` | Orchard | the orchard | Rows of fruit trees between the farms. | (3375..3840, 2280..2700) | new |
| `orchard_wood` | Orchard Wood | Orchard Wood | The wood past the orchard. An armed camp stands in it. | (3880..4060, 2420..2620) | new |
| `ridge_wood` | Ridge Wood | Ridge Wood | The wood under the western ridge. An armed camp stands in it. | (1880..2060, 1980..2160) | new |
| `spring` | Spring | the Spring | Where the stream comes out of the mountain. The Captain holds it. | (3640..3800, 3930..4110) | new |
| `west_pass` | West Pass | the West Pass | The way over the western ridge to Quarry Hills. | (1560..1800, 2900..3060) | new |
| `narrows` | The Narrows | the Narrows | The stream's gorge down to Lake Country. | the gorge's valley half, its fog (W4: 0.00005) | new |
| `well`, `arrival`, `rack`, `shrine` | Well, Training Dummies, Weapon Rack, Shrine | | lines kept (the well's: "The middle of the Green.") | goals, not areas | re-sited |

The neighbours' rows (`quarry_hills`, `lake_country`, the City's, W3's D3) are needed for the
signposts at the two watch posts.

### 2.3 The signposts

A signpost is a `gm_sign` an arm at one post (`text` = a place's words key, `angle` the way the arm
points), drawn as a `sign_post` with a `sign_arm` each; its words are a HUD tag within sight and 20
m. None stands in the first view (1.1).

| Post | Where | Arms (the place each names, the way it points) |
|---|---|---|
| S1 | the Green, beside the well (local (14, 200), the map's) | Dungeon Road (north), Monastery (north-east, the abbey path), Mill (east, the bridge path), West Pass (west, the pass road), The Narrows (south, through the arch and the Yard) |
| S2 | outside the Gateway, to the side (local (20, −10)), for whoever comes up from the Narrows | Training Yard (north), Ridge Wood (west), The Narrows (south) |
| S3 | the Dungeon Road's campfire (2362.5, 3142.5) | Old Quarry (north), The Green (south) |
| S4 | the Dungeon's door, at the foot of the cart track (2275, 3435) | Monastery (east, the track), The Green (south, the road) |
| S5 | the abbey path's shrine (2790, 2982) | Monastery (north), The Green (south) |
| S6 | outside the monastery's gate (2910, 3315) | Old Quarry (west, the track), The Green (south, the abbey path) |
| S7 | inside the precinct, in the outer court (2950, 3400) | Church (north-east), Spring (north-east, by the east gate) |
| S8 | the bridge's east end (3010, 2678) | The Green (west), Upper Farm (east), Lower Farm (south), Orchard (east) |
| S9 | the Upper Farm's gate, at the upper path's end (3720, 2730) | Orchard Wood (south-east), Terraces (north), The Green (west) |
| S10 | the West Pass watch post, on the road (1765, 2930) | West Pass and Quarry Hills (west), The Green (south-east) |
| S11 | the Narrows watch post, on the road (2640, 1680) | The Narrows and Lake Country (south), Gateway (north) |

### 2.4 The goals

`gm_goal`s, which the HUD's tracker and waypoint read (START.md 5): the stage keys, `to:<zone>`, and
places of interest the bots and tests find things by.

| Key | Where | For |
|---|---|---|
| `arrival` | local (−23, 34), before the middle dummy | stage |
| `yard` | local (0, 107), the middle ring's edge | stage |
| `to:dungeon` | (2257.5, 3442.5), the Dungeon Road's end before the door | the Dungeon's stages |
| `rite` | the church's altar | stage (D1) |
| `orchard` | (3940, 2545), Orchard Wood's edge on the farm's side | valley stage |
| `spring` | (3690, 3955), the hollow's mouth | valley stage |
| `ridge` | (2000, 2080), Ridge Wood's edge on the Gateway's side | valley stage |
| `rack`, `range`, `well`, `smith`, `market` | local (35, 30), (38, 34), (0, 190), (−45, 197), (55, 198) | places of interest, as in the Town |
| `monastery`, `mill`, `west_pass`, `narrows` | the monastery's gate, the mill's door, the two watch posts | places of interest |
| `to:quarry_hills`, `to:lake_country` | the far sides of the two watch posts' gates | ways out (names follow the land's zones) |

### 2.5 How a traveller finds each place

- **The monastery**: look for the tower; it is north-east of the heart, up the slope. From the
  Green the abbey path (1,062 m, the shrine and S5 on it) runs straight at it; from the quarry the
  track runs east to it (S4).
- **The mill**: follow the stream down from the monastery, or take the bridge path east from the
  Green (S1: "Mill", 640 m); the wheel is heard before it is seen.
- **The quarry**: the crane, due north of the Green; the Dungeon Road runs at it (S1, S3).
- **The West Pass**: the gap in the western ridge, seen from the Green; the road west from the
  Green climbs 912 m to the watch post (S1, S10). From the pass, for the first time in the valley,
  the City's Bell Tower stands on the horizon 3.4 km away: the world opening, in one view. (W3
  elevation 6: from the pass a 60 m tower's top shows to an eye 3 m up, so from the watch post's
  parapet at once and from the road with W4's 80 m tower; from the whole valley floor it is
  hidden by the ring.)
- **The Narrows**: down the stream, south of the Gateway; the road runs 506 m to the watch post and
  the gorge beyond (S2, S11); the falls are heard from the watch post.
- **The camps and the Spring**: Orchard Wood is the dark wood past the orchard's rows, east of the
  Upper Farm (S9; the Farmer says it); Ridge Wood is the wood west of the Gateway under the ridge
  (S2); the Spring is the head of the stream, under the mountain face, its fall heard from the
  monastery's east gate (S7).
- **The way back**: any path downhill ends at the Green; the stream leads down to the heart; the
  tower says where north-east is.

---

## 3. People

Everyone here stands where it does for a reason; nobody is decoration unless it makes a place read as
lived in. A townsperson is named by trade until the story names them (WORDS.md 2.13.8).

**Today's people, re-placed**

| Who | Row and look | Where | For |
|---|---|---|---|
| Sparring Master ×3 | creature `yard_master`, look `yard_master` | the three rings, local (−28, 114), (0, 114), (28, 114), facing south | the Yard's trial (`yard`, `yard#2`, `yard#3`) |
| Sparring Master, the partner | the same, encounter `spar` | the practice ground, local (−42, 62), facing east | practice; proves nothing |
| Training Dummy ×6 | `dummy` (a thing) | three at local (−35, 26), (−23, 38), (−35, 50); three on the range at its targets | the first blow; the range |
| Smith | creature `smith`, look `smith` | the smithy's open front, local (−48, 197), facing east; the forge 8 m behind him | parts and the forge |
| Weapon Seller ×2, Armour Seller, Supplier | play-stack bots with stalls (looks `keeper`, `weaponsmith`, `armourer`, `quartermaster`) | the Green's eight market tiles | buying; the Supplier's bandages and shot |
| Fine Goods | the same (look `outfitter`) | the City's Great Market | moves with the stall grid (W3) |
| strollers, Bojan | play-stack bots | the Green | the heart lived in |

**New people** (creature rows with `npc = true`, `still = true`, a `role` and a `person.<role>` words
row; E by one shows its line, E7)

| Who | Look | Where | Its line (`hello`, at most 90) | For |
|---|---|---|---|---|
| Watchman ×2 | `ironclad` (an open helm, a friend's face, bright shoulder plates) | at the shut gate of each watch post: West Pass (1755, 2935), the Narrows (2645, 1672) | shut: "Nobody goes through until the gate opens for them." · open: "The road is open. Mind yourself out there." (two fields, E7) | says where the world's edge is and that it opens; the gate itself says the condition (4.4) |
| Miller | `weaponsmith` (sleeves rolled, a working man) | the mill's door (2925, 2622) | "The path over the bridge goes to both farms and the orchard." | the mill lived in; points east |
| Farmer | `keeper` (warm colours, a shawl) | the Upper Farm's yard (3760, 2725) | "Armed men camp in the wood past the orchard. They come no nearer." | the farm lived in; says where Orchard Wood's camp is, and in the world's words what a leash is |
| Porter | `quartermaster` (a tidy man, slate-blue jerkin) | inside the monastery's gate (2915, 3350) | "The church is at the top of the court. The altar is at its far end." | the way to the altar inside a precinct of 495 by 465 m |

Words rows (`name`, `a`, `line`, `prompt`): Watchman, the watchman, "Keeps the gate of a watch post.",
"Talk to the watchman"; Miller, the miller, "Grinds the valley's grain at the mill.", "Talk to the
miller"; Farmer, the farmer, "Works the Upper Farm.", "Talk to the farmer"; Porter, the porter, "Keeps
the monastery's gate.", "Talk to the porter". Three looks are worn twice in the valley (by a seller
on the Green and by one of these, 650 m and more apart); a look of their own for each is an art ask
(A12).

**People who do not stand here**: no monk (the cast has no such look, and the Rite needs none: the
altar raises its card); nobody at the Lower Farm (it has no part in play); no quest-giver of any
kind.

---

## 4. After the rite

The Rite binds the build, wakes the Essence and opens the Arena and the Narrows (D3). Three stages
of the valley follow, each a place and a trial, written as the journey's are. Passes are free of
order (START.md 5): the tracker suggests the order below, and a character may fight them in any
order, before the Rite too (nothing opens for an unbound character but the coin).

### 4.1 The valley's stages as data

```toml
# The valley's part (W6, proposed): after the Rite, three stages of Monastery Valley,
# each a place and a trial. `part` keeps them apart from the journey's seven: the
# tracker counts "1 of 3" within a part, and the Rite asks for the stages of its own
# part before it. The West Pass opens to a bound character that has passed `spring`.

[[stage]]
key = "orchard"
part = "valley"
name = "Orchard Wood"
place = "Monastery Valley, the wood past the orchard"
zone = "town"
task = "Clear the camp in the wood past the orchard."
lesson = "Touch one of a camp and the whole camp comes: choose where you fight."
trial = "orchard"
reward = { coin = 1 }

[[stage]]
key = "spring"
part = "valley"
name = "The Spring"
place = "Monastery Valley, the head of the stream"
zone = "town"
task = "Kill the Captain at the Spring."
lesson = "His shield guards his front: go round it, or open it with your Second move."
trial = "spring"

[[stage]]
key = "ridge"
part = "valley"
name = "Ridge Wood"
place = "Monastery Valley, the wood under the western ridge"
zone = "town"
task = "Clear the camp in Ridge Wood."
lesson = "Foes on high ground shoot first: close in under the trees, or outshoot them."
trial = "ridge"
reward = { coin = 1 }
```

```toml
# trials.toml: the valley's steps ask what the journey's fought steps ask (START.md 5).
[[trial]]
key = "orchard"
name = "Orchard Wood"
map = "town"
encounter = "orchard"
own = 10

[[trial]]
key = "spring"
name = "The Captain"
map = "town"
encounter = "spring"
own = 10

[[trial]]
key = "ridge"
name = "Ridge Wood"
map = "town"
encounter = "ridge"
own = 10
```

Words (`stage.<key>`: name, `do` at most 64, `teaches` and `gives` at most 48, `done` at most 32):

| Key | Name | do | teaches | gives | done |
|---|---|---|---|---|---|
| `orchard` | Orchard Wood | Clear the camp in the wood past the orchard. | Touch one and the whole camp comes | Coin | Orchard Wood is clear |
| `spring` | The Spring | Kill the Captain at the Spring. | A boss in the open, and his shield | The West Pass opens | The Captain is dead |
| `ridge` | Ridge Wood | Clear the camp in Ridge Wood. | Foes on high ground shoot first | Coin | Ridge Wood is clear |

`journey.part_valley` = "The valley" (the journey tab's heading for the part); `stage.after.do`
becomes "The ways out are open: the West Pass and the Narrows."

**The walk of the part** (with D2's east gate and footbridge): the altar to the east gate 45 m; over
the footbridge, down the terraces to the Upper Farm and on to Orchard Wood about 1.35 km (144 to
160 s); Orchard Wood up the valley's east side past the terraces to the Spring about 1.55 km (165 to
184 s); the Spring down the stream's west bank, through the precinct and down the abbey path to the
Green about 2.07 km, with the forge on the way (221 to 245 s); the Green to Ridge Wood 0.55 km (59
to 65 s); Ridge Wood north through the wood to the West Pass 0.9 to 1.46 km (96 to 173 s). About 6.4
to 7.0 km, 11 to 14 minutes of a part that plays for 25 to 40 (three fights, rests, the forge, a
death or two). It is a round of the whole valley, east, north, south, west, every leg past a place.
Without the east gate the first leg goes back through the court and down to the mill's bridge (3.27
km) and the part is about 8.6 to 9.2 km, 15 to 18 minutes.

### 4.2 The camps

"Pull one, fight all" is how an encounter already works: all creatures of one share what they
perceive (COMPANIONS.md 9). A camp is one encounter of the existing human enemies, the Warden's
people (START.md 9: they hide their faces and wear black iron and rust), in a clearing with tents,
a weapon stand and their own fire. **Rows as they are** (`creatures.toml`; no number of any row
changes): each camp's leader is an existing row that reads as one, standing at the fire in the
middle; nobody but a boss drops anything (the content check refuses loot on any other creature).

| Camp | Encounter and posts | The leader | With him | Leashes (the rows') | Where, and why there |
|---|---|---|---|---|---|
| **Orchard Wood** | `orchard`: three posts in a clearing about 30 m across, the leader at its middle (3960, 2520), the two others 7 m to his sides, all facing the farm (north-west) | Shield-bearer (160 health, mace, Shield Bash, Shield wall; sight 400) | 2 Cutthroats (60 each, dagger, Throwing Knife, Dash; sight 520) | 700 and 400 units (22 and 12.5 m) | The map's camp at the valley's east side. 319 m from the end of the upper path and the Upper Farm, out of every path's sight; the orchard's rows give a choice of where to pull from; it reads as a threat to the farm. The lesson is the Gate's and the Hall's in the open: the fast two come first, the shield walks up behind them; fight them with your back to a trunk, then open the shield |
| **Ridge Wood** | `ridge`: the leader and the two venomers on a rock shelf 3 m up at the clearing's back (1950, 2070), reached by a ramp at its side, the shelf's edge facing east | Sentinel (120 health, sword, crossbow, Parry, Overhead, Dash; sight 700; in the content and in no map today) | 2 Venomers (50 each, Venom Thorn: a bleed of 1 a second for 12 s, three deep; sight 420) | 900 and 640 units (28 and 20 m) | The map's camp under the western ridge, 480 m west of the Gateway and 441 m from the West Pass road, out of sight of the heart and of both roads. The shelf is the Antechamber's gallery in the open: they shoot first; close in under the trees, or outshoot them; the bleed is washed off at the shrine at the wood's edge, out of their sight |

Respawn is the rows' own, 600 s (the dungeon's men); a camp cleared by one is empty for the next for
up to ten minutes, and two who fight one camp both pass (a party of one is measured against
everybody who fought, START.md 5). If measured crowds wait, the lever exists: a second post of the
same encounter (`orchard#2`, as the Yard's masters), 150 m off in the same wood. Not built at
first: few and meaningful.

Every camp stands so that no path, spawn, rest place or goal is within any of its posts' sight or
within its leash plus 256 units of its middle (where a body counts as in the fight, COMPANIONS.md 9;
the larger of the two is at most 1,156 units, 36 m): a map test, 8.2. The nearest such thing to any
camp is 233 m away.

### 4.3 The Captain, the valley's one boss

At the Spring, the map's boss post (3705, 4002): a rocky hollow about 60 m across under the mountain
face, the fall into its pool behind him, boulders a body can stand behind, the stream leaving south.
One creature, alone (the encounter `spring`); the terrain is his help and the player's.

**A new row of existing parts** (no ability, no number of any existing row changes; the row's own
health and might are what the measure of 4.8 sets, as the Warden's were set by his fights):

```toml
[[creature]]
key = "captain"
name = "The Captain"
model = "shieldbearer"      # a stand-in: a cast row of his own is art ask A12
off = "tower_shield"
scale = 1.25                # a boss is drawn and hit larger than his frame (COMPANIONS.md 15)
frame = "colossus"
aspects = ["water"]         # the matrix lesson the Warden's Ground did not teach: Electric and Grass hit him harder, Fire softer
attributes = { str = 16, agi = 8, con = 18, int = 8, spr = 12 }
health = 500                # proposed; set by the measure (4.8)
might = 1.0                 # proposed; the Warden is 2.0 for a squad of four
stagger_threshold = 250     # proposed
primary = "mace"
secondary = "crossbow"      # he shoots whoever hangs back (a ranged primary in the second slot, as the sentinel)
guard = "shield_wall"       # his front stops blows and arrows (block arc 150 degrees)
actives = ["overhead", "war_standard"]  # a slow, telegraphed, parryable great blow; a rally: Hardened (Fortify 20%) for 12 s on up to 8 bodies within 8 m in his sight, his foes included; back after 25 s
sight = 700
leash = 900
boss = true
respawn_s = 600
[creature.loot]
components = 3
standard = ["core/iron", "frame/oak", "gem/quartz"]   # with companions on the ledger
top = ["core/iron", "frame/yew", "gem/quartz"]       # people only (PLAN.md 5.6's ceiling)
coin = 2                                              # the whole kill's, split (ECONOMY.md 12.1)
```

Words: `creature.captain`: name "The Captain", a "the Captain", line "A head taller than his men,
behind a tower shield. He shoots those who hang back." (81), tip "His shield faces you. Go round it,
or open it with your Second move." (66). The name says what one sees (WORDS.md 2.13.8): the biggest
of the Warden's people, the one the others' camps are of; nothing of a history.

**The fight.** His shield faces whoever he fights and stops blows and arrows from the front; he
swings into an opening, shoots whoever stands off, and his great blow is slow and shows itself (350
ms of wind-up). His rally (`war_standard` as it is in `abilities.toml`: COMPANIONS.md 3.2's "15%
for 8 s" is stale) hardens up to eight bodies within 8 m for 12 s, his foes included, once every
25 s: whoever fights inside his ring is as hard as he is. Behind him, or with his guard opened by a Second move, is where
the newly woken Signature lands. The boulders cut his crossbow's line. A party that is out (all dead
or 5 s beyond his leash) undoes only its own damage (COMPANIONS.md 9).

**The drop, fixed.** Three parts a kill, the same every time, split as every boss's are (ECONOMY.md
9; COMPANIONS.md 10): alone, a character has all three; two parties share them by their damage
(two and one); three or more, one each to the three that dealt most, each at least a tenth of the
damage; inside a party the parts go round its people. Core iron (edge 30), mount oak (10)
and a quartz (10): edge 50, **one standard piece**, a weapon of another family or a first piece of
armour (a cuirass, a helm, trousers or a shield take core, mount and gem), forged at the Green's
forge for **5 silver** (`items.toml` `[[forge]]`: to edge 60, 5). For people only, yew (18) for oak:
edge 58, the same fee. Worth at the smith's prices 40 and 65 silver. And 2 silver, split.

### 4.4 The ways out

**The Narrows open at the Rite; the West Pass opens when the Captain is dead.** Both to a bound
character only.

- **What stands there**: each watch post (W4 4.3: a stone tower 5 by 5 m, 11 m to its parapet, a
  wall across the road, a beacon brazier) has a gate across the road. Its two leaves are drawn shut
  or open for the character who looks, as the Arena Gate's portcullis is today (`when`), and while
  shut they stop that character's body (E5). Beside the gate the Watchman (section 3); on the gate,
  when it is shut and one is within reach, the condition in the refusal's form (WORDS.md 3.7):
  `said.gate_narrows` "The Narrows open when you are bound. Perform the Rite at the monastery's
  altar." (79) and `said.gate_pass` "The West Pass opens when the Captain is dead. Kill him at the
  Spring." (68).
- **Why the Narrows at the Rite**: the Rite opens the Arena (`journey.toml`, unchanged), and the
  Arena's door is in the City, down the Narrows and through the East Gate. A promise the newcomer
  cannot walk to is no promise. The road down is also the one to the Tavern, the Great Market and
  the City's altar. The gate reads the trial `rite` (as the Arena's zone does): the Rite's `opens`
  stays byte for byte.
- **Why the West Pass with the Spring**: PLAN.md 3.5, "areas unlock by clearing the previous area":
  the valley's area is cleared when its boss is. The pass is the valley's reward to whoever fights
  in it: the short way to Quarry Hills and the moor (about 4 km shorter than round through the
  City), and the place the City's tower is first seen.
- **Why bound for both**: an unbound character is still learning, may still change its build, and
  under D4's peace cannot be hurt by players; it should not roam the world. The rule is one thing a
  newcomer can read: the world opens at the Rite.
- **Rejected**: a hostile camp holding the pass on the road ("a trial at the pass" as an encounter
  on the way): its men stand again every ten minutes, so every bound traveller would fight them at
  every passing, a toll by another name. Both ways at the Rite: simpler, and the valley's fights
  would open nothing; kept as the other answer to D3. Both ways after the valley: the Arena promised
  at the Rite out of reach on foot.

If the valley and its neighbours are processes of their own instead of regions of one (WORLD.md 5),
the same rule is the neighbours' `requires` (COMPANIONS.md 11: `--requires rite` for Lake Country's
zone, `--requires spring` for Quarry Hills', "any one of a zone's trials"; the bound condition then
needs the hub to ask for all of a list, a small change). The watch post's gate is drawn by the same
`when` either way.

### 4.5 What a character has when it leaves the valley

Against the moment after the Rite (a lone newcomer):

| | After the Rite | Leaving by the West Pass |
|---|---|---|
| Coin | 5 silver (ECONOMY.md 12.1's first journey) | 9 silver (+1 Orchard Wood, +1 Ridge Wood, +2 the Captain's) |
| Things | its tin and oak, bandages, the Warden's three parts (iron, ash, basalt: edge 85, 10 silver to forge) | the same and the Captain's iron, oak and quartz (edge 50, 5 to forge): one piece of its own choosing forged on the Green, 4 silver left; or the Warden's weapon after one more of his kills |
| Ways | the Narrows, the Arena | the West Pass too |
| What it knows | the journey's lessons with a lent squad | the same alone in the open: a camp comes as one; a fight left goes back to its post (the leash); rest after it; height and trees decide; a second element lesson (Water); where it gets up when it dies |

### 4.6 Not a kill count, a chore or a quest log by another name

- **Not a kill count**: a stage is one fight at one place, an encounter cleared once, with anybody
  helping; never "kill N". The trial asks only that the character took part (`own` 10 per mille).
- **Not a chore**: nothing to fetch, carry or collect; nothing repeated for reward (a stage pays once;
  a camp that stands again pays nothing again; only the Captain drops, every kill, the game's one
  repeatable reward, bounded by his respawn and by D7); no timer, no daily, no fee for travel or
  death.
- **Not a quest log**: nobody gives a task and nobody holds one. The stages are the same for everyone,
  in data, shown as the tracker's one next line and the journey tab's list (START.md 2.5's "map of
  the stages", decided before this page). A person's line is a plain fact about its place; a stage is
  passed by doing it whether one spoke to anyone or not; there is nothing to accept, abandon, count or
  hand in.

### 4.7 The coin, against ECONOMY.md 12.1

Rows the table would need before any of it is built (12.1 rule 1):

| Faucet | Was | Is | Where it is set | Bound | Silver a minute of honest effort |
|---|---|---|---|---|---|
| Orchard Wood's first pass (`journey`, ref 8) | – | **1** | `journey.toml`, stage `orchard`, `reward = { coin }` | once a character (ECO-2: once an account) | estimated 0.25 to 0.3: from the Rite 1.35 km, a fight of 30 to 60 s and a rest, 3.5 to 4 min; a fresh character sent there from the Gateway walks 2.3 km first. To be measured (4.8) |
| Ridge Wood's first pass (`journey`, ref 10) | – | **1** | stage `ridge` | once a character | estimated 0.2 in the part's order. **At the rule's edge for a fresh character sent straight there**: 480 m from the Gateway and a fight, 2 to 3 min with the minute of making it, 0.33 to 0.5, if such a character can win it unbound with three cells. ECO-2's "a stage's coin once an account" is what bounds it |
| The Spring's pass | – | nothing | – | – | – |
| The Captain's coin, a kill (`drop`) | – | **2**, split | `creatures.toml`, `captain`, `[creature.loot] coin` | every kill; he stands again 600 s after he falls: 6 kills an hour, 12 silver an hour for all who fell him. D7: the Warden's rule if Josip chooses "once a character a day" for him | estimated 0.4 to 0.5: a fight of 2 to 4 min and the walk from the Spring's campfire |

The first hour's row (creation to the Warden's fall, 5 to 8, 5 as built) is untouched: all of this
comes after the Rite. Nine silver after the valley is under "a lot" (20). The parts are things, worth
40 silver at the smith's prices for each full set: a boss's drop, as the Warden's 175.

### 4.8 How the fights are measured before they ship

Nothing here was run (the brief: build and run nothing). The camps and the Captain are made for one
bound newcomer alone (D5), and that is a claim until measured, on the harness that measured the
journey (COMPANIONS.md 11: offline, the real content, the eight starter bodies with their own
weapons and the full bar, 8 seeds each), on a test court with the camps' posts and ground:

- each camp: passed in at least 6 of 8 seeds for every body, in 20 to 90 s;
- the Captain: 3 to 6 of 8 alone, at least 7 of 8 for two newcomers, never past 300 s;
- if a camp fails for a body, its make-up changes (fewer, or the other leader) before any number is
  touched; the Captain's health, might and stagger threshold are the only numbers tuned.

If the camps cannot be passed alone by every body, the fallback is the Dungeon's: the valley lends
its squad of three (COMPANIONS.md 3.2: "only tutorial zones lend recruits"), at the cost of four
bodies a player on land; I recommend against it unless the measure forces it.

---

## 5. Life and death

### 5.1 Where a body gets up

Today a body gets up 3 s after its death is released (`RESPAWN_MS`), at a random spawn of its team
(`free_spawn`); in an encounter the dead wait until their party is out or the fight ends
(COMPANIONS.md 9). **The wait stays; the place changes**: on land a body gets up at the **rest place
nearest (in a straight line) to where it died**. A rest place is a group of spawns (9 to 25 points
round one place, `gm_spawn` with a `rest` key, E3); the first spawns at the Gateway stay a new
character's alone.

| # | Rest place | Where | Thing there | Nearest fight |
|---|---|---|---|---|
| R1 | The Green | round the well, local (0, 194) | the well | – |
| R2 | The Narrows road | (2535, 1857), the map's campfire | `gm_campfire` | – |
| R3 | The Narrows watch post | (2650, 1690), inside the post | the watchmen's `gm_campfire` | – |
| R4 | The Dungeon Road | (2362.5, 3142.5), the map's campfire | `gm_campfire` | – |
| R5 | The abbey path | (2790, 2982), the map's shrine | `gm_shrine` | – |
| R6 | The monastery's court | (2950, 3390) | the court's well | – |
| R7 | The bridge | (3010, 2665) | `gm_shrine` | – |
| R8 | The Upper Farm's gate | (3720, 2730) | `gm_shrine` | Orchard Wood, 319 m |
| R9 | Below the Spring | (3610, 3870), downstream of the hollow | `gm_campfire` | the Captain, 163 m |
| R10 | The West Pass watch post | (1770, 2925), inside the post | the watchmen's `gm_campfire` | – |
| R11 | Ridge Wood's edge | (2180, 2110), 251 m west of the Gateway | `gm_shrine` | Ridge Wood, 233 m |

- **How the nearest is chosen**: by straight distance from the body's last place to each group's
  middle, among the eleven; predictable without a map, and what the reference's graveyard a part of a
  zone is for (Josip: a random spawn of a 3 km zone is not an answer). Rejected: the rest place last
  sat at (state to keep, and a "set your home" chore), the nearest by path (a cost for nothing on
  open land).
- **A body that comes back from the Dungeon** stands at the Dungeon's door, in the quarry, facing out
  (a group keyed `from:dungeon`, E4), not at a random spawn; one that comes back up the Narrows or
  over the pass (if those are other processes) at that watch post. A login stands where it logged out,
  as today.
- **What it costs**: nothing in coin, ever (ECONOMY.md 1.5: nothing is paid for dying). It gets up
  with full health and what it carried, as today (the respawn's half pools are the director's, SKILLS.md
  "Not built"). The cost is the walk back (at most 320 m to a camp, 20 to 40 s) and the fight that
  went back to its post.
- **The fight left behind**: as today. While anybody of its party fights on, the dead wait where they
  fell. A party that is out (no living member within the leash and 256 units of the camp's middle
  for 5 s) is out at once: every creature is healed by what that party did to it, its entries leave
  the ledger, its dead get up. Nobody finishes what another party softened; nobody is held hostage
  past 15 minutes.

### 5.2 Where it rests

Rest is sitting, anywhere (SKILLS.md 2): health and mana come back only while seated, from 3 s in,
at the body's own rates; standing gives back stamina only. Nothing about it changes. The eleven rest
places are where it is **safe** to sit after a fight: out of every post's sight and leash, a fire or a
shrine to say so, the campfire's prompt ("Sit and rest") within reach. The shrines also wash off
every harmful effect (E: cleanse), which is the venom lesson of the Antechamber again at R11 and R8.

### 5.3 What is safe

- **From creatures**: the heart, every path and every rest place, by placement, held by a map test
  (none of them within a post's sight or a camp's leash plus 256 units, 8.2). A creature chases no
  farther than its leash less 256 units and goes back to its post at once when its fight resets
  (COMPANIONS.md 8.2): "they come no nearer", as the Farmer says.
- **From players**: nothing, today (5.5).

### 5.4 Death in the Dungeon

Unchanged: its own map, its spawns at the threshold, its dead held by its encounters.

### 5.5 Fights between players

**Today's rule, stated.** In a wild zone every human is on one team, damage never reads party or team
(PLAN.md 4.4: friendly fire always on), and kills between parties are the game (ANTICHEAT.md 6, PLAN.md
12's reading): there is no safe place. A kill inside one's own party is a team kill (−2 reputation, at
most five a day count); a fight between players is recorded for moderators (ANTICHEAT.md 3). Nothing is
dropped at death and nothing is taken.

**What it means in a valley full of newcomers.** Every newcomer arrives at the same eight spawns and walks
the same line. Anybody bound and armed can kill it at the Gateway in its first seconds, again on the
Green, again on the Dungeon Road; it gets up at the nearest rest place 3 s later and loses nothing but
time and the first minute START.md 2.3 is built around. A stranger can also spoil a newcomer's Yard by
felling the master first (a party of one is measured against everybody who fought; the master is back
in 5 s): that is no fight between players and is not changed here.

**Recommended (D4): peace for the unbound.** While a character is unbound (it has not performed the
Rite: START.md 3.1, derived, no flag), no player's blow, bolt or area hurts it and none of its own hurts
a player, its own party's included; creatures as always. From the Rite on, today's rule. Two riders:
bodies that cannot hurt each other do not block each other either (as a commander and its own
companions, COMPANIONS.md 4.1), or an unbound body could stand in the monastery's gate and stop a bound
one who cannot touch it; and it holds in wild zones only (the Arena is a team zone and asks for the
Rite). Why this and not a place of peace: the newcomer's thirty minutes run through the heart, the
Dungeon Road, the Dungeon and the monastery; a box would cover part of them, the Rite covers all of
them, and it is the game's own line between learning and playing. The other answer, if Josip wants
the open world open from the first second, is today's rule, written above. This changes PLAN.md 4.4
for unbound characters and needs E15.

---

## 6. The valley's sound

Every sound is made at start from a patch in code; a map names its air with `gm_ambience` (two of
`wind`, `murmur`, `drone`), one pair for the whole map (SOUND.md 2, 3). A valley of places wants the air
to change by place and a few sounds to come from things. The patches below are described for whoever
makes them (team Abilities), in SOUND.md's terms.

### 6.1 The air of each place

| Place | Air (two loops at most) | Things that sound there | Exists? |
|---|---|---|---|
| The valley's open land (the default) | `wind`, low; `leaves` far off | | `wind` yes; `leaves` new |
| The heart (the Yard, the Green) | `murmur` and `wind` (the Town's pair) | the smith's anvil; the smithy's fire | loops yes; `anvil`, `crackle` new |
| Within about 30 m of the stream | `stream` in place of `leaves` | | new |
| The mill | `stream` and `wind` | the wheel | `mill_wheel` new |
| The woods (Orchard Wood, Ridge Wood, the north wood) | `leaves` and `wind` | a camp's fire | new |
| The terraces, the orchard, the farms | `wind` and `leaves` at half gain | | as above |
| The Old Quarry | `wind`, gustier (the open pit) | the door's braziers | `crackle` |
| The monastery's court | `wind`, low | the bell (6.3) | `bell` new |
| The church | `room` | the candles are silent | `room` new |
| The Narrows' gorge, the weir | `falls` and `wind` | | `falls` new |
| The Spring | `falls` (smaller) and `leaves` | | as above |
| The West Pass | `wind`, full | | yes |
| The Dungeon | `drone` (unchanged) | | yes |

### 6.2 The patches to make

Loops are rendered 4 s, folded to 3.6 s and shaped by two slow waves, as SOUND.md's are.

- **`stream`** (loop, level 0.4): noise band-passed about 1.5 to 3 kHz with a fast random flutter of
  its gain (the surface), a layer of noise low-passed at 400 Hz (the body of the water), and short sine
  chirps rising 800 to 2,000 Hz at random places (the bubbles). Heard along the stream's course, not
  at a point.
- **`falls`** (loop, 0.5): a steady roar: noise low-passed at 1,200 Hz under a band of 200 to 600 Hz,
  one slow swell. The Narrows, the weir by the mill, the Spring's fall.
- **`leaves`** (loop, 0.3): noise high-passed at 2 kHz in slow gusts (the rustle) and now and then a bird:
  a sine of 2 to 5 kHz with a fast vibrato, two to five notes. No time of day exists, so no night.
- **`room`** (loop, 0.25): the stone hall's quiet: noise low-passed at 150 Hz, steady, a faint 110 Hz
  sine under it. The music's holy layer is the church's voice, not this.
- **`mill_wheel`** (point, about 1.2 s, repeated while heard): a slosh of noise (low-passed 900 Hz, 150
  ms) each paddle, and a wooden creak (a saw at 90 Hz with a slow vibrato, low-passed) once a turn.
- **`anvil`** (point, 0.4 s): the parry patch's idea shorter: three or four inharmonic partials with fast
  decays and a click. Heard while the smith stands at his work (a hammer blow clip is missing too, A13).
- **`crackle`** (point loop): short bursts of high-passed noise at random intervals over a low hiss: a
  campfire, a brazier, a forge.
- **`bell`** (one-shot, about 4 s): a bell's partials (ratios about 0.5, 1, 1.2, 1.5, 2, 2.6, 3) with a
  long decay. Played for the binder at its own Rite (the client's own `Bound` fact: nothing on the
  wire). A bell heard across the valley would need a cue with a hearing range of its own (SOUND.md
  3.1 stops at 2,048 units, 64 m) and a clock; asked, not designed.

**What it costs** (rendered at 22,050 Hz, 4 bytes a sample, as SOUND.md 2 counts). The three loops of
today take 952,560 of the 1,228,060 bytes the patches use against a budget of 2 MiB (2,097,152); a loop
is 317,520 bytes. Four new loops are 1,270,080 bytes; the bell (4 s) 352,800, the fire (a 2 s loop)
176,400, the wheel (1.2 s) 105,840, the anvil (0.4 s) 35,280: about 1.94 MB more, 3.17 MB in all.
Rendering only the loops a map uses still leaves the valley at about 2.86 MB (its six loops, 1.91 MB,
and every short patch). Ways down, for the sound people to weigh with numbers: loops of 2 s (half), the
low ones (`wind`, `room`, `falls`, all under 1.2 kHz) at half the rate, the bell shorter. A larger
`[sound]` line is Josip's decision. E10.

### 6.3 The music

The composer's valley piece (then a draft; `assets/music/scores/valley.score` since: D dorian, 6/8, a `base` layer, a
`holy` layer of a wordless choir for the monastery, a `danger` layer of low strings and a drum) fits
the places as they are:

- **The valley's piece**, its `base` layer, on all of the valley's land;
- **the holy layer** rises inside the monastery's walls (the `monastery` area) and is full in the church;
  at the Rite, the composer's sting;
- **the danger layer** while the player's party is on the ledger of an engaged fight (the client is told
  `Encounter { name, state }` for exactly those fights, SKILLS.md 5): a camp, the Captain, and nothing
  when a creature merely stands in sight;
- **the Dungeon's own piece** behind its door; the quarry keeps the valley's piece to the door;
- **at the two ways out** the valley's piece gives way to Quarry Hills' or Lake Country's over the
  border's stretch (WORLD.md 2.4).

No music system exists (SOUND.md 6); this is where it would play (E11).

---

## 7. What it needs from the engine and the art

One line each, for the architect to order. "Exists" is said where it does.

**Engine**

1. **E1 Land**: the valley as heightfield, boxes, pieces and scenery (WORLD.md; packages WL1 to WL8).
2. **E2 Far sight**: a far plane to 5 km with reversed depth, so the monastery's tower reads from the
   Gateway (1.7 km) and the City's from the West Pass (3.4 km) (W3 D4, W4 5.4; today 256 m).
3. **E3 Respawn at the nearest rest place**: spawn groups keyed by place; the zone picks the group
   nearest the death (today a random spawn of the team).
4. **E4 Arrival at the door one came through**: spawns keyed `from:<zone>` for a body arriving from a
   map behind a door (today a random spawn: positions are saved for one zone).
5. **E5 A gate that opens by the journey**: a gate on land drawn shut or open by `when` and solid for a
   body whose character lacks the trials, the zone and the client both reading the journey (or, cheaper,
   a clip with a prompt that sets the body on the far side).
6. **E6 A place says its name**: the `gm_area` one comes into named once in the banner lane (3 s) and
   kept in the corner (the vocabulary promises it; the client names only the zone today).
7. **E7 A person who speaks**: E at an `npc` of a role with no shop shows its `person.<role>.hello`; a
   second line by the state of a watchman's gate (today only the smith's role does anything).
8. **E8 Stages in parts**: a stage's `part` in the pack (default `journey`), the tracker's "n of total"
   and the journey tab counted within a part, and the Rite asking for the stages of its own part (J5).
9. **E9 A stage's goal in its own zone**: the tracker takes a goal of the stage's key only in the stage's
   zone, else `to:<zone>` (so the Dungeon's altar room does not catch the Rite's pointer).
10. **E10 Air by place**: a `gm_area` key `ambience` eased over a second; line and point sources (the
    stream along its course, the mill, a fall, the anvil, a fire); patches rendered for the map that uses
    them.
11. **E11 Music by place and fight**: the valley's piece on its land, the holy layer in an area, the danger
    layer while one's party is in a fight (no music system exists).
12. **E12 A place's fog with a falloff** for the church, the gorge, the quarry and a wood's core (W4 5.3's
    ask; today a box, eased in a quarter of a second).
13. **E13 Water**: a water surface for the stream, the race, the pool and the falls, and what a body does in
    water (WORLD.md 13: wade, banks or swim); the design assumes a shallow stream can be waded.
14. **E14 Doors only** (if D6): the zone honours a travel into a map behind a door only from within that
    door's `gm_travel` (today from anywhere); the way home out of the Dungeon or the Arena, which have no
    door back, stays as it is.
15. **E15 Peace for the unbound** (if D4): no damage between two players when either is unbound, in wild
    zones; bodies at peace do not block each other.
16. **E16 Squads on land**: whether the country lets hired squads walk with their commanders (the valley
    lends none; COMPANIONS.md 15's "no companion in the town" was for the Town).
17. **E17 A signpost's distance** (optional): a `gm_sign` key in metres along its road, drawn in its tag
    ("Old Quarry · 1 km").
18. **E18 The boss's ring widened with his scale** (HANDOVER.md 2.3: `drawn_scale`), for the Captain at 1.25.
19. **E19 Map tests for land**: every goal, rest place and spawn reachable on foot from the first spawns;
    no path, spawn, rest place or goal within a post's sight or a camp's leash plus 256 units.
20. **E20 A wheel that turns** (optional): the mill's wheel as a prop that rotates (props are still
    today; a still wheel will do).

**Art**

1. **A1 The monastery**: precinct wall, gatehouse, church (nave, crossing, choir, apse, west door, the
   altar on its dais), cloister, bell tower with the `bell`, the east gate (D2) (W4 4.2).
2. **A2 The mill**: house, race, weir and the wheel (a recipe, 600 to 1,000 triangles).
3. **A3 Crossings**: the mill's bridge, the footbridge by the monastery (D2), stepping stones.
4. **A4 The farms**: farmhouses, barns, a byre, yards, haystacks (recipes).
5. **A5 The terraces' walls** and the field tiles (W4 2.2).
6. **A6 Trees**: orchard trees, the woods' oaks and broadleaves, bushes, their far crowns (W4 3).
7. **A7 The quarry**: benches, spoil, cut blocks, the crane (a recipe; the same at 2.5 is Quarry Hills'),
   the Dungeon's door (portal, portcullis, braziers, torches), the cart track's verge.
8. **A8 The watch posts**: tower, wall, beacon, and the gate's two leaves in two states (`when`).
9. **A9 Camps, campfires, shrines**: tents and log seats (recipes), `campfire_logs`, `shrine_bowl`,
   the shrine's pillar and roof, the rock shelf at Ridge Wood.
10. **A10 The Spring**: the hollow, the pool, the fall out of the face (W3 proposal 4), boulders.
11. **A11 Thirteen tiles** (W4 2.2: meadow, field, crop, earth road, mud, forest floor, rock, scree,
    gravel, rough stone, thatch, bark, leaves).
12. **A12 Looks**: a cast row for the Captain (black iron, a crest, tower shield and mace, his face
    hidden; until then the shield-bearer's at 1.25); optionally looks of their own for the Watchman,
    Miller, Farmer and Porter.
13. **A13 A hammer blow at an anvil** for the smith (HANDOVER.md 2.2: missing).
14. **A14 Sound patches**: `stream`, `falls`, `leaves`, `room`, `mill_wheel`, `anvil`, `crackle`,
    `bell` (6.2).
15. **A15 The valley's music** (the composer's; in progress).

---

## 8. What moves at the switch-over

### 8.1 Order of work

The valley is built beside the Town, behind `--land` (WORLD.md); today's Town plays on until the last
step. The valley's three new stage rows, its trials, creatures and words land **with** the switch-over,
not before: in the Town the new stages would point at goals that are not there.

1. The valley's land and its entities (E1, E3 to E7), its places, people, camps and boss, behind
   `--land`, with its own map tests (E19).
2. The measure of 4.8 on a test court; the Captain's numbers set.
3. The checklist below in one package, re-recorded gates included; then the Town's map is retired.

### 8.2 The checklist (HANDOVER.md 1.4, file by file)

D8 recommends keeping the zone id `town`. Lines marked **[id]** change only if a new id is chosen.

**Data**
- [ ] `assets/content/journey.toml`: two `place` texts; the Rite's `zone` (`dungeon` → the valley's);
      `[[after]] hire` to the City; three `[[stage]]` rows with `part = "valley"`; the header. Arrival's
      and the Yard's `zone` **[id]**. Every other field byte for byte (1.3).
- [ ] `assets/content/trials.toml`: three new trials (`orchard`, `spring`, `ridge`); `map` of `yard` and
      `arrival` if the land's map name is not `town`. The rest byte for byte.
- [ ] `assets/content/creatures.toml`: `captain`; the npc rows `watchman`, `miller`, `farmer`, `porter`.
      And their mirror in `crates/gm-core/src/sim/test_content.rs` (HANDOVER.md 2.1: change both or CI
      fails). No existing row changes.
- [ ] `assets/words/en.toml`: the place rows (2.2), the stage rows (4.1), the person rows (3), the
      creature row (4.3), the signposts' keys (2.3), `said.gate_narrows`, `said.gate_pass`, `stage.rite.do`,
      `stage.after.do`, `journey.part_valley`, the two route lines, `use.door_town`; `place.town` renamed;
      `creature.shieldbearer.line` ("Holds the Gate" no longer true everywhere: "Holds the line behind a
      shield. Blows from the front do little.") and `creature.cutthroat.line` ("They come in numbers and
      throw knives."); `place.square`, `tavern`, `arena_road`, `arena_gate` to the City.
- [ ] `docs/ECONOMY.md` 12.1: the three rows of 4.7, before the build.

**The play stack**
- [ ] `scripts/dev/play.sh`: the keeper, quartermaster and sellers placed on the Green's market tiles
      (they stand at 384,32 / 384,96 / 384,160 in the Square today), the walkers' four spots and Bojan's on
      the Green, the Fine Goods seller to the City, the sparring partners into the Yard, the zone started on
      the land; `--zone town` and `--start-zone town` **[id]**.

**The bots**
- [ ] `crates/gm-bot/src/stroll.rs`: its leash (420 units from home) and its two tests on `town.bsp` (the
      strollers' spots, "no master ever sees one") on the Green and the valley's rings, on the land's nav
      tiles.
- [ ] `crates/gm-bot/src/brain.rs`: walks tuned on the Town's streets, re-checked on open ground.
- [ ] `crates/gm-bot/src/journey.rs` (`--behaviour yard` and `journey`): the walks of 1.3 km to the door and
      1.15 km to the altar on land nav (WL6); its tests' `newcomer("town")` **[id]** and their map.

**Gates and scripts that name coordinates or walk today's maps** (red until re-recorded)
- [ ] `scripts/dev/journey/*.ui` and `journey.conf`: parts 20, 30, 35 (`place {NAME} town X,Y,Z YAW`) to the
      valley's Yard and ring; 40 the keeper's counter on the Green; 45 the Green's signpost; 48 (the Arena
      Gate) to the City or out; 50 the Green, looking up the Dungeon Road; 60 and 70 as they are.
- [ ] `scripts/check-items.sh`, `check-look.sh`, `check-party.sh`, `check-smithy.sh`, `check-web.sh`: the
      zone started on the land in place of `--map assets/maps/built/town.bsp --zone-id town`; the spots
      (a buyer at the keeper's stall) on the Green; the offline Town captures (`check-look.sh` 3: a crowd on
      `town.bsp`; `check-web.sh`: `?map=town` and `[web] max_town_first_frame_ms`) to the valley's views
      (W4 V01 to V05), with a first-frame number measured on land.
- [ ] `scripts/check-sound.sh`: the offline walk (`--map town.bsp --start -480,180,40,0`, a line a test holds
      clear) to a clear line on the Green; the windows' thresholds re-read with the Green's air.
- [ ] `scripts/check-journey.sh`: the log's `map=town` **[id]**; `town_limit_s` measured again (the walk to
      the door adds about 140 s, the walk to the altar 120 s); the altar part (`play-altar --zone town`) now
      the church's.
- [ ] `scripts/creation-steps.sh`: names no coordinate; `wait screen game` checked with land streaming in.
- [ ] `crates/gm-server/tests/items.rs`, `journey.rs`, `party.rs`: they load `town.bsp` and register `town`;
      to the land or a test court with the same keys; `journey.rs`'s `pos_zone == "town"` **[id]**.
- [ ] `crates/gm-ai/tests/maps.rs`: `the_town_and_the_test_room_flood_too` and
      `the_town_is_walkable_from_the_gateway_to_everything_in_it` (eight places by coordinate and path budget)
      become the valley's: from the first spawns to every goal and rest place within a path budget (the door
      within 1,400 m, the altar within 2,900 m with the track), and the camps' clearances (E19).

**Outside HANDOVER.md 1.4's list, found while reading** (they name the Town or its numbers)
- [ ] `budgets.toml`: `town_limit_s`; `[web] max_town_first_frame_ms`.
- [ ] `.github/workflows/ci.yml`: the maps' loops (`town`) to the land's build and checks.
- [ ] The dungeon's goal `to:town` (`crates/gm-tools/src/dungeon.rs`) **[id]**.
- [ ] Client and hub literals **[id]**: `gm-client/src/app/screens.rs` (`Some("town") => UseDoorTown`),
      `sound/mod.rs` (`"town" => [Murmur, Wind]` by the map's name, until the map names its air),
      `words.rs` tests; `gm-hub/src/hub/mod.rs` 833 (the fallback start zone); `gm-tools/src/words.rs` 407
      (the zones' stems); `gm-server/src/zone/practice.rs` and `gm-hub-proto/src/player.rs` tests;
      `gm-bsp/src/scenery.rs` and `gm-tools/src/budget/art.rs` tests.
- [ ] Docs: START.md 2 (beats 4, 7, 10), 3.2 (the two altars: the Dungeon's and the monastery's), 4 (the
      first spawn "at the Yard's gateway"), 8.3 (the maps); BUILDING.md "The town" (to the valley);
      WORDS.md 1 and 2.9 (the places); COMPANIONS.md 15 (no companion in the town); SOUND.md 3 (the air by
      place); PLAN.md 4.4 (if D4); HANDOVER.md 1.4 itself.
- [ ] The Town's files: `crates/gm-tools/src/town.rs`, `town/`, `assets/maps/src/town.map` and its built
      `.bsp` and `.lit`: retired or kept as a test map (the title scene, the road to "the Yard's south gate
      at dusk", needs no change: the valley's Gateway is that gate).

---

## 9. Rejected, and open questions for Josip

### 9.1 Rejected

- **The Rite pointed to the Dungeon's altar room** (today's): two minutes less running, and the one story
  beat of the game in a back room again. The room stays a second altar.
- **A random place to get up**, and the last rest place sat at (5.1).
- **Coin, a debuff or lost things at death**: chore sinks and loss rules the game has not chosen (ECONOMY.md
  1.5; the death drop is PLAN.md 1.2's open question, not this page's).
- **Lending the Dungeon's squad in the valley**: four bodies a player on land and a free squad in the
  open world as the norm; kept as the fallback of 4.8.
- **A hostile watch post on the road as the trial at the pass** (4.4): a toll paid at every passing.
- **More camps or camps on the roads**: a camp met at every turn is the trash the game refuses; the map
  draws two, off the roads.
- **Loot from a camp's leader**: only a boss drops (the content check enforces it).
- **Kill counts, collections, deliveries**: none.
- **The Warden's look for the Captain**: two Wardens. **A new creature row for each leader**: the sentinel
  and the shield-bearer read as leaders already and are the existing enemies.
- **A path to the Spring**: the stream is the path.
- **Moving the camps or the boss to shorten the part's walk**: the map is the target; the two additions of
  D2 are asked instead.
- **A signpost in the first view** (the Town's lesson).
- **A rest place that heals faster than sitting elsewhere**: a change of the rest numbers, which are
  combat's.
- **A place of peace (a box) in place of peace for the unbound** (5.5).
- **The camps' respawn made shorter by new rows**: the rows stay as they are; a second post is the lever
  (4.2).

### 9.2 Open questions for Josip

D1 to D9 of 0.1, and:

1. **The valley's monks.** The monastery has no monk and the cast has no look for one; the Porter is its
   only person. A monk or two in the court would make it read as lived in, at the cost of a new cast row.
2. **The City at the switch-over.** The valley sends the Arena, the Tavern, the Great Market and the
   storehouse's keeper to the City (W3's D3). The switch-over needs the City working (blocked out, with
   those parts), or the valley must hold stand-ins.
3. **A bell heard across the valley** at every Rite performed in its church (a shared moment): it needs a
   wire event or a far cue (SOUND.md principle 3 says no sound is on the wire). Not designed.
4. **Hired squads in the valley**: if the country lets squads in (E16), a bound character's hires walk with
   it through the heart too.

---

## 10. Where the ideas come from, and what I am least sure of

**Taken from the reference** (Josip's words in the brief; from memory, nothing measured or copied): a small
closed valley around an abbey where a new character learns, left by one road into a larger land; a
graveyard for each part of a zone (here: the rest places); a few camps of armed men with a stronger one
among them; a named strong foe at the head of the valley. Nothing of its maps, names, quests or story
is laid out here; a monastery, a mill, an orchard, a quarry, a watch post and a spring are everybody's.

**Least sure**

- **That one newcomer alone can clear the camps and fell the Captain** (D5). Nothing was run; the rows'
  health (shield-bearer 160, cutthroat 60, sentinel 120, venomer 50) against a player's 70 to 150 says
  little without the harness. 4.8 says what must hold and what gives way first.
- **The part's walking** (11 to 14 minutes with D2, 15 to 18 without): it depends on the woods being
  walkable, on wading, and on how the land's paths are drawn; it is a round of the whole valley, and may
  still read as too much.
- **The position of things inside the monastery**: the drawn blocks are blocks (a church of 165 m);
  W4's plan at true scale moves the altar and the door, and with them leg 8 (455 m).
- **The heights** are W3's concept, not built land; the views from the Gateway depend on E2.
- **Peace for the unbound** reaches into the damage step and into collision; the riders may find more
  edges than the two I name.

**For the next designer on this seat**

- The positions are the plan's metres: `world-plan.json` `places` and `valley.heart` (local metres from the
  Gateway); W3's sampled curves give path lengths. Both scripts re-run as they are: `walk.py`
  on the plan's `world-curves.json`, `figure.py` on the plan's folder (the rest places, camps,
  gates and the two additions are written into `figure.py`; move them there when the design
  moves). Neither script is in the repository.
- The camps' and the Captain's numbers are proposals until 4.8 is run; the Captain's row is the one place
  numbers are set.
- The words rows here were held to WORDS.md's limits and its banned list (`assets/words/lint.toml`: no
  "spawn", "kit", "zone", "encounter" in a player's text) by hand, not by `gm-tools words check`.
