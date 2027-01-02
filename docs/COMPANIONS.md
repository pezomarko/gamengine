# Companions, command, creatures and trials

Status: v1, Phase 7 (implemented and measured, 2026-10-01). The contract for AI-driven bodies (hired companions and creatures),
the command stance and the tactical viewport, encounters, boss loot in the world and role
trials. PLAN.md 3.5, 4.1, 4.3, 5.2, 5.6 and 6 are binding: the tactical view never commands
humans, hired avatars get flat coin and never loot, runs with hired avatars have a loot ceiling,
drops are deterministic, a wiped party gets nothing, there are no trash mobs and no levels.
`gm-ai` (minds, navigation), `gm-core` (the sim, the ledger, trial verdicts) and `gm-server`
(who is driven by what) implement this document; when they disagree, the document wins.
Section 14 holds what was measured; section 16 the proposed numbers the director has not
confirmed and the review log.

## 1. Principles

1. **One kind of body.** A companion and a creature are the same simulated body as a player:
   the same hull, capsule, verbs, costs, cooldowns, damage pipeline, collision and friendly
   fire. What differs is the **driver**: a human's frames come from a client, a mind's frames
   come from `gm-ai`. A mind produces the same `Input` a client sends and nothing else; there
   is no AI-only code path in the simulation (VOCABULARY.md 1).
2. **A mind knows what a client in its place would be shown.** It perceives bodies by line of
   sight within a sight radius, respects Stealth, reads animation states (a windup is visible)
   and never reads another body's inputs, cooldowns or resources. It turns, reacts and aims
   with stated limits (section 2.3): a companion is a competent player, not an aimbot.
3. **Command has a price.** Orders are given from the command stance, in which the body does
   nothing else (PLAN.md 4.1: "body exposed while in the view"). What the stance buys is sight
   through the squad's eyes; what it costs is the commander's own sword arm.
4. **The dead wait.** In an encounter nobody respawns until the encounter ends. A wipe is
   therefore a state, not a feeling, and running back in is not a tactic.
5. **Roles are proven, not picked.** A role trial is an encounter measured through a lens
   (damage dealt, blows taken, healing done, orders given). A character passes by doing the
   job, with any build that can.
6. **Measured.** Minds have a time budget per tick, the nav grid a build-time budget, the
   tutorial a clear-time window; `scripts/check-dungeon.sh` gates them (section 14).

## 2. Bodies and drivers

### 2.1 Three drivers

| Driver | Frames from | Party | Respawn |
|---|---|---|---|
| Human | the client, through the frame ledger (PROTOCOL.md 4) | its own, or the one it joined | timed (3 s), or held by an encounter |
| Companion | a mind, one frame per server tick | its commander's | at its commander's side, 10 s after death; held by an encounter while it runs, then back 3 s after its release |
| Creature | a mind, one frame per server tick | none | by its encounter (section 9) |

A mind-driven body runs **exactly one frame per server tick**: no dejitter reserve, no burst,
no starvation. Its frame clock is its own counter, so cooldowns and scripts elapse as they do
for a human. Its swings are not rewound (`view_tick` = now): it has no latency to compensate.
A human therefore meets a mind's swing where the server has the human *now*, which is kinder
to the target than a human attacker's rewound swing (PROTOCOL.md 7.4); what latency still
costs the target is seeing the windup late, and content answers that with windups: a
creature's own melee and telegraphs take at least 400 ms to land.

*Found 2026-12-25 (YARD-2), and not so in the code:* a mind's swing carries the tick it **began**
as its view tick, and is tested against the bodies there, or at the oldest of the 32 ticks of
history when its wind-up is longer than those (`Zone::resolve_swings`). A body that leaves a
creature's shape in the last half second before the blow lands is hit all the same. The Yard's
teacher is tested at the present since then, as this section says; for every other mind it
waits for the acting director's word, because it changes the dungeon's balance.

### 2.2 What a mind perceives

- **Bodies**: every living body within its sight radius (companions 1,400 u; creatures per
  definition) whose capsule centre has a clear point trace from the mind's eyes, and that is
  not stealthed beyond its Stealth radius (MATRIX.md 8). A body that damaged one of a party is
  that party's foe for 10 s wherever it stands (it was felt, not seen), unless the two parties
  are in one fight in the Dungeon (section 9). The trace is run lazily: candidates are
  ranked by what the mind wants (nearest, most hurt, highest threat) and tested in that order
  until one is seen, so a decision costs a few traces, not one per body in range.
- Per body: position, velocity, facing, animation state, frame, aspects (the armour class until 2026-10-17), the
  status mask, team and party. The health of its own party and of creatures (what the wire
  shows, section 13); of nobody else.
- **Areas**: the circles on the floor, each with its radius, its owner and whether it harms
  (a telegraph is there to be read, and the wire says which kind it is, section 13). A mind
  steps out of a harmful one it stands in, after its reaction time.
- **The map**: collision traces and the nav grid (section 7).
- Its own mover, sheet and health, as a client knows its own.

### 2.3 Limits

| Limit | Value | Why |
|---|---|---|
| Reaction | 200 ms between perceiving a windup or a telegraph and answering it | human reaction; a 150 ms parry window is hard for a mind too |
| Turn rate | 720°/s | no instant snap-aim |
| Aim error | 1.5° standard deviation on every projectile, on top of the weapon's spread | leading a target is the hard part (PLAN.md 4.2) |
| Decision rate | targets re-chosen every 8 ticks, a follower's place too (six companions of a zone a tick, section 14); line of sight to one body looked at every 4; a path planned again when its goal has moved 64 u or the body is stuck; steering every tick | the budget of section 14 |
| Friendly fire | a mind does not release a projectile or a swing while an ally's capsule is in the line or the arc; a companion asks that of the moment the blow lands (2026-12-27, section 9); a sparring partner does not ask it: his blow touches nobody but his pupil, and a dummy beside the pupil held it back for good (2027-01-02, TB-337) | friendly fire is always on; a companion that shoots its tank is worse than none |

The limits are the same for companions and creatures. Content tunes creatures by their stat
block and kit, never by cheating minds.

## 3. Parties, squads and hires

### 3.1 Party

Every body carries a `party` number. A human's party is itself until it joins another
(since Phase 12 the hub's parties of people, PARTY.md: every member's body in a zone
carries one number, and it changes only outside a fight). A companion carries its
commander's party. Creatures carry none
(0). Party is for the loot ledger, squad sight and the health bars a client is sent; **damage
never reads it** (PLAN.md 4.4).

Zones are either **team zones** (the arena: teams 1 and 2, as before) or **wild zones** (the
dungeon): every human and companion is team 1, every creature team 3 (`WILD`). Team is the
colour of the pip above a head and what a mind treats as hostile by default; it is not a rule.
A zone is wild when its map posts creatures (`gm_creature`), or when it is started with
`--wild`. A dungeon is also started with `--arrive-at-entry`: every arrival starts at the
map's spawns, wherever the character logged out (otherwise a player logs out past the gate
and comes back at the boss's feet with a fresh squad; the online gate found exactly that).

### 3.2 Squad

A character commands a **squad** of at most **3** companions; each ability in the build with
a `squad` bonus adds its slots, up to **5** (PLAN.md 4.3: "leadership build commanding 3–5").
v1 content has one: `war_standard` (active, 10 points, +2 slots; its script is a rally: Fortify
15% for 8 s on every body within 256 u, enemies included). A squad is filled in this order:

1. **Hired avatars** (ECONOMY.md 11): the character's active hires, oldest first.
2. **Recruits**: a zone may lend named preset builds (`gm-server --recruits a,b,c`) to fill
   the slots hires left empty. A recruit exists only in that zone, costs nothing and wears the
   frame's mannequin. Only tutorial zones lend recruits: a character with no coin must be able
   to play the tutorial, and a zone without a hub must be able to run it.

Companions appear beside their commander when it enters a zone that allows squads
(`--squads`; the town does not) and leave with it. A commander who logs out, travels or
disconnects takes the squad along: nothing fights on for an absent player.

### 3.3 Hires become companions

- A hired avatar is a **copy** of the listed character (its saved build, its name, its avatar
  model while that is active) driven by a mind. The character itself stays offline; the same
  avatar may serve several hirers at once, each paying (the 30% burn and the 70% to the owner
  are per hire).
- A hire is **active** from `Hire` for 12 h, or until its owner enters a zone with that
  character ("takes it back", no refund, ECONOMY.md 11), or until the hirer dismisses it.
  A character may hold at most its squad capacity in active hires, and at most one copy of
  any one avatar; `Hire` beyond that is refused before any coin moves. A hire made while
  the hirer is in a zone joins the squad at its next entry. A companion that is on the ledger of an engaged encounter
  stays until that encounter ends, whatever the clock or its owner says: a hire never
  vanishes in the middle of a fight (an encounter lasts 15 minutes at most, section 9).
- The hub tells the zone at the claim (`Claimed.squad`: hire id, avatar, name, build, model,
  expiry); the zone spawns the companions. The hub tells the hirer's zone when a hire ends
  early (`HubNotice::HireEnded`); the zone checks expiry itself once a second.
- A companion never receives loot or coin from a zone (section 10). Its owner was paid at the
  hire.

### 3.4 Lent in the valley, on land (2026-12-27, package K15)

The valley's three fights are a commander's with the squad the valley lends (section 11, "The
valley's fights, measured"). On land the recruits are lent **only while the character stands
in Monastery Valley's zone of the land, and let go when it leaves** (the architect's rule (b)
of 2026-12-27). A zone on land lends its `--recruits` only inside the zones of the land named
by `--lend-in` (the journey's stack: `--lend-in monastery_valley`); `--recruits` on land
without it is refused at the start. A map lends as before, everywhere in it.

- **Who** (the architect, 2026-12-27). **A bound character**: the journey's stack starts the
  zone with `--lend-after rite`, and the zone lends to a commander whose journey (the hub's
  reading) has passed every trial `--lend-after` names; one it has no reading of (no hub) is
  lent. The hub's `bound` is the journey's `rite` passed, so the switch asks what the zone
  knows. How many: the Dungeon's rule, kept: the `--recruits` in their order, into the slots a
  commander's hires left empty (3.2: three slots, up to five with a squad bonus; one with three
  hires is lent none). Why bound: the valley's three fights are stages for after the Rite (W6
  4); before it the journey's only fight is the Dungeon, which lends its own squad inside; a
  newcomer's first minutes on the Green (the smith, the market, the road) stay solo, and the
  Green stays free of three more bodies a newcomer, the cost rule (b) was chosen for; and an
  unbound character is at peace, a squad beside it is not what peace shows. Rejected: after the
  Yard (the Dungeon's door read literally, `--lend-after yard`, which the switch still allows:
  four bodies a newcomer on the Green from the second stage on); every commander from the
  Gateway (the Yard's lesson and the practice ground were never played beside a squad).
- **When.** The zone asks at an arrival and then once a second where each commander's body
  stands (`LandWorld`'s zones, the outline that holds the point). Inside a lending zone with no
  recruit in its squad, it is lent: on arrival there (the Gateway, a rest place, back from the
  Dungeon at the quarry's door, a saved place), on getting up at a rest place in the valley,
  and on walking in from Lake Country or Quarry Hills. A body that is down is not asked until
  it is up. A recruit that is down is still lent: nobody is lent twice.
- **When they go.** At the first check that finds the body outside every lending zone
  **farther than 1,024 units (32 m) from its line**: three seconds and more of a run (306 units
  a second), three checks, so a walker along the line, whose step between two checks is at most
  a second's run, never loses and regains its squad unless it walks away; and short enough
  that a squad is not walked into the neighbour's ground. Rejected: no margin (on a road along
  the line three bodies would vanish and appear beside a walker every few seconds); a delay in
  time (re-armed at every crossing; the distance is what a player sees, the line and a few
  strides past it).
- **A fight under way at the line: they finish it.** While the commander or one of its
  companions is on the ledger of an engaged encounter (`Director::engaged`), nothing is let go;
  the first check past the margin after that encounter is cleared or reset lets them go. It is
  3.3's rule for a hire (no companion vanishes in the middle of a fight), and the creatures are
  leashed, so a fight is not carried far. Rejected: at once (a commander a camp chases over the
  line would lose three of its four bodies in the fight, and the ledger its participants).
- **How many at once** (the architect, 2026-12-27, on package K16's measure). A zone lends at
  most `--lend-most N` squads at once (no switch: no bound, as before); the journey's stack
  gives **32**, about 150 bodies with their commanders and the valley's posts. A bound
  character who comes into a lending zone while N are out is lent nothing and told so once in
  the zone's line ("Every recruit here is out with a squad. Yours join you when one comes
  back."); it waits, and when a squad frees (its commander walked out, or left) the first who
  came and still stands in the zone is lent, at the next check. One who walks out while it
  waits leaves the line, and is told again if it comes back to a full valley. Why: the order
  asks that the valley holds with 64 bodies inside its lines, and sixty-four bound commanders
  with their squads, 279 bodies, put the tick's p99 over `max_tick_p99_us` with or without the
  tiles (section 14); sixty-four bound players in the starting valley at once is not the
  valley's case, and a number in the stack moves when a measure says so. Rejected: no bound
  (the tick's line crossed by a crowd of the bound); moving `max_tick_p99_us`.
- **Who holds a squad, and who waits** (2026-12-27, after review RV14's findings 2 to 4).
  **An idle commander lets go.** While somebody on its feet waits in the line, a commander
  whose player has done nothing for three minutes (`--lend-idle SECS` beside `--lend-most`,
  180; the session's clock of play, the last frame that differed from the one before it,
  which the raid's idle rule reads) is let go of its recruits, the longest idle first, one
  for each who waits, and told so ("You stood idle while others waited, so your recruits
  went to them. Play on to get a squad again."); the first who waits is lent them at the
  same check. A fight is finished first, as at the line, and hires stay. He is lent
  nothing more until he plays; then he is asked as one who has just come, so in a full
  valley he joins the line's end. Nobody waiting, nobody is let go. Before, a squad was
  held for as long as its commander's client sent frames, and a client sends one every
  tick, keys or none: thirty-two open windows held all thirty-two squads for ever.
  **No slot, no place in the line.** A commander whose slots are all its hires' is lent
  nothing, so it is not asked, does not wait and is not told (it was put in the line,
  asked first when a squad freed, lent nothing, and told again each time). **A body whose
  client has gone on to another zone** (a ghost, kept up to ten seconds) is passed over
  and leaves the line; if its way does not open it is asked again. Rejected: letting an
  idle commander go with nobody waiting (three bodies vanish beside a player who reads the
  map, for nobody's gain); the kick's clock (it asks for no datagram at all, which only a
  hidden tab gives); a place kept in the line for the idle one (he is not there to take it).
- **What stays.** Hires are never let go by this (`Director::dismiss_recruits` takes the
  recruits alone); on land they come along wherever the zone allows squads, as on a map. A
  session that ends, a travel or a logout takes the whole squad, as before (3.2).
- **Peace.** A companion follows its commander's peace in who hurts whom (docs/WORLD.md 16,
  2026-12-27). A lent squad's commander is bound, so it is at war as he is; an unbound
  character's hires (and a lent squad of a zone told `--lend-after yard`) neither hurt nor are
  hurt by players' bodies or their companions, and creatures fight them as always. In who walks
  through whom it does not: a companion collides with every body but its own commander (review
  RV12, finding 4), so a lent squad stands as four bodies.
- **The cost.** In the valley a bound character is four bodies and three minds; nowhere else on
  land does a character bring lent bodies. At 16 bound players in the valley 64 bodies and 48 minds (16 and
  none outside it), at 64 players 256 and 192; and each commander with a squad holds the tiles
  round it as far as a `MoveTo` reaches (4,096 units: up to four tiles of the land), inside the
  one budget of `MIND_EXPANSIONS` (4,096 nodes a tick) all minds share. Measured with sixteen
  commanders: section 14, "Sixteen lent squads in the valley".
- **Orders on land.** A `MoveTo` is checked and snapped on the land's held tiles (docs/WORLD.md
  7, "Orders on land"), where until now it was asked of the map's grid, empty on land, and
  every one was refused.

## 4. Roles

A companion's role is read from its build, so a hirer sees it in the tavern list and a
commander on the squad panel:

| Role | The build has | What the mind does when left to itself (`Follow`) |
|---|---|---|
| **Heal** | an ability that puts Regen on others | stays behind the party in line of sight, keeps the most hurt ally above 70%, steps out of melee and telegraphs, attacks only when nobody needs it |
| **Tank** | a Block that stops projectiles, or a Colossus in mail or plate | goes first, stands between the threat and the party, faces the threat away from the others, blocks windups, holds ground |
| **Scout** | an Infiltrator frame or a Stealth ability | keeps to the flank, breaks contact when attacked (blink, stealth), pokes at range; the unit to send ahead with `MoveTo` |
| **Dps** | anything else | melee kits attack from outside the target's guard arc and its swing arc; ranged kits keep their distance and a clear line |

The first match from the top decides. Every role uses its whole kit by the shape of each
ability (a burst at the feet when the target is inside it, a cone, since 2026-12-27, when the
target is within four fifths of its length and before the body, with no friend in it, a placed area on the target, a
gap closer to close or to flee, a buff when a fight starts), steps out of hostile areas
before they pulse, and guards when a windup it can see will reach it (after the reaction
time). No role knows a script it was not shown.

What the offline fights taught the minds, and what a commander can count on:

- **The heavy goes in first.** While a heavy ally (a colossus in mail or plate) is on its
  way to a target that nobody of the party is fighting at arm's length yet, the others stop
  where the target cannot see them (how far a creature sees is in the content; 800 u is
  assumed of anybody else) and open only once the heavy is on it, or after 8 s.
- **A shield-bearer swings into openings**: when its target faces away, recovers, casts or
  staggers. With a blow coming it holds its guard while it can pay for it, and steps out
  when it cannot.
- **A healer aims.** It mends the most hurt ally below 80% that it can reach, answers its
  own wounds with a circle at its own feet (a dart cannot hit its shooter), and one whose
  kit cannot hurt at range keeps 380 u behind the fight rather than wading in with a staff.
- **Nobody shoots through a friend**: the line is checked wider with distance and a little
  past the target; a shot already running whose line fills is thrown over everyone's head.
- **A body in the way is walked round.** The nav grid knows walls, not who stands in a
  doorway; a mind passes on the side the other body is not on, or the other when a wall is
  there.

### 4.1 Out of the commander's way (2026-12-24)

Seen on the live stack by whoever tried the dungeon first: the lent tank stood right before the
player and stopped him in the Gate's doorway, and the caster stood at the camera and filled the
picture. So:

- **The commander walks through its own companions, and they through him** (PROTOCOL.md 7.5).
  Strangers do not.
- **With nobody to fight a follower stands at one of these places**, by the way the commander
  faces (`PLACES` in `gm-ai/src/companion.rs`), in units ahead and to the right:

  | Place | Ahead | Right |
  |---|---|---|
  | the first, a tank's if there is one | 60 | -130 |
  | behind, left and right | -80 | -120, 120 |
  | the fourth and the fifth | -150 | -170, 170 |
  | in a passage: along the left wall | -70 | -64 |
  | in a passage: behind the RPG camera | -290, -360 | -50, 50 |

  None is in the commander's own body, between him and a camera (110 and 240 behind him), on
  the way right ahead of him, or close enough to a camera's side to fill the picture
  (`in_the_way`, pinned by a test). The first person sees none of the open's five without
  turning.
- It takes the nearest that is free and that he could walk to in a straight line, and **a place
  in a doorway or a passage only when no other is left**: one with walls on opposite sides less
  than 224 u apart (the dungeon's openings are 160 and 192).
- One that stands well stays: it moves again when it is more than 220 u away, in a doorway or in
  the way. A commander who looks round does not make his squad run round him.
- **At rest nobody shuts a narrow way** (2026-12-24, the evening). A commander who sits in an
  alcove, as at the Antechamber's shrine, leaves his squad no place by him, and each of them
  stayed where it was: in the way in, 96 u wide, so that no other player came to the shrine. With
  no place left, a follower that would stand in a way under 132 u, or before its mouth, goes to
  the nearest spot it can walk to that shuts none (240 u at most), and rests there until he
  moves. The dungeon's other openings are 160 and 192 wide and are as they were. Rejected:
  walking through other people's companions, as one does through one's own: a squad is a body in
  the world to everybody else.
  (Whether a place shuts a way is the dearest thing a follower asks of the map, up to 224 sweeps
  beside a wall. Each keeps the answer a place while the place is on the same spot and the same
  doors and chests stand; section 14.)
- **By a small room, and never through a wall** (2027-01-02, board card TB-342). A room under
  132 u across (the land's porter's lodge is 3.75 m inside, 120 u) is a narrow way by the rule
  above: nobody rests in it, and the squad waits by its door, where he sees it. Two faults of
  the follow are cured. One with no place that passes kept the last one it had wherever it lay:
  in the lodge the tank's place ahead fell beyond the precinct wall, and it walked out round by
  the gate to stand there, 154 u from him through two walls. It keeps that place now only while
  he can see it (a line from his eye to its; in the air or on a ledge as before). And one with
  no place stood still within 220 u of him through a wall: out of his sight, with a way to him
  on the grid, it now comes to within 100 u of him, and at rest the rule above places it (the
  nearest spot that shuts no way, now also within 220 u of him: one still coming along the
  cloister's screens passage took the kitchen off it, 12 m from him in the refectory; such a
  spot may be out of his sight, and the party panel's "at your side" is by distance). **What a room of the land needs for a squad to come in**: a door that
  holds a cell of the grid (cells of 32 u, their centres at 16 units past a multiple of 32; a
  body stands on a centre only, so a clear opening of 64 u, frame and open leaf included,
  always holds one; `gm-tools land nav DIR --probe "OUTSIDE;INSIDE"` shows a nearest node for
  both points and a way), and 132 u clear across to rest inside. The lodge's open leaf stood in
  its only column of cells: no mind could walk in at all. Rejected: a squad resting in a narrow
  room he stands in (what the shrine's alcove forbids; telling a dead end from a way in costs
  more sweeps a pick), a lower `NARROW` (it moves every passage of 120 to 131 u), and preferring
  a spot in his sight when it steps aside (it stood in the shrine's way in again).
- **A squad appears beside and behind** (0, -150; -80, 120; -80, -120), facing as he does, at the
  entry and when one is back on its feet.

**How one follows** (2026-12-24, the evening; the owner: "erratic micro turning of character").
Measured behind a commander in the dungeon, a lent companion turned and turned back 140 to 200
times a minute, for three reasons, all answered in `Companion::follow` and `Fighter::march`,
`bend`, `stand`:

- it took itself for stuck whenever its goal was no nearer than three quarters of a second ago
  (the navigator's rule), which is so of everybody who keeps up with somebody walking, and
  stepped aside for a third of a second. Following, only one that hardly moves is stuck;
- it stepped round whoever was within 76 u ahead, the neighbour that marched beside it too, on
  and off as he crossed the line. Following, it minds only whom it would meet within 0.8 s by
  both their ways, and goes as far aside as it must by then;
- it set out for its place at 40 u and stopped at 40 u, and so stopped and started behind a
  commander slower than it. Beside a commander on the march (over 40 u/s) it goes as he goes
  and mends what it is off its place on the way.

**At his corners, and about a room** (2026-12-25). In the followers' test a commander who turned a
corner every two seconds had each follower turn 10 to 130 degrees and back at it, for these
reasons more:

- the places swung round him at once with his view. They turn after him, over 0.8 s and by 90° a
  second at most while he moves, over 0.25 s while he stands (his camera is to be free);
- a follower a step ahead of its place slowed to nothing and turned to whichever side the place
  lay on. Beside him it goes his way, at four tenths of his speed at least, and across to its
  place at a slant: a third of its way on, a half at most (`abreast`);
- it fell out at 128 u, ran straight at its place, and fell in again at 64, some 60° from the one to
  the other. With nothing between them it goes beside him up to 256 u off; the straight run and
  the navigator are for what is farther, or behind something;
- its place went to the next in the list whenever somebody of the squad crossed it, up to three
  times in a quarter of a second. Its own place stays its own then;
- **and he was taken to be on the march whenever he moved.** A player who looks about a room goes
  half a second this way and half a second that, and everybody chased a place that swung round
  him. He is on the march while his way *over the last half second* goes somewhere (60 u/s);
  until then whoever is within 220 u and can see him stands where it is. Who is in his way steps
  out of it, and who stands turns to look where he does, once he has stood for half a second.

**Round him, and out of his picture** (2026-12-25; `gm-ai/src/courtesy.rs`; the blind playtest's
B-30: at three fights of four somebody ran through the player's body, or came to rest between him
and his eye). Commander and companion pass through each other (PROTOCOL.md 7.5) so that a
companion can never shut him in. It is no leave to do it, and whatever a companion is doing, a
fight too:

- the way it takes is bent round him, as far aside as it must to leave 48 u between the two
  middles, if it would meet him within 0.6 s by both their ways. One he has run into goes out by
  the side it is on;
- in a fight, one that stands or only steps from side to side leaves the space between him and his
  cameras (`in_the_way`) after half a second there. The line to the foe he strikes is another
  rule's.

The way changes over 0.12 s and the body looks along it to four degrees. At its place it looks
where he does and turns after him when he has turned 40°, at 240°/s: not at every glance. A
fight, an order to go somewhere and a creature's walk home are as they were (`Fighter::walk`,
`go`: the raids are balanced on them).

What they do in a fight is as before, and an order is kept to the letter: a companion told to hold
a doorway holds it, and its commander walks through. Rejected: fading out whoever stands before
the camera (it hides the fault from the camera, not from the doorway), and pushing companions
aside.

## 5. The command stance and orders

### 5.1 The stance

Button bit 11, `command`, held in an input frame puts the body in the **command stance**:

- it begins on the first frame with the bit set while no script runs and the body is not
  staggered; it lasts while the bit is held and for **400 ms** after it is released (standing
  up);
- in the stance the body does not move by itself (no wish direction, no jump), activates
  nothing and cannot guard; it can turn. Knockback, statuses and damage work as always;
- its animation state is `command` (12): everyone sees a commander is at it.

The stance is part of the predicted mover like the guard (`step_mover` runs it on both
sides), so a client that sets the bit and moves anyway is simply corrected; own-entity flag
bit 7 (`commanding`) lets a client whose prediction disagrees (a stagger it had not seen)
adopt the server's state, as the guard flags do. It is the one place where the server knows
the viewport: sight through the squad is a grant, and the stance is its price
(VOCABULARY.md 5.7, 9).

What the stance grants (squad sight, orders) it grants **only while the bit is held**. The
400 ms of standing up are pure cost: tapping the button buys one snapshot of squad sight for
400 ms without a guard.

### 5.2 Squad sight

A client is always sent its own companions (like its own entity, by the distance bands of
PROTOCOL.md 5), wherever they are. **While its body is in the stance with the button held**,
it is also sent every entity in the PVS of each living companion's eyes, with the distance
band taken from the nearest squad member. Outside the stance it sees with its own eyes only.
Nothing is ever sent that no squad member could see (PLAN.md 8); the tactical viewport has no
minimap and no map-wide view.

### 5.3 Orders

```
enum Order { Follow, Hold, MoveTo([f32; 3]), Attack(u32) }
FromClient::Order { slots: u8, order: Order }   // bit i of `slots` = squad slot i
```

- Accepted only while the sender is in the stance with the button held, for its own
  companions, at most 8 messages a second. Anything else is answered `OrderRefused(reason)`.
- `Follow` (the default): stay with the commander, fight by role.
- `Hold`: stay within 96 u of where the companion stands now; fight what comes within reach
  or range; do not chase.
- `MoveTo(point)`: the point must be within 4,096 u of the commander and within 64 u of a
  standable cell that the nav grid can reach from where the companion stands (a point behind
  a wall is fine if there is a way round, and refused if there is none); the companion walks
  there like anyone would and holds. A commander may send a scout where nobody of the squad
  can see yet: that is what scouting is.
- `Attack(entity)`: the entity must be a living body the commander is being sent. The
  companion fights it until it dies or has not been seen for 5 s, then returns to the order
  it had before. `Attack` is how a commander focuses fire, and it names any body: orders are
  not limited to creatures.
- Orders persist across the commander's death and respawn; they end with the squad.
- The commander is told its squad (`Squad`, section 13) whenever a member or an order
  changes, also when an order ends by itself (its target fell, or was lost): a commander
  who is not told cannot order again, and half a fight then runs without orders (the
  simulated-network runs found this: 5 of 24 kills at 50–60% under orders before, 24 of 24
  at 100% after).

The intents are the vocabulary's (`MoveTo`, `Attack`, `Hold`, VOCABULARY.md 9); a mind turns
them into ordinary inputs. Nothing here can name a human's body as a recipient.

## 6. The tactical viewport (client)

**Removed 2026-10-06** at the director's decision (PLAN.md 4.3 [REVERSED]): "tactical" in
the pitch meant rock-paper-scissors combat, not a view from above. The client has no `Tab`
view, no squad selection and sends no `FromClient::Order`; companions follow their commander
and fight on their own (section 5, the `Follow` default). The command stance (button bit 11),
squad sight and the `Order`/`OrderRefused` messages remain on the wire for a later
point-and-order from the third person. The HUD keeps the squad panel (slot, name, role,
order, health), the bar of the creature being fought (the nearest that is hurt), and the
encounter, loot and trial messages (since 2026-12-24 the notices' lanes, CLIENT.md 4.7:
loot is a toast, a trial passed a banner, and an encounter's state is not said).

## 7. Navigation

`gm_ai::nav::NavGrid` is built once per map from collision alone (no authoring):

- Cells of 32 u. From every spawn, creature post and stall tile, a flood fill walks the eight
  neighbours with the player hull exactly as movement would: up a step (18 u), across, down
  onto the ground. A neighbour is linked when the hull gets there and the ground is walkable
  (normal z ≥ 0.7); a drop of more than a step and at most 256 u is a one-way link.
  Two floors over the same cell are two nodes.
- Paths are A* over the links (octile heuristic, drops cost extra). A path is followed by
  steering at the farthest of the next six nodes that can be walked to in a straight line
  (a hull trace, and the ground sampled every 32 u so a straight line never crosses a pit).
  2026-12-27 (package K11): the heuristic is the octile distance across and the height
  difference as the two sides of a right angle (`gm_nav::estimate`: the square root of the sum
  of their squares, which IEEE makes the same on every machine and in the browser; `hypot` is
  the platform's library and changed the way in 1 to 9 of 300 searches, review RV9), on a map
  and on the land's tiles alike. A step costs at least its length, which is exactly that of the step, and
  the estimate is a norm, so it never drops by more than a step costs and no node is looked at
  again for a cheaper way to it. The height added to the distance across, as before, said 52
  of a step 37.7 long on a slope (32 across, 20 up): on the land's hills a search looked at the
  same nodes again and again, and on the first build the way from the valley's Gateway to the
  church gave up at 2,000,000 nodes (and at 60,000,000, inside fourteen tiles); now 1,030,701
  (WORLD.md 7). On the tests' small land a search with no way looks at 8,737 to 8,753 nodes of
  the 8,735 it can reach, and the same on a land whose every step is a road's (8,738 to
  8,746); the old estimate looked at 8,880 of 8,675 at the first (16,737 at the third on the tree
  before this branch took main's of the morning). On maps the review (RV9) found the new estimate never dearer than
  the cheapest way in 3,192 ways, the old dearer in 54 of 400 on the Town, 168 of 400 in the
  Dungeon (by up to 50 u), 83 of 400 in the Arena; the minds there walk another way in 67, 240
  and 147 of 400 searches, and look at 2%, 12% and 2% more nodes, nothing near the cap. Rejected:
  a larger cap (the same nodes again), a closed set (a second rule; with this estimate it
  changes no way).
- A mind that has not come 8 u closer in 750 ms sidesteps and asks for a new path. Other
  bodies are not in the grid: a body within 76 u on the way is walked round (section 4).
  (Before that rule a commander kneeling in the inside lane of a corridor's corner held
  its own tank there for a whole fight.)
- **Its limits, and nothing stops without a word (2026-12-24, package WN1).** A flood makes
  at most 400,000 nodes (about 632 m square of floor; `gm_nav::MAX_NODES`) and a search
  expands at most 200,000 (`MAX_EXPANSIONS`). Until this package both stopped silently: a
  cut flood left the floor beyond it without nodes, and a search that gave up answered as
  if there were no way. Now a cut flood says so (`NavGrid::cut`), and a search says which of
  the three it found (`NavGrid::search`: a way, no way, or gave up; `reaches` is `None` when
  a search had to tell and gave up). `map check` faults a cut flood, and names a mark
  whose search gave up apart from one nobody can walk to. Nothing else changes: every map's
  grid, ways and minds are what they were, and the seven built maps check as before, line
  for line (the largest grid is the arena's 4,586 nodes, and no map has more than 2,048
  components, so no search runs where the table answers). Land is beyond both limits and
  has a grid in tiles of its own (docs/WORLD.md 7).
- **On land (2026-12-25, package WN2).** The director holds the land's tiles round its posts
  and round the bodies its minds are near, and its minds walk them as they walk a map's grid,
  with the same rules and numbers (docs/WORLD.md 7, "Minds on land"). Two things are the land's:
  the minds' searches of a tick share 4,096 nodes (`MIND_EXPANSIONS`, since 2026-12-26; until then
  20,000 a search: the tiles have no table to say at once that there is no way), and a tile nobody holds is, to a mind, a tile without a floor
  (none is built inside a tick). Posts, leashes, encounters and pull one, fight all are this
  document's, unchanged.
  2026-12-27 (package K16): the tiles a renewal picks are built off the tick's thread and come
  into use at the next renewal, a second later, whatever the thread's speed (docs/WORLD.md 7,
  "As built: tiles built off the tick's thread"). Until then such a tile is unheld to the
  minds, as a tile beyond a renewal's one build always was: no floor there, a search towards it
  finds no way, and the navigator walks straight at the goal (no mind does more with a blocked
  way). Creatures, companions and their numbers are unchanged.

## 8. Creatures

### 8.1 Definition (content)

`assets/content/creatures.toml`; compiled into the content pack and sent to clients with it
(a client shows the name and scales the health bar):

```
[[creature]]
key, name
frame, armour, aspects, attributes      # as a build: the body is read by the same rules
health                                   # overrides 50 + 4·CON; 1..=6,000
stagger_threshold                        # optional override
might = 1.0                              # multiplies its blows and spells (MATRIX.md v2: 1 = a player's)
primary, secondary, guard, actives       # abilities, slot-typed like a build's; a ranged
                                         # primary may sit in the secondary slot (the bow beside the blade)
sight, leash                             # units (a `still` one needs none)
boss = true|false
still = true|false                       # stands and does nothing: no mind (the training dummy)
                                         # (a blow does to it what it does to a colossus, whatever its frame)
npc = true|false                         # nothing hurts it; `E` speaks to it (the trainer, MATRIX.md 9.1)
role = "trainer" | "smith" | ""          # what an npc is for (ITEMS.md 6.6): the trainer, the smith
wears = { chest, head, legs }            # an npc's look alone (ITEMS.md 6.6): a template a body place
respawn_s                                # 0 = never while the zone runs
[creature.loot]                          # bosses only
components, standard = [materials], top = [materials], coin
each = [stacks]                          # one of each to everybody the kill pays (ECONOMY.md 12.2: a bandage)
```

A creature's sheet is a build without a budget: attributes may leave the floors and the points, nothing is
priced, and it may slot abilities marked `creature = true`, which no player build can.
(2026-10-06: players have seven times v1's health; the sentinel has 1,200 at a player's
blows, the Warden 15,000 at twice them, and the heals scaled with the health (Mend 100/s,
Sanctuary 60/s), so that a squad with a healer clears the tutorial in 175–200 s on the Warden
without a death and one without a healer never does: `gm-ai/tests/{dungeon,skirmish}.rs`.)
Everything else is the build rules (slot types, aspect gating, one ability per cooldown
group). Its frame is one of the four: the hitbox table has no fifth row yet, so the Warden
is a colossus among colossi and told apart by its name, its team pip and its health bar. (A
`Hull::Large` frame is a later phase: it needs a mannequin, a capsule and a doorway rule.)
Since 2026-12-24 a **boss** is drawn and hit larger than its frame without a fifth row
(section 15, CONTENT.md 3.2): the Warden at 1.3.
2026-12-27 (package K11): **a boss in the open**, the Captain (`captain`; W6 4.3), Monastery
Valley's one, alone at the Spring on the land (the encounter `spring`, the post its table
already had; the land's build left it out until the row was there). A row of existing parts:
the shield-bearer's look at 1.25, a striker (CONTENT.md 3.2), Water, the mace with the
shield's wall, the crossbow in the second slot (he shoots whoever hangs back), Overhead and
War Standard (the rally hardens up to eight bodies within 8 m in his sight for 12 s, his
own side alone since 2026-12-31, his foes too until then; back after 25 s), sight 700, leash 900, back 600 s after he falls. His drop is fixed:
iron, oak and a quartz (yew for oak, people only), and 2 silver split, every kill, the
Warden's rule (ECONOMY.md 12.1, the row first). His health, might and stagger threshold are
the numbers the valley's measure sets (section 11); no other row moved. The stages and trials
of the valley (W6 4.1) wait for the switch-over: in today's Town they would name goals that are
not there.

### 8.2 The creature mind

- **Post**: a creature stands at its map entity (`gm_creature`: `origin`, `angle`,
  `creature`, `encounter`) until something hostile is perceived within `sight`, or hurts it.
- **Threat**: per attacker, the damage it dealt to the creature plus half the damage the
  creature's own blows lost to that body's block (a shield holds the eye), plus half the
  healing it did to anyone on the creature's threat table; all of it decays 5% per second.
  Threat is weighed by nearness: times 3 for a body within the creature's reach, falling to
  times 1 at 400 u. The target is the highest weighed threat; a new target must exceed the
  current one by 30% (10% if it is nearer). Nothing in the vocabulary taunts: a tank holds
  a creature by being in its face, absorbing its blows and hurting it, and a body that
  hurts it from afar must out-damage the one in its face three to one to turn it.
- **Fight**: as a Dps role with its own kit, at its own limits (2.3). An aimed area (the
  Warden's quake) goes to the farthest body it knows and sees: artillery is for whoever
  thinks distance is safety.
- **Leash**: a creature chases no farther than `leash` − 256 u from its post, so whoever
  its weapons reach stands inside the encounter (which counts presence to `leash` + 256 u);
  at the edge it stops chasing and uses what reaches. Whether a fight is over is the encounter's call
  (section 9), and a reset puts the creature back on its post at once: there is no walking
  home to be exploited.
- **On land** (2026-12-27, package K16): a creature walks the tiles held round its post and
  round the bodies it is near (section 7). A body's tile that is still being built (off the
  tick's thread, taken in at the next renewal) is no floor to it until then: it walks straight
  at the body, leashed as ever, as it did where a renewal had not yet built the tile.

## 9. Encounters

An encounter is the set of creatures that share an `encounter` name on a map. The zone runs
one state machine per encounter:

```
idle ──(a creature gets a target or is hurt)──▶ engaged ──(every creature dead)──▶ cleared
  ▲                                               │                                  │
  └──────────(reset: see below)───────────────────┘        (respawn_s later) ────────┘
```

- **Engaged** opens the **ledger**: for every body, the damage it dealt to each of the
  encounter's creatures, the blows those creatures aimed at it (melee and projectiles, before
  block), the damage it took from them, the healing it did (below), its deaths, and for a
  commander the damage its companions dealt to a creature while under its `Attack` order
  naming that creature. A **participant** is a body with any entry. All creatures of an
  encounter share what they perceive: pull one, fight all.
- **Healing** is credited to the healer only as far as it restores health a creature of the
  encounter took: per target, credited healing never exceeds the damage the creatures have
  dealt to that target. Topping up a full body, or a body that hurt itself, earns nothing.
- **The dead wait**: a participant that dies does not respawn while its party is still in
  the encounter. (A death elsewhere in the zone is timed as before.)
- **A party is out** when it has had no living participant within the leash (plus 256 u)
  of the encounter's anchor (its boss's post, or the middle of its posts) for 5 s (all
  dead, or gone). Then, at once: every living creature is
  healed by the damage that party dealt to it, the party's entries leave the ledger, and its
  dead are released to respawn. This is PLAN.md 5.2's stasis, per party: nobody finishes a
  boss another party softened, and a party that throws itself away undoes only its own work,
  never anyone else's. A released party that comes back starts from nothing.
- **In the Dungeon strangers at one foe are one side** (2026-12-27; START.md 5: "strangers
  inside are one raid"). Between two parties that are both on the ledger of the same engaged
  encounter no blow makes a foe, whoever struck it, a person or a companion, and whomever it
  met; what the one had against the other from before ends there, and nothing of it is
  remembered after. One stray blow made the two squads fight each other beside the boss, and
  every answer was a new grievance: 180 raids of two strangers cost 1,877 deaths, the same two
  as one party 80, and with this rule 101 (104 with other seeds). About 10 meant blows a raid
  are left, and are no fault: a stray one as a fight opens, before both are on its ledger, or
  between two rooms, is a grievance as in 2.2, for 10 s or until the next common fight. A
  party that only walks by is on no ledger, a fight with dummies is none, and out of a common
  fight all is as in 2.2. The director asks it on a map, and **not on the open land**, where
  2.2 holds beside a creature as anywhere: bound players may be at war there (WORLD.md 16),
  and one blow at a creature must not buy a fight in which the other's squad looks on. A
  commander's own `Attack` order on a stranger is still obeyed, and in a common fight the
  stranger's squad does not answer it: it fights on against the creature, and he has his own
  weapons and his own order.
- **A boss is opened by a commander** (9.1, 2026-12-24). On the owner's stack the Warden was already
  fighting the squad in the Antechamber when the player got there. A boss does not notice a
  companion by sight, and the companion does not go for the boss, until its party faces him: its
  commander and the boss are in each other's view within 900 u, or one of the party's people is on
  the boss's threat table. A companion under an `Attack` order naming the boss opens the fight as
  before; so does one that is struck, and a boss within 350 u of one of a squad is fought whoever
  has seen him. Offline, 8 starter bodies and 100 seeds each, a leader who gives no orders (as a
  player, who has none to give): the Warden woke before the Antechamber was cleared in 6.9% of the
  first tries (34 of 55 won, against 87 of 100) and in 3.5% with the rule. The rest is he and the
  commander seeing each other up and down the stair: the map's, and gone since the evening of the
  same day, because a room that is shut to him does not see him (START.md 5, "In order": 0 of 96
  first tries). Tried and left out, for no gain in 800 runs each: a revived squad that waits by its
  commander until it stands together, or is healed as well; the tank sent, or walking, ahead of the
  commander at the sight of a foe.
- **A stage's fight is its commander's to open** (9.2; 2026-12-24, package J17; as it stands
  since 2026-12-25, package J18). In the fight of a stage of the journey that its commander has
  **not passed** (the zone tells the director what each human has passed,
  `Director::set_passed`), a lent squad **holds the line**: the tank goes up to the foe with its
  guard up, a shoulder beside the way between the two (`Fighter::hold_the_line`), the healer
  heals, the others stay by him, and nobody of it strikes. The stage's creatures do not notice
  the companions by sight (`Creature::overlooks`), but for a tank that holds the line. The hold
  is over, for the whole squad and until that fight is cleared or reset, when he has taken part
  himself:
  - a blow of his landed on a creature of it, or something of his was put on one;
  - a blow of theirs was turned on his guard, or parried (one that merely fell on him, or on one
    of his squad, opens nothing);
  - he healed or cleansed another body in it;
  - he ordered one of his squad at a creature of it (an order is an act of his);
  - or `hold_s` of the stage's trial has passed since the creatures were on him or his (30 s); or
    he is down; or he has been out of the leash for 5 s (`OUT_MS`).

  Its row of the HUD says so: "waits for your first blow" while it stands before them
  (`Squad::held`, `Doing::Wait`), "holds the line for you" once they are on him or on it
  (`Squad::on_him`, `Doing::Holds`; LOOK.md 3.1). Until 2026-12-25 any blow, the creature's
  first one too, opened the fight, and so did four seconds of being chased: a Shield-bearer who
  struck first gave the fight away, and the blind players found that "they wait for your first
  blow" was not so (B-2).

  In a room he has passed, in a fight that is no stage's, for a human whose journey nobody told
  the director (a zone without a hub) nothing holds. **Each commander opens for his own squad**:
  another person of the party is nobody's lent help and waits for nobody.

  **Every lent squad of the party holds for one who still learns** (2026-12-26, with the doors:
  START.md 5, "Doors", who is behind his party). While somebody of a commander's party whose
  journey lacks the fight's stage stands in its room and has not taken part, that commander's
  squad holds the line as well (`Director::learns`, `held_back`), by the same rules and until
  the same moments: a veteran's three do not win the room before a newcomer has struck. A mate
  who stands elsewhere (at the campfire) holds nobody. Until then only his own squad held, and
  beside a strong partner a newcomer was in time for fewer fights than alone (the measure is
  START.md's).
- **What its blows do in a lesson** (9.3, 2026-12-25): `squad_harm` of the stage's trial, per mille
  of what they would do, on `Player::harm` of each lent companion for as long as the stage is its
  commander's to win and he is there (`Director::measure_harm`). The three rooms before the
  Warden have less than 1000, he all of it.
- **Whom a lesson's creature fights** (2026-12-25): in the rooms of the stairs, the Warden's apart
  (`Creature::teaches`), a person in its face weighs three times what a companion there does
  (`LESSON`), a blow he takes while he holds the fight holds its eye as one on a guard does, and
  what it throws or marks on the ground goes to people first. (A Veteran who guarded and taunted
  and never struck had 6 of the Shield-bearer's 26 blows and 6% of the fight.)
- **The healer without MP** (2026-12-25, B-12: "Mender heals Ironclad" for minutes, and his bar did
  not move, in four fights of six). Three causes, all in the mind, each found in the real rooms:
  her line said that she heals as long as somebody was wounded, with no MP left to do it with (it
  comes back only seated, SKILLS.md 2, and nobody sits while he reads his card); with a pillar
  between her and him she stopped 200 units short of him, out of sight of him, for as long as he
  stood there (the Hall: 140 s of 150); and with a body in her line she stepped to one side only,
  against a wall. Now she says "out of MP, cannot heal" in a fight, sits for it when none is on
  and her commander stays within 400 units ("sits to get MP back"), gets up with half of it, walks
  until she sees him, and looks for the clear line on both sides (`Fighter::walk_clear`). `gm-ai/tests/mender.rs` holds both, in the real rooms.
- **A line of fire** is as wide as an aim is off, 12 units and 4.5% of the way, and counts what
  stands up to 100 units behind the target (2026-12-25; until then 20, 7% and 180). With a tank and
  a commander at one foe the caster found no line at all: her share of the harm fell from 59% to
  33% when the commander fought, which is most of why a squad did no better with him than
  without (B-24).
- **A blow is asked for where it lands** (2026-12-27; `Fighter::careful`, a companion's
  alone: creatures' fights are balanced on the older question). A companion struck its
  commander 3.3 times a raid, a newcomer with 74 health among them. It asked for the
  angle to a friend's middle: one shoulder to shoulder with it was outside the arc by
  that and inside it by the zone's, which counts the body's width. Now it asks as the
  zone does, with 8 units more on each side and 10 more in reach, for now, half the
  windup and the landing, everybody carried on as he moves; in a swing it takes no step
  that brings a friend into the arc; a bolt is asked for along the friend's whole height
  and where he will be when it comes by; and a rush (Bull Rush: 280 units, and whom it
  meets first is knocked down) is not begun where a friend is on its way or where it
  ends. Over 600 raids of a commander who fights: 0.8 blows a raid on him and 0.1 on its
  mates (1.1), the Warden down in 121 s (118), the whole raid 280 s (278), 247 deaths
  (235). Whoever is no foe is spared like a friend, a stranger at the same boss and his
  squad as well. It does not walk round to a free side: tried with steps of 0, 20, 40
  and up to 180 degrees, every one cost lives and time (the one who walks is the tank,
  the Warden turns after it, and his sweeps go through the others).
- **Nobody rests on the commander's line** (2026-12-25, B-48): friendly fire is always on
  (VOCABULARY.md 8), so a companion that fights stands a shoulder off the way between its
  commander and the foe he faces (`Engage::lane`, 34 units).
- **A teacher** (a trial with `rounds`: the Yard's master; START.md 5, 2026-12-25) is an
  encounter of another kind: he has one pupil, whose blows alone he takes and whom alone his
  touch; no blow fells him, and the last round's end clears the encounter
  (`director/teacher.rs`, `gm_core::sim::Sparring`). He is not put back on his post: he gets up
  where he knelt, and walks there.
- **He rests** (a trial with `rest_s`) that long after a
  pass, 30 s, in place of his creature's `respawn_s` (5 s), on his knee. Who beat him and is still by is told when he is up (`DirectorEvent::Rested`). A fight
  somebody practised in (`Director::spoil`) is no pass: he is back after the 5 s.
- **Reset**: when the last party is out, or no creature has dealt or taken damage for 15 s
  while nobody of the fight stands in its room (9.4), or the encounter has been engaged for **15 minutes** (nobody is held hostage by a kiter).
  Every creature is put back on its post at once and restored (alive, health, statuses,
  cooldowns, threat); the ledger is discarded; the dead are released.
- **In a raid nothing returns** (2026-12-26; START.md 5, "Doors"). The dungeon's creatures have
  `respawn_s = 0`: a room that is won stays won, with its chest and its door as they are, until
  the dungeon is empty and made new (`Director::renew`: every encounter back on its posts and
  whole whatever its phase, no ledger, no wash owed, nobody a sparring partner remembers). A
  room that WON is whole again by the resets below, as it always was. A boss's drop is worked
  out at his fall, as section 10 says, among those of the ledger **whose turn his stage is**
  (the books would refuse the others his pass: a friend who is behind can walk to him through
  doors somebody opened, and is paid nothing), and the chest he guarded holds it until it is
  opened (`gm-server/src/zone/fixtures.rs`).
- **Cleared**: loot (section 10), trial verdicts (section 11), the dead are released.
  Creatures with `respawn_s` return to their posts that much later (not onto a body: a post
  that is stood on waits) and the encounter is idle again. Sooner, for somebody who needs
  them:
- **Since 2026-12-26 the dungeon has doors** (START.md 5, "Doors"): no room is shut to one body
  there, nothing is called back and nothing is lent, and no other map has two fights in a row.
  What 9.3 and the first four points of 9.4 say is therefore asked of no map of the game: the
  code stands (the zone tells the director that nothing is shut and nothing is needed where a
  map has fixtures) and goes with the package that takes it out. "A room keeps its own" and "a
  fight is not thrown away over somebody who stands in it" stand as they are.
- **Walked in order** (9.3, 2026-12-24; START.md 5 has the rule and why;
  `gm-ai/src/director/order.rs`). `Director::set_rooms` is told which encounter is fought in which
  room of the journey, `set_order` which rooms are shut to a human and which one it needs.
  - A creature and a human (or a companion of one) its room is shut to are nothing to each other:
    no sight, no threat, no blow and no status either way (`gm_core::sim::Player::apart`; a blow
    that lands for nothing is `ZoneEvent::Shut`), no `Told`; an `Attack` order on it is refused;
    healing or a boon given to somebody who fights in there puts nobody on the ledger; and a squad
    does not go to a fight its commander is shut out of, its party's or not.
  - **Called back**: a cleared encounter whose ordinary return is 60 s or more is called by a human
    who needs its stage and stands in its room, or within 3 m of a door that is shut to him, alive
    and in person: its creatures stand on their posts 5 s after that began, and no sooner than 20 s
    after the clearing. Who has won the fight and owes only the wash (9.2) does not need it: nobody
    is raised over his head. The call ends when nobody who needs it is left within 16 m of the room.
    Who is told that he has not passed is told these seconds (`Director::returns_for`), not the ten
    minutes of the ordinary return. A post that is stood on waits 10 s at most; its creature then
    comes up beside whoever is on it and walks there (so does one that a reset puts back: found
    2026-12-24, half a unit in each other two bodies held each other for good, and a Hall took 400
    s).
  - What stands before its time is **lent**: its clearing drops nothing, and does not move the
    ordinary return, which stays where the last kill that paid had put it. Once that time has come
    and nobody fights them, they are the ordinary ones.
  - Bots do as a player has to: the raider turns back to the stage that opens the room before it,
    and stays in a room that is coming back for one of its party (`gm-bot/src/raid.rs`).

- **A line holds everybody in the fight** (9.4, 2026-12-25; the director's decision 8 of that
  morning; `order.rs`). Who found it: a new player (B-18) stood at the altar room's edge, which is
  shut until the Warden is beaten, while the Warden and all three of his squad had gone past him
  into that room, fought on there, and struck him through the haze. A room that is shut to a player
  is now shut to whoever is in his fight, by the map's own boxes:
  - *His squad* carries his walls (`Zone::set_wards`): it does not follow a fight into a room he may
    not enter, and one that is beyond the line all the same (thrown, or there before it was one)
    drops what it is at and walks back to him.
  - *The creatures he fights* have as walls every room that is shut to somebody present who is on
    their table or on their fight's ledger (his squad's names count as his), but for their own.
    One that stands beyond such a line walks out of it and is then held.
  - *Nothing lands across it*, in either direction: two bodies with a shut line of either of them
    between them are nothing to each other (`Player::apart`): no blow, no shape on the ground, no
    ring, nothing thrown, no sight, no healing. A blow that lands for nothing says which room is
    shut (`ZoneEvent::Shut`), as in 9.3.
  - *Two players at different stages*: the line stands for the creature as long as the one it is shut
    to is in the fight. The other may walk through it, and is then out of the fight, both ways,
    until he comes back. Rejected: a line that opens for the creature when the one ahead crosses it
    (he would drag the fight away from the one behind, which is the fault itself).
  - *A creature pulled to the line by one who then steps back* follows him on its own side.
- **A room keeps its own** (9.4). A creature of a stage's room fights in it: it stops at the room's
  mouth, 24 units inside, and turns to whoever is in there with it; somebody outside, whom it hates
  the most, counts for nothing while another of the fight is inside; pushed out, it walks back.
  Creatures of no room (a camp, a land's) are leashed as before. It keeps the player in his fight:
  the other way, a Warden who runs out after a healer and is whole again when he is back, is how a
  new player's third try was thrown away without a word (B-19: 15 s without a blow while the Warden
  chased her up the stairs; he began again, whole, 0.12 s later).
- **A fight is not thrown away over somebody who stands in it** (9.4). The quiet of 15 s counts from
  when nobody of the fight was left alive in its room. And when a stage's fight does begin again,
  whoever was in it is told at that moment: in the chat and a toast ("The Warden is back in the
  chamber and whole again. Your squad is on its feet."; the words are the stage's `again`; "Your side
  is out of the fight..." to a party that went out of a fight others carry on), and for 15 s under the
  tracker's task ("The fight begins again from nothing.").

Clients are told `Encounter { name, state }` (engaged, reset, cleared with the time) so the
HUD can say so; only participants and bodies in sight of a creature of the encounter are told.
The outcomes of carry contracts (ECONOMY.md 8) hang on `cleared` and on a party going out;
reporting them to the hub comes with the contract board, not in this phase.

## 10. Loot in the world (ECONOMY.md 9 applied)

On `cleared`, for an encounter with a boss:

1. Parties are the ledger's participants grouped by `party`. A party is **present** when a
   member is alive within the boss's leash (plus 256 u) of its post at the kill.
2. A human member's contribution within its party is its own work; what the companions it
   commands did counts for the party (its damage among the parties, step 3) and not for the
   member, so that somebody idle beside a squad is under the member floor where another
   person of the party worked (2026-12-24; before, the squad's work was its commander's.
   When no member has any work, a commander alone who led from the back, the party's parts
   go round its members as before). (`Entry::work`, the one measure of taking part, section 11:
   what it fought, guarded, mended and helped; since Phase 12, PARTY.md 2: among people
   one holds the boss and one mends, and has done its part; before, damage alone; since
   2026-12-24 the blows aimed at a body count while it holds the fight and not when it
   only stands in them, and support counts a little). Among the parties only damage counts, as before:
   the floor and the shares of step 3 are by the damage each party dealt. A commander who
   fought from the stance is not a leech: its squad's work is its work. Companions are not
   members and receive nothing.
3. `gm_core::loot::split(components, parties)` decides who gets how many (10% party floor
   among the present, wiped parties nothing, minimum one, 40% member floor).
4. **The ceiling** (PLAN.md 5.6): a party that had any companion on the ledger draws from
   the creature's `standard` list; a party of humans only draws from `top`. Materials are
   taken from the list in order, round-robin over the recipients in split order: the same
   kill always drops the same things.
5. The zone reports the kill to the hub once (`ZoneEconOp::GrantKill`: the components per
   recipient and the coin, `coin` silver split evenly among the recipients, what is left
   over a silver each to the first in the split's order: since 2026-12-24, when a boss's
   coin became 2 silver, ECONOMY.md 12.1; until then the whole remainder went to the
   first, which would have made 2, 0, 0 of two silver among three). The hub does all of it in **one transaction that begins by claiming the kill's
   reference** for that zone, so the zone repeats the report until it is answered (six
   times over eight seconds) and a repeat pays nothing. Full inventories overflow to the
   zone's ground. A recipient who is no longer playing in the zone when the report arrives
   forfeits: no coin is made for it and its components lie on the ground where the boss
   died. A human who left the zone before the kill is no member of its party any more: its
   share is split among those who stayed.
6. Each recipient is told `Loot { encounter, items, coin }`. A zone without a hub says the
   same and persists nothing.
7. **Everybody the kill pays is given one of each thing the creature's `each` names**
   (2026-12-25, ECONOMY.md 9 item 8 and 12.2: the Warden's is a bandage, `each = ["kit"]`;
   the owner: "2-5s for a run + health kit sounds ok"). It is not split: one a recipient,
   after its components in `items`, by the stack's template. The hub adds it to the stack
   carried up to the cap and makes nothing beyond it, on the ground or anywhere.

Creatures that are not bosses drop nothing (PLAN.md 0: no junk loot).

## 11. Role trials (PLAN.md 3.5)

A trial is an encounter plus conditions, judged **per human participant** when the
encounter is cleared (`assets/content/trials.toml`, compiled into the pack):

```
[[trial]]
key, name
map, encounter
time_limit_s            # engaged → cleared
max_party_deaths        # deaths among the candidate and its companions
max_humans              # humans in the candidate's party (1 = solo or bot-assisted)
[trial.role]            # the lens; every share is per mille of the encounter's total
damage  = N             # the candidate's own damage ≥ N‰ of all damage dealt to the creatures
tank    = N             # ≥ N‰ of the blows the creatures aimed at anyone were aimed at it
healing = N             # ≥ N‰ of all credited healing was its own
command = N             # ≥ N‰ of its party's damage was dealt by its companions to a creature
                        #   they were under its Attack order for
```

The lenses count what cannot be padded. Blows are melee swings and projectiles, before the
block: standing in a telegraphed area is not tanking. Healing is credited only against damage
the creatures dealt (section 9). Command counts damage done *under an order on that target*,
not the number of orders: pressing `Follow` eight times proves nothing, focusing a squad's
fire does.

- The verdict is a pure function of the trial and the ledger (`gm_core::trial::judge`); it
  names the first condition that failed, and the client shows it. A pass comes with what
  the ledger said of the candidate (seconds, deaths, the four shares).
- A pass is reported to the hub by the zone that ran it (`HubRequest::Trial`, zone
  connections only, the character must be playing there) and stored once per character and
  trial, with the fastest time.
- **Gating**: a zone may register with `requires = [trials]` (`gm-server --requires a,b`);
  the hub refuses `Enter` and `Handoff` into it (`Locked`, naming the trials) for a
  character that has passed none of them. The hub accepts a pass only from the zone the
  character is playing in, and only for a trial of that zone's map.

v1 ships four trials on the Warden (section 12), one per role; passing any of them is what
"cleared the tutorial" means. All four are for one human (`max_humans = 1`): since Phase
12 people can be in a party, and a party of people that pulls an encounter with trials is
told so at the pull (`a party of people passes no role trial: those are for one player
and a squad`, PARTY.md 2) rather than after a fight that could not count.

| Trial | Lens | Conditions |
|---|---|---|
| `warden_leader` | command 500‰ | 300 s, at most 1 party death, 1 human |
| `warden_vanguard` | tank 500‰ | 300 s, at most 1 party death, 1 human |
| `warden_striker` | damage 350‰ | 300 s, at most 1 party death, 1 human |
| `warden_mender` | healing 500‰ | 300 s, no party death, 1 human |

**The journey's steps** (START.md 5, SKILLS.md 5; 2026-12-24) are trials too: `yard` (town),
`gate`, `hall`, `antechamber` and `warden` (dungeon), with no limit of time, deaths or people
and no lens. They carry `own` (per mille; 0: not asked) instead: the candidate's **own part**,
its own work (`Entry::work`): what it **fought** (damage dealt to the fight's creatures),
what it **guarded** (the blows the creatures aimed at it while it held the fight; a blocked
or a parried blow in full), what it **mended** (healing that was needed) and what it
**helped** (support that mattered),
against the same of its whole party, or the blow that felled the encounter's last creature
("Taking part, the measure", below, has the rules and their numbers). The squad's work is not its commander's; each of a party's people
is asked his share of the number (two: half, since each brings a squad: `TrialDef::asks`,
2026-12-25). **`own` is 100 at the four steps before the Warden and 50 at his**
(decided 2026-12-25; START.md 5, "The stairs teach what the Warden asks", has why and the
table; until then 10 and, at the Hall and the Antechamber, 1, "any work at all": the tables
below are of those numbers). **Or `acts`**: so many of the candidate's own acts that told, of
one kind (`Entry::acts`): *blows that landed* (one a moment, however many it met; an area on
the ground is one for three seconds; a poison's pulse is none), *blows taken while it held the
fight* (the count of what is guarded), *heals that were needed* (a heal put on another body
that then mended what the fight did to it). Each kind has its own number, a stage's row; any
one of them makes the stage its own, whatever it is worth beside the squad's work. The rule is
there so that the journey is not cleared for somebody who does nothing; what follows is the
measure that decided where it is asked and what counts.

### Taking part, the measure (2026-12-24)

The owner, on reading the rule of that morning (the blows aimed at a body counted only for
one that also dealt damage or healed): **"Tank and healer should really not have to deal
damage for 'pass', taking damage and healing should also count towards contribution, make
those mechanics and calculations better."** So there is one measure, `Entry::work` in
`gm-core/src/encounter.rs`, in points of health, and a stage's own part and the loot's
member share both read it (`Entry::part` of that morning is gone):

    work = fought + guarded + mended + helped

- **Fought**: the damage dealt to the encounter's creatures.
- **Mended**: the healing credited: health actually restored (none past full) **on another
  body**, and only as far as it mends what the creatures did to the target. What a body
  gives itself (a kit, its own Regen, its own mending spell) mends it, leaves that much
  less for a healer to be credited with, and is nobody's work and no act of a streak: a
  bystander who stands in the swings and drinks has no part (the reviews' S-01 and S-14).
- **Guarded**: the blows the creatures aimed at the body (a swing or a projectile, before
  its block: a blocked blow in full, and a parried one for what it would have landed for
  on an open guard) **while the body holds the fight**. Holding is a streak of acting. A
  tick is an act when the body has an ability of its own running, its guard up (a block
  held, a parry's window open), a taunt of its own standing on one of the fight's
  creatures, or when it lands a blow, heals or gives support. Acts no further apart than
  the gap (`HOLD_GAP_MS`) are one streak. Once a streak has lasted the sustain
  (`HOLD_SUSTAIN_MS`), every blow aimed at the body since it began counts, and so does
  every one until the gap after its last act. A streak that ends sooner counts nothing:
  one press of the guard and nothing after earns nothing, and a body that never acts earns
  nothing wherever it stands. The gap is 4 s and the
  sustain 2 s, by measurement (below).
- **Helped**: support that mattered, each application worth the health of the fight's
  creatures over 200 (half a per cent of the foes; at least 1 point), at most 20 of them a
  body a fight (`SUPPORT_PER_HEALTH`, `SUPPORT_MOST`): a control or a bane put **new** on
  a creature of the fight (slow, root, chill, shock, silence, stagger, weaken, expose,
  knockdown, launch, taunt; a dispel that takes a boon off it), where a refresh of one that
  still stands is nothing; a cleanse that took at least one thing off an ally; a boon
  (haste, fortify, fury) put new on an ally who then deals or takes a blow within 10 s. One's
  own boons and one's own cleansing are not support. One application is by itself never a
  part: against the Gate's shield-bearer (160 health) it is 1 point of a party's 161 at the
  least, 6 per mille. The Elder's Purify that takes the venom off two companions in the
  Antechamber is two applications; the Veteran's bellow that turns the shield-bearer is
  one, and the blows he then takes while the taunt stands are guarded.
- **The wash** (the Antechamber: `TrialDef::wash`): whoever has venom on him when the fight is
  won waits for his verdict until it is off (2026-12-25; for a day, washing was a part by
  itself, and a player who had not struck a blow passed by pressing `E` at the shrine: B-8).
- **Wounds among one's own** (2026-12-25, B-48): what a body's blows took off its own party is
  kept beside its work (`Entry::wounded`) and told on the result; it is never work, and takes
  nothing off it.
- **Against whom.** The part is the body's work per mille of its party's work (itself, its
  party's people, their companions). A candidate who is a party of one (no squad, no
  people) is measured against everybody who fought the encounter: a carrier outside the
  party is worth no more than one inside it (S-06). Work above nothing is never told as
  nothing: at least 1 per mille, which is what the Hall and the Antechamber ask.
- The lenses of the role trials are not the part and are as they were: `tank` is whom the
  creatures aimed at, whatever that body did; `healing` no longer counts what a body gives
  itself.
- Not counted, and why: walking (keeping the foe by moving cannot be told from walking
  about); a boon or a mend on somebody who did not need it; the same control pressed again
  while it stands.

What the client is told of it: `FromZone::Part` and `TrialResult.mix` (PROTOCOL.md 46).

**Measured** (2026-12-24, main aba66fa with this package; the offline harness on the real
dungeon, 8 seeds, a new character with the weapon it was given beside ironclad, mender and
frostweaver; `own` is 10 per mille at the Gate and the Warden and 1 at the Hall and the
Antechamber; the measure is `own_part_of_a_starter_beside_three_recruits` with `GM_LEADERS`,
its logs `m6-*.log` and `p6-*.log` of the package, the window's `x5-*.log`). The raider brain
got manners that take part without attacking (`gm_ai::Manner`): **tanks** (goes in first,
keeps its guard up, uses its body skill when that is no blow: the Veteran's bellow; never
attacks; its squad is ordered in four seconds later), **mends** (the Elder: her focus's
mending dart at whoever of the squad has a wound, her Purify when one beside her carries
something it takes off; never attacks), **once** (one press of the guard when it first stands
before the foe, then nothing), **sips** (stands in the swings and drinks a kit whenever it is
hurt: five kits), beside **stands** (in the fight, nothing) and **back** (out of sight,
nothing).

One person and the lent squad:

| Who | The Gate: passes of 8; median part (range) | The Warden |
|---|---|---|
| Soldier, tanks | **8**; 6.3% (2.1–25.8), all of it guarded; 76% of the blows aimed at him counted | 1 of 1 judged (8.9%); in 7 runs the fight is never won |
| Veteran, tanks | **7**; 7.3% (0–21.0), nearly all of it guarded, a hundredth his bellow | none judged; in 8 runs the fight is never won |
| Elder, mends | **8**; 18.6% (16.4–20.0), all of it mended | **8**; 9.0% (5.3–11.4); 98% mended, 2% helped |
| Soldier, sips | **0**; 0% in 8 (40 kits drunk in the 8 runs) | never reached; 0% in each of 23 fights lost |
| Soldier, once | **0**; 0% in 8 | never reached; 0% in 39 |
| Soldier, stands | **0**; 0% in 8 | never reached; 0% in 39 |
| Soldier, back | **0**; 0% in 8 | **0**; 0% in 8 (the squad wins it without him) |

Two people of one party, each with that squad: the one measured, and a blade (the preset)
who fights:

| Who | The Gate | The Warden |
|---|---|---|
| Soldier, tanks | **5**; 1.4% (0–3.9) | **6 of 6** judged; 6.9% (5.2–7.3); 2 runs not won |
| Veteran, tanks | **7**; 8.5% (0–35.1) | **8**; 5.7% (2.5–7.6) |
| Elder, mends | **7**; 5.4% (0.7–9.7) | **8**; 4.2% (1.6–5.9) |
| Soldier, sips | **0**; 0% in 8 | **0**; 0% in 4 judged and in 17 lost |
| Soldier, once | **0**; 0% in 8 | **0**; 0% in 8 |
| Soldier, stands | **0**; 0% in 7 | never judged; 0% in 12 fights lost |
| Soldier, back | **0**; 0% in 8 | **0**; 0% in 8 |

And the eight bodies fighting, alone with the squad (passes of 8 at the Gate / the Warden;
what their work was made of at the Gate: fought, guarded, mended, helped): Brute 8 / 8 (63,
35, 0, 2%), Soldier 8 / 8 (57, 40, 0, 3), Thief 8 / 7 of 7 (46, 52, 0, 1), Whelp 8 / 8 (72,
27, 0, 1), Sorceress 8 / 8 (95, 5, 0, 0), Huntress 8 / 8 (all fought), Veteran 8 / 8 (99, 0,
0, 1), Elder 8 / 8 (80, 0, 19, 1). Their lowest parts are 2.5% at the Gate (the Elder) and
7.0% at the Warden (the Huntress); the Warden falls in 106 to 163 s (medians by body).

**The Hall and the Antechamber**, which ask for any work at all: the eight bodies fighting
pass 64 of 64 Halls and 63 of 64 Antechambers (an Elder whose darts found nothing in a fight
of eleven seconds); nobody idle passes either (0 of 64 beside the squad and 0 of 58 beside a
person). The manners that never attack: the Elder who only mends 8 and 8 of 8 beside her
squad, 6 of 8 and 4 of 6 beside a second person (nothing was left to mend); the Soldier who
only guards 6 and 8 of 8, and 5 and 6 of 8 beside a person (nothing swung at him); the
Veteran 7 and 8, and 8 and 8.

What the tables say, and what they do not:

- **A body that does not act earns nothing**, in the fight or out of it; one press earns
  nothing; **a bystander who drinks earns nothing**: 0 in every one of the 213 fights judged
  of those four manners (all four rooms, both tables) and in every one of the 138 lost.
  (Before the rule about one's own mending, the same bystander had 11.1, 2.3 and 3.8% at
  three Gates of eight, and passed.) In the measure before this one a Veteran's single press
  parried a blow in the Hall and the parry struck back, for 1.3%: damage dealt is work under
  any rule.
- **A healer that only heals passes the Gate and the Warden**: 8 and 8 of 8 beside her squad,
  7 and 8 beside another person as well.
- **A tank that only guards passes the Gate beside its squad** (8 and 7 of 8), and **the
  Warden where the fight is won** (the Veteran 8 of 8 and the Soldier 6 of 6 beside a second
  person who fights).
- **Alone with the lent squad, a pure tank's Warden is not won**: a new character who never
  strikes leaves the squad a fighter short, the ironclad falls after three to five minutes
  and the Warden stands with a few per cent of his health. That is the fight, whose numbers
  are frozen, and the squad's minds, not the measure: when those fights were lost the tank's
  part was at or above 1% in 23 of 27 (the Soldier) and 26 of 31 (the Veteran); the rest
  ended before the Warden had turned on him. So "a pure tank passes the Warden in 7 of 8"
  is shown beside a person who fights and **not shown** for one person and the lent squad
  (1 of 1).
- **The Soldier who only guards, beside a person who fights, misses the Gate in 3 of 8**:
  the shield-bearer never turns on him. He has no taunt; a creature's eye is held by damage,
  by a taunt and by a shield its blows have already landed on (`gm-ai/src/creature.rs`), and
  blows nobody aimed at him are not his. The Veteran, who has the bellow, is at 7 of 8 in the
  same place. A guard held where nothing swings at it is not counted: counting it would pay
  a held key, which is the bystander again. What would make him pass is a mechanic, not the
  measure: a shield held in a creature's face drawing its eye (threat for a guard within
  reach); that changes every fight and is not in this package.

**The window** (the Gate alone, 8 seeds, tanks and the one press; the share of the blows aimed
at the tank that counted, median; the Veteran's Gate was judged within the measure's 150 s in
7 runs):

| Gap | Sustain | Soldier (holds a shield) | Veteran (parries, and bellows) | One press |
|---|---|---|---|---|
| 1 s | 2 s | 83% | 0% (passes 1 of 7) | 0 |
| 2 s | 2 s | 83% | 71% (6 of 7) | 0 |
| **4 s** | **2 s** | 83% | 82% (6 of 7) | 0 |
| 8 s | 2 s | 83% | 82% (5 of 7: the squad's guarded blows grow too) | 0 |
| 4 s | 0.5 and 4 s | 83% | 82% | 0 |

A gap of 1 s drops a tank that parries (a press every 0.7 s, a missed parry's recovery
between); 2 s keeps most of him, 4 s all that 8 s keeps. The sustain made no difference
between half a second and four for these bots: one press is a parry's window, a third of a
second; 2 s is above one skill's script as well. The blows that never count are those that
land before the streak has begun.

**The loot's share** reads the same measure, and a member's own: what its companions did is
the party's (the damage that makes a party eligible and sets its share among parties, as
before) and no longer the member's. For one person and a squad nothing moves: there is one
member, and it is given everything, also when it led from the back and has no work of its
own. Among people, a member who did nothing is under the floor (40% of the party's average)
whatever its squad did and whatever was aimed at it, and a member's support counts a little
(`gm-core` `a_tank_and_a_healer_take_part_without_a_blow_of_their_own`,
`a_squad_s_work_is_its_party_s_and_not_its_commander_s`). The offline party tests' splits did
not change (`gm-ai/tests/party.rs`).


**The first measure** (2026-12-24, with every step asking and the blows aimed at a body
counted whatever it did: `cargo test -p gm-ai --test dungeon --
--ignored --nocapture own_part`, offline, the real dungeon, 8 seeds a body; the script
`/mnt/nvme/gm-build/campaign/shots/j4/own-part.py` reads its `M` lines): a new character of
each body with the weapon it was given and no armour, driven by the raider brain with its
leader fighting, beside the three lent companions (ironclad, mender, frostweaver). Median own
part of the party's work, lowest to highest, and how often the last blow was its own:

| Body (weapon) | Gate | Hall | Antechamber | Warden |
|---|---|---|---|---|
| Brute (greataxe) | 43.6% (10.2–57.3; 3) | 39.3% (21.3–56.8; 4) | 44.8% (19.8–50.8; 5) | 31.7% (25.5–36.1; 0) |
| Soldier (sword, shield) | 55.9% (25.3–66.2; 7) | 23.3% (13.6–44.3; 6) | 35.6% (26.4–53.5; 4) | 37.8% (20.4–44.4; 0) |
| Thief (dagger) | 54.6% (43.1–60.0; 5) | 34.5% (8.3–39.6; 4) | 39.4% (32.7–50.0; 0) | 33.9% (21.6–39.7; 0) |
| Whelp (spear) | 19.5% (7.7–26.8; 1) | 24.1% (18.0–29.8; 3) | 20.3% (12.0–43.8; 3) | 19.3% (18.2–22.3; 3) |
| Sorceress (staff) | 15.9% (6.4–33.3; 1) | 18.4% (10.0–31.6; 3) | 0.0% (0.0–9.2; 0) | 22.8% (6.5–26.5; 1) |
| Huntress (bow) | 4.8% (2.2–17.2; 0) | 9.5% (2.4–13.5; 1) | 10.7% (0.0–20.6; 1) | 7.5% (4.8–8.4; 2) |
| Veteran (crossbow) | 7.9% (2.5–11.0; 2) | 5.7% (0.0–8.4; 0) | 7.9% (0.0–24.3; 0) | 8.0% (3.7–10.0; 1) |
| Elder (wand, focus) | 4.0% (1.1–6.8; 0) | 5.0% (0.5–8.8; 0) | 2.7% (0.0–15.4; 0) | 8.4% (7.3–9.7; 0) |

The fights are short beside that squad: the Gate 16 to 58 s (median 27), the Hall 9 to 44
(17), the Antechamber 6 to 31 (11), the Warden 101 to 156 (142). Passes of 8 seeds (part or
last blow; Gate, Hall, Antechamber, Warden) at four values of `own`:

| Body | own 10 | own 20 | own 50 | own 100 |
|---|---|---|---|---|
| Brute | 8 8 8 8 | 8 8 8 8 | 8 8 8 8 | 8 8 8 8 |
| Soldier | 8 8 8 7 of 7 | 8 8 8 7 of 7 | 8 8 8 7 of 7 | 8 8 8 7 of 7 |
| Thief | 8 8 8 8 | 8 8 8 8 | 8 8 8 8 | 8 7 8 8 |
| Whelp | 8 8 8 8 | 8 8 8 8 | 8 8 8 8 | 6 8 8 8 |
| Sorceress | 8 8 2 7 of 7 | 8 8 2 7 of 7 | 8 8 2 7 of 7 | 6 8 0 6 of 7 |
| Huntress | 8 8 7 8 | 8 8 7 8 | 2 7 7 7 | 1 3 4 2 |
| Veteran | 8 6 6 8 | 8 6 6 8 | 5 4 5 6 | 2 0 3 1 |
| Elder | 8 7 6 8 | 7 6 4 8 | 2 4 1 8 | 0 0 1 0 |

A leader who never acts:

- **Standing back** (out of sight, commanding; the Soldier and the Elder, 8 seeds each): 0.0%
  at every step, in every run. Any number above nothing keeps it out.
- **Standing in the fight** (it walks up to the creature its squad fights and does nothing;
  the Brute, the Soldier and the Elder 8 seeds each, the Veteran 7): the creatures turn on
  it, and the blows they aim at it are work as the loot counts it. Its part: at the Gate 1.2
  to 29.8% (median 14.2), in the Hall 0 to 25.8% (4.1), in the Antechamber 0 to 8.7% (1.1).
  It dies and wipes its party again and again (75 to 94 deaths in eight runs), and none of
  the 31 runs reached the Warden in 900 s.

**What it showed.** No single value of `own` does both things asked of it (keep out a
leader who never acts in 8 of 8; let every body through every step in 7 of 8).

- A body that only stands in the shield-bearer's swings ended with more of the party's work
  (median 14.2% at the Gate) than the three ranged bodies reach there by fighting (4.0 to
  7.9%). Whatever number let a Huntress through the Gate let an idle body through it.
- In the short fights a ranged body sometimes does no work at all before the squad has
  killed everything: the Veteran in 2 of 8 Halls and Antechambers, the Elder and the
  Huntress in 1 Antechamber, the Sorceress in 6 of 8 Antechambers. No number above nothing
  passes those runs.

**Decided on it** (the director, 2026-12-24):

1. The blows aimed at a body count only for a body that also dealt damage or healed in that
   fight (`Entry::part`). An idle body is at nothing wherever it stands; one that holds the
   boss and strikes back keeps its credit. (The loot's split, `Entry::work`, is as it was.)
2. `own` is asked at the Yard, the Gate and the Warden and is 0 at the Hall and the Antechamber,
   until those two are measured with people (they ask 1, any work at all, since J15: above). The Gate (the first room) and the Warden (the
   long fight) are where taking part is asked, and nobody finishes the journey without them:
   the rite asks for all six stages. The two short rooms between ask nothing, because a
   newcomer with a bow who fumbles for fifteen seconds must not be sent back to a room whose
   foes are already dead. The last blow still makes any step one's own.

3. **The number is 10** (decided the same day on the second measure, below). The first
   number was 20. With the squad that no longer blocks its commander (main `b1e54b4`) the Gate
   falls sooner (median 23 s; 27 before), and at 20 the Elder passed it in 5 of 8: her three
   lowest runs were at 1.4, 1.5 and 1.5% of her party's work. Both leaders who never act sit at
   exactly 0, so any number above nothing keeps them out; the number's only job is to say "you
   took part", and a wall a new Elder cannot pass is what the start was rebuilt to remove.

**The second measure, at 20** (2026-12-24, main `b1e54b4`, 8 seeds a body). Passes of 8 at the
Gate / the Warden: Brute 8 / 8, Soldier 8 / 7 of 7, Thief 8 / 8, Whelp 8 / 8, Sorceress 8 / 8,
Huntress 8 / 7 of 7, Veteran 7 / 8, **Elder 5** / 8. One main earlier (`a9bb3e4`, before that
squad) the Veteran had 8 and the Elder 7 at the Gate.

**The measure with the rule and the number as decided** (2026-12-24, the same harness, 8
seeds a body; the crates it runs are as on main `9f68916`). Passes of 8, then the median own
part (lowest to highest; how often the last blow was its own):

| Body | Gate (own 10) | Warden (own 10) |
|---|---|---|
| Brute | 8; 52.0% (38.5–57.7; 4) | 8; 32.2% (16.4–39.6; 0) |
| Soldier | 8; 55.8% (37.5–62.5; 5) | 7 of 7; 36.6% (32.4–41.9; 0) |
| Thief | 8; 54.3% (42.0–61.7; 2) | 8; 29.0% (26.1–33.8; 0) |
| Whelp | 8; 28.7% (17.3–33.2; 4) | 8; 18.5% (17.4–20.6; 3) |
| Sorceress | 8; 13.0% (4.6–23.5; 1) | 8; 20.2% (12.9–22.5; 3) |
| Huntress | 8; 4.8% (2.2–7.2; 1) | 7 of 7; 7.2% (6.3–9.3; 1) |
| Veteran | 7; 2.7% (0.0–8.8; 0) | 8; 7.9% (5.2–10.8; 2) |
| Elder | 8; 3.1% (1.4–7.0; 0) | 8; 8.3% (6.5–10.4; 1) |

Every body passes both in at least 7 of 8 (the Veteran's one miss: a Gate at which he did no
work at all; two runs did not reach the Warden's verdict in 900 s). The Hall and the
Antechamber ask nothing and passed everybody (no work at all there: the Veteran in 2 of 8
Antechambers, the Sorceress in 1, the Huntress in 1 Hall).

A leader who never acts:

- **Standing back** (the Soldier and the Elder, 8 seeds each): 0.0% at the Gate and at the
  Warden in every run judged (16 and 13): never passed.
- **Standing in the fight** (the Soldier, 8 seeds): 0.0% at the Gate, in the Hall and in the
  Antechamber in 8 of 8: the blows aimed at it are no part of one who did nothing. It still
  dies and wipes its party (103 deaths in 8 runs) and never reached the Warden.

Clear times in these runs, the leader fighting (64 runs): the Gate 14 to 57 s (median 23), the
Hall 9 to 36 (18), the Antechamber 5 to 18 (10), the Warden 106 to 165 (142). With the leader
standing back (13 runs): the Warden 153 to 180 (161). One main earlier than the new squad
(`a9bb3e4`), the leader fighting: 16 to 58 (27), 9 to 44 (17), 6 to 31 (11), 101 to 169 (144).
Party deaths in the 64 fighting runs: 69 (the Huntress 28, the Brute 19, the Whelp 12, the
Thief 9, the Soldier 1); 32 one main earlier.

**The measure is the bot's play, not a person's.** The raider brain is a melee leader's
brain: it gives its orders for the first 0.8 s of every fight, plays a kit from range only
when its Attack is a shot, and plays the Sorceress's staff as a club (the two venomers of
the Antechamber stand on a gallery she then cannot reach). The Thief shows how much that
matters: thrown knives from a distance gave it 2 to 4% of its party's work at every step;
closing in with the dagger, the same body does 34 to 55%. The ranged bodies' numbers are a
floor for what a person does with them, and how far above it a person stands is not
measured.

The gates' leaders fight since the same day (`gm-bot`'s raid brain, `fights`): a leader
that never acts is the idle player the rule stops. With the leader fighting the Warden
falls in 102 to 150 s (the blade preset, 7 seeds) against 149 to 174 s with the leader
standing back (8 seeds); the budgets of `[companions]` in `budgets.toml` (45 to 300 s) are
unchanged. A fighting leader does part of the damage itself, so it passes `warden_leader`
less surely (the blade preset: 5 of 8; a new character, whose own damage is small: 7 or 8
of 8): the gates ask for the four steps and take whichever role's trial comes with them.

**The stand-in plays the ranged bodies as people would** (J8, 2026-12-24). Four changes in the
raider brain, for a leader who fights alone (companions and creatures play as they did):

- With a friend in the line of a shot it walks round the target to the nearest place with a
  clear one (`Fighter::lanes`; before, it stepped left or right at random until one opened).
- It shoots from 250 units instead of 380.
- A kit that mends (the Elder's focus) mends the worst hurt of its squad under 80% whenever the
  mend is ready, and shoots in between.
- It counts a post cleared when nothing has lived there for 6 s, also where it cannot see it. The
  Antechamber's post is a gallery: a leader below its edge walked round and round there until
  the creatures came back, in one run of six.

Median own part, and the runs of 100 that did what the Gate and the Warden ask (10 per mille,
or the last blow), before and after
(100 seeds a body, main `b1e54b4`; at the Warden, of the runs that felled him in 900 s):

| Body | Gate | Hall | Antechamber | Warden |
|---|---|---|---|---|
| Sorceress | 10.4% (87) → 30.9% (100) | 13.9% (95) → 19.4% (97) | 19.4% (83) → 27.4% (91) | 21.2% (96 of 96) → 27.9% (100 of 100) |
| Huntress | 5.9% (94) → 13.4% (99) | 8.7% (95) → 12.6% (100) | 13.6% (92) → 17.4% (96) | 7.1% (97 of 97) → 8.3% (99 of 99) |
| Veteran | 5.4% (82) → 9.0% (100) | 6.2% (96) → 9.1% (100) | 12.6% (77) → 15.8% (86) | 7.0% (98 of 98) → 8.8% (99 of 99) |
| Elder | 4.0% (96) → 11.4% (100) | 6.0% (96) → 13.6% (99) | 5.0% (91) → 9.1% (92) | 8.1% (93 of 93) → 12.5% (98 of 98) |

The four that close in play as they did and passed the Gate in 100 of 100. `cargo test --release
-p gm-ai --test dungeon -- --ignored every_starter` holds every stage at seven of
eight of the fights won, for every body, an Elder who only heals and two who only guard
(2026-12-25; until then the Gate and the Warden, for the eight who fight). In the Antechamber a ranged body still does nothing at all in 4 to 14 runs
of 100, because the squad is done in ten seconds: a reason to go on asking nothing there. (The
Sorceress's Attack is the staff's Firebolt, a shot: she was not swinging the staff, as the
paragraph above has it, but standing behind her squad.)

How long the whole dungeon takes such a leader (seconds, median; runs of 100 done within 600):
Sorceress 216 (100), Veteran 255 (99), Elder 265 (98), Huntress 265 (97), Brute 276 (94), Thief
284 (88), Soldier 292 (91), Whelp 308 (90). The long ones wiped at the Warden: the squad comes
back a body at a time, walks into him again within seconds, and seldom recovers.

### The valley's fights, measured (2026-12-27, package K11)

W6 4.8 asked whether a bound newcomer alone passes Monastery Valley's three fights: Orchard
Wood's camp (`orchard`: a shield-bearer and two cutthroats), Ridge Wood's (`ridge`: a sentinel
and two venomers on a shelf 3 m up) and the Captain at the Spring (`spring`). Measured offline
on the first build itself (`cargo test --release -p gm-ai --test valley -- --ignored
--nocapture`, `GM_LAND` the first build; the director on the land's tiles as a zone on land
runs it, the newcomer on tiles of its own as a bot walks them): a new character of each of the
eight bodies with its own weapon, every cell of its bar open and its Signature woken, played by
the raider brain from the fight's own goal, 8 seeds; a fight passes when it is won at its
first go. Passes of 8, the bodies in the order brute, veteran, soldier, huntress, sorceress,
elder, whelp, thief:

| Alone | As placed | One man fewer | The leader alone | The other leader |
|---|---|---|---|---|
| Orchard Wood | 4 0 0 1 7 3 0 0 | 4 2 0 3 8 6 0 0 | 8 7 0 8 8 8 0 0 | 0 0 0 0 0 0 0 0 |
| Ridge Wood | 0 0 0 0 0 0 0 0 | 0 0 0 0 0 0 0 0 | 0 0 0 1 6 1 0 0 | 0 0 0 0 2 0 0 0 |
| The Captain (500, 1.0, 250) | 0 0 0 0 0 0 0 0 | | | |

| Alone, three bandages drunk under half its health | As placed | One man fewer | The leader alone | The other leader |
|---|---|---|---|---|
| Orchard Wood | 8 3 0 3 8 3 0 0 | 8 6 2 8 8 7 0 0 | 8 8 7 8 8 8 0 2 | 2 0 0 0 2 0 0 0 |
| Ridge Wood | 0 0 0 0 0 0 0 0 | 0 0 0 0 1 0 0 0 | 8 3 6 6 8 4 0 0 | 0 0 0 0 6 0 0 0 |
| The Captain (500, 1.0, 250) | 3 0 0 0 6 0 0 0 | | | |

(A lone raider left a fight at 45% of its health so that its squad held it; alone that only
reset the camp, so one with no squad stays, `Raider::stays`, and drinks the first cell of its
item bar. The Soldier's sword lands about 7 a blow, 2 through a shield wall, against the
shield-bearer's 160: he loses a straight trade with the man alone; the Whelp passes nothing
anywhere.)

**Decided by the architect (2026-12-27): the valley's fights are a commander's with the squad
the valley lends**, W6 4.8's own fallback: the Dungeon's three (ironclad, mender, frostweaver:
its zone's recruits), no bandages, as the journey's measure. Passes of 8, median seconds engaged
to cleared:

| With the squad | Orchard Wood | Ridge Wood | The Captain (1,000, 1.5, 400) |
|---|---|---|---|
| Brute | 8, 26 | 8, 23.5 | 8, 136 |
| Veteran | 8, 23.5 | 8, 26.5 | 8, 105 |
| Soldier | 8, 30 | 8, 28 | 8, 152 |
| Huntress | 8, 31.5 | 8, 29.5 | 8, 121 |
| Sorceress | 8, 19 | 8, 24.5 | 8, 86 |
| Elder | 8, 34 | 8, 32 | 8, 106 |
| Whelp | 8, 44.5 | 8, 36 | 7, 199 |
| Thief | 8, 27 | 8, 25 | 7, 140 |

The camps stay as placed (14 to 132 s; the Sorceress's 19 at Orchard Wood is at the 20 s line
and left). The Captain's three numbers, the only ones tuned, with the squad (passes of 8, the
same order) and alone with three bandages: 500, 1.0, 250 (W6's): 8 for every body in 38 to 107
s, and alone the Brute 3 and the Sorceress 6; 1,000, 2.0, 400: 5 8 6 8 8 8 2 6; 1,500, 2.0,
400: 0 0 0 1 7 2 0 0; 750, 2.0, 300: 7 8 7 8 8 8 4 8; 800, 1.5, 300: 8 for every body, the
slowest 296 s; **1,000, 1.5, 400 (taken): 7 or 8 for every body in 76 to 206 s (the Warden's
line: 45 to 300), alone 0 for every body.** Rejected: one newcomer alone (W6's D5, turned down by
the measure: with three bandages no make-up of existing rows gets every body to 6 of 8); a camp
of one leader (the Whelp and the Thief still pass none); the valley's men made weaker (no number
of an existing row changes); W6's line for the Captain alone, "3 to 6 of 8": a boss one body
fells alone is no boss for four. The squad on land is not built yet (the land's zone refuses
`--squads`): the switch-over needs it. 2026-12-27 (package K15): built, lent in the valley only
(3.4). The measure asserts now: `cargo test -p gm-ai --test valley` runs one short test in the
suite (below, "The Captain with the lent squad, in the suite"); the sweep above stays ignored.

**The Captain with the lent squad, in the suite** (2026-12-27, package K15). The suite has no
first build (it is built, not committed), so the test plays the Captain's fight on a level ground
of two by two tiles that stands for his hollow (level, about 60 m across), with the Spring's goal
where the first build has it from his post (992 and 864 units off): the Soldier, the gate's body,
with the lent squad and no bandages, against the Captain as the content has him, seeds 1 to 6. It
asserts that the fight is won at its first go inside the Warden's line (45 to 300 s) in at least
4 of the 6. Measured on that ground (debug and release give the same fights): 5 of 6 (120, 158,
122, -, 140, 150 s; seed 4 lost with 5 deaths), 11 of the first 12 seeds (98 to 166 s), against
8 of 8 on the first build (132 to 185 s). With the Captain at 1,500, 2.0, 400 it fails: 0 of 6.
The six fights take about 35 s of the suite in a debug build. Rejected: four seeds and three won
(the ground's 3 of 4 is no margin); the first build in the suite (a land build in a test).

## 12. The tutorial dungeon

`assets/maps/src/dungeon.map`, generated by `gm-tools map gen-dungeon`
(`crates/gm-tools/src/dungeon.rs`). Since 2026-12-23 a staged descent: five
rooms from west to east, each 2 to 4 m lower than the last, joined by stairs, and a sixth for
the rite. The keys are the `gm_area`s'; every step has a `gm_goal` of its stage's key.
Since 2026-12-24 a room's area is also where a character whose stage it is not yet is held
(START.md 5, "In order"); the stairs between two rooms belong to none, so he is stopped at the foot
of the stair and sees into the room.

| Room | Floor | What it is |
|---|---|---|
| `threshold` | 0 | the camp and the entry: a campfire, daylight down the stair behind (the way out, goal `to:town`) |
| `gate` | -64 | a wall across the room with one portal 5 m wide, torches on it; the shield-bearer in its mouth |
| `hall` | -160 | six pillars, two overturned tables, four braziers, a cold grate; the pack |
| `antechamber` | -256 | 5 m low, green, a haze of its own; two venomers on a gallery 2 m up beside the way out, its steps at the north end; the shrine in an alcove behind a screen |
| `warden` | -384 | 36 by 30 m, six pillars, red fires, the dais with the way to the altar behind it |
| `altar_room` | -448 | the altar (`gm_altar`, goal `rite`), 1,120 u from the Warden's post: outside his leash (1,100) and his sight (900) |

2,819 nav nodes; the walk from the entry to the Warden is 4,089 u (3,928 before). From the
entry one sees through the portal into the Hall and no farther; the shrine is in sight of
neither venomer's post (`gm-ai/tests/maps.rs` holds both). What stands in the rooms are
models of `assets/scenery/scenery.toml` (`gm_prop`); until the client draws those, their
collider boxes are textured, so that what stops a body is seen (`SCENERY_IS_DRAWN` in the
generator). Rejected: the altar on the dais
(the Warden would respawn on whoever performs the rite); a flight up to the middle of the
gallery (it reads as the way on, which is the stair to the south, lit warm); its steps at the
south end (whoever backed away from the venomers went down the stair and woke the Warden: 5
of 32 offline runs; since, 2 of 32, in the last three seconds of the fight). Run
as a wild zone at 64 Hz with `--squads --recruits ironclad,mender,frostweaver
--arrive-at-entry`. The first three encounters are steps of the ladder (SKILLS.md 5): each
passes a trial, none drops loot, and all respawn after 600 s, so a party's first attempts
at the Warden are not taken in the back.

- **The gate** (encounter `gate`, 2026-10-22): a `shieldbearer` in the mouth of the portal
  (striker, Ground; mace, Shield Bash, Shield wall; 160 health). Its shield takes what comes
  at its face; it swings into an opening, or after two seconds of waiting. Opens the trick.
  (Until 2026-10-22 the gate was two sentinels in the hall; they stay in the content.)
- **The hall** (encounter `hall`): three `cutthroat`s (infiltrator, Air; dagger, Throwing
  Knife, Dash; 60 health). Opens the spell.
- **The antechamber** (encounter `antechamber`): two `venomer`s on the gallery (caster, Grass;
  Venom Thorn: a bleed of 1 a second for 12 s, three deep; 50 health). The shrine below them
  (`E`) washes it off, out of their sight.
- **Resting.** After a post falls the raider sits until the wounds it is shown close, for 15
  to 60 s. It gets up at once when another leader of its party has gone on (is not sitting, and
  is 256 u nearer to the next post; 2027-01-01, TB-250): with doors that open when one person
  asks, it sat in the Hall, mostly whole, while its mate went down and won the Antechamber in 8
  to 14 s. A companion sits whenever its commander does and nothing is to be fought. HP and
  MP come back only while sitting (SKILLS.md 2). A raider that fights leaves a fight at 45%
  of its health, sits out of sight and comes back at 80%; and once it has washed it sits at
  the post it won, not at the shrine, where its squad would keep the next one from it.
- **The Warden** (encounter `warden`, boss): colossus, plate, Ground; 7,500 health, stagger
  threshold 400. Slash is halved by its plate and Electric by its ground; Blunt, Water and
  Grass are what a party should bring, which is the matrix lesson of the tutorial.
  - `maul` (creature): a 120° frontal arc, 125 u reach (96 until he was drawn 1.3 times
    his size, section 15), 550 ms windup, 55 blunt through magic
    shields, heavy knockback, one every 2 s; cleaves everything in front. Stand behind it,
    or block it.
  - `quake` (creature): after a 300 ms cast, a circle of 150 u appears under whatever it aims
    at within 700 u and breaks 1,300 ms later for 70 ground; the circle is an area entity, so
    everyone sees it. Walk out.
  - `stone_throw` and `stomp` from the player content, for whoever stands far or crowds it.
  - Loot: 3 components; `standard` core/iron, frame/ash, catalyst/basalt; `top`
    core/dragonbone, frame/whalebone (shard/boss_scale until 2026-10-16: the shard layer went, GEAR.md 6), catalyst/basalt; 2 silver, the whole party's (30 until 2026-12-24: the owner's scale, ECONOMY.md 12.1). Respawns after 120 s.

Two abilities and one build join the player content for the healer the dungeon needs, and
one for the leader (MATRIX.md 10 bands):

- `mend` (secondary, 4): a dart that deals nothing and puts Regen 20/s for 3 s on whoever it
  hits, friend or foe. No homing: a healer aims.
- `sanctuary` (active, 10): a circle of 140 u placed where the caster aims (within 500 u)
  for 6 s: Regen 12/s on every body in it.
- `mender` preset: caster, cloth, Electric; staff, mend, brace; sanctuary, haste, thunderclap.
- `captain` preset: striker, mail, Water; sword, crossbow, parry; war_standard, dash (cut
  2026-10-09, MATRIX.md 15: the war standard is an active any build slots).

Two vocabulary rules make them possible (VOCABULARY.md 4, MATRIX.md 7):

- **`Origin::Aim { range }`** replaces the placeholder `Origin::Target`: the first body or
  world surface along the actor's view ray within `range`, dropped to the ground (under a
  body: its feet; with nothing in the way: the point at `range`). Current positions, no
  rewind: what is placed is a spot on the floor. Nothing homes: the area stays where it was
  put. Only an `AreaEffect` step may use it.
- **A packet of amount 0 is not an attack**: it deals no damage, no knockback, no stagger,
  is not blocked, parried or evaded and interrupts nothing; only its triggers land.

## 13. Wire and hub changes

Protocol version byte **3** (PROTOCOL.md 14):

- Input: button bit 11 is `command`.
- Snapshot: `health` is sent for the own entity, for the viewer's party and for creatures;
  animation state 12 is `command`; own-entity flag bit 7 is `commanding`; an area's spawn
  record carries one more bit, `harmful` (it deals damage or puts a status on who stands in
  it that is not a boon: what its look says). A commander's own companions are always sent;
  in the stance, squad sight (5.2).
- Control: `Order`, `OrderRefused`, `Squad(Vec<SquadEntry>)` (to the commander, on change:
  id, name, role, order, maximum health, recruit or hire; since v42 what it does now, as its
  mind has it: `Companion::doing`, PROTOCOL.md 48, LOOK.md 3.1), `Encounter`, `Loot`, `Trial`;
  `PlayerEntry` and `PlayerInfo` carry `kind`: human, companion of an owner, or creature of a
  definition.
- Content pack: `creatures`, `trials`; abilities carry `squad` and `creature`.

Hub v1.3 (HUB.md 3):

- `ZoneHello.requires`; `Enter`/`Handoff` answer `Locked(trial names)`.
- `Claimed.squad` (active hires, at most the capacity of the claimed build: hire id,
  avatar, name, build, model while active, expiry); `HubNotice::HireEnded { hirer, hire }`.
- `HubRequest::Trial { character, trial, secs }` from a zone; `HubRequest::Trials { session,
  character }` answers what a character has passed, with its best times.
- `EconOp::Squad`, `EconOp::Dismiss { hire }`; `EconReply::Tavern` entries carry the name and
  the build (the tavern list shows roles); `Hire` enforces the capacity.
- Migration 0005: `hires.ended`, `trials (character_id, trial, passed_at, zone, secs)`.

## 14. Budgets, acceptance and what was measured (PLAN.md 11.8 Phase 7)

`budgets.toml [companions]`, gated by `scripts/check-dungeon.sh` on the reference machine
(Ryzen 7 4800U; bots on the same machine):

| Budget | Value | Measured 2026-10-01 |
|---|---|---|
| Mind time, mean per mind per tick | ≤ 25 µs | 3.9–6.5 µs with 51 minds; 6.7–14 µs in a zone of one squad (cold caches between ticks); 0.35 µs back to back offline |
| Nav grid build, per map | ≤ 500 ms | dungeon 2,677 nodes in 5.6–14 ms (2,819 since 2026-12-23); arena 4,586 in 14 ms; town 3,120 in 7 ms |
| Zone tick p99 with 16 humans, 48 companions and the dungeon's creatures | ≤ 4 ms | 1.8–2.4 ms (mean 1.2–1.8 ms), no overrun |
| A tick's own processor time (`own_us_max`, `own_overruns`; 2026-12-24) | ≤ 15.6 ms, no tick over | by the wall one tick in 78 nightly legs was over, on a runner that had been elsewhere: one a leg is let pass, with the zone's line `a tick overran` saying which and where |
| Zone → client | under `[net] max_bytes_per_player_s` (30,720) | 4.7–5.1 kB/s for one squad in the Warden fight; 17.9 kB/s mean, 19.3 kB/s worst with 67 bodies in the dungeon |
| The Warden, engaged to dead, reference squad | 45–300 s | offline 94–126 s over 8 seeds; over the protocol 82–130 s over 24 runs; through the hub 97–215 s over 5 runs (the slow ones are fights in which the damage dealer fell early: a tank and a healer grind the Warden down, and one offline run perturbed by a code change took 488 s that way; the trial's 300 s then say no) |
| Unexplained corrections of the human | under 1 per 10 s (PROTOCOL.md 9) | 0 in every run but one (1 in 60 s for one of 16 leaders) |
| Client in the tactical viewport | `[client]` budgets | 5,400–7,300 fps headless at 1280×720 on the reference iGPU, 120 MB peak RSS, 2 draw calls without bodies |

**What the minds ask of the map** (2026-12-26). Two places asked too often, and both are cured
without a companion doing anything else than before:

- *Whether a place by him shuts a narrow way* (4.1) was asked of every place, by each of the squad,
  eight times a second, for as long as he stood: up to 224 sweeps a place beside a wall. Since the
  dungeon has doors every raid stands at one, and a mind's worst five seconds went from 13–19 µs
  to 30–37. The answer hangs on the spot and the walls alone, so each keeps it a place, for as long
  as the place is on the same spot to the bit and the boxes of the doors and chests are the same
  (`Ways` in `companion.rs`, `CollisionWorld::fixture_boxes`). In a test's room, beside a wall, a squad of
  three round one who stands asks 784 sweeps a second for 6,256.
- *Companions that came in one tick looked for their places in one tick*, and so for ever after:
  48 of sixteen leaders, and that tick took 10 to 22 ms of the zone's own time, of 15.6. Six look in
  one tick now and the others in the next (`director::LOOKS`; an eighth of them where there are
  more than 48), so in a crowd one stands up to an eighth of a second before it looks.

455 seeded raids (`gm-ai/tests/dungeon.rs`, `skirmish.rs`, `party.rs`, one leader and two) are the
same before and after, every body's place, speed, view and health at every tick.
Rejected: the first look at `tick + id % 8`. It cures the crowd as well, but it moves the first look
of every companion, of a lone squad too: 434 of the 455 raids took another course. Two squads are
never held up by turns.

| Sixteen leaders, five runs a side in turn (i5-6300HQ) | before | after |
|---|---|---|
| own work of the worst tick, ms: mean (worst) | 15.0 (21.6) | 5.8 (7.5) |
| ticks whose own work was over a tick, in five runs | 3 | 0 |
| p99 of the worst window, µs | 6,340 | 5,611 |
| a tick's mean, µs | 2,768 | 2,726 |

| A raid through the hub, ten raids a side, side by side (i5-9500T) | before | after |
|---|---|---|
| a mind's worst five seconds, µs: mean (worst) | 29.7 (34.0) | 16.6 (19.8) |
| raids over the 25 µs asked | 8 of 10 | 0 of 10 |
| a mind over the whole raid, µs | 10.4 | 9.4 |

The minds' line of the gate is a time on the wall, the machine's as much as the game's: it is a
verdict on the processor `budgets.toml` names (`mind_machine`) and in CI, and only said elsewhere;
and `--online` reads it of both its raids (it looked at the first alone).

**Acceptance**: one player and three hired avatars clear the tutorial dungeon. Four steps,
all green:

1. *Offline* (`crates/gm-ai/tests/dungeon.rs`, no network, 0.7 s for 8 seeds in release): a
   body driven by the raider brain with the reference squad (ironclad, mender, frostweaver)
   on the real map and content clears the gate and the Warden on **8 of 8 seeds** in
   141–270 s, one reset in all (a friendly shard hit the tank at 89 health), 0–3 party
   deaths; the drop is `core/iron, frame/ash, catalyst/basalt` and 30 silver (copper, before Phase 14; 2 silver since 2026-12-24) to the one
   human; `warden_leader` passes with 100% of the damage under orders and the other three
   trials fail as they must for a leader who stood back. Without a healer, and with three
   blades, the Warden is not beaten in ten minutes on any of 3 seeds each (8–28 resets).
   On open ground (`tests/skirmish.rs`) a leader who fights beside the squad and a squad
   round an infiltrator also clear.
2. *Over the protocol* (`crates/gm-server/tests/dungeon.rs`, simulated network, 150 ms round
   trip, 3% loss): a headless client that knows only its snapshots and control messages
   walks in, takes the stance, orders its recruits and clears: **24 of 24 runs** in
   121–229 s, the leader's trial passed in all, 5.3 kB/s down. The runs are not bit-for-bit
   repeatable (QUIC draws its own random numbers), which is why 24 were run.
3. *Through the hub* (`crates/gm-server/tests/companions.rs` with `GM_TEST_DATABASE_URL`,
   real time, about three minutes): three accounts list an ironclad, a mender and a
   frostweaver at 100 silver; the leader finds the gated zone `Locked`, hires the three (300
   silver leave it, 90 burn, 70 reach each owner), enters with them (the squad is the three
   hires by name; the zone's recruits get no slot) and clears in 155 s; the database holds
   the three components and 30 silver (2 since 2026-12-24) for the leader, nothing for the avatars, the trial
   with its time, and a sound ledger; the gated zone lets it in; an owner who then plays
   its avatar ends that hire without a refund. `scripts/check-dungeon.sh --online` does the
   same with the real binaries and no help from a test: a first clear with recruits pays
   for the three hires of the second.
   **A raid that loses a try** (2026-12-25; the nightly lane had one that felled the Warden in
   the last seconds of its 690, three lost tries behind it, and was called unfinished). Offline,
   1,600 raids of seven leaders (the blade, who orders; six starters, who give none), fifteen
   minutes each: 170 lose a try at the Warden, of 400 each the Soldier 92, the blade 46, the
   Huntress 38, the Elder 12. The leader went back in at once, hurt and with whoever had risen
   first, and lost the second try in 70 of 170; since then he sits out of sight till the whole
   squad stands by him and is well, a minute at most, as a person would: 49 of 169, and raids
   not done in the time 11 for 19. The first try is the same to the bit. The raids over real time
   have 1200 s (`companions.rs`, `dungeon.rs`), a visit in the journey gate 900. Tried and left
   out: leaving the fight at three fifths of his health and coming back whole, which helps the
   Soldier (72 for 92) and the blade (27 for 46) and costs the Veteran (19 for 9 of 200).
4. *Seen*: the windowed client on a virtual display with a software adapter, driven by
   real key and mouse events: Tab into the tactical viewport, a companion selected with a
   key and sent to a point with a right click, the squad sent into the dark of the gate
   room and the room appearing as they see it, two right clicks on the sentinels (the tank
   on one, the rest on the other), the gate cleared in 14 s. The HUD showed the squad, the
   orders, the sentinel's bar, the mender's sanctuary in green and the reset and clear
   messages.

### Sixteen lent squads in the valley (2026-12-27, package K15)

`crates/gm-ai/tests/land_minds_cost.rs`, `sixteen_lent_squads_in_the_valley` (ignored; `GM_LAND`
the first build): sixteen bound Soldiers with the Dungeon's three, six at Orchard Wood's goal,
five at Ridge Wood's, five at the Spring's, each played by the raider brain, against every post
of the valley's zone: 23 posts, 71 minds, 87 bodies. Counted a tick: the director (its tiles'
renewal, the minds' pre- and post-step) and the zone's step; 120 s, release, a machine of 32
threads at load 12 to 17 (not the `mind_machine`). The posts' tiles: 5 (5.7 MB), 1.3 to 1.7 s at
the start; held at the end 17 tiles, 18.1 MB. The three fights were cleared in 8 to 37 s.

| A tick | Mean | p99 | Most | A mind, mean / the worst 5 s |
|---|---|---|---|---|
| the director, all ticks | 612 to 614 us | 3,183 to 3,194 | 300 to 388 ms | 8.6 / 68 to 84 us |
| the director, the 12 ticks that built a tile left out | 199 us | 2,499 | 5.1 ms | 2.8 / 9.6 us |
| the zone's step | 138 to 153 us | 310 to 335 | 0.5 to 4.3 ms | |
| both | 750 to 767 us | 3,290 to 3,357 | 300 to 388 ms | |

**Over its line: `max_mind_us` (25 a mind, the worst five seconds)**, by the tiles the
commanders' holds build at the renewals inside the tick (round each commander as far as a
`MoveTo` reaches; one tile a renewal, 158 to 388 ms each, twelve in the run). Without them the
minds are a third of the line. `max_tick_p99_us` (4,000) holds, the most does not: a tick of
158 to 388 ms is a stall for every player of the zone. Told to the architect before anything
changed; decided the same day: WORLD.md 7's proposal (3), tiles built off the tick's thread, is
the next package, and the switch-over waits for it (until then no land on `main` lends).
Rejected: holding the valley's tiles from the start (about 120 tiles, 250 MB); a smaller hold
alone (fewer builds, each still a stall). 2026-12-27 (package K16): built; the measure again,
with sixteen commanders and with sixty-four, and how often a renewal waits for its build: the
next part.

### The tiles off the tick's thread, measured (2026-12-27, package K16)

The same measure (`land_minds_cost.rs`, `sixteen_lent_squads_in_the_valley`, and beside it
`sixty_four_lent_squads_in_the_valley`: 22, 21 and 21 commanders at the three goals, eight to a
ring), now **at a zone's pace**, a tick every 1/64 s; K15's ran its ticks back to back, and
then a second of the zone is some 60 ms of the clock, shorter than a tile's build, so that every
renewal waited for the worker (12 of 12 with sixteen, up to 201 ms; `GM_PACE=0`). Before: the
same tree with the renewals' tiles built on the tick's thread (`GM_TILES_INLINE=1`: the same
twelve tiles, each a renewal later than before K16, at the same cost). 120 s each, release, a
Ryzen 9 9950X of 32 threads at load 15 falling to 4; one run a side.

| A tick, 120 s | 16, before | 16, after | 64, before | 64, after |
|---|---|---|---|---|
| the director, mean / p99 | 699 / 3,318 us | 348 / 3,211 us | 1,748 / 4,252 us | 1,408 / 3,905 us |
| a mind, the worst 5 s (`max_mind_us` 25) | 66.6 us | **11.9 us** | 25.0 us | 9.6 us |
| director + step, p99 (`max_tick_p99_us` 4,000) | 3,492 us | 3,392 us | 5,149 us | 4,705 us |
| the worst single tick | 429 ms | 9.3 ms | 244 ms | 7.0 ms |
| the renewals' ticks: the most, and those over 5 ms | 428 ms, 13 | 2.7 ms, 0 | 243 ms, 12 | 3.2 ms, 0 |
| renewals that waited for the worker | | 0 of 120 | | 0 of 120 |

Sixteen: 71 minds, 87 bodies; sixty-four: 215 minds, 279 bodies; both build the same 12 tiles
in 120 s (the commanders stand at the same three goals), 17 held at the end (18.1 MB).
**`max_mind_us` holds with sixteen** (11.9 of 25; the tiles took it to 66.6). The worst tick of
sixteen after (9.3 ms) is not a renewal's: no renewal tick passed 2.7 ms. **No renewal waited**
at a zone's pace with either: a wait needs a job of more than a second on the worker, a tile and
four rebuilds or more (a tile is 0.14 to 0.23 s here), or a machine that gives the worker less
than a fifth of a core; the back-to-back run shows what a wait then costs (the build less the
time to the next renewal). So the next cure (two renewals, a build in steps) is not proposed.
**Sixty-four commanders pass `max_tick_p99_us`** with or without the tiles (4,705 and 5,149 us):
279 bodies are more than the line's 16 humans and 48 companions, the zone's step alone 1,353 at
its p99. The architect, the same day: the valley lends at most 32 squads at once on the
journey's stack (`--lend-most`, 3.4). **Thirty-two** (`thirty_two_lent_squads_in_the_valley`:
11, 11 and 10 commanders; 119 minds, 151 bodies), after, at load 12 falling to 4: the director
a tick 719 us mean and 3,303 at its p99, a mind 9.9 us the worst 5 s, director + step 3,660 us
at the p99 (under 4,000), the worst tick 8.2 ms, no renewal tick over 1.9 ms, no wait.

## 15. Deliberately absent

No taunt, no threat meter on the wire, no enrage timer (PLAN.md 1.2), no boss immunity
phases, no scripted boss choreography outside its kit, no homing heals, no resurrection, no
instanced copies of a dungeon (a zone is a process; two parties in
the same dungeon contest the same Warden, and the split of section 10 settles it), no
companion in the town, no orders outside the stance, no order that names a human, no map
view, no creature larger than a colossus.

**Amended 2026-12-24 (CH-11; the director, 2026-12-23: "bosses only").** A `boss` may be
larger than its frame: `scale` on its row (CONTENT.md 3.2). The Warden is 1.3: drawn that
much larger about his feet with his maul, and hit as large (the hit capsule and its rewind:
18 by 60 units become 23.4 by 78). He is still a colossus to the map: the hull he walks in
is the frame's, so there is no doorway rule, and where he can go within his leash (the
Chamber, the broad stair, the Antechamber, the passage behind the dais: `gm-tools`
`dungeon.rs`) the lowest ceiling is 160 units over the floor and the narrowest opening 192
wide, against the 89 he stands to his crest and the 47 of his shoulder plates. His drawn
shoulders overhang his hull by 7 units a side: against a wall they are in it by that much.
Every other creature is refused a `scale`.

His **maul** grew with him: `reach` 96 to 125 and `half_height` 48 to 62 (both times
1.3), because the arm and the maul's head, which swept 79 to 91 units from his middle at
his model's size, sweep 103 to 118 at 1.3 (the rig's and the prop's own lengths), and a
blow must not pass through somebody it does not hit. Quake, stomp and the thrown stone are
areas and a missile with sizes of their own, and are as they were. What it did to the
fight, on the raid of `scripts/check-dungeon.sh` over the protocol (a real zone, a leader
of the `blade` preset with the three recruits; the Warden engaged to dead, the lane's
budget 45 to 300 s), eight runs each on one build, the three variants side by side:

| | cleared | the Warden's fall, s | median |
|---|---|---|---|
| main (b1e54b4): 1.0, reach 96 | 7 of 8 | 150 to 176 | 168 |
| 1.3, reach 96 | 7 of 8 | 146 to 178 | 160 |
| 1.3, reach 125 (as shipped) | 7 of 8 | 146 to 167 | 157 |

In each variant one raid of the eight wiped once and did not finish inside its 420 s (the
same as main's: it is the raid's own spread, not the Warden's size). The same three before
main had the squad's new follow places (ten runs each): 9 of 10 in 143 to 177 s, 8 of 10 in
141 to 172 s, 10 of 10 in 150 to 179 s. A larger target is hit a little more easily and a
longer maul reaches a little farther, and the two are lost in the spread.

## 16. Proposed numbers and review log

**Proposed (director to confirm):** squad of 3, 5 with `war_standard` at 10 points; the
stance's 400 ms; the mind limits of 2.3; sight 1,400 u; the threat rule (half for blocked
blows and for healing, 5%/s decay, 30%/10% to switch, nearness times 3 in reach); the reset
after 15 s without damage; recruits in the tutorial zone only; the four Warden trials and
their thresholds; the Warden's 7,500 health, its kit and one maul every 2 s; the sentinels'
420 health; respawns of 120 s (the Warden) and 600 s (the gate); creature health on the wire
(a boss bar; the alternative is to show creatures' health to nobody); `Attack` orders naming
any body; the 5 s before a party is out and the 15 minute cap on an encounter; one copy of
an avatar per squad; dungeons put every arrival at their entry; whether an area harms is on
the wire.

**Numbers the fights set, not this document.** The first draft's Warden (9,000 health, then
14,000, a maul every 1.4 s) could not be sustained by the reference squad: a shield spends
12 stamina a block against about 4 regained between blows. At 7,500 health and a maul every
2 s the squad wins on every seed and a squad without a healer or a tank never does. The
sentinels kept their 420 health: what lost the gate was not their numbers but the squad's
opening (the healer or the damage dealer walked into both crossbows first) and a tank stuck
behind its own kneeling commander; with the heavy going in first, the others waiting out of
sight and bodies walked round, the gate went from 16 of 24 clean attempts to 23 of 24.

**Still open, found by this phase.** How often a boss may be farmed (the Warden respawns
120 s after it falls; PLAN.md 6 keeps a daily cap only "as a bot-farm brake" and asks to
revisit it after load testing) is not decided here. Party invitations between humans are not
built: the ledger, the split and the trials take any number of humans, but a party is one
human and its squad until the HUD can invite.

**One consequence of PLAN.md 5.2 the director should know.** The plan says the boss resets
when the aggro-holding party is wiped. Taken literally, a second party can ruin a first
party's attempt by stealing the top of the threat table and dying on purpose. Section 9
keeps the plan's intent (nobody finishes what a wiped party softened; wiped = 0) without that
lever: a party that goes out takes its own damage with it and nothing else.

**2026-10-01, v1 draft reviewed by Gemini 3.1 Pro** (independent review before
implementation; verdicts are ours):
- Accepted: the dead of one party could be held hostage by a kiter of another (the dead now
  wait for their own party only, and an encounter ends after 15 minutes whatever happens);
  squad sight lasted through the 400 ms of standing up, so a tap bought sight for free (the
  grants now need the button held); a `MoveTo` to a point with no way to it was undefined
  (refused when the nav grid has no path); a hire could expire or be taken back in the middle
  of a boss fight (deferred to the end of the encounter); `Origin::Aim` with nothing in the way
  was undefined (the point at `range`, dropped); the tank lens could be padded by standing in
  telegraphs (blows only) and the command lens by spamming orders (now the damage done under
  an `Attack` order on that target, no order count); 9,000 health dies in about 36 s to the
  reference party by its arithmetic, under the 45 s floor (the number in section 12 is set by
  the offline acceptance run, not by this document).
- Corrected, not as proposed: "reset only when no party remains" would let a second party
  finish a boss the first one softened and died to, which PLAN.md 5.2 forbids; the reverse
  (the plan's literal rule) lets a second party reset the first one's attempt by dying.
  Section 9 now undoes exactly the damage of the party that went out.
- Accepted in substance: line-of-sight traces for every body in range were said to break the
  budget (63 traces per decision). At the measured 140 ns per point trace they would not, but
  there is no reason to pay for them: candidates are tested lazily in order of preference.
- Rejected: rewinding a mind's swings by the interpolation delay "so players are not hit
  after dodging on their screen". It is backwards: a rewound swing lands where the target
  *was*, which is exactly the hit after the dodge; resolving at the server's present is the
  kindest a server can be to a target (section 2.1 says so now, with the windup rule).

**2026-10-01, implementation reviewed by Gemini 3.1 Pro** (the contract, `gm-ai`, the ledger
and the trial code in full, and the diff of every file the phase changed; verdicts are ours):
- Accepted: a `MoveTo` to a place without a way ran a whole A* over the map for every
  addressed companion, eight times a second per client (the nav grid now numbers its
  strongly connected components when it is built and tabulates which leads to which: "is
  there a way" is two lookups, also for a mind that wants to go where it cannot, and a
  search is capped at 200,000 nodes on a map too broken up to tabulate); a human who left
  the zone before the kill was still split a share that then went to nobody (it is no
  member any more); a creature with a reach of 400 u would divide by zero in the threat
  weighting (clamped).
- Wrong as stated, and it found a real gap: "the second character's coin fails on the
  duplicate reference". There was no such constraint: the section above *claimed* that the
  kill's id stops a second payment and nothing enforced it, and a grant whose answer was
  lost was simply lost. A kill is now one `GrantKill` transaction that claims `(zone,
  reference)` first, and the zone repeats it until answered.
- Already covered by the code: the mover's own box for the "walk out of a body" rule is
  taken before every frame, not once per tick, on the server as on the client.
- Rejected: crediting healing only inside the healer's own party, against "farming credit"
  off a party that keeps leaving and coming back. The healing lens is a share of all
  credited healing, capped by what the creatures dealt: a sole healer already has all of
  it after one dart, and what makes the mender's trial hard is that nobody may die. Two
  friends are two parties until invitations exist, and healing a friend's tank is healing.

**Found by running it, not by reading it** (each has a test or a gate now):
- A commander who was not told that an order had ended by itself (5.3) led half its fights
  without orders: 5 of 24 simulated-network kills at 50–60% under orders.
- A client-side leader took "not shown to me" for "dead" and swapped the squad's targets
  mid-fight; and judged a post cleared from a room away, where an empty view proves nothing.
- Two bodies in one place held each other for good. A crowded spawn (ten spawn points, 64
  bodies arriving in one tick) put two leaders in each other. So had the swarm since
  Phase 4: a spawn point offered 9 places, a team of 100 in the arena has 8 points and so
  72 places, and a bot that found none was put inside a body. How many stood stuck was not
  counted; with the fix the same swarm lands 40% more hits (737–988 in a run against
  485–698 before). A body that begins a step inside another is no longer held by it
  (`Composite::own`, both sides of the wire) and a spawn point offers 25 places. The extra
  fighting cost the simulation a millisecond (2.7–3.3 to 3.8–4.1 ms with 200 bots, the gate
  at 7.2–7.9 of its 8 ms) until sweeps against bodies got a grid (`BodyGrid`, bit-identical
  to walking the list: 9,600 sweeps compared): 200 bots now take 5.3–6.1 ms a tick, the
  simulation 1.4–1.6 ms of it.
- The online gate's second run began at the Warden's feet, because the leader had logged
  out there (3.1, `--arrive-at-entry`).
- One swarm run of seventeen lost a bot in its first second (199 of 200 played); it did not
  happen again in sixteen more and its cause is not known.
