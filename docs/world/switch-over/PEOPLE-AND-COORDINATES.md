# The switch-over: the play stack's people and the coordinates the gates name (G17, 2026-12-27)

Every new place below is taken from the land's own tables on `world/switch-over-data`
(9dc9ec8b, on origin/main 30c6c7c5 + 2e5cf8fe): `assets/land/valley/entities.map.txt`
(goals, posts, the stall grid, the travel, the altar, the forge), `spawns.csv` (the Green's
rest place `r1`, the first spawns), `signposts.csv`, `smithy.csv`, `dressing.csv` (what stands
on the Green and at the market, for clearance), `assets/land/pair/entities.map.txt` and
`people.csv` (the City). Units are the land's (32 a metre, 0,0 the Great Square). A height is
the ground plus 40 for a body placed (`place`, as the Town's `,40`), plus 25 where the Town's
script used 25. Nothing here was changed in the repository; nothing here has been seen in a
running zone (the "seen" column says what must be looked at once when it is applied).
The `before` lines' land places were computed by the repository's own `scripts/dev/spot.py`
on the valley's places (the package's log, not in the repository).

**Since this page was written** (the morning of 2026-12-27; from the report of the package
that built ahead of the switch, K19, on the local branch `world/ahead-of-the-switch`). The
tables below stand as they were written; read them with these four:

- **Part 31** (section 2): on the land `gm_rack =` finds the City's rack first. The line
  must read `before {NAME} town gm_goal key=rack 56`, which gives `78881,68952,6473 90`.
- **Part 65** (section 2): the land's `gm_altar` has `angle 180` on `main` now, so `before
  {NAME} town gm_altar = 72` gives `105352,115008,9465 0`, up the nave (run on that
  branch).
- **The `before` lines** (parts 31, 35, 49, 65) no longer wait for code on that branch:
  `stage.sh` `before` reads the land's places on a land stack (d4b61f2f).
- **Fine Goods** (section 1): `gm-bot --market X,Y` names a keeper's market (4a2a00e4);
  the seller is started with `--market -15200,-11200` and opened its stall on the Great
  Market's tile 15,15 in a run on the land stack.

The line numbers of scripts in the tables are those of the tree the page was written on;
`main` has moved since. Find a line by its text.

## 1. `scripts/dev/play.sh`: the people (do not change it before the switch-over)

`scripts/dev/land-stack.sh start --journey` (on main) already serves the first build as the
zone `town`, with the Dungeon and the Arena beside it, and puts play.sh's five sellers on
the Green's stall grid (tiles from the grid entity, 40 over it, yaw 180). **Recommended:**
at the switch-over play.sh's `start` takes land-stack's journey way of starting the zone, and
its `people` takes the spots below. The lines as they would change:

| Who | play.sh today (line) | On the land | From the land's table |
|---|---|---|---|
| Keeper (Weapon Seller Mara) | 380 `seller_arrives keeper "$KEEPER" 384,32,40` (yaw 0, line 367) | `79585,73443,6520`, yaw 180 | stall tile (0,16): grid origin 79585 73443 6480, pitch 320, keepers face 180 |
| Quartermaster (Supplier Jure) | 410 `... 384,96,40` | `79905,73443,6520`, yaw 180 | tile (1,16) |
| Armourer (Marta) | 467 `seller_arrives "$log" "$name" 384,160,40` (one spot for all three) | `80225,73443,6520`, yaw 180 | tile (2,16); `seller()` takes a spot of its own per seller |
| Weaponsmith (Stipe) | 467, the same | `80545,73443,6520`, yaw 180 | tile (3,16) |
| Fine Goods (Lucija, outfitter) | 467, the same | **today on the land: the Green's tile (0,17) `79585,73763,6520`** (land-stack does so). The City's spot is `-15200,-11200,648` yaw 0 (pair `people.csv`, Great Market tile 15,15) | waits for code: a keeper walks to the grid nearest the first spawns (`gm-bot/src/bot.rs` `market_of`), so a keeper placed in the City walks 3 km to the Green. Needs a bot option naming its market |
| Bojan | 326 `in_the_square Bojan 120,-200,40 180` | `in_the_square Bojan 77920,74310,6520 180` | a spawn of `r1`, the Green's rest place (clear by the land check) |
| Four walkers | 332 `spots=("-220,120,40 0" "200,220,40 180" "-160,-300,40 90" "300,-160,40 90")` | `spots=("77540,74509,6520 0" "77966,74554,6520 180" "77688,74289,6520 90" "77721,74655,6520 90")` | four spawns of `r1` round the well (well goal 77760,74339); 2,380 units and more from every Sparring Master (they stand at y 71906, sight 220), so `stroll.rs`'s "no master sees one" holds with its 420 leash |
| Sparring partners (`spar N`) | 502 to 505: no place; they stand where a newcomer arrives | after `bot spar-reg ...`: `in_the_square` each to `"77184,70240,6488 0" "78080,70240,6488 180" "78336,70240,6488 180"` | the Yard's practice box (x 76064..78592, y 68256..70944) north half, off the axis to the arch (x 77760) and 769 from the partner post `spar`; on the land the first spawns are inside the Yard's gateway, where three partners would stand in the newcomers' way. Seen: once |
| The zone | 209 `"$B/gm-server" --map "assets/maps/built/$zone.bsp" ... --zone-id "$zone"` for `town` | `--land target/land/town --zone-id town` (land-stack's `--journey`); the Dungeon and the Arena stay map zones | `--start-zone town` (198) and every `--zone town` stay: the id is kept (D8) |
| The square's helper | 352 `in_the_square()`, its words "the Square" | name and message to "the Green"; the function itself is unchanged | |

## 2. The journey's operator lines: `scripts/dev/journey/journey.conf`

| Part | Today | On the land | From |
|---|---|---|---|
| 20, 54, 60, 70 | `place {NAME} town 0,-320,40 90` (54: yaw 0) | `place {NAME} town 77760,74019,6520 90` | 320 south of the well's goal (77760,74339), as the Town's spot is of its well; facing north over the well to the Dungeon Road |
| 30 | `place {NAME} town -192,-1452,40 90` | `place {NAME} town 77024,69333,6488 90` | 140 before the middle dummy (77024,69473), as in the Town; Yard ground 6448 |
| 31 | `before {NAME} town gm_rack = 120` | line unchanged; gives `78881,68952,6473 90` | waits for code: `stage.sh` `before` reads `assets/maps/built/$2.bsp`; on the land it must read the land's places (spot.py works on them unchanged when they are passed as a lump) |
| 35 | `before {NAME} town gm_creature encounter=yard 78` | unchanged; gives `77760,71828,6505 90` | the same |
| 40 | `counter {NAME} Keeper` | unchanged | reads the keeper's log |
| 45 | `place {NAME} town 80,-176,40 90` | `place {NAME} town 78208,74563,6520 90` | 96 south of signpost S1 (2444.01, 2333.10 m), as the Town's spot is of its boards |
| 48 | `place {NAME} town 1640,0,40 0` | `place {NAME} town 24160,9600,1073 0` | the City's `to:arena` goal, 64 west of its `gm_travel to=arena` (24224,9600,1072): the Arena's gate is in the City, in the same zone |
| 49 | `before {NAME} town gm_travel to=dungeon 56` | unchanged; gives `72240,110296,8089 90` | the travel has no angle: 56 south of it, on the goal `to:dungeon` (72240,110288) |
| 50 | `place {NAME} town 0,-320,40 0` | `place {NAME} town 77760,74019,6520 90` | the Green, looking up the Dungeon Road (north) |
| 65 | `before {NAME} town gm_altar = 72` | unchanged; gives `105424,114936,9465 90` (south of the altar, facing north) | **ask:** the land's `gm_altar` has no `angle`; with `angle 180` (facing the nave) the place is `105352,115008` yaw 0, up the nave as W6 1.1 means. A land table's line, not this package's |

The `.ui` files (their text, not places):

| File, line | Today | At the switch-over |
|---|---|---|
| 10-arrive 63, 15-lessons 15, 20-panels 17, 30-yard 14, 31-rack 15, 35-master 15, 40-market 13, 45-signpost 14, 48-door 14, 49-doors 14, 50-dungeon 13, 54-gate-won 16, 60-geared 15, 65-rite 16, phone 67, web 36 | `expect #game.zone says "Town"` | `expect #game.zone says "Monastery Valley"` (place.town renamed). **2026-12-28:** the lines read `{TOWN}` now, filled by `stage.sh journey` from the stack (and 48-door `{CITY}`, "City": its place is in the City); nothing to edit at the switch-over |
| 20-panels 11 | `expect "Last seen in the Town."` | `expect "Last seen in Monastery Valley."` |
| 45-signpost 28 | `expect #travel.row.town says "You are here"` | unchanged (the id) |
| 49-doors 40 | `go to gm_goal:to:town 60` | unchanged (the Dungeon's goal keeps `to:town`) |
| 48-door | tests the Arena's gate from part 48's place | the same gate, now in the City (part 48's place above puts the character there, past the Narrows' gate, which a `place` does not walk through) |

## 3. The gates' scripts

| Script, line | Today | On the land | From |
|---|---|---|---|
| `check-smithy.sh` 113 | `BY_SMITH="-580,-32,25 180"` | `BY_SMITH="76279,74944,6520 180"` | 72 east of the smith (76207,74944, facing east), facing him; outside the shed's front posts (x 76128..76144) |
| `check-smithy.sh` 114 | `AT_FORGE="-780,64,25 180"` | `AT_FORGE="76024,75002,6505 248"` | 63 from the `gm_forge` (76000,74944), 192 from the smith; inside the shed, clear of the hearth (x 75944..75992), the anvil (60 away) and the quench trough (50). spot.py's `gm_forge = 72` gives 76072,74944, 32 from the anvil: not taken. Seen: once |
| `check-look.sh` 269 | `BY_SMITH="-580,-32,25 180"` | `BY_SMITH="76279,74944,6520 180"` | as above |
| `check-party.sh` 307 | `SPOT_BOT="272,-320,25 180"; SPOT="200,-320,25 0"` | `SPOT_BOT="78032,74019,6505 180"; SPOT="77960,74019,6505 0"` | the Green south of the well, 72 apart, facing each other |
| `check-items.sh` 166 | the spot from the keeper's stall's log | unchanged | |
| `check-sound.sh` 105 | `--map assets/maps/built/town.bsp --start -480,180,40,0 --script walk --seconds 9` | `--land target/land/town --start 77760,74880,6520,90` (offline) | between the well's two lanterns (x 77520 and 78000, y 74739) north up the Green onto the Dungeon Road (the Green's north end y 76112); 9 s at 300 u/s is 2,700 units. Seen: one walk, before the line is held clear |
| `check-items.sh` 134, `check-party.sh` 140, `check-smithy.sh` 98, `check-look.sh` 241, `check-web.sh` 365 | `gm-server --map assets/maps/built/town.bsp ... --zone-id town` | `gm-server --land target/land/town ... --zone-id town` | the bots' `--maps-dir assets/maps/built` (items 158, look 262, web 383) to `--land target/land/town` |
| `check-look.sh` 158 | offline crowd on `town.bsp` | waits for code: the offline crowd draws nothing on a land (G6) | |
| `check-web.sh` 284 | `?map=town` | the land page of K10; `[web] max_town_first_frame_ms` measured once on the land | |
| `check-journey.sh` 198, 250, 258 | `map=town`, `--zone town`, `play-altar --zone town` | unchanged (the id); `town_limit_s` measured again with the walks to the door and the church; the altar the bot walks to is the church's (K11) | |
