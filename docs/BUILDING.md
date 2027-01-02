# Building and running

## Prerequisites

- Rust stable 1.88 or newer with `clippy` and `rustfmt` (`rustup component add clippy rustfmt`).
- A Vulkan driver. Linux: Arch `vulkan-radeon` / `vulkan-intel` / `vulkan-swrast`
  (software), Debian/Ubuntu `mesa-vulkan-drivers`. Without an ICD the client reports
  "no compatible GPU adapter"; `--software` selects the CPU adapter explicitly.
- ALSA's headers to build the client's sound device (Arch `alsa-lib`, Debian/Ubuntu
  `libasound2-dev`); at run time `libasound` (present wherever there is sound). A machine
  without a sound device plays silently (SOUND.md 4). The client opens ALSA's `default`:
  on a machine where that is a bare codec held by the sound server, or the wrong card (an
  HDMI output with no analogue device, as on the development machine: "unable to open
  slave"), either set `ALSA_CARD=1` (the card's number from `/proc/asound/cards`) or
  install the plugin that routes ALSA's default to the server (`pipewire-alsa`, or
  `alsa-plugins` for PulseAudio; Debian/Ubuntu `pipewire-alsa` / `libasound2-plugins`).
- `curl`, `unzip` (or `python3`) for `scripts/fetch-ericw-tools.sh`.
- Optional: [TrenchBroom](https://trenchbroom.github.io/) to edit maps.
- For the browser build: `rustup target add wasm32-unknown-unknown`; Node 22+ and a Chromium
  only for the browser gate.

## First build

```sh
scripts/fetch-ericw-tools.sh                                   # pinned ericw-tools into tools/
cargo run -p gm-tools -- wad make                              # assets/textures/base.wad + palette.lmp, from the tiles' pictures
cargo run -p gm-tools -- map build assets/maps/src/test_room.map
cargo test --workspace
cargo run --release -p gm-client -- --map assets/maps/built/test_room.bsp
```

`map build` runs `qbsp -leaktest`, `vis -threads 1` and `light -threads 1 -extra4 -soft -lit`, then
compiles the map once more for Hexen II and merges that game's crouching hull (hull 3,
32 × 32 × 28) into the Quake map as the crouched hull (MODES.md 12; `map crouch <name>.map
<name>.bsp` does only that to a built map, and `map info` says whether a map has it: the zone
refuses one without). The output is `assets/maps/built/<name>.bsp` plus `<name>.lit` (RGB
lightmaps). Both are committed; the `.prt` portal file is not.

`vis` runs on one thread for the same reason as `light`: it uses what the portals finished
before already know, so the order threads finish in changes the bytes. The first map with
real views showed it (the town, 2026-12-23: three runs on sixteen threads, three different
visibility lumps; GitHub's differed from ours in 12 of 92,034 bytes). One thread takes 27 to
38 s for the town against 3 s on sixteen; the other four maps are the same bytes either way.

`light` runs on one thread on purpose (2026-12-23). With sixteen it lays the lightmaps out in
the order its threads finish: two builds of the town on one machine differed in 60,859 of
286,944 bytes. With one, two builds on one machine are the same bytes (measured on all five
maps, through the whole of `map build`). Between machines the layout is the same and a few
light samples may not be: one of GitHub's runners baked the test room with 6 of its 4,896
samples 1 or 2 (of 255) away from the development machine's, and the next run, on another
runner, baked all five maps to the committed bytes (the ray tracer picks its arithmetic by
the processor). So CI compares a rebuilt map with the committed
one by `gm-tools map same --light-drift`: every lump but the lighting byte for byte, and the
lighting and the `.lit` within what another machine does (at most 1% of the samples, none by
more than 12). The committed `.bsp` is the map: a zone's hash is of those bytes, and nobody
needs to rebuild one to play. The cost of one thread is time: 6 to 80 s a map on the loaded
development machine against 1 to 6 s threaded. `-extra4 -soft` (sixteen samples a luxel, a
soft filter) replaced `-extra` the same day: a softer shadow edge, the same lightmap size.

The game's maps are generated, and the generator is the source: `map gen-arena`, `gen-town`,
`gen-dungeon` and `gen-vocab` write `assets/maps/src/<name>.map` (the 8v8 arena of Phase 3;
the town of Phase 6: a square under an open sky lit by the sun, houses, a market of 30 stall
tiles, 128 spawns; the tutorial dungeon of Phase 7, SKILLS.md 5; and the vocabulary's proving
ground, below). Each takes `--check`, which writes nothing and fails unless the committed
file is what the generator writes. `test_room.map` is kept by hand. See "Maps".

`map gen-props [--out PATH]` (default `target/maps/props.map`) writes a court with every
model of the scenery table standing in it with its row's colliders (LOOK.md 16.5): for
looking at the pack in the client and for the bench, not a game map and never committed.
`map build` it with `--out` beside it.

## Client flags

| Flag | Effect |
|---|---|
| `--map PATH` | BSP to load (default `assets/maps/built/test_room.bsp`; behind a person's front screens the title scene, CLIENT.md 2) |
| `--palette PATH` | 768-byte palette (default `assets/textures/palette.lmp`): for a map that carries its own pixels (`test_room`) |
| `--texture-tier base\|hi` | the world's tiles at 256 or at 512 a side, whatever the adapter is (CONTENT.md 15.2; the default: 512 on a GPU, 256 on a CPU adapter) |
| `--air auto\|full\|plain` | the map's air worked out by pixel or by vertex (LOOK.md 14.6; the default: by vertex on a CPU adapter) |
| `--bench N` | render N frames with the camera sweeping, print statistics, exit. Always uncapped and without vsync unless `--present` says otherwise |
| `--scene KEY --scene-pack FILE --film DIR` | headless and offline: a row of the scene table filmed with stand-ins ("The scenes' bench" below; `scripts/dev/scene.sh` is the way to call it) |
| `--no-vsync` | `AutoNoVsync` (Immediate, else Mailbox) |
| `--present MODE` | force `fifo`, `relaxed`, `mailbox` or `immediate` |
| `--max-fps N` | CPU-side frame cap in normal play (default 250, 0 = uncapped) |
| `--headless` | render offscreen, no window; used by CI |
| `--software` | force the software Vulkan adapter (lavapipe) |
| `--no-scenery` | the map's props are not drawn (LOOK.md 16): what they cost, by difference. A page of a dev build takes `?no-scenery=1` |
| `--stalls N` | headless and offline: N stalls open on the first tiles of the map's market, as a zone would tell them (LOOK.md 17.3): a market street to look at and to measure. With `--stall-boxes` (or `--no-scenery`) they are the boxes a stall was; `--stall-boxes` does the same to a zone's stalls |
| `--size WxH` | window or offscreen size (default 1280x720) |
| `--screenshot out.ppm` | headless only: write the last frame as a binary PPM |
| `--connect ADDR` | join a zone instead of playing offline (see Multiplayer) |
| `--cert PATH` | DER certificate of the zone, written by `gm-server --cert-out` (default `zone-cert.der`) |
| `--name NAME` | player name for the zone (default `$USER`) |
| `--build NAME` | preset build to ask the zone for: `ironclad`, `blade`, `frostweaver`, `shade` (default: the zone's default) |
| `--team N` | team 1 or 2 (default 0: the zone balances) |
| `--third-person` | offline and in a replay: start in the third-person viewport (`V` toggles there). In a zone the character's mode is the camera (MODES.md 2) |
| `--seconds N` | exit after N seconds and print the network statistics (scripted runs) |
| `--avatar FILE.gmm` | offline: wear this ingested model (how a creator previews one before uploading) |
| `--crowd N` | offline: N characters standing and walking around the start (benchmarks, `check-avatars.sh`) |
| `--crowd-dir DIR` | the crowd wears the `.gmm` files of DIR, one each, fetched through the model cache as if DIR were the hub |
| `--crowd-fx all\|none\|KIND,KIND,..` | offline, with `--crowd`: the crowd fights and draws these kinds of what a body in a fight draws, through the online frame's own effects (LOOK.md 13.6): `rings`, `shadow`, `wedge`, `slash`, `bolt`, `area`, `hit`. Each member's round of two seconds (the sword's blow, a cast and its bolt, an area under it, a blow landing on it) is a function of the frame's number and its index, so every run draws the same frames, one a sixtieth of a second of the fight. `none` draws the same bodies with none of it: the other half of a measure by difference (`check-look.sh`). A kind may begin at a frame, `area@120`: the first frame it is drawn in comes after the crowd's models are on the GPU, and the `bench:` line says what it took (`fx_first_frame= fx_first_ms= fx_after_ms=`: from its effects made to the next frame's, against the middle of the 30 frames after it). Not with `--crowd-state` |
| `--cache-dir DIR` | the model cache (default: the platform's cache directory + `gamengine/models`) |
| `--cache-mb N` | byte cap of the model cache on disk (default 2048, at least 16) |
| `--vram-mb N` | byte cap of models on the GPU (default 256) |
| `--start X,Y,Z,YAW` | offline: start here instead of at a spawn |
| `--hub ADDR --hub-cert PATH` | play through a hub: the screens (see "Playing: the screens"); with `--user`, `--password` and `--character` the same steps by themselves |
| `--settings FILE` | the settings file (default: `settings.toml` in the user's configuration directory, `gamengine/`) |
| `--offline` | walk the map offline even when the settings name a hub |
| `--ui-script FILE` | a script that clicks through the screens (docs/CLIENT.md 9): gates use it, a bug report can carry one |
| `--shots DIR` | with `--ui-script`: where the script's `shot NAME` lines write `NAME.png`, the frame the window showed (docs/CLIENT.md 9; "A stage per slot" below) |

Keys in a zone with a market: `B` opens a stall on the tile you stand on, `N` closes your stall;
the zone's answer is a toast.

Companions (COMPANIONS.md) follow and fight on their own; the tactical viewport that gave
them orders was removed on 2026-10-06 (COMPANIONS.md 6). The HUD
shows your health, stamina and focus, the squad with its orders, the creature being fought,
and what the zone says of encounters, loot and trials. `Escape` opens the menu (Quit is
there; `Q` no longer quits), `Enter` the chat line.

Default present mode is **Mailbox** (no tearing, no blocking) with the frame cap, not Fifo.
Reason, measured 2026-09-30 on Arch, X11, xfwm4 with compositing, RADV (Renoir): Fifo and
FifoRelaxed presented exactly one frame per second (every swapchain acquire hit its one-second
timeout) even with the window focused and the monitor awake, while Mailbox and Immediate ran at
thousands of fps. If Fifo works on your setup, `--present fifo` gives true vsync.

Bench output lines start with `bench:` (and `avatars:` when characters were drawn) and are
parsed by `scripts/check-perf.sh` and `scripts/check-avatars.sh`. When characters were drawn,
`bench: fx_frames= fx_tris_avg= fx_tris_max= fx_bytes_avg= fx_bytes_max= crowd_fx=` says what
the frames' effects (the renderer's one draw of them, shadows and rings included) drew and
uploaded, a frame's mean and its most, and which kinds the crowd fought with (`off` without
`--crowd-fx`); `--report` has the same `fx_*` since its last line (LOOK.md 13.6, read by
`scripts/check-look.sh`). `slowest_frame` is the index
of the frame behind `frame_ms_max`: a hitch at the start is a warm-up, one in the middle a stall.
With a crowd wearing models, frames count once every model is on the GPU. Frame times
in windowed mode are CPU-side (submit to submit) and, with vsync off, they track GPU throughput.
A headless frame ends by waiting for the GPU to finish it, and since 2026-12-24 the headless
bench says the two apart in one more line: `cpu_ms_*` (from the frame's start until its
commands are submitted: the processor's work) and `gpu_wait_ms_*` (from there until the GPU is
done), each as mean, median, 99th percentile and maximum, and `process_cpu_ms_avg`, the
processor time the process was given a frame (user and system time of all its threads from
`/proc/self/stat`, so the driver's too). The first two are by the clock and hold whatever
time the client was kept off a busy processor; the third does not. No gate reads the line
("The reference machine" below does).
A monitor in DPMS standby lowers iGPU clocks; wake it (`xset dpms force on`) before measuring.

Running from a terminal without a display (ssh, tty): set `DISPLAY=:0` to use the desktop
session's X server, or use `--headless`.

## Multiplayer (Phases 2 and 3)

One zone process, any number of clients and bots, QUIC on UDP (`docs/PROTOCOL.md`). The zone
loads `assets/content` (abilities and preset builds, `docs/MATRIX.md`) and sends it to every
client, so clients need no content files.

```sh
# terminal 1: the zone on the 8v8 arena. Writes its self-signed certificate for clients,
# prints a report every 5 s.
cargo run --release -p gm-server -- --map assets/maps/built/arena.bsp --listen 127.0.0.1:4433 --cert-out zone-cert.der

# terminal 2: fifteen duelist bots for a minute, four presets, alternating teams; they
# counter-pick (re-spec to whatever beats the enemy's aspects) every ten seconds
cargo run --release -p gm-bot -- --connect 127.0.0.1:4433 --cert zone-cert.der --map assets/maps/built/arena.bsp \
    --bots 15 --secs 60 --behaviour duelist --builds ironclad,blade,frostweaver,shade --teams 1,2 --counter-pick

# terminal 3: you, as a blade on team 1, in third person
cargo run --release -p gm-client -- --map assets/maps/built/arena.bsp --connect 127.0.0.1:4433 --cert zone-cert.der \
    --name pezo --build blade --team 1 --third-person
```

Controls online: mouse look, `WASD`, `Space` jump, **left click** primary, **right click**
secondary, **Ctrl** guard (hold to block, press to parry, whichever the build has), **1–4** the
actives (**Shift** is also active 1), **F1** the page of all the keys; in the arena alone **F5**
and **F2–F4** ask the zone
for preset 1 and 2–4 (applied at your next respawn), `Esc` releases the cursor, `Q` quits. The
camera is the character's mode's (MODES.md 2): a gun build looks from its eyes, the others
from behind the shoulder, where the shots go where the crosshair points (VOCABULARY.md 9).
In the action mode **Space** dodges while the kit's dash is ready and the primary pressed
again plays the next stage of its chain; in the gun mode **R** reloads and **1 2 3** take
the gun, the pistol and the knife in hand. In the RPG mode the pointer is free: a **click**
on a body targets it, on the ground walks there, **Tab** cycles the enemies in sight,
**1**–**6** are the kit (with a target, the body walks into range first), the **right
button** held turns the camera and the **wheel** moves it. Players are boxes coloured by team (blue own side, red the other), a white
nose box shows their facing, blocking bodies turn blue-ish, staggered or frozen bodies darken,
hasted ones brighten; corpses are flat grey, bolts small yellow boxes, area effects flat orange
discs. The window's title is the game's name; with `--report` (a developer's flag: it also
prints a line of numbers a second) it is the zone, the build, team and viewport, health,
stamina, mana, kills, deaths, interpolation delay, the correction count and fps, as every
window's was until 2026-12-24.

Server flags: `--content DIR` (default `assets/content`), `--default-build NAME` (default
`blade`), `--hz 64|20`, `--report-secs N`, `--ticks N` (stop after N ticks),
`--max-players N`, `--seed N`, `--friendly` and `--no-friendly` (whether the whole zone is
friendly ground, SKILLS.md 2.2; unsaid, a zone at the town's 20 a second is). The report line carries per-player UDP bytes/s in both
directions (from QUIC's own counters), snapshot payload bytes/s, tick timing, starvation, hits
and kills; the final report adds kills per team. `RUST_LOG=debug` shows joins, malformed
datagrams and connection ends.

Bot flags: `--bots N`, `--secs N`, `--behaviour wander|hunter|hold|duelist|skirmisher|...`,
`--builds a,b,...` and `--teams 1,2,...` (each cycled over the bots), `--counter-pick`, `--seed N`, `--map PATH` (the
bots predict against the same BSP). The summary prints bytes/s per bot, RTT, snapshot gaps,
reconciliation corrections, kills and the re-specs that happened.

A bot on foot that asks to walk and has not moved 6 u in a second is against something: it
sidesteps for half a second, hops, and a patrol picks a new heading (`Brain::move_check`,
2026-10-14, the director: "bots in arena are stuck, and often get stuck at obstacles"). A
vendor (`--stalls N`) walks to its own stall when one stands from before the restart, and
otherwise to the first tile of the market no stall stands on, as the zone's stall roster
says, not to tile `i * 2` of its own numbering (five sellers spawned one to a process all
walked to the first tile, 2026-10-14).

The zone accepts empty session tokens (`--open` behaviour) until the hub exists in Phase 4.
Clients trust exactly the certificate they are given; there is no insecure mode.

## Accounts, characters and zone handoff (Phase 4)

The hub (`docs/HUB.md`) needs Postgres. Any 14+ works; the hub migrates its schema at start.

```sh
# a database for development (Arch: pacman -S postgresql; initdb once)
createdb gamengine   # or any URL in DATABASE_URL

# terminal 1: the hub. Writes hub-cert.der (clients and zones trust it) and hub.key (persisted
# signing key, keep it). --wipe empties the database first.
cargo run --release -p gm-hub -- --database-url postgres://localhost/gamengine --listen 127.0.0.1:4400 \
    --cert-out hub-cert.der --key hub.key --zone-secret s3cret

# terminals 2 and 3: two zones under the hub (different maps are fine)
cargo run --release -p gm-server -- --map assets/maps/built/arena.bsp --listen 127.0.0.1:4433 --cert-out zone-a.der \
    --hub 127.0.0.1:4400 --hub-cert hub-cert.der --zone-id arena-a --zone-secret s3cret
cargo run --release -p gm-server -- --map assets/maps/built/test_room.bsp --listen 127.0.0.1:4434 --cert-out zone-b.der \
    --hub 127.0.0.1:4400 --hub-cert hub-cert.der --zone-id room-b --zone-secret s3cret

# terminal 4: you. The client's own screens make the account and the character. (With --character
# NAME --zone ID it enters with that character at once.) GM_TRAVEL_TO=room-b makes the T key ask
# for a transfer.
GM_TRAVEL_TO=room-b cargo run --release -p gm-client -- --hub 127.0.0.1:4400 --hub-cert hub-cert.der

# a bot that logs in, plays 4 s in arena-a, travels to room-b, plays on, logs out. A preset
# (--builds here, --build of gm-client) is made for a bot's account only: the first line makes
# the account, by an operator's hand (HUB.md 2.1), and it logs in from this machine only.
export GM_BOT_PASSWORD='at least 8 chars'
cargo run --release -p gm-hub -- --database-url postgres://localhost/gamengine --bot-accounts botko@bots.test
cargo run --release -p gm-bot -- --hub 127.0.0.1:4400 --hub-cert hub-cert.der --user botko@bots.test \
    --character Botko --zone arena-a --travel-to room-b --travel-after 4 --secs 12 --behaviour duelist
```

Zones started without `--hub` still run open (empty tokens, builds live for the session), which
is what the netcode tests use. `--public-addr` tells the hub where clients should connect when
the listen address is not routable. The zone secret (`--zone-secret` or `GM_ZONE_SECRET`) is
shared by the hub and its zones. Give it in the environment where others can list the
machine's processes (a command line is theirs to read); `scripts/dev/play.sh` makes a random
one per stack at its first start (`zone-secret` in the play directory, mode 0600) and passes it
so. A hub that listens beyond loopback does not count this machine's own programs (its zones
and bots, on loopback) in its login and zone-secret limiters (HUB.md 2).

**When the hub is lost (2026-12-24).** A zone ends by itself when its connection to the hub
ends (the hub stopped, crashed or restarted, or was not heard for ten seconds): it would
save nothing and report nothing from then on, and no hub that starts again knows it (HUB.md
2). A stack started by hand, `scripts/dev/play.sh start` (the LAN's), has no supervisor, so
this is what is seen there:

- **A player** is sent out of the game: the zone's last word (`zone stopped`) or a lost
  connection, and the login. Entering again fails while the stack is down (no zone is up,
  or no hub answers).
- **The operator**: `play.sh status` says whether the hub is up and prints each zone's
  last report, which no longer moves (it does not say that a zone's process is gone);
  each zone's log (`log/town.log` and its like in the play directory) ends with `the
  connection to the hub is lost (...): the zone ends`, and the hub's own log says why it
  went. What was played since each character's last save (at most half a minute) is lost
  with the hub, as before.
- **To bring it back**: `play.sh stop`, then `play.sh start` with the arguments it had
  (`--lan`). A `start` beside a hub that still runs does nothing; the zones do not connect
  again by themselves and nothing starts them one by one.

Until that day the zones stayed up without their hub and the stack looked alive: people
played on, nothing was saved, nobody could enter, and only the zones' logs said so (`hub
heartbeat failed`). No supervisor is built for the hand-started stack; `play.sh run` is the
watched form (the public instance, below), which starts the stack again whole.

Tests: `crates/gm-server/tests/handoff.rs` runs the whole trip (register → enter → travel →
logout) against a database named by `GM_TEST_DATABASE_URL`, which it **wipes**; without the
variable the test prints `SKIPPED`. A throwaway cluster for local runs:

```sh
initdb -D /tmp/gmpg -U gm --auth=trust && pg_ctl -D /tmp/gmpg -o "-k /tmp -p 54329 -c listen_addresses=''" start
psql -h /tmp -p 54329 -U gm -d postgres -c 'create database gm_test'
GM_TEST_DATABASE_URL='postgres://gm@localhost:54329/gm_test?host=/tmp' cargo test -p gm-server --test handoff
```

## Companions and the tutorial dungeon (Phase 7)

`docs/COMPANIONS.md` is the contract. A dungeon without a hub, with three recruits lent by
the zone:

```sh
cargo run --release -p gm-server -- --map assets/maps/built/dungeon.bsp --cert-out zone-cert.der \
    --squads --recruits ironclad,mender,frostweaver
cargo run --release -p gm-client -- --connect 127.0.0.1:4433 --build blade --third-person \
    --map assets/maps/built/dungeon.bsp
# or a headless leader that clears it by itself and prints what it got:
cargo run --release -p gm-bot -- --connect 127.0.0.1:4433 --cert zone-cert.der \
    --map assets/maps/built/dungeon.bsp --behaviour raid --builds blade --secs 420
```

Zone flags: `--squads` lets companions in with their commanders (a town does not);
`--recruits a,b,c` lends those preset builds to fill squad slots that hires left empty (the
tutorial only); a map that posts creatures (`gm_creature`) is a wild zone, and `--wild` makes
any map one; `--arrive-at-entry` starts every arrival at the map's spawns instead of where
the character logged out (dungeons); `--requires trial,trial` (with `--hub`) lets in only
characters that have passed one of those trials. A map with a row in `assets/content/raid.toml`
(the dungeon) is made new when it is empty (START.md 5, "Doors"); `--raid-empty-secs 0` keeps no
lost raider's place there: for a gate whose bots end their sessions and come again for a new
dungeon.

Hired avatars need a hub. An owner lists a character and goes offline; a leader hires from
the tavern and enters:

```sh
cargo run --release -p gm-bot -- --hub 127.0.0.1:4400 --hub-cert hub-cert.der --user owner@example.com \
    --password '...' --register --character Bulwark --builds ironclad --zone dungeon --list-for-hire 10 --secs 0
cargo run --release -p gm-bot -- --hub 127.0.0.1:4400 --hub-cert hub-cert.der --user you@example.com \
    --password '...' --character Marko --zone dungeon --behaviour raid --hire 3 --secs 420
```

`scripts/check-dungeon.sh` is the gate (offline, over a simulated network, a real zone, and
the load of sixteen leaders); `scripts/check-dungeon.sh --online` plays the whole story
through the hub against `GM_TEST_DATABASE_URL`: recruits first, then three avatars hired with
the coin of the first kill, then the gated zone.

### A newcomer, played by a bot (2026-12-24)

`gm-bot --body KEY` makes a character as the creation screen does (`BuildChoice::Body`: the
body's suggested spread, element and control style, no actives; `--mode action|rpg|fps` for
another style); `--builds` stays for the arena's and the town's bots, which are presets.
`--behaviour journey` plays it (`crates/gm-bot/src/journey.rs`): in the town a blow on a dummy,
the rack, a sparring master nobody else is fighting; when the hub has the pass it asks to
travel to `--travel-to` (`--travel-after` is the most it may take); in a dungeon the posts with
the lent squad (the raid brain), then the altar. An ask the zone refuses is written down and
walked past.

```sh
gm-bot --hub ADDR --hub-cert hub.der --user new@example.test --password '...' --register \
    --character Novak --body elder --behaviour journey --zone town --travel-to dungeon --secs 900
```

At the end it prints a `journey` line a zone and a `stage` line a stage: `passed`, `secs` (the
fight), `at` (since it came), `tries`, `own` (its part, per mille), `last_blow`, `wash`
(whether the pass asked for the wash, and had it), `opened` (the
cells the next reading had open), `unlocked` (what the zone said), `coin`, `kits`, `shot`
(what it was paid), `booked` (the hub has it), `why`.

`scripts/check-journey.sh` is the gate. It starts a hub, the town, the arena with the door
`play.sh` gives it and a dungeon a character; a Soldier, a Huntress and an Elder play side by
side (`--bodies all`: the eight), and as a player does: they give their squads no orders
(nobody has a key for one; until 2026-12-24 they did, and a squad sent in at sight cleared the
Antechamber before its Huntress had landed an arrow), and wash at the shrine; each step is judged on the hub's books and on those lines,
and the first that broke is named. A character may visit the dungeon twice (`TRIES`), fifteen
minutes and a fresh dungeon each: what it passed stays passed, as a person's would. A stage that
took more than two goes (verdicts heard, and one at least for a visit that ended before it) is a
failure with its number (`max_goes`). **A step whose package
is not merged is printed as SKIPPED with the package's name**, never left out: `WAITS` at the
top of the script lists them, and whoever merges one takes its word out. A budget missed at a
desk with more than two runnable threads a core is printed as LATE and fails nothing; on
GitHub's runners (`GITHUB_ACTIONS` says so), or with `STRICT=1`, nothing excuses it.

Since 2026-12-24 (GATE-2, after a review of what the gate could not see) others play beside the
three (`--cases`, and `--bodies none --cases pair` plays one alone), each for something that three who play alone and pass never show:

| Who | What it asks |
|---|---|
| `runner` | somebody who runs from the Gate's fight to the Hall's line: the Shield-bearer turns where his room ends, nobody of the fight is past the line, and the stairs take it to the town (COMPANIONS.md 9.4, CLIENT.md 4.7) |
| `dasher` | somebody in a hurry is held at the room after its own stage, and nothing is on the books (START.md 5, "In order") |
| `stands`, `sips` | two who must not pass: one stands in the Gate's fight, one stands there and drinks its kits (`--behaviour stands`, `sips`). Somebody else fights beside each and has the Gate; it is not theirs, and the zone says why |
| `tester` | "test, then commit": a point, the element and the style changed at the rack (`--behaviour test`, `gm-bot/src/tester.rs`), on the hub's books, and worn again at the next login; and with every fight behind it and no rite the arena is shut |
| `pair` | two new characters in one dungeon, one a stage ahead: each held at its own stage, the Gate standing again for the one behind, both with all four at the end |

And of each of the three: the Warden's fall binds nobody (the reading that first has it says
unbound), no `rite` is on the books that it did not ask an altar for, and once it is bound the
tester's changes are refused. A body that wrote no steps, or stopped before its last one, is a
failure. The bot's `build` line has what these read: `came_as` and `left_as` (the style, the five
attributes, the elements' bits), `changed`, `not_changed`, `warden_bound`, `bound_unasked`,
`called_back` (the stages whose creatures came back for it).

**A script asks no question through a pipe that ends early.** Under `set -o pipefail`,
`log | grep -q LINE` says no for a line that is there: `grep` leaves at the first match, the
writer is ended by SIGPIPE, and the pipe's status is the writer's. On a zone's log of 56 KB
with the line near its top it was 300 readings of 300, 7 and 16 of 300 with it further down.
Write `grep -q LINE < <(log)`; `scripts/check-scripts.sh` (the fast lane's lint job) names whoever
does not.

**A script asks before it takes a port (2026-12-26).** Whatever listens takes its ports with
`draw_ports NAME [N]` of `scripts/ports.sh`: the first of N in a row between 20000 and 32000
which `ss -Hltun` does not name and the run has not drawn already. Until then every gate took
`20000 + RANDOM % 20000` and asked nobody: 36 of 100 draws fell at 32768 and above, where the
system lends ports to outgoing connections, and a gate ended with "Address already in use".
`check-scripts.sh` names a script that draws one by chance; its self-test draws 200 times among
twelve ports of which another program holds four.

## Avatar models and the town (Phase 6)

`docs/MODELS.md` is the contract. A creator's loop needs no hub:

```sh
cargo run --release -p gm-tools -- model template --frame striker --out striker.glb   # the rig to start from
cargo run --release -p gm-tools -- model ingest --frame striker my-avatar.glb         # every violation, or my-avatar.gmm + preview
cargo run --release -p gm-client -- --map assets/maps/built/town.bsp --third-person --avatar my-avatar.gmm
```

With a hub (previous section; add `--models-dir DIR` to choose where the hub keeps models, the
default is `models/`):

```sh
# once: the first moderator (an existing account), who then lets accounts upload
cargo run --release -p gm-hub -- --database-url postgres://localhost/gamengine --grant-moderator mod@example.com
cargo run --release -p gm-tools -- mod uploads you@example.com --user mod@example.com --password '...'

# the creator: read the terms, certify, upload; then wear it on an offline character
cargo run --release -p gm-tools -- model upload --frame striker my-avatar.glb --user you@example.com --password '...' --certify
cargo run --release -p gm-tools -- model list --user you@example.com --password '...'
cargo run --release -p gm-tools -- model wear --character Pezo --model <id> --user you@example.com --password '...'

# the moderator: the queue, a look at a model, the decision, and later a takedown
cargo run --release -p gm-tools -- mod queue --user mod@example.com --password '...'
cargo run --release -p gm-tools -- mod fetch <id> --user mod@example.com --password '...'
cargo run --release -p gm-tools -- mod approve <id> --user mod@example.com --password '...'
cargo run --release -p gm-tools -- mod takedown <id> --code copyright --reason '...' --reference NOTICE-1 \
    --user mod@example.com --password '...'
```

`gm-tools` reads the password from `GM_PASSWORD` when `--password` is absent, and the hub from
`--hub`/`--hub-cert` (defaults `127.0.0.1:4400`, `hub-cert.der`).

The town as a zone, at the 20 Hz of slow zones, with a crowd:

```sh
cargo run --release -p gm-server -- --map assets/maps/built/town.bsp --listen 127.0.0.1:4435 --cert-out town.der \
    --hub 127.0.0.1:4400 --hub-cert hub-cert.der --zone-id town --zone-secret s3cret --hz 20 --max-players 160

# 100 distinct avatars at the budget ceiling, uploaded, approved and worn by avatar-000..099@bots.test
cargo run --release -p gm-tools -- model synth --count 100 --out /tmp/avatars
# (their accounts are bots', made by an operator first: HUB.md 2.1)
GM_BOT_PASSWORD=avatar-password cargo run --release -p gm-hub -- --database-url postgres://localhost/gamengine \
    --bot-accounts "$(printf 'avatar-%03d@bots.test,' $(seq 0 99))"
cargo run --release -p gm-tools -- hub seed-avatars --dir /tmp/avatars --count 100 --user mod@example.com --password '...'

# the bots stroll around the square; the first twelve open stalls
cargo run --release -p gm-bot -- --hub 127.0.0.1:4400 --hub-cert hub-cert.der --user 'avatar-{i}@bots.test' \
    --password avatar-password --character 'Avatar{i}' --zone town --bots 100 --stalls 12 --behaviour stroll --secs 120
```

`scripts/check-avatars.sh --online` does all of the above against `GM_TEST_DATABASE_URL` (which
it wipes) and checks the result.

## The browser client (Phase 8)

`docs/WEB.md` is the contract. The browser client is `gm-client` compiled to wasm; zones and
the hub accept browsers on a WebTransport listener beside their QUIC endpoint.

```sh
scripts/build-web.sh                         # fetches the pinned wasm-bindgen and wasm-opt, builds target/web/
(cd target/web && python3 -m http.server 8080 --bind 127.0.0.1)   # any static server; localhost is a secure context

# a zone with a web listener, and what a page needs to reach it
cargo run --release -p gm-server -- --map assets/maps/built/arena.bsp --cert-out zone-cert.der \
    --web-listen 127.0.0.1:4434 --web-info-out zone-web.json
cat zone-web.json     # {"url": "https://127.0.0.1:4434", "cert_sha256": "…"}
```

Open `http://localhost:8080/?connect=https://127.0.0.1:4434&cert=<the hash>&map=arena&build=blade&third-person=1`
(a zone directly: allowed because the default `config.json` marks the site as a development
one). Chromium on Linux needs `--enable-unsafe-webgpu --enable-features=Vulkan` for WebGPU;
without it the loader takes the WebGL2 build. Click the canvas to take the pointer; guard is
on `C` as well as `Ctrl` (a browser keeps `Ctrl+W`).

Through the hub: start `gm-hub` with `--web-listen ADDR --web-info-out hub-web.json`, start
the zones with `--hub … --web-listen ADDR`, and put the hub's address into the page's
`config.json`: `{"hub": "<url>", "hub_cert_sha256": "<hash>", "dev": false}`
(`scripts/build-web.sh --config FILE` copies one). The page then shows its login form. A
self-signed web certificate is valid for 13 days and its hash changes at every restart; for
anything but development pass `--web-cert PEM --web-key PEM --web-url https://name:port`.

Flags of both servers: `--web-listen ADDR`, `--web-cert PEM --web-key PEM`, `--web-url URL`
(the address to advertise), `--web-origin ORIGIN` (repeatable: the pages that may connect;
without it any), `--web-info-out FILE`. `gm-bot --web URL [--web-cert HEX]` runs bots through
a zone's web listener.

## Replays, aim statistics and moderation (Phase 9)

`docs/ANTICHEAT.md` is the contract. A zone records fights between players and reports when
started with `--replay-dir`; it logs each client's aim numbers when it leaves.

```sh
cargo run --release -p gm-server -- --map assets/maps/built/arena.bsp --cert-out zone-cert.der \
    --replay-dir replays
# twelve bots whose view moves like a hand, four that aim by program
cargo run --release -p gm-bot -- --connect 127.0.0.1:4433 --cert zone-cert.der --map assets/maps/built/arena.bsp \
    --bots 16 --secs 90 --builds blade,frostweaver,shade,ironclad,blade,frostweaver,shade,shade --teams 1,2 \
    --behaviour duelist,duelist,skirmisher,duelist,duelist,duelist,skirmisher,skirmisher \
    --aim hand,sharp,hand,sharp,hand,sharp,lock,flick
cargo run --release -p gm-tools -- replay info replays/arena-*.gmr
cargo run --release -p gm-tools -- replay aim replays/arena-*.gmr --shots lock06
cargo run --release -p gm-client -- --replay replays/arena-*.gmr --follow lock06
```

In the viewer: `[` `]` change the player, `Space` pauses, `,` `.` step a tick, the arrows seek
5 s, `1`–`4` set the speed, `V` third person. In play, `F9`
reports the player under the crosshair.

Flags: `gm-server --replay-dir DIR [--replay-mb-per-hour N] [--min-trust N]`;
`gm-bot --aim brain|hand|sharp|lock|flick,... [--report-after SECS]`;
`gm-client --replay FILE [--follow NAME] [--from SECS]` (with `--headless --screenshot`).
Under a hub the zone uploads its replays and aim numbers, and a moderator works with
`gm-tools mod aim-report | replays | replay-get | reports | report | ban | unban |
reputation | adjust` (ANTICHEAT.md 7).

## Playing: the screens (Phase 10)

`docs/CLIENT.md` is the contract. A client that knows where its hub is needs no command
line: it shows a login screen, the account's characters, a screen to make one, and in the
game a menu (`Escape`: Resume, Travel, Settings, Keys, Leave, Quit) and a chat line
(`Enter`).

```sh
# a hub and two zones, as in "Accounts, characters and zone handoff"; --start-zone says where
# a character that has never been anywhere begins (default: the zone called town)
cargo run --release -p gm-hub -- --database-url postgres://localhost/gamengine --listen 127.0.0.1:4400 \
    --cert-out hub-cert.der --key hub.key --zone-secret s3cret --start-zone town
cargo run --release -p gm-server -- --map assets/maps/built/town.bsp --listen 127.0.0.1:4433 --cert-out town.der \
    --hub 127.0.0.1:4400 --hub-cert hub-cert.der --zone-id town --zone-secret s3cret --hz 20
cargo run --release -p gm-server -- --map assets/maps/built/arena.bsp --listen 127.0.0.1:4434 --cert-out arena.der \
    --hub 127.0.0.1:4400 --hub-cert hub-cert.der --zone-id arena --zone-secret s3cret

# you: the login screen. New account, a character, Play.
cargo run --release -p gm-client -- --hub 127.0.0.1:4400 --hub-cert hub-cert.der
```

Where the hub is can also be written down once, and the client then starts with no
arguments at all (from a menu entry, a file manager):

- in the person's settings (`~/.config/gamengine/settings.toml`, `%APPDATA%\gamengine\`):
  `hub = "127.0.0.1:4400"` and `hub_cert = "/path/to/hub-cert.der"`;
- or in a `client.toml` shipped beside the program (the same two lines; a relative
  `hub_cert` is looked for beside it): what a build for players carries.

With neither, the client says so on a screen and offers the offline walk. The settings also
remember the last email and character, the mouse sensitivity, the size of text and who is
ignored in chat; never a password. A run started without a terminal writes `client.log`
beside the settings. `Ctrl+V` pastes into a field (a password from a password manager).

In the browser the page's own form is the login (the browser can fill and remember it);
everything after it is drawn on the canvas. Chat: `/ignore NAME`, `/unignore NAME`.

A UI script plays the person (`--ui-script FILE`; one command a line: `wait screen NAME`,
`field LABEL`, `type TEXT`, `key NAME`, `click TEXT`, `dclick TEXT`, `expect TEXT`, `say
TEXT`, `where TEXT`, `sleep SECS`, `quit`), and fails with the line that waited in vain and
what the screen showed instead:

```sh
printf 'wait screen login\nclick #login.tab.new_account\nfield #login.account\ntype me@example.com\n' > walk.ui   # and so on
cargo run --release -p gm-client -- --hub 127.0.0.1:4400 --hub-cert hub-cert.der --settings /tmp/s.toml --ui-script walk.ui
```

## Possessions: the inventory, a stall, what is worn (Phase 11)

`docs/ITEMS.md` is the contract. In the game `I` opens the inventory (also **Inventory** in
the menu) and `E` the stall the body stands at. A sword is worn from the inventory; a worn
weapon adds to the damage of its own kinds and a worn armour takes from it, a place for half
of what its item's edge says.

Nothing drops items for a new world yet except a boss (ECONOMY.md 9), so an operator hands
things out with the hub's own program, on the hub's database, while the hub runs or not:

```sh
HUB="cargo run --release -p gm-hub -- --database-url postgres://localhost/gamengine"
$HUB --grant-coin Aldric 15000                           # 1 g 50 s, through the ledger (reason: grant)
$HUB --grant-item Aldric sword core/iron,frame/oak       # a made item; what the content knows, what the template has room for
$HUB --grant-item Aldric ball 10                         # a stack (MODES.md 11): onto the stack carried, up to its cap
$HUB --place Aldric town 200,-320,25 0                   # where an OFFLINE character stands when it next enters (x,y,z and yaw)
$HUB --audit                                             # the books in a line; exit status 1 when they are not sound
```

A stall is opened standing on a market tile (`B`; `N` closes it), filled from the inventory
(**Sell**: a price in gold and silver), and bought from by anybody who walks up to
it (`E`, **Buy**). A bot can keep one for a test:

```sh
GM_BOT_PASSWORD=keeper-password $HUB --bot-accounts keeper@bots.test    # a bot's account (HUB.md 2.1)
cargo run --release -p gm-bot -- --hub 127.0.0.1:4400 --hub-cert hub-cert.der --user keeper@bots.test \
    --password keeper-password --character Keeper --zone town --bots 1 --stalls 1 --sell-at ladder \
    --secs 900 --behaviour stroll --maps-dir assets/maps/built
# its log says where its stall stands ("stall stands ... x= y= z= yaw="); whatever it is
# handed that can be worn, and every stack, it lists at what the content says the thing is
# worth (docs/ECONOMY.md 12.2: a plain sword 18 silver, a bandage 1), the cheapest first;
# `--sell-at 120` lists everything at that one price, as the gates do
```

In a UI script the two keys are `key I` and `key E`, and the pages are called `inventory`,
`storage`, `price` and `stall`.

## People together: parties, channels, a trade, the tavern (Phase 12)

`docs/PARTY.md` is the contract. `P` (or the menu) opens the people: whoever is in the zone,
the party and who asked what; **Invite**, **Join**, **Decline**, **Remove**, **Leave**,
**Trade** (standing within 160 units of the other, who asks back), **Whisper**, **Tavern**.
The chat line knows `/p TEXT`, `/w NAME TEXT`, `/r TEXT`, `/invite NAME` and `/leave`. A
party is the hub's and holds from zone to zone; a member that left the game is let go of
after two minutes (`gm-hub --party-away SECS` for a shorter wait in a test). In a fight a
body's party does not change, and nobody who left a fight comes back into it.

A bot can be the other person:

```sh
export GM_BOT_PASSWORD='at least 8 chars'
cargo run --release -p gm-hub -- --database-url postgres://localhost/gamengine --bot-accounts ana@bots.test,bojan@bots.test
cargo run --release -p gm-bot -- --hub 127.0.0.1:4400 --hub-cert hub-cert.der --user ana@bots.test \
    --character Ana --zone town --behaviour hold --invite Bojan --secs 60
cargo run --release -p gm-bot -- --hub 127.0.0.1:4400 --hub-cert hub-cert.der --user bojan@bots.test \
    --character Bojan --zone town --behaviour hold --sociable \
    --trade-for 300 --secs 900
# --sociable: joins whoever invites, answers a party's line with "aye" and a whisper with
# "psst yourself"; --trade-for SILVER: offers the newest thing it carries and accepts when
# that much coin is on the other side
```

In a UI script the key is `key P`, and the pages are called `people`, `trade` and `tavern`.

## The public instance (2026-12-23)

`scripts/dev/cloud.sh` keeps one play stack on the internet for friends: the cheapest
Hetzner Cloud server (cx23, Debian 13), the page at `https://game.nimbus-development.hr/`.
It is `scripts/dev/play.sh` under another start: `play.sh run --public NAME`, as the user
`gm` from `/home/gm/gamengine`, the play directory in `/home/gm/.local/share/gamengine/play`
(the database, the hub's key, the zone secret, the bots' password, the logs). **Every account and character is in
that directory's Postgres: nothing in the scripts wipes it, and `--fresh` is never passed
there.**

```sh
scripts/dev/cloud.sh status       # the server, the firewall, the units, the certificate, the last dump, the zones, the accounts
scripts/dev/cloud.sh deploy       # build here (static musl binaries, the browser build), copy, dump, restart; the database is kept
scripts/dev/cloud.sh restart      # the stack stopped in order (zones save) and started again: about half a minute
scripts/dev/cloud.sh backup       # a dump now, copied to ~/.local/share/gamengine/cloud-backups on this machine
scripts/dev/cloud.sh logs town    # hub, town, arena, dungeon, http, run (what the supervisor saw die), keeper ...
scripts/dev/cloud.sh play give NAME   # play.sh on the server
```

What a public start differs in from `--lan` (play.sh `start --public NAME`):

- **Certificates.** Caddy serves the page and holds the name's Let's Encrypt certificate.
  The hub's and the zones' WebTransport endpoints use the same one (`--web-cert`, `--web-key`,
  `--web-url https://NAME:PORT`, WEB.md 2.2), so a browser needs no pinned hash and nothing
  ends after thirteen days. Caddy's files are readable by `caddy` only and the stack runs as
  `gm`: root's `/usr/local/sbin/gamengine-cert` copies certificate and key into the play
  directory's `tls/` (the key 0600 `gm`). The hub and the zones read their certificate at
  start and cannot reload it, so `gamengine-cert.timer` runs the copier every night at
  03:40 UTC and, **only when Caddy has renewed** (about every sixty days, thirty before
  the end), restarts the stack on the new one. `status` says until when the stack's
  certificate is good, whether the stack started after it, and what the hub's port answers
  with from outside.
- **Who gets in.** `--web-origin https://NAME`: sessions from that page only. The hub's own
  login limiter (10 a minute an address; `--lan` and a local stack pass 1000). The zone
  secret and the bots' password are the stack's random ones (`zone-secret`, `bots-password`
  in the play directory), and the bots' accounts log in from the server itself only (HUB.md
  2.1). `web` serves the page to Caddy on loopback and nothing
  else to the network (no page by address, no self-signed certificate). sshd takes keys only.
  A Hetzner Cloud Firewall (`cloud.sh firewall`, free) lets in 22, 80, 443/tcp, 443/udp, the
  game's eight UDP ports (24500 to 24507: the hub's QUIC and WebTransport, two a zone) and
  ping; ssh is not limited by address because the director's is not fixed.
- **Staying up.** `gamengine-play.service` runs `play.sh run`, which starts the stack,
  serves the page and then watches Postgres, the hub, the three zones and the page's
  server every five seconds. When one is gone it stops the rest and exits 1, and systemd
  (`Restart=on-failure`, after 10 s, then at growing pauses up to five minutes, without
  end) starts all of it again: the stack restarts **whole**, because a zone pins the
  certificate the hub made at its start and cannot return to a hub that started after it.
  What died is in the play directory's `log/run.log`, with the last forty lines of its
  log. Every five minutes the same loop brings back whoever of the town's people has
  gone (`play.sh revive`: the vendors and strollers live 23 hours, a session's day); they
  run in the stack's unit and stop with it. **A stop is in order**: the bots, then the
  zones, which get ten seconds to send their last saves, then the hub, then Postgres
  (`play.sh stop`; until 2026-12-23 the hub went with the zones and refused the saves of
  everybody online). systemd's stop is a TERM to `play.sh run`, which does exactly that
  and exits 0; a `play.sh stop` run by hand beside it leaves a mark, and `run` then ends
  well too, so nothing starts the stack again under a hub that is being stopped
  (`cloud.sh restart` starts it). A hub that dies takes the zones' unsaved half minute
  with it: they have nobody to save to. **Since 2026-12-24 a zone ends by itself when
  its connection to the hub is lost** (HUB.md 2: `the connection to the hub is lost: the
  zone ends` in its log, exit 1), so a zone that was only cut off from a hub that still
  runs is seen by this loop too (`gone: town`), where it used to stay up deaf with every
  process alive. Rejected: a unit a
  process (the zones cannot outlive the hub, above) and a timer for the people (bots
  started by a oneshot unit are either killed with it or left outside the stack).
- **Dumps.** `gamengine-backup.timer`: `pg_dump` (custom format) at 03:10 UTC into
  `/home/gm/backups/nightly`, seven kept; every deploy dumps first into `backups/deploy`
  (three kept); `cloud.sh backup` dumps into `backups/manual` and copies the file to this
  machine. **The dumps on the server protect against a bad deploy or a bad day, not against
  losing the server**: only a copy fetched with `cloud.sh backup` survives that (`cloud.sh
  down` refuses to delete the server until it has fetched one). Hetzner's own backups (a
  fifth of the server's price) and a storage box are not bought.

Restoring a dump (on the server, `cloud.sh ssh`; the stack is down while it runs, and
everything since the dump is lost):

```sh
D=/home/gm/.local/share/gamengine/play; export PATH=/usr/lib/postgresql/17/bin:$PATH
systemctl stop gamengine-play
runuser -u gm -- pg_ctl -D $D/pg -l $D/log/postgres.log -o "-k $D/pgsock -p 54330 -c listen_addresses=''" start
runuser -u gm -- pg_restore -h $D/pgsock -p 54330 -U gm -d gm_play --clean --if-exists /home/gm/backups/nightly/gm_play-DATE.dump
runuser -u gm -- pg_ctl -D $D/pg stop -m fast
systemctl start gamengine-play
```

A dump copied to this machine goes back with `scp FILE root@game.nimbus-development.hr:/home/gm/backups/`
first. The dump is of the hub's schema at its build: restore it under the build that made
it, or a newer one (the hub migrates at start).

The way back from a deploy that does not come up: the build before it is in
`/home/gm/gamengine.prev`, with the unit it ran under.

```sh
systemctl stop gamengine-play
rsync -a --delete /home/gm/gamengine.prev/ /home/gm/gamengine/
cp /home/gm/gamengine.prev/gamengine-play.service /etc/systemd/system/ && systemctl daemon-reload
systemctl start gamengine-play
```

A hub refuses a database that a newer build has migrated: when the deploy brought a
migration, put back the dump it took (`backups/deploy`) as above before the last line.

Measured on the server on 2026-12-23, nobody but the bots in the zones: a zone killed with
`kill -9` was noticed in 3 s, the rest stopped in 6 s more, systemd started the stack 10 s
later and it was up 6 s after that (25 s in all); a stop on purpose took 1.4 s with ten
bots in the town and eight in the arena, their saves all taken (the zones' last reports
0.1 s before the hub's); a dump is 115 kB. From outside: a password
login over ssh is refused, TCP 24500, 24510 and 5432 do not answer, the four WebTransport
ports answer with the name's certificate, and a headless Chromium registered through the
page, entered the town and took 587 snapshots in 30 s with no gap.

Not there: an uptime probe from outside that tells somebody, metrics, log rotation (the
logs start empty at every start of the stack; two months of running wrote 429 MB). The
people of the town are still bots with a session's lifetime; they become zone entities in
a later package. The public page's `config.json` still says `"dev": true`, as every play
stack's does: a link may carry a login, `connect=` or a UI script (WEB.md 5), which a site
for strangers must not allow. It is left because the probe above and the web gate's link
are that flow; turning it off wants a probe that fills the form and makes a character on
the canvas.

## CI gates locally

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings -D clippy::ignore_without_reason
scripts/check-budgets.sh && scripts/check-budgets.sh --self-test
scripts/check-binary-size.sh && scripts/check-binary-size.sh --self-test
scripts/check-perf.sh                 # windowed, real GPU
scripts/check-perf.sh --software      # what CI runs
scripts/check-netcode.sh              # 16 bots at 150 ms / 3% loss in turmoil, bytes/player/s gate, counter-pick
scripts/check-matrix.sh               # 8v8 arena: a dominant build is countered by re-speccing
scripts/check-swarm.sh                # 200 bots on one zone over real UDP: tick time, RSS, bytes (BOTS=32 for a smoke)
scripts/check-avatars.sh --gate-fps   # 100 distinct avatars in the town: fps, RSS, the cache cap (MODELS.md 11)
scripts/check-avatars.sh --software   # what CI runs: 48 avatars, 16 MiB cap, software Vulkan
scripts/check-avatars.sh --online     # hub + town zone + 100 bots wearing uploads + the client (needs a database and a display)
scripts/check-dungeon.sh              # a leader and three companions clear the tutorial dungeon; 16 leaders at once, and whether they ever opened the Gate's chest (COMPANIONS.md 14)
scripts/check-journey.sh              # new characters played by bots from creation to the arena's door, step by step (START.md 5; needs a database it may wipe, and psql)
scripts/check-dungeon.sh --online     # the same through the hub with hired avatars, loot, the trial and a gated zone (needs a database)
scripts/check-anticheat.sh            # aim statistics on known traces; a recorded arena: programs flagged, hands not; the replay reads back
scripts/check-anticheat.sh --online   # also through the hub: flags, replays, a report upheld, a ban, a trust-gated zone (needs a database)
scripts/check-web.sh                  # the browser build: sizes of both .wasm, QUIC and WebTransport clients in one zone
scripts/check-web.sh --browser        # also headless Chromium in a zone with 15 native bots, per build (--software: no GPU)
scripts/check-web.sh --browser --hub  # also login, 48 avatars through the browser's cache and a travel (needs a database)
scripts/check-screens.sh              # the screens as tests: every screen whole at every window size, every refusal in words
scripts/check-screens.sh --desktop    # also the windowed client on an Xvfb of its own: a cold start by UI script, then by real keys and clicks (xdotool)
scripts/check-screens.sh --browser    # also both browser builds: the page's form by the browser's own input, then the canvas screens
scripts/check-items.sh                # the gear term, the item content, the inventory and stall screens; with a database the hub and a zone with clients by hand
scripts/check-items.sh --desktop      # also a bot that keeps a stall, and a buyer through the windowed client: looks, buys, wears; then E and I from a real keyboard
scripts/check-items.sh --browser      # the same purchase in both browser builds
scripts/check-smithy.sh --desktop     # the smith's shop and the forge through the windowed client: iron and oak bought, a sword forged (needs a database; the items job runs it)
scripts/check-party.sh                # the split with people in it, the wire's two types, the people, trade and tavern screens; with a database the hub's parties and two zones with clients by hand
scripts/check-party.sh --online       # also two bots: a party in the town, the dungeon cleared together, the loot split by the hub
scripts/check-party.sh --desktop      # also the windowed client: a party by the page, its line and a whisper, a trade for what the other looted, a hire
scripts/check-party.sh --browser      # the same in both browser builds
scripts/check-sound.sh                # the patches, the mixer and the cues as tests; the walk and the arena fight rendered to WAVs on an Xvfb of its own and read (SOUND.md 7)
scripts/check-look.sh                 # the content checked and the committed bundle reproduced byte for byte, props and icons as tests, the armed crowd's draw cost (--gate-fps: on the real GPU)
scripts/check-look.sh --desktop       # also the windowed client: the inventory as a grid, the sword dragged onto its slot and worn, the tooltip, the hotbar read from --report (needs a database)
scripts/check-look.sh --browser       # the same in the WebGPU build, and its wasm against the cap
scripts/check-scenes.sh               # every scene filmed on the bench with one, two and five players, and the marks against the walls (SCENES.md 7; needs Pillow, no display and no database)
scripts/check-sound.sh --browser      # also both browser builds: the audio context running after a click, cues started, the same patch bytes as native (--software: no GPU)
```

`target/` grows without bound across sessions (`target/debug` reached 149 GB and filled the disk
once): `rm -rf target/debug/incremental` is safe at any time (a cache cargo rebuilds), and a
`cargo clean` between phases costs one full build.

`check-netcode.sh` runs the turmoil acceptance tests (`crates/gm-server/tests/netcode.rs` and
`counterpick.rs`) in simulated time and the real-UDP loopback test; all print per-bot and
per-zone numbers with `--nocapture`. `check-matrix.sh` runs the offline 8v8 matches of
MATRIX.md 11 (`crates/gm-bot/tests/arena.rs`).

**Tests that pass without asking anything (2026-12-24).** `cargo test` calls a test that
returns early passed, and says nothing of it. Two rules keep that out of the lanes:

- A test that needs a database gets it from `bots::database_url()`
  (`crates/gm-hub/tests/bots/mod.rs`). Without `GM_TEST_DATABASE_URL` it is skipped at a desk
  and **fails where `CI` is set**: a job that runs it has a Postgres. (The nightly dungeon job
  had none, and the companions' run was green in 0.00 s every night since 2026-10-15.)
- A test that is `#[ignore]`d says why, and which lane runs it instead; clippy holds the fast
  lane to that. They are:

| Ignored in the fast lane | Run by |
|---|---|
| gm-server `companions`: a solo player clears the dungeon with three hired avatars | nightly, the dungeon job (225 to 243 s there, four runs) |
| gm-server `dungeon`: a lone player with three companions, over the protocol | nightly, the dungeon job (12 s) |
| gm-server `counterpick`: the counter-pick pays (sixteen matches a side) | nightly, the matrix job (`check-matrix.sh`) |
| gm-ai `dungeon`: `every_starter_…`, two tests | nightly, the journey job (`check-journey.sh`, release) |
| gm-ai `dungeon`: `gate_tuning_matrix`, `own_part_…`; gm-bot `arena`: `round_robin`, `open_hands` | nobody: they print a table for whoever tunes, and judge nothing |

A gate is a script that a workflow runs: `check-smithy.sh` was in none until 2026-12-24.

**A test measures the game, not the machine (2026-12-24).** Three tests passed on GitHub and
failed in a quarter to a half of their runs beside a dozen builds (load 400 to 500), each for
an assumption about time that the test itself had made: a walk that went on for as long as the
hub took to answer, a sixth line of chat expected to be over a limit that gives one back every
two seconds, a practice begun within reach of whoever strikes first, a budget of two seconds by
the wall. What helped was never a longer wait: do in one go what must happen at once, steer
until the end instead of once, begin out of reach, take off what the machine kept
(`handoff.rs`, `Kept`), have a stand-in zone say that it lives (`bots::beats`).

**The client's size: the cap and the baseline.** `check-binary-size.sh` holds the release
client to two numbers: the cap (`[client] max_binary_bytes`, 14 MiB since 2026-12-25) and one MiB over
`ci/baselines/gm-client-size`. The baseline does not move by itself, so the growth of every
pull request since it was last written adds up against that MiB, and the one that crosses it
fails even if it added little. (On 2026-12-23 the baseline was 9,956,048 and main 10,390,792:
613,832 bytes left before the gate stops a pull request, 1,578,328 short of the cap.) A pull
request that needs the room moves the baseline deliberately:

1. merge `origin/main` and build the release client;
2. `scripts/check-binary-size.sh --update-baseline`, in the commit that grows the client;
3. say in the commit message and in the pull request what grew, by how many bytes, and why.

Two open pull requests that both move it conflict on that one line: the second merges main,
builds and measures again, and never picks a side by hand. Do not raise
`max_regression_bytes` to get through, and do not move the baseline for a growth nobody can
explain. The browser builds have caps and no baseline (`[web]`, `SIZES_ONLY=1
scripts/check-web.sh`); every client pull request reports what it adds to the native client
and to both of them.

## CI's binaries: fetched, not built again (2026-12-24)

The fast lane (`ci.yml`) builds the release client and both browser builds on every push to a
pull request and to `main`, to measure them. It keeps them now, with the servers beside them,
as three artifacts named by the head commit, for **three days**:

| Artifact | Made by | Holds |
|---|---|---|
| `client-SHA` | the `sizes` job, also when a size gate failed | `gm-client` |
| `web-SHA` | the `sizes` job | what a page serves of `target/web/`: `index.html`, `boot.js`, both `.wasm` with their glue, `assets/` |
| `servers-SHA` | the job `release servers and tools` | `gm-hub`, `gm-ingest-worker`, `gm-server`, `gm-bot`, `gm-tools`, `examples/clipboard` (the screens gate's) |

```sh
scripts/dev/ci-bin.sh 176 target/ci-176                    # a pull request, a pushed branch or commit, or HEAD
scripts/dev/ci-bin.sh HEAD target/ci-mine client           # the client alone (also: servers, web)
scripts/dev/stage.sh up  --slot 6 --bin target/ci-176      # and run, journey, web: the same --bin

# the gate scripts run target/release and target/web: in a worktree with no release build of its own
mkdir -p target/release && ln -sfn "$PWD"/target/ci-176/{gm-*,examples} target/release/ && ln -sfn ci-176/web target/web
SKIP_BUILD=1 SKIP_TESTS=1 scripts/check-items.sh --desktop
```

- An artifact is there as soon as its own job is done: ask before the tests have finished.
  Exit 3 means "not built yet", 4 "GitHub has none" (expired, the job failed, a run older than
  the artifacts), each with what to do about it.
- **What a pull request builds is its head merged with the `main` of that moment**, not the
  head. `DIR/BUILT-FROM` names all three commits. A stage plays the maps and content of
  `DIR/../..` when there are some there, so a directory under the checkout's `target/` plays
  that checkout's; when they are not the ones the binaries were built with, `ci-bin.sh` says so
  and names the merge that makes them the same.
- A directory holds one commit's binaries: another commit's are refused, and so is a directory
  with binaries that did not come from there. A new push is a new directory; `cargo clean`
  takes them all.
- The servers' job is not one of `main`'s required checks and no gate: a merge does not wait
  for it. It reads the cache the desktop gates write on `main` and writes none (the
  repository's 10 GB of cache are full). An upload that fails does not fail the `sizes` job.

Still built here: a debug build for the tests, and a branch that is not pushed.

## A stage per slot: the whole game, played by script, in pictures (2026-12-23)

`scripts/dev/stage.sh` is how a change to a screen, a map or a model is **looked at**: a
private copy of the play stack, the real windowed client driven through it by UI script,
and a 1920×1080 picture of every beat. It is `scripts/dev/play.sh` under another
directory and another block of ports (its `GM_PLAY_*` variables), so nothing of the
stack is written twice.

**The slot rule.** A slot `S` (0 to 99) is one person's or one agent's alone, and it is:
the directory `$GM_STAGE_ROOT/slot-S` (default `/mnt/nvme/gm-build/stage` where that disk
is, else `~/.local/share/gamengine/stage`), the ports `26000+20·S` to `26019+20·S` (hub,
hub's web listener, town, arena, dungeon with theirs, the page's server on the eleventh;
the stack's Postgres is a Unix socket inside the slot's directory, numbered with the
block's last port), and the X display `:1SS` (`:100+S`). Slots run side by side and beside
the play stack (ports 24500–24510, Postgres 54330), which `stage.sh` never names. Kill
nothing by name: `down` ends what the slot started, by its recorded pids.

```sh
cargo build --release                                      # once: the stack runs target/release
scripts/dev/stage.sh up --slot 6 --fresh                   # Postgres, hub, town, arena, dungeon, a few people: 8 s
scripts/dev/stage.sh journey --slot 6 --out shots/action-soldier                      # today's game, 48 pictures
scripts/dev/stage.sh journey --slot 6 --out shots/rpg-huntress --mode rpg --body huntress
scripts/dev/stage.sh sheet shots/action-soldier            # shots/action-soldier/sheet.png, names under the thumbnails
scripts/dev/stage.sh diff shots/before shots/after         # how much of each frame differs, and where
scripts/dev/stage.sh run --slot 6 --script mine.ui --out shots/mine   # one script of one's own
scripts/dev/stage.sh down --slot 6
```

| Command | What it does |
|---|---|
| `up --slot S [--bin DIR] [--fresh] [--people "GROUPS"]` | The stack on the slot. The town gets a stall keeper, Bojan, two strollers, and the arena four duelists (`--people` names other groups of `play.sh`'s `GM_PLAY_PEOPLE`; `""` nobody); the dummies, the smith and the sparring master are the zone's own. `--fresh` wipes the slot's accounts and characters. `--bin DIR`: another checkout's `target/release`; its maps and content are then played too (`DIR/../..`), and later commands on the slot use the same binaries. A directory `scripts/dev/ci-bin.sh` filled is one too ("CI's binaries" above). |
| `down --slot S`, `status --slot S` | |
| `run --slot S --script FILE --out DIR [--size WxH] [--settings FILE] [--name NAME] [--timeout SECS] [-- CLIENT ARGS]` | An Xvfb of the run's size on the slot's display, the client on the software GPU with no sound and a settings file of this run alone (the slot's hub in it; `--settings` gives another), playing `FILE` with `--shots DIR`. The pictures are packed after the run (the client stores them, 6 MB each) and each is checked: there, decodable, not one flat colour. The client's log is `DIR/NAME.log`. Exit 0 only when the script reached `quit` and every picture is good; a failure prints the script's line, the step it was in and what the screen showed. `-- --offline --map assets/maps/built/town.bsp` runs without a stack. |
| `journey --slot S --out DIR [--mode action\|rpg\|fps] [--body KEY] [--only "NN NN"] [--character NAME]` | The parts of `scripts/dev/journey/` in order, with what an operator does between them (below). A new account and character each time (`Sola175513`: body, mode, the time), so it runs again without `--fresh`. `--only "20 30" --character NAME` runs those parts for a character an earlier journey into the same `DIR` made. The lessons it has had (CLIENT.md 4.10) go with it from part to part (`DIR/scripts/taught`); a `run` of one script has none of them, so the first lessons are on its pictures. |
| `sheet DIR [--out FILE] [--cols N]` | A contact sheet (`DIR/sheet.png`), 480-wide thumbnails, four a row. |
| `diff DIR DIR...` | Per picture of the first directory: the share of pixels that differ from the same name in the others (a channel more than 8 of 255 apart) and the box around them. |
| `web --slot S --out DIR [--build webgl\|webgpu] [--bin DIR]` | The first beats in a browser build (`scripts/build-web.sh` first, or `--bin DIR` with a `web/` in it from `scripts/dev/ci-bin.sh`; Node 22 or later): the page's own form, a body, the build, the list, the town, the menu, in headless Chromium at a 1920×1080 page. `webgl` (the default) runs on Chromium's software GPU; `webgpu` on the machine's GPU, because the software GPU leaves a WebGPU canvas white in a picture of the page. A page's pictures are its driver's: `say shot NAME` in `journey/web.ui`, taken by `web-run.mjs --shots DIR` when it reads the line, so a `sleep` stands on both sides of each. |
| `place --slot S NAME ZONE X,Y,Z YAW`, `play --slot S ARGS...` | An offline character put somewhere (asked again for six seconds while the zone it left still holds it); `play.sh` on the slot (`give NAME`, `pass NAME STAGE` (the journey up to and with a stage), `rite NAME FORM`, `gm EMAIL`, `hub ARGS`, `psql ARGS`). |

**The journey** is small scripts, one a sitting of a player, that whoever changes a screen
edits with it: `10-arrive.ui` (login, new account, the creation screens by the lines of
`scripts/creation-steps.sh` with the pictures between them, the list, the first frame in
the town), `20-panels.ui` (inventory, equipment, stats, character, people,
menu, keys, settings, travel), `30-yard.ui` (the practice ground, the dummies, a blow), `35-master.ui` (a ring, the
Sparring Master and his three rounds in every style, the banner of the second move and the lesson
after it; there is no part 37 any more), `40-market.ui`
(a stall), `45-signpost.ui` (the card of the ways out), `48-door.ui` (a door that is shut says
why), `49-doors.ui` (in at the Dungeon's door and out by its stairs), `50-dungeon.ui` (the
lent squad), `54-gate-won.ui` (the Gate to its result's card, then its chest, the raid's key and the door to the Hall), `60-geared.ui` (after `play.sh
give`: things in the bag, a weapon worn), `65-rite.ui` (the rite at the town's altar),
`70-arena.ui` (the character's page after it, the travel list, the arena). `{EMAIL} {PASSWORD} {NAME} {MODE}
{BODY} {BODY_NAME}` are filled in; a line that begins `@rpg `, `@fps ` or `@action ` is
that mode's alone. `journey.conf` holds what an operator does before a part: `NN place
NAME ZONE X,Y,Z YAW`, `NN before NAME ZONE CLASS KEY=VALUE DIST [UP]` (in front of that thing of
the map, facing it, wherever the map has it: `scripts/dev/spot.py`; on a slot whose stack
plays a land as that zone, `land-stack.sh --journey`, the land's places, read from its
`land.gmlm`, 2026-12-27; `stage.sh before --slot S ...` does one by hand; spot.py takes the
first entity that matches, so on the land `gm_rack =` finds the City's rack, and the valley's
is named by its goal, `gm_goal key=rack`), `NN counter NAME KEEPER`, `NN play ARGS`, `NN sleep SECS`. Every part
names its steps (`step the inventory`): a widget that is gone fails the run with the line,
the step and the screen's words, thirty seconds after it was looked for. Pictures are
named `NN-what`, the part's tens first, so a sheet reads in the order played.

**Writing a script that does not flake** (CLIENT.md 9 has the commands):

- Wait for what the picture needs, then `shot`: `wait screen NAME`, `expect "text"`,
  `wait gone "text"`, `wait frames N`. A `sleep` is for the world (a stroller to walk in, a
  fight to begin), never for a screen. `shot` itself waits for models still loading.
- A beat of the fight is a burst, not a row of `shot`s (CLIENT.md 9.1): `press 1 0` then
  `shots 30 fb` keeps the press's frame and the 29 after it, none between (not `hold 1 0`:
  a hold ends only once a tick has read its key, so the burst after it begins a frame
  after the one that drew the ability's first tick; report T3 1.1); a `shot` comes
  at most every third frame (each line rests two, and a shot waits for its file). Read
  a beat's time off `fb.frames.tsv`, never off the picture's number: the frame rate
  follows the load.
- Wait on the game, not on the clock: `wait stance "Sparring Master" windup` before a
  Parry, `wait status front burn` before the Burning's picture, `wait bolt` before a
  bolt's flight. `dump` says every body drawn with its stance and statuses.
- Thirty Parries are `repeat 30` ... `end` with `shots 8 parry-{i}` inside (CLIENT.md 9.1),
  not thirty lines made by a program; a failure inside one names its file line.
- `click X` leaves the pointer on `X`: what is under it on the next screen lights up, and
  after 150 ms shows its tooltip. `pointer 4 4` before a `shot` puts it in the corner.
- `click` and `hover` find what is *called* that, or a row that begins with it and two
  spaces: `click sword` finds `sword  slash +3.6%` whatever the number is; `expect` takes
  any part of a text. `expect "0 of 30 points"` is also true of `30 of 30 points`.
- Two buttons of one name (the equipment's `Close` and the stats' beside it): the first
  drawn is clicked. `key Escape` closes whatever is up.
- The HUD's own lines (the objective, the bars) are drawn, not *seen*: `expect` finds the
  screens' widgets, the chat's lines and what the game says in its lanes (CLIENT.md 4.7:
  `#notice.prompt`, `#notice.toast.0`, `#notice.banner`). A name over a head is seen:
  `expect "Sparring Master"` finds the body's plate, and `dump` folds a plate drawn behind a
  window into that window's rows (report T3, 1.3).
  `expect #game.zone says "Town"` is how a script knows which zone it stands in (the zone
  is on the record once the body is in it; until 2026-12-24 the corner's words, `Town ·
  Esc`, which a frame of 1280×720 no longer draws).
- A character is where it quit (the zone saves it then: end with `quit`), and
  `place` moves it only while it is offline. The view starts the way it was placed (since
  2026-12-24, CLIENT.md 4.4; until then at the map's start angle): `look YAW [PITCH]` after
  entering is for another way. `hold W 0.3` walks about 90 units; a walk's end differs by a
  few units from run to run, a `place` does not.
- A zone lets nobody back whose fight there is not over ("the fight you left here is not
  over"): a part that quits in a fight is followed by `NN sleep 8` in `journey.conf`
  before the same zone is entered again.
- The zone picks an arrival's place (the Threshold has nine, in three rows): the walk away
  from it is a `go to` something of the map, never a key held so long. `go to` goes round
  nothing: what stands on the line ends it (a dummy on the way to the rack), and a part then
  begins with a `before` in `journey.conf`. (2026-12-26: 6 runs of 10 and 10 of 10 failed so.)
- In third person `look at` turns the body's line onto the target and the cross stands 24
  units to its right: an arrow goes to what the cross is on, and passes a dummy by when that
  is close behind it. Shoot one with open ground behind.
- A fight ends when `wait stance "NAME" dead 90` says so, and the player strikes until then:
  a squad whose leader only stands on his guard may not end it.
- An FPS build's hands take only what shoots, the arena asks for the rite, the dungeon's
  Gate attacks on sight: a journey meets the game's rules as a player does.

Measured on the reference machine (16 threads, a dozen agents building beside it, load
average 24 to 60; 2026-12-23): `up --fresh` 8.3 and 9.1 s (30.5 s with all of `play.sh`'s
people); eight journeys of 42 pictures 116 to 179 s, of which the client's seven runs
took 87 to 120 s (the software GPU draws 9 to 12 frames a second at 1080p
under that load; the rest is the packing, the eight seconds after the yard and the
operator's commands); the browser's six pictures 22 to 26 s (WebGPU, the machine's GPU) and
52 to 79 s (WebGL, software). A picture is 6,222,418 bytes as the client stores it and 0.4 to
1.3 MB packed; a journey's directory 44 to 52 MB. Ten runs of `20-panels.ui` for one
character: 120 of 120 pictures of the right screen; the panels, the HUD's frame and the
hotbar identical to the bit in all ten; what differed was the world behind them (0.07 to
1.67% of a frame: strollers, a breathing body) and the backdrop of the characters'
screen, which turns with the clock (32%). Ten offline runs of four pictures: forty files
of four hashes.

## The scenes' bench: any scene as a film, in one command (2026-12-26)

A scene is a row of `assets/content/scenes.toml` (docs/SCENES.md): marks for its cast, the
eye's stands, a timeline of beats. The bench plays any row offline, in any map, with
stand-ins for its cast, and writes what a watcher of the cast would see: no stack, no
database, no display. It is the real client (`gm-client --offline --headless --software`)
with the scenes' player a zone's client runs, and the cast is seated by the functions of
`gm_core::scene` the zone's runner uses. Its clock is stepped, never read: the same frames
on every machine and every run, so two rows, two casts, or a before and an after can be
compared picture by picture (`scripts/dev/stage.sh diff DIR DIR`).

```sh
cargo build --release -p gm-client -p gm-tools          # CARGO_PROFILE_RELEASE_LTO=off is enough for pictures
scripts/dev/scene.sh rite --map town                    # 1, 2 and 5 players, alone and with three companions each: six films
scripts/dev/scene.sh chest --map dungeon --at fixture:chest_hall --cast 1 --squads 3 --words "The Antechamber's key|2 silver"
scripts/dev/scene.sh door --map dungeon --at fixture:door_warden --cast 5 --squads 3     # twenty in the cast, the entity's own set of marks
scripts/dev/scene.sh rite --map dungeon --style fp --leave 1.0     # he leaves the watching a second after the call
scripts/dev/scene.sh chest --rows my-draft.toml --map town --at area:square:90 --hands touch --size 2340x1080
```

| Option | |
|---|---|
| `--map NAME` | a map of `assets/maps/built` (default `town`) |
| `--at ANCHOR` | what the scene is about: `fixture:KEY` (a `gm_fixture` of the map: its place, front, scale and the set of marks it names), `altar` (the map's altar: its stone, fronting where one stands at it; the default for a row about a post), `area:KEY[:YAW]` (the middle of a room), `X,Y,Z,YAW` |
| `--cast N`, `--squads K` | players (1 to 5) and the companions of each (0 to 3); without `--cast`: 1, 2 and 5, each alone and with three |
| `--set NAME` | a named set of the row's marks, in place of the one the anchor names |
| `--style fp` | the watcher's own camera is the first person's (it shows where a shot finds no stand, and after he leaves); otherwise behind his body |
| `--hands touch` | the way out as a phone draws it (a button), at a phone's scale |
| `--leave SECS` | he leaves the watching so long after the call: his own camera from then on, and the film's line says `AllLeft` |
| `--words 'A\|B'`, `--thing MODEL`, `--ink 0..5`, `--given R,G,B` | what the starter hands the scene: its `{0}` and `{1}`, the model of a `thing = "given"`, the opener's element, the colour of an `ink = "given"`. **At a fixture of the map, what is not said is what the zone hands there** (`gm-server`'s `scene_at`): a chest's key by its name, model and colour (the Warden's two are his red), a door's key and the name of the room beyond |
| `--points 'keyhole=-4,9,42;inside=0,0,14'` | the anchor's named points in its frame, in place of its kind's own (`points` of `fixtures.toml`) |
| `--rows FILE` | a `scenes.toml` played in place of the game's: a draft |
| `--size WxH`, `--step SECS`, `--fps N` | 1920x1080; the sheet's frames 0.25 s apart; the film 30 a second (`--fps 0`: the sheet alone) |
| `--out DIR`, `--bin DIR`, `--keep` | where (`target/scenes`); whose binaries (`target/release`, else `target/debug`); keep the film's frames |

In `DIR/KEY-MAP[-ANCHOR]-cNsK/`: `f0000.png` ... (a frame every `--step` seconds of the SCENE's
clock, from the call, a `lead` before the cast is put on its marks, to half a second past
the end), `times.tsv` (each frame's time and how dark the scene itself is there),
`sheet.jpg` (those frames on one sheet, each with its time), `film.mp4`, `bench.log`. The
client prints one line a film, which a gate reads (`scripts/check-scenes.sh`):

```
scene: chest cast 1+3: staged 4 of 4 (players 1 of 1) on the row's marks, shot 0 stand 0, cues 3, ended Done at 4.40, 21 frames
```

(`staged`: the bodies of the cast that stand on a place of the set, seated as the zone's
runner seats them: a place is taken when the floor is under it within a step and the
anchor is in sight from it; a body no place is left for keeps its own, as in the game, and
is not drawn for a watcher when that is near the anchor. `players`: how many of the players
have a mark. `the row's marks`: the set, by its name; without `--set` and without one named
by the anchor's entity, the first that seats the players here. `stand N`: which of the
shot's stands the eye took, `own eyes` when none saw the scene.)

What the bench is not: the zone. Who is held, what a scene gives, how it ends under danger
are the runner's tests (`gm-server`). What it does not draw: the map's own fires and
waters, props in hands, names. The map's doors and chests are drawn, and the one the scene is
about moves as the row says.

**The live film** is how a scene looks over a real connection:

```sh
scripts/dev/scene.sh --live rite --slot S                              # the Town's largest room, Action
scripts/dev/scene.sh --live chest --slot S --zone dungeon --area threshold --mode fps
scripts/dev/scene.sh --live rite --slot S --off 200,-160               # beside the middle (the Town's well stands in it)
```

It brings the slot's stage up if it is not (`stage.sh`, this checkout's `target/release`
servers and client), makes two new characters and a party of them in a room of the zone
(by the room's key), makes the first a game master, and has him press the GM page's button
for the row (Body tab, `gm.scene.KEY`: the zone plays the row before his body with whoever
of his party stands in the room: `GmOp::Scene`). The slot's display is filmed at thirty a
second and the scene cut out of it by its bars: `film.mp4`, `sheet.jpg`, `frames/`. The
second client, behind the first's window, leaves the watching after 0.6 s and keeps its
own pictures (`b-0-watching` to `b-4-after`); both clients' logs say what the zone told
them (`scene 3 (rite) begins at -0.35: 2 in the cast`, `left the watching`, `is over: Done
at 2.84`). About 90 s a film on the reference machine under load (two characters made, two
clients on the software GPU at 15 to 22 frames a second).

A client reads no content (its zone sends it the pack), so the bench is handed the rows by
`gm-tools scene-pack --out FILE` (the pack's scenes in the wire's coding, and the fixtures'
kinds in `FILE.kinds`), which
`scene.sh` runs first.

Measured (2026-12-26, a quiet six-core machine, software GPU, 1920x1080): the rite's film
(16 sheet frames and 113 film frames) in 20 s; a film's directory 18 MB (a frame about
1 MB packed, `film.mp4` 2.4 MB, the sheet 0.35 MB). On a four-core laptop 26 s.

## The reference machine: the director's own PC (2026-12-24)

The machine the game is played on is where its frames are measured: an AMD A10-7800 (four
threads, a 2014 processor), 23 GB of memory, an NVIDIA GTX 1060 6 GB (driver 550.163.01,
Vulkan), Arch Linux, two screens of 2560×1440. A slow processor and a decent GPU: what a
player has. The build machine's own iGPU is the other reference (`--gate-fps` in the gate
scripts, "the reference iGPU" in `budgets.toml`), and it is rarely quiet enough to measure on.

```sh
cargo build --release -p gm-client -p gm-tools --locked   # here; nothing is ever built on the PC
scripts/dev/reference-pc.sh status                        # its GPU, its load, whether anything of ours runs there
scripts/dev/reference-pc.sh run                           # copy, wait for a free GPU, measure, print the table
scripts/dev/reference-pc.sh run --bin DIR --tree DIR      # another build: its binaries, and the checkout whose assets it draws
scripts/dev/reference-pc.sh run --extra "--air plain"     # every scene with more client arguments: a variant to compare
MAX_LOAD=2 scripts/dev/reference-pc.sh run --wait 120     # also wait for a quiet processor (a nightly run)
scripts/dev/reference-pc.sh table DIR                     # the table again from a run's directory
```

**How a bench runs there without a window.** `gm-client --headless` renders into a texture
of its own on whatever adapter wgpu gives it; `--software` only chooses the adapter, so
nothing had to be untied. With no surface there is no window, no X connection, no settings
file read, no sound device opened and no log beside his settings. On the PC the only Vulkan
driver is NVIDIA's, which renders offscreen with no display server at all, so the adapter
is the 1060 (`bench: mode=headless adapter="NVIDIA GeForce GTX 1060 6GB" backend=Vulkan
device_type=DiscreteGpu`; the table refuses a row that says anything else). A headless
frame ends by waiting for the GPU to finish it, so its time is the processor's work and the
GPU's together, with no presentation and no vsync in it; since this date the bench also
says them apart (`bench: cpu_ms_*`, `gpu_wait_ms_*`, `process_cpu_ms_avg`: "Client flags"
above). What a headless bench does **not** draw: the HUD and the screens, a zone's effects,
and the window's presentation. A window on that machine would be on his screen or on an X
server of ours, which gets no GPU beside his: neither is done.

**What the script does.** From the build machine it copies the release client, `assets/built`,
`assets/maps/built`, `assets/textures`, a hundred generated avatars at the triangle ceiling
(`gm-tools model synth`, made here, kept in `target/avatars/100` as `check-avatars.sh` keeps
them) and itself to `~/gm-reference/` on the PC (`rsync` over SSH; the directory is 102 MB
after a morning's runs; `--delete` only inside `build/` and `avatars/` there), then runs its
other half there. The standard set, at 1920×1080 and at the size of his screen (read from
`/var/log/Xorg.0.log`, a file anyone may read; his display is never asked):

| Scene | What it is |
|---|---|
| town, arrival | where a newcomer first stands, in the Yard (`--start 0,-1632,40,90`); the camera turns once round in 1,080 frames |
| town, the Square | `--start 0,-420,40,90`, once round |
| dungeon, the Hall | `--start -520,0,-120,0`, once round |
| dungeon, the Warden's Chamber | `--start 1152,-380,-344,270`, once round |
| town, 48 bodies | the avatars gate's scene (`--crowd 48 --crowd-dir … --cache-mb 32`): 48 distinct avatars of 8,364 triangles, 1,200 frames |
| town, 100 bodies | the same with 100: 836,400 triangles of bodies a frame |

Each scene is run once without being timed (the files come off the disk, the driver's
shader cache fills, the process's share of the GPU's memory is read five times a second
with `nvidia-smi`, and the last frame is kept as a picture, so that what was measured can be
looked at), then `--runs` times (three) with nothing reading over it. The table has the
median of the timed runs for each figure of the client's `bench:` lines, the 99th percentile
with the runs' lowest and highest, and the budgets beside them: `[client]` and `[avatars]`
`min_fps` (60), `[avatars] max_frame_ms_p99` (16 ms), `[client] max_rss_bytes` (200 MiB).
`--gate` makes a miss the script's exit status; by default it only says so. Everything is
kept under `target/reference-pc/TIME/` (`results.tsv`, `table.md`, the client's logs, the
pictures).

**His session comes first.** The rules the script keeps, and anyone who runs anything there:

- Nothing outside `~/gm-reference/` (and `~/gm-ai/` for the model-generation experiment).
  The client he plays is `~/Downloads/gamengine-client`, which only `play.sh push` writes.
  The driver's shader cache and anything a library would put in his home go to
  `~/gm-reference/xdg/` (`XDG_CACHE_HOME` and its kin).
- Never a `DISPLAY`, never his programs, no system package, no sudo. Nothing is built there.
- Before every scene the GPU is read (`nvidia-smi`, the busiest of five readings a second
  apart). More than 40 % busy, or less than 3 GB of its memory free: he is playing or
  rendering, and the run waits, looks again every three minutes (`POLL`), and after an hour
  in all (`--wait`) gives up, says what it saw and exits 3. `MAX_LOAD` adds the processor's
  one-minute load to that test; it is off by default because he works on that machine all
  day and a run would seldom start.
- One campaign job on that GPU at a time: an exclusive `flock` on
  `~/gm-reference/gpu.lock`, held for one scene at one size (seconds) and released between
  scenes, so that another job can take its turn (`flock -w 3600
  ~/gm-reference/gpu.lock nice -n 19 COMMAND` is all it needs). One reference run at a time:
  `~/gm-reference/run.lock`.
- Everything at `nice 19`. A client that does not end is killed after five minutes; when
  the run ends, however it ends, nothing of ours is left running (`status` says so: it
  lists every process whose program is under `~/gm-reference/`). The half on the PC says a
  word a second to the half that started it, so a lost connection ends it and its client
  within seconds (tried with `kill -9` of the local `ssh` in the middle of the hundred
  bodies: client gone, lock free, cache empty 3 s later).
- Removal: `rm -r ~/gm-reference` on the PC, by hand. The script writes nowhere else.

Reviewed by Gemini (2026-12-24, the script alone): eight findings. Taken: what is left at
the end is found by its program's path and ended, then killed; a client past its five
minutes is killed if asking does not end it; temporary files go to `~/gm-reference/tmp`
(`TMPDIR`); the table's Python does not fall over a run without frame times or an empty
field; the cache's cap is checked before it is sent as an argument. Answered another way:
"emptying the cache at the end races another run" by `run.lock`, since the cache is emptied
for the next scene too.

**Reading the numbers.** He works on that machine (his own builds and programs), so its
four threads are seldom free, and at `nice 19` the client is the first to be put aside:
the table's last column but one says what the GPU held and what the load was when the scene
began. A median frame survives that; a 99th percentile and a maximum are upper bounds, and
the lowest of the runs is the nearest to the machine alone. `process_cpu_ms_avg` is the
processor time the frames were given, whoever else wanted the processor, and is the figure
to compare two builds by.

### Measured there (2026-12-24, main `aa2c79c8`: the air, the tiles, the 9,000-triangle bodies, the scenery drawn)

A quiet hour on that machine (load 0.9 to 1.8 of four threads; the owner's desktop held
1.2 GB of the GPU's memory and up to 8 % of the GPU), five timed runs a scene, this
branch's release client (main with the bench's new line; 11,045,232 bytes). Milliseconds:

| Scene | Size | fps | Frame: mean | median | p99 (the runs' lowest to highest) | max | To submit | GPU wait | CPU time | Peak RSS MB |
|---|---|---|---|---|---|---|---|---|---|---|
| town, arrival (35 props drawn) | 1920×1080 | 2,388 | 0.42 | 0.41 | 0.77 (0.54 to 0.79) | 2.45 | – | – | – | 156.6 |
| | 2560×1440 | 1,497 | 0.67 | 0.63 | 1.14 (1.00 to 1.47) | 2.67 | 0.09 | 0.53 | 0.13 | 158.7 |
| town, the Square (18 props) | 1920×1080 | 2,403 | 0.42 | 0.41 | 0.70 (0.51 to 0.90) | 2.48 | 0.08 | 0.32 | 0.10 | 158.4 |
| | 2560×1440 | 1,466 | 0.68 | 0.64 | 1.46 (1.30 to 1.60) | 2.77 | 0.09 | 0.53 | 0.14 | 158.6 |
| dungeon, the Hall (14 props) | 1920×1080 | 2,482 | 0.40 | 0.39 | 0.75 (0.72 to 0.85) | 2.50 | 0.08 | 0.31 | 0.10 | 154.8 |
| | 2560×1440 | 1,550 | 0.65 | 0.60 | 1.34 (1.12 to 1.69) | 2.74 | 0.09 | 0.51 | 0.12 | 154.5 |
| dungeon, the Warden's Chamber (8 props) | 1920×1080 | 2,627 | 0.38 | 0.36 | 0.77 (0.74 to 0.92) | 2.38 | 0.07 | 0.29 | 0.09 | 154.5 |
| | 2560×1440 | 1,712 | 0.58 | 0.56 | 1.27 (1.04 to 2.17) | 3.22 | 0.07 | 0.48 | 0.10 | 155.1 |
| town, 48 bodies (401,472 triangles of bodies) | 1920×1080 | 741 | 1.35 | 1.31 | 2.06 (1.82 to 4.15) | 4.79 | 0.75 | 0.53 | 0.82 | 171.2 |
| | 2560×1440 | 512 | 1.96 | 1.86 | 3.70 (2.41 to 6.28) | 6.45 | 1.01 | 0.84 | 1.06 | 171.3 |
| town, 100 bodies (836,400 triangles of bodies) | 1920×1080 | 375 | 2.67 | 2.64 | 3.35 (3.30 to 3.63) | 6.06 | 1.80 | 0.82 | 1.89 | 174.8 |
| | 2560×1440 | 317 | 3.16 | 3.13 | 4.80 (3.56 to 6.47) | 7.57 | 1.99 | 1.11 | 2.11 | 175.9 |
| **Budget** | | **≥ 60** | (16.7) | | **≤ 16** | | | | | **≤ 209.7** (200 MiB) |

("To submit" and "GPU wait" are the median frame's two parts by the clock: the processor's
work until the frame is handed to the GPU, and the wait until the GPU has finished it. "CPU
time" is the processor time the process was given a frame, all its threads.)
The first row is of the first quiet sitting, an hour earlier, with the scenery branch's
client as it merged (`f013c8804ca5`, which has no parts in its bench): when this client's
turn at that scene came, the owner's desktop had 39 % of the GPU and the row read 1,330 fps,
a median of 0.61 ms and a 99th percentile of 3.30 ms (parts 0.18 and 0.39); the row under
it, minutes later, was not disturbed.

Every scene is inside every budget: the bare maps by forty times, a hundred bodies at the
triangle ceiling by six in the mean and by more than three in the 99th percentile. The
process holds 200 MiB of the GPU's 6 GB in every scene (the driver gives memory in blocks;
the models of a hundred bodies are 87.8 MB of it by the client's own count). The budget
with the least room is memory: 176 MB of 200 MiB with a hundred bodies. (The same town is
130.5 MB on the build machine's iGPU, `budgets.toml [art]`: NVIDIA's driver maps some
28 MB more into the process.)

**Who pays for a frame.** A bare map is the GPU's: the processor hands the frame over in
0.07 to 0.09 ms (0.09 to 0.14 of processor time, the driver's threads included) and then
waits 0.3 ms at 1920×1080 and 0.5 at 2560×1440 for the picture to be filled. A crowd is the
processor's: a hundred bodies take the A10 1.8 to 2.0 ms to pose, shadow and submit (18
microseconds a body: the bones, the nine traces under each, a draw call each) and add 0.5 ms
to the GPU's wait (5 microseconds a body for its 8,364 triangles). On this machine the 1060
is never the limit; the A10 is the limit of how many bodies are in view, and of nothing
else a bench draws. (What else the processor does in a played frame, the zone's messages,
the prediction, the HUD, the sound, is not in a bench.)

The first quiet sitting, an hour earlier with the scenery branch's client as it merged
(`f013c8804ca5`, no parts in its bench), agrees: the Square 2,349 fps, the Hall 2,494, the
Warden's Chamber 2,564, a hundred bodies 368 fps with a 99th percentile of 3.51 ms, at
2560×1440 319 fps and 4.09 ms.

What costs what, in that first sitting (load 0.7 to 2.4), as the median frame in
milliseconds at 1920×1080 (one variant after another, five runs each; main as it is twice,
to show what a sitting varies by):

| | As main | again | `--no-scenery` | `--air plain` | `--texture-tier base` | at 320×180 | at 2560×1440 |
|---|---|---|---|---|---|---|---|
| town, arrival | 0.405 | 0.404 | 0.371 | 0.434 | 0.393 | 0.132 | 0.618 |
| town, the Square | 0.411 | 0.406 | 0.355 | 0.415 | 0.391 | 0.161 | 0.647 |
| dungeon, the Hall | 0.384 | 0.390 | 0.349 | 0.396 | 0.380 | 0.140 | 0.644 |
| dungeon, the Warden's Chamber | 0.362 | 0.364 | 0.343 | 0.358 | 0.375 | 0.124 | 0.556 |
| town, 48 bodies | 1.340 | 1.286 | 1.239 | 1.313 | 1.296 | 1.092 | 1.853 |
| town, 100 bodies | 2.694 | 2.668 | 2.511 | 2.667 | 2.623 | 2.185 | 3.141 |

- **The size of the picture** is most of a bare frame: 0.13 ms at 320×180, 0.40 at
  1920×1080, 0.62 at 2560×1440, which is 0.13 ms and then 0.13 ms a million pixels. That
  part is the GPU filling the screen (the tiles with 8× anisotropy, the lightmap, the fog
  and the sky by pixel), and at his screens' own size it is three quarters of the frame.
- **The air** (LOOK.md 14): by pixel or by vertex is within 0.03 ms, in either direction
  (0.36 to 0.43 both ways). It costs this GPU nothing that can be measured.
- **The tiles** (LOOK.md 15): 512 or 256 a side is 0.01 to 0.02 ms, in either direction,
  and 3 MB of process memory (156.6 against 153.6 MB in the town).
- **The scenery** (LOOK.md 16; 8 to 35 props drawn in these views, 10,269 to 44,723
  triangles, 3 to 19 draws): 0.02 to 0.06 ms a frame on the bare scenes.
- **A body** at the ceiling is 20 microseconds whatever the size of the picture (a hundred:
  2.19 ms at 320×180 against 0.13 bare), and a hundred of them are most of their frame
  (2.3 of 2.7 ms at 1920×1080).

**The raised ceiling.** A hundred bodies wearing the eight official bodies in turn, the
bodies of before the campaign (`76f3ba0`: 344,628 triangles in the frame) against today's
(876,479), the same client, town and sitting, five runs each:

| Median frame, ms (fps of the mean) | Before: 3,446 triangles a body | Today: 8,765 | |
|---|---|---|---|
| 100 bodies, 1920×1080 | 2.03 (474) | 2.63 (380) | +0.60 ms |
| 100 bodies, 320×180 | 1.74 | 2.05 | +0.31 ms |
| 48 bodies, 1920×1080 | 1.19 (828) | 1.30 (741) | +0.11 ms |
| 48 bodies, 320×180 | 0.90 | 1.05 | +0.15 ms |

Two and a half times the triangles are three tenths more frame with a hundred bodies in
view and a tenth more with 48: 0.6 ms of the 16.7 a frame has. The 1060 and the A10 have
no objection to the ceiling.

The same pair once more with this branch's client, for the frame's parts, the owner at work
again (load 4.6 and 6.2, his own programs on a third of the GPU; five runs each, medians):
to submit 2.16 ms with either set of bodies, the processor time 2.19 against 2.26 ms a
frame, the GPU's wait 0.64 against 0.92 ms. The triangles are the GPU's to pay (0.3 ms for
a hundred bodies); the processor's part does not know how many triangles a body has.

**While he works on it.** Most of the day the machine is not quiet: his own builds and
programs, load 3 to 9.6 on four threads, and at times a third of the GPU and 2.3 GB of its
memory for his desktop. Measured in that state the same morning (three runs a scene, main `9f689165` and `aa2c79c8`): the bare
scenes' median frames 0.38 to 0.71 ms with 99th percentiles of 0.7 to 7 ms; a hundred bodies
2.9 to 3.5 ms in the median, 3.3 to 4.5 in the mean, and a 99th percentile anywhere from 5
to 33 ms, with single frames of 76 ms. That is the benches' `nice 19` standing behind his
compiler, not the renderer: the machine quiet an hour later is the table above. A game he
plays runs at his own priority and shares the four threads as an equal; what that does to
a fight is not measured by a bench (see what is not measured, below).

**Not measured**, and what would measure it: the frame of the game as played (the HUD and
the screens, a zone's effects, the wire, the sound thread, presentation to his screens): a
bench with a window needs his display. A recorded fight replayed without one (`--replay
FILE.gmr --headless` draws its bodies, its projectiles and the replay's own HUD) is the
next scene to add to the set. The old ceiling with a hundred *distinct* models (the gate's
generator makes only today's 8,364 triangles; the comparison above cycles eight bodies).
The browser builds on that GPU. Loading: the time from the program's start to the first
frame, which is where a slow processor shows.

**A nightly run** needs: the PC on at that hour and reachable (whether anything can wake
it was not looked at); a timer on
the build machine or a self-hosted runner there, since GitHub's runners cannot reach the
PC (`MAX_LOAD=1.5 scripts/dev/reference-pc.sh run --bin … --tree … --wait 120 --gate`,
with the shared release client of main); a place outside the repository where each night's
`results.tsv` is kept, and a rule to compare with (the median frame or `process_cpu_ms_avg`
a fifth over the median of the last seven nights; the 99th percentile against 16 ms only
means something on a quiet machine, which `MAX_LOAD` waits for and may not get: exit 3 is
"not measured", not a failure); and the owner's word that his nights are ours.

## Where the long code went (2026-10-15)

The four functions that had grown past a screen are directories or short chains now,
behaviour unchanged (CONTRIBUTING.md, "Functions and files"): the zone's loop is
`crates/gm-server/src/zone/` (PROTOCOL.md 7.1), the hub's handler `crates/gm-hub/src/hub/`
(HUB.md 8), a connection `net.rs` (`handshake`, `admit`, `greet`, `Client`), the model
reader `gm-ingest/src/source.rs` in stages (MODELS.md 4), and a bot's run `gm-bot/src/bot.rs`
(`BotRun`: `join`, then `tick`, `on_datagram`, `on_message`, `finish`). The longest
function left in these crates is a dispatcher's match.

## Maps

A map is Quake BSP: brushes for everything a body can touch (collision, the crouched hull,
the nav grid, visibility and the baked light all come from them) and point entities for
everything the game puts in it. The game's maps are written by generators in `gm-tools`
(`crates/gm-tools/src/town.rs`, `dungeon.rs`, `arena.rs`) with the helpers of
`crates/gm-tools/src/mapgen.rs`; a layout is changed by editing its generator, running
`gm-tools map gen-<name>` and `gm-tools map build assets/maps/src/<name>.map`, and
committing the `.map`, the `.bsp` and the `.lit` together. A zone and its clients must hold
the same `.bsp` (PROTOCOL.md: the zone's hash of it), so a rebuilt map is deployed to
servers, native clients and the page at once.

A face's texture is a **tile** (CONTENT.md 15): `assets/textures/textures.toml` lists them
and `base.wad` holds a stand-in for each, its span in units a side, which is what the
compilers and TrenchBroom read. `map build` passes `-notex`, so a built map names its
tiles and carries no pixels; the client draws them from the pack
(`assets/built/content/world/*.gmt`, made by `gm-tools art build`). A map whose
`worldspawn` has `"gm_embed_textures" "1"` keeps the stand-ins inside it and is drawn
from them (`test_room`). After a change to a tile: `scripts/art/build.py textures`,
`gm-tools wad make`, `gm-tools art build`, and every map that wears it rebuilt (its
stand-in is in no `.bsp`, but its span is).

CI (`assets` job) holds the committed files to that: `map gen-* --check` (the `.map` is its
generator's output), `map build` into a scratch directory and `map same --light-drift`
against the committed `.bsp` and `.lit` (above), and `map check` on every built map.

### The vocabulary (2026-12-23)

`assets/maps/src/gamengine.fgd` defines every class; the parser keeps any key
(`gm-bsp/src/entity.rs`). Who reads what:

| Class | Keys | Read by | For |
|---|---|---|---|
| `worldspawn` | `wad`, `light` (the least light), `_minlight_color`, `_sunlight*`, `_dirt`, `_bounce` (ericw-tools `light`); `gm_sky_zenith`, `gm_sky_horizon`, `gm_sun_color`, `gm_fog_density`, `gm_fog_color` (`"r g b"` bytes; density per unit); `gm_ambience` (a kind of air, `none`, or kinds with commas, each whole: SOUND.md 3.3; today's `wind`, `murmur`, `drone` are kinds); `gm_music` (a piece's name or `none`), `gm_danger` (a round and its notes, `"danger-8 D2 A2 C2"`) (MUSIC.md 11) | `light`; `Bsp::atmosphere()` for the client; the client's sound | the bake; the drawn sky, sun and fog (LOOK.md); the air's sound |
| `light` | ericw-tools' keys | `light` | baked only: pair each with what makes it (`gm_flame`, a torch `gm_prop`) |
| `info_player_start` | `angle` | zone, client (offline start, the crowd gates' anchor), bots | a spawn for any team |
| `gm_spawn` | `team` (0 any, 1, 2), `angle`, `first` (1: a new character's first spawn) | zone, bots | spawns |
| `gm_creature` | `creature`, `encounter` (`name#2` is another post of trial `name`), `angle` | zone, `gm-ai`, bots (`Bsp::creature_posts()`) | posts |
| `gm_stall_grid` | `cols`, `rows`, `pitch`, `tile`, `angle`, `base_x`, `base_y` | zone, bots (`Bsp::stall_grids()`) | the market: `origin` is the centre of the first tile, at most 512 tiles a map |
| `gm_forge`, `gm_shrine`, `gm_campfire` | `gm_forge`: `angle` | zone and client (`Bsp::forge_posts()`, `Bsp::points()`) | the smithy (whose anvil sounds in bouts: SOUND.md 3.3); `E` cleanses; rest |
| `gm_area` | `key`, `size` (`"X Y Z"`, a box about the origin), `practice` (1), `friendly` (1: friendly ground, SKILLS.md 2.2), `fog_density`, `fog_color`, `music` (`holy`: the choir while the eye is inside, MUSIC.md 8.1), `ambience` (the kind of air inside the box, laid over the map's by the depth inside it, the larger box first) and `ambience_band` (the units of depth it comes in over: 512, 16 m, when left out; a door 192) (SOUND.md 3.3) | zone (practice, the journey's order), client (the corner's label `place.<key>.name`, the fog, the order), bots | places; one whose `key` is a journey stage's is that stage's room: its creatures keep to it, a `gm_fixture` names it as the room its party stands in, and on a map WITHOUT fixtures its box is a wall to who may not enter yet (START.md 5, "In order"; no map of the game is such a one since the dungeon has doors). It reaches from wall to wall at every way in, floor to ceiling, and overlaps no other stage's (`gm-ai/tests/maps.rs`) |
| `gm_goal` | `key`: a stage's key, `to:<zone>`, or a place of interest | client (the marker), zone | where to go; the area a stage's goal stands in is its room when no area bears the stage's key (the altar's) |
| `gm_altar`, `gm_rack` | `gm_rack`: `family` | zone and client | the rite; a weapon to try |
| `gm_fixture` (2026-12-25) | `key` (its name, unique in the map), `kind` (a row of the content's fixtures), `angle`, `scale` (1), `room` (the `gm_area` its party stands in), `marks` (a named set of a scene's marks, for a place with little room); a chest: `encounter` (the fight that guards it), `opens` (the `key` of the door its key is for) | `Bsp::fixtures()`, `gm_bsp::fixtures::placed`: the zone (`zone/fixtures.rs`), the client's prediction and the bots (`gm_net::client::ClientState::set_fixtures`), the offline harness of `gm-ai`, the scenes (START.md 5, "Doors") | a door or a chest: a thing with a state and parts that move. A door's origin is the middle of its sill on the plane it shuts, `angle` the way on (its party stands behind it); a chest's the middle of its footprint, `angle` its front. A fixture's place among the map's `gm_fixture`s is its number everywhere. **No brush stands for one**: what of it is solid, and when, is its kind's. The dungeon's generator derives every one from its rooms and stairs (`DOORS`, `CHESTS` in `dungeon.rs`): four doors, each in the mouth of the stair that leaves a room, and four chests, each by the door its key is for |
| `gm_travel` | `to` (zone id), `radius` (96) | client (`Bsp::doors()`) | a door: the prompt at it, and `E` goes through (CLIENT.md 4.7). A `gm_goal` `to:<zone>` is one too where no `gm_travel` leads to that zone |
| `gm_sign` | `text` (a words key), `angle` | client (`Bsp::signs()`) | a signpost's words |
| `gm_camera` | `name` (`title`, `creation`), `angle`, `pitch` (positive down), `zoom` (the game's field of view divided by this; 1), `to` + `secs` (a drift there and back) | client (`Bsp::cameras()`) | the front screens' views |
| `gm_stage` | `name` (`creation`), `angle` | client (`Bsp::stage(name)`) | where a shown body stands |
| `gm_flame` | `size` (a torch's is 1) | client (`Bsp::flames()`) | a drawn fire; of size 1.5 and over a fire that sounds (SOUND.md 3.3: keep torches at 1) |
| `gm_prop` | `model`, `angle`, `scale`, `tier` (`detail`), `when` (`open:<zone>`, `locked:<zone>`, `passed:<key>`, `unpassed:<key>`) | client (`Bsp::props()`) | static models: "Props" |

Brush entities: `func_group`, `func_detail`, `func_detail_wall`, `func_detail_fence` and
`func_detail_illusionary` are merged into the world by the compiler. Nothing else is: the
game draws, traces and walks BSP model 0 alone, so a `func_wall`, a `func_illusionary` or
the old `gm_zone` brush compiles to a model nothing reads, and `map check` refuses it. A
brush textured `sky_day` is sky: it lets `_sunlight` in and is not drawn as a wall. Faces
textured `clip`, `skip` or `trigger` are never drawn.

### Props: collision and shadow are brushes

A `gm_prop` is drawn and nothing more. What makes it solid, and what shadows the ground
under it, are brushes the generator writes beside it (`Map::prop` with its `Collider`s), so
the mover, the crouched hull, projectiles, the camera and the nav grid need no notion of
props. What each kind compiles to, measured with the pinned ericw-tools 2.0.0-alpha11 and
held by `crates/gm-bsp/tests/vocab.rs`:

| `Solid` | Brush | Point hull (projectiles, sight) | Standing and crouched hulls | Baked shadow |
|---|---|---|---|---|
| `Shadowed` (a barrel, a stall) | `func_detail_wall`, texture `trigger` | solid | solid | yes |
| `Plain` | `func_detail_wall`, texture `skip` | solid | solid | no |
| `Clip` (a low fence, a bush) | world brush, texture `clip` | empty | solid | no |
| `ShadowOnly` (a banner, a tree's crown) | `func_detail_illusionary` with `_shadow 1`, texture `trigger` | empty | empty | yes |

**A solid prop's core** (2026-12-23; unseen since 2026-12-24). While no client drew
scenery, nobody was to walk into a thing nobody saw: a generator wrote a solid model's own
box as a plain brush, seen, inside the model, *in the place of* the row's `shadowed` box
(written inside that box as well it has no faces, solid within solid, and nothing is
seen: the town's first captures with props showed shadows and no barrels). The client
draws the models now (LOOK.md 16), and an open thing (a rack, a table, a cart) showed its
core between its legs: both generators have a switch, `SCENERY_IS_DRAWN`
(`dungeon.rs`, `town/props.rs`), and with it on a core and a stand-in wear `trigger`:
the same brushes, unseen, as solid and as shadowing as before. Turning it changed no nav
node of either map (`map check`). A `detail` prop is not drawn by every client (a phone,
LOOK.md 16.3) and has no collider for that reason (CONTENT.md 14.4).

Not `func_detail` textured `skip`: it is solid and unseen, and it cuts a hole in the floor
it stands on. `trigger` faces take no lightmap. Rules of thumb the nav grid sets (32 unit
cells, an 18 unit step): leave 64 units between two colliders or let them touch; a top of 18
or less is walked over; a flight of steps runs at least twice its rise (`Map::stairs_x`
refuses a steeper one).

### The helpers (`mapgen.rs`)

`Map::new`, `comment`, `worldspawn(name, &Bake, &Air)`, `finish`; brushes `boxb`, `obb` (a
box turned about the vertical), `convex`, `ramp_x`, `ramp_y`, `gable_x`, `gable_y` (roofs),
`stairs_x`, `stairs_y`, `tile`; `entity` and `brush_entity`; and one for each class above:
`light`, `fire` (a light and its flame), `spawn`, `spawn_first`, `area`, `goal`, `altar`,
`rack`, `travel`, `sign`, `camera`, `stage`, `prop`. World brushes and entities may be
written in any order. `gen-vocab` uses every one of them: `assets/maps/src/vocab.map` is a
small court nobody plays in, compiled and committed so that the tests can read back what the
compiler made of each.

### The town (2026-12-23)

`town.rs` and `town/` build one plan, drawn to scale before it was built; 32 units a metre,
north +Y, the well at the origin. What a new character meets lies on one line north from
where it arrives: the Yard's practice ground, a master's ring, the arch, the well, the
Dungeon Road and its gate.

| Place (`gm_area`) | Where (x, y) | What is there |
|---|---|---|
| `yard` (practice) | -704..704, -1728..-1216 | eight first spawns round (0, -1632); dummies at (-288, -192, -96; -1312); the Sparring Master `spar` (-512, -1344), who counts as every other does (START.md 5); the rack (288, -1328); the crouch course in the south-west corner |
| `range` (practice) | 448..704, -1216..-704 | the lane runs from the firing line at y -1600; dummies `range` at (496, -1344), (576, -1088), (656, -832), side by side so that none hides the next |
| `yard_ring` | -704..448, -1216..-640 | the masters `yard` (0, -896), `yard#2` (-336, -896), `yard#3` (320, -896) |
| `square` | -512..512, -448..448 | the well, 128 spawns, `info_player_start` (-320, -256) facing 30, the altar (-432, 368) under the Bell Tower, the tavern's door at (304, -448) |
| `smithy` | -960..-512, -224..224 | `gm_forge` (-800, 64) facing east, the smith (-640, -32) |
| `market` | 576..1600, 224..1056 | the stall grid: 6 by 5, first tile (656, 304), keepers facing south |
| `dungeon_road` | -288..160, 448..1248 | `gm_travel` to the dungeon at (0, 1184) |
| `arena_road` | 512..1760, -160..160 | `gm_travel` to the arena at (1696, 0), before the portcullis |

- **A post of a trial stands outside every practice box** (a practising body passes no
  trial): a test in `town.rs` holds it for the posts named `yard`. **`spar` is the exception**:
  he stands inside the practice ground and is a post of the trial all the same since 2026-12-25
  (`TrialDef::creature`, START.md 5). A body practises only when it asks to at the rack, so who
  comes to him from the dummies passes; who practises is told by him that it proves nothing.
  The masters strike nobody first (`sight = 0`), so every way through the Yard is free.
- **Nobody walks through a gate**: a clip closes each mouth and the travel's prompt stands
  in front. The south gate is shut.
- **A signpost is a `gm_sign` an arm**, all at the post: `text` the words key of the place
  (`place.smithy.name`), `angle` the way the arm points.
- **The models** are `town/props.rs`: colliders from `scenery.toml`, a core in each solid
  one. The Arena Gate's portcullis is two sets of three bays, `when` `locked:arena` (chained,
  down) and `open:arena` (raised): the client draws the one the character's journey says
  (LOOK.md 16.1). (2026-12-31, TB-222) `passed:<key>` draws a prop once the character has
  that trial or question on its journey (`Journey.passed`), `unpassed:<key>` while it has not,
  and for nobody's journey (offline, or before the zone has said it): a cloister's letter is
  two props, plain and lit (START.md 5). Each is a word, as `open` and `locked` are. A piece's
  table gives a model's row a fifth field, `when` (`gm-tools map gen-piece`); a prop with a
  `when` writes no collider and no shadow there, so nothing of it is in the world or in the
  baked light (a land's gate leaves make none either: `land/things.rs`).
- **What was brushes and is a model is both** (LOOK.md 17): the well's roof, the signposts,
  the lanterns, the two hanging signs, the anvil, the smith's tools, the long rack and the
  range's fence are built of the brushes they were, every face `trigger` (`unseen(..)`:
  solid, shadowing, not drawn), and `props.rs` stands the pack's model over them without a
  collider of its own. So the nav graph is what it was (3,916 nodes) and a model is scaled
  to its brushes, not the other way. A new thing of this kind in the town is written the
  same way only if something already stands on its ground; else it is a prop with its
  row's colliders, as the cart is. An unseen brush must be a detail (`m.detail`): one of
  the world cuts a hole in the floor under it.
- **Surfaces** are one table (`surf` in `town.rs`): new tiles are put in there.
- **What no eye reaches is `skip`** (`houses.rs`, `BEHIND`; the far slopes marked
  `unseen`): solid, undrawn, no lightmap. Drawing it cost 0.5 MB. Whoever opens a new view
  over the roofs looks at those marks first.
- Windows are flush brushes: a proud box is four more faces for two units of depth.

Rejected: the three range dummies on one line (the plan's: the 8 m target hid the other
two); a drawn town wall outside the houses (seen from nowhere); a signpost on the axis
north of the arch (it stood in the first view).

The market's awnings are on the houses round it: a stall brings its own roof (the pack's `stall`, drawn by the client where a keeper opens one: LOOK.md
17.3), and one of brushes over a tile gave every occupied stall two. The boards on the
signposts are blank until the interface draws the `gm_sign` words on them (where each
board is: LOOK.md 17.4); the tavern's and the smithy's hanging signs have no words.
The banners and awnings are plain cloth and a dark band: `base.wad` has no red or blue one.

A town that is not one open space needs its bots to find their way (`gm-bot`): a vendor
walks to its tile by the nav grid; a stroller walks legs of it within 420 units of where it
first stood, and never a way that comes within a fighting creature's sight and 64 units
more (`stroll.rs`). It walks: a push of a fifth of its speed (`stroll::PACE`; 26 to 30 units
a second, measured in the town, which the stride draws as a walk; until 2026-12-24 three
fifths, and the town jogged), and a leg may take 36 seconds. A leg is laid out when it begins, as
few straight lines with the corners bent and ten units kept from the walls where there is room,
and the body looks at a point 32 units ahead on it, turning at 150° a second at most and never
back within 0.35 s of a turn; the next leg begins straight on, so that the walk is one walk
(`tests/gait.rs`: twelve strollers, three minutes each, no turn taken back. Until the evening
of 2026-12-24 it aimed at the next node of the grid every tick and stood for a tick between
any two legs). It never jumps, steps on nothing higher than 12
units, and turns to go elsewhere when somebody is in its way: the grid knows of walls, not
of people. `play.sh` stands its people in the Square: a character that has never
been anywhere arrives in the Yard.

### The title scene (2026-12-24)

`title.rs` builds what the front screens stand in front of: the road north to the Yard's
south gate at dusk, 32 units a metre, the gate's wall at y 480. Nobody plays there.

| Mark | Where | For |
|---|---|---|
| `gm_camera title` | (56, -960, 62) to (24, -540, 72) in 40 s, looking 94.5, 6 up, zoom 1.3 | the login: the gate a little right of the middle, between the game's name (left) and the login window (right) of the interface's plan |
| `gm_stage creation` | (-250, -60, 0), facing 273 | the body being made or chosen, three quarters to the eye, by the camp's fire |
| `gm_camera creation`, `creation_style`, `creation_name` | 201, 333 and 165 units from the stage, zoom 2.5; `creation_name` looks 11 degrees past it | a body 72 high stands where each screen draws it: in the middle, two thirds of the frame; low and small under the styles' cards; large and left of the name's window. Behind it the open gate |

- **Whoever stands a body on the stage** takes `Bsp::stage("creation")` for its feet and
  facing and leaves the camera alone: the backdrop looks through the
  view `front::Screen::view` names for each screen. A test holds the framing (`app/backdrop.rs`). The
  lens is the paperdoll's (`DOLL_ZOOM`), so a body drawn by either pass has one perspective.
- **The sun** is low behind the viewer's left (from 225, 10 degrees up): it lights the gate
  and the stage's face, and leaves the ground to the blue dome. Behind the gate it would be
  a disc under the game's name, and the wall a black shape.
- **It is small on purpose**: a browser fetches it before its first frame. Far ground is
  drawn eight times as large (`Map::box_scaled`: fewer faces, coarser light), and what is
  behind the wall is only what shows over it.

### The arena (2026-12-24)

`arena.rs`: what the rite opens, and the first place a bound character walks into. A court of
sand under an evening sky, team 1's blue to the west, team 2's red to the east (the town's
Arena Gate wears the two), and a fire over the middle.

- **What stops a body or a bolt is `solids` and does not change** without a look at the
  balance: the matrix gate, the counter-pick and the bots' matches (`gm-bot/tests/arena.rs`)
  are fought on it. Everything else is dress and has no collision: cloths are
  `func_detail_illusionary`; props hang on walls or stand on tops nobody walks on, and are
  written without the solid boxes of their rows; the few on the ground (a bucket, a sack, at
  the back wall) are models that never block.
- **The roof is open, and shut.** The point hull does not call a sky face solid, so a bolt
  shot at an open sky flies on where it used to stop at a ceiling. An unseen pane (`skip`,
  one unit, `func_detail_wall`) stands in the opening at the old ceiling's height: solid to
  every hull, no bar to the eye or the sun. Above it nothing is ever touched: the galleries
  and the pennants there cost no thought.
- **The sun shines along the middle line** (yaw 90), so neither team has it in its eyes, and
  the two halves mirror each other.

Checked against the map before it, hull by hull: the same 4,586 nav nodes in the same places,
the same spawns; of 3,000,000 random traces through four hulls 137 ended elsewhere, 131 of
them ties at an edge (a path a fourteenth of a unit to the side ends alike on both maps) and
six shallow paths that met the same ceiling 0.03 higher or lower. The matches of
`gm-bot/tests/arena.rs`, old map and new: ironclad over blade 2.76 and 2.94, frostweaver over
ironclad 1.90 and 2.21, blade against frostweaver 0.55 and 0.52, the mirror 0.95 and 0.87.

### `gm-tools map check <bsp>...`

Fails, in words, on: a class that is not of the vocabulary; a missing key (`gm_prop` without
`model`, `gm_goal` without `key`, ...); a goal key, an area key, a camera or a stage name
twice in one map; a `gm_fixture`'s key twice, or one whose `opens` is no other fixture of the
map, whose `encounter` no `gm_creature` is of, or whose `room` is no `gm_area`; a `gm_prop` that cannot be read (a `when` that is no condition); a prop drawn by a
`passed:` or `unpassed:` key that is no trial or question of the pack (`--content`, default
`assets/content`; `open:` and `locked:` are held to nothing but their form); a prop
model that is not a table of `assets/scenery/scenery.toml` (when that file exists); more than
one BSP model; no crouched hull; lightmaps that do not fit the client's 2048² atlas; more
than 32 textures (one array); a texture without pixels in the map that is no tile and no
older name of `assets/textures/textures.toml`, or whose size in the map is not its tile's
span (the map was built before the tile changed); no spawn; and any spawn, post, goal, altar, fixture, rack, travel, sign, stage, forge, shrine, campfire
or stall grid that a body cannot walk to from the map's first spawn on the nav grid
(`gm-nav`, flooded from the spawns). It does not measure the gaps between colliders, and it
does not know what a zone will ask of a key.

### Looking at a map in TrenchBroom

A generated map opens in TrenchBroom like any other (game "Quake", format "Standard", entity
definitions `assets/maps/src/gamengine.fgd`, texture collection `assets/textures/base.wad`;
its palette is ours, `assets/textures/palette.lmp`, so the editor's colours are slightly
off). Hand edits to a generated map are lost at the next `gen-`, and CI fails on them.

## The art, from a fresh clone (2026-12-25)

Nobody needs this to build or play: the models, the tiles and the built bundle are
committed. It is for whoever changes how something looks, or wants to see that the committed
files are what the sources make. CONTENT.md 7 is the pipeline's contract, 14 the scenery's,
15 the tiles'.

Needed: Linux, Python 3.11 or newer with `venv`, `curl`, Docker (Blender 3.3.1 runs in it, an
image of 1.4 GB named by its digest) and about 2 GB for the sources, which never go into the
repository. There is no account to make and nothing to pay.

```sh
export GM_ART_CACHE=/somewhere/with/room       # default ~/.cache/gamengine/art
scripts/art/fetch-sources.sh                   # all twenty sources, each checked by size and SHA-256
cargo build -p gm-tools --locked               # the ingest check and the packed props

scripts/art/build.py people --verify --jobs 2                 # the bodies, their armour, the cast
scripts/art/build.py props --verify --skip-by-hand            # what hands hold
scripts/art/build.py textures --verify                        # the world's tiles
```

`--verify` writes nothing into the repository and compares every file with the committed one,
byte for byte (a tile's picture pixel for pixel); without it, what differs is written.
**The people differ on another processor**: Blender's decimation ends in other last bits, so
`people --verify` finds half of the 80 files or more different on a machine that is not the
one they were made on, with nothing wrong (32, 16 and 32 of 80 were the same bytes on three
GitHub runners, and all 47 tiles and 22 props on each: CONTENT.md 7.4). A person's committed files
are made on the reference machine.
`scripts/art/scenery.py` and `scripts/art/clips.py` make the scenery and the clips from the
same cache, and write what they make: `git status` says whether anything changed.

**Where the sources come from.** `scripts/art/sources.toml` has a row each. Six come from this
repository's own mirror, the release
[`art-sources-1`](https://github.com/pezomarko/gamengine/releases/tag/art-sources-1): CC0
archives, unchanged, whose origins have no stable link. The rest come from their authors'
pages. One no script can fetch, the sword's `Warrior.gltf`: `fetch-sources.sh` fetches the
other nineteen, says where that one is and where to put it, and ends with status 1;
`--skip-by-hand` leaves the sword out. Why a source is or is not mirrored, how one is added,
and why a pack's licence is read again before a newer upload of it is used: CONTENT.md 7.2.

## Land (2026-12-24)

Land is the second kind of world beside maps (docs/WORLD.md): tiles of ground with solids
on them and BSP pieces placed on them, written by a generator. The test pair, Quarry Hills
and the City, is generated from its inputs in `assets/land/pair/` (WORLD.md 15); the land
itself is not committed.

```sh
# the pair's land's directory: 1,482 tiles, 16,832 solids, 14,085 trees, about 8 s
cargo run --release -p gm-tools -- land build pair --out target/land/pair
```

The trees' trunks are the boxes of `bo_pine` and `bo_tree` in `assets/scenery/scenery.toml`
(`--scenery DIR` names another table's directory). The land's one piece, the North Gate, is a
map of its own, generated and built as every map is, and read from `assets/maps/built`
(`--maps DIR`):

```sh
cargo run -p gm-tools -- map gen-north-gate          # assets/maps/src/north_gate.map
cargo run -p gm-tools -- map build assets/maps/src/north_gate.map
```

The valley's three pieces, the church, the cloister and the smithy (WORLD.md 2.2), are maps
of their own too, each written from the designer's table of it by one generator; a map's
first lines say what the generator read into its table:

```sh
cargo run -p gm-tools -- map gen-piece assets/land/valley/church.csv   # assets/maps/src/church.map
cargo run -p gm-tools -- map build assets/maps/src/church.map           # 18 s; the cloister 16 s, the smithy 1 s
cargo run -p gm-tools -- map gen-piece assets/land/valley/church.csv --check
```

```sh
# the land as a plan, from its files alone, at 2 m a pixel over W5's window
cargo run --release -p gm-tools -- land picture target/land/pair --out pair.png --tiles=-8,6,-6,17
# W5's own checks on what was written, and what gm-core's mover can do on it: seams, holes
# under a piece, no way out for a body that walks, crouches, drops off a ledge, or runs, jumps
# and crouches at a barrier (shots at every side, 64 and 20 ticks a second), spawns a body
# stands at, a body walked out of every reached triangle of a water's bed, grades, counts;
# about 6 s on 8 threads
cargo run --release -p gm-tools -- land check target/land/pair
# the land is not committed, its pin is: rebuild and compare, or (after a change, looked at) pin
cargo run --release -p gm-tools -- land build pair --check
cargo run --release -p gm-tools -- land build pair --pin
```

**The first build (2026-12-25, WORLD.md 16).** The country's first land is the pair and
Monastery Valley beside it, joined at the open West Pass, the Narrows shut: built from the
valley's inputs in `assets/land/valley/` and the pair's beside them, the valley's three pieces
placed once their maps are built. Its pin is `assets/land/valley/pin.txt`; `land build pair`
and its pin are the pair's as before.

```sh
# the first build: 1,482 tiles, 41,006 solids, 47,587 trees, 1,491 files, about 4 s
cargo run --release -p gm-tools -- land build first --out target/land/first
# the same checks; the check knows the first build by its zones and reads the valley's
# inputs beside the pair's (the open West Pass a crossing between two zones, as the North
# Gate is); about 8 s
cargo run --release -p gm-tools -- land check target/land/first
# the valley as a plan at 2 m a pixel (the tiles from column 5 to 16, row 4 to 16)
cargo run --release -p gm-tools -- land picture target/land/first --out valley.png --tiles 5,16,4,16
cargo run --release -p gm-tools -- land build first --check
cargo run --release -p gm-tools -- land build first --pin
```

The first build's pin moves when a piece's map moves (a rebuilt `church.bsp` is new bytes of
the land): the package that changes a piece's map takes the first build's pin again.

**Seeing it, and walking it (2026-12-24, WORLD.md 8).** The native client draws a land's
directory in place of a map, offline:

```sh
# one command: the pair built into target/land/pair if it is not there, the client started
# on it at the fork of the roads, on the North Road, in the third person, muted (--sound
# lets it sound); it says what it builds and, before the window opens, the keys
scripts/dev/land.sh
scripts/dev/land.sh --at 0,5760,792,270 -- --size 1920x1080      # the Great Square, looking south
# what the script runs, and a picture without a window (HANDOVER.md 1.7): W5's sixteen views
# are drafts/world/test-pair/views.csv (the start's z is the eye less 22)
target/release/gm-client --offline --land target/land/pair --start -2545,82880,3909,276.4 --third-person
target/release/gm-client --offline --headless --size 1920x1080 --bench 2 \
    --land target/land/pair --start -2208,82880,3882,271.5 --screenshot fork.ppm
```

**In a browser (2026-12-26, WORLD.md 8, "The land in a browser").** `scripts/build-web.sh`
serves the lands a page is meant to name: `country` by default, or what `LANDS="a b"` names
(empty: none), each built into `target/land` first when it is not there or is not its
pin's (its manifest's hash against the first line of the land's `pin.txt`: review RV9); no
other land under `target/land` reaches the site (2026-12-27, review RV7). A page
walks one offline: `?land=country&start=94528,109984,9160,48` (the Gateway's first spawn,
inside the monastery's wall since 2026-12-31), with
`land-cpu=1` on a software page, `route=X,Y X,Y ...` to run to each place in turn,
`walk-seconds=N` to end after so many seconds of the body's own time (WEB.md 8, 4d) and
`report=1` for the land's line (`land_held=... land_net_bytes=...`).
Online through the land stack (2026-12-27): `scripts/dev/land-stack.sh start --slot S --land
target/land/country`, then `scripts/dev/land-stack.sh play --slot S -- web` serves the page
against its hub. A page makes a character by itself (`character=NAME&build=PRESET`) only for
a bot's account: a preset is the bots' (HUB.md 2.1; a person's account is refused, "Skills
are not bought..."). So make the account and the character with the stack's bot first
(`land-stack.sh bot --slot S -- --user NAME@bots.test --register --character NAME --builds
blade --zone "" --behaviour wander --secs 3`), set where it stands with `gm-hub
--database-url URL --place NAME country X,Y,Z YAW`, and open
`?user=NAME%40bots.test&password=<the stack's bots-password>&character=NAME&report=1`.

`--land DIR` takes the place of `--map` and means `--offline`; `--start` is the body's
origin, and without it the body stands at the land's first spawn. `--land-far UNITS` draws
the land so far (160,000 on a GPU, 48,000 on an adapter that is a CPU; the frames' far
plane, and on a GPU a last coarse ring of tiles, go 1.8 times as far: WORLD.md 8) and `--land-cell
PIXELS` takes a coarser step of the ground once a cell covers fewer pixels than that (8):
what each costs is measured by difference. `--land-trees MODEL,CROWN[,HEIGHTS]` sets how
far a tree is drawn as its model and how far as its crown, in units, and how many of its
own heights the model is drawn to at the most (4800,76800,7 on a GPU; 768,3072 on an
adapter that is a CPU); `--no-scenery` draws no tree, as it draws no prop. A bench's last
lines say what was opened and what the last frame drew (`bench: land tiles_held=...
water_triangles=... tiles_drawn=... pieces=... trees_held=... trees_drawn=MODELS+CROWNS
trees_looked_at=... triangles=...`) and where the body stood (`bench: body at=X,Y,Z
on_ground=1`: a headless body falls from its start until it stands), and
`--report` says the body's place every second (`at=X,Y,Z speed=... on_ground=...`). The
world a body walks on is the whole land; what is drawn is read once, about the start, as
far as it is drawn: a body that walks further than that from where it started walks on,
on ground that is not drawn (WORLD.md 4 and 8). A start given under the ground is brought
up to it.

**In a zone (2026-12-25, WORLD.md 8).** A client that a zone on land welcomes opens that
land by itself: the zone says the land's name (its directory's) and hash, and the client
looks for a directory of that name under `--lands-dir` (by default `target/land` beside the
build, where the line above builds the pair), as it looks for a map under `--maps-dir`.
It holds the land whole and plays on it as on a map. One command starts both:

```sh
# a zone alone on the pair (127.0.0.1:24541), four bots that wander, and the client welcomed
# outside the North Gate in the third person, muted (--sound lets it sound)
scripts/dev/land.sh online
scripts/dev/land.sh online --bots 12 --arrive-at great_square -- --size 1920x1080 --report
# what it runs: the zone as its bots' check starts one, then the client on it
target/release/gm-server --land target/land/pair --wild --arrive-at north_gate \
  --listen 127.0.0.1:24541 --cert-out target/land/online/cert.der
target/release/gm-client --connect 127.0.0.1:24541 --cert target/land/online/cert.der \
  --lands-dir target/land --third-person
```

The zone and the bots end with the client. Where the checkout has the play stack on land
(`scripts/dev/land-stack.sh`: a hub, a character found where it left), `land.sh online`
starts that in the lone zone's place and the client goes in through its hub. A client
whose land of that name is another build (another hash) is not let play on it: it reads
that its copy is out of date, and the log names both hashes. `--land DIR` stays the
offline walk and is refused together with `--connect` or `--hub`. On a stage's display
(`scripts/dev/stage.sh run --slot S ... -- --connect ADDR --cert FILE`) a script walks the
land with `towards X Y` (CLIENT.md 9.1); `--report` says the predicted body's place every
second (`pos=X,Y,Z`), the corrections it got and the frame's times.

The generator's tests (`cargo test -p gm-tools land`) build the pair once and hold it to
the reference's check heights, the designer's tables, its own checks (on the pair and on a
pair with a planted fault of each kind, the tester's TW2 among them: an opened wall joint, a
holed road, a moved piece, spawns in solids), the barriers' and the grilles' rules, W5's walk
and its pin (WORLD.md 15). In a test's build the whole check takes about 40 s. They build
the first build once too (`cargo test -p gm-tools land::valley`) and hold it to the valley's
reference (its 1,193 check heights and 27 fixed points; every node of the valley and its
band against a dump of the reference's own first build, when `GM_VALLEY_REF` names one: an
ignored test), the designer's trees by rule, the woods' eye-height test, the water on its
levels' contours, the West Pass's seam, its own checks (a minute in a test's build) and three
planted faults of its own (the Narrows' block taken away, a West Pass stretch lowered, the
fishpond's kerb raised 1 m), every water's bed walked out of, the tester's walk across the
pair's river and up its far bank, the loop through the valley walked at 64 and 20 ticks a
second, and its pin (WORLD.md 16). An ignored test measures the valley's ways as the cells
paint them and as a distance a node would (`cargo test -p gm-tools --release
land::valley::tests::the_ways_by_cells -- --ignored --nocapture`, WORLD.md 16).

The land's navigation grid is built from its tiles when a mind first asks (WORLD.md 7);
`land nav` shows what it costs and proves it on a land's directory: what a tile costs in a
street, a wood, open ground and at the gate's piece; the coarse graph of every tile the zones
touch; the designer's walk from the West Pass to the Bell Tower found as a long way and walked
by a mind with gm-core's movement at 64 and at 20 ticks a second, and how far it left the
roads; and ways between random places of the City and of Quarry Hills that the land's check
reaches, each found and walked to its end. A creature leashed in the land's densest wood is a
test of gm-ai's that reads a built land:

```sh
# about four minutes on the pair, most of it the coarse graph (every tile flooded once)
cargo run --release -p gm-tools -- land nav target/land/pair
cargo run --release -p gm-tools -- land nav target/land/pair --ways 0 --tiles=4,10,-3,-6
GM_LAND=target/land/pair cargo test --release -p gm-ai --test land -- --ignored
```

A zone runs on a land in place of a map (WORLD.md 5), and bots stand on it, walk its ways and
wander it:

```sh
cargo build --release -p gm-server -p gm-bot
# arrivals at the West Pass's spawns (a zone of the land or a gm_area, by its key)
target/release/gm-server --land target/land/pair --wild --arrive-at west_pass \
  --listen 127.0.0.1:4433 --cert-out zone-cert.der --max-players 208
# a way is a file of `x y` lines in units; a walker takes the one nearest where it arrives (the
# designer's walk from the West Pass to the Great Square: scripts/check-land-swarm.sh writes it),
# and four walkers set out two seconds apart
target/release/gm-bot --land target/land/pair --connect 127.0.0.1:4433 --cert zone-cert.der \
  --bots 4 --behaviour walk --ways walk.txt --walk-gap 2 --secs 450
```

**The play stack on land (2026-12-25).** `scripts/dev/land-stack.sh` is the switch: one command
starts a private Postgres, the hub and one zone on a land's directory (the country in one
process, docs/WORLD.md 5), with people (walkers on the road from the West Pass to the Great
Square, idlers where newcomers arrive), through the hub as players are. A new character's first
arrival is on the land (the hub's `--start-zone` names its zone, `country`: docs/HUB.md 3.11);
one that leaves the game there is found where it stood when it comes back. Without the script
the stack is `play.sh`'s (the Town, the Dungeon, the Arena), as before. Its files are
`play.sh`'s, so `play.sh stop`, `hub` and `psql` work on it, and on a stage slot
`scripts/dev/stage.sh run --slot S` drives a client against it.

```sh
cargo build --release -p gm-hub -p gm-server -p gm-bot -p gm-tools
scripts/dev/land-stack.sh start --fresh                    # the land built if missing, 4 + 4 people: about 3 s
scripts/dev/land-stack.sh start --slot 6 --land DIR --people 0
scripts/dev/land-stack.sh status                           # the zone's last report, the people
scripts/dev/land-stack.sh bot -- --user you@bots.test --register --character Ana --builds blade \
  --zone "" --behaviour wander --secs 60                   # one bot through the hub, on the land
scripts/dev/land-stack.sh stop
```

A client on it is the client's package ("the client online on land"): the zone's `Welcome`
names the land by its directory's name (`pair`) and carries its hash.

**The journey on land (2026-12-26, WORLD.md 16).** `start --journey` plays the first build as
the journey's Town, beside today's: the zone's id and its map's name are `town` (the land is
served from `target/land/town`, a link to `target/land/first`, built when missing), and the
Dungeon and the Arena stand beside it as map zones with play.sh's doors. A new character
arrives at the Gateway; `--people N` (any N > 0) stands play.sh's five sellers on the Green's
stall grid. A client of the checkout finds the land under its default `--lands-dir`.

```sh
scripts/dev/land-stack.sh start --slot 22 --journey --fresh   # about 6 s with the sellers
scripts/dev/land-stack.sh bot --slot 22 -- --user nova@bots.test --register --character Nova \
  --body soldier --zone "" --behaviour wander --secs 6        # arrives at the Gateway
scripts/dev/land-stack.sh stop --slot 22
```

**The valley and the Town, to choose from (2026-12-27, HUB.md 3.12).** `start --beside-town` is
`--journey` with today's Town beside the land under one hub: the land's zone is
`monastery_valley` (its map's name stays `town`), the Town's map runs as the zone `town` at 20 Hz
with `play.sh people` in it (its sellers, strollers, Bojan, the avatars for hire, the Arena's
duelists), and the Green's five sellers are people of their own (`valley-...@bots.test`). Whoever
presses Play is asked where to begin; the Dungeon takes each home to where it came from. Eleven
ports: the hub and its page's (P, P+1), the land (P+2, P+3), the Arena, the Dungeon, the Town
(P+8, P+9).

```sh
cargo build --release -p gm-hub -p gm-server -p gm-bot -p gm-tools -p gm-client
scripts/dev/land-stack.sh start --beside-town --fresh         # about 25 s with everybody
scripts/dev/land-stack.sh play -- client                      # the client on it: a new account, Play
scripts/dev/land-stack.sh stop
```

`scripts/check-land-journey.sh` is the journey's gate on land: the journey's stack fresh in a
directory of the run's own (its own Postgres; `PORT`, drawn unless named, and the nineteen after
it), one fresh character (`BODY`, the Soldier) from creation to the Rite and back out: the first
blow, the rack, the Yard's master and the Dungeon Road to the Dungeon's door in the valley, the
Dungeon as the Town's gate plays it (`--behaviour home`: bound at the Dungeon's altar, taken
home by the Dungeon's clock), and the arrival at the Dungeon's door. Each step is judged on the
hub's books and on what the zone told the bot, as `check-journey.sh` judges the Town's, which is
not changed; it prints the walked distance and the time. `LAND_LIMIT` (600 s) is the most the
valley may take, the walk being 1.3 km where the Town's was 88 m.

```sh
scripts/check-land-journey.sh                 # about 10 to 15 minutes; KEEP=DIR keeps the logs
```

`scripts/check-land-stack.sh` is the check of a return: the stack fresh in a directory of the
run's own (`PORT`, 26440 by default, and the nineteen after it), a bot that logs in as a player
does, arrives at the West Pass, walks the first 200 m of the designer's walk and leaves, then
comes back; it passes when the bot stands within a unit of where the hub's record says it left,
facing as it faced, and prints the record before and after with the zone's word on each
arrival. Where a body gets up on the pair is measured by an ignored test that needs the built
land (its directory as an absolute path: a test runs in its crate's directory):

```sh
scripts/check-land-stack.sh
GM_TEST_LAND=$PWD/target/land/pair cargo test -p gm-server --lib on_the_pair -- --ignored --nocapture
```

`scripts/check-land-water.sh` is the check of the water rule through the hub (WORLD.md 2.3,
"Deep water carries a body back"): the country's stack fresh in a directory of the run's own
(`PORT` as above), a bot set down on River Mouth's strand that walks into the sea, then on
the lake's shore that walks into the lake. It passes when the bot is told the water's
sentence, the hub's record after it left is a place that is not deep, and it comes back
within a unit of that record; about a minute. The rule on the built country by the mover's
own walk (the sea from three zones, a fall off the Sea Cliffs, the lake, the river; what is
not carried back; the world walk's loop) is three ignored tests:

```sh
scripts/check-land-water.sh
GM_TEST_LAND=$PWD/target/land/country cargo test -p gm-server --lib on_the_country -- --ignored --nocapture
```

`scripts/check-world-walk.sh` is the world walk, the owner's proof of the country (WORLD.md 11,
"The world walk", 2026-12-27): the country's stack fresh (`land-stack.sh start --country`; its
own Postgres, `PORT` 26440 and the nineteen after it), and bots that log in at the hub as players
do walk the designer's loop through the nine zones (42 km, `assets/land/six/walk-loop.csv`) over
real UDP, in `LEGS` legs at once (8), each set down where the one before ends
(`land-stack.sh place`), or in one with `WHOLE=1`. It fails on a second zone process or anything
the zone hands or asks (a ticket, a scene), a stall (in 5 s or in 1 s under half of what the
walker's own speed covers; a wait for a snapshot or a tick of the zone's over their lines of
`budgets.toml`), more than one correction a minute or one over its line, the hub's record off
where a bot stood, the zones a bot is told not those of the loop in order, the zone's tick over
`budgets.toml`, a leg not walked to its end or walked short of its metres of loop; it prints a
row a leg (metres, seconds, corrections, the least ground in 5 s and 1 s, the longest wait for
a snapshot, each zone crossed with its second).

The same script captures the walk: `CAPTURE=DIR` walks the same legs with the release client
(offline, headless, muted, `--walk`) on the integrated GPU at 1920x1080, a picture every 250 m
and three at each crossing, a contact sheet a leg and a table of the frames; `CROSSINGS=1` walks
the four City gates and two outdoor borders alone, on the integrated and the software GPU, and
prints the longest frame within 2 s of each line against 50 ms. Both want a quiet machine.

```sh
scripts/check-world-walk.sh                 # about 12 minutes
WHOLE=1 scripts/check-world-walk.sh         # about 75 minutes
CAPTURE=DIR scripts/check-world-walk.sh     # 218 pictures, about 25 minutes
CROSSINGS=1 scripts/check-world-walk.sh     # about 10 minutes
```

Creatures on land (WORLD.md 7, "Minds on land", 2026-12-25) stand at the land's posts, its
`gm_creature` places, with `--wild`. The pair has none; `--posts FILE` adds development posts,
an entities file of `gm_creature`s alone, each stood on the land's ground under its x and y:

```sh
# one camp of five on the hillside by the West Pass and one bot of the Soldier's kit that pulls
# it and fights it (CASE=fight), or sixteen camps of four round the Great Square and a bot at
# each spawn, 64 creatures awake (CASE=awake): the zone's report, its peak memory, every
# creature's chase (who pulled it, how far it chased, where it stood when the fight was over),
# checked against budgets.toml; about a minute and a half each
CASE=fight scripts/check-land-camps.sh
CASE=awake scripts/check-land-camps.sh
```

## Music (2026-12-24)

The music's contract is `docs/MUSIC.md`; its sources are the scores in
`assets/music/scores/` and the bank `assets/music/music.gmb`, committed as built.

```sh
cargo run -q -p gm-tools -- music build     # every score to its stream in assets/built/music
cargo run -q -p gm-tools -- music check     # what the fast lane runs: streams, test vector, the bank's pin
# One sitting of a piece by the game's own code, to a file (nothing is played):
cargo run -q -p gm-tools -- music render valley --out target/valley.wav --with holy --with danger
cargo run -q -p gm-tools -- music render sting-trial --out target/trial.wav --rate 48000 --float
```

A changed score is built and its stream committed with it, in one commit; a stream is never
edited by hand. The bank is not rebuilt here or in CI: `scripts/music/bank.py build --out DIR`
is the composer's script that cut it from the libraries (MUSIC.md 4.3; Python with numpy,
scipy and pyworld, the libraries fetched as `assets/music/sources.toml` names them), and a new
bank is committed with its new pin in `assets/music/bank.toml`.

## Development helper: filmed takes (2026-12-28)

`scripts/dev/capture/take.sh` makes a TAKE for the pose bench from a clip on a phone: a folder with
`take.toml` and the film's pictures of one movement. There are two sorts:

- **the whole body with what he holds** (`body`, format 2, 2026-12-28 evening): his movement as a clip of
  the game. This is how a take is made (the owner: a weapon's path alone over the game's own body "can
  only lead to chaos"), of any skill, and what the tray makes;
- **the weapon's path alone** (`import`, format 1), whose `[blow]` is a row in the terms of `grips.toml`
  (LOOK.md 6.8), laid over the game's body.

```sh
scripts/dev/capture/take.sh body --weapon greataxe --skill greataxe    # the phone's newest video
scripts/dev/capture/take.sh body --from 12 --to 15.4 CLIP.mp4
scripts/dev/capture/take.sh import --blow overhead --weapon greataxe   # the weapon's path alone
scripts/dev/capture/take.sh import --blow sweep --view front CLIP.mp4
scripts/dev/capture/take.sh ship TAKE [USER@HOST]                      # to the bench on his PC
scripts/dev/capture/take.sh tray-install [USER@HOST]                   # the same from an icon there
scripts/dev/capture/take.sh tray-remove [USER@HOST]
scripts/dev/capture/take.sh test                                       # no phone, no footage
```

- **To film**: 100 frames a second or more (S23: Pro Video, FHD 120, 1/500 s), the phone upright, the
  whole man and the raised pipe in the picture, still for a second before and after. The pipe has a
  blue tip and a yellow or blue butt; the room is empty for a moment at the clip's beginning or end.
- **It reads** the whole clip only for where he stands still and moves (every frame small, four a
  second for the man), and follows the body (MediaPipe) and the marks (OpenCV) in those pieces alone.
  The moments come from the pipe's speed: `fit.py` names the shares.
- **One camera** gives forward and up from the side, outward and up from the front. The rest is the
  game's own row's, and the take's comments say so. A side view more than 38 degrees off the wall
  (from how much shorter the pipe gets in the cut) is refused without `--force`.
- **Everything runs in one image** (`Dockerfile` there, pinned, no network); the body model lies in
  `~/.cache/gm-capture/`. MediaPipe, its model and OpenCV are Apache 2.0. Nothing of it ships.
- **Footage never enters the repo**: clips and takes lie in `$GM_CAPTURE_DIR`.
- **A movement is no take** of the weapon's path when his hands stay in one spot through its cut
  (`fit.LEAST_TRAVEL`): the pipe turned about at the hip after a blow. (Seen from beside, a real slash
  was refused by it.) A take of the body is judged by the body: refused where no hand, foot, hip nor his
  head went 15 cm from where it began, and it says which went farthest. His way back to the phone is
  left out of it.
- **The tray** (`tray/`, Python 3 with GTK 3, on his PC in `~/Downloads/gamengine-capture/`): its menu
  is weapon, then skill, and a press says of what skill the phone's newest clip is. It finds the
  phone (his PC's adb, then the dev box's), runs `body` on the dev box over ssh, puts the take into
  the bench's `takes/` under a name he does not have yet, opens the bench if none is open, and shows a
  notice with the result or the refusal. An open bench reads the takes each time *Filmed takes* is
  pressed. `tray-remove` takes the icon, its start with the login and its files away, his own list
  not. The tray calls the `take.sh` of the tree it was installed from, or the main checkout's once
  that tree is gone. `python3 tray.py take WEAPON SKILL [CLIP]` there does a whole run in a terminal.
- **The menu's list** is made from the game's tables at each `tray-install` (`skills.py` names the
  rules) and lies beside the program as `skills.txt`: `weapon | skill`. His own lines go into
  `my-skills.txt`, which is read after it and is touched by no install; the third part that his lines
  had until 2026-12-28, evening (the movement a take was laid over), is passed over.
- **A take is named `weapon_skill`** by the game's keys (`greataxe_parry`; the folder
  `greataxe_parry-20261228-184815-body`), and its `take.toml` has both as `weapon` and `skill`.
- `take.sh keep --weapon KEY --skill KEY` puts a clip under that name into `clips/` and makes no take.
- **The second camera** (2027-01-01) is an IP camera that sends its film over RTSP (made for a Dahua
  IPC-HDW2441T-S, tried against a stand-in only so far). Its film is kept, found for each take and put in
  time with the phone's. Nothing reads the two together yet.
  - **The login** goes into `~/.config/gamengine/cam2.env` on the dev box, mode 600: `HOST=`, `USER=`,
    `PASS=`, and `STREAM=` where its stream has another name than Dahua's
    (`/cam/realmonitor?channel=1&subtype=0`). It is never printed, and ffmpeg gets it through a pipe, so
    no process list shows it.
  - **Before filming**: `take.sh cam2 check` says whether it answers and what it sends, and leaves a still to
    look at (`cam2/still.jpg`). A refusal names the cause: no login, no wire, no answer, the login refused.
    Then `take.sh cam2 record start`, and `record stop` at the end, which says what is missing. `status` in between.
  - **While filming**: half a second still, **one clap in sight of both cameras**, then the blow. He has to
    be whole in both pictures. The clap is in the sound of both as well, which is a second opinion.
  - **Kept** is the main stream as it comes, in pieces of two minutes, in `$GM_CAPTURE_DIR/cam2/`, 6 GB at the
    most (`GM_CAM2_GB`; the oldest goes first, and 5 GB of the disk stay free). `RUN.times` beside them has,
    once a second, the film's second and the dev box's clock. A cut connection is taken up again.
  - **In time**: `import` and `body` do it themselves and say it in one line, "second camera: found, in time to
    about N ms" or why not; it costs them about 35 s. By hand: `take.sh cam2 sync CLIP` or `TAKE`. The clocks say roughly where
    the clip is in the film (6 s are searched on either side, 1 s with the phone on the dev box's cable);
    what both films saw change, in all and at four heights of the picture, says it exactly (`sync.py`).
    "To about N ms" is meant for 95 of 100 takes, and it is cautious: on drawn films the error was a
    quarter of it as a rule. A clap in both sounds is compared and never overrules the movement.
    It refuses where nothing moved, where the films do not overlap, or where two places fit as well.
  - **In the take** then lie `cam2.mkv` (the camera's own film of those seconds, not encoded again, from the
    last whole picture before them), `sync.toml` (second `start` + t of it is the take's second t; how sure, by
    what), `both.jpg` (six moments, both films beside each other) and `both.mp4` (the same at a quarter of the
    speed). **At the cut the weapon must be at the same place in both**: if it is not, the time is wrong,
    whatever the number says. `ship` leaves these four behind, the tray brings them to his PC.
  - **Not measured**: that the rows of a picture are not taken at one moment.
- **A take of the whole body** (`take.sh body`) is a folder in `$GM_CAPTURE_DIR/takes/`, about a minute's
  work a movement. `--from` and `--to` are seconds of the clip, with half a second of standing still
  first; without them the movements are searched, one take each. `ship` puts it into `takes/` beside
  the tables on his PC as a new folder, and never over one that is there. In it:
  - `clip.gmk`: the movement, the format of MODELS.md 9.1 through `scripts/art/clips.py`'s own writer, 30
    frames a second, 20 seconds at the most;
  - `frames/0001.jpg` and on: the film of the same stretch, 60 pictures a second. **The first picture is the
    clip's first moment**, so picture `n` (from 0) and the clip's second `n / fps` are one;
  - `take.toml`: `format = 2`, `name`, `show` (the `[prop.KEY]` in his hands), `weapon`, `skill`, `body` (the
    clip's file), `fps` and `frames` (of the pictures), `start` and `end` (seconds: where he begins to
    move and is through), `faces` (degrees he stood turned from the camera, 90 the picture's right),
    `hidden` (what the phone did not see of him, in a sentence), and where the weapon has two hands and he
    held it so: `hands` (centimetres from the weapon's butt, the right one and the left one, on a body
    of the game) and `both` (seconds, from and to, in pairs: the left hand is on it too). `[film]` and
    `[bones]` are for whoever looks into it: which clip, from which second, his bones in metres;
  - `body.npz`: the points in space, for the correcting of a pose; it is not shipped;
  - `marks.toml`, where he has set the two marks in the bench himself. The bench writes it.
- **How the body is read**:
  - `solid.py` solves all pictures of the movement at once for one body: one length a bone, the points
    on their lines of sight as far as they were seen, standing heels and toes at rest on the floor, and
    a smoothing that looks both ways in time (no lag). `haft.py` finds which way the pipe points.
    `bones.py` turns that into rotations, keeps standing feet in their place, and brings a blade before
    a trunk that is thicker than his.
  - **Two hands** (what the game holds in two: `second` in `grips.toml`): the left hand is on the pipe from
    where it is seen at it until it is seen away from it, and stays on it while it is hidden. In that time
    it is held to the pipe in the solving, and on the game's rig, which is a hand broader at the
    shoulders than he is, both hands are put where his were from the middle of the shoulders; a shoulder
    comes forward where an arm is too short.
  - **The hand round the pipe**: the marks do not say how the pipe is turned about itself. His knuckles
    and his forearm do, roughly, and not where one of them lies along it: the angle is smoothed there.
  - **Not known from the points, and left as the T-pose has it**: the clavicles (but for that reach), the
    toes, the fingers.
    A forearm takes half of its hand's turn. The holding hand is turned by the pipe; the other by the
    model's knuckles, roughly.
  - **Taken for granted**: he stands upright while he stands still (this gives how far the phone looks
    down), a leap was never tried, an arm that crosses the trunk crosses before it.
  - **From the front is better than from the side**: beside the wall the far arm and leg are guessed.

## Development helper: independent reviews

`scripts/dev/gemini-review.py --prompt "..." --file docs/PROTOCOL.md --file crates/...` sends a
prompt plus files to Google AI Studio (Gemini) and prints the answer; it needs
`~/google-ai-studio-api-key` or `$GEMINI_API_KEY`. It is a development aid for design and code
reviews (PROTOCOL.md section 10 records one); CI never runs it and nothing depends on it.
