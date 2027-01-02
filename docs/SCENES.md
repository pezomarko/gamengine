# Scenes (2026-12-26)

The owner, 2026-12-25: "Cutscenes will be very important thing in the game, so make it work
properly and be able to reuse it." And of the first three: "cutscene getting key and loot,
party standing around chest, 'teleported' to those predefined positions before the scene
shows them so scene looks good. Dead dont show, ppl outside of zone also dont show or
teleport... Coming to the door, and pressing e triggers new scene, key in, door opening,
party is at the door, ready for next zone. Same at the altar".

**A scene** is a short staged moment of the game that the ZONE plays: it picks a cast,
holds it, puts it on marks behind a short dark, runs a timeline of beats, and lets it go.
A scene is a row of a table. One runner in the zone plays any row; one player in the
client draws any row from the same data; one bench films any row offline. What a scene
gives is promised when it begins and does not depend on anybody watching it.

What is built, and by which package:

| Part | Where | State on 2026-12-26 |
|---|---|---|
| the table, its types and the arithmetic both sides share | `assets/content/scenes.toml`, `crates/gm-core/src/scene.rs` (and `scene/`), `crates/gm-content/src/scenes.rs` | built (this section's pull request, "the core") |
| a body a scene holds | `crates/gm-core/src/sim/zone.rs` (`staged`, `stage`, `put_at`, `Spared`, `struck_at`) | built |
| the runner | `crates/gm-server/src/zone/scenes.rs` | built |
| the wire | PROTOCOL 51 (`docs/PROTOCOL.md` 57), 52 for a `words` beat's `high` (58) | built |
| the prediction's hold, no glide for a body that was put | `crates/gm-net/src/client.rs` | built |
| the checks | `gm-tools scenes check`, `gm-tools content check` | built |
| the player and the bench | `crates/gm-client/src/scene/`, `scripts/dev/scene.sh` | built (5, 7) |
| fixtures (a door, a chest), and who presses `E` | `docs/START.md` 5 | the dungeon's pull requests (6 is the seam) |
| the rite as a scene | `crates/gm-server/src/zone/rite.rs` (`rite_scene`), `crates/gm-client/src/app/moments/altar.rs` | built (3.7); the client's own act of main `a45ea720` (`act.rs`) is gone |

What starts a scene: the hub's `Bound` (the rite, 3.7), the dungeon's `E` at a fixture
(START.md 5, with its own packages), a game master's word (`docs/GM.md`).

## 1. The shape

```
 assets/content/scenes.toml ──gm-content──> ContentPack.scenes ──FromZone::Content──> every client
                                                  │                                        │
                 a trigger in the zone            ▼                                        ▼
 (E at a chest, E at a door, the hub's      zone/scenes.rs: the RUNNER            scene/: the PLAYER
  Bound, a game master's word)              picks the cast, holds it,   ─Scene─>  the eye, the bars, the dark,
        ── scene_begin ──>                  puts it on the marks,                 things, effects, cues, words
                                            fires the zone's beats,     <─Leave─
                                            ends it                     ─End───>
                                                  │
                                 snapshots: places, stances, two flag bits  ──> everybody (an onlooker too)
                                 fixtures: (state, since, over, ease)       ──> everybody
```

- **One clock.** A scene's time is the zone's ticks: second 0 is the tick the cast is put
  on its marks (`t0`). The table is in seconds; the runner turns a time into the first
  tick at or after it (`gm_core::scene::ticks`); a client draws at the tick it shows the
  world at.
- **Two kinds of beat.** A *zone's* beat changes the world and is seen by everybody
  through what the world already sends: a stance, a facing, a fixture's state, the gift.
  A *picture's* beat is drawn by the clients of the cast's players from the same row: the
  eye, a thing in the air, an effect, a cue, words, the dark.
- **Everything about a row at a time is a pure function** of the row, what the zone said
  at the start (`gm_core::scene::Start`) and the time: a role's stance (`SceneDef::stance`),
  a body's place and facing (`place_at`: the one function every placement is read
  through, so that a later beat that walks a body changes it and no caller), a beat's
  place (`place`), the dark (`dark`), the bars (`bars_in`), the eye (`eye`). The zone, the
  client, the bench and the checks run the same code.
- **The promise.** `scene_begin` either refuses in a sentence and has done nothing, or
  begins; once begun, a fixture's change of state and the starter's gift each happen
  exactly once, at their beat or when the scene is over, whichever comes first, however
  it ends.

## 2. The scene table

`assets/content/scenes.toml`, a `[[scene]]` a row, read by `gm_content::scenes::load` into
`ContentPack.scenes: Vec<SceneDef>`, which the zone runs and sends to every client with
the rest of the pack. A number or a choice is a field of the row; the code's constants are
the limits the check enforces.

### 2.1 A row

| Field | What | Default; limits |
|---|---|---|
| `key` | its name | plain, unique |
| `about` | what its anchor is: `fixture` (a `gm_fixture` of the map: its origin, yaw, scale), `post` (a thing a point stands before: an altar's stone and its `gm_altar`), `body` (somebody: his feet and his facing; he is held and posed as the cast is), `point` (a place and a facing given by the code: no map entity names one in this wave) | required |
| `cast` | `party` (the trigger and the members of his party) or `alone` (the trigger) | `party` |
| `squads` | `seated` (the companions the cast's players command are in it) or `stay` (they are not: they stand where they stand) | `seated` |
| `stage` | `marks` (the cast is held and put on the marks) or `none` (nobody is held, moved or posed and the anchor is not busy: pictures for whoever the cast's rule names, where they stand: somebody who speaks to one in a crowd) | `marks` |
| `others` | what a watcher is shown of bodies that are not in the cast: `hidden` (other parties' players and companions, the dead and creatures' bodies in the room are not drawn while he watches; living creatures stay) or `shown` | `hidden` |
| `within` | only who stands within so many units of the anchor is in the cast, beside being in its room; 0: the room alone | 0; to 2048 |
| `lasts` | its length from the staging, seconds: the longest it can be | 0.5 to 12 |
| `lead` | the dark comes down for this long BEFORE the cast is put on the marks | 0.25; 0.15 to 0.5 |
| `opens`, `closes` | the dark lifts over the first, and comes down over the last, so many seconds | 0.22 each; 0.1 to 0.5 |
| `calm` | it begins only if nobody of the cast dealt or took a blow within so many seconds (a status that ticks is no blow) | 2.0; 1 to 10 |
| `leave_from` | leaving the watching is not offered before so many seconds from the call | 0.6; 0 to 2 |
| `anchor_after` | the body a scene is about stays held so long after it is over | 0.5; 0 to 2 |
| `bars`, `bars_secs` | the two black bars, from the staging on, and how long they take to come | `true`, 0.35 |
| `again` | another row, played instead to a cast all of whose players have had this one at this anchor | none |
| `marks` | places in the anchor's frame, `{ at = [x, y], face = "anchor" }`: the opener's first, then the other players', then companions'. `face` is `anchor`, `on` (the frame's +X) or degrees from it | 5 to 20 for `party`, 1 to 20 for `alone`, any for `stage = "none"` |
| `squad` | up to three places behind a commander, in HIS frame, for a companion no mark is left for | none |
| `set.NAME` | another `marks` and `squad` under a name (`[scene.set.left]`), for an anchor with little room | up to 4 |
| `points` | named places of the row's own, `[x, y, z]` in the anchor's frame | up to 8 |
| `beat` | the timeline (2.3) | up to 48 |

### 2.2 The frame, the seats, roles and places

**The anchor's frame** (`gm_core::scene::Frame`): an origin on the floor, a yaw, a scale;
x ahead of the anchor's front, y to its left, z up, times the scale. A chest's front is
its lock. A door's +X is the way on, so its party stands at x < 0. A post's frame is AT
THE THING (the altar's stone) and looks to the point one stands at (`Frame::of_post`): the
altar's front is a fact of the map, not of where the trigger happened to stand. The zone
computes the frame once and sends it.

**The seats** (`gm_core::scene::seating`). The marks of a set go to the trigger, then to
the other players, then to companions (the trigger's first, commander by commander); a
companion no mark is left for stands on one of the `squad` places behind his commander's
mark. So one set gives every cast: a man alone stands on the first mark, a man with the
three companions the Dungeon lends him on the first four, five players on the first five.
A place that cannot be stood on here and now (a wall, a ledge, out of the room, out of
the anchor's sight, a stranger standing there) is passed over and the next takes its
body; who is left without a place **keeps his own**, is held as the cast is, and is not
moved (his seat's mark is `NO_MARK`). Twenty bodies are the most a scene seats (five
players, three companions each).

**The set** is the one the anchor names (a `gm_fixture`'s `marks`). For an anchor that
names none: a set **seats a party** there when its opener's mark and at least five of its
marks can be stood on; the row's own is taken if it does, else, of its named sets that
do, the one with the most marks to stand on (the first by name on a tie).

**Two places are apart** when one of the frame's two axes parts their boxes: a body's box
is 32 wide on the world's axes and a fixture stands square to them, so |dx| >= 32 or
|dy| >= 32. (A round distance does not do: two bodies 42 apart on a diagonal stand in
each other.) The table's check asks it of every mark against every other, and of a
squad's places against each other and their commander's mark.

**Roles**, for the beats that name bodies: `opener` (the trigger), `others` (the other
players), `squads` (every companion, on a mark or behind one), `all`, and `anchor` (the
body a scene `about = "body"` is about).

**Places**, for the beats that name places: `anchor`; `anchor:NAME` (a named point of the
fixture's model: `keyhole`, `inside`); `body:ROLE`, `hands:ROLE`, `head:ROLE` (the middle
of the role's first body, 2 units over it, 32 over it); a name of `points`;
`mid:A:B:0.45` (so far along the line from one to another).

### 2.3 The beats: ten kinds, and no others

`[[scene.beat]]`: `at` (seconds from the staging) and exactly one of the keys below, with
that kind's fields and no other. A kind that is not in this list is a decision of this
document and a change of the code.

| Kind | Fields | Whose | What it does |
|---|---|---|---|
| `pose` | `pose = ROLE`, `stance` (`idle`, `use`, `kneel`, `sit`, `command`, `cast`, `guard`), `clip` (a clip of the bundle by key, laid over the stance), `for` (seconds; then `idle`) | zone (the stance); picture (the clip) | the role's bodies show that stance until another `pose` or the scene's end. A stance is a picture: a kneel seats nobody and gives no MP |
| `face` | `face = ROLE`, `to` (a place, or `on`: the frame's +X) | zone | the role's bodies turn to it |
| `state` | `state = "open"`, `secs`, `ease` (`linear`, `smooth`, `out`, `back`) | zone | the anchor fixture goes to that state of its kind and its parts move there over `secs`. This is "a thing's part moving", and the moment the world changes (6) |
| `gift` | `gift = true` | zone, and the cast's clients | what the scene gives is given, and shown: in the zone the starter's closure runs; on the cast's clients what waited for the scene is let go at the same moment. At most one a row |
| `shot` | `shot = [[turn, high], ...]` (the stands to try, best first), `look` (a place), `see` (places a stand must see), `behind` (a role; default `opener`), `back` (degrees from the frame's +X that a turn of 0 lies at, seen from the look point: 0 before a chest, 180 behind a party at a door), `off`, `draw` (the share of `off` left at the end), `zoom = [from, to]`, `secs`, `own_eyes` | picture | the eye (5): the first stand with a clear sight of the body it stands behind and of `see`, as far out as the walls let it and not nearer than 70 units: one with nearly its whole length and nobody in its line, else one with nobody in its line, else any. It eases from `off` to `off × draw`. A later `shot` is a cut. No stand: the watcher keeps his own eyes for the shot |
| `thing` | `thing = MODEL` (a key of the fixtures' models, or `given`: the model the starter names), `from`, `to` (places), `secs`, `arc`, `up` (degrees its shaft is raised from level; a pair: at the start and at the end), `spin` (degrees a second about the world's up), `roll` (degrees about its own +X over the beat), `size` (one, or `[from, to]`), `then` (`gone` or `stays`) | picture | a model in the air: the key rising, going to a hand, turning in a lock |
| `fx` | `fx` = `glow` (a light standing at `at_point`), `sparks` (`count` threads of light `from` a place `to` a place, each `each` seconds in flight), `fires` (the map's flames near `at_point`, or two candles on it, rise), `flash` (a round flash at `at_point`); `ink` (`element`: the opener's first; `gold`; `pale`; `given`: the colour the starter hands the scene; or `[r, g, b]`), `size`, `secs`, `rise`, `fall` | picture | drawn with the effects' primitives. An effect's inner shape (a fire's licks, a thread's arc) is the code's, taken from the rite's act; the row says when, where, how large, how long and in what colour. An `fx` alone may run past the row's end: the dark closes over it |
| `cue` | `cue = NAME` (a sound cue that exists), `from` (a place) | picture | the cue, once. (What a fixture sounds like when it moves is its kind's own, heard by everybody near, scene or not) |
| `words` | `words` = `{0}`, `{1}` or `{2}` (the starter's word itself) or a key of the words table; `style` (`name`: large and alone, as a Signature is named; `line`: a line under it; `says`: a line with the anchor body's name before it), `secs`, `high` (where a name's line stands, as a share of the screen's height from the top: 0.73 where the row says nothing, 0.14 to 0.8; a `line` stands a name's height under it) | picture | the sentence. Two at one time, a `name` and a `line`, are drawn together. **`high` is the one field the contract gained after the first films** (the director, 2026-12-26, on the designer's judgement of them): at a door the party's backs fill the lower half of the picture when the room's name comes, so the door's rows say 0.30 and the name stands over the open mouth |
| `dark` | `dark = secs` (down and up again; at least 0.2) | picture | a dip to black inside the scene |

Every scene, without a beat: the dark coming down over the `lead` before the staging, the
dark lifting over `opens`, the bars from the staging, and the dark again for the last
`closes`.

**Not in the list, on purpose** (each is one kind to add when a scene needs it): `walk` (a
body moving along a line: `place_at` is where it lands); a look of the head alone; a
camera that orbits or shakes; an effect that is a recipe of the effects' own table; a new
sound; a light on the room's walls.

### 2.4 The game's rows

From the designer's boards (the campaign's `STORYBOARDS.md`, draft 4) and her judgement of
the first films (`FILMS-judged.md`, 2026-12-26): the marks, the stands, the times and the
cues are hers; `assets/content/scenes.toml` is the reference.

| Row | Length | What is seen |
|---|---|---|
| `chest`, `chest_again` | 4.4 s, 2.8 s | the lid lifts by itself; a light stands in the chest; the key rises out of it, hangs bit down, and flies to the opener's reaching hand (`points.hand`: his mark is the row's first in every set, and `hands:opener` is his belt) with twelve threads of light; its name. The opener reaches as the lid lifts and again as the key lands. The cast stands on the chest's -Y side and before it: the eye's side is its +Y. Set `narrow` (the first five marks). (No mirrored set: on the eye's side a cast stands in the lens; a chest in such a corner wants a set of its own) |
| `chest_warden` | 4.4 s | the same, whole every raid (no `again`), the skull key larger and everything in the Warden's colour, with a line under the key's name for what it gave the watcher |
| `door`, `door_again` | 4.0 s, 2.4 s | from behind and above the party: the key leaves the opener's raised hand (`points.hand`) with a few threads along its way, goes into the lock and turns; a small flash before the left keyhole plate (`points.lock`, 10 before the leaf: a flash at the keyhole itself is cut by the plank); the ORDER of the row's own marks is for two eyes, the one on the axis (door D) and the one 30 degrees aside on the +Y side (door E): the first eight bodies stand on the -Y side and at one place far out on +Y, and the places before the lock on the +Y side come last (until 2026-12-26 the second place was `[-60, 52]`, and at E the first companion, the lent Ironclad, stood in the middle of the open mouth); the leaves swing away; the name of the room beyond, over the open mouth (`high = 0.3`). An aisle is left on the door's axis. The eye's stands: on the axis, then 30 degrees to either side (a pillar on the axis, as before door E, is then out of the lens), then higher, then 14 degrees aside. Set `narrow` (eight marks) |
| `rite` | 3.0 s | the act of main `a45ea720`, time for time: he kneels 112 before the stone (off the altar's step: the Essence crosses the picture, as in the act's films), the altar's fires rise in his element's colour, the Essence goes over to his hands in 22 threads, the Signature is named. The eye looks 45% of the way from him to the stone, 27 over the floor. Whoever of his party stands within 256 units of the stone is a witness, in ranks on the -Y side. Sets `left` (the ranks on the +Y side, from y = 176: behind every stand of that side, so out of the lens: at the Town's altar a party's witnesses are not in the picture) and `behind` |

### 2.5 What the checks refuse

`gm_core::scene::faults`, run by `gm-content` whenever the table is read (a zone does not
start on a faulty table): a key that is not plain or not unique; `again` naming no row,
itself, or a row about something else; a number of 2.1 outside its limits; fewer marks
than the cast's rule seats, more than twenty; two places that stand in each other; more
than three squad places; a beat with no kind, two kinds, or a field that is not its
kind's; **a beat past the end** (a picture's that begins after `lasts - closes` or ends
after `lasts`, an `fx` excepted; a zone's after `lasts`; a `state`'s motion or a `pose`'s
`for` ending after `lasts`); an unknown role, stance, ease, effect, ink or style; a place
that does not resolve; the role `anchor` or its body in a row that is not about a body;
`anchor:NAME` or a `state` in a row that is not about a fixture; more than one `gift`; a
first `shot` that is not at 0; a `dark` under 0.2 s; in a row that stages nobody, a
`pose`, `face` or `state`, or a body of the cast as a place. **A scene nobody can leave**
cannot be written: no field forbids leaving, and no row lasts over 12 s.

`gm-tools scenes check` (and `content check`, which calls it): a cue that does not exist,
a sentence the words table does not have, a clip that is not in `anims.toml`, a `thing`
that is no model of the fixtures' table. With `--maps DIR`, 7.

## 3. The zone's runner (`crates/gm-server/src/zone/scenes.rs`)

### 3.1 The one way in

```rust
pub(super) struct SceneAsk {
    pub scene: String,             // the row's key
    pub anchor: Anchor,            // Fixture { index, frame, room, points } | Post { thing, front } | Body(id) | Point(frame)
    pub trigger: EntityId,
    pub words: Vec<String>,        // what fills {0}, {1} of the row's sentences
    pub thing: Option<String>,     // the model a `thing = "given"` shows
    pub ink: Option<[f32; 3]>,     // the colour of an `ink = "given"`
    pub set: Option<String>,       // the set of marks the anchor names
    pub gift: Option<Gift>,        // Box<dyn FnOnce(&mut Run, &Given) + Send + Sync>: what the `gift` beat does
}
impl Run {
    pub(super) fn scene_begin(&mut self, ask: SceneAsk) -> Result<u16, &'static str>;
    pub(super) fn scene_leave(&mut self, id: EntityId, scene: u16);
    pub(super) fn scenes_step(&mut self, events: &[ZoneEvent]);   // once a tick: after the minds, before the outcomes and the snapshots
    pub(super) fn scenes_end_all(&mut self);                      // every scene is over now: what each gives is given
    pub(super) fn in_scene(&self, id: EntityId) -> bool;
}
```

`Given` is the cast as it was picked (its players' bodies and, where the hub knows them,
their characters): a gift must not need a body that has since gone.

`scene_begin` **refuses, in a sentence of the words table, and has then done nothing**:

| When | Sentence |
|---|---|
| no such row; the trigger is down, on his way to another zone, or held by a scene; the anchor's body is gone | `said.not_now` |
| a scene that stages its cast is being played at this anchor | `said.scene_busy`: "Wait. It is being opened." |
| somebody of the cast (a companion too, the anchor's body too) dealt or took a blow within the row's `calm` | `said.not_in_fight` |
| a player of the cast, or his squad, is on an engaged encounter's ledger | `said.build_fight_goes_on` |
| somebody who is not of the cast, in the room, dealt or took a blow within `calm` | `said.scene_fight_near`: "Not while they fight in here." |

**A status that ticks is no blow.** Venom pulses once a second for up to ten minutes and
every pulse is a fight for the gear's lock (`Player::fought_at`); a scene's calm, and `E`
at a fixture, ask `Player::struck_within`, which a pulse (`HitKind::Dot`) does not set:
one poisoned mate does not shut a chest to his party. The fight lock at a chest or a
door is the runner's alone, the row's `calm`: the press that starts a scene asks no other.

It never refuses for the marks (2.2) and never for a client's state (an open window, a
card, a slow line: the client's, 5).

### 3.2 The cast (the director's decision 2)

The trigger; with `cast = "party"` every player whose party is the trigger's, in the
order of their ids; with `squads = "seated"` the companions each commands. Of these,
whoever at the tick of the call is **alive, here in person (no traveller's ghost), in no
other scene, and has his feet in the anchor's room**, and within the row's `within` of the
anchor if it has one. The room is known by key: the `gm_area`s of the key the anchor's
fixture names (`room`: a door's origin lies on its room's edge), else those the anchor's
origin lies in and every area of their keys; an anchor in no area has a room of 512 units
round it.

The dead are not in it; whoever is outside the room is not in it, is not moved and is
told nothing; whoever walks in while it plays is not in it. The cast does not grow after
the call; it shrinks by a body that is gone, down, or on its way elsewhere (3.5).

### 3.3 The states, by tick

```
 Free ──scene_begin, tick c──► Called ──────t0 = c + lead──────► Playing ───t0 + lasts, or sooner──► Over
        cast picked and HELD,           cast PUT on its seats,           stances and facings by the     the fixture's state and
        stood still on its ground;      facing as the marks say          row; the fixture's state and   the gift, if not yet;
        `Scene` to its players                                           the gift at their ticks;       holds end; `SceneEnd`
                                                                         danger and the watchers
```

- **Held** (`Player::staged`, a state of a body in the sim beside `ghost` and `unhurt`):
  its frames are consumed and never run, as a ghost's; its yaw is the zone's and not its
  frames' (a ghost's follows them); no blow lands on it and no bane is laid on it, and one
  that would have is told (`ZoneEvent::Spared`), a status's pulse excepted, which does no
  harm and is not told; a mind's frame for it is dropped, so a companion and a creature a
  scene is about stand still; creatures' minds do not see it (`gm-ai`'s view), and to a
  companion left outside the room its commander is gone for the scene, as a traveller is;
  the zone's sight and the aim's analysis leave it out. **Its clock runs on**: a client's
  with its consumed frames, a mind's by a frame a tick that is not run: cooldowns, boons
  and banes run out through a scene. Stamina and MP do not come back while held; a Regen
  on it heals on.
- **At the call every body of the cast is let go**: a move, a blow on its way (it never
  lands, in the scene or after it; what it cost stays spent), a guard, a dash, a reload;
  one who sat or crouched stands; one in the air is stood on the ground under it. A press
  of its own that waited for its steps (`press.rs`) is dropped.
- **Put** (`Zone::put_at`): each body on its seat, exactly, facing as its mark says, its
  view level; the body's `placed` bit flips. One whose seat is his own place is not moved.
- **Playing**: every tick each body's stance and facing are read from the row
  (`stance`, `place_at`); a `state` and the `gift` fire once, at the first tick at or
  after their time.
- **Over**: a `state` and a `gift` that have not fired fire now, in the row's order;
  every hold ends where the body stands, facing as the scene left it; `SceneEnd { why }`
  goes to the players who were told of it; every player of the cast is noted as having
  had the row at this anchor. Nobody is moved at the end. **A scene that is over before
  its staging has moved nobody.** The body a scene is about stays held for the row's
  `anchor_after`: a boss who has spoken does not strike into the closing dark.
- **The longest length**: at `t0 + lasts` the scene is over, whatever else is true.

### 3.4 Nothing slides: the staging and the three kinds of eyes on it

- **The dark first.** `Scene` goes out at the call, a `lead` before the put. The cast's
  clients bring the dark down over the lead and the put happens under it. A client whose
  message is later than the lead sees a cut to the staged picture, not a slide.
- **Others' bodies** are drawn between two of their records. A put flips a bit of the
  record (`flags::PLACED`, a parity): between two records whose bits differ a client does
  not glide; the body stands where it stood until the shown tick is at the later record,
  and is there from then on (`gm-net/src/client.rs`, `put_between`). This holds for an
  onlooker, who has no dark. A parity survives a record that a distance band leaves out;
  a bit set for one tick would not.
- **The own body** is predicted. The own record's `flags::STAGED` holds the prediction as
  the zone holds the body: no frame is run, the frames sent are neutral and look the way
  the zone turned it (so the frames the zone runs again after the scene, sent before its
  end was known, move and turn nothing), its place and facing are the zone's (each turn
  told once through `take_placed_yaw`, as a respawn's is), the stance it is shown in
  seats nobody, and the correction that takes it to its mark is counted as explained.
- **Anti-cheat is told by the flag**: a recorded frame carries `STAGED`, and the aim's
  analysis and the zone's sight take a held body as they take one that is down. The
  server has no speed check to tell: it runs the frames itself.

### 3.5 Every way it ends, and every case

| Case | What happens |
|---|---|
| its time is up | Over (`Done`) |
| **a player leaves the watching** (`SceneLeave`) | his eye and his HUD are his again at once (the client's); his body keeps its seat and its hold until the scene is over; he no longer counts as watching |
| **nobody watches any more** | Over at the next tick (`AllLeft`); companions never count. A scene whose only players are bots is over a tick after it began: a bot leaves at once |
| **danger**: a blow or a bane would have landed on a body of the cast, or somebody else in the room dealt or took a blow | Over that tick (`Danger`); everybody is free and can be hurt from the next. A status that ticks on a held body is no danger |
| **a line is lost, a window is shut** | the zone takes his body out as it does today (a closed window at once, a dead line after its silence): the cast is one fewer and he watches no more. If he was the trigger nothing else changes: the gift is the cast's, promised at the call. Alone, the scene is Over (`Empty`) and the gift has been given. If he comes back he has a new body and is a late arrival |
| **a late arrival** in the room | not in the cast; he sees the bodies on their seats, their stances, the fixture move |
| **a member travels** | he is out of the cast when his ticket comes (his body is then a ghost), not when he asks: a travel that is refused changes nothing |
| **a member is down all the same** (a game master's hand) | out of the cast. Nobody left: Over (`Empty`) |
| a party changes | the cast was picked at the call |
| **the zone ends every scene** (the dungeon's clock, the dungeon made new) | `scenes_end_all`: Over (`Cut`), then what the zone was about to do |
| **the hub answers late** | no scene waits for the hub. A scene that shows a hub's answer is asked for when the answer is in; if the moment has passed, `scene_begin` refuses and what was given is told without the scene |
| **two scenes at once** | one staged scene an anchor; a body in one scene at most; otherwise any number, in one room too. (The dungeon's press refuses a second in its room: its own rule, START.md 5.) A row that stages nobody makes no anchor busy |
| **the short row** | the zone remembers who has had which row at which anchor for as long as it runs. A cast plays the whole row if any player in it has not; so every chest and every door is whole the first time a player meets it, and short from his second raid on |
| **20 Hz and 64 Hz** | the table is in seconds. The lead is 5 ticks or 16; a zone's beat is at most a tick late; the same things happen in the same order (a test plays a row at both) |

### 3.6 A game master's word

`GmOp::Scene { key }` (`docs/GM.md`): the row is played before the game master's own body
(its anchor a point 64 units ahead of him that looks back at him), with whoever its
cast's rule names; a row about a body, about the nearest other body within 512 units.
For a film, a test, and a look at a row before anything in the game starts it.

### 3.7 The rite (`zone/rite.rs`, `rite_scene`)

The first scene the game itself starts. When the hub's answer to a bind is in and the
rite was performed, the zone asks the runner for the row `rite` **before it sends `Bound`**:
the trigger is the bound body; the anchor is `Anchor::Post { thing, front }`, the STONE of
the altar he stands in reach of (the map's `altar*` prop nearest its `gm_altar`, within 96
units: `gm_core::scene::stone_at`, the one rule of the zone, the bench and the maps'
check; an altar without a stone has it thought 40 units beyond the point, on his line) and
the `gm_altar` point on the floor under it; `words` is the Signature's name by the words
table, or "You are bound" for a build no weapon of which holds an Essence; no set is
named (the runner takes the row's own, `left` or `behind` by what stands, 2.2); the
scene has no gift of the zone's (the hub bound the build before the first frame).

The runner refuses as it refuses any scene (3.1), and the zone asks for none when the body
is no longer in reach of an altar (the hub's answer was late and he walked on): then
nothing is shown and the client tells the banner at once, as it did when the act was its
own. The cast is the row's: the bound body, the players of his party within 256 units of
the stone, and their companions; only the opener kneels (`pose = "opener"`). **On the
cast's clients** the unlock's banner and the lit cell wait in the scene that is watched
and are told at the row's `gift` (its last moment), or as soon as it is watched no more
(CLIENT.md 4.8). A bot leaves the watching at once (3.5): the journey's gate binds its
bodies through a scene that is over a tick later.

## 4. The wire (PROTOCOL 51, 52)

`docs/PROTOCOL.md` 55 is the reference. In short: `FromZone::Scene(Start)` to each player
of the cast at the call (the row, the set, `t0`, the frame, the fixture or the body, the
cast's seats with their places, the starter's words, the thing, the opener's element, the
given colour); `FromZone::SceneEnd { id, why }`; `FromClient::SceneLeave { id }`;
`GmOp::Scene { key }`; two flag bits in the snapshot, `PLACED` and `STAGED`; and the
dungeon's messages (`Use`, `Fixtures`, `Fixture`, `Closing`, `FixtureNow`), which the core
carries as types and the dungeon fills. **An onlooker is sent nothing of a scene**: he
gets what everybody gets, places, stances, the two bits, the fixtures. A `Scene` for
twenty bodies is a few hundred bytes, once.

## 5. The client's player (`crates/gm-client/src/scene/`, `app/moments/scene.rs`; as built 2026-12-26)

The core gives it: the rows in the `Content`, `Scene` and `SceneEnd`, a prediction that
holds by itself (3.4), and `gm_core::scene` for every number. The player is
`scene::Playing`: the row, what the zone said (`Start`), and what was chosen once (each
shot's eye, a `fires` effect's fires, the sentences filled). **`Playing::picture(t)` is a
function of those and the time**: the eye, the dark, the bars, the words, the things in
the air; `light(t)` the effects, `cues(t)` the cues whose moment has come, `posed(id, t)`
a cast body's stance, place and facing (the zone's own `stance` and `place_at`). What of
the game stands still is `app/moments/scene.rs`; CLIENT.md 4.11 says it for a player. It
draws, for a player of the cast who watches:

- **Its time**: the tick the bodies are drawn at (the smoothed shown tick, a double), less
  `t0`. Before 0 it is the lead: the dark comes down so that it is whole at 0, the own body
  is drawn where it stood at the call, **and the frame is seen from the camera of the
  call** (the zone's put reaches the prediction a tenth of a second before the shown world,
  and the style's camera would go with it under a dark that is still coming).
  **The first frame from the staging on and the first past the end are black**, whatever
  the row's dark is at the moment the frame falls on: the two cuts are never seen.
  `SceneEnd { Done }` frees the keys at once and the picture runs on its own clock to
  `lasts`; every other ending ends both. A word of the end that never comes holds nobody:
  two seconds past `lasts` the client lets go.
- **The eye**, over every control style: `SceneDef::eye` once a shot, at its first frame,
  against the map, the cast where `place_at` has it and every other living body that is
  drawn; the frame is drawn from it whatever the style's camera is, the lens the shot's,
  the own body whole (a First Person body too), and no body is thinned for it as bodies
  near the own camera are. No stand: the watcher's own eyes, with the bars and the words
  all the same. As it ends the style's camera starts anew behind the body as the scene
  turned it (`first_look`, `Rig::forget`).
- **The bars, the HUD, the keys**: at the `Scene` the keys held are let go, the windows
  and the chat's line are shut; a card that is up waits under the scene and comes after;
  results wait as for a fight. No HUD, no rings, no names while one watches.
- **Leaving the watching**: from the row's `leave_from` (counted from the call), with a
  press made after it; `Esc` or `Space`; in a browser a pointer lock that was held and is
  lost is `Esc` already; under a finger the menu's button (a phone's `Esc`) stands in the
  lower bar as "Look away", a finger high, and the sticks and the other buttons are away.
  The hint is the cap `Space` and "Look away" at the lower bar's right end (the boards'
  words: it says what happens, his eyes are his and the others' scene goes on; the key the
  hint teaches is the one that does one thing everywhere). His eye, his HUD and his
  windows are his at once, `SceneLeave` is sent, and his body is held until the scene ends.
  **Only who is held is told so**: the zone answers a leave with `SceneEnd` at its next tick
  when nobody watches any more (alone, or the last of a party), so the line of the toast lane
  ("Your party is still watching.", `scene.held`) comes, once, when a second has gone by
  without it: time enough for a ping of some 900 ms. The
  word is one row of the words table (`scene.leave`).
- **Bodies**: others' places and stances are the snapshot's; the own body's are the
  row's. A body of the cast that kept its own place (`NO_MARK`) is not drawn for a watcher
  within 150 units of the anchor. With `others = "hidden"` only the cast and living
  creatures are drawn: other players, their companions and every dead body are not. They
  go at the staging, under the whole dark, not at the call.
- **Things** (`scene::ThingNow`: a model's key and where it is, as a matrix: its place,
  its raise from the first of `up` to the second over the beat, its spin about the world's
  up and its roll about its own +X, both added up from beat to beat, its size). The model
  is drawn by the fixtures' own call (`Scenery::thing`), in the room's light or its own
  where that is darker (`own_light`: a key rose out of a dark room's chest as a black
  shape); while a model is on its way, a point of light. The row's models are asked for as
  the scene begins.
- **Effects** (`scene/light.rs`, over `FxMesh`'s public calls; `fx.rs` is not edited):
  `glow`, `sparks`, `fires`, `flash`, each a function of the row's numbers and the time.
  An effect is whole by `ease(since / rise) * ease((secs - since) / fall)`; threads leave
  `(secs - each) / (count - 1)` apart; a flash at a body's hands has its ring at that
  body's feet; `fires` are the map's flames within 160 of the effect's place, else two
  candles 12 to each side of it and 8 over it. An effect's inner shape is at the size the
  rite's had (a glow of 15, a flash of 22) and scales with `size`.
- **Cues**: `Cue::named`, played at the listener (the mixer's public call has no place),
  each once; one older than half a second when its frame comes is dropped, and a scene
  joined in the middle plays none that is behind it.
- **Words**: the starter's word itself (`{0}`), or a key of one of the words table's
  families; `name` large and alone at 73% of the height, bone then gold, `line` under
  where a name stands; a sentence that ends before the closing dark dims out in two steps.
- **A slow device**: everything is computed from the time.

**The rite's row gives the act's numbers** (`scene/tests.rs`: the act's arithmetic is kept
in the test since `act.rs` is gone): the eye's path and lens every twentieth of a second,
the dark, the fires' height, the name's moment, the kneel. The films of the rite before
(main `a45ea720`, the client's act) and after (the row), in the three control styles at
both altars, are the campaign's (`shots/SCN-2/rite-before/`, `shots/SCN-3/`).

**The bytes** (2026-12-26, a four-core laptop, `wasm-opt -Oz`, `brotli -q 11`; the tree
without the player is the core with main, c4ddd70e; with it c6cd8812):

| Build | wasm | packed |
|---|---|---|
| WebGPU | 2,373,611 to 2,403,528: **+29,917** (cap 3,145,728) | 784,365 to 792,794: **+8,429** (cap 1,048,576) |
| WebGL2 | 4,350,974 to 4,378,750: **+27,776** (cap 5,242,880) | 1,349,160 to 1,358,072: **+8,912** (cap 1,572,864) |

With the rite on scenes the act's 674 lines went (2026-12-26; main db8e291a on the laptop,
the rite's package 52ee5f35 on the mini, the same pinned tools): WebGPU 2,404,181 to
2,392,654, **-11,527** (packed 793,985 to 790,241, **-3,744**); WebGL2 4,379,286 to
4,368,354, **-10,932** (packed 1,358,001 to 1,354,365, **-3,636**).

**Not built**: a `clip` by key over a stance (no row has one); a cue at a place; the
game's own lines over a scene (a lost connection; the dungeon's closing at 60 and 10
seconds, which no zone sends yet); `says` beyond a line (nobody hands the scene the
speaker's name).

**A fixture's named points** (`anchor:keyhole`, `anchor:inside`) are its kind's `points`
(`assets/content/fixtures.toml`), in the anchor's frame. **The eye's stands are looked for in
the map as it is built, without its doors and chests**: a shut door a scene is about would
stand in the way of its own lock.

## 6. Fixtures: the seam with the dungeon (START.md 5, "Doors")

The dungeon's packages own the fixtures: the `gm_fixture` point entity, the kinds, the
state and the collision, `E`, the drawing of a body and its parts, the models
(`assets/fixtures/`). The scenes touch them in three places:

1. **The call.** The fixture's code checks its own rules, then calls `scene_begin` with
   `Anchor::Fixture { index, frame, room, points }` and gives inside `gift`. A kind that
   names no scene, or a pack without the row, is no call: the state is set with no motion
   and the gift is given at once. The dungeon with doors needs no scene to work, and a
   faulty row locks no door.
2. **The `state` beat** lands in `Run::fixture_state(index, state, ticks, ease)`, which
   the dungeon's fixtures take over. What is replicated is `FixtureNow { state, since,
   over, ease }`: everybody draws the part between its old place and its new one by the
   zone's ticks, so the cast, an onlooker and a later arrival see one lid at one angle and
   the scene has no second way to move a part. There is no "opening" state: it is `open`
   whose motion is not over. **A door is a wall until its motion is over.**
3. **The points** of a fixture's model (`keyhole`, `inside`) reach a row through the call.

## 7. The checks and the tests

**`gm-tools scenes check --maps assets/maps/built`** (`crates/gm-tools/src/scenes.rs`).
For every built map and every anchor in it a row can be played at (a `gm_fixture`, by the
row its kind plays; a `gm_altar` with its stone, for `rite`), with the set the anchor
names or each of the row's sets in turn until one seats the players: every mark is tried
as the runner tries it (the hull on the floor within a step of the anchor's, in the
room, in sight of the anchor), two that stand in each other on the world's axes are
found, and every shot is asked for its eye with one in the cast and with all who stand
(`SceneDef::eye`: the player's own function). An anchor fails when no set seats a
party there (2.2), or a shot finds no stand and may not be left to the own eyes. A mark in
a wall is found by this tool before it is found by a player. On main's maps (2026-12-26,
db8e291a with the rows as made final, the Dungeon with its four chests and four doors):

| Anchor | Row, set | Marks that stand | The eye |
|---|---|---|---|
| the Gate's chest | `chest`, its own | 6 of 16 (the room is 224 deep) | the first stand |
| the Gate's door (D) | `door`, its own | 15 of 15 | the first |
| the Hall's chest | `chest`, its own | 12 of 16 | the first |
| the Hall's door (E) | `door`, its own | 11 of 15 (a pillar stands on the door's axis) | the second, 30 degrees aside: the pillar hides the first, and from 30 degrees it is out of the lens (until 2026-12-26 the stands 14 degrees aside came first, and the pillar's face filled the left of the frame) |
| the Antechamber's chest | `chest`, its own | 15 of 16 (the mark beyond the chest's far end does not stand) | the first |
| the Antechamber's door (F) | `door`, `narrow` (the map's word) | 8 of 8 | the first |
| the Warden's chest | `chest_warden`, `narrow` (the map's word) | 5 of 5 | the first |
| the Warden's door (G) | `door`, `narrow` (the map's word) | 8 of 8 | the first |
| the Dungeon's altar | `rite`, its own | 15 of 16 | the act's first |
| the Town's altar (a wall on its -Y side) | `rite`: its own 1 of 16, `behind` 6 of 8, `left` 15 of 16: the runner takes `left` | 15 of 16 | the act's first |

**The bench** (`scripts/dev/scene.sh KEY`, BUILDING.md "The scenes' bench"): any row
offline, in any map, at a fixture, an altar, a room's middle or a place, with 1 to 5
players and 0 to 3 companions each, as a sheet of frames a quarter second apart and a
film. It is the real client headless on a stepped clock (`scene/bench.rs`): the cast is
seated as the runner seats it (`seating` over what can be stood on at this anchor, the
set chosen as `Run::set_for` chooses it) and drawn by the player above. It prints a line a
film: `scene: chest cast 1+3: staged 4 of 4 (players 1 of 1) on the row's marks, shot 0
stand 0, cues 3, ended Done at 4.40, 21 frames`. `gm-tools scene-pack` writes the rows in
the wire's coding for it (a client reads no content), and the kinds of fixtures beside them
(`FILE.kinds`): the bench draws the map's doors and chests, the anchor's going to the state of
the row's beats. **The gate**,
`scripts/check-scenes.sh` (nightly; 3 min 32 s on a quiet six-core machine with the
build of two crates, 2026-12-26): `gm-tools scenes check --maps`, then every row on the
bench at every fixture of the Dungeon whose key begins with the row's and at both altars,
with 1, 2 and 5 players alone and with three companions each (78 films at 640x360):
every frame a picture (one shade only where the scene's own dark is down), every player
on a mark, every shot with a stand, `Done`; and once a row with the watcher leaving after
a second: `AllLeft`, and no bars in the frame after. **The live film**: a stage, a game
master, the GM page's Body tab (a button a row, `gm.scene.KEY`), the display filmed.

**Tests.** `gm-client` (`scene/`): the picture at a time for the rite's row and for every
row of the pack (the dark whole at the staging and at the end, no eye in the lead, the
words' window, every cue once at 20 frames a second and at 240, none played that is
behind), a mate, a stranger or a wall in the eye's line, a cupboard with no stand, a
thing's rise, hang and flight, who is drawn while one watches, the four effects, the
rite's numbers against the act's. `gm-core`: the frame, the seats (companions on the free marks, a place passed
over, who keeps his own), a role's stance, a body's place and facing, a beat's places,
seconds to ticks at both rates, the dark, the eye in the act's four rooms and through
`eye`, the rules; a held body (its frames, a blow, a bane, a pulse, a mind's clock), what
a hold ends, a put. `gm-content`: a row with every kind of beat, one bad row for every
refusal, the game's rows. `gm-net`: no glide for a body that was put; the hold.
`gm-server`, the runner in simulated time: a cast of 1, 2, 5, 1+3 and 5+15; every
refusal; nine endings with the gift counted; who is not in the cast; a member no place
is left for; the short row; a row that stages nobody; a body a scene is about; 20 Hz and
64 Hz; a game master's word. `gm-server/tests/scenes.rs`, over the protocol: a zone and
two clients. `gm-tools`: the rows name what exists; every anchor of the game's maps.

## 8. What a later scene needs

| Scene | Can the table say it? |
|---|---|
| **A boss who speaks, then attacks** | yes: `about = "body"`, the party as cast, `words` in `says`, the `gift` starts the fight, `anchor_after` keeps him still while the dark lifts. Owed with the first such row: its trigger (the party enters his room, before he sees them), and the map's check walking a creature's post at its posted yaw |
| **Somebody who speaks to one among a crowd; a town crier** | yes for the first: `stage = "none"`, `cast = "alone"`: nobody is held or moved, twenty may listen at once. The crier needs one thing more: a cast by a radius (`cast = "near"`), one branch of 3.2 |
| **An ending in which bodies walk** | one beat to add, `walk` (the zone's: a role, a place, seconds), which changes `place_at` and no caller; a map entity for `about = "point"`; a longer `lasts` (a limit of the check) |

## 9. The review of 2026-12-25 and what came of it

The spec was read against the code by a second reader before it was built (28 findings).
Taken: the rite's frame is the stone's and looks to the point, one direction to check (A1);
a status's pulse is no blow and no danger (A2); a hold lets go every body, stands up one
who sat or crouched (3, 4); a bane is not laid on a held body (5); a lost line takes the
body out, and a returner is a late arrival (6); one fight lock, the runner's (7); the
frames of a held client are neutral and carry the zone's facing (8); every living body
counts in the eye's line (11); the act's three steps of choosing a stand, a look point of
the row's own (12); a held mind's clock runs (14); a traveller leaves the cast at his
ticket (15); a scene over in its lead moves nobody (16); `within` (17); the short row by
anchor and by every player of the cast (18); `stage = "none"` (20); `anchor_after` (21);
the zone's sight learns the flag (22); boxes, not a round distance (23); the row's key is
a `String` and a waiting press is dropped (25). The player's (9, 10, 26) are section 5.
Not taken: a busy sentence of the row's own (20: one sentence serves the three rows); the
check of a body's marks at a creature's post (21: owed with the first row about a body);
a map entity for `about = "point"` (19: the type exists, no map names one in this wave).
Accepted as it is: minds take a held body as gone, so a companion left outside the room
waits as it does for a traveller (27).

## 10. Rejected, and why

- **The client plays the scene alone, as the rite's act did.** Nobody is held or unhurt,
  other clients see a man sit down, and a second watcher has no scene.
- **A scene that settles its outcome when it has been watched.** A skipped, cut or missed
  scene must change nothing of the game's state: the promise of 1.
- **Moving a part by a beat of the picture's.** An onlooker would see a shut lid while the
  cast sees it open: the state carries its motion instead (6).
- **A ghost plus `unhurt` for the hold.** A ghost's yaw follows its frames and every rule
  of travel reads the flag; the town's `unhurt` would have to be put back as it was.
- **A flag set for the tick of the put.** A body whose distance band leaves that tick out
  would glide: a parity.
- **Round distances between marks.** Bodies are boxes (9, finding 23).
- **A fight lock that reads `fought_at`.** A poisoned mate shuts every chest (3.1).
- **A hub column for "has seen this scene".** The zone's memory for as long as it runs is
  enough for a raid; a zone that restarts plays the whole row once more.
- **A row per colour of key.** `ink = "given"`: the starter hands the colour with the key.
