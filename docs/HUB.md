# Hub: accounts, characters, zones, handoff

Status: v1.9 (hub v20 of 2026-10-19: the smithy, ITEMS.md 6.6: `EconOp::Smithy` and `CraftView`, `ZoneEconOp::SmithBuy` and `Forge`, `EconReply::Smithy` and `CraftView`, player v14; Phase 14: a gear reading names the templates worn, so a zone can say what a body holds, LOOK.md 6.2; v1.8 of Phase 12: parties, lines relayed between zones, a trade opened by the zone both play in, a hire that names its price, section 3.10 and PARTY.md; Phase 11: what is worn, buying through a zone, the limit on the economy's requests and the operator's hand, section 3.9 and ITEMS.md; Phase 10: what the client's screens lean on, section 3.8; Phase 9: conduct, section 3.7; Phase 8: the web listener, section 3.6; Phase 4; the economy requests of Phase 5; models, stalls in the world and the
saved position's zone of Phase 6; squads, trials and gated zones of Phase 7, section 3.5). This document is the contract between `gm-hub`, `gm-server` and the
clients for everything that outlives a zone process: accounts, characters, where a character is,
and how it moves between zones. PLAN.md 2.1 (Postgres via sqlx, in-memory session state), 11.3
(hub-directed handoff with a ghost until the ack), 11.4 (data model) and 11.7 (one zone process
per map, one hub) are binding. When the code and this document disagree, the document wins.
Section 8 records the independent design review this version went through.

## 1. Principles

1. **The hub owns identity and persistence; zones own simulation.** A zone never touches the
   database. Everything a zone needs about a character arrives in one message when the character
   is claimed, and everything it changed goes back in one message when the character leaves.
2. **Zones verify, the hub issues.** Entry to a zone is a short-lived, single-use, zone-bound
   token signed by the hub (ed25519). A zone can verify it offline and asks the hub only to
   *claim* the character, so a stolen token is worthless after one use and never valid elsewhere.
3. **One transport.** The hub speaks the same QUIC the zones speak (`quinn` natively, WebTransport
   in the browser), with `bitcode` messages on bidirectional streams, one request per stream. The
   client binary gains no HTTP stack; the browser build needs nothing new.
4. **Every state change is one transaction.** A character is in exactly one place at a time
   (`characters.location`), moved only by the hub inside a transaction; the ledger of Phase 5
   builds on the same rule.
5. **Measured.** 200 bots on one zone must leave half the tick free; the login → zone → handoff
   → logout round trip is timed and gated.

## 2. Processes

- `gm-hub`: one process per deployment. Listens on one QUIC endpoint for clients and zones,
  holds the zone registry in memory, talks to Postgres through `sqlx`. Migrations ship with the
  binary and run at start (`gm-hub --database-url ... [--migrate-only]`).
- `gm-server`: one process per zone. At start it connects to the hub (`--hub ADDR --hub-cert
  PATH --zone-secret S --zone-id NAME --public-addr ADDR`), registers, heartbeats every 5 s, and
  keeps the connection as its control channel to the hub. Without `--hub` it runs **open** as in
  Phases 2 and 3 (empty tokens accepted; builds live for the session).
  **A zone ends when that connection does** (2026-12-24): the hub stopped or restarted, or
  was not heard for the idle timeout of ten seconds. It logs `the connection to the hub is
  lost: the zone ends`, sends everybody away and exits 1. It does not connect again: a hub
  that starts anew has another key and certificate and knows neither the zone nor who plays
  in it, so the stack is started again whole (`scripts/dev/play.sh run`, the cloud's unit).
  Until then the zone stayed up deaf: its heartbeat task ended with a warning, every save,
  pass and purchase after that failed or was lost, nobody new could be sent to it, and the
  people inside played on with nothing kept. (A heartbeat the hub refuses is logged and the
  next one sent: only a failed transport ends the beat.)
- `gm-client` / `gm-bot`: `--hub ADDR --hub-cert PATH --user EMAIL --password PW
  [--character NAME] [--zone ID]`; they log in, pick a character and a zone, receive a ticket,
  and connect to the zone with it. `--connect` without a hub still works for development.

### 2.1 Bots (2026-12-24, migration 0026)

**A bot is an account an operator marked**, `accounts.bot`, and not one that is called like
one. `gm-hub --bot-accounts NAME,NAME,...`, run on the database's machine as
`--grant-moderator` is, makes the accounts that are not there with the password in
`GM_BOT_PASSWORD` and marks them; nothing else sets the column. The names it takes are in the
bots' domain, `@bots.test`, so that a slip of the operator's hand cannot take a person's
account. `scripts/dev/play.sh` runs it for every account it registers, by its exact name,
before the hub is asked anything, and makes the password itself (`bots-password` in the play
directory, mode 0600, beside `zone-secret`): it is in no file of the repository and on no
command line.

What the mark means, and what is asked for it:

- **A marked account logs in from the hub's own machine only** (a peer on loopback, which the
  stack's bots are on every stack), and a name in the bots' domain is **registered** there
  only. Any other peer is answered `Credentials` at the login, with the right password as
  with a wrong one, and after the same work. At the registration it is told that the name is
  kept for the game (`said.account_kept`), a name that is taken as one that is not: the whole
  domain has one answer. (Until 2026-12-24, 16:00, that was `Credentials` too, and a person who
  asked for such a name read "Wrong account name or password." in the form for a new account.)
- **A preset at creation is a marked account's.** Anybody else who names one is told what
  buying an ability is told (`said.build_nothing_bought`): a preset is a body with up to three
  abilities that no stage of the journey locks.
- Its characters are given the journey by the stack that runs them (`pass_bots` in play.sh)
  and are owed no starter kit (START.md 4).

Until then the bots' password was a word in `play.sh`, in a public repository, on the public
server as on the LAN's; every character of every account whose name ended in `@bots.test` was
given all seven trials, the rite with them, at each start of a stack; and anybody could
register such a name. Rejected: a pattern on the name with the domain shut (whoever is
already in stays in, and a name goes on deciding what an account is); a password alone (it
says who may be a bot and leaves the hub unable to tell one, which creation needs); the mark
for every account of the domain in the migration (it would have marked strangers).

## 3. Hub protocol

Transport: QUIC with the idle timeout and keep-alive of PROTOCOL.md 1 (10 s, 2 s), **1,024**
concurrent bidirectional streams per connection (a zone saving thirty characters at once must
never block on a stream limit) and, since Phase 6, QUIC's loss-based congestion control (Cubic)
instead of the zones' fixed 64 KiB window: that window is right for a few KB/s of datagrams and
would cap a model download at 640 KB/s on a 100 ms path (MODELS.md 6.2).
Certificates: the hub presents a self-signed certificate written at start (`--cert-out`);
clients and zones trust exactly that file. Every request is one bidirectional stream: the
requester writes one framed `HubRequest` and finishes; the hub writes one framed `HubResponse`
and finishes. Framing is PROTOCOL.md 8 (big-endian u16 length + `bitcode`). Messages over
65,535 bytes are protocol errors. Since v1.6 a stream **begins with the version** of these
messages in a frame of one byte (`HUB_VERSION`, 9 since Phase 14, 11 since the stacks of MODES.md 11), and the hub answers with its own in the
same way before anything else, going on to the response only when the two are equal: a
zone, a tool or a bot of another build is told so ("the hub speaks version N") instead of
failing to decode. A stream that begins with an empty frame speaks the players' messages
(3.8), with a version of their own. A stream that asks nothing within 15 s is dropped. Two requests carry bytes that are not messages (MODELS.md
6.2): `ModelUpload` is followed on the same stream by `len` raw bytes, checked against the
limit before one of them is read, and the answer to `ModelGet` and `Mod(Preview)` is
`Blob { len }` followed by `len` raw bytes. A zone's connection also carries hub-initiated
notices on unidirectional streams opened by the hub (`HubNotice`, section 3.4).

```
enum HubRequest {
    // anyone
    Register { email: String, password: String },
    Login { email: String, password: String },
    // accounts (session: the Login response's session id, 24 h, in-memory)
    Characters { session: SessionId },
    CreateCharacter { session: SessionId, name: String, build: BuildChoice },  // a body with nothing bought; a preset's name from a bot's account (2.1); a whole build is refused since 2026-12-24 (BODIES.md 3.5)
    // (The players' `SetBuild` of an offline character went with `HUB_VERSION` 22, MATRIX.md 20;
    //  since 25 a zone asks `SetBuild { character, build }` for a character playing in it, 3.9.)
    ListZones { session: SessionId },
    Content { session: SessionId },                              // the pack and the presets' blurbs (3.8)
    Trials { session: SessionId, character: CharacterId },       // what it has passed (3.5)
    Enter { session: SessionId, character: CharacterId, zone: ZoneId },   // "" = where it was, else the start zone (3.8)
    Logout { session: SessionId },
    PlayHere { session: SessionId, character: CharacterId },     // whoever plays it now is sent away (3; v36)
    // zones (authenticated by the zone secret in ZoneHello, once per connection)
    ZoneHello { secret: String, zone: ZoneId, map: String, map_hash: u64, addr: SocketAddr, cert_der: Vec<u8>,
                requires: Vec<String>,           // trials that open the zone; empty = open to all (3.5)
                max_players: u32 },              // how many clients it takes (3.8)
    Heartbeat { players: u32, tick_mean_us: f32,
                closing: Option<u32> },          // a raid is over there: shut for so many ms (3.3; v37)
    Claim { token: SessionToken },
    Save { character: CharacterId, state: CharacterState, leaving: bool },
    Release { character: CharacterId },          // claimed, and no body for it here (3.8)
    Handoff { character: CharacterId, state: CharacterState, to_zone: ZoneId,
              web: bool },                       // the traveller's client is a browser (3.8)
    Trial { character: CharacterId, trial: String, secs: u32 },  // a character here passed it (3.5)
    // the economy (ECONOMY.md): a session for one of its own characters; a zone for itself
    Econ { session: SessionId, character: CharacterId, op: EconOp },
    ZoneEcon(ZoneEconOp),
    // parties and lines (PARTY.md 3; 3.10): a zone, for a character that plays in it
    ZoneParty(ZonePartyOp),                      // Invite, Answer, Leave, Remove, Say, Read
    // avatar models (MODELS.md 6.2, 10)
    ModelUpload { session: SessionId, frame: u8, tos_version: u16, len: u32 },   // + len bytes
    ModelList { session: SessionId },
    ModelDrop { session: SessionId, model: ModelId },
    SetModel { session: SessionId, character: CharacterId, model: Option<ModelId> },
    ModelGet { session: SessionId, model: ModelId, format: u8 },   // the texture format wanted (MODELS.md 5.2), since v17
    Mod { session: SessionId, op: ModOp },      // moderators: Queue, Preview, Decide, Takedown,
                                                // Reinstate, SetUpload, SetTrust, ClearStrikes
}

enum HubNotice {                   // hub → zone, unidirectional streams
    Claimed { character: CharacterId },
    Kick { character: CharacterId, reason: String },
    ModelRevoked { model: ModelId },            // to every zone (MODELS.md 6.3)
    StallClosed { stall: i64 },                 // to the stall's zone (ECONOMY.md 7)
    HireEnded { hirer: CharacterId, hire: i64 },// to the hirer's zone (3.5)
    // 3.10: to the zone of each character it concerns, the asking zone among them
    Party(PartyNews),                           // a party changed: its number, what it is now, who left
    Invited { to: CharacterId, from: String },
    Declined { to: CharacterId, by: String },
    Heard { to: Vec<CharacterId>, channel: u8, from: String, text: String },  // everybody of the zone who hears it
}

enum HubResponse {
    Ok,
    Err(HubError),                 // typed: Credentials, Taken, NotFound, Busy, Unauthorized,
                                   // Invalid(String), Internal, Insufficient, Full, Cooldown,
                                   // Gone (taken down, not served), Locked(trials) (3.5)
    Session { session: SessionId, account: AccountId },
    Characters(Vec<CharacterSummary>),
    Character(CharacterSummary),
    Trials(Vec<(String, u32)>),    // trial key, best time in seconds
    Zones(Vec<ZoneSummary>),       // id, map, players, max_players, web, min_trust, requires, address,
                                   // cert hash, up for ms
    Content { pack: ContentPack, blurbs: Vec<String> },   // 3.8
    Ticket(ZoneTicket),            // addr, cert_der, token
    Claimed { character: CharacterId, name: String, state: CharacterState, team: u8,
              model: Option<ModelRef>,    // the avatar model it wears, while it is active
              squad: Vec<HiredAvatar>,    // its active hires (3.5)
              gear: GearReading,          // what its worn items do to damage, numbered (3.9)
              party: PartyReading },      // the party it is of, numbered (3.10)
    Registered { public_key: [u8; 32] },  // the hub's token verification key
    Econ(EconReply),               // Done, Id, Ids, Holder, TradeView, Trade, Decided, Tavern,
                                   // Squad, Stall, Stalls, Listings, Gear
    Party(PartyReply),             // Invited, Declined, News, Said, Reading (3.10)
    Saved { party: u64 },          // to a Save that does not leave: the number of the character's
                                   // last change of party (3.10)
    Models(Vec<ModelSummary>),
    ModelAccepted { model: ModelId, status: ModelStatus },
    Blob { len: u32 },             // + len bytes
    ModQueue(Vec<ModEntry>),
}
```

`SessionId` is 16 random bytes; sessions live in hub memory until 24 h after their last use
or until `Logout` (3.8).
`CharacterId`, `AccountId` are database ids (i64). `ZoneId` is the zone's configured name.
Character names follow 3.8 (2..=24 bytes, letters first, unique by what they look like); an
account holds at most **10** characters. Password hashing runs on the
blocking pool behind a semaphore of 8 permits; a ninth concurrent `Register`/`Login` answers
`Busy` rather than stalling the executor that carries the zones' heartbeats. `Register` and
`Login` are rate limited per source address (a token bucket of 10 per minute).

**Accounts a day (2026-12-24, ECONOMY.md 9.2).** Beside that bucket an address may **make** so
many accounts in any 24 hours: `--accounts-per-day`, 5 unless told otherwise. What the journey
pays it pays every account, and an account costs nothing. Only an account that was made counts
(a name that is taken or that cannot be costs nothing), a login never does, and the refusal is
a sentence (`Invalid`, `said.account_too_many`), not `Busy`: waiting a minute does not help.
The times are kept in memory, so a hub that starts again counts from nothing; an address is
the whole address (no stack listens on IPv6, where one house has a whole prefix of them). Peers
on loopback are left out as they are of the two limiters below. `scripts/dev/play.sh` passes
1000 on a stack for testing and leaves a public one the default; the gates pass 100000.

**The zone secret and the limiters (2026-12-23).** The secret in `ZoneHello` is compared in a
time that depends on the lengths only, and wrong ones are counted per source address: after
five, that address's hellos are answered `Busy` unread, right secret or wrong, and one guess
comes back a minute. A hub that **listens beyond loopback** leaves peers on loopback out of
both per-address limiters: they are the machine's own programs (the stack's zones, and its
bots, which log in thirty at a time from one address and would starve on ten a minute), and
whoever runs programs on the hub's machine has the database anyway. A hub that listens on
loopback only (every test, a stack of one machine) limits loopback like any address.
Rejected: a flag for it (sixteen `HubConfig` literals in the tests for a rule the listen
address already states). The secret itself belongs in `GM_ZONE_SECRET`, not on a command
line; `scripts/dev/play.sh` makes a random one per stack. Still one endpoint for clients and
zones: a zone listener of its own on loopback is not built.

`EconOp` and `ZoneEconOp` are listed in `gm-hub-proto::protocol` and specified by ECONOMY.md:
every op is one database transaction. `Econ` is refused with `NotFound` unless the character
belongs to the session's account, with `Unauthorized` for a request `PlayerEcon` does not have
(since 2026-12-24, in either encoding: ECONOMY.md 10), and with `Busy` past five requests a
second for one account (3.9). `ZoneEcon` is refused with `Unauthorized` on any connection
that has not said `ZoneHello`; a zone grants only to characters playing in it and decides only
contracts whose instance it is.

`Logout` of an account's **last** session while a character is in a zone also tells that zone
to drop the player (`HubNotice::Kick`): nobody is left playing for an account that has logged
out everywhere. Logging out of one client leaves the account's other client alone (3.8).

**`PlayHere` takes a character over from another window** (2026-12-25, `HUB_VERSION` 36,
`PLAYER_VERSION` 19). A character is in one zone at a time and an `Enter` of one that is played is
`Busy`; the client could only guess why, and said "still leaving its last place" of somebody who
stood in the Yard in another tab. `PlayHere` is asked by the account's own session (`NotFound`
of anybody else's character): the zone that has the character is told to drop it (`Kick`, "You are
playing this character in another window now."), saves it and lets it go as at a logout, and
the client asks to `Enter` until it is let in. With nobody playing it the answer is `Ok` too: a
window that was closed meanwhile is no fault. A character on its way into a zone (a ticket out)
is not touched; the ticket runs out by itself. The other window's session stays: it is at its
characters, and can take the character back the same way. Rejected: an `Enter` that takes over
by itself (a phone taken out in the middle of a fight on the PC would end it unasked), and an
answer that says who plays it (the hub knows the zone, and the zone knows no windows).

### 3.1 Tokens

```
SessionToken {
    payload: TokenPayload { account, character, zone: ZoneId, issued_at, expires_at, nonce: [u8; 16] },
    signature: [u8; 64],            // ed25519 over the bitcode-encoded payload
}
```

- Valid for **60 s** from issue; bound to one zone; the nonce is single-use (the zone keeps the
  nonces it accepted until their expiry). Zones allow **5 s** of clock skew on the expiry check;
  NTP on every host is a deployment requirement, not a protocol feature.
- The hub's signing key is persisted (`--key PATH`, created on first start) so a hub restart
  does not invalidate tickets issued a moment before it; zones re-read the public key from
  `Registered` on every reconnect.
- The zone verifies the signature against the hub's public key (from `Registered`), the zone id,
  and the expiry **before** it answers `Hello`; then it sends `Claim` to the hub. The hub moves
  the character to the zone in one transaction and returns the state. A character that is in
  another zone cannot be claimed; a character `in_transit` can be claimed only by the zone the
  ticket names. The zone ignores `Hello.name` when a token is present: the name comes from
  `Claimed`.
- A zone without a hub (`--open`) accepts the empty token as in Phase 2.

### 3.2 Character state

```
CharacterState {
    build: Build,                   // MATRIX.md 9; told at the claim; ignored in a save and a handoff since v25
    zone: Option<ZoneId>,           // where the position belongs; None = spawn
    position: [f32; 3], yaw: f32,
    viewport: u8,                   // last viewport preference
    play_seconds: u32,
}
```

The zone saves every **30 s**, on `Bye`, on disconnect, on handoff and when it stops. **The
build is not a save's to write** (MATRIX.md 25, 2026-12-23): the state still carries one, and
the hub neither validates nor stores it. A build changes at creation, in the repair at `Enter`
and by a zone's `SetBuild` (3.9), so what a body wore in a team zone (a preset from the arena's
keys, a bot's counter-pick, a game master's respec) is never the character's. Until that day a
save wrote the build, and a zone saved at once when it took a respec: a character came home from
the arena as the preset it had put on, with another body. The hub
accepts a `Save` or `Handoff` only from the zone the character is in (`location.zone` equals the
zone authenticated by `ZoneHello`); a late save from an origin zone after a handoff, or a rogue
zone writing someone else's character, is refused with `NotFound`. Streams are unordered, so this
rule, not arrival order, is what keeps the location right.

`zone` is the zone whose map the position is on (the column `pos_zone`, written with every
save), not where the character is: a claim hands the position to a zone only when it is that
zone's own, and the zone uses it only when it is still a place to stand on its map (otherwise
the character spawns). **[CORRECTED in Phase 6]** Until then the hub compared against
`location_zone`, which is null while offline and names the origin during a transit, and a zone
trusted whatever it was given: a first entry and every arrival from another zone were placed at
the saved coordinates of the previous map (the origin for a new character), usually inside a
wall. The Phase 4 round trip did not notice because its assertions were about the database;
it now also requires the bots to cover ground in both zones.

**A claim carries the state as saved, its `zone` too** (2026-12-27, package K9; WORLD.md 16).
Until then the hub cleared `zone` in a claim whenever the position was another zone's, and a
zone could not tell where a body came from; a zone on land needs it to stand one that comes from
behind a door at that door (the valley's `from:dungeon` spawns). Every zone still places a body
at a position only when `zone` is its own (`gm-server` `net.rs` `placed_in`, the one reader of
it): a map's arrival from another zone is at a spawn, as before. No message, column or version
changed.

### 3.3 Handoff

1. Client → zone: `FromClient::Travel(zone)`.
2. Zone → hub: `Handoff { character, state, to_zone }`. The hub checks the target is registered,
   marks the character `in_transit(from, to)` in one transaction, and answers `Ticket` for the
   target zone.
3. Zone → client: `FromZone::TravelTicket { .. }`. The player's body becomes a **ghost**: it stays in
   the zone (visible, can be hit, cannot act) for at most **10 s**.
4. Client: `Bye` to the origin zone, connect to the target with the ticket's token, `Hello`.
5. Target zone: verifies, `Claim`s; the hub moves the character `in_transit → in target zone` and
   tells the origin zone (`HubNotice::Claimed { character }` on the zone's hub link) to drop
   the ghost. If no claim arrives within 10 s the origin zone keeps the player
   where it was (the hub reverts `in_transit` to the origin zone when the origin zone saves next).

A character in transit cannot `Enter` any zone except with the ticket it was issued, unless the
transit is older than **15 s**: then the hub treats it as abandoned (the origin zone died or the
client never arrived) and `Enter` moves the character directly to the requested zone, at its
spawn. Nothing can wedge a character forever.

**A zone may ask for a handoff nobody pressed for** (START.md 5, "Doors", 2026-12-26): three minutes
after a dungeon's last fight it sends everybody to the Town as if each had asked, and a client
follows a ticket whoever asked for it. **And it may shut its door meanwhile**: `Heartbeat.closing`
says for how many milliseconds nobody is to be sent there (`HUB_VERSION` 37, `PLAYER_VERSION` 20; sent
at once when it changes, and with every heartbeat after, so a zone that dies takes it along), and
`Handoff` and `Enter` are answered `HubError::Closing { secs }`. One is let in all the same: a
character whose saved place (`pos_zone`) is that zone, at `Enter`. He was in the raid and lost his
line. `Enter` answers `Busy` while a zone still has the character, before it looks at anything else
of its row: a row read a moment before the leaving save named the place before last, and a
character quick to log in again was sent to the Town out of his own raid.

### 3.4 Hub notices

The hub opens a unidirectional stream to a zone for each notice: `HubNotice::Claimed {
character }` (drop the ghost), `HubNotice::Kick { character, reason }` (the account logged
out, or an operator removed it), `HubNotice::ModelRevoked { model }` (to every zone: a takedown,
MODELS.md 6.3), `HubNotice::StallClosed { stall }` (to the stall's zone: its owner closed it
or its 48 h ran out, ECONOMY.md 7), `HubNotice::HireEnded { hirer, hire }` (to the zone the
hirer plays in: the avatar's owner took it back, or the hirer dismissed it) and the four of
3.10 (`Party`, `Invited`, `Declined`, `Heard`). Notices are advisory for the zone's
bookkeeping; the database is already updated when they are sent. A zone that reads a notice
it does not know goes on to the next: one stream, one notice.

### 3.5 Squads, trials and gated zones (COMPANIONS.md 3.3, 10, 11)

- **The squad at the claim.** `Claimed.squad` lists the character's active hires, oldest
  first, at most the squad capacity of its build (three, five with a leadership ability):
  `HiredAvatar { hire, character, name, build, model, expires_at }`. The zone spawns a
  companion for each; a hire whose stored build no longer validates against the content is
  left out. The same claim ends every active hire *of* the claimed character as an avatar
  (its owner is playing it now, ECONOMY.md 11) and tells the hirers' zones.
- **Trials.** `Trial { character, trial, secs }` is accepted from a zone only for a
  character playing in it and only for a trial the content gives to that zone's map; it is
  stored once per character and trial with the fastest time (`trials`). `Trials` answers a
  session what one of its characters has passed.
- **Gated zones.** A zone that registers with `requires` (trial keys of the content; at most
  16) is entered only by characters that have passed one of them: `Enter` and `Handoff`
  answer `Locked` with the trials' names otherwise.
- **Zones behind a door** (2026-12-27, `HUB_VERSION` 39; review RV8, finding 3). A zone
  started with `--behind-a-door` says so once after its hello (`ZoneBehindADoor`, answered
  `Ok`; for as long as its connection lives). `Enter` then gives it, by name or as a default,
  only to a character whose saved place is in it (one whose line was lost there, as a raid
  that is closing already reads); any other is answered `Invalid` with the zone's sentence
  for a travel asked away from the door ("Walk up to the door of the Dungeon first."), and
  goes in by walking up to it on land. `Handoff` is not asked: the zone's own rule (WORLD.md
  16) holds a travel to the door. The land's journey stack gives it to its Dungeon and Arena;
  the Town's stack does not. Rejected: a field of `ZoneHello` (every zone and test that
  registers would change for one flag of two zones).
- **A kill** is reported with `ZoneEconOp::GrantKill` (ECONOMY.md 9): one transaction, once
  per `(zone, reference)`. Since `HUB_VERSION` 35 (2026-12-25, no migration) an entry of
  `components` may name a stack's template in place of a material: what the kill gives
  everybody it pays (a bandage, ECONOMY.md 9 item 8). One more onto the stack carried, a
  new stack where a slot is free, nothing at the cap or for one who has left the zone, and
  no id in the answer.

### 3.6 Browsers (WEB.md 2)

- `gm-hub --web-listen ADDR [--web-cert PEM --web-key PEM] [--web-url URL] [--web-origin
  ORIGIN]... [--web-info-out FILE]` opens a WebTransport listener beside the QUIC endpoint.
  A session's bidirectional streams carry the same requests with the same framing, one per
  stream; uploads and downloads write their bytes raw on the stream as before. Zones keep
  talking QUIC.
- `ZoneHello` gains `web: Option<WebAddr>`: the zone's own WebTransport listener. `ZoneTicket`
  carries it on, so a ticket names both ways into a zone; a browser needs `web`, a native
  client `addr` and `cert_der`.
- Rate limits and sessions do not know the transport. The `Origin` allow-list of the web
  listener is not authentication (WEB.md 2.1).

### 3.7 Conduct (ANTICHEAT.md)

- Zones: `ZoneAim { nonce, character, stats }` (a client's aim numbers since its last
  report, added to its account's week; the nonce makes a repeat count once),
  `ZoneReplay { summary, len }` followed by the file's bytes (answered `ReplayStored { id }`;
  stored by hash under `<models-dir>/replays/`, the same bytes twice being one replay; the
  summary names the reports the file was written for and each is given the replay),
  `ZoneReport { reporter, target, reason }` (answered `ReportOpened { id }` within the
  reporter's limits). `ZoneHello` gains `min_trust`. A zone speaks for any existing
  character here: a leaver's numbers arrive after it went.
- Everyone: `Login` answers `Err(Banned { until, reason })` for a banned account, after the
  password. `Enter`, `Claim` and `Handoff` refuse a banned account and one below the
  destination's `min_trust` (`Locked("trust tier N")`).
- Moderators (`Mod`): `AimReport`, `Replays`, `ReplayGet` (a blob), `Reports`,
  `ReportVerdict`, `Ban`, `Unban`, `Reputation`, `Adjust`; each is a `mod_log` row. A ban
  ends the account's sessions, kicks its characters from their zones (the `Kick` notice)
  and closes its stalls.
- Once a minute the hub's sweeper also deletes replays past their retention, closes flags
  older than 90 days, and removes files in the replay store that no row names.
- An account is promoted from trust tier 0 to 1 (ten hours played, a reputation that is not
  negative, no report upheld in 30 days) when a character's leaving save arrives, when aim
  numbers arrive, and at the door of a zone that asks for a tier.
- Migration 0006 (`conduct`): `replays`, `replay_participants`, `aim_weeks`, `aim_reports`,
  `flags`, `reports`, `reputation`, `bans`, `mod_log`, `accounts.reputation`.

### 3.8 What the client's screens lean on (CLIENT.md 7)

- **The players' messages** (`gm_hub_proto::player`). `PlayerRequest` is the requests a
  player's client makes (`Register`, `Login`, `Characters`, `CreateCharacter`, `ListZones`,
  `Content`, `Enter`, `Logout`, `ModelGet`, and since Phase 11 `Econ` with the few economy
  requests that have a screen, 3.9) and `PlayerResponse` their answers (`Ok`, `Err`,
  `Session`, `Characters`, `Character`, `Zones`, `Content`, `Ticket`, `Blob`, `Econ`), as enums of
  their own: the same requests, handled by the same code, in an encoding that does not carry
  what zones, moderators and the economy say. (A browser client that spoke `HubRequest` paid
  89 KB of its megabyte for codecs it never uses.) On the wire a stream that speaks them
  begins with an **empty frame** (`00 00`: no `HubRequest` encodes to nothing) and a frame
  of one byte, the **version** of the players' messages (`PLAYER_VERSION`, 3 since Phase 12); the hub
  answers with its own version in a frame of one byte, and then, if the two are the same,
  with the framed `PlayerResponse`. A client of another version is told so in words it can
  show, whatever else changed between the builds. The two versions are apart on purpose:
  the hub's messages change with every phase, and a player's installed client need not
  care unless the ones it speaks did.
- `Content` answers the content pack the hub loaded and one line or two of plain words for
  each of its preset builds (`blurb` in `assets/content/builds.toml`, at most 160
  characters, required), in the pack's order. The blurbs are not part of the pack.
  2026-12-27 (K12, review RV12): a stage of the pack grew by its `part` (START.md 5, "Stages
  in parts"), so the pack is another record on all three wires that carry it:
  `PLAYER_VERSION` 22 (`PlayerResponse::Content`), `HUB_VERSION` 39 (`HubResponse::Content`)
  and `PROTOCOL_VERSION` 56 (the zone's `Content`, PROTOCOL.md 62). Until then an old client
  passed the player's version, failed to read the pack at the roster ("invalid utf8") and
  asked again every second, never told it was another build.
  2026-12-28: an ability of the pack grew by its `recovery` (VOCABULARY.md 6), and the three
  moved again, by the same rule: `PLAYER_VERSION` 23, `HUB_VERSION` 40, `PROTOCOL_VERSION`
  57 (PROTOCOL.md 63).
  2026-12-28: an area of the pack may lie ahead of the body (VOCABULARY.md 4), and the three moved
  once more: `PLAYER_VERSION` 24, `HUB_VERSION` 41, `PROTOCOL_VERSION` 58 (PROTOCOL.md 64).
  2026-12-30: the pack carries the questions (START.md 5, CONTENT.md 3.5), and the three moved
  again: `PLAYER_VERSION` 25, `HUB_VERSION` 42, `PROTOCOL_VERSION` 59 (PROTOCOL.md 65). A
  question's answer is written as a trial's pass, under the question's key, by the code that was
  there (`zones.rs`, `ladder.rs`).
  2026-12-29 (joined onto main 2027-01-01, after the questions): an area of the pack says whom it
  hurts (VOCABULARY.md 5.3), and the three moved again: `PLAYER_VERSION` 26, `HUB_VERSION` 43,
  `PROTOCOL_VERSION` 61 (PROTOCOL.md 67).
  2027-01-01 (TB-306): a quest of the pack names a kind of deed and may light no letter (START.md
  5, "Any giver's quests"; CONTENT.md 3.5), and the three moved again: `PLAYER_VERSION` 27,
  `HUB_VERSION` 44, `PROTOCOL_VERSION` 63 (PROTOCOL.md 69).
  2027-01-01 (TB-307): a quest's deed has a second kind, speaking to people, and the three moved
  again: `PLAYER_VERSION` 28, `HUB_VERSION` 45, `PROTOCOL_VERSION` 64 (PROTOCOL.md 70).
  2027-01-02 (TB-308): a quest's deed has a third kind, carrying a thing to a person, and the
  three moved again: `PLAYER_VERSION` 29, `HUB_VERSION` 46, `PROTOCOL_VERSION` 65 (PROTOCOL.md
  71).
  2027-01-02 (TB-309): a fourth kind, taking a thing at a place of the land, and the three moved
  again: `PLAYER_VERSION` 30, `HUB_VERSION` 47, `PROTOCOL_VERSION` 66 (PROTOCOL.md 72).
- `CharacterSummary.last_zone` is the zone the saved position belongs to (3.2).
- `Enter` with an empty zone name tries, in order: the zone the character was last in; its
  home (3.12, since 2026-12-27); the hub's `--start-zone ID`; the zone called `town`; every other
  zone by name. It takes the
  first that is up, has room, asks for no trial or trust tier the character lacks, and has
  a web listener if the request came from a browser. With none: `NotFound`. A zone named
  outright is refused for what is wrong with it (`NotFound`, `Full`, `Locked`, `Invalid`
  for a browser and a zone without a web listener).
- **Room.** A zone says how many clients it takes (`ZoneHello.max_players`, one at least);
  the hub counts the characters whose location is that zone, in the database, and answers
  `Full` to `Enter` and to `Handoff` when there are that many. Characters in transit are
  **not** counted: a ticket costs nothing to ask for, and counting them would let a
  handful of accounts hold every seat with tickets they never use. Two that race for the
  last seat both get a ticket, and the zone's own count decides at its door.
- **`Release { character }`** (zones): the zone claimed the character and has no body for
  it (it is full after all, the build is not valid there, the client went away before the
  handshake ended). The character is offline again and nothing else about it changes: it
  never stood there, so where it last stood is what it was. A claim that fails at the hub
  after the character was moved gives it back the same way. A zone also answers a `Kick`
  for a character it has no body for with `Release`, unless that character's leaving save
  is on its way (a logout races the save of the character it logs out); and a zone drops a
  body whose periodic save the hub refuses as not being there.
- **Transits end.** A character in transit whose ticket has run out (65 s) is offline
  again, by the sweeper once a minute; so are a banned account's transits, at the ban.
- `Enter` refuses a character whose stored build the content no longer takes, in words,
  before any ticket is cut. `Handoff` says whether the traveller is a browser, and a zone
  without a web listener is refused to one (`Invalid`).
- `ZoneSummary` gains `max_players`, `web` (a browser can reach it), `min_trust` and
  `requires`: the travel screen says why a zone cannot be gone to before anybody asks.
- **Sessions slide**: every request that names a session renews it. The client says
  something every ten minutes while it plays (a zone is played without a word to the hub).
  A session ends 24 h after its last use, 30 days after its login whatever its use
  (`SESSION_LIFETIMES`), at its `Logout`, and at a ban; an account has eight at once, and
  a ninth login ends the one used longest ago. Sessions that have run out are forgotten
  once a minute.
- **Login timing.** A name no account has costs the same password hash as one that has
  (a fixed decoy), so the time to `Credentials` does not say which accounts exist.
- **Names** (`gm_hub_proto::names`): trimmed; two characters or more, 24 bytes at most; a
  letter first (ASCII or one of `č ć đ š ž` and their capitals); then letters, digits,
  and single spaces, hyphens and apostrophes between them. Not a reserved word (`zone`,
  `system`, `server`, `admin`, `admins`, `administrator`, `moderator`, `moderators`, `mod`,
  `mods`, `gm`, `gms`, `gamemaster`, `staff`, `support`, `official`, `hub`, `gamengine`,
  `nobody`), nor one as a word of its own or with a number behind it (`Zone 2`, `GM Bob`,
  `Moderator7`). Unique by **skeleton**: small letters without their marks, `i I l L 1` as
  `l`, `0 O o` as `o`, joiners removed. The skeleton is stored in `characters.name_key`
  (migration 0007, which keys the names made before it the same way and keeps both owners
  of two that are alike; they are not judged by the new rules). A name that is refused is
  refused with the rule it broke, in words (`Invalid`). A password is 8 characters or
  more and 256 bytes at most.

### 3.9 Possessions (ITEMS.md)

- **Twelve places** (EQUIPMENT.md 5; `HUB_VERSION` 15, `PLAYER_VERSION` 11, protocol
  v20, migration 0015, 2026-10-13): `worn.slot` takes the twelve names (`PLACE_NAMES`),
  `GearReading.templates` and `CharacterSummary.worn` are twelve wide (`PLACES`), the
  codes `PLACE_HEAD` to `PLACE_RING2` name the new places on the wire (`place_code`,
  `place_index`), and the reading counts each place for its share (`Place::share`). A
  ring goes onto the free finger first, as a one-hander into the free hand. A trinket is
  crafted round one catalyst and no core (`check_parts`).

- **Six places** (EQUIPMENT.md 10.8; `HUB_VERSION` 16, `PLAYER_VERSION` 12, 2026-10-14):
  a reading's `templates` and `CharacterSummary.worn` are six (weapon, off, armour,
  head, legs, accessory; `PLACE_ACCESSORY` 6), the twelve of the evening before gone with
  their places; `wear` puts a trinket onto the accessory's place where it takes what was
  there (no second finger); migration 0016 takes off what was worn on the places that
  went and makes a worn ring or cape the accessory.

- **The ladder** (SKILLS.md 5; `HUB_VERSION` 24, protocol v36, migration 0021,
  2026-10-22): `GearReading.locked` holds the kit's cells whose trial is not passed
  (`LADDER`: `yard` opens the second move, `gate` the trick, `hall` the spell). A pass of a
  ladder trial tells the character's zone, which rearms the body. Migration 0021 gives every
  character made before it the three passes. **Since 2026-12-24** (no version moved) the
  constant is gone: the hub reads the journey's stages from the pack (`gm_hub::ladder`,
  `Economy::with_ladder`): `locked` holds the cells some stage opens (`second`, `spell`)
  whose stage has not passed, or which wait for a fought stage before it; the body skill is
  never locked. `HubRequest::Trial` records the pass and, at the first pass of a stage's
  trial, pays the stage's reward in the same transaction (`Economy::pass_trial`: coin out of
  the source under the reason `journey`, once an account (`journey_paid`), the stage's
  place on the journey as the reference; the `kit` stack filled up to the reward's
  `kits`; the stack of the firearm in hand filled to its cap; a stack that would need a slot
  the inventory lacks is not paid). No pass wakes the Essence since 2026-12-24: the rite
  does (below). The reward is
  paid only by the statement that inserted the row: a second report of the same pass pays
  nothing and keeps the faster time.
- **A pass answered** (`HUB_VERSION` 28, 2026-12-24; review finding J-03). `Trial` is
  answered `Passed(TrialPass { first, paid, coin_went_to, gear })`: whether this report wrote
  the row, what it paid, the name of the account's other character that had the stage's coin when
  this one is paid none for that (`coin_went_to`, `HUB_VERSION` 30, ECONOMY.md 9.2), and,
  for a stage's trial of a character still playing in the reporting
  zone, the reading after it (the zone takes it from the answer, so its player is told
  the verdict before what it opened; no separate notice is sent then). A second report
  names it too. A character that
  has gone on to another zone has that zone told instead. The hub takes a `Trial` from
  the zone the character plays in **or was in last** (its place belongs to it, or it is in
  transit out of it): a pass in the moment of a leaving save or a handoff is a pass; any
  other zone is `Unauthorized`. Passes are taken in their order (below). A zone repeats
  the report until it is answered (`HubLink::trial`, as `grant_kill`); `Busy` is repeated,
  and since v29 `Internal` too (the write is idempotent, and one error of the database is no
  reason to lose a pass); any other refusal is final.
- **A pass answered twice** (`HUB_VERSION` 29, 2026-12-24; review finding S-07). What a pass
  paid its character is on its own row, written in its transaction (`trials.paid`,
  migration 0028: `{"coin": 2, "kits": 3, "ammo": true}`, what really went into the bag;
  null where no stage's pay was reckoned). A report of a pass that is on the books is
  answered `first: false` with **what the first pass paid** and `age_ms`, how long ago that
  was. The zone compares: a pass younger than its own reporting is the one it reports, whose
  first answer was lost, and its card says the first pass and its pay; an older one was
  another fight's, and the card says not the first, nothing paid. Rejected: a number of the
  report's own, kept with the row as a kill's is (a column more for what the two clocks say
  already: the row's age is the database's, the reporting's length the zone's, and neither
  is compared with the other's time of day).

- **A face for the tavern** (PARTY.md 7; `PLAYER_VERSION` 18, 2026-12-24): `TavernRow` and
  `HireRow` carry `body` and `frame` of the build listed, which the client finds the portrait
  by. Nothing between hub and zone changed.
- **A pass before its turn** (`HUB_VERSION` 31, 2026-12-24; START.md 5, "In order").
  `Passed(TrialPass { waits_for: Some(trial), .. })`: a fought stage before this trial's own is
  not passed, `trial` is the first of them, and nothing was written (no row, no pay, no waking;
  logged as `out_of_turn` in `zones_log`); `gear` is the reading as the books have it, since a zone
  that let the character get there had his journey wrong. It is an answer and not a refusal, so that a zone does
  not repeat it and can say why. Asked first in `Economy::pass_trial`, of every character, a
  marked bot's too (`play.sh` writes the whole journey for the stack's); not of a pass the
  character has, and not of one the rite has bound. Rejected: `HubError::Invalid` with a
  sentence (the words are the zone's to say, and to a client a fact).

- **The keeper's look** (LOOK.md 6.1; `HUB_VERSION` 26, protocol v39, 2026-12-23):
  `StallSummary` carries the keeper's `body` and `worn`, the templates by place, read with
  the stall, so that a zone shows who minds it and with what. Read when the stall opens
  and when the zone loads its market, not again while it stands.
- **The journey** (START.md 5; `HUB_VERSION` 25, `PLAYER_VERSION` 17, protocol v38,
  migration 0022, 2026-12-23). Decided by the director that day: **a character is bound
  when it has the trial `rite`, and nothing else says so** (no flag: the arena's
  `--requires rite`, the bots' passes and the characters of before need no second truth).
  The Warden's fall is its own trial, `warden`; `rite` and `arrival` are acts, trials no
  encounter's clearing passes: a zone that reports `rite` is refused
  (`the rite is performed at an altar, not reported`).
  - `Journey { passed, bound }` (every trial the character passed, by key) rides in
    `GearReading.journey`, read in the reading's transaction, and in
    `CharacterSummary.journey`. A pass of any stage's trial tells the character's zone a
    new reading, as a ladder step's did.
  - **`SetBuild { character, build }`** (built 2026-12-23, MATRIX.md 25;
    `gm-hub/src/hub/build.rs`), from the zone a character plays in (any other is
    `Unauthorized`): a bound character is refused (`HubError::Bound`); the build must name
    the character's own body (`a body is for keeps: ...`) and slot nothing by hand
    (`nothing is bought: ...`); of the rest the hub takes the mode, the attributes and the
    aspects and makes the build of that body (`Build::of_body`), validates it and stores it
    in one statement that a rite performed meanwhile wins (`Db::set_build_unbound`).
    Answered `Gear`: the reading after the change. Logged as `build` in `zones_log`.
    Since 2026-12-24 (MATRIX.md 25.1): once the build is written the answer is that it
    was, so a reading that fails after the write is never an error; and the build the
    character has already is answered and written nowhere.
  - **The build's number and the hands** (`HUB_VERSION` 27, migration 0024, 2026-12-24,
    MATRIX.md 25.2; `gm-hub/src/hands.rs`): `characters.build_seq` is raised by every
    write of the build (a trigger), told in `Claimed.build_seq` and in every
    `GearReading.build_seq`. `SetBuild` is one transaction under the character's row (the
    build, its number, the hands that follow the style through `hands_kept`, the
    starter's first grant) and is answered **`Build { seq, build, reading }`**: the build
    as the hub made and saved it, its number, and the reading after (none when it could
    not be read: saved all the same; `Gear` until v26, `Econ(Done)` for a day).
    `HubError::Full`: the first switch's musket and shot have no room, and nothing was
    changed. **`Build { character }`**, from the zone the character plays in, is answered
    the same way with the build as it is: a zone asks when a reading names a newer number
    than its body wears.
  - **The bandages of the dungeon's door** (START.md 5; `HUB_VERSION` 34, 2026-12-25,
    migration 0029: `holders.bandages_used`). **`ZoneEconOp::Risen { character }`**, from the
    zone the character plays in (any other is `Unauthorized`) when it has got up at the door
    it came in by, answered `Gear` with the reading after. An unbound character's bandages are
    filled up to what a character starts with (`journey.toml` `[start]` `kits`), by no more than
    it has used and not been given again: `consume` counts them on the inventory's own row,
    the door and the Hall's refill take them down. What it gave away or sold is not made
    good, nothing is given twice, no coin moves, and a bound character is given none
    (`gm-hub/tests/given_once.rs`,
    `the_dungeon_s_door_gives_back_the_bandages_that_were_used`). Rejected: "always three at
    the door" (three bandages a death, for the trade window: ten silver each at a stall).
  - **The rite as an act** (START.md 3.2; `HUB_VERSION` 32, 2026-12-24, no migration;
    `gm-hub/src/rite.rs`, `hub/rite.rs`). Two requests of the zone a character plays in
    (any other is `Unauthorized`), which has seen it at an altar, alive and out of a fight:
    - **`ZoneEconOp::RiteView { character }`**, answered **`EconReply::Rite { card,
      build_seq }`**: the card (`RiteCard`: `ready`, every stage the pack lists before
      the rite's is passed; `bound`; `build`, the row's; `forms`, the weapons in the
      character's own inventory that are offered in no open trade, whose model has a
      form and which the build's control style can hold (`economy::fits`), the one in hand first, none when an Essence is awake; `others`, since
      `HUB_VERSION` 33 (2026-12-25): each form that is not in `forms` with the first weapon of
      the content that has it and which that style can hold (`others_of`); `in_hand_takes_none`;
      `essence`) and the number of the build it shows (`characters.build_seq`, read with
      the build in one statement). It writes nothing.
    - **`ZoneEconOp::Bind { character, item, build_seq }`**, answered **`EconReply::Bound
      { form, reading }`**. One transaction: (1) the character's row, `for no key
      update`, which must say it plays in the asking zone; (2) its inventory's holder
      (the row before the bag, as a change of build takes them; ECONOMY.md 5); (3) its
      trials, read in a statement of their own after the lock; (4) the checks, in this
      order: bound already (then only the one late waking is left: an item given and no
      Essence awake, the item checked as below; anything else is refused as done), the
      row's `build_seq` against the request's, a build with abilities slotted by hand
      (a preset's: what `SetBuild` refuses is not fixed for good either), the first
      stage missing, the item (an
      Essence awake already takes none; else it must lie in the inventory, not be for
      sale at the own stall, not be offered in an open trade, its model must have a
      form and the build's style must hold it); (5) `insert into trials .. 'rite'` with no time, the zone that asked as its
      zone, and `essence_form`, `essence_item`. All of it or nothing. `form`: the
      Essence's form after it. The reading is made after the commit, and when it cannot
      be made the answer is `Bound` with none, never an error: the rite is done, and
      the zone asks for a reading (`HubRequest::Build`).
    - **The card and the bind are tied by the build's number**, not by what the row
      holds when the bind arrives: a `SetBuild` that landed between the two (late, or
      from a second ask) raised the number, and the bind is refused in words; the next
      card shows the build that would be fixed. A bind and a `SetBuild` each hold the
      character's row, so one waits for the other; `Economy::change_build` asks whether
      the character is bound in a statement of its own after its lock (found here:
      asked inside the locking statement, it was answered as of before the wait, and a
      change that had waited for the rite changed a bound build). Rejected: comparing
      the build itself (the same guarantee in more bytes, resting on a build's equality
      through two encodings); a build carried by the client's `Bind` (a wire change for
      what the zone already holds).
    - Refusals are sentences of the words table (`said.rite_*`, `gm-hub/src/words.rs`
      `rite`), carried as `HubError::Invalid`: a stage missing (named; the Warden has
      its own sentence), the build changed, a build with abilities, done already, an
      Essence awake already, the weapon not carried, for sale, offered, of no form, not one
      its style holds.
    - Logged in `zones_log`: `rite` (`<character> build <number>`) at the bind, and
      `essence` (`<character> <form>`) when one woke.
    - A zone asks a bind once (`HubLink::bind`): a second one is answered "done", not
      with what the first did. A zone that never read the answer learns it from the
      card (`bound`), and then asks for a reading.
  - **The Warden's fall binds nobody** (2026-12-24, migration 0023; no version moved). A
    pass of `warden` writes `warden` and nothing else; bound is a `rite` row, and only
    the rite as an act writes one (the bind, above; an operator's `play.sh rite` and the
    stack's bots aside). Until the bind was built (some hours of 2026-12-24) two things
    of the rite still happened at the Warden: the Essence woke in the weapon in hand,
    and the arena opened, its zone asking for `warden` or `rite` (a zone's gate takes
    any one of its trials, and a refusal names them joined by "or"). The bind took both
    away: the arena asks for `rite` alone (`--requires rite` in play.sh), and a
    character whose Essence woke in those hours keeps it (SKILLS.md 4). Rejected: what
    stood here from 2026-12-23 to the 24th, "the Warden's fall is still the rite" (the hub wrote `rite` beside `warden`):
    every human on the Warden's ledger was bound for good, unasked, before any client
    offered a change of build, which broke the promise the unbound state exists for
    (try, then commit). Nobody but the stacks' bots held such a row when it was shut
    (both live databases asked, 2026-12-24 02:10).
  - Migration 0023: a `rite` the interim rule wrote (it stands in the same zone as a
    `warden` that a zone reported) is deleted, so its character is unbound again; the
    rite of before 0022 (its `warden` has the zone `journey`) and an operator's (zone
    `play.sh`) stay. `trials.secs` may be null: the rows migrations 0021 and 0022 gave
    said 0 seconds, which `least` kept for ever; they have no time now, a real one is
    recorded at the next pass, and `Trials` answers 0 for none.
  - Migration 0022: whoever passed the rite of before gains `warden`, `antechamber` and
    `arrival`; whoever has played gains `arrival`; `characters.starter_at` and
    `starter_fps` (the starter kit: when it was given, and whether the FPS firearm came
    with it), a bound character marked as served.
  - `gm-hub/src/words.rs` holds every sentence of these requests.
  - **`NameFree { session, name }`** (in the players' messages too, for the creation
    screen's name step, before `CreateCharacter`): answered `Name(NameAnswer)`: `Free`,
    `Taken` (a character has the name or one of its skeleton, 3.8) or
    `Invalid(NameFault)`, the rule broken as a fact (`TooShort`, `TooLong`,
    `FirstLetter`, `Characters`, `DoubleJoiner`, `EndsWithJoiner`, `Reserved`;
    `gm_hub_proto::names::check_name`; the hub's and the client's `words.rs` say each from
    `ui.name_error.*`). An
    account asks about one name a second, eight at once (`NAMES_PER_SEC`, `NAMES_BURST`),
    and is answered `Busy` past that: the request lists nobody's names.

- **The Essence** (SKILLS.md 4; `HUB_VERSION` 23, protocol v35, migration 0020,
  2026-10-22): `characters.essence_form` and `essence_item`. The rite wakes it, in the
  weapon chosen at the altar (since 2026-12-24: "The rite as an act" above; before that
  the first pass of the Warden's trial woke it in the weapon in hand), in the form
  `essence_of` gives that weapon's prop;
  `ZoneEconOp::Infuse` (the smith) moves it into another weapon of its form for the
  content's fee, burned (`ContentPack::essence_fee`, a row of `journey.toml`, 2 silver:
  ECONOMY.md 12.2; until 2026-12-25 `ESSENCE_FEE`, a constant of this protocol, 20). `GearReading.essence` carries the form and whether the
  weapon in hand holds it. An item that leaves the game leaves the Essence sitting nowhere.

- **Bodies** (BODIES.md 3; `HUB_VERSION` 21, `PLAYER_VERSION` 15, protocol v28,
  2026-10-19): `CreateCharacter` and `SetBuild` (the players', gone with `HUB_VERSION` 22) take `BuildChoice::Body` beside the
  preset and the custom build; the hub makes the build of the body (`Build::of_body`)
  and validates it against the floors. A stored build without a `body` reads as before
  (serde's default) and plays as a preset's would; the director's word was that the
  characters from before may go, so no screen asks them for a body. No migration.

- **No armour class** (GEAR.md 12, MATRIX.md 18; `HUB_VERSION` 19, `PLAYER_VERSION` 13,
  protocol v26, 2026-10-17): `Build` has no `armour` (a stored build's is ignored on
  read; serde takes the unknown field), a reading's `Worn` no `class`, a `StallSummary`
  no keeper's `armour`. No migration: nothing in the tables named a class.

- **Whose hands, and both hands** (EQUIPMENT.md 2 and 3; `HUB_VERSION` 14,
  `PLAYER_VERSION` 10, 2026-10-13): `ItemSummary.hands`, the classes whose preset kits
  hold a weapon's model (`Blade, Ironclad`; `no preset's`; empty for what is not a
  weapon), true for everyone and whoever asks, beside `fits` (the asker's own hands);
  `ItemSummary.both_hands` for a `held = "two"` weapon. `wear` puts a second one-hander
  into the empty left hand (EQUIPMENT.md 4.4), takes the left hand's thing off under a
  two-hander and a two-hander off under a left-hand thing (EQUIPMENT.md 3); the
  reading counts the left hand for half and a two-hander for 1.5 (EQUIPMENT.md 5.5).

- **What is worn, on the list** (`PLAYER_VERSION` 9, 2026-10-13): `CharacterSummary.worn:
  [String; 3]`, the keys of the templates worn in the three places (empty for nothing),
  read with the character's row (three scalar subqueries on `worn`), so the selector
  draws a character as its zone does (CLIENT.md 4.2) instead of its preset's props.

- **The off hand** (ITEMS.md 2; `HUB_VERSION` 13, `PLAYER_VERSION` 8, 2026-10-13): a
  third place, `worn.slot = 'off'` (migration 0014), for a shield or a one-handed weapon
  beside another. `ZoneEconOp::WearIn { character, item, place }` puts a thing into a
  named place; `GearReading.templates` is three wide; `ItemSummary` says where a thing is
  worn (`worn_in`) and whether it may go into the off hand (`off`).

- **The item bar** (LOOK.md 3.2, ITEMS.md 4; `HUB_VERSION` 12, `PLAYER_VERSION` 7,
  2026-10-08): a small record a character, `bars (character_id, cell_1..cell_4 text)`,
  one row once the character has arranged it (migration 0013). `EconOp::Bar` reads it
  (the default without a row: the first stack carried that heals, on the first cell);
  `EconOp::SetBar { cells }` writes it, as a session's own request, since it is not part
  of the save a zone makes (HUB.md 3.2 keeps the zone the only writer of the character
  while it plays, and this changes nothing of that): the character's zone is then told
  with the gear, as after a storage move (`tell_zone_of_items`, `HubNotice::Gear`), and
  `GearReading.bar` carries the four cells to it in every reading.

- **What is worn changes through a zone.** `ZoneEconOp::Wear { character, item }` and
  `TakeOff { character, item }` are answered `EconReply::Gear(GearReading { seq, gear,
  templates })` (`templates`: the keys of the templates worn by place, weapon and armour,
  empty for nothing; v1.9, LOOK.md 6.2: keys, not indices, so a hub and a zone on
  different content disagree about nothing but what to draw):
  a reading of what the character's worn items do, made after the change was committed.
  The transaction holds the character's row (shared) against a change of where it is, and
  refuses (`Unauthorized`) a character that does not play in the asking zone: offline, in
  transit, or another zone's. A claim, a handoff and a save take that row whole, so a
  claim either reads the change or comes first. `Claimed.gear` is a reading too, made
  after the character became the claiming zone's. Readings are numbered from one sequence,
  the number drawn before the rows are read: of two readings a zone has for a character,
  the one with the larger number is true (ITEMS.md 3.3). No session request and no notice
  touches what is worn.
- **Buying is a zone's request.** `ZoneEconOp::StallBuy { character, stall, listing, price }`:
  the zone saw the character standing at that stall; the hub checks everything else (the
  character plays in that zone, the stall stands in it, the listing is that stall's, the
  price, not the keeper, coin, room). `EconOp::StallBuy` is gone.
- **Looking, listing, taking back.** `EconOp::StallView { stall }` from anywhere answers
  `Listings { owner, mine, listings }`. `StallList` and the new `StallUnlist { listing }`
  need the keeper to be playing in the stall's zone.
- **An item says itself.** `ItemSummary` carries `place` (0 none, 1 weapon, 2 armour), `edge`
  (per mille per damage type), `worn`, and the words `what` and `does`, composed by
  `gm-content` from the hub's item content: a client shows them and works nothing out.
- **The players' economy.** `PlayerEcon`: `Inventory`, `Storage`, `StorageDeposit`,
  `StorageWithdraw`, `StallView`, `StallList`, `StallUnlist`; `PlayerEconReply`: `Done`,
  `Id`, `Holder`, `Listings`. The same requests as their `EconOp`s; an answer none of them
  has is the hub's mistake.
- **A craft** names at most six parts (an item has no more places); more is refused before
  the hub looks at any of them.
- **A limit.** A session is all it takes to ask the economy something, every answer is a
  transaction, and some read a row per item: one **account** (whatever its sessions and
  connections) may make five `Econ` requests a second with twenty in hand
  (`--econ-per-second`); past that the answer is `Busy`, before the database is asked
  anything. A zone's own requests are not counted: a zone gates its players itself
  (PROTOCOL.md 8).
- **An operator's hand** (`gm-hub --database-url URL ...`, then exit; the hub may be
  running): `--grant-coin CHARACTER SILVER`, `--grant-item CHARACTER TEMPLATE
  MATERIAL,...` (ledger reason `grant`), `--place CHARACTER ZONE X,Y,Z YAW` (an offline
  character's saved position), `--audit` (the books in one line; exit status 1 when they
  are not sound).

### 3.10 People together (PARTY.md)

- **A party is the hub's**: `parties`, `party_members`, `party_invites` (PARTY.md 3.1). A
  zone asks for a character that plays in it (`ZoneParty`; `Unauthorized` otherwise, as a
  zone's economy requests are) and is answered `Party(PartyReply)` or `Err(Invalid(words))`
  with the words the player is to read.
- **One writer at a time.** Every change of any party is made by one writer: a lock in the
  process and an advisory lock in the transaction (a second hub on one database, a tool).
  Parties change at the pace people click; nothing in the path of a tick waits for this.
- **Numbered.** Every change draws a number from the sequence `party_seq` inside its
  transaction and stamps it on the party's row and on the row of each character that
  joined or left by it (`characters.party_seq`); the news of it carries that number
  (`PartyNews { seq, party, left }`), and so does a reading (`PartyReading { seq, party }`:
  `Claimed.party`, and the answer to `Read`). Of two things a zone holds about a
  character, the one with the larger number is true, whatever order they arrived in.
- **Told without waiting.** After the commit the hub looks up where each concerned
  character plays and opens a notice to each of those zones, the asking one among them (an
  answer and a notice are then the same news, and a zone applies it once). Nothing waits
  for a zone to read: each notice is sent by a task of its own, with five seconds of
  patience.
- **The repair.** A notice can be lost (a zone stalled past the patience; a character
  claimed between the commit and the look-up). A `Save` that does not leave is answered
  `Saved { party }`, the number of the character's last change; a zone that holds a
  smaller one asks `Read`. A character is saved every thirty seconds: that is how long a
  zone can be wrong.
- **The sweep** (every ten seconds; a task of the hub's): invitations older than a minute
  go; a party whose leader is offline is led by its longest-standing member in the game
  (any change of a party does the same when its leader is offline); a member offline for
  longer than `--party-away SECS` (120, from `characters.offline_since`, which a trigger
  sets when a character goes offline) is taken out, with the party's rows locked in
  ascending order; a party of one is no party.
- **Lines.** `Say { from, to: Party | Whisper(name), text }`: the hub looks up who hears
  (the party's members; the one character of that name, as names are compared, 3.8) and
  sends `Heard` to the zone each plays in, or to both zones of one on its way. The hub
  keeps no line. The zone has checked the text and the sender's limit (PARTY.md 5).
- **A trade is opened by the zone both play in**: `ZoneEconOp::TradeOpen { a, b }`, refused
  for anybody who does not play there; `EconOp::TradeOpen` is gone. A character has one
  open trade: opening another cancels it. `TradeView` says whether both still play in one
  zone, and how long until an accept is taken; an accept that finds them apart cancels the
  trade. A trade also ends at a claim of either character, and after ten idle minutes (the
  minute's sweep).
- **A hire names its price and buys what was listed**: `EconOp::Hire { avatar, price }` is
  refused when the listing shows another price now (`the price changed: look again`);
  a listing keeps the build the character had when it was listed (`hire_listings.build`),
  the tavern shows that, and the hire keeps it (`hires.build`). A listing whose build the
  content no longer has is neither shown nor sold (`that character is not for hire now:
  its owner must list it again`). `HireListed` answers what one's own listing is;
  `HireUnlist` withdraws it. `TavernEntry` and `HiredAvatar` say `what` and `role` in
  words, of a build that validates.
- **The players' messages are v3**: `PlayerEcon` gains the trade's requests (`TradeView`,
  `TradeOffer`, `TradeRetract`, `TradeCoin`, `TradeAccept`, `TradeCancel`) and the
  tavern's (`Tavern`, `Hires`, `HireListed`, `Hire`, `Dismiss`, `HireList`, `HireUnlist`);
  `PlayerEconReply` gains `TradeView`, `Trade`, `Tavern` and `Hires`.

### 3.11 A zone on land (2026-12-25, package WS2; docs/WORLD.md 5)

The country runs in one zone process (WORLD.md 5), and the hub knows it as one zone. No message
changed, no column was added and no version moved.

- **Registered as any zone.** A zone on land (`gm-server --land DIR`) says `ZoneHello` with the
  land's directory's name as its `map` and the land's hash (its manifest's, WORLD.md 14) as its
  `map_hash`. Its id is the stack's: `country` in `scripts/dev/land-stack.sh`. The zone's
  `Welcome` carries the same name and hash, and `ListZones` the name (`ZoneSummary.map`): a
  client finds the land by them, as it finds a map.
- **Exactly one place** (1.4) holds as on a map. While the character plays there,
  `location_zone` names the zone on land; every save (30 s, the leave, a handoff, the zone's
  stop) writes `pos_zone` as that zone and `position` and `yaw` in the land's one frame
  (WORLD.md 3). A zone places a body at the position only when it is its own (3.2); since
  2026-12-27 a claim names the zone of another's position, where the body comes from. The hub keeps no place on
  land of its own: which spot a returning body stands on is the zone's to say, from the record
  (WORLD.md 5: where it left when a body can stand there now, else the rest place nearest to it).
- **The first arrival.** `Enter` with no zone named takes the hub's `--start-zone` for a
  character that has been nowhere (3.8). The land's stack names its zone there, so that a new
  character arrives on the land, at its `first` spawns.
- Rejected (the architect's, 2026-12-25): a place on land saved by the zone and not by the hub;
  an arrival point the client chooses; a second zone process for the City.
- **The Town's places at the switch-over** (2026-12-27, package K19; review RV8, finding 1). The
  land is served under the Town's id `town` (D8), so a place saved there before the switch is
  the Town map's (within some 2,000 units of 0,0), and on the land those coordinates lie in the
  City's zone, kilometres from where their owners stood. An operator's command, run once by the
  switch's package with the stack stopped, clears them: `gm-hub --database-url URL
  --retire-places town`. Every character whose place is in `town` has none after it and enters
  where one that has been nowhere does (the start zone, the land's `first` spawns, WORLD.md 16);
  its journey, bag, coin and bind are untouched (one `update` of the place's columns). It is told
  apart from a land's place by the time it was saved: the first run writes the mark
  `places_retired:town` (table `hub_marks`, migration 0031) in the same transaction, and a run
  after it clears nothing, so a place the land saved under `town` since is kept. It refuses,
  writing nothing, while a character plays in the zone or is on its way in. A command and not a
  migration: the hub runs its migrations at every start, and this one would clear the Town's
  places of a play stack that still plays the Town, the moment the code reaches `main`. Proof:
  `gm-hub --test retire_places` (a newcomer mid-journey in the Yard, one bound at the tavern and
  one playing are cleared; one in the Dungeon and one on another land kept; the rest of every row
  equal; refused while one plays; the second run clears nothing) and `gm-server --test land_stack`
  (on a land, a map's place under the land's id is stood on; retired, the body arrives at the
  first spawns). Rejected: the coordinates' range (the City's Great Square is at the land's 0,0:
  a land place there is a Town place by its numbers); a column saying a place is a land's (every
  save path and the zone's word on the wire, for a question asked once); clearing by the zone at
  an arrival (a zone cannot tell either).

### 3.12 Two places to begin (2026-12-27; the owner's order, board card TB-131)

The owner, 2026-12-27: "an option when entering world, to choose between starting valley and
that testing town which is current". Until the switch-over (WORLD.md 16) retires the Town, one
hub can run both: today's Town as the zone `town`, and the journey's land as a zone of its own
id, `monastery_valley`, whose map's name is still `town` (the name the journey's stages and
trials are read against, by zones and by the hub: 3.5). No message changed and no version moved;
one column was added.

- **Entered by name.** `Enter` has always taken a zone's name, and `ListZones` says each zone's
  id and map. The client asks the list when Play is pressed and, where more than one zone that
  is open to all plays the map of the journey's first stage, asks the player which (CLIENT.md
  4.2); the pick is the name `Enter` carries. With one such zone nothing is asked and `Enter`
  names none, as before. A bot, a command line and an older client name none or one: nothing
  changes for them. A character that has been nowhere and names no zone goes to the hub's
  `--start-zone` (the stack names the valley there).
- **A character's home** (`characters.home_zone`, migration 0032): the last zone it was sent
  into, by `Enter` or by a handoff, that stands behind no door (3.5). Written as the ticket is
  given.
- **Sent home.** The journey's data name `town` where they mean "the place one begins in": the
  Dungeon takes its people home to `town` (`raid.toml`), a door leads to `town`. A handoff to a
  zone `to`, asked by a zone that plays another map, is given a ticket for the traveller's home
  instead when the home is another zone that is up and plays the same map as `to`. So one who
  came down from the valley comes up in the valley, and one from the Town in the Town: from
  another map either of the two names leads home (the hub cannot tell a door from a row of the
  Travel card: a handoff carries a name). Between two zones of one map the name asked for
  stands (the Travel card from the valley to the Town is a choice), and that zone is home from
  then on; so is the place picked at the next Play.
- **`Enter` with no zone named** tries the character's home after the zone it was last in and
  before the start zone (3.8).
- With one zone a map (every stack but this one) `homeward` answers the zone asked for, and the
  home is written and never read.
- The stack: `scripts/dev/land-stack.sh start --beside-town` (BUILDING.md, "The play stack on
  land"). Tests: `gm-hub --test journey of_two_zones_that_play_one_map_a_traveller_is_sent_home`;
  the client's `front::tests::begin`.
- Rejected: two stacks with a login each (two accounts and two characters for one player); the
  switch-over itself (it retires the Town: this is the way to have both until then); the zone
  of the land under the id `town` and the Town under another (the same question the other way
  round); a door's target translated by the client (the Dungeon takes bodies home itself, by
  the zone's word); the journey's `town` renamed in the content (every stage, trial, raid and
  word of it, for a state of things that ends with the switch-over); a new refusal of `Enter`
  that lists the places (a new variant on the wire, and every bot that names no zone would have
  to answer it); the home kept in the hub's memory (lost at a restart, with people in the
  Dungeon).

## 4. Database (PLAN.md 11.4)

```
accounts   (id bigserial, email text unique, password_hash text, created timestamptz,
            trust_tier smallint default 0, upload_privileges bool default false)
characters (id bigserial, account_id → accounts, name text unique, build jsonb, location jsonb,
            viewport smallint, play_seconds int, created, updated)
zones_log  (id bigserial, zone text, event text, at timestamptz)        -- registry events, ops
bars       (character_id → characters, cell_1..cell_4 text)            -- the item bar (3.9), 0013
hands_kept (character_id → characters, class 'gun'|'other', slot 'weapon'|'off',
            item_id → items)                                            -- MATRIX.md 25.2, 0024
```

`characters.build_seq` (0024) counts the writes of `build`: the trigger `build_counted`
raises it whenever an update changes the build, whoever wrote.

`location` is typed, not free JSON, because "exactly one place" is an invariant the database
must hold: columns `location_kind` (`offline` | `zone` | `transit`), `location_zone` (the zone,
or the transit origin), `transit_to`, `transit_since`, `position` (three reals), `yaw`, with a
check constraint that the zone columns are null exactly when offline. Builds are stored as JSON
for inspection; the hub validates them against the content pack it loads at start (the hub and
every zone of a deployment load the same `assets/content`, and the hub refuses a zone whose
`map_hash`/content differ from what it knows for that zone id). Items, stalls, escrow and the
ledger arrive in Phase 5 as separate tables (ECONOMY.md); Phase 6 adds `models`,
`model_holders`, `model_events`, `characters.model` and three account columns (MODELS.md 6.1),
and `characters.pos_zone` (section 3.2); Phase 7 adds `hires.ended`, `trials (character_id,
trial, zone, secs, passed_at)` and `kills (zone, ref)` (migration 0005); Phase 10 adds
`characters.name_key`, unique (migration 0007, section 3.8) and an index for a zone's
room count (0008); Phase 11 adds `worn (character_id, slot, item_id)`, the trigger that
keeps a worn item with its wearer and the sequence its readings are numbered from (0009,
ITEMS.md 2 and 3.3); Phase 12 adds `parties`, `party_members`, `party_invites`,
`characters.party_seq`, `characters.offline_since` with its trigger, the sequence
`party_seq`, `hires.build`, `hire_listings.build` and partial indexes on open trades
(0010, PARTY.md 3.1). Migrations are embedded in the binary and run at
start in order; the hub refuses to start on an unknown newer schema.

Passwords: argon2id with the crate defaults (19 MiB, 2 iterations, parallelism 1), one hash per
account, never logged.

**An account name is a name** (2026-12-23; `names::check_account`, asked by the hub at a
`Register` and by the client before it sends one). 3 to 32 characters: the letters a to z, the
digits, `.`, `_` and `-`. A name with an `@` is held to the rule of before instead (254 bytes at
most, no spaces, no control characters), so every address that could be registered still can be,
and no row was rewritten. The column and the messages keep the name `email`: the wire did not
change.

- **Case.** A name is kept and looked up trimmed and in small letters, as addresses always
  were: `Pezo` and `pezo` are one account, by the unique index on the stored text.
- **Refusals** are `Invalid` with a sentence of the words table (`said.account_short`, `_long`,
  `_space`, `_character`, which names the character), and `Taken`. An account name is not a
  secret here: `Register` says that one is taken.
- **A login is held to no rule but the lookup.** A name nobody has, one that could not be
  registered included, and a wrong password are one answer, `Credentials`, and cost one
  password hash (3.8). Until now a login with a malformed address was refused before the hash.
- **Rejected:** a real address, confirmed by mail (nothing is mailed, and there is no
  recovery to use it for); spaces (two names would differ by what nobody sees); letters beyond
  a to z in a plain name (look-alikes, and a keyboard without them locks its owner out);
  cutting names with an `@` to 32 characters (the capture harness makes some of 34).

## 5. Budgets and acceptance (PLAN.md 11.8 Phase 4)

- **200-bot swarm** (`scripts/check-swarm.sh`, real UDP on loopback, one zone on the arena, 200
  duelist bots for 20 s, everyone in one hall so nothing is culled, the worst case): server tick
  mean under `[server].max_tick_mean_us` and p99 under `max_tick_p99_us` from `budgets.toml`,
  server RSS under `max_rss_bytes`, per-player bytes under the Phase 2 budget. Numbers are set
  from the first measurement with margin, like the netcode gate. The gate runs on the reference
  machine and the self-hosted runner; CI runs a 32-bot smoke with the same assertions.
- **Round trip** (`crates/gm-hub/tests/handoff.rs`, loopback: one hub on a test database, two
  zones): register → login → create character → enter zone A → travel to zone B → logout, with
  the character's location checked in the database at every step; the whole trip under
  `[hub].round_trip_ms`. The test is event-driven (it waits for `Travel`, `Welcome`, `Claimed`),
  never sleeps. It needs `GM_TEST_DATABASE_URL`; without it the test is skipped with a message
  (CI provides a Postgres service).
- Every zone state change is a transaction: a `Claim` for a character already in a zone fails,
  and a `Save` from the wrong zone fails.

## 6. Deliberately absent

No HTTP API: the tools speak the same protocol (`gm-tools model`, `gm-tools mod`,
`gm-tools hub`; the first moderator is made with `gm-hub --grant-moderator EMAIL`). No OAuth, no email
verification, no password reset (Phase ∞, with the website). No zone-to-zone direct links: every
move goes through the hub. No sharding of the hub.

## 7. Open

Whether zone secrets become per-zone certificates signed by the hub. (Resolved in Phase 6: the
asset ingestion API lives on the same endpoint, bytes raw on the request's own stream.)

## 8. Implementation notes (Phase 4)

`gm-hub-proto` (GPL, what clients link): `protocol` (the messages), `token` (ed25519 issue and
verify with a nonce memory), `client` (the connection zones, bots and the client use). `gm-hub`
(AGPL): `db` (sqlx, embedded migrations, every move one transaction) and `hub` (the process).
`CreateCharacter` and `SetBuild` (the players', gone with `HUB_VERSION` 22) take a preset name or a
full build, so clients carry no content parser. `gm-server` gains `hub_link` and the zone loop
does saves every 30 s (staggered), ghosts, travel and notices; `--hub` makes tokens mandatory.
`gm-bot --hub ...` and `gm-client --hub ...` log in, enter, travel and log out through the hub;
the client reloads the map of a zone it travels to from `--maps-dir`.

Three things the implementation settled that the draft left implicit:
- A ghost's `Bye` keeps its body and the hub's transit; the origin zone drops the ghost on
  `HubNotice::Claimed`, or after 10 s: back to play if the client is still connected, otherwise
  the body leaves and the character goes offline (the origin may save a transit it started).
- A zone that disconnects from the hub takes its characters offline at the hub; the players
  keep playing but their next saves are refused until they re-enter. A zone restart does the
  same (`ZoneHello` orphans). This is the conservative choice; a network blip costs a re-login.
- The hub verifies tokens too (its own key, its own nonce memory per zone), so a compromised
  zone cannot claim with a token it did not receive from a client.

Measured 2026-10-01 (loopback, reference machine): the hub's share of login → enter → travel →
logout is **24 + 110 + 82 + 2 ms**; a character is claimed in the first zone 55 ms after the
flow starts and in the second zone 160 ms after the travel request; argon2id costs ~60 ms per
hash. The 200-bot swarm gate (`scripts/check-swarm.sh`) measured **6.6 ms mean / 9.1 ms p99**
per tick with 200 duelists in the arena hall, 272 MB server RSS, 20 KB/s down per player; the
snapshot pass runs on a `rayon` pool, the simulation step is single-threaded (3 ms of the 6.6).

**Phase 6** added `gm-hub::models` (the store, quotas, moderation; MODELS.md 6 and 10) and the
ingestion worker, a child process with resource limits (the hub's own executable then; since
2026-10-15 `gm-ingest-worker`, a binary of gm-ingest beside the hub, so the hub links no parser
of uploads: gltf, image and the BC1 encoder are the worker's alone). Measured 2026-10-01: 100 uploads of 1.17 MB each through the worker,
verification, approval and `SetModel` take 37 to 50 s on loopback (0.4 to 0.5 s per avatar);
the two model tests against Postgres with the real worker take 3 to 5 s.

**2026-10-15, the handler's shape.** `crates/gm-hub/src/hub.rs` became the directory `hub/`:
`handle` (hub/mod.rs) is a dispatcher, and every `HubRequest` is an async function of its
family, each taking only the connection context it uses: `accounts` (register, login,
logout), `characters` (the list, a new one, its build, the content, the zones, entering
one, the trials), `zones` (the hello as a `Hello` value, the heartbeat, a claim, a release,
a save, a handoff, a trial, aim, a report), `market` (a session's and a zone's economy,
the parties), `avatars` (models) and `moderation` (every `ModOp`; the ban a function of its
own). The answers and the order of the database's and the zones' calls are as they were;
the 764-line match is gone (CONTRIBUTING.md: clippy's lengths are the ceiling).

## 9. Design review log

**2026-10-01, v1 draft reviewed by Gemini 3.1 Pro** (independent review before implementation;
verdicts are ours):
- Accepted: the 4-stream transport limit would deadlock a zone saving several characters (hub
  connections allow 1,024); argon2 on the executor would starve the heartbeats (blocking pool
  plus a semaphore); a late `Save` from the origin zone could overwrite a handoff, and a rogue
  zone could write any character (saves are scoped to the character's current zone); a zone
  crash mid-transit wedged the character (transits older than 15 s are abandoned); `Logout`
  left the player in the zone (`HubNotice::Kick`); an ephemeral signing key broke tickets across
  a hub restart (persisted key); clock skew (5 s tolerance, NTP required); unbounded characters
  per account (10) and names (PROTOCOL.md 8 rule); `Hello.name` could be spoofed when a token
  names the character (ignored); the round-trip test must be event-driven.
- Accepted with a different reading: "200 bots in one hall exceed the budget" is the worst case
  the gate is for; measured before this document was written, 200 duelists in the arena cost
  18 KB/s per player on the server side with 29 KB/s peaks per bot, under the 30 KB/s budget.
  The far band stays at 1/6 rate; if a real map ever breaks the budget the lever is the band
  rates, not the test.
- Correct as drafted: nonce memory, single-transaction claims, the 10 s ghost, message sizes,
  30 s crash loss, keep-alives.

**2026-10-01, implementation reviewed by Gemini 3.1 Pro** (after the round trip passed):
- Accepted, all six: a periodic `Save` sent just before a `Handoff` could arrive after it on
  another stream and revert the transit (only transits older than 5 s can be reverted by a
  save); `Logout` took the character offline before the zone's final save, losing up to 30 s
  (the kick now lets the zone save and offline it; only transits go offline at the hub); the
  10-character cap raced without a lock on the account row; the rate limiter swept its map on
  every attempt under the global lock (now once a minute); every character joined at once saved
  at once (saves are staggered by entity id); heartbeats were recorded but never read (zones
  silent for 15 s get no tickets and are not listed).
