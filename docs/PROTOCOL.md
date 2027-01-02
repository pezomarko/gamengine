# Wire Protocol

Status: v66 (the deed of taking a thing at a place, and its `Take`, section 72; v65 the deed of carrying a thing, section 71; v64 whom a player spoke to, and the deed of speaking, section 70; v63 the quests' shape in the pack: a kind of deed and an optional letter, section 69; v62 a bolt, an area and a hit say their ability, section 68; v61 whom an area hurts in the pack, section 67; v60 a body's time is the zone's: the frame ledger lives every number, and a snapshot tells the client's frames to spare, sections 4, 7.1 and 66; v59 the questions in the content, section 65; v58 an area ahead of the body in the pack, section 64; v57 an ability's recovery in the pack, section 63; v56 a stage's part, section 62; v55 no friendly fire, section 61; v54 the homing upgrade's switch, section 60; v53 the dungeon's doors and chests, section 59; v52 where a scene's words stand; the rite is a scene, section 58; v51 scenes, and the dungeon's doors, section 57; v50 getting up is seen, section 56; v49 the Yard's teacher, section 55; v48 the stairs teach, section 54; v47 what hangs on a practice rack, section 53; v46 who did what, section 52; v45 what other weapons wake, section 51; v44 the rite's late answer, section 50; v43 the dungeon in order, section 49; v42 the HUD tells the truth, section 48; v41 to v39 as sections 47 to 45 say; v38 the journey, START.md 5, section 44; v29 to v37 as sections 39 to 43 say; v28 bodies, BODIES.md 3, section 38; v27 the smith and the forge, ITEMS.md 6.6: `SmithBuy`, `Forge`, `SmithResult`, `ForgeResult`; v23–v26 as GEAR.md 12 says; v22 three body places, section 34; v21 the sheathed weapon, section 33; v20 an overlay a body place, section 32; v19 a thing worn into a named hand, section 31; v18 the item bar, section 30; v17 the off hand and the Taunt's source, section 29; v16 the six elements, section 28; v15 the RPG body's facing, section 27; v14 the crouch seen, section 26; v13 and before as the sections say; v9 after Phase 14: the ability a stance belongs to, section 21; v8 of Phase 14: what a body holds, `Look`, and the pack's prop keys, section 20; v7 of Phase 12: two types for the control stream's two directions, parties, lines through the hub and a trade asked for, section 19; v6 of Phase 11: buying at a stall and wearing, section 18; v5 of Phase 9: reports, section 16; v4 of Phase 8: WebTransport as a second carrier, section 15; v3 of Phase 7: companions
and command, section 14; v2 of Phase 3 with the reliable messages of Phases 4 and 6, sections
12 and 13). `gm-net` implements exactly this document; the test vectors in section 2
are unit tests. Decisions from PLAN.md 2.1, 2.3 and 11.3 are binding here. When the code and this
document disagree, the document wins and the code is wrong; changes to either go in one commit.

Protocol version byte: **7**. Any change to sections 2–5 or to the layout of a message of
the control stream (`FromClient`, `FromZone`; one enum, `Control`, before v7) bumps it. Section 11 lists what v2 changed over v1, section 14 what v3 changed over
v2, section 15 what v4 changed over v3, section 16 what v5 changed over v4, section 18 what
v6 changed over v5, section 19 what v7 changed over v6.

Section 10 records the independent design review this version went through and what changed.

## 1. Transport

- QUIC. Native clients use `quinn`; browsers use WebTransport, a session of which carries the
  same datagrams and the same control stream (`docs/WEB.md` 2: the zone listens for it on a
  second port; what differs there is listed in section 15). Same semantics, one protocol.
- **Unreliable datagrams**: input frames (client → server), snapshots (server → client), pings.
  One datagram is one message; a message never spans datagrams. Payloads are capped at
  **1,100 bytes** (`MAX_DATAGRAM_PAYLOAD`), well under the 1,200-byte initial QUIC MTU minus
  framing, so nothing depends on MTU discovery or on VPN/PPPoE paths. A snapshot that would not
  fit drops the farthest entities' updates for that tick (they are still tracked and catch up on
  the next tick); the server counts the event. A record the client has is carried forward
  stale, one it never had is left out. On a map the cap drops `excess / 6 + 1` records an
  encode, whatever each frees, by distance alone, as it always did. On land (2026-12-25, review
  RW2: WORLD.md 6) a dropped record frees what it cost, a changed record's delta of about 6
  bytes carried and a record written whole of 16 to 19 left out (F1: reckoned at 6 whatever it
  freed, the cap dropped every first-sight record of a client with no baseline of some 80
  bodies or more, tick after tick, and on land such a client was sent nobody), and the cap
  undoes the open sky's choice from its end: the bodies of its count go first, farthest first,
  and its party, its target, whoever it fought, its companions and whoever is within touch last
  (F4). The same fault stands on a map (WORLD.md 13, open). The zone's report says the drops a
  client a second (`cap_drops_s`).
- **Reliable stream**: one bidirectional control stream opened by the client right after the
  handshake. Messages are `bitcode`-encoded values of `FromClient` one way and `FromZone`
  the other (section 8), each prefixed by a big-endian **u16 length**. A message longer than 65,535 bytes is a protocol error.
  Whoever waits for datagrams beside it reads it through `control::Reader`, which keeps the
  bytes of a message that has not all come. (Until 2026-12-24 the native client, the zone and
  the bots raced `control::recv` against the datagrams in one `select!`. That is two reads that
  must not be dropped half way, and a snapshot that came first dropped them: what had been read
  was gone, the next two bytes of the stream were taken for a length, and the connection heard
  nothing of the zone any more, or ended on a message that did not decode. Every message in two
  packets with a snapshot between them did it. Of 72 players joining a zone one after another,
  23 no longer heard everything within ten seconds on a line of 20 ms that loses nothing; at 1%
  loss 69, of whom 11 never got the content pack and 16 were cut off. The browser client keeps
  a buffer of its own and never had it.)
- **Congestion control**: a fixed window (64 KiB, `FixedWindow`) that never shrinks. The traffic
  is a small application-limited rate; a loss-based controller would throttle 64 Hz datagrams
  under the random loss we must survive (3% loss halves NewReno's window every few seconds) and
  queue stale snapshots. The datagram send buffer is small (4 KiB) so quinn drops the oldest
  queued snapshot instead of delivering it late. The per-player budget gate (section 9) is what
  keeps the rate honest.
- Certificates: the zone presents a self-signed certificate generated at start (or loaded from a
  file). Clients trust a certificate DER passed on the command line or, in Phase 4, receive the
  zone's certificate hash from the hub in the session token. There is no "accept anything" mode.
- Idle timeout 10 s, QUIC keep-alive every 2 s. Keep-alives keep a connection alive whether
  or not its client still plays, so the zone has a rule of its own: **a client that has sent
  no input datagram for 10 s is kicked** (`Kick("no input for 10 seconds")`; 60 s for the
  first input after a join, because a client may be loading the map; a ghost waiting for
  another zone's claim is exempt).
- A `Reject` or a `Kick` is followed by the close, not accompanied by it: after `Reject` the
  zone finishes the stream and waits up to 1 s for the client to hang up, after `Kick` it
  closes 0.5 s later. A connection closed under an unread message can take the message with
  it. **That holds for every `Kick`** since 2026-12-25: a zone that stopped, and one whose
  character another zone claimed, closed in the same instant until then, and the player read
  that his connection was lost. A zone that stops tells everybody at once and waits until the
  last of them has hung up, 0.5 s at most.
- The entry token (hub-signed, ed25519, HUB.md 3.1) rides in `Hello.token`. A zone started
  without `--hub` accepts an empty token (development and tests); under a hub the token is
  mandatory, the zone verifies it offline, claims the character at the hub, and takes the
  player's name and build from the hub's answer (`Hello.name` and `Hello.build` are ignored).

## 2. Bit packing

All datagram payloads use one bit writer. Rules:

1. Bits are written **MSB-first** into bytes: the first bit written is bit 7 of byte 0.
2. `bits(v, n)`: the `n` low bits of `v`, most significant bit first. `n` is 0..=64.
3. `bool` = `bits(v, 1)`.
4. `uvar(v)`: unsigned variable length. Groups of 7 bits from the least significant group up;
   each group is written as one continuation bit (1 = another group follows) then the 7 data bits.
   At a byte boundary this is exactly LEB128.
5. `svar(v)`: zigzag (`(v << 1) ^ (v >> 63)`) then `uvar`.
6. `finish()` pads the last byte with zero bits. Readers must tolerate trailing pad bits and must
   fail (not panic) on reading past the end.

Test vectors (hex bytes after `finish()`):

| Writes | Bytes |
|---|---|
| `bits(0b101, 3)`, `bits(0b1111, 4)` | `BE` |
| `uvar(0)` | `00` |
| `uvar(127)` | `7F` |
| `uvar(128)` | `80 01` |
| `uvar(300)` | `AC 02` |
| `svar(0)`, `svar(-1)`, `svar(1)`, `svar(-2)` | `00 01 02 03` |
| `svar(-64)` | `7F` |
| `svar(64)` | `80 01` |
| `bits(1, 1)`, `uvar(300)` | `D6 01 00` |
| `bits(0xABCD, 16)`, `bool(true)` | `AB CD 80` |

Quantization (all deterministic, round half away from zero):

| Quantity | Encoding |
|---|---|
| position component | `svar(round(x * 4))`: 1/4 world unit (≈ 0.8 cm) |
| velocity component | `svar(round(v * 8))`: 1/8 u/s |
| yaw | `bits(round(yaw mod 360 * 10) mod 3600, 12)`: 0.1° |
| pitch | `bits(round((clamp(pitch, -90, 90) + 90) * 10), 11)`: 0.1°, 0..=1800 |
| move axis | `bits(round(clamp(a, -1, 1) * 127) as i8 as u8, 8)` |

Dequantization divides back; the simulation runs on the dequantized values on both sides so the
server compares like with like when it reconciles.

Ticks are `u32` and compare with **wrapping arithmetic** (`a.wrapping_sub(b) as i32`), like TCP
sequence numbers. Zones restart long before a wrap (2.1 years at 64 Hz), but nothing may break
if one happens.

## 3. Datagram header

| Field | Bits | Notes |
|---|---|---|
| version | 8 | must equal 1, else the datagram is dropped and counted |
| kind | 8 | 0 `Input`, 1 `Snapshot`, 2 `Ping`, 3 `Pong` |

## 4. Input datagram (client → server)

Sent once per client tick, as soon as the tick's input is sampled. Carries the newest
**1..=4 consecutive frames**: three consecutive datagram losses (0.0003% at 3% loss, once in
a few hours at 64 Hz) cost one tick of movement, anything less costs nothing (PLAN.md 11.3).

| Field | Bits | Notes |
|---|---|---|
| ack_tick | 32 | newest server tick whose snapshot was decoded; 0 = none yet |
| view_tick | 32 | server tick the client is displaying for other entities (its interpolation time); 0 = none. Used for melee lag compensation (section 7.4) |
| frame_count − 1 | 2 | 1..=4 frames |
| first_tick | 32 | client tick of the oldest frame; frame `i` is tick `first_tick + i` |
| frames | 100 each | oldest first (97 before v18) |

Frame:

| Field | Bits | Notes |
|---|---|---|
| buttons | 16 | bit 0 jump, 1 crouch, 2 primary, 3 secondary, 4 guard, 5–8 ability 1–4, 9 sit (pressed: sit or stand, v33; never used as interact before), 10 unused (the viewport switch until v11: the camera is the mode's, MODES.md 2), 11 command (the command stance, COMPANIONS.md 5.1), 12 reload, 13 scope held (MODES.md 3.2), 14 use a kit (MODES.md 11.3, v12), 15 reserved (must be 0) |
| yaw | 12 | 0.1° |
| pitch | 11 | 0.1° |
| forward | 8 | i8, −127..=127 → −1..=1 |
| side | 8 | i8, right positive |
| ability | 8 | slot activated this tick (1-based), 0 = none |
| held | 2 | the weapon in hand of a gun build (MODES.md 3.7): 0 the primary, 1 the secondary, 2 the knife; 3 is malformed |
| target | 32 | the body an activation this tick is aimed at (MODES.md 5.3); 0 = none |
| use_slot | 3 | v18: the item cell a `use` this tick is of (LOOK.md 3.2), 1–4; 0 = none named, which is the first cell's; 5–7 are malformed |

Movement direction lives in `forward`/`side` only; there are no forward/back/left/right buttons
(the Phase 0 skeleton listed both, which was redundant).

Server rules (the frame ledger; the first rule rewritten 2026-12-28, v60):
- **A body's clock is the number of its frame, and the zone lives every number exactly
  once, in order, none skipped.** (The director, 2026-12-28, playing in a browser: "I see
  cooldown on browser only counts down while focus is on that tab, that means cooldown is
  client only? could be exploited?" It was the zone's, and it could: every cooldown, cast
  step and status of a body is timed by the number of the frame that runs, and the zone ran
  any number above the last. One frame numbered 385 past the last, then the press, used a
  six-second ability again 13 ticks after its first use; ten numbers a tick ran the clock
  ten times too fast through the queue's drops; and a client that sent nothing, a hidden
  tab's, stood still in time, a leap hanging in the air.) A number is lived with **the
  client's own frame** if it came before the number's turn, and else with **an idle frame
  of the zone's**: no key, no press, the body looking and holding what it did
  (`Mover::idle_input`). A frame for a number that is over (`tick <= last lived`) or
  already queued is ignored; a frame from a datagram that arrives after a newer one still
  slots into the queue in tick order (UDP reorders), so the redundancy is never wasted.
  Each queued frame keeps the `view_tick` of the datagram that carried it. Which numbers
  the zone lives itself:
  - **one the client is past**: the queue's oldest frame is not the next number (the
    datagrams that carried it were all lost, the queue overflowed, or the client put its
    clock forward: 7.1). Lived at once, before the frame behind it, a credit each like any
    frame;
  - **a silent body's**: the zone waits for a client's frames up to **8 ticks owed**
    (`SILENCE_TICKS`, the bucket's burst: 125 ms in a zone of 64 ticks a second, 0.4 s in
    the town's 20), as it always did: a tick in which nothing ran is
    one tick owed, and each number past the first that runs in one tick takes one off.
    With 8 owed and nothing to run, the tick is lived: with the frame in reserve if it is
    the next number, else idle. From then on the body lives one number a tick: it falls,
    its statuses and burns run out, its cast ends, its cooldowns pass, and it stands
    where others see it stand. Why 8: up to the burst the client's frames, when they
    come, are all still run (two a tick, below), so a silence that short costs nothing,
    as before; a tick past the burst could not have been made up whatever came, so the
    zone lives it. The acceptance test's line (9: 75 ± 10 ms, 3% loss) never came near:
    in 240,000 ticks of it one number was lived idle, a frame lost four datagrams in a
    row. Each tick in which a frame of the client's ran forgives 1/64 of a tick owed
    (`OWED_FORGIVEN`): a clock up to 1/64 slow, a line that grew longer and a client
    that held back a tick (7.1) owe nothing after a while, and a client that sends
    slowly to slow its body's time gains at most that sixty-fourth.
  The body of a client that has not sent its first frame is not begun: it stands as it
  was put (a browser loads the map first), and its first frame's number is where its
  clock begins. A tick in which none of the client's own frames ran is counted as
  *starved* for diagnostics, the zone's idle frames or not.
  **What no client can do:** every number costs a credit, so in any `N` ticks of the
  zone a body lives at most `N + 8` numbers, whatever is sent: a jump in numbers, a flood,
  datagrams reordered or repeated (`gm-core`'s `clock_tests`: the second use of an ability
  comes no sooner than its cooldown less 8 ticks, a cast's step and a status's end
  likewise). The slack is the bucket's burst, the 8 ticks (125 ms at 64 Hz) an honest
  client needs to catch up after a hiccup. Nor can it run the body's time behind: 8 ticks, and a sixty-fourth.
  Rejected: refusing a number too far past the zone's count (a clock a thousandth fast is
  past any fixed bound in minutes, and a refused client stays refused: the body stands for
  good); a clock of the body's own beside the frame numbers, that only the zone advances
  (every timed field of the predicted state is a number of this clock on both sides, a
  cooldown's end is not on the wire, and `last_input_tick` is read in 71 places of five
  crates' sources, most of them as the time: those would have had to be moved, and the
  wire to carry the second clock); `Zone::quiet` (WEB.md 3.3 until this day: after two seconds of silence
  the body let go of what it did and was put on its ground by hand; removed).
- Dejitter: the server keeps **one frame in reserve** (a frame runs only when a newer one is
  already queued), so one tick of arrival jitter never starves the simulation, at the cost of one
  tick (15.6 ms) of added input latency. With four or more frames queued it runs two per tick
  until the queue drains. Measured in the acceptance test, this took starvation from 14% of
  ticks to about 1% at 75 ± 10 ms one-way latency.
- Rate limit: a token bucket per client with **1 credit per server tick, burst 8**, one credit
  per executed frame, and at most **3 frames per server tick**. A client cannot execute more than
  64 frames per second on average, so sending inputs faster than the tick rate buys nothing.
  The zone's idle frames cost a credit like the client's own (v60). Frames arriving over
  budget wait in the queue; beyond 32 queued frames the oldest are dropped, and their
  numbers are then lived idle (the client will be reconciled to the server's state; that is
  the price of flooding). A client whose clock runs fast filled the queue this way until
  v60, and its frames waited half a second each from then on; now it is told (section 5,
  `input_spare`) and waits (7.1).
- `ack_tick` must name a tick actually sent to this client within the last 64 ticks; anything else
  is treated as 0 (full snapshot follows).
- `view_tick` is clamped to `[server_tick - max_rewind, server_tick]` where
  `max_rewind = min(13, half_rtt_ticks + 8)`: the client's measured one-way latency (QUIC RTT
  estimate / 2) plus the interpolation delay (6 ticks) plus 2 ticks of jitter, never more than
  200 ms. A low-ping client cannot claim a 200 ms rewind.
- Malformed datagrams (bad version, short, reserved bits set) are dropped and counted per client;
  100 in a minute kicks.

## 5. Snapshot datagram (server → client)

One per client per server tick. Delta-compressed against the **baseline**: the snapshot of
`ack_tick` the client last acknowledged, provided it is at most 60 ticks old and still in the
server's per-client history; otherwise `baseline_tick = 0` and the snapshot is full.

The server keeps, per client, the **reconstructed** snapshot for each tick it sent: exactly the
entity table the client rebuilds from the wire (section "Reconstruction" below). Deltas are
always computed against that table, never against what happened to be on the wire.

| Field | Bits | Notes |
|---|---|---|
| server_tick | 32 | ≥ 1 |
| baseline_tick | 32 | 0 = full snapshot |
| last_input_tick | 32 | the body's clock: the number of the last frame lived, the client's own or the zone's idle one (section 4); drives reconciliation. 0 = none |
| input_spare | 8 | v60, signed: the client's frames to spare. How far the newest frame number the zone has had from this client is past `last_input_tick`, less the one frame that waits in reserve; kept to −128..=127, either end read as "not told". 0 while the frames come just in time; more when more wait than the zone needs (a fast clock); less when the zone has lived a number before the client's frame for it came (−1: the newest came for the number just lived). The client keeps its clock by it (7.1) |
| own block | | the client's own resources and statuses, always in full (below) |
| entity_count | uvar | |
| entities | | records, ascending id |
| removed_count | uvar | entities present in the baseline and gone now |
| removed | uvar each | ids |

Own block (never delta-encoded: it is small and the client must adopt it exactly):

| Field | Bits | Notes |
|---|---|---|
| stamina | uvar | whole points |
| focus | uvar | whole points |
| status_count | 4 | 0..=8 |
| per status: status | 5 | `Status` index (MATRIX.md 8; 4 bits until v17) |
| per status: remaining | uvar | frame ticks left, relative to `last_input_tick` |
| per status: magnitude | svar | `round(magnitude × 16)` |
| per status: stacks | 3 | |
| per status: source | uvar | v17: the entity that applied it (0: nobody). A Taunt's is who the body is turned to (MATRIX.md 8) |
| guns | 1 | v11: 1 for a gun build (MODES.md 3.8), then for the primary and the secondary each `magazine` (uvar) and `reserve` (uvar), and 1 bit: the one in hand is being reloaded |
| bar | 4 × uvar | v18: the item bar (LOOK.md 3.2): how many of each cell's stack the body carries, then 3 bits: the cell in use, 1–4, 0 for none (v12–v17: one uvar, the kits, and one bit) |

Entity record:

| Field | Bits | Present when |
|---|---|---|
| id | uvar | always |
| mask | 9 | always. bit 0 SPAWN, 1 POS, 2 YAW, 3 PITCH, 4 VEL, 5 ANIM, 6 HEALTH, 7 FLAGS, 8 STATUS |
| kind | 4 | SPAWN. 0 player, 1 projectile, 2 area |
| spawn info | | SPAWN, by kind (below) |
| pos | 3 × svar | POS. **Absolute** quanta when SPAWN is set, **delta** against the baseline record otherwise |
| yaw | 12 | YAW |
| pitch | 11 | PITCH |
| vel | 3 × svar | VEL. Absolute when SPAWN (or the baseline record has no velocity), delta otherwise |
| anim | 8 (+ uvar) | ANIM. When the stance is a script's (windup 3, swing 4, recovery 5, cast 10), the **acting ability** follows as a uvar: the `AbilityId` of the script (the pack's index and one). ANIM is set when either changes (v9, section 21) |
| health | uvar | HEALTH |
| flags | 10 | FLAGS. bit 0 alive, 1 on ground, 2 guarding (block held), 3 dashing, 4 jump held, 5 script running, 6 parry window or whiff recovery, 7 commanding (in the command stance; own entity only), 8 crouched (MODES.md 3.5; v14, every body), 9 in the RPG mode (MODES.md 5.1; v15, every body) |
| status | 24 | STATUS. A bit per `Status` index: the cosmetic summary for other entities (auras); 16 bits until v17 (`STATUS_BITS`). Bit 23 is no status: the receiver's own body walks through this one (`PASSES`, section 7.5, 2026-12-27) |

Spawn info: player → `frame` 2 bits (0 colossus, 1 striker, 2 caster, 3 infiltrator), `team`
2 bits (0 none), `aspects` 6 bits (a bit per element, MATRIX.md 5; v16, none is neutral), `armour` 2 bits (cloth,
leather, mail, plate): everything that makes a build readable at a glance. Projectile → `owner`
uvar, `def` uvar (ability index in the owner's kit), `input_tick` uvar (the owner's client tick
that fired it, for matching the owner's predicted copy), `ability` uvar (v62: the ability that let
it go, the pack's index and one). Area → `owner` uvar, `def` uvar (0 when
triggered by a projectile or a parry), `radius` uvar (largest extent in whole units), `harmful`
1 bit (it deals damage, or puts a status on whoever stands in it that is not Regen, Haste,
Fortify or Stealth: what its look says, so a client can draw a telegraph and a sanctuary
differently), `ability` uvar (v62, as a projectile's); its `pos` is the origin and it is removed
when it expires.

Entity ids are **monotonic** within a zone process and never reused, so a delta can never be
applied to a different entity's baseline record.

Rules:
- A field is sent when it differs from the baseline record, or when there is no baseline record
  (SPAWN set: every field the server sends for this entity is included). SPAWN therefore repeats
  on every tick until the client acks a snapshot containing the entity; the client cannot miss it.
- **Reconstruction**: the decoded snapshot is the baseline table with `removed` ids deleted,
  listed records applied (fields not received are copied from the baseline record), and every
  baseline entity that is neither listed nor removed **carried forward unchanged**. Both sides
  perform this identically; the server's per-client history stores the result.
- An entity that is unchanged since the baseline is not listed at all (carry-forward costs zero
  bytes). An entity that is not scheduled this tick by its distance band is likewise not listed
  and is **not** in `removed`.
- **Which of the two an unlisted record is, the client has to know** (2026-12-24): the first says
  how the body is now, the second how it was at the baseline, which is what the client acked some
  ticks ago and so older than what it has seen since. Until then it took both for news, and every
  body in the half and the far band (from 512 u, in the arena and the dungeon) was put back two to
  four ticks on every tick between two updates: 18 u of a runner's way at 1,000 u, thirty times a
  second. The client reads the schedule the zone keeps (`gm_net::bands`, by its own distance and
  128 u more, for the two may differ): on a tick the body is not listed for certain, an unlisted
  record is no sample. A body that is again exactly as the baseline had it is shown so at the next
  tick it is listed for certain, six ticks at the most.
- `vel`, the `jump held`, `script running` and `commanding` flags and the own block are sent
  for the **own entity only**. `health` is sent for the own entity, for the bodies of the
  viewer's party (its companions) and for creatures (COMPANIONS.md 13); a record that is not
  scheduled this tick keeps the health of its baseline. Nothing else about other players'
  resources is sent; their `status` mask is the aura, not the numbers.
- On a map, only entities in the PVS of the client's eye leaf are sent (PLAN.md 1.2, 8); on a
  land, whom the open sky's rule chooses (docs/WORLD.md 6: no PVS, a far radius and a count,
  the same 128 u and companions, the same bands; no wire change). An entity counts
  as in the PVS when the leaf of its origin or of its eye point is in the row. The client's own
  entity is always sent, and so is any player within **128 u** of the client's eye whatever the
  PVS says: a body that close can block the client's movement, and prediction cannot handle a
  wall it was never told about (a pillar corner is exactly where this happens). At 4 m the
  anti-ESP value of hiding it is nil. Entities leaving the PVS appear in `removed`.
  A body under Stealth is sent only within its radius (MATRIX.md 8), and once more in the tick
  of a cast to a client that had it in its last snapshot, as it is in that tick whatever its
  band: the cast in which it hid, so that the smoke is drawn where it stood (`session::shown`).
- **The squad** (COMPANIONS.md 5.2): a client's own companions are always sent, wherever they
  are. While its body is in the command stance **with the button held**, it is also sent
  every entity in the PVS of each living companion's eyes, with the distance band taken from
  the nearest squad member. Nothing is sent that no squad member could see.
- Distance bands (PLAN.md 1.2), measured from the client's eye to the entity's origin:
  full rate to 512 u; every second tick to 1,536 u; every sixth tick beyond (≈ 10.7 Hz).
  Those are ticks of the 64 Hz combat rate; at another rate a band keeps its time, not its
  count, rounded to the nearest tick and never under one (`gm_net::bands`): a 20 Hz town lists
  the half band every tick and the far band every second tick (100 ms), so the far interval
  never exceeds the client's interpolation delay (7.3). Projectiles, the own entity and any
  entity absent from the baseline (first sight) are always full rate.

Client rules:
- The client keeps the last 64 reconstructed snapshots keyed by `server_tick`. A snapshot whose
  `baseline_tick` is unknown is dropped and counted (the server's baseline is the client's own
  ack, so this only happens after the client evicted it).
- Every input datagram acks the newest reconstructed `server_tick`.
- A `removed` entity stays in the interpolation buffer until the client's render time
  (section 7.3) passes the removal tick; it is not hidden the instant the datagram arrives, or
  the last 100 ms of its visible movement would be cut.

## 6. Ping / Pong

`Ping`: `bits(client_ms, 32)`. `Pong` echoes the same 32 bits. Reserved for Phase 4 clock
statistics; Phase 2 uses the QUIC RTT estimate on both ends.

## 7. Simulation contract

### 7.1 Ticks
Server ticks start at 1 and advance at the zone rate (64 Hz combat). Client input ticks start
at 1 and advance with the client's own fixed step. Reconciliation works in client-tick space
(`last_input_tick`), interpolation in server-tick space (`server_tick`). The server may live
0, 1, 2 or 3 of a body's numbers in one server tick (section 4); because every number is
lived exactly once, the state after number `t` is the same on both sides regardless of when
it ran, when the frame that ran was the client's.

**A body's clock is the zone's (2026-12-28, v60; the director's question is in section 4).**
The number of a frame is the body's clock, for every cooldown, cast step, status, reload and
item's use on both sides, and it was the client's to count: the two were "**not**
synchronised", and "no clock synchronisation is needed for either" stood here. Now the zone
lives a body's numbers in order, one a tick of its own on average, with or without the
client (section 4), and **the client keeps its clock to the zone's** (`gm-net`'s
`ClientState::keep_time`), by what it knows of its own time and by the two numbers every
snapshot carries, `last_input_tick` and `input_spare`:
- **The client lost time** (`ClientState::lost`: a frame that took longer than the ticks
  the client makes for one, gm-client's eight: a hitch, a tab that was hidden). It knows
  before the zone's word could come, a round trip later, so it says it itself: the numbers
  of the time lost are skipped before the next frame is made, lived idle in the prediction
  as the zone lives them (a number the client is past, section 4), and the frames made
  now run. Without it (a caller that does not say: the two rules below) a hitch of 20
  ticks on the acceptance test's line cost 26 idle numbers and 15 corrections of up to
  2 u, the client's frames being for numbers that were over until the zone's word of it
  came; with it 12 and none.
- **The zone has lived past the own clock** (`last_input_tick` above the own tick: a tab
  that was hidden, a hitch longer than the zone waits). The body is where the snapshot has
  it, at once, and the next frame made is numbered from the zone's clock: past it by the
  frames that were in flight when the frames last came in time, and one. The numbers in
  between are not sent; the zone lives them idle and the prediction does the same (up to
  64 of them), so the zone's word for them is what was predicted. Every timed field of the
  predicted state is a number of this clock, so a cooldown that ended in the zone's time
  has ended on the client's bar with the jump, and one that has not shows what the zone
  has left of it. No further ahead than that: the zone waited 8 ticks, and a client back
  from a hitch makes its 8 frames a frame for the time it lost (`MAX_STEPS_PER_FRAME`),
  which are those 8.
- **Frames made after the clock was last changed come too late** (`input_spare` below 0
  about a newer number than the last snapshot's: a hitch too short for the first rule, a
  line that grew longer than the zone waits). The clock goes forward by how late they
  were and 6 (`MADE_UP`: what the zone can make up at once, two short of its credits),
  the same way. One snapshot about an old number moves nothing: frames that are only
  delayed still run when they come.
- **Frames to spare** (`input_spare` 2 or more through a second of snapshots: a clock that
  runs faster than the zone's, or what a jump overshot). The caller of `local_tick` is
  asked to wait that many ticks less one (`take_slip`): the game client pays them a
  quarter of each frame's time, so the body drawn never steps back; a bot puts its next
  tick off. One frame to spare is a cushion and is left.
A clock a thousandth slow starves the body a tick in a thousand, as before, and is
forgiven (section 4). **Measured** (`gm-server`'s `tests/body_clock.rs`: one client and one
zone over a simulated line, 150,000 ticks, 39 minutes): a clock a thousandth fast waits
2.5 ticks at the zone on a near line and 7.5 on the acceptance test's (an exact clock: 1.5
and 6.5), no frame dropped, no correction, 142 ticks waited; on `main` at 51f64814 the same
client's frames waited 31.5 and 35.5 ticks, half a second, from the tenth minute on, with a
frame dropped and a correction every thousand ticks. A tab hidden for 6.5 s after a
six-second ability: the cell is ready in the frame the tab is shown in and the press is
taken within the line's round trip and 6 ticks; hidden in a leap, the body has landed for
everybody and the client has it there in its first frame. A hitch of 20 ticks in a run, on
a near line, the acceptance test's and one of 220 ms each way: 11 or 12 numbers lived idle
(the hitch less the 8 the zone waits), one jump, no correction, and the frames wait one
tick longer at the zone from then on (2.5 for 1.5, 7.5 for 6.5, 16.5 for 15.5: the one
frame to spare that is left).

**2026-10-15, the zone's run as code.** `crates/gm-server/src/zone.rs` became the directory
`zone/`: `Run` (zone/run.rs) holds what the loop carried from tick to tick (the sessions,
the hub's slots, the market mirror, the parties, the minds, the recorder, the counters),
`start` and `finish` are its two ends, and `tick` (zone/step.rs) is the stages in order,
each a method timed into the report's phases: the events in (one method per
`ClientEvent`, by family: arrivals, gear, market, social, travel, conduct), the once-a-
second bookkeeping, the minds' pre-step and the simulation step, the looks, the
director's events (minds.rs), the simulation's (outcomes.rs), the snapshots and their
datagrams (snapshot.rs), the recorder. `run_with_web` is the `select!` over the deadline
and the shutdown, nothing else. A connection (net.rs) is likewise `handshake`, `admit`,
`greet`, then a `Client` handling each datagram and each control message. Nothing on the
wire changed.

### 7.2 Prediction and reconciliation (own entity)
1. Each client tick: sample input, quantize it to the wire frame and **dequantize it back**
   (the server runs exactly those values), run `gm-core` (`sim::step_mover`) for the own entity
   against the newest known positions of other players, store `(tick, input, predicted mover
   state)` in a ring of 128.
   **A wire yaw's direction is the same bits on every target** (2026-12-24, the architect,
   under Josip's delegation): for each of the 3,600 yaws the wire carries,
   `movement::yaw_vectors` gives the bits the Linux server has always given, on the server, on
   a native client of any system and in both browser builds (gm-core's `movement/yaw.rs`: the
   angle taken as before, its sine and cosine worked in f64 by `+ - * /` alone and rounded
   once, the nearest f32 at all 7,200 values, then moved one unit in the last place at the 84
   where glibc's sine or cosine is not the nearest; pinned by
   `every_wire_yaw_gives_the_servers_bits`). Until then a browser build's sine,
   compiler-builtins' own, was a unit in the last place from the server's at 82 of the 3,600
   yaws, and its prediction left the server's by a hair on every tick at one of them. A yaw
   the wire cannot carry still takes the platform's sine; a held turn (`lock_yaw`: the
   magnet, a turn toward a target, a taunt, from `yaw_toward`'s `atan2`) is one, so a dash
   begun under it may still differ by a hair. On `main` at 21997202 the browser builds' wasm
   grew by 888 and 881 bytes (WebGPU, WebGL; packed +806 and +1,498, brotli's noise: the same
   change gave +323 and -136 on 673404b5) and the native client by 64. Rejected, measured on
   673404b5: a table of the 3,600 (+29,006 and +29,011 bytes, +15,067 and +13,050 packed); a
   quarter of it (today's bits have no symmetry, the angle being rounded before the sine: the
   half turn's fails at 1,746 of 1,800 yaws); the libm crate on every target with its 82 corrections (+3,994 bytes
   in the WebGPU build, which links none of it yet; +580 in the WebGL build, where naga does);
   a sine new on every target (every pinned movement hash and replay would move for a
   difference nobody can see); and leaving it (the land's contract promises agreement).
2. On a snapshot with `last_input_tick = t`: compare the server's own-entity state with the
   predicted state stored for `t`. If position differs by more than **2 u** or velocity by more
   than **16 u/s**, replace the state at `t` with the server's and replay inputs `t + 1 ..= now`.
   Below tolerance nothing happens (quantization noise, PLAN.md 11.3 "tolerance-based"). 2 u is
   6 ms of running; anything smaller is invisible, anything larger is a real disagreement (usually
   a body-block against a player whose position the client only had interpolated).
3. Corrections are applied to the simulation state instantly; the renderer may smooth the eye
   over up to 100 ms (cosmetic, never affects the simulation). Before a server position is
   adopted it is nudged out of solid (`movement::nudge_position`, QuakeWorld's
   `PM_NudgePosition`): the rounded position can land exactly on a clip plane, which the hull
   tracer classifies as solid and then refuses to move, while the server's true position sits
   `DIST_EPSILON` away. Without the nudge a client pressed against a wall corner froze for as
   long as the server kept it there (found by the acceptance test's correction log).
4. Ability activation, cooldowns, stamina, focus, self-applied statuses, the guard state and
   every `MoveSelf` are part of the predicted mover state and replay deterministically. Attacks,
   projectiles, areas and statuses put on us by others are the server's: the own block's
   resources and statuses replace the predicted ones at the acknowledged frame before the
   replay (stamina and focus are whole points, rounded: since 2027-01-01 a prediction within a
   point and a half is moved to the nearest the rounding allows, in every frame since and with
   no replay, and one within half a point stands; a status's `remaining` is re-anchored to the client's frame clock), a cleared `script
   running` flag drops a predicted script the server interrupted, a cleared `guarding` flag
   releases a broken block, and a cleared `parry` flag closes a parry window the server resolved
   (a landed parry ends at once, with no whiff recovery). A cooldown's end is not in the own
  block: it is a number of the body's clock, the same on both sides, and the clock is the
  zone's (7.1). Projectiles are not predicted beyond spawning a local copy that is
   replaced by the server's when a record with matching `(owner, input_tick)` arrives.
5. A correction counts as *explained* in the diagnostics when, within 8 server ticks, the own
   health, status mask or guard state changed, the entity died or respawned, another body was
   within 128 u (always sent, so it can block), the own entity was in a positional ability, or
   only the velocity disagreed (wall contact resolved a frame apart because of the quarter-unit
   rounding of the adopted position); everything else is an unexplained correction and the
   netcode tests bound those.

### 7.3 Interpolation (other entities)
Render time for other entities is `newest_server_tick - delay`, with `delay` = 6 ticks (94 ms)
plus one extra tick per snapshot gap observed in the last second, capped at 13. Those are ticks
of the 64 Hz combat rate; at another rate the delay keeps the time, not the count:
`ceil(6 × hz / 64)` and `ceil(13 × hz / 64)`, never under 2 ticks (a snapshot on each side) and
a ceiling at least 2 above the floor. A 20 Hz town shows others 2 ticks (100 ms) behind, 5
(250 ms) at worst. The delay shrinks
by one tick per second without gaps. Positions and angles are interpolated between the two
**samples** bracketing the render time. A sample is the entity's record at a tick on which it
changed; a snapshot that carries the record forward unchanged (the band skipped the tick, or
the body did nothing) adds none, it only marks the entity seen. Interpolating between the
carried copies instead would hold a far body for five ticks and cross the whole gap in one:
the walk cycle stalling and the body jumping forward. When a body changes after more than one
band interval of rest, a rest sample one interval back is added first (the body was where it
was through the last tick its band listed it), so the move starts from there rather than
snapping to where it already is; no later than a snapshot that said so, since a tick lost on
the way is not a tick of rest (2026-12-24: a runner stood for it). When only the older sample exists (a gap, or a body standing
still), the entity holds its last position; no extrapolation. **A projectile is the exception**
(2026-12-24): it never rests, so it is shown from the tick of its first sample to the last
tick whose table had it, and not before or after. (Every other entity is shown at its first
sample until the render time gets there. A bolt so shown hung in the air for the delay, and at
its end for a round trip more: a removal is only listed against a baseline that had the
entity, and one that lives a tick or two is in none.)

**Time runs, it does not step** (2026-12-24; the refinement Phase 3 left). The render time
above is read off the newest snapshot, and that wanders: a snapshot is read by the first frame
after it came (up to a frame late, twenty times a second in a town), it comes when the line and
the zone's own clock let it, and the delay grows and shrinks by whole ticks (50 ms in a town).
Until now every body was moved by as much each time: the owner's "they stutter a bit". A client
that draws goes through `gm_net::client::Shown`: the shown tick advances by the frame's own
length, at a pace up to a quarter faster or slower until the error is made good (an error of
50 ms: a tenth faster), jumps only when it is 250 ms out (the line was away), and never passes
the newest snapshot. The `view_tick` of the input frames is the stepped one still: it says what
the client has, and the two differ by a fraction of a tick. Ticks a client compares are doubles:
in singles a zone up for eighteen hours at 64 Hz had half ticks left between two numbers.

**The way a body goes** is not `vel`, the step between two samples: a place is told to a quarter
of a unit, and of the three units a stroller goes in a town's tick that is some five degrees
either way, another five every tick. `ClientState::travel` reads it from 90 ms before the shown
tick to 90 ms after (as far as it is known), and is what a drawing is turned by (LOOK.md 13.9).

### 7.4 Lag compensation (melee)
A `MeleeArc` activated by a frame is resolved against other entities' positions at the
attacker's `view_tick` (the interpolation time the attacker was looking at), rewound from the
server's position history and clamped as in section 4. The server keeps 32 ticks of history per
entity (the rewind bound plus the longest windup and active window). Projectiles are **not** rewound: they spawn at the attacker's current server position
and are then stepped forward `server_tick - view_tick` ticks (after the same clamp) in the
spawning tick. Each caught-up tick is swept against the targets' **historical** positions at that
tick, so the catch-up hits exactly what the attacker saw and nothing more; a client that inflates
its measured latency (delaying acknowledgements) only buys itself older target positions. The
clamp bounds the catch-up to 200 ms whatever the client claims.

### 7.5 Collision
World: BSP hull traces (gm-bsp). Players against players: axis-aligned box sweeps with the same
32 × 32 × 56 hull, resolved inside the movement trace so sliding and stepping work against
players exactly as against walls. One exception, the same on both sides: a body whose own box,
as its step begins, is inside another's by more than a unit on every axis is not held by that
body for that step (two bodies that ended up in each other, at a crowded spawn or after a
blink, walk apart instead of being stuck for good). One that is in another by a unit or less
is held by it as by a wall at the face it is nearest to: it goes away from it and along it, and
no further in (until 2026-12-24 every one of its sweeps began in a solid and it could not take a
step: a creature raised half a unit inside a companion stood there for 400 seconds, and the
companion with it). And since 2026-12-24 **a commander and its
companions do not collide, either way** (`Player::commander` in the zone); everybody else
collides with both, and so do two companions of one squad. A client knows its own by `Squad`
(section 8), which it is told already, and leaves them out of the boxes it predicts against
(`ClientState::set_squad`): no wire change. A client of before that date is corrected as it walks
into one.

**Bodies at peace walk through each other** (2026-12-27; docs/WORLD.md 16, W6's 5.5 rider, the
architect's decision of that day). Two players' bodies (no creature's), either of them at peace,
do not collide, either way; nor does any body with one that has run no frame yet (WORLD.md 16,
"Not yet in"). One rule in the zone, `Zone::passes_through`, read by the movement pass and by the
snapshot. A client is told which bodies its own walks through by the **last bit of the status
mask** (bit 23, `gm_net::snapshot::PASSES`), set in its own snapshots on each such body, and it
leaves them out of the boxes it predicts against. The bit is free: the statuses fill bits 0 to
20 of the 24 the wire carries and grow from the bottom, and every reader of the mask asks only
the statuses' own bits. So no new protocol number: a client of before reads the bit as nothing
and is corrected as it walks into such a body. The bit is the receiver's ("you pass this one"),
not the body's ("this one is at peace"): a client cannot tell a player's body from a creature's
(the party is not on the wire), and its own peace alone would not say whom it passes. It costs
nothing on a body whose bit does not change; a body that gains or loses it sends its 24-bit mask
once. Rejected: the client deriving it from the journey (it knows only its own); a new flag bit
(`flags::BITS` would grow, and with it the protocol's number, for what a free bit carries).
2026-12-27 (package K15; review RV12, finding 4): "two players' bodies" is two players' own
bodies, no companion's. A companion follows its commander's peace in who hurts whom (WORLD.md
16) but not in who walks through whom: two companions of one squad collide, at peace or not, as
the line above says, and so does a companion with every body but its own commander. A lent squad
stands as four bodies beside its newcomer, not in one spot. No wire change: the bit is still the
zone's one rule, now narrower.

**A shut door is a wall to the prediction at the ticks it is one to the zone** (2026-12-26;
START.md 5, "Doors"; `ClientState::fixtures`). A `Fixture` is told as its motion begins and says
when it is over (`since + over`), so the client knows the tick a door goes before it goes. It
takes the own frame `k` to run at the zone's tick `newest + (k - last_input_tick)` of the newest
snapshot, a frame a tick, and asks for each frame, the replayed ones too, what is solid at that
tick (`Fixtures::solids_at`). Held by a test with a zone 0, 5 and 12 ticks away each way: a body
that runs into a shut door and on through it is corrected 0 times, and passes in the same frame
on both sides. On a stage with 80 ms each way: 0 corrections against the shut door; walking
through as it opens 0 or 1 explained one in three runs, as through a door already open. A change
of state with no motion is known half a round trip late (one correction of three frames): the
zone opens nothing so.

Hitboxes for damage are the archetype capsules
(VOCABULARY.md 3). Projectiles are swept as spheres against the world (point hull) and against
capsules.

## 8. Reliable messages

The control stream's two directions are two types (since v7, section 19): what a client
says and what a zone says. Each has its own numbering; three numbers are the same in every
version, so that a client and a zone of different versions can read each other's
handshake: `Hello` is 0 of `FromClient`, `Reject` is 14 and `Kick` is 25 of `FromZone`.
What a version adds goes at the end of its enum.

```
enum BuildChoice { Preset(String), Custom(Build) }

enum FromClient {
    Hello { version: u16, name: String, token: Vec<u8>, build: Option<BuildChoice>, team: u8 },   // 0
    Chat(String),
    Respec(BuildChoice),                       // applied at the next respawn (MATRIX.md 9)
    Travel(String),                            // to another zone (HUB.md 3.3)
    StallOpen,                                 // on the market tile the player stands on
    StallClose,                                // the own stall
    Order { slots: u8, order: Order },         // to the own squad, from the stance (COMPANIONS.md 5.3)
    Bye,
    Report { target: u32, reason: ReportReason },             // ANTICHEAT.md 5
    StallBuy { stall: i64, listing: i64, price: i64 },        // at the stall the player stands at (ITEMS.md 5)
    Wear { item: i64 },                        // an item of the inventory (ITEMS.md 2)
    TakeOff { item: i64 },
    // v7 (PARTY.md 4)
    PartyInvite { name: String },              // a character anywhere in the game, by name
    PartyAnswer { from: String, join: bool },  // the invitation of that character
    PartyLeave,
    PartyRemove { name: String },              // the leader takes a member out
    PartySay(String),                          // a line to the party: chat, with chat's limits
    Whisper { to: String, text: String },      // a line to one character anywhere in the game
    TradeAsk { with: u32 },                    // ask a body here for a trade, or answer its asking
}

enum FromZone {
    Squad(Vec<SquadEntry>),                    // to a commander: its squad, in slot order
    OrderRefused(String),
    Encounter { name: String, state: EncounterState },
    Loot { encounter: String, items: Vec<String>, coin: u32 },
    ReportResult(Result<(), String>),
    Trial { key: String, name: String, passed: bool, detail: String, secs: u32 },
    BuyResult { listing: i64, result: Result<(), String> },   // the answer to StallBuy, always
    WearResult { item: i64, result: Result<(), String> },     // the answer to Wear / TakeOff, always
    Welcome { entity: u32, server_tick: u32, hz: u16, map: String, map_hash: u64 },
    Content { pack: ContentPack, own: Build, team: u8, props: Vec<String>, worn: Worn },  // right after Welcome
    RespecResult(Result<(), String>),
    BuildApplied(Build),                       // the respawn switched the build
    TravelTicket { zone: String, addr: String, cert_der: Vec<u8>, token: Vec<u8>, web: Option<WebAddr> },
    TravelRefused(String),
    Reject(String),                            // 14, whatever the version
    Roster(Vec<PlayerEntry>),                  // to a joiner: everyone here, itself included
    PlayerInfo { id: u32, name: String, team: u8, model: Option<[u8; 32]>, kind: BodyKind },
    ModelRevoked([u8; 32]),                    // forget it, delete it (MODELS.md 7, 8)
    Stalls(Vec<StallEntry>),                   // to a joiner: every open stall of the zone
    StallOpened(StallEntry),
    StallClosed(i64),
    StallResult(Result<(), String>),           // the answer to StallOpen / StallClose
    PlayerLeft(u32),
    Killed { victim: u32, killer: u32 },       // killer 0 = world
    ChatFrom { from: u32, text: String },      // from 0: a line of the zone itself
    Kick(String),                              // 25, whatever the version
    // v7 (PARTY.md 4)
    Party(Vec<String>),                        // the hub's word on the client's party: names, the leader first
    Invited { from: String },
    Heard { channel: u8, from: String, text: String },        // 1 the party's, 2 a whisper, 3 one's own whisper as it went out
    TradeAsked { from: u32 },                  // the body `from` asks for a trade
    TradeOpened { trade: i64, with: String },  // the hub opened it: the window is the hub's from here
    Worn(Worn),                                // v23: what the own body wears changed its kit (last: Reject and Kick keep their numbers)
}

enum BodyKind { Human, Companion { owner: u32 }, Creature { def: u16 } }
enum Order { Follow, Hold, MoveTo([f32; 3]), Attack(u32) }
enum EncounterState { Engaged, Reset, Cleared { secs: u32 } }
struct SquadEntry { id: u32, name: String, role: u8, order: Order, max_health: u16, recruit: bool, doing: Doing }
enum Doing { Follow, Hold, Move, Fight(u32), Heal(u32), Wait(u32) }   // v42: 48
struct PlayerEntry { id: u32, name: String, team: u8, model: Option<[u8; 32]>, kind: BodyKind }
struct StallEntry { id: i64, pos: [f32; 3], yaw: f32, owner: String, frame: u8, armour: u8,
                    model: Option<[u8; 32]> }
```

`Build` and `ContentPack` are `gm-core::build` types encoded with `bitcode` (the vocabulary
is non-recursive for exactly this reason, VOCABULARY.md 14).

Handshake: connect → client opens the control stream → `Hello` → `Welcome` then `Content` (or
`Reject`, then close). The server sends snapshots from the tick after `Welcome`; the client
sends inputs after `Content`, since it cannot predict without the kit. `map_hash` is FNV-1a 64
of the `.bsp` bytes; a mismatch is a client-side error ("wrong map build"). `Hello.build` names
a preset of the zone's content or carries a full build; the zone validates it against MATRIX.md 9
and rejects the join with the reason when it fails (`None` = the zone's default preset).
`Hello.team` 0 lets the zone balance; the zone keeps the smaller team filled first. A `Respec`
is validated immediately (`RespecResult`) and takes effect at the player's next respawn, when
`BuildApplied` tells the client to switch its prediction; `BuildApplied` is also sent on every
respawn so a client can never run the wrong kit for long. The content pack is 5–10 KB on the
wire and must fit one control message (65,535 bytes).

Travel (HUB.md 3.3): `Travel(zone)` asks the zone to hand the character to another zone; the
zone answers `TravelTicket` (the other zone's address, certificate and a fresh token) or
`TravelRefused`. On a ticket the client says `Bye`, connects to the other zone with the token
in `Hello`, and loads the map that zone's `Welcome` names. Its body stays here as a ghost
(visible, hittable, no inputs run) until the other zone claims it or 10 s pass.

`Hello.name`: 1..=24 bytes of printable UTF-8 after trimming; anything else is rejected.

Who is here (Phase 6): a joiner receives one `Roster` with every player of the zone, itself
included (400 players with 24-byte names and models fit one message), and everybody else one
`PlayerInfo`. `model` is the id of the avatar model the player wears (MODELS.md 7), absent for
the frame's mannequin; a `PlayerInfo` for a known id replaces what was known (a respawn on
another frame changes what is worn). Model ids never ride in snapshots. `ModelRevoked` tells
everyone to forget a model that was taken down.

The market (ECONOMY.md 7): a joiner receives `Stalls`, then `StallOpened` and `StallClosed` as
they happen. A stall's keeper is drawn from the `StallEntry` (frame, armour class, model) as a
body that does not move; it costs no snapshot bytes. `StallOpen` and `StallClose` are answered
by `StallResult`; the zone forwards at most one such request per player per second to the hub
and drops the rest unanswered. `StallBuy` shares that gate and `Wear` and `TakeOff` have one
of their own, and all three are always answered (`BuyResult`, `WearResult`), a refusal by the
gate included: section 18, ITEMS.md 5. A map has at most 512 stall tiles, so `Stalls` always
fits one message.

Minds (COMPANIONS.md): `Roster` and `PlayerInfo` list companions and creatures like players,
with their `kind` (a creature's `def` indexes the content pack's creatures, which is where a
client gets its name and its maximum health). A commander is sent `Squad` whenever a member or
an order of its squad changes, also when an order ends by itself; `role` is 0 heal, 1 tank,
2 scout, 3 dps. `Order` is accepted only from the command stance with the button held, at most
eight a second, for the squad slots named by the bits of `slots`; `Attack` must name a living
body the client is being sent, `MoveTo` a point with a way to it. Anything else is answered
`OrderRefused`. `Encounter` goes to the participants and to whoever stands in sight of the
encounter's creatures; `Loot` and `Trial` to the human they concern (`detail` says why a trial
was not passed, or, for a pass, what the ledger said).

Chat (CLIENT.md 5): `Chat(text)` is relayed to everybody in the zone as `ChatFrom { from,
text }`, `from` being the speaker's entity id. The zone checks it where it arrives, in the
connection's own task, before the zone's thread sees it: a line is 1 to **200** characters
after trimming, with no control character and none that cannot be seen (zero-width and
directional marks). An **account** may say **5 lines in 10 seconds** (a bucket of 5, one
back every 2 s; under a hub the bucket is the account's, shared by its characters and kept
a minute past its last connection, so that coming back does not fill it; without a hub it
is the connection's). A line over that, and a line that is not one, is not relayed but
answered to its sender alone (`ChatFrom` with `from` 0: the zone's own voice, which is
also how a client tells such a line from a player's). Refusals are forgotten one every
ten seconds; **thirty** that are not end the connection (`Kick` "flooding the chat"). The
zone as a whole relays at most **10 lines a second** (a burst of 30); a line over that is
dropped and its sender told. A character the receiver's font lacks is drawn as `?`.

A reliable message is never dropped, with one exception: a client whose queue of 256
undelivered messages is full is disconnected, but a chat line is not queued for a client
whose queue is half full (somebody else's talk is not worth a connection, and the room
that is left is for what must arrive).

## 9. Budgets and the acceptance test

Phase 2 acceptance (PLAN.md 11.8): playable at 150 ms round trip and 3% datagram loss in
`turmoil`; under **30 KB/s per player** in each direction with 16 players, measured as UDP bytes
reported by QUIC (`ConnectionStats`), so QUIC overhead counts. `budgets.toml [net]` holds the
number; `scripts/check-netcode.sh` gates it.

"Playable" is asserted, not felt. The turmoil test (`crates/gm-server/tests/netcode.rs`) runs
16 bots for 30 simulated seconds at 75 ms one-way latency (±10 ms jitter) and 3% independent
loss each way, and asserts:
1. Reconciliation corrections above tolerance that have no visible cause (no hit, no death or
   respawn, no other body within blocking distance): fewer than 1 per bot per 10 s. Corrections
   caused by the server pushing the player (knockback, body-blocks against players whose
   positions the client only had a few ticks stale) are counted and reported but are legitimate.
2. Input starvation: under 1% of server ticks per bot.
3. Snapshots: the wire may lose them, the game may not. Every snapshot the zone builds leaves
   it (`ZoneReport::snapshots_built` and `snapshots_left`, the second by QUIC's count of
   frames), and every one that reaches a client is shown, or is late, a newer one having come
   (`BotReport::snapshots_arrived`). In a row a bot misses 6 at most (94 ms).
4. Melee with lag compensation: a swing aimed at where the attacker *sees* a target moving at
   full speed registers on the server.
5. Bytes per player per second in both directions under the budget.
6. Every word of the reliable stream, on the same line: 24 players join one after another,
   each racing its messages against its snapshots as the client does, and each hears the pack,
   the roster and everybody who joins after it.

**The bar of 4 missing in a row, until 2026-12-24.** It failed on GitHub three times in two
days ("max gap 5"), each time for another bot, and the question was whether a client drops
good snapshots after a loss. It does not. In 556 instrumented runs of that test, two of which
failed, a client missed what the wire dropped (886 a run) and what a newer one had overtaken
(235 a run), and the first to arrive after a gap was always decoded: its baseline is the
client's own last ack, which no loss takes away. The five of one failing run were the
16,298th, 16,315th, 16,334th, 16,352nd and 16,374th datagram of the zone's socket, all
dropped; those of the other the 22,168th, 22,186th, 22,204th and 22,222nd, dropped, and the
snapshot after them, overtaken by a millisecond. That is this test's luck: the socket draws
every client's losses from one seeded stream, the zone sends about 18 datagrams a tick (16
snapshots and two of QUIC's own), and the stream of seed 7 has several places where four or
five losses lie 16 to 24 apart. Whichever client's turn falls on them misses as many in a row
(45 of the 556 runs had four, 17 of those at the 22,168th). By independent loss alone five in
a row come in one run of 1,000, six in one of 27,000 and seven in one of some 700,000. So the
bar is where luck does not reach, and what the game answers for is counted and not guessed
from a gap. Rejected: another seed (its stream has its own places), a loss model that spares a
client (then it is not the independent loss of 11.8), a rerun.

One loss is neither, and is QUIC's: about a round trip after a join quinn moves the connection
to its second id and retires the first, and a snapshot still under the first that is overtaken
by that packet is thrown away (one snapshot in every third run, at most one a connection).

Expected at 64 Hz with 16 players in one room: snapshot ≈ 14 B header + 16 × ~6 B records ≈
110 B payload + ~45 B QUIC/UDP/IP framing ≈ 155 B × 64 ≈ 10 KB/s down; inputs ≈ 46 B payload
+ framing ≈ 90 B × 64 ≈ 5.8 KB/s up.

## 10. Design review log

**2026-09-30, v1 draft reviewed by Gemini 3.1 Pro** (independent review requested before
implementation; verdicts are ours):
- Accepted: baseline must be the reconstructed table, not the wire payload (carry-forward rule
  made explicit); reused frames on input starvation would desync reconciliation (frames now run
  exactly once, starvation just skips the tick); catch-up was a speed hack (token bucket added);
  `view_tick` must be bounded by measured latency (clamp added) which also bounds the projectile
  forward step; removed entities must leave at render time, not on arrival; 0.5 u tolerance was
  too tight (2 u / 16 u/s); 4 redundant frames instead of 3; loss-based congestion control would
  throttle datagrams (fixed window); payload cap 1,100 B; monotonic entity ids; wrapping tick
  arithmetic; the acceptance test list in section 9.
- Rejected: "projectile SPAWN can be missed" (SPAWN repeats until acked by construction);
  "drop the removed list" (PVS-boundary flicker is rare and explicit removal is what makes the
  client's state provably equal to the server's; revisit if measured); Cubic/BBR instead of a
  fixed window (the rate is known and gated; a fixed window is what a raw-UDP game does anyway).
- Deferred: time-scaled interpolation buffer drain (Phase 3), `SO_RCVBUF` tuning on the real
  socket (Phase 4 with the 200-bot swarm).

**2026-09-30, implementation reviewed by Gemini 3.1 Pro** (after the acceptance test passed):
- Accepted: late datagrams' frames were dropped because they compared against the newest queued
  tick (now inserted in tick order, duplicates ignored, only executed frames refused); `view_tick`
  was taken from the newest datagram instead of the one that carried the frame (now per frame);
  the projectile forward step swept current positions (now historical, see 7.4); the per-client
  control channel was unbounded (now 256 messages, a client that stops reading is closed); the
  acknowledged frame is kept in the prediction ring for re-comparison; a forward-stepped
  projectile's lifetime is shortened by the lag; per-tick shared body list instead of one per
  player; PVS rows borrowed instead of copied; oversize snapshots drop several records per
  re-encode. The client tick wrap now also restarts the consecutive frame run.
- Rejected: "dead inputs are replayed after respawn" (only frames the server will execute alive
  are replayed; frames run while dead are acknowledged and dropped first).

## 11. Changes in v2 (Phase 3)

- Snapshot: the own block (stamina, focus, statuses) after `last_input_tick`; the entity mask is
  9 bits with `STATUS` (16-bit aura mask); flag bit 5 `script running`; entity kind 2 `area`;
  player spawn info carries team, aspects and armour class.
- Control: `Hello` carries a build choice and a team; `Content`, `Respec`, `RespecResult` and
  `BuildApplied` added; `PlayerInfo` carries the team.
- Measured cost (turmoil, 16 bots, 150 ms, 3% loss, test_room): 5.6 KB/s up, 9.2 KB/s down per
  player (v1: 5.6 / 8.5). With the full kits on the arena map: 5.3 KB/s up, 10.3 KB/s down.

## 12. Changes in v2.1 (Phase 4)

- Control: `Travel`, `TravelTicket`, `TravelRefused`; `Hello.token` mandatory under a hub,
  `Hello.name`/`Hello.build` ignored then. The datagram format is unchanged; the version byte
  stays 2 (sections 2–5 did not change).

## 13. Changes in v2.2 (Phase 6)

- Control: `Roster` (a joiner used to receive one `PlayerInfo` per player), `PlayerInfo.model`,
  `ModelRevoked`; `StallOpen`, `StallClose`, `Stalls`, `StallOpened`, `StallClosed`,
  `StallResult`. Every send of a reliable message disconnects a client that does not drain
  its queue (before, only `Killed` did; the others were dropped silently).
- Interpolation delay is a time, not a tick count (7.3): 2 to 5 ticks at 20 Hz instead of 6 to
  13 (300 to 650 ms).
- The datagram format is unchanged; the version byte stays 2.
- Measured (loopback, the town, 100 strolling players all in view of each other plus one
  viewer): at 20 Hz 4.0 to 5.8 KB/s down and 1.8 to 2.1 KB/s up per player; at 64 Hz 13.4 KB/s
  down and 5.6 KB/s up. At 20 Hz the worst of the 100 bots had 0 or 1 unexplained correction
  in its minute over three runs (the budget of section 9 is one per 10 s).

## 14. Changes in v3 (Phase 7)

- Input: button bit 11, `command`.
- Snapshot: `health` for the viewer's party and for creatures; flag bit 7 `commanding` on the
  own entity; animation state 12 `command`; one more bit, `harmful`, in an area's spawn info;
  own companions always sent; squad sight while commanding.
- Collision (7.5): a body that begins a step inside another is not held by it.
- Control: `Order`, `OrderRefused`, `Squad`, `Encounter`, `Loot`, `Trial`; `PlayerEntry` and
  `PlayerInfo` carry `kind`. The content pack carries `creatures` and `trials`, and abilities
  carry `squad` and `creature`.
- The version byte is 3: the datagram format changed (the area record).
- Measured: one leader with three companions in the Warden fight (simulated network, 150 ms,
  3% loss) 4.7–5.3 KB/s down, 5.5 KB/s up, 0 unexplained corrections in 24 runs of two to four
  minutes; 16 leaders with their squads in the dungeon (loopback, 67 bodies) 17.9 KB/s down on
  average, 19.3 KB/s for the worst. The arena test of section 9 is unchanged (10.3 KB/s down).

## 15. Changes in v4 (Phase 8)

- **A second carrier.** A WebTransport session (HTTP/3) carries exactly sections 3 to 8: the
  datagrams as WebTransport datagrams, the control stream as one bidirectional stream opened
  by the client. `docs/WEB.md` 2 is the contract for the listener, its certificates and what
  a browser does with it. What differs from section 1 on that listener: eight unidirectional
  and eight bidirectional streams are allowed (HTTP/3 opens three unidirectional streams of
  its own and the session's CONNECT is a bidirectional one), and a session whose peer cannot
  take a 1,100-byte datagram is refused. A zone treats clients of both kinds alike.
- Control: `TravelTicket` gains `web: Option<WebAddr>` (the destination's WebTransport
  listener: its URL and, for a pinned certificate, its SHA-256). The version byte is 4: the
  message's layout changed.
- The input-idle kick and the grace after `Reject` and `Kick` (section 1).
- Measured (headless Chromium, loopback, the arena with 15 native duelists): the browser
  client receives 64 snapshots a second with no gap; zone → browser 7.0–8.7 KB/s, browser →
  zone 6.6–6.7 KB/s as the zone's QUIC statistics count UDP bytes (a native client sends
  5.5: HTTP/3 datagram framing and the browser's acknowledgements make the difference); 0 or
  1 unexplained correction in 40 s. A QUIC bot and a WebTransport bot in one zone over real
  UDP: 9.4–9.5 KB/s down and 9.6–9.7 KB/s up each in the test room.

## 16. Changes in v5 (Phase 9)

- Control: `Report { target, reason }` (client → zone; reasons `aim`, `griefing`, `other`)
  and `ReportResult(Result<(), String>)` (zone → client). `docs/ANTICHEAT.md` 5 is the
  contract: one report per client per 30 s, of a client-driven body in the zone or one that
  left within two minutes. The version byte is 5.
- Nothing in sections 2 to 7 changed. What the zone *keeps* changed: each executed frame's
  claimed view tick is remembered beside the clamped one of 7.4 (`Player.view_claimed`,
  bounded to 32 ticks). Hits and projectiles are still resolved against the clamped tick;
  the aim statistics of ANTICHEAT.md 4 read the claimed one.
- A zone started with `--replay-dir` records every tick as a full-zone snapshot with this
  document's snapshot codec (section 5) and its own event list; the file format
  (ANTICHEAT.md 3.2) carries its own codec version, so a later change to the control
  messages leaves recorded fights readable.

## 17. Changes in Phase 10 (still v5)

- No message changed. What the zone does with `Chat` did (section 8): it is checked and
  limited where it arrives, the zone has a ceiling, a full queue drops chat instead of the
  client, and a flood is kicked.
- A join the zone refuses after it claimed the character at the hub (no body free after
  all), and a client that goes away before `Welcome` and `Content` were written, give the
  character back to the hub at once (`Release`, HUB.md 3.8). A character that joins again
  replaces its own body before the zone's room is counted.
- A client now speaks to the hub in the players' messages (HUB.md 3.8) and shows screens
  (CLIENT.md); nothing a zone sees of it is different.

## 18. Changes in v6 (Phase 11)

- Five messages, **appended** to `Control` after `Trial`: client → zone `StallBuy { stall, listing, price }`, `Wear { item }`
  and `TakeOff { item }`; zone → client `BuyResult { listing, result }` and `WearResult {
  item, result }`, each naming what it answers (ITEMS.md 5). The zone asks the hub for all
  three (`ZoneEconOp::StallBuy`, `Wear`, `TakeOff`): it is the zone that knows where a body
  stands and whether it is in a fight.
- **What a version adds goes at the end of `Control`** (of its own enum since v7, section
  19), whichever way it travels: the
  variants before it keep their numbers, so a client and a zone of different versions can
  still read each other's `Hello`, `Reject` and `Kick` and say what is wrong. A unit test
  pins the bytes of those messages to the ones the v5 build produced.
- **Reach**: a body buys at a stall when its feet are within 120 units of the middle of the
  stall's tile along the ground and within 96 above or below
  (`gm_net::control::stall_in_reach`; the client offers a stall by the same function).
- **The fight lock**: what a body wears does not change until it has neither dealt nor taken
  damage for 10 s.
- **Gates**: the stall requests (open, close, buy) share the gate they had (one at a time,
  one a second, per player); wearing has a gate of its own of the same size. A `StallBuy`,
  `Wear` or `TakeOff` the gate stops is **answered** with a refusal, where a stopped
  `StallOpen` or `StallClose` is dropped as before: these three are sent by a screen that
  waits for the answer. A request the zone refuses by its own checks did not ask the hub
  and does not count against the next. Before the gates, in the connection's own task, the
  three are limited to four a second with eight in hand; past that they are dropped unread,
  so a flood costs the tick loop nothing.
- **Patience**: the zone waits ten seconds for the hub's answer to a buy or a change of
  gear, then answers the client itself; a late answer to a change of gear is still applied.
- A refusal's text is for the person and is the zone's or the hub's own words (the table in
  ITEMS.md 5).
- Nothing in sections 2 to 7 changed: gear moves damage in the zone, and a client predicts
  none of it. A replay written before v6 reads as before (its frames carry no protocol
  version).

## 19. Changes in v7 (Phase 12)

- **Two types for the two directions.** `Control` was one enum of everything either side
  says; a client carried the code to write a zone's messages and to read its own. It is
  `FromClient` and `FromZone` now (section 8). The browser build lost 62,834 bytes by it.
  The numbers of `Hello` (0), `Reject` (14) and `Kick` (25) are what they were, and both
  enums have more than sixteen messages, as the one had, so a message's number is still
  written as a plain byte (`bitcode` packs it when there are sixteen or fewer): the three
  messages of the handshake have the bytes they had in v5, and a unit test holds them to
  that. What one side cannot say is not read as something else: a zone's `Welcome` is no
  message of a client's.
- **People together** (PARTY.md 4): `PartyInvite`, `PartyAnswer`, `PartyLeave`,
  `PartyRemove`, `PartySay`, `Whisper` and `TradeAsk` from a client; `Party`, `Invited`,
  `Heard`, `TradeAsked` and `TradeOpened` from a zone. What the zone answers to a request
  is a line of its own (`ChatFrom` from 0); what the party is is in `Party`.
- **Gates**: the party's requests and `TradeAsk` share a gate of their own, of the size of
  the stall's and of gear's; they pass the connection's flood limit first. `PartySay` and
  `Whisper` are chat: checked as a line is and taken from the account's bucket in the
  connection's own task, with `Chat`. The zone's ceiling of ten lines a second is for
  what everybody hears; a party's line and a whisper go through the hub.
- **A health that is no longer sent.** Section 5's delta could say a new health and could
  not unsay one: a record whose health was sent in the baseline and is not sent now (the
  body is no longer of the viewer's party) is written whole, with `SPAWN`, and read
  without a health. Before parties changed nothing ever stopped sending one.
- **Nobody who left a fight comes back into it**: a `Hello` for a character whose last
  body left this zone while it was on the ledger of an encounter that is still engaged is
  answered `Reject("the fight you left here is not over: come back when it is")`; one for
  a character whose body is in such a fight here now is answered `Reject("your body here
  is still in a fight: come back when it is over")`, and the fight goes on with that body.
- A `Whisper` to a name no character can have is answered with a line of the zone (`nobody
  can be called that`) and counts for nothing; a name in any request is checked by its
  bytes before anything else.

## 20. Changes in v8 (Phase 14)

`PROTOCOL_VERSION` 8 (LOOK.md 6.2). The simulation is untouched; the control stream says
what a body holds, so that every client draws the same weapon in the same hand:

- `FromZone::Content` gains **`props: Vec<String>`**: the keys of every prop the zone's
  content names (`ability.prop`, `template.model`), in order of first appearance. The
  client finds the files in its bundle by key (CONTENT.md 6); the zone never reads one.
- `PlayerEntry` (in `Roster`) and `PlayerInfo` gain **`look: Look { held: u16, worn: u16
  }`**: indices into `props`, `u16::MAX` for nothing (`worn` is Phase 16's armour overlay
  and always `NONE` now). A client reads an index past the list as nothing.
- **`FromZone::Look { id, look }`**, at the end of the enum: a body's look changed (a
  weapon worn or taken off, a respec to another primary). The indices are of the session's
  pack: a zone restarts to change content and its clients reconnect.
- The zone chooses: the model of the weapon template worn (the hub's gear reading names
  the templates, HUB.md 3.9), else nothing (the primary ability's prop until 2026-10-13,
  LOOK.md 6.1); the gun mode's hand holds its firearm's prop (LOOK.md 6.4).

## 21. Changes in v9 (after Phase 14: seeing the fight)

`PROTOCOL_VERSION` 9 (LOOK.md 13). The simulation is untouched; a snapshot says one thing
more about a body, so that a client can draw a blow where it lands:

- An entity's record carries **the acting ability** with its stance: `EntityState.acting`,
  the `AbilityId` (the pack's index and one; 0 for none) of the script the stance shows,
  written as a uvar right after `anim` and **only when the stance is a script's**
  (`gm_core::sim::anim::acts`: windup, swing, recovery, cast). A body that stands, runs,
  guards or lies dead costs nothing more; a swing costs one byte on each of its three
  changes of stance. The zone sets it with the stance (`Player::acting`, from the running
  script's ability); the client has it as `RenderEntity::acting`.
- With it and the pack every client already has (`FromZone::Content`), a client knows the
  reach, the arc and the times of the swing any body in sight is making: the wedge
  `melee_hit_point` tests (VOCABULARY.md 5.1). Nothing is revealed that the shared
  animation set did not already show (MODELS.md 9: nobody's avatar may hide a windup); it
  is now exact instead of guessed.
- `gm_core::sim::script_anim(ability, elapsed)` is the rule that turns a running script
  into a stance, shared: the zone says it of every body, a client says it of its own body
  from its prediction (a round trip sooner).
- Replays record no acting ability (a replayed body's is 0): the viewer draws no wedges.


## 22. Changes in v10 (the game master's hand)

`PROTOCOL_VERSION` 10 (GM.md). Three messages at the ends of the enums, and one thing more
in the simulation's snapshots:

- `FromClient::Gm(GmOp)`: what a game master asks of the zone (a tempo over every script,
  numbers set outright on one ability, the content as loaded, a healing, a build worn
  now); `FromZone::Gm(GmNews)`: `Granted` after `Content` to a character the zone made a
  game master, `Tuning` with the tuning as it stands, `Refused` with why. A zone answers
  anyone else's `Gm` with `Refused("not a game master")`.
- **`Content` may come again** while playing: the zone's content was tuned (GM.md 2) and
  every client runs the new numbers from then on, the same build on the new pack; a client
  keeps its prediction and its tracks (`ClientState::set_sheet`), it does not start over.
- **An instant area stays for its echo** (section 5, `gm_core::sim::INSTANT_AREA_ECHO_MS`
  = 100 ms): an area with no duration pulses once and then stays on the wire, spent, so
  that it is in a snapshot; before, it was spawned, pulsed and removed within one tick and
  no client ever saw it.
- Hub protocol 10: `HubResponse::Claimed.gm` (the account is a moderator).
- `FromZone::Hit { target, amount, absorbed }` (added 2026-10-06, before v10 was
  committed): to the attacker, every blow its hand landed on another body, with what came
  off the target's health and what the target's block took. The number the client floats
  over the body (LOOK.md 13.8); nothing goes to anyone else, and the own hurts are read
  from the own health in the snapshot. A sparring fight is some blows a second a body:
  bytes on the reliable stream of no account. **Since v32** (section 39) to everyone in the
  zone, with `attacker`.
- `FromZone::Healed { target, amount }` (added 2026-10-06, likewise): to the healer, each
  pulse of a Regen its hand put on another body, with what the pulse gave back (nothing
  for a pulse at full health). Not sent when the healer is the target: the own health
  says it. Four a second a body healed, for the Regen's seconds.

## 23. Changes in v11 (the three modes)

`PROTOCOL_VERSION` 11 (MODES.md). The input frame grows from 63 to 97 bits (section 4):

- `held` (2 bits): the weapon in hand of a gun build; `target` (32 bits): the body an
  activation is aimed at. Every mode sends both; a mode that has no use for one sends 0.
- buttons 12 (`reload`) and 13 (`scope`); bit 10 (the viewport switch) is no longer read:
  the camera is the character's mode's, never a key's.
- `Build.mode` rides in `Content` and `BuildApplied` with the build (a build stored
  before v11 is read as `action`); `Ability` carries `chain`, `firearm` and `range`,
  `MeleeArc.assist_deg`, `MoveSelf.cancel_recovery`; the statuses `Knockdown` (14) and
  `Launched` (15) take the last two bits of the entity's status mask.
- `Projectile.speed` may be 20,000 u/s (a bullet, MODES.md 3.6); the sweep per tick is
  unchanged.
- The own block carries the firearm in hand's `magazine`, `reserve` and `reloading`
  (section 5, MODES.md 3.8), added with the gun mode.
- The animation states `DOWN` (13) and `RELOAD` (14).
- **The targeted body's health** (MODES.md 5.2): a snapshot carries `health` for the body
  the client's last executed frame named as its `target`, as it does for the client's
  party and for creatures; nothing else of that body changes.

## 24. Changes in v12 (rounds, kits and the quartermaster)

`PROTOCOL_VERSION` 12 (MODES.md 11). Nothing new in the control stream:

- button 14, `use` (a kit, `F`); bit 15 stays reserved.
- The own block carries `kits` (uvar) and one bit, a kit in use, for every build (section
  5): the client adopts both as it adopts the rounds, and drops a use the zone refused.
- The animation state `USE` (15).
- The `reserve` of the own block is now what the inventory holds of the firearm's stack
  (MODES.md 11.2); its encoding is unchanged.
- Hub protocol 11 and the players' protocol 4 (ITEMS.md 4).

## 25. Changes in v13 (the director played the gun again, 2026-10-07)

`PROTOCOL_VERSION` 13 (MODES.md 10.2, LOOK.md 13.11). The simulation's datagrams are unchanged:

- `FromZone::Hit` carries `at: [f32; 3]`, where the blow landed (a bolt's or a blade's point
  on the hull, the body's centre for an area or a pulse): the number is drawn there, not
  over the head, so a headshot reads as one.
- `FromZone::Impact { at, normal }`, appended: a bullet (a bolt at 10,000 u/s or more) met
  the world there; the client leaves a dark mark on the wall for twenty seconds. To every
  session of the zone, a few bytes a shot.

## 26. Changes in v14 (the crouch seen, 2026-10-08)

`PROTOCOL_VERSION` 14 (MODES.md 3.5, 10.2). One bit in the snapshot's entity record:

- `flags` is **nine** bits, not eight: bit 8 `CROUCHED`, set on every body whose crouch
  button is held on the ground (`Mover::crouched`). A client draws that body squatting and
  hangs its name and numbers lower; the RPG target pick and a bot's aim read its hitbox
  `CROUCH_DROP` (16 u) shorter, as the zone does. It is cosmetic for the own entity: the
  client recomputes its own posture from its input every tick and adopts nothing.
- The zone's rewind (7.4) records the posture with the position, so a bolt or a blade is
  resolved against a capsule as short as the body was at the shooter's view tick. Nothing
  of that is on the wire.
- **Since 2026-10-22** (MODES.md 12, no version change: nothing new is on the wire) the
  bit says the body is in the crouched hull, half the standing one, on the ground or in
  the air, in every mode; the drop is 22 u. A client predicts with the crouched box of a
  body that carries it, and its own posture is the zone's at reconciliation (a different
  one is a soft correction, adopted and replayed) before the rounded position is nudged
  in that hull. A client holding the maps of before is refused by the map's hash (8).

## 27. Changes in v15 (the RPG body stands as it was left, 2026-10-08)

`PROTOCOL_VERSION` 15 (MODES.md 5.1, 10.3). One bit in the snapshot's entity record:

- `flags` is **ten** bits, not nine: bit 9 `RPG`, set on every body whose kit is in the RPG
  mode. That body's frames carry its camera's yaw, which says nothing of where it stands
  facing: a client draws it running the way it goes (toward the camera too: no backpedal),
  turning to its `yaw` only for an action, and standing otherwise as it was left
  (`app::facing`). Nothing else reads the bit; the zone's aim, hitboxes and ledger are as
  before.

## 28. Changes in v16 (six elements, 2026-10-09)

`PROTOCOL_VERSION` 16 (MATRIX.md 5, 14). One bit in the snapshot's player spawn info:

- `aspects` is **six** bits, not five: a bit per element in MATRIX.md 5's order (Fire,
  Water, Grass, Electric, Ground, Air). All six clear is a neutral body. Nothing else on the
  wire changes; the elements' indices moved, so a v15 client would read the wrong colours
  and the wrong bit widths, and the version byte keeps it out.

## 29. Changes in v17 (the colossus's arms, 2026-10-09)

`PROTOCOL_VERSION` 17 (MATRIX.md 16, LOOK.md 6.5):

- `Look` gains **`off: u16`**: the prop in the off hand, an index into the pack's `props`
  like `held` (`NONE` for nothing). The zone chooses it: the prop of the build's **guard**
  ability (a shield for a shield wall), else nothing; a gun build's was `NONE` until
  2026-12-27 (LOOK.md 6.5).
- The own block's `status` index is **five** bits (seventeen statuses: `Taunt` is 16) and
  every status carries its **`source`** (uvar): the entity that applied it, which the
  mover reads on both sides to turn a taunted body to its taunter. An entity record's
  `status` mask is **24** bits (`gm_net::snapshot::STATUS_BITS`).
- Nothing else changes; a v16 client would read the own block's statuses one bit short, and
  the version byte keeps it out.

## 30. Changes in v18 (the item bar, 2026-10-09)

`PROTOCOL_VERSION` 18 (LOOK.md 3.2, MODES.md 11.3). Three bits in the input frame and the
own block reshaped:

- The frame carries `use_slot` (3 bits) after `target`: the item cell a `use` (button
  14) is of, 1–4; 0 names none and is the first cell's, so an old habit (`F`) still uses
  the kit. 5–7 are malformed. A frame is 100 bits.
- The own block carries the bar, four uvars (how many of each cell's stack the body
  carries), then the cell in use in 3 bits (0 none), where v12 carried one count and one
  bit. The client adopts them as it adopts the rounds, and drops a use the zone cleared.
- Nothing new in the control stream. Hub protocol 12 and the players' protocol 7 carry
  the bar's arrangement (ITEMS.md 4).

## 37. Changes in v25 (the shield's own block, 2026-10-16)

`PROTOCOL_VERSION` 25 (GEAR.md 7). `Worn` carries **`block: Option<Block>`**, the worn
shield's own numbers (the buckler narrow and cheap, the tower shield wide and slow),
which the kit plays in place of the guard ability's `block` verb when the guard is the
shield's; the client compiles the same kit, so a block's cost and arc are predicted as
the zone resolves them. Content v18 also gave abilities `heavy` and `ammo` (the bow's
arrows): both ride in the `ContentPack` as every ability field does.

## 36. Changes in v24 (the frames' stamina, 2026-10-16)

`PROTOCOL_VERSION` 24 (GEAR.md 6). `Worn` carries two more numbers, **`stamina_blows`** and
**`stamina_block`** (percent of a cost, 100 in nothing): the worn weapon's frame prices
the blows and the guard pieces' frames the guard and a block, and the client predicts
stamina, so the numbers ride with the kit (`Kit::blow_cost`, `Kit::guard_cost`) rather
than staying the zone's. The hub's reading grew the same way on its own wire
(`Gear.on_hit`, `status_taken`, `status_dealt`, the two stamina numbers; `HUB_VERSION`
18); what a blow's status does stays the zone's alone.

## 35. Changes in v23 (the worn kit, 2026-10-16)

`PROTOCOL_VERSION` 23 (GEAR.md 2 and 4). The worn gear reaches the owning client's sheet:

- **`Content.worn: Worn`** and **`FromZone::Worn(Worn)`**: `gm_core::build::Worn` is what
  the own body wears as its kit reads it, two indices into the content pack: the primary
  the weapon in the right hand brings and the guard the thing in the left hand brings,
  either `None` for nothing (the build's own plays). The zone derives it from the hub's six
  worn template keys with its looks (`gm_content::worn::worn_of`), puts it into the body
  at once (`Zone::set_worn`: the sheet compiled again, the body rearmed, every cooldown
  ready) and tells the client, which compiles its sheet by the same `Sheet::wearing` and
  rearms its prediction. `Worn` is the last message of the enum, so `Reject` (14) and
  `Kick` (25) keep their numbers for the handshake. Sent with `Content` at the claim, and as `Worn` after every
  reading that changed it and after a respawn that applied a build (the staff's bolt is
  the build's choice among its weapon's primaries). Nothing changes for other bodies:
  their `Look` drew what they wear already.
- A client never reads `items.toml`: what travels is the result, so a hub and a zone on
  different content versions disagree about nothing a client predicts with.

## 34. Changes in v22 (six places, 2026-10-14)

`PROTOCOL_VERSION` 22 (EQUIPMENT.md 10.8). One field narrows:

- **`Look.worn: [u16; 3]`**: one overlay a body place in the order chest, head, legs
  (`gm_net::control::BODY_PLACES` 3; seven in v20 and v21). The hands, the feet, the back
  and the shoulders are no longer places, so nothing is worn there to draw. Eight bytes
  fewer a `Look`; the version byte keeps a v21 client out, since it would read the roster
  long.

## 39. Changes in v32 (the others' numbers, 2026-10-21)

`PROTOCOL_VERSION` 32 (LOOK.md 13.13). Two messages of `FromZone` gain a field and an
audience:

- **`Hit { attacker, target, amount, absorbed, at }`**: `attacker` (0 = the world) leads.
  Sent to **every session of the zone**, not the attacker alone; the client draws the own
  hand's large, another's small, and one on the own body not at all.
- **`Healed { source, target, amount }`**: `source` leads, sent to every session likewise
  (a Regen on the own body too, when anyone else is in the zone). The version byte keeps
  a v31 client out, since it would read both messages short.

## 38. Changes in v28 (bodies, 2026-10-19)

`PROTOCOL_VERSION` 28 (BODIES.md 3, MATRIX.md 19; v27 was the smithy's). `BuildChoice` gained `Body(BodyChoice)`
(a body by key, the mode, the five attributes, the aspects, the actives bought), what a
player asks for at creation and at the trainer; `Build` carries `body: Option<u16>` (the
pack's index) in the content a zone sends and in every build on the wire; the pack
carries its `bodies`. `Worn` (`FromZone::Worn`, the hub's reading) gained `secondary`
(the hands' second move, BODIES.md 3.4 and 3.6), `techniques` (the primaries the weapon
in hand holds, 3.8) and the armour's base mitigation and weight (`armour`, `ward`,
`speed`, `regen`; 3.7), which the owning client predicts with. Nothing else moved.

## 34. Changes in v26 (no armour class, 2026-10-17)

`PROTOCOL_VERSION` 26 (GEAR.md 12, MATRIX.md 18). `SpawnInfo::Player` lost its `armour`
(two bits after the aspects), and `StallEntry` its keeper's `armour` byte; `Worn` on the
wire (the hub's `GearReading`, `HUB_VERSION` 19) lost its `class`. Nothing else moved. A
v25 client would read the spawn two bits short, so the version byte keeps it out.

## 33. Changes in v21 (the sheathed weapon, 2026-10-14)

`PROTOCOL_VERSION` 21 (EQUIPMENT.md 5.3 and 10 step 6, LOOK.md 6.7). One field is added:

- **`Look.sheathed: bool`**: `held` rests on the back, at `prop_back`, instead of in the
  right fist. The zone sets it for an RPG body that has neither dealt nor taken damage
  nor begun a swing or a cast for the fight lock's ten seconds (`GEAR_AFTER_FIGHT`,
  ITEMS.md 5: the one timer the body keeps), clears it the tick the body does any of
  those, and sends a `Look` on the change when the body holds something; a gun build's
  is never set, and the roster carries it. One byte more a `Look`, never on a snapshot.
  The version byte keeps a v20 client out, since it would read the roster short.

## 32. Changes in v20 (the body's places, 2026-10-13)

`PROTOCOL_VERSION` 20 (EQUIPMENT.md 5, LOOK.md 6.6). One field changes its layout:

- **`Look.worn`** is `[u16; 7]` where it was one `u16`: an overlay a body place, in the
  order chest, head, hands, legs, feet, back, shoulders (`gm_net::control::BODY_PLACES`,
  `gm_content::items::Place::BODY`), each an index into `props` or `NONE`. Twelve bytes
  more a `Look`, which is sent on a change and in the roster, never in a snapshot. The
  version byte keeps a v19 client out, since it would read the roster short.
- `WearIn`'s `place` takes the new codes (`gm_hub_proto::PLACE_HEAD` to `PLACE_RING2`).

## 31. Changes in v19 (the left hand, 2026-10-13)

`PROTOCOL_VERSION` 19 (ITEMS.md 2, LOOK.md 6.5 and 6.6). One message appended to
`FromClient`:

- **`WearIn { item, place }`**: `Wear` into a named place, a `gm_hub_proto::PLACE_*` (the
  right hand, the left hand, the body); answered by `WearResult` as `Wear` is. A one-handed
  weapon goes into the left hand beside another this way; `Wear` keeps putting a thing into
  its own place.
- `Look` does not change its layout; `worn` carries the armour's overlay now (it was always
  `NONE`), and `off` the item worn in the left hand before the guard's prop. The version
  byte keeps a v18 client out, since it could not say `WearIn` and would read the enum
  one short.

## 40. Changes in v33 (sitting, 2026-10-22)

`PROTOCOL_VERSION` 33 (SKILLS.md 2). Input bit 9 is `SIT` (it was `interact`, never sent).
`anim` 16 is `SIT`: a body sitting or standing up. Nothing else on the wire changes.

## 41. Changes in v34 and v35 (the skills rework, 2026-10-22)

`PROTOCOL_VERSION` 34 (SKILLS.md 3): the content pack carries `Cost.stamina_share` and
`focus_share`, and `Status` has `Fury` (17), `Cleanse` (18) and `Dispel` (19); the last two
are instant and never sent as a slot. 35 (SKILLS.md 4): `Worn` carries `essence` and
`signature`; `FromClient::Infuse { fee }` asks the smith to move the Essence into the weapon
in hand, answered by a line.

## 42. Changes in v36 (the ladder, 2026-10-22)

`PROTOCOL_VERSION` 36 (SKILLS.md 5): `Worn` carries `locked`, the kit's cells not yet earned
(`gm_core::build::locked`: the second move 1, the trick 2, the spell 4); the zone and the
client compile the same kit from it. `FromClient::Shrine` asks the shrine the player stands
at to wash every harmful status off the body, answered by a line. The word overtakes the steps
before it (they wait their turn among the inputs), so one pressed on the run came while the body
was still short of the shrine for the zone and was answered "Walk up to the shrine first.": since
2026-12-24 a press from no more than 160 units short waits for the steps, half a second at most
(`gm-server/src/zone/press.rs`, `tests/press.rs`: 116 units off at 306 units a second). An altar's
`FromClient::Altar` waits the same way.


## 43. Changes in v37 (the bodies' looks, 2026-10-23)

`PROTOCOL_VERSION` 37 (CONTENT.md 3.2, BODIES.md 3.1): `PlayerEntry` and `PlayerInfo`
carry `body`, the body the character is as an index into the pack's `bodies` (`None` for
a companion, a creature, a bot and a character from before the bodies), so that a client
draws the body's official look before its frame's and the overlays and patches cut and
baked for that look. Nothing else on the wire changes.

## 44. Changes in v38 (the journey, 2026-12-23)

`PROTOCOL_VERSION` 38 (START.md 5; the director's intent of 2026-12-23: the build is
played before it is fixed, the rite is an act, the Yard is a practice ground, and the
journey is data). This version lands every shape of it at once, so that the screens and the
zones are built against one wire; what a message does is built behind it, and until then
the zone answers `that is not built yet`.

**The content pack** carries the journey: `stages` (`StageDef { key, name, place, task,
lesson, zone, trial, opens, reward }`, in the order they are walked), `after` (`AfterDef {
key, name, text, zone, needs }`: what the world offers once the rite is done) and `start`
(`StartDef`: what the starter things are made of, the purse, the kits, the FPS firearm and
its shot). A body carries `suggested` (a spread of thirty points), `element`, `mode` and
`start` (`BodyStart`: the templates it holds and wears). A trial carries `own` (per mille of
its party's work in the fight that must be the candidate's own, or the last blow; 0: not
asked) and may name no encounter (an act: the first blow, the rite). The
shipped pack is 10,947 bytes on the wire (`MAX_MESSAGE_BYTES` is 65,535).

**Where a character stands**: `Journey { passed: Vec<String>, bound: bool }`, the keys of
the trials it passed and whether the rite (`RITE`, the trial `rite`) is among them. A stage
is done when its `trial` is in `passed`; the current one is the first that is not
(`ContentPack::current_stage`). `rite_pending()`: the Warden has fallen (`WARDEN`) and the
character is not bound.

Appended to `FromClient`:

| Message | Meaning | Answered by |
|---|---|---|
| `Practice(PracticeAsk)` | in the practice ground: `Begin` (the ladder's locks lifted), `Take { weapon, off }` (a rack's weapon in place of the own, template keys), `Form(bool)` (its Essence form as the signature), `End` | `Practice` |
| `Altar` | at an altar: the rite's card is asked for | `Rite` |
| `Bind { item: Option<i64> }` | at an altar: the rite, the Essence waking in that carried weapon (none: bound without one) | `Bound`, or `Rite(Err)` |

A change of build by an unbound character needs no new message: it is
`Respec(BuildChoice::Body(..))`, answered by `RespecResult` (built on 2026-12-23,
MATRIX.md 25, with no change of the wire: on `Ok` the zone has put the build into the body
where it stands, and `BuildApplied(build)` follows, then `Worn` when the kit changed and
`Look` when what it holds did; the mode changes with it, live. In a team zone the same
message is a costume for the visit, worn at the next respawn and never saved).
Since 2026-12-24 (MATRIX.md 25.1, still no change of the wire): each `Respec` is answered
by exactly one `RespecResult`. `Err("no answer yet: your build changes when it comes")`
means the hub is slow, not that the change is refused: the client asks nothing again; if
the hub takes the build, `BuildApplied` follows without another `RespecResult`, and if it
refuses, a line of the zone says so (`ChatFrom` from 0, `your build did not change: ...`).
Until that answer every `Respec` and `Wear` of the session is answered `one thing at a
time: try again in a moment`. A `Respec` for the build the character has is answered `Ok`
and no `BuildApplied` follows. A `BuildApplied` may also come much later than its
`RespecResult(Ok)`: a body that was dead when the hub answered wears the build at its
respawn.
Since the hands follow the style (MATRIX.md 25.2, the same day, still no change of this
wire): a change that is taken reaches the asking client as **`BuildApplied(build)` first**
(the build as the hub saved it), then **one `Worn`** when the kit changed (the hands the
body ends with: a change of style changes them at the hub), then the `Look` everybody is
told, then `RespecResult(Ok)`; a second, equal `BuildApplied` and `Look` follow within
the tick (the respawn's own) and change nothing. A client compiles its sheet at
`BuildApplied` and again at `Worn`, and shows the change as pending from its `Respec` to
the `RespecResult`. After the `RespecResult(Ok)` of a change of style a line of the zone
may follow (`ChatFrom` from 0: `your hands are empty: put on ...`) when the character
carries nothing for the new style's hands. New refusal: `your inventory is full: make
room for two things and change again` (the first switch to the first-person style brings
a musket and its shot).

Appended to `FromZone`:

| Message | Meaning |
|---|---|
| `Journey(Journey)` | after `Content` at a join (to a character of a hub), and whenever a reading of the hub changes it |
| `Unlocked { stage, cell, ability }` | a stage's pass opened `cell` (bits of `gm_core::build::opens`: second 1, spell 4, signature 8, arena 16); `ability` is what now sits in it, an index into the pack (`None`: the weapon in hand and the body's element bring nothing there). The key is the client's to name |
| `TrialResult(TrialResult)` | a verdict as facts: `key`, `passed`, `first`, `secs`, `own_part` (per mille), `last_blow`, `party_deaths`, `side` (the candidate, then at most 29 others: `name`, `companion`, `did` in points of health; v46, `helpers` before), `reward` (what this pass pays: the stage's on a first pass, else nothing), `failure` (`TrialFailure`: `OwnShare`, `TooSlow`, `Deaths`, `Humans`, `Role { lens, .. }`, `Practised`, with their numbers) |
| `Death(Death)` | to the one who died: `killer` (0 the world), `by` (`Delivery`: melee, projectile, area, over time), `dtype`, `heavy`, `advice` (`Advice`: none, use a kit, guard, dodge the heavy blow, step out, cleanse, close in), `kits_left` |
| `Moment { kind, other }` | to the two bodies of a moment: `Parried`, `WasParried`, `GuardBroke`, `BrokeGuard`, `Staggered` |
| `Practice(Result<Option<PracticeState>, String>)` | the own practice state (`weapon`, `off`, `form`, `rack`: what the rack in reach lends), or why not |
| `Rite(Result<RiteCard, String>)` | the card: `ready`, `bound`, `build` (the hub's copy: what is fixed), `forms` (`RiteForm { item, template, form, in_hand }`: the carried weapons that take a form, the one in hand first), `in_hand_takes_none`, `essence`; or why not |
| `Bound { form }` | the rite is done; `Journey`, `Worn` and `Unlocked` follow |

Facts and sentences: `TrialResult`, `Death`, `Moment` and `Unlocked` carry facts and never
a sentence (the client words them); a refusal (`Practice`, `Rite`, `RespecResult`) is a
sentence, as every refusal of the zone is, kept in `gm-server/src/zone/words.rs` and
`gm-hub/src/words.rs` until the words table takes them. Rejected for now: refusal codes
(decided 2026-12-23: the servers keep sentences for this campaign).

The hub's messages moved with it (HUB.md 3.9: `HUB_VERSION` 25, `PLAYER_VERSION` 17; 28
since 2026-12-24 for the answer to a zone's `Trial`, 32 for the rite).

**The map's entities** the journey reads (one vocabulary for the zone, the client and the
map tools, agreed with the world's plan on 2026-12-23; `gm-bsp/src/areas.rs`):

| Entity | Keys | Read by | Meaning |
|---|---|---|---|
| `gm_area` | `origin` (the centre), `size "X Y Z"`, `key`, `practice "1"` | zone, client | a place: `key` is the place's key (`yard`, `square`); `practice` marks a practice ground |
| `gm_goal` | `origin`, `key` | client | the mark of the stage `key` (`arrival`, `yard`, `gate`, `hall`, `antechamber`, `warden`, `rite`), or of the way to another zone (`to:<zone>`) |
| `gm_rack` | `origin`, `family` (optional) | zone, client | where a practising body takes a weapon |
| `gm_altar` | `origin` | zone, client | where the rite is performed |
| `gm_spawn` | + `first "1"` | zone | where a character that has never landed a blow arrives when it has no place of its own in the zone |
| `gm_creature` | `encounter "yard#2"` | zone | a second post of the trial `yard` (the part before `#`); a client is told `yard` |

A stage's marker: the `gm_goal` of the stage's key in this map; if the stage's zone is
another, `gm_goal` `to:<zone>`; else the first `gm_creature` whose `encounter` is the
stage's trial's; else none.

As built in v38, `Journey` alone was sent, and `Practice`, `Altar` and `Bind` were answered `that
is not built yet`. Since 2026-12-24 all of it is built.

**The rite is an act since 2026-12-24** (START.md 3.2; the shapes are v38's, and `RiteLate`,
section 50; the hub's messages: HUB.md 3.9, `HUB_VERSION` 32;
`gm-server/src/zone/rite.rs`).

- **`Altar`** is answered by exactly one `Rite`. `Rite(Ok(card))`: the hub's card, as it
  is now. `RiteCard` field by field:

  | Field | Means | A client shows |
  |---|---|---|
  | `ready` | every stage before the rite is passed (always true beside `bound`) | false: what is still to do (the first stage of the pack whose trial is not in `Journey.passed`); no way to bind |
  | `bound` | the rite was performed | the card of the bound: nothing to confirm |
  | `build` | the build the rite fixes: the hub's copy | this, not the client's own copy of the build |
  | `forms` | the weapons a `Bind` may name (`item`, `template`, `form`: an ability key, `in_hand`), the one in hand first; in the inventory, not for sale, not offered in a trade, and one the build's control style can hold | the choice of weapon and the form each wakes; empty with `essence` none: only "bind without an Essence" |
  | `others` | since v45: the forms that are not in `forms`, each once, with the first weapon of the content that has it and that the style's hands take (`template`, `form`) | what another weapon would wake; named by no `Bind` |
  | `in_hand_takes_none` | the weapon in hand takes no form, or the hand is empty | that one may bind without an Essence and wake it later at an altar |
  | `essence` | the form of an Essence that is awake already | bound: the form it has. Unbound (it woke at the Warden's fall before 2026-12-24's bind): it is kept, `forms` is empty, and the bind is `Bind { item: None }` |

  A bound character without an Essence (`bound`, `essence` none) whose `forms` is not
  empty may still wake it, once: `Bind { item: Some(..) }`.
- **`Bind { item }`** is for the build of the card this client was last shown (the zone
  keeps which; the hub binds that build or refuses). It is answered by `Bound { form }`,
  or by one `Rite(Err(sentence))`. A client asks `Altar` first. One thing at a time is
  asked of the hub for a player: an `Altar` or a `Bind` while another ask of the session
  (a card, a bind, a thing put on, a change of build) is unanswered is `One thing at a
  time. Try again in a moment.`, and so is one within a second of a bind that was
  performed or of a thing put on. A card and a refused bind do not count: a `Bind` may
  follow its card, and an `Altar` a refusal, at once.
- **After `Bound { form }`**, in this order, to the same client: `Journey` (`bound`),
  `Worn` when the kit changed (the signature in it, when the weapon in hand holds the
  Essence; none when the Essence woke in a weapon in the bag or none woke), `Unlocked {
  stage: "rite", cell: 8, ability }` when an Essence woke (`ability` none while the
  weapon in hand does not hold it), `Unlocked { stage: "rite", cell: 16, ability: None
  }` (the arena). After the one late waking: `Bound { form }`, `Worn` when the weapon is in
  hand, and the signature's `Unlocked`. (No line of the zone goes with it: the client's
  banner says it.)
- **A late answer.** When the hub has not answered a bind in the zone's patience (10 s):
  `RiteLate` (section 50), once; every `Altar`, `Bind`, `Respec` and `Wear` of the session is
  refused as one thing at a time until the answer is in; then `Bound` and what follows it, as
  in time, or a line of the zone (`ChatFrom` from 0): `The Rite was not performed.` and the
  refusal's own sentence.
- **What a refusal says** (`Rite(Err(..))`; the words table's `said.*` rows):

  | When | Sentence |
  |---|---|
  | no hub's character, dead, a ghost | `Not right now.` |
  | not within reach of an altar | `Walk up to the altar first.` |
  | within the fight lock (10 s of a blow dealt or taken) | `Not during a fight. Wait until it is over.` |
  | it or its squad is in an engaged encounter | `Not while the fight goes on. You or your companions are in it.` |
  | a weapon of the practice rack is in its hands | `Put the practice weapon back on the rack first.` |
  | another ask is unanswered, or an act came within the second | `One thing at a time. Try again in a moment.` |
  | `Bind` before any card | `Look at the altar before you bind.` |
  | a stage before the rite is missing | `The Rite is the end of the journey. Finish <stage> first.`; the Warden: `The Warden still lives. The Rite is for those who killed it.` |
  | the build changed since the card | `Your build changed since the altar showed it. Look at the altar again.` |
  | the build has abilities slotted by hand (a preset's) | `This build holds skills nobody may choose. It cannot be bound.` |
  | bound already, nothing left to wake | `You are bound already.` |
  | a weapon named, and an Essence is awake (unbound) | `Your Essence is awake already. Bind without choosing a weapon.` |
  | the weapon is not in the inventory | `That weapon is no longer with you.` |
  | it is for sale at the own stall | `That weapon is up for sale at your stall. Take it back first.` |
  | it is offered in a trade | `That weapon is offered in a trade. Take it back first.` |
  | it takes no form | `That weapon holds no Essence. Bind without one, or choose one that does.` |
  | the control style does not hold it | `First Person has no use for Dagger. It takes bows and guns.` (the inventory's own) |
  | the character is between places at the hub | `You are on your way somewhere. Try again when you arrive.` |
  | the hub was busy, or failed | `That did not go through. Try again.`, `The game server had a problem. Try again in a moment.` |
  | the card was not answered in time | `The game server did not answer. Try again.` |
  | the bind's answer was lost | `The altar did not answer. Look at it again to see whether you are bound.` |

**`Unlocked` and `TrialResult` are sent since 2026-12-24** (the ladder, SKILLS.md 5; no
shape changed, no version byte moved; `gm-server/src/zone/gear.rs`, `minds.rs`). Both go
to the client of the character they are about, and to nobody else.

- `TrialResult`: once for every trial judged for this client, pass or fail (a trial is
  judged for every person on the encounter's ledger when the encounter is cleared; the
  Warden's fall brings five: `warden` and the four role trials). A failure is sent at
  once. A pass of a hub's character is sent **when the hub has recorded it** (the zone
  reports it until the hub answers, some milliseconds as a rule, up to eight seconds
  against a hub in trouble); if the hub could not be given it, no `TrialResult` is sent
  and a line of the zone says so in words. A body without a hub is told at once. It comes
  right before the old `Trial { key, name, passed, detail, secs }`, which is still sent
  (the client draws the result from `TrialResult` and takes from `Trial` one sentence: why a
  first pass brought no coin; the rest of it is the log's and the bots').
  When a first pass is paid no coin because another character of the account had the
  stage's (ECONOMY.md 9.2), `reward.coin` is 0 and `detail` is the sentence that names that
  character (`said.stage_coin_had`), in the place of the shares: the client's card or banner
  takes it from there (CLIENT.md 4.8) and the zone says it nowhere else.
  `first`: the hub's answer: this report wrote the pass (always false for a failure and
  for a body without a hub). `own_part` (called `own_damage` until 2026-12-24; the same place on the
  wire): the candidate's own part: its own work (the damage it dealt, the healing it is
  credited for and, if it did either, the blows the creatures aimed at it), per mille of
  the same of its whole party (itself, its party's people, their companions; another
  party's is not counted). It is what the trial's `own` asks of, the same number of each
  of a party's people. **A trial whose `own` is 0 asks nothing** (every role
  trial; until v40 the Hall and the Antechamber, which ask 1 since: any work at all): `own_part` is still sent as a fact, but a client shows
  neither the part nor a rule for such a trial; it reads `own` from the pack
  (`ContentPack.trials`, by `key`) and says the rule only where `own` is above 0 (10 per mille is 1%), and
  never as a share: the rule is "you took part". The sentences are `gm_words::part`'s since
  v41 (section 47): what counts, by `role`, until the player has a part, that it counts
  after, and why a fight that was won did not pass. `last_blow`: its own hand felled the last creature of the
  encounter to fall. `party_deaths`: deaths among it and its companions. `side` (`helpers`
  until v46, section 52): itself, then the other bodies of its party on the ledger (companions,
  and the people of its party), the most work first; other parties are not named. `reward`: what the hub paid for this pass: the stage's reward at its first
  pass, less what found no room (kits over the stack's cap, shot with no firearm in
  hand); else empty. The reading that follows carries the coin and the stacks. `failure`:
  the first condition that failed (`OwnShare { have, need }` for a step whose candidate
  had neither its part nor the last blow; `have` is `own_part`, `need` the trial's `own`). `Practised`: a practising body took
  part in this fight, the candidate or anybody else (below, START.md 3.3); every candidate of
  that clearing is told it, it replaces whatever else failed, `passed` is false and nothing is
  reported to the hub.
- `Unlocked`: when a reading of the hub taken by a body already in the zone opens
  something it did not have, after the `Worn` that fits the kit (so the ability is on the
  bar when the banner shows): one message for each bit. `cell` is one bit of `opens`;
  `stage` is the key of the first stage whose `opens` names it; `ability` is what sits in
  the cell now, an index into the pack: for the second move what the kit plays there (the
  weapon's, the left hand's, or the bare hands' kick), for the spell and the signature
  what the weapon in hand brings (`None`: nothing, as for a musket's spell or an Essence
  that sits in another weapon), for the arena always `None`. Second and spell: the
  reading's `locked` lost the bit. Signature: the character had no Essence and has one.
  Arena: it was not bound and is. Never at a join (the client reads `Journey` and `Worn`
  there), and never for the body skill, which no stage gives. The order with
  `TrialResult` is fixed: the verdict (`TrialResult`, `Trial`), then, from the reading
  that came with the hub's answer, `Journey`, `Worn`, `Unlocked`. (Until the client drew
  them a chat line of the zone stood between: "You have earned your Second move.")
- The first blow: the trial `arrival` has no encounter and no `TrialResult`; the client
  learns of it from `Journey` (the reading in the hub's answer to the zone's report). It
  is reported once a body, from the town alone (the hub takes a trial from a zone of its
  map), whatever was hit and however.
- `Encounter { name, state }` is sent only to the people of the parties on the
  encounter's ledger (SKILLS.md 5): never to a bystander, never for creatures that only
  stand, and `name` never carries a post's `#` number (nor does `Loot.encounter`).

**`Practice` is answered since 2026-12-24** (START.md 3.3; no shape changed, no version byte
moved; `gm-server/src/zone/practice.rs`). The state is the own body's and is told to its
client alone; what the body holds is told to everybody as ever (`Look`).

| The client | The zone, in this order | `PracticeState` |
|---|---|---|
| `Begin`, inside a practice ground | `Worn` (the kit with `locked` 0: every cell; none if it was open already), `Practice(Ok(Some))` | `weapon` and `off` empty, `form` none, `rack`: what the rack in reach lends this body's hands now (weapons first, then the off-hand pieces), empty away from a rack |
| `Look`, inside a practice ground (v47, section 53) | `Rack(Ok(things))`; no `Practice` | the state stands: nothing begins |
| `Begin` again | `Practice(Ok(Some))` | the state as it is: how a client asks what the rack lends |
| `Take { weapon, off }` at a rack (begins the practice if it has not begun) | `Worn` (the weapon's Attack, Second move, Weapon skill; `stamina_blows` 100), `Look` to everybody, `Practice(Ok(Some))` | `weapon`, `off` as asked (empty: the own in that hand), `rack` |
| `Take { "", "" }`, anywhere in the ground | `Worn`, `Look`, `Practice(Ok(Some))` | both empty: the own again, still practising |
| `Form(true)` | `Worn` (`signature` and `essence`: the form of the weapon in the main hand), `Practice(Ok(Some))` | `form`: the form, an index into the pack; it follows the weapon through later takes, and is none again when a weapon takes no form |
| `Form(false)` | `Worn`, `Practice(Ok(Some))` | `form` none |
| `End` | `Worn` (the own weapon, the ladder's `locked`), `Look`, `Practice(Ok(None))` | none: not practising. Never refused; a body that was not practising is answered `Ok(None)` too |
| nothing: it walked out of every practice ground, died, or was given a ticket to another zone | the same as for `End`, unasked, within a tick | none |
| a change of build while practising (`Respec`) | `BuildApplied`, one `Worn`, `Look`, `RespecResult`, the change's own `Look` / `BuildApplied` / `Look`, then `Practice(Ok(Some))` | a rack's weapon the new control style does not hold is put back (`weapon` empty); `rack` is of the new style |
| any ask the zone does not take | `Practice(Err(sentence))` | the state stands |

In practice every cell is open, and a client learns it from nothing but the `Worn` it is
sent (`locked` 0) and shows the bar by that; `Practice(Ok(Some))` says that it is practice
and not earned. `Unlocked` is not sent for a practice. A firearm's `reserve` in the own
block reads its stack's cap while the state lasts. A wear asked while a hand holds
something of the rack is refused by `WearResult(Err)`. The refusals are rows of the words
table: `said.practice_none_here`, `practice_outside`, `practice_fight`, `practice_rack_far`,
`practice_not_on_rack`, `practice_needs_shot`, `practice_two_hands`, `practice_no_signature`,
`build_gun_style` (a gun out of First Person), `not_now` (dead or on its way),
`practice_wear` (the wear); the `detail` of the old `Trial` beside a `Practised` verdict is
`practice_proves_nothing` for who practised and `practice_helped` for the others. A connection hands on four asks a second and drops the rest
unanswered, as for every ask of a screen.

**`Death` and `Moment` are sent since 2026-12-23** (no shape changed, no version byte moved;
`gm-server/src/zone/outcomes.rs`). Both go to clients only, a hub's character or not; a
companion or a creature is told nothing.

- `Death`: to the one who died, once, right after the `Killed` that everyone in the zone
  still gets unchanged. `by`, `dtype` and `heavy` are the last blow's (`ZoneEvent::Killed`
  carries them). `kits_left` counts what heals on the item bar, a stack shown on two cells
  once; 0 without a hub.
- `advice`, the first that holds: kits are left and the body had been below full health for
  more than three seconds, `UseKit`; over time, `Cleanse`; an area, `StepOut`; a heavy melee
  blow, `DodgeHeavy`; melee, `Guard`; a projectile, `CloseIn`. The three seconds run from
  the blow that found the body at full health: an old wound never healed counts, since the
  kit would have answered it too. The zone never sends `None` today.
- `Moment`: a parry is `Parried` to the defender and `WasParried` to the attacker; a broken
  guard `GuardBroke` to the defender and `BrokeGuard` to the attacker; `Staggered` goes to
  the staggered body alone (no kind says "you staggered it"), whenever a stagger lands on
  it. So a broken guard that does not kill brings its owner two moments, and a parried
  attacker two when the parry's answer staggers, the stagger the second.
- Every one is sent; saying a thing once is the client's. Rejected: a limit in the zone (it
  does not know what the player has read).
- Measured: a `Moment` is 9 bytes and a `Death` 13, the length prefix included. Two hunting
  bots for 60 s on a perfect simulated network, the same fights with and without the two
  messages: 1 B/s more to a player (4,907 against 4,906 for two blades: 10 staggers, 6
  deaths; the budget is 30,720). The bots do not guard, so no parry is in that number.

## 45. Changes in v39 (the zone names the look, 2026-12-23)

- **`Look` gains `body: u16`**, last: the official look the body is drawn in, an index into
  the pack's `props` list like `held`; `NONE` for none named (CONTENT.md 3.2). The list ends
  with the `model` keys of the creatures and the presets.
- **`StallEntry` gains `body: Option<u16>` and `look: Look`**: the keeper as a `PlayerEntry`
  says a body. A market of 512 stalls, each with a model and a look, is 39,585 bytes in one
  message (limit 65,536).
- Creatures and companions are sent with what they hold (LOOK.md 6.1); the layout does not
  change for it.
- *Rejected:* the client looking a creature's `def` up in its own manifest. It would do for
  creatures and leave companions and keepers out, and two contents would draw two people.

The hub's `StallSummary` gains `body` and `worn` (the templates by place) for it: hub
protocol 26.

## 46. Changes in v40 (taking part, 2026-12-24)

`PROTOCOL_VERSION` 40 (START.md 5, COMPANIONS.md 11: one measure of taking part, in which
a tank and a healer need deal no damage). A client can no longer make its own part from
the `Hit` and `Healed` it sees (it does not see which blows counted, nor support), so the
zone tells it.

- **`PartMix { fought, guarded, mended, helped }`**: what a body's own work is made of, each
  per mille of that work; the four add up to 1000, or all are 0 for a body that has done
  nothing.
- **`FromZone::Part(Option<TakingPart>)`**, appended: `TakingPart { key, part, need, mix,
  holding }`: the trial that asks (a stage's), the own work per mille of the party's work
  now, the trial's `own`, the mix, and whether the blows aimed at the body count for it
  right now. To the body it is about and nobody else, while it is on the ledger of an
  engaged encounter that a trial of this map with `own` above 0 judges (the Yard's
  masters and every room of the dungeon: `need` is 10, or 1 at the Hall and the
  Antechamber, where any work passes; never a dummy, and not while somebody practises in
  the fight: it passes no trial). `part` is of the body's party's
  work, or of everybody's who fights the encounter when the body is a party of one, and
  is at least 1 when the body has done any work. The zone
  looks four times a second and sends when anything changed, so the first comes within a
  quarter of a second of `Encounter { state: Engaged }`. `Part(None)`: no rule applies any
  more (cleared, reset, or its party went out); at a clear it goes before `TrialResult`.
  The last blow is not in it: only the result knows whose it was.
- **`TrialResult` gains `mix: PartMix`** after `own_part`: what the final part was made of.
  `own_part` is the own work per mille of the party's work, as before; `OwnShare { have,
  need }` is unchanged.
- *Rejected:* a client that goes on counting hits (it would show a tank 0% while the zone
  passes it); the mix as four raw numbers of health (the client would need the party's
  total to make anything of them).

## 47. Changes in v41 (the fight is the player's, 2026-12-24)

`PROTOCOL_VERSION` 41 (START.md 5, COMPANIONS.md 9.2). Facts a client could not know, so
that a stage that was fought and not passed can say why, what would have counted and what now.

- **`TrialResult`** gains, at its end: `role: u8` (what the candidate's kit makes it, as in
  `SquadEntry`: 0 heal, 1 tank, 2 scout, 3 dps: which sentence says what counts), `wash:
  Wash`, and `back: Option<u16>`: the seconds until the encounter's creatures stand on their
  posts again, as the zone knows it (`None`: they stand). A client does not work that out of
  the content's `respawn_s`.
- **`TrialFailure`** gains `NotThere` (its squad won the fight without it: it neither acted
  there nor was struck at; `OwnShare` is now only "it was there and did too little") and
  `Unwashed` (all but the wash: the shape of a verdict nobody is told, see below).
- **`Wash { NotAsked, Owed, Done }`**: the act the Antechamber's trial asks for beside its
  fight (`TrialDef::wash`, START.md 5).
- **`TakingPart`** gains `role`, `wash` and `over`. `over`: the fight is won and its stage
  waits for the wash. Then no `TrialResult` comes at the clearing; `Part` stands with `over`
  true until the body has washed (or has left, or fights there anew), then `Part(None)` and
  the `TrialResult` of the pass.
- The numbers of `OwnShare` are for a log. No client prints them.
- *Rejected:* a `TrialResult` that fails with `Unwashed` at the clearing and a second one at
  the shrine (two cards for one stage, the first of them a failure of somebody who had won).
- The content pack's `TrialDef` has two fields more (`wash`, `rest_s`), and the pack is on
  the wire.

## 48. Changes in v42 (the HUD tells the truth, 2026-12-24)

`PROTOCOL_VERSION` 42 (LOOK.md 3.1, 13.4). Two things a client's HUD said by guessing, because
no message told them:

- **`SquadEntry` gains `doing: Doing`** after `recruit`: `Follow` (beside its commander or on
  its way there), `Hold`, `Move`, `Fight(id)` (it fights this body, or goes for it),
  `Heal(id)`, `Wait(id)` (it would fight this body and holds back: its commander is to open
  that fight). It is what the companion's mind decided in its last frame
  (`gm_ai::Companion::doing`). `Squad` goes out when who is in the squad or what they were
  ordered changes, as before; for a change of `doing` alone, on the quarter seconds (four a
  second at most). About 30 bytes a companion. Whether one is down, and how far away, the
  snapshot says: a commander's own companions are always in it.
- **`Hit` gains `matchup: Option<bool>`** at its end: how the blow's element met the target by
  the matrix (`Aspects::matchup`): `Some(true)` where the target is weak to it, `Some(false)`
  where it shrugs it off, `None` for a blow of no element and one that is neither. One byte a
  blow at most.
- *Rejected:* a client that reads what a companion does from the `Hit` and `Healed` it sees:
  one that holds back looks like one with nothing to do, which is the thing a player must be
  told; the ability's index in `Hit` (the client would then need the target's elements as the
  zone counts them, and who a pulse of a status was cast by).

## 49. Changes in v43 (the dungeon in order, 2026-12-24)

`PROTOCOL_VERSION` 43 (START.md 5, "In order").

- **The rooms that are shut are not on the wire.** Both sides work them out from what they
  have: the map's `gm_area`s and `gm_goal`s, the pack's stages and trials, and `Journey`
  (`gm_bsp::rooms`, `shut_rooms`). They are walls to the own body alone, in the mover
  (`collide::sweep_ward`), so a client that did not predict them (`ClientState::set_wards`)
  would run on and be corrected at every step: that, and not a changed message, is why an
  older client is refused. Between the zone's reading of a new `Journey` and the client's a room
  may be open here and shut there for a round trip; a pass is never taken back, so it is never
  the other way round.
- **`FromZone::Returning(Option<Returning>)`**, appended: `Returning { stage, in_ms, who, bare }`:
  the creatures of the room this body stands in (the stage's key) stand there again in so many
  milliseconds, for `who` (empty: for this one), and would have carried something and do not
  (`bare`). Once when it begins, again when anything of it changes, and to whoever comes into the
  room meanwhile; `None` when they stand there, when nobody who needs them is left, or when this
  body has left the room. The zone looks four times a second.
- **`TrialFailure::OutOfTurn { first }`**, appended: the hub has not written the pass; the pack's
  stage at that index comes first. With `passed: false`, whatever the zone's own verdict was.
- The hub's `TrialPass` gains `waits_for` (HUB.md 3.9, `HUB_VERSION` 31).

## 50. Changes in v44 (the rite's late answer, 2026-12-24)

`PROTOCOL_VERSION` 44 (START.md 3.2; the rite's whole exchange is in section 44).

- **`FromZone::RiteLate`**, appended, without a field: the hub has not answered a `Bind` in the
  zone's patience and may have performed the rite. Said once, to the client that asked. What
  follows is `Bound` (and all that follows it) or a line of the zone that says why it was not
  performed. A client takes its card down and says that the answer is still to come.
- Until now this came as `Rite(Err(sentence))`, which a client reads as "nothing was done": the
  card stayed up with "Not yet" on it, and pressing that would have been answered, some seconds
  later, by being bound. *Rejected:* a client that knows the sentence (words are not a protocol);
  a line of the zone alone (the card would wait on, with every button off and no word why).

## 51. Changes in v45 (what other weapons wake, 2026-12-25)

`PROTOCOL_VERSION` 45, `HUB_VERSION` 33 (START.md 3.2; the card is the hub's, section 44).

- **`RiteCard::others`**, after `forms`: `Vec<RiteOther { template, form }>`. What the Essence
  would become in the kinds of weapon the character does not carry, so that one can know before
  one binds that another weapon wakes another Signature. The hub fills it by the rule that
  judges a `Bind` (the model's form, the hands of the build's style); a client says it and asks
  for nothing by it. Empty when an Essence is awake.
- *Rejected:* the table in the content pack or in the client's bundle (each client would then
  repeat the hands' rule to leave out what its style cannot hold); every template of a form (ten
  forms are eighteen weapons: the first of the content stands for its kind).

## 52. Changes in v46 (who did what, 2026-12-25)

`PROTOCOL_VERSION` 46 (START.md 5; CLIENT.md 4.8).

- **`TrialResult::side: Vec<OfSide>` in place of `helpers`.** `OfSide { name, companion, did }`,
  the candidate first, then everybody of its party on the ledger by their work, the most first
  (`gm_core::encounter::Ledger::side`; `MAX_SIDE` 30: a full party, each with all the
  companions one can lead).
- **`Did { damage, guarded, healed, helped }`** in points of health: the four kinds a body's work
  is counted in (`PartMix`'s, section 46), so a row's numbers add up to its work and the rows'
  works to the whole that `own_part` is a part of. `helpers` gave the others alone, each by a
  share of the damage and one of the healing: a client could not say what the player himself had
  done, nor what a tank had.
- **`TrialResult::own_side`**, after `party_deaths`: the health the candidate's own blows took
  off its own side in the fight. It is told and never counted.
- *Rejected:* the parts per mille on the wire (they can be made of the points, and the points
  not of them); a fifth message for the page (it is the verdict's own detail).

## 53. Changes in v47 (what hangs on a practice rack, 2026-12-25)

`PROTOCOL_VERSION` 47 (START.md 3.3, CLIENT.md 4.5.3; the practice's exchange is in section 44).

- **`PracticeAsk::Look`**, appended: what hangs on the racks in reach? Nothing begins by it and
  no kit changes. It is refused where a `Take` would be refused whatever it named: outside a
  practice ground, away from a rack, dead or on the way, in a fight with something that fights
  back.
- **`FromZone::Rack(Result<Vec<RackThing>, String>)`**, appended: the answer, always. A
  `RackThing` is `template` (the key `Take` names), `left` (it goes into the left hand), `both`
  (it takes both hands), `no` (`None`: `Take` gives it; `RackNo::Style`: the control style's hands
  do not hold it; `RackNo::BothHands`: it is for the left hand and what is in the right takes
  both) and `brings`: `attack`, `second`, `guard`, `skill` (by the body's element), `signature` (the form
  an Essence would wake in it), each an index into the pack's abilities or `None`. What the hands
  can take comes first, weapons before the pieces for the left hand, then the rest. What `brings`
  says is what the kit is after the `Take` (and `Form(true)`): both are `gm_content::worn::worn_of`.
- `control::is_rack(classname, model)`: which entities of a map are weapon racks, for the zone
  that lends and the client that offers. A `gm_rack`, or a `gm_prop` of the models `rack_long` and
  `weapon_stand` (START.md 3.3).

*Why not the list of `PracticeState::rack`:* it names only what the hands hold now, so a client
could show neither what another control style would hold nor why it is not offered; it comes only
with a practice begun, which opens every cell and marks the fights of who does no more than read;
and a client cannot say what a weapon brings, because it is told no item content (section 32's
rule). *Rejected:* the relation of weapon and ability in the client's bundle (a second copy of
`worn_of`'s rule, element, style and off hand with it).

## 54. Changes in v48 (the stairs teach what the Warden asks, 2026-12-25)

`PROTOCOL_VERSION` 48 (START.md 5, "The stairs teach what the Warden asks").

- **`Doing::Holds(id)`, `Doing::Spent`, `Doing::Rests`**, appended (`SquadEntry::doing`): the squad
  holds the line against that creature until its commander has taken part; its healer has no MP
  to heal with while a fight is on; she sits to get some back. Until now she went on saying
  `Heal(id)` for as long as somebody was wounded.
- **`Acts`** (blows of its own that landed, blows it took while it held the fight, heals that were
  needed; and how many of each make the stage its own, 0: no number will), in `TakingPart` and
  in `TrialResult`: the second way to a stage beside the share (`TrialDef::acts`).
- **`TrialResult::own_side`** (section 52) is counted now (`Entry::wounded`); it was always 0.
- **`role` 4** in `TakingPart` and `TrialResult`: a tank whose weapon leaves it no guard.
- **`Wash`** says what is, and not what might be asked: `Owed` only while there is venom on the
  body, `Done` once it was washed off, `NotAsked` where none ever was.
- **`Death::bandages`**: the bandages this body has used are given back where it gets up.
- The pack's `TrialDef` gains `hold_s`, `squad_harm` and `acts`, the status `venom` (20) is new, and
  a pack of v47 does not decode.
- The hub's `ZoneEconOp::Risen` (HUB.md, `HUB_VERSION` 34).

## 55. Changes in v49 (the Yard's teacher, 2026-12-25)

`PROTOCOL_VERSION` 49 (START.md 5, "The Sparring Master teaches").

- **`FromZone::Teaches { by, lesson }`**, appended: what the teacher `by` says to this body. A
  `Lesson` is a fact and no sentence: the client has the words (`[master]` of the words table), by
  the guard and the skill its body has and the keys of its hands. `Strike { practice }`, `Turn`
  and `Skill { after }` ask for the round's thing (`after`: how the blow of the round before was
  turned) and stand until it is done; `Yields` and `BreaksOff` end the fight; `NotYet`, `Busy`,
  `Rests` and `Outside` say why a blow did nothing (one of each in five seconds at most). `Early`,
  `Late`, `Striking` and `Aside` are why the own guard did not turn his blow, and are drawn over
  the own head.
- **`TakingPart` gains `round: Option<Round>`** at its end: which of how many, what it asks for
  (`gm_core::trial::Round`), and the blows of the round of striking, done and asked for. `None` in
  every other fight.
- The content pack's `TrialDef` has four fields more (`creature`, `rounds`, `blows`, `knee_s`) and
  its `CreatureDef` one (`spares`), and the pack is on the wire.
- *Rejected:* his sentences sent as chat lines (the zone does not know the keys, and a line of the
  chat is not over anybody's head); a client that works "Early" out by itself (its own guard it
  predicts, but which of his blows it met is the zone's to say).

## 56. Changes in v50 (getting up is seen, 2026-12-25)

`PROTOCOL_VERSION` 50 (LOOK.md 13.15).

- `anim` 17 is **`RISE`**: a body getting up from where it sat, for the `STAND_MS` that takes. Until
  v50 the zone said `SIT` through it. By every rule it is seated still (`sim::anim::sits`): the own
  prediction, the creatures' eyes and the squads read both alike.
- `anim` 18 is `KNEEL`. **No zone sends it**: it is the client's name for one who sits before an
  altar (LOOK.md 13.14), and a number kept for a scene that says so.
- No field is new and no length changes; a replay of an older build has neither and plays as it did.
- *Rejected:* `IDLE` for the time of getting up (no new number, but a client that takes it at its
  word lets a body walk that the zone still holds down).

## 57. Changes in v51 (scenes, and the dungeon's doors, 2026-12-26)

`PROTOCOL_VERSION` 51 (SCENES.md 4; START.md 5, "Doors"). One number for the scenes' core and
for what the dungeon's packages fill: the core carries the dungeon's messages as types.

- **`FromZone::Scene(Start)`**, appended: a scene begins, to each player of its cast, at the
  zone's call. `gm_core::scene::Start`: `id` (the zone's running number), `row` (the row's place
  in the pack's scenes; the `again` row when that is played) and `set` (which of its sets of
  marks), `t0` (the server tick of the staging, a `lead` after the call), `frame` (the anchor's:
  origin, yaw, scale, as floats), `fixture` (the anchor fixture's place among the map's) or
  `body` (the body it is about), `cast` (a `Seat` a body: its id, what it is of the cast, its
  mark and slot, the place the zone puts it at and its facing; mark 255: it kept its own place),
  `words` (what fills `{0}`, `{1}` of the row's sentences: at most 3), `thing` (a model's key;
  empty: none), `ink` (the opener's first element, or 255), `given` (a colour the starter hands
  the scene). Nobody else is told of a scene.
- **`FromZone::SceneEnd { id, why }`**: it is over; `why` is `Done` (its time), `AllLeft` (nobody
  watched), `Danger`, `Cut` (the zone's), `Empty` (no cast left).
- **`FromClient::SceneLeave { id }`**: the player leaves the watching. Not answered.
- **`GmOp::Scene { key }`**, appended (GM.md 2).
- **The snapshot's flags are 12 bits** (were 10): bit 10 **`PLACED`**, a parity that flips each
  time the zone puts the body somewhere else: between two records whose bits differ a client
  does not glide the body (7.3). Bit 11 **`STAGED`**: a scene holds the body: no target, no aim
  to judge; on the own record: the prediction holds, runs no frame and sends neutral ones that
  look the way the zone turned the body (7.2); a stance on such a record seats nobody.
  `gm-replay`'s `SNAPSHOT_CODEC` is 2: a replay of an older build is not read.
- **`anim` 18, `KNEEL`, is sent** for a body a scene holds in that stance (v50 kept the number).
- **The content pack has `scenes`** (`gm_core::scene::SceneDef`, SCENES.md 2), and the pack is on
  the wire: the six rows are 4,583 bytes of the `Content`, which is 15,782 bytes at 20 Hz with
  them (15,940 at 64 Hz), of the 65,535 a message holds (measured with the pack of content 70).
- **For the dungeon** (filled by its own packages; nothing sends or reads them yet):
  `FromClient::Use { fixture }` (`E` at a fixture, by its place among the map's `gm_fixture`s);
  `FromZone::Fixtures(Vec<FixtureNow>)` (all of them, to an arrival and when the dungeon is made
  new); `FromZone::Fixture { index, now }` (one changed); `FromZone::Closing(Option<u32>)` (the
  dungeon closes in so many milliseconds); `FixtureNow { state, since, over, ease }`: the state
  a fixture is in or on its way to, the zone tick the change began at, how many ticks its parts
  take, how they ease. A door is a wall until `since + over`.
- *Rejected:* an onlooker told of a scene (he sees what the world shows: bodies on their
  seats, their stances, the fixture move); a flag set for the one tick of a put (a body whose
  distance band leaves that tick out would glide: a parity); the cast's places quantised as a
  snapshot's are (a scene is told once; the zone puts a body exactly where the message says);
  a message of its own for the hold (the own record says it, and says it to a bot too).

## 58. Changes in v52 (where a scene's words stand; the rite is a scene, 2026-12-26)

`PROTOCOL_VERSION` 52 (SCENES.md 2.3, 3.7).

- **A `words` beat has `high`** (`gm_core::scene::BeatKind::Words { key, style, secs, high }`,
  a float, appended): where a name's line stands, as a share of the screen's height from the
  top; 0.73 where the row says nothing. The rows are in the content pack and the pack is on
  the wire, so a client of v51 would misread the `Content`: one number. Nothing else of a
  scene's messages changed. (The six rows as made final are 4,234 bytes in the wire's coding,
  `gm-tools scene-pack`; they were 4,584 by the same tool: three mirrored sets of marks went.)
- **The rite is shown by a scene, and its word comes first.** After a bind the hub performed
  the zone sends, in this order: `Scene` (the row `rite`, when the scene can be played: 3.7),
  `Bound { form }`, then what the reading brings as before (`Journey`, `Worn`, `Unlocked`).
  A client that watches a scene as `Bound` comes keeps the banner and the lit cell for the
  scene's `gift`; one that watches none tells them at once. `Start::words` is the Signature's
  name as the zone's words table has it, or "You are bound". No message is new.
- *Rejected:* a flag on `Bound` that says "a scene follows" (the order says it, and a `Scene`
  that is lost on the way costs a banner told a moment early, nothing else).

## 59. Changes in v53 (the dungeon's doors and chests, 2026-12-26)

`PROTOCOL_VERSION` 53 (START.md 5, "Doors"). Section 57's five messages were carried inert
since v51; this is what the dungeon's side fills them with. The number moves for what is new
on the wire: the content pack has the fixtures' kinds and the raids' numbers
(`ContentPack::{fixtures, raids}`) and a trial has `beside`, so a client of v52 would misread
the `Content`; and a game master has `GmOp::Fixture`.

- **`FromZone::Fixtures(Vec<FixtureNow>)`**: every `gm_fixture` of the map as it is now, in the
  map's order (a fixture's place there is its number everywhere): to an arrival, right after its
  session exists and before it steps, and to everybody when a dungeon is made new. A map without
  fixtures sends none.
- **`FromZone::Fixture { index, now }`**: one changed. `FixtureNow { state, since, over, ease }`:
  the state by its number among its kind's (`gm_core::fixture::FixtureIs::states`: a door `shut`,
  `open`; a chest `guarded`, `ready`, `open`), the zone's tick it was set at, the ticks its parts
  take to get there, and how (`gm_core::scene::Ease` as a number). **A door is a wall while
  `tick < since + over`** and none from then on, in the zone's world and in every client's: both
  build the same boxes from the same four numbers (`gm_core::fixture::Fixtures`), so the
  prediction walks into a shut door and through an open one with no correction (measured by the
  client's builder with a zone up to 190 ms away; one correction where `over` is 0, so a press
  always carries its kind's own motion).
- **`FromClient::Use { fixture }`**: `E` at one. The zone answers a refusal with a line
  (`gm_words::fixture`), as an altar does; a press that is taken is answered by the `Fixture`
  everybody gets. Limited as the other presses are (`net.rs`).
- **`GmOp::Fixture { fixture, state }`** (appended): a game master puts a fixture in a state at
  once, whatever its rules.
- **`Content`**: the pack has `fixtures: Vec<FixtureKind>` (a kind's parts, their places and axes,
  how far each has moved in each state, the boxes that are solid, the scene a press starts, its
  key's model and colour, the points a scene aims at) and `raids: Vec<RaidDef>`, after `scenes`; a `TrialDef` has `beside`.
- **`FromZone::Returning`** is never sent on a map with fixtures (nothing returns in a raid); the
  variant stands until a number moves for another reason. `TrialResult::back` is `None` there.
- **`FromZone::Closing`** is not sent yet (the raid's clock is the next package's).
- The raid's key has no message: it is "the chest whose key is for a door is open, and the door
  is shut" (`Fixtures::key_held`), which every client reads from the states.

## 60. Changes in v54 (the homing upgrade's switch, 2026-12-27)

`PROTOCOL_VERSION` 54 (MODES.md 17).

- **`FromClient::Homing(bool)`** (appended): the weapon's homing upgrade is on or off for
  the sender's body. Said after `Welcome` by a client that has it switched on, and whenever
  the switch changes. Not answered, and not limited beyond the control stream's own pace:
  it sets a flag (`gm_core::sim::Zone::set_homing`). While it is on, the bolts of the
  body's first move follow an enemy: the one `Input::target` names when that is in sight,
  else the one the look from the eye first meets as the bolt is let go.
- **`Input::target`** is read in every style now: a body of the action style that names
  one (its client's lock, MODES.md 16, sent only while the upgrade is on) has its bolt led
  at it as a Classic body's is. Its bytes are unchanged.
- Nothing from the zone changed: a homing bolt is a projectile whose velocity turns, and a
  client draws it as it draws anybody's.

## 61. Changes in v55 (no friendly fire, a player's switch, 2026-12-27)

`PROTOCOL_VERSION` 55 (MATRIX.md 26).

- **`FromClient::Spare(bool)`** (appended): the sender's body spares its own side, or no
  longer does. Said after `Welcome` by a client that has it switched on, and whenever the
  switch changes. Not answered. It sets a flag (`gm_core::sim::Zone::set_spares`): while it
  is on, a blow, a bolt, an area's pulse or a harmful status of that body does nothing to
  a body that is no enemy of its, and nothing is told of it.
- Nothing from the zone changed.

## 62. Changes in v56 (a stage's part in the content, 2026-12-27)

`PROTOCOL_VERSION` 56 (START.md 5, "Stages in parts"; review RV12).

- **`Content.pack`**: a stage (`StageDef`) carries its `part` after its reward (empty: the
  journey's own). Nothing else of the message moved, but a pack of one build is unreadable
  to the other (17,097 bytes against 17,099 with today's content, "invalid utf8" both
  ways), so the number moves; the hub's two wires that carry the pack moved with it
  (`PLAYER_VERSION` 22, `HUB_VERSION` 39: HUB.md 3.8).

## 63. Changes in v57 (an ability's own recovery, 2026-12-28)

`PROTOCOL_VERSION` 57 (VOCABULARY.md 6, `recovery`).

- **`Content.pack`**: an ability (`Ability`) carries its `recovery` in ticks after its
  `range`. Nothing else of the message moved, but a pack of one build is misread by the
  other, so the number moves, and the hub's two wires that carry the pack with it
  (`PLAYER_VERSION` 23, `HUB_VERSION` 40: HUB.md 3.8). Bytes: none measured.
- Nothing in a snapshot or an input changed. A body in its script's recovery is in the
  script's stance (`CAST` for a spell), as it is through the wind-up: the stance byte and
  the ability beside it say it, and a client that plays the row's clip holds its pose so
  long. The own body's is predicted by the same rule (`script_duration`).

## 64. Changes in v58 (an area ahead of the body, 2026-12-28)

`PROTOCOL_VERSION` 58 (VOCABULARY.md 4, `Ahead`).

- **`Content.pack`**: an area's `Origin` has a seventh case, `Ahead { distance }`, after the
  six. A build that knows six cannot read a pack that has it, so the number moves, and the
  hub's two wires that carry the pack with it (`PLAYER_VERSION` 24, `HUB_VERSION` 41:
  HUB.md 3.8). Bytes: none measured.
- Nothing in a snapshot or an input changed: the area's entity says where it lies, as every
  area's does.

## 65. Changes in v59 (the questions in the content, 2026-12-30)

`PROTOCOL_VERSION` 59 (START.md 5, "Toma's questions"; CONTENT.md 3.5; card TB-219).

- **`Content.pack`**: the pack ends in `quests`, the rows of `quests.toml` (`QuestDef`: key,
  giver, cell, after, against, map, letter), and carries each among its `trials` as an act of its
  map; `creatures` has brother Toma. A build without the field cannot read a pack that has it,
  so the number moves, and the hub's two wires that carry the pack with it (`PLAYER_VERSION` 25,
  `HUB_VERSION` 42: HUB.md 3.8). Bytes: the pack is 18,276 bytes as bitcode with today's
  content, 17,853 without the six, their acts and Toma (+423; Toma's row 50 of it), measured once
  on the branch.
- Nothing in a snapshot or an input changed, and nothing reads the questions yet (TB-220, TB-221).

## 66. Changes in v60 (a body's time is the zone's, 2026-12-28)

`PROTOCOL_VERSION` 60 (sections 4, 5 and 7.1; the director's question and the hole are in
section 4).

- **Snapshot header**: `input_spare`, 8 bits signed, after `last_input_tick` (section 5).
  One byte a snapshot: 64 B/s a client at 64 Hz. The test vector of an unchanged scene is
  29 bytes (28).
- **`last_input_tick`** is the number of the last frame *lived*: it advances for a body
  whose client sends nothing (one a tick after 8 ticks owed), and through the numbers a
  client skipped. A v59 client would have read such a number as "older than the ring" and
  never sent a frame the zone took again; hence the version.
- **The input datagram** is unchanged. What changed is what the zone does with its numbers
  (section 4): none is skipped, and a number no frame came for is lived idle. A run of
  frames in a datagram still begins anew after the client put its clock forward.
- Nothing of the pack, the control stream or the hub's wires moved: `PLAYER_VERSION`,
  `HUB_VERSION` and the content's `VERSION` stay.
- **Replays**: a frame of a replay is a snapshot, so `gm-replay`'s `SNAPSHOT_CODEC` is 3:
  a replay of an older build is not read. A recorded body's `last_input_tick` now runs on
  through its client's silence.
- Gone: `Zone::quiet` and `QUIET_SECS` (WEB.md 3.3).

## 67. Changes in v61 (whom an area hurts, 2026-12-29)

`PROTOCOL_VERSION` 61 (VOCABULARY.md 5.3, `hurts`). Made as 60 on its branch; joined onto main on
2027-01-01 it comes after the questions (59) and the body's clock (60).

- **`Content.pack`**: an area has one field more, `hurts` (`Everyone`, `Foes`), after its
  `damage`. A build without it cannot read the pack, so the number moves, and the hub's two wires
  that carry the pack with it (`PLAYER_VERSION` 26, `HUB_VERSION` 43: HUB.md 3.8).
- Nothing in a snapshot or an input changed.

## 68. Changes in v62 (a bolt, an area and a hit say their ability, 2027-01-01)

`PROTOCOL_VERSION` 62 (LOOK.md 13.14). Made as 61 on its branch.

- **A projectile's spawn info gains `ability`** (uvar) after its `input_tick`: the ability that let
  it go (`AbilityId`: the pack's index and one; 0 none). Another's bolt was drawn by what its owner
  acts when it is first seen, which can be its next ability already. One or two bytes a bolt, once.
- **An area's spawn info gains `ability`** (uvar) after its `harmful`, for the same reason: the
  ability that made it; for what a bolt leaves where it lands, the bolt's own.
- **`Hit` gains `ability: u16`** at its end: the ability that struck, as a body's `acting` is told
  (the pack's index and one). Of a bolt or an area it is the one that let it go, kept with it from
  that moment (`Projectile::source`, `Area::source`: the zone's own word of a blow's ability,
  MODES.md 10.2, is the same field), whatever its owner does by the time it lands; 0 for a
  status's pulse and a parry's answer. One or two bytes a blow.
- A client draws the blow's `hit` by it (`Effects::hit_by`). Where it says 0 the blow is drawn as
  before: as what the striker acts, or as the area of its that pulses there.
- *Rejected:* a client that works it out from where the striker's bolts are: the word of a hit comes
  about 0.15 s before another body's bolt is drawn there, and a second bolt a tenth of a second
  after the first got the first one's look.
- A recording (`gm-replay`) keeps a bolt's and an area's with its snapshots, and not a hit's: its
  `SNAPSHOT_CODEC` is 4 (3 is the body's clock's, section 66), and a recording of an older build
  is not read. The pack and the hub's wires are unchanged.

## 69. Changes in v63 (the quests' shape in the pack, 2027-01-01)

`PROTOCOL_VERSION` 63 (START.md 5, "Any giver's quests"; CONTENT.md 3.5; card TB-306).

- **`Content.pack`**: a row of `quests` (`QuestDef`) is key, giver, **deed**, after, map,
  **letter**. The deed is `Deed` (one kind today, `Cell { cell, against }`: the cell and whom it
  is done against, as the row had them), and the letter is optional (`Option<u8>`: a quest may
  light none). A build of the older shape cannot read the pack, so the number moves, and so do
  the hub's two wires that carry the pack with it (`PLAYER_VERSION` 27 for
  `PlayerResponse::Content`, `HUB_VERSION` 44 for `HubResponse::Content`: HUB.md 3.8). The
  content's own `VERSION` stays: no table's rows changed, and the bundle is the same bytes.
- Nothing in a snapshot, an input or a control message changed; the hub writes an answer as
  before, a pass of the quest's act.

## 70. Changes in v64 (whom a player spoke to, 2027-01-01)

`PROTOCOL_VERSION` 64 (START.md 5, "Speaking to people, and a quest's parts"; card TB-307).

- **`FromClient::Talk { to: u32 }`**, at the end of the enum: `E` at a person who speaks, by
  the person's entity; sent beside what the client says itself, for every such person. Not
  answered. The zone takes it only from a living body within 1.25 times `NPC_REACH` of a living
  person of the pack (an `npc` with a role), through the bucket of the screens' requests (four
  a second, eight in hand), and drops anything else without a word.
- **`Content.pack`**: a quest's deed has a second kind, `Deed::Speak { to }` (the persons'
  roles), so the pack is another record on all three wires that carry it: the number, and
  `PLAYER_VERSION` 28 and `HUB_VERSION` 45 (HUB.md 3.8). A part of a quest is reported to the
  hub as a pass of its own act (`<quest>_<role>`, a trial of the pack as a quest's answer is):
  no new request.

## 71. Changes in v65 (the deed of carrying a thing, 2027-01-02)

`PROTOCOL_VERSION` 65 (START.md 5, "Carrying a thing"; CONTENT.md 3.5; card TB-308).

- **`Content.pack`**: a quest's deed has a third kind, `Deed::Carry { to }` (the receiver's
  role), so the pack is another record on the three wires that carry it: the number, and
  `PLAYER_VERSION` 29 and `HUB_VERSION` 46 (HUB.md 3.8). The thing carried is a part of the
  quest, `<quest>_taken`, reported as any part is: no new message, no item.

## 72. Changes in v66 (the deed of taking a thing at a place, 2027-01-02)

`PROTOCOL_VERSION` 66 (START.md 5, "Taking a thing at a place"; CONTENT.md 3.5; card TB-309).

- **`Content.pack`**: a quest's deed has a fourth kind, `Deed::Take { place }` (a place of the
  land by its key), so the pack is another record on the three wires that carry it: the number,
  and `PLAYER_VERSION` 30 and `HUB_VERSION` 47 (HUB.md 3.8).
- **`FromClient::Take { place: u8 }`**, at the end of the enum: `E` at a place where a quest's
  thing is taken, by the place's number among the map's `gm_goal`s in entity order (as `Use`
  names a fixture); the client sends it only within the stall's reach of that goal while such a
  quest is open and its thing not taken. Not answered. The zone takes it through the bucket of
  the screens' requests from a living body in the stall's reach of that goal (a press a few
  steps early waits for them, as a shrine's does) and judges it as a quest's deed; anything else
  is dropped without a word. The thing taken is the part `<quest>_taken`, reported as any part
  is.
