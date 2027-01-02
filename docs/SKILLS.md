# Skills rework: the plan

Spec: the director's page "Skill Rework Proposal" v5, 2026-10-22
(https://claude.ai/artifact/NWu6LLTW7dENuCFtqTq8qi). Five steps, one PR each; a merged
step ships to the LAN stack. Numbers are the page's; what a step measures goes in
MATRIX.md 24.

## 1. Fixes

- Timers in the zone's rate. The stamina pause after a spend, the leap's lift, Freeze and
  the Chill immunity were counted in 64 Hz ticks in every zone: the pause lasted 3.25 s in
  the 20 Hz town. `tick::ms_ticks(ms, dt)`; `Statuses::apply` takes `dt`.
- Taunt: the taunter's threat is set once, to the top of the table times the switch margin.
  It was added every frame of the mind (64 a second in the dungeon, 20 in the town).
- Bows: 2 ST a draw, 3 a span, as before PR 71.
- Tests: a parry pauses ST for 1 s at 20 and at 64 Hz; Freeze lasts 1 s at both; a taunt
  leaves the taunter on top by the margin.

## 2. Rest

Core:
- `buttons::SIT` takes the unused `INTERACT` bit. `Mover.seat`: up, down since a tick, or
  rising until one. A SIT press on the ground, out of a script, a guard, a dash and an item
  use, sits. The next SIT press, a move, a jump, a crouch, a blow, a skill, the guard, an
  item, a reload or the command stance stands the body up over `STAND_MS` (500), doing
  nothing meanwhile. Stagger, Shock,
  Knockdown and Launched stand it at once; the mover reads them from its statuses, so the
  prediction follows the server's.
- Seated: no movement, no activation, no guard. Hits land in full as they do today on a body
  that neither guards nor dodges.
- `Derived`: `stamina_regen` 0.5 + 0.03·AGI standing; `rest_stamina` 1 + 0.06·AGI,
  `rest_focus` 0.3 + 0.03·SPR, `rest_health` 1 + 0.04·CON. Resting is seated for
  `REST_MS` (3000). Standing regenerates ST only. Damage does not restart the rest.
- HP is the zone's: `Player.rest_hp` gathers `rest_health·dt` while resting and adds whole
  points. No `Healed` event, so no healing threat.
- `anim::SIT` (16) while seated: snapshots carry it, no new flag. Since 2026-12-25 `anim::RISE`
  (17) for the `STAND_MS` it gets up in; `anim::sits` is what a rule asks (both are seated). How
  it looks: LOOK.md 13.15.

Net: PROTOCOL 33. AI: `Body.seated`; a seated body's threat gets no proximity weight.
Client: Insert and Z hold SIT; a touch button; a seated pose; the C sheet shows the
standing and resting rates.

Tests: sitting and standing, the rest's delay and rates, damage keeps the rest, a stagger
ends it, the rising lock, HP on the zone, no threat from it, the AI weight.

### 2.1 A rest the party shares deepens (2026-12-26)

Josip: "When player and all party members sit, the regeneration should exponentionally
increase".

- The rest of section 2 is the rest's own rate, and stays what one sitter gets while
  somebody of the party is on its feet.
- **Shared**: the body rests, every other person of its party in the zone rests (a
  companion is not asked, nor one who is down or on its way out of the zone), and the body
  neither dealt nor took damage in the last `REST_MS`. Somebody with no party is all of
  its party. A creature has no party and no shared rest.
- **Deep**: for the first `REST_DEEP_MS` (5 s) a shared rest gives the rest's own. From
  then on it gives twice as much every `REST_DOUBLE_MS` (5 s), up to `REST_DEEPEST` (16)
  times: `deep_rest(secs) = min(2^((secs - 5) / 5), 16)`, HP, ST and MP alike. Sixteen
  times is reached 25 s into the shared rest, 28 s after sitting down.
- One of the party getting up, or damage (a bleed's pulse too), sets the shared time back
  to nothing: the rest goes on at its own rate (damage does not end a rest, as before) and
  deepens again from the start.
- Core: `Player::rest_shared` (seconds), `Player::rest` in the zone; the zone's step asks
  each tick which parties have a person who does not rest. The mover gives ST and MP the
  rest's own rate, which a client predicts; what the depth adds (`Mover::deepen`) is the
  zone's, as HP is. No change on the wire.
- Client (2027-01-01: the director saw the bars fill "erratically, especially when
  shifts to faster replenish"): it forecasts the depth with the zone's own rule, as of a rest
  nothing disturbs, begun anew `REST_MS` after a wound. Until then it knew only the rest's own
  rate, and took the remainder once it was a whole point behind: a leap of 1.4 MP of 9. Who
  of the party stands, and a fight between people, it is not told: where the zone's words put
  ST or MP right by more than 0.75 of a point one way, the forecast starts the five seconds
  over, or has the rest 1.25 s deeper (`ClientState::weigh_gifts`). The bars: LOOK.md 3.1.
- The sheet's line of "Health while resting" says it: "Sit for three seconds and health
  returns, faster the longer your whole party rests."

The numbers are the director's (five seconds, twice, sixteen times): Josip's word is
"exponentially", and they are constants in `gm-core/src/sim/mod.rs`.

Tests (`gm-core`, `sim::tests`): the curve; alone, the first five seconds at the rest's own
rate and the next ten at 21.6 seconds' worth; two of a party, one standing (nothing shared
in 20 s), then both resting, a companion and a stranger beside them not asked, and one
getting up; a bleed takes the depth and keeps the rest.

Open: members of the party in another zone are not known to this one; nothing on the HUD
says how deep the rest is; whether a town should rest differently (Josip's tenth note) and
what a fight between players does to it (his seventeenth).

### 2.2 Friendly ground: a town rests a body on its feet (2026-12-26)

Josip: "When in towns, or other friendly areas, the regeneration can happen, but linear
and while not sitting also".

- **On friendly ground** a body that does not rest (on its feet, walking, or seated for
  less than `REST_MS`) has the rest's own rate all the same: `rest_health` and `rest_focus`
  a second, and ST up to `rest_stamina` (the mover gives the standing rate, the zone what
  the rest's is more). Linear: it is never deep (2.1), since the depth is of a rest. Not
  while the body dealt or took damage in the last `REST_MS`: the Yard's fights are fights.
- A rest on friendly ground is a rest as anywhere, and deepens as anywhere when the party
  shares it. (The director's reading of "but linear": what is linear is what comes on
  one's feet. If a town is to have no deep rest at all, it is one condition more.)
- **Where it is**:
  1. a whole zone, by its keeper's word: `ZoneConfig::friendly`, `gm-server --friendly` or
     `--no-friendly`. Unsaid, a zone at the town's rate (`--hz 20`, `TickRate::TOWN`) is:
     every town of today's stacks is started so, and no other zone is;
  2. a place of any map: a `gm_area` with `friendly "1"` (`gm_bsp::Area::friendly`);
  3. a zone of a land: `gm_friendly "1"` among its air's keys (WORLD.md 2.4).
  No map and no land says 2 or 3 yet: they are for whoever builds a camp, an inn or a
  village.
- Core: `Player::friendly`, set by `Zone::set_friendly`; the server tells it once a second
  for every person (`Run::friendly_ground`, `ZoneWorld::friendly_at`). A companion and a
  creature are not told, and have none. On the wire nothing changed: HP is the zone's. Since
  2027-01-01 a client forecasts the ST and MP (`Mover::soothe`): it takes a zone at the
  town's rate for friendly and no other, until the zone's words say otherwise.
- The sheet says it: "Mana returns while you sit; in a town also on your feet."

Tests: `gm-core` (twenty seconds on one's feet, ten of them walking, give the rest's own
rate and no depth; a bleed holds it until three seconds after its last pulse; off the
ground nothing but stamina), `gm-bsp` (the area's key), `gm-server` (the area that says
so).

Open: nothing on the HUD says that the ground is friendly; a person is told a second late
at most; whether the Arena's lobby or a dungeon's gate should be friendly.

### 2.3 A fight between people takes the depth for five minutes (2026-12-26)

Josip: "The exponential regeneratin is off when engaging in pvp and up to 5 min after last
pvp action".

- **A fight between people** is damage between two bodies that clients drive: a blow, a
  bolt, an area's pulse or a status's pulse of one person on another (`Driver::Client` on
  both sides; a companion, a hired copy and a creature are minds' and do not count, nor
  does what a body does to itself). The zone keeps its tick on both
  (`Player::pvp_at`).
- For `PVP_REST_MS` (300,000: five minutes) after it, the rest of either does not deepen
  (2.1): `rest_shared` stays at nothing, however long the party sits. The rest's own rate
  (2) and friendly ground (2.2) are as they were.
- It is the body's, not the party's: somebody who fought a person rests at the rest's own
  rate while the others of the party, who did not, deepen.
- Healing a person who fights is no fight between people yet (open).

Test (`gm-core`): one strikes another; both sit; four minutes on neither has any depth;
past the fifth minute both deepen; a mind's bleed on a person is no such fight.

## 3. Skills

Engine:
- `Status::Fury` (17): damage dealt × (1 + m), as Weaken in reverse. `Status::is_boon()`
  (Haste, Fortify, Regen, Stealth, Fury) replaces the three hard-coded lists.
- `Status::Cleanse` (18) and `Status::Dispel` (19) go through `ApplyStatus` and are never
  stored: Cleanse removes every status that is not a boon, Dispel every boon; neither takes
  a status applied with `dispellable = false` (a blow's stagger).
- `Cost.stamina_share`, `Cost.focus_share`: per mille of the pool's maximum (the mover reads
  it from the sheet), needed in hand and spent.
- `retired = true` on an ability row: `worn_of` never picks it.
- A mind that blocks keeps half its ST for the guard, and reads costs as the mover does.

Content (keys and row order stay; new rows are appended):
- the page's costs, cooldowns and durations: ST for physical second moves, tricks and
  weapon spells, MP for the rest;
- the fifteen names; Mend 5 a second for 8 s at 1 MP (measured: at 2 MP a healer runs dry
  and the squad loses to the Warden, MATRIX.md 24); Frost Nova 8 s at 3 MP and Blink 6 s
  (measured: at the page's the frostweaver no longer counters the ironclad); the staff's
  blasts are the staff's alone and the wand's second move is Dispel;
- new: Illusion Slash (sword, katana: a 450 u bolt through three bodies), Tiger Roar (axes),
  Whirlwind (big blades), Deadeye (crossbow), Dispel (wand), Purify (the Elder's skill in
  place of Sanctuary);
- (2026-12-31) Bull Rush's damage 1 -> 6 and Mighty Strike's 8 -> 12: skills of six seconds that
  did less than a plain blow. In Classic a Bull Rush begins from as far as it carries the body
  (280 units), not from an arm's length. Bellow's caster stands 350 ms in the roar;
- (2026-12-31) A Bull Rush that is stopped strikes at once, not when its run would have been
  over (before, the body ran on the spot until then), and it counts as stopped under three
  quarters of its speed (a half before: met along the map's diagonal it slid past its foe).
  Shield Wall stops a bolt, Block
  does not (`stops_projectiles`): a bolt draws sparks at the first alone.
- (2027-01-01) The plain bolts of fire, water and ground (Firebolt, Ice Shard, Stone Throw, the three
  blows of the empty hand, a creature's Hurled Stone) have looks of their own (LOOK.md 13.14); none of
  their numbers changed;
- Bull Rush knocks down the body it stops on (a short arc after the charge); Leap is
  untouchable for 100 ms;
- Backstab retired; content rebuilt. Content v29, PROTOCOL 34 (the costs and the statuses
  travel in the content pack).

Tests: Fury, Cleanse, Dispel, the share costs, retired rows; the arena legs re-measured.

### 3.1 A held move follows the ground, on a land (2026-12-27, package K18)

Found on the country's slopes (a cold review and a wall's designer, 2026-12-27): a held move
(a `MoveSelf` that sets the body's horizontal speed every frame: the Dash, and the Charge,
which is the Bull Rush) was turned into height by gm-core's slide. Every frame's clip against
the ground's plane added vertical speed, which converges to the move's speed times the
slope's tangent; once it passed 180 u/s the body left the ground, and on a face too steep to
stand on it climbed. A newcomer Whelp dashed up the 37 degree slope beside the Narrows' wall
and came down beyond it. Measured by the zone's mover (a land level, then a slope; a body 80
units before its foot, the move pressed with forward held, two seconds), rise over the start:

| slope | a walker | the Dash before | the Dash now | the Charge before | the Charge now |
|---|---|---|---|---|---|
| 20 degrees | 188 | 454 | 239 | 338 | 259 |
| 45 degrees | 517 | 1,003 | 657 | 848 | 713 |
| 60 degrees (a face) | 36 | 1,363 | 27 | 96 | 28 |

**The rule, on a land.** The skills' numbers do not change (START.md 1).

- **While a held move lasts**, no clip gives the body vertical speed beyond what the frame
  gives without one (gravity). On a floor it stays on the ground and follows it, as a
  walking body does, at the move's speed. A face steeper than a floor (its normal's z under
  0.7) that the move runs into, and that would turn it upward, is a wall to it: the body
  slides along it and does not climb it (at most 6.3 units, from 50 to 80 degrees). Off an
  edge or over a crest it flies on level and falls.
- **The momentum at the move's end** is the velocity the move left: the move's speed along
  its way, and nothing upward from the ground. On level ground it carries as before: a dash
  slides on under friction, and a jump at its end takes the jump's 270 u/s with the dash's
  900 across. Off a ledge it flies as before. Both are pinned to the bit on level land.
- **Speed a body cannot run never turns into height.** A body faster than 360 u/s across
  the ground (`LIFT_SPEED`) gains no vertical speed from a clip either, on the ground or
  landing on rising ground. 360 u/s is the speed at which the clip on the steepest floor
  (45 degrees) reaches the 180 u/s at which gm-core lets a body leave the ground. No body
  runs that fast: a walker at 330 u/s reaches 348 while turning. So what a held move leaves
  is spent along the ground, not up it. The rule holds for any body that fast: a Leap that
  lands on rising ground, and a body under Haste beyond 360. The Leap measured: the same at
  20 and 30 degrees, 3% higher at 45 (565 against 548: on the ground no slope slows a body,
  in the air gravity did), a quarter lower up faces (97 against 132 at 60 degrees).
  2026-12-27 (main's 7a47b676, agility counting twice for the run): the fastest body now runs
  at 379.5 u/s, 474 hasted, so "no body runs that fast" is false of 360. The rule holds a body
  faster than 360 u/s and than its own run by a tenth (`TURN_OVERSHOOT`: a walker's turn takes
  it 5 % past its run): a runner of any speed runs and jumps up a slope as every body does (up
  37 degrees with a jump the two rose 306.2 and 306.8 units; held by 360 alone, 359.1 and 426.5,
  where no slope slows a body). Rejected: the rule dropped for bodies on foot (a held move's
  remainder is what it is for) and 360 raised to 521 (a number that moves with every change of
  the run's formula).
  2026-12-27 (review RV14, finding 6): a blow's knock over 360 u/s follows the ground on a
  land too. A standing body knocked up a slope, nothing pressed: 500 u/s at 30 degrees goes
  50 units and never leaves the ground (the map's path: 141 units, 19 frames in the air), 640
  u/s goes 65 (296, 40 frames), at 45 degrees 65 (203, 39); a knock of 320 or less is the
  same either way (30 units). The content's knocks are 320 u/s and less before the
  multipliers; a blow's own lift (a knock's z) is kept, as it is in the speed the frame
  starts with.
- **Where.** On a land only: the mover takes the cure where its world says it is a land's
  (`CollisionWorld::slide_steps_off`, which `LandWorld` answers and every wrapper passes
  on: the zone's world and the client's prediction take the same branch, as a test shows).
  On a map (a BSP: the Arena, the Dungeon, the Town) every move is what it was, to the bit.
  The architect, 2026-12-27: the arena's pinned duels are the game's balance record, and the
  land is where the order needs it closed.

Rejected, by the same runs: (a) holding the velocity down on the ground alone. In the air
the face is still climbed (1,068 to 1,178 units up 50 to 65 degrees), and what the dash
leaves still skis up a floor (497 units at 45 degrees with nothing pressed after it, against
170 now). (b) A step down onto the ground while the move holds (the walking body's step
with a step down): it holds a dash down a slope to it (725 units in a second against 820,
never in the air), so a dash down a slope or a stair is no longer what it was. It cures
nothing more than (a) with the face rule. Cutting the speed at the move's end to the run
speed: the dash on level ground and the dash-jump would change.

**The same on maps (a proposal for Josip, not built).** Everywhere, the cure would change
the arena's 20.6 degree ramps (the centre platform's two and the ledges' four). A dash up
the centre ramp would rise 48.0 units instead of 112.8, with no frame in the air instead of
three. The charge would rise 48.0 instead of 91.3, none in the air instead of seventeen. A
dash onto the ramp at 30 degrees would rise 48.0 instead of 93.8 and end 530 units from
where it ends now. The Dungeon's stairs, the flat floor and the platform's edge would be
unchanged to the bit. The arena's duels would move: in the gate's first line (gm-bot's
`arena` test, run once with the cure forced on maps, 2026-12-27), 8 of its 12 matches end
otherwise. The totals: ironclad against blade 61:22 to 60:19; frostweaver against ironclad
35:25 to 39:26; blade against frostweaver 19:37 to 20:36; the blades' mirror 45:50 to 49:38.
The line's own checks still pass. As built, the line ends to the match as before the cure.

Tests: `gm-land/tests/held_move.rs`. Up a walkable slope (5 to 45 degrees), the Dash and the
Charge rise no more than a walker in the same time, plus the ground the move puts the body
ahead times the slope, plus a step; with nothing after them, no more than their reach on
level ground times the slope, plus a step. Up a face (50 to 80 degrees), no more than a
step, and a move at an angle slides along it. Over a crest, no higher than the crest and a
step. On level land, and on the arena and the Dungeon, every position recorded before the
change is pinned to the bit. The zone and the prediction agree, frame by frame, on a land
and on the arena.

## 4. The Essence

As rebuilt on 2026-12-24 (START.md 3.2 is the contract; package J5). Until then the
Essence woke at the Warden's fall, in whatever was in hand (the trial `rite` was the
Warden's until 2026-12-23, and its waking stayed there one day longer).

- Content: the ten forms, appended, each with `essence_of` (the weapon props it fits);
  Sanctuary becomes Healing Spring, the wand's form. Signatures cost a share of 600.
- **It wakes at the rite, in the weapon chosen.** The rite is an act at an altar
  (`gm_altar`): the hub's `Bind` (`gm-hub/src/rite.rs`) writes the trial `rite`,
  `characters.essence_form` and `characters.essence_item` (migration 0020) in one
  transaction under the character's row. The weapon is any one the character carries
  that takes a form, named by the player on the rite's card, the one in hand offered
  first: carried in its own inventory (not at its stall, not in storage), offered in no
  open trade, and one its control style can hold, since the rite fixes the style. No pass of any trial wakes it: `Economy::pass_trial` has no `form_of` and
  `Economy::awaken` is gone.
- **A firearm takes no form.** Its owner binds without an Essence (`Bind` with no item)
  and wakes it once later, at an altar, with a weapon that takes one: the same request,
  from a bound character that has none. Anything else of a bound character is "You are
  bound already."
- **Once.** A character whose Essence is awake keeps it, and its form is for good.
  Moving it into another weapon of the same form stays the smith's:
  `ZoneEconOp::Infuse { character, fee }` for the content's fee, to the sink: **2 silver**
  since 2026-12-25 (`journey.toml`, `[essence] fee`; in the pack, so the client shows what
  the hub asks: ECONOMY.md 12.2). It was `ESSENCE_FEE`, a constant both sides held, set at
  20 as "a plain sword's forging" and left there when that forging came down to 2; the
  row is at that definition again, one run of the dungeon's coin.
- **Who woke at the Warden keeps it** (decided 2026-12-24). For some hours of that day
  (from the ladder's deploy to this one) a character that felled the Warden had its
  Essence woken in the weapon it held and no `rite`. Such a character is unbound with
  the rite pending, as the design has it; its Essence stays where it is: the card shows
  it (`essence`) and offers no weapon, a `Bind` that names one is refused in words, and
  `Bind` with none binds. Asked of both live databases right before this was built:
  none on the LAN, none on the cloud; and by the owner's word of the same day the play
  databases are emptied at the deploy that brings the rite, so no play produces such a
  character any more: this is the answer to a state only an operator's hand can make,
  and nothing is migrated or repaired for it. Rejected: taking the Essence back by a migration
  (taking a signature away is worse than having skipped a choice); letting such a
  character choose again at the rite (a second form where everybody else has one).
- `GearReading.essence`: the form and whether the weapon in hand holds it. Healing
  Spring's zone lasts 10 s, the limit of an area.
- Core and zone: `Worn.signature`, put after the spell by `kit_slots` (the third active:
  keys 3, 5 and 6, as the hotbar has them). `Mover::rearm` carries each cooldown over by
  `AbilityId` to wherever that ability sits in the new kit, so a swap resets nothing. A
  character whose Essence sits in a weapon in its bag has no signature until it holds
  that weapon (`Unlocked` for the signature then carries no ability).
- **What the rite changes for a character** is one table in START.md 3.2, "What a bound
  character is": its points, elements and control style are fixed, its gear is not, the
  Signature follows the weapon that holds the Essence, the arena opens. In the arena a
  preset may be worn over the bound build for the visit, and nothing of it is saved.
- Client: the smith's screen moves it; the C sheet names it; the rite's card and its banner
  are CLIENT.md 4.8.
- HUB_VERSION 23, PROTOCOL 35, content; the rite as an act: HUB_VERSION 32,
  PROTOCOL 44 (`RiteLate`), no migration.

Tests: the rite wakes the chosen form once (`gm-hub` `tests/rite.rs`:
`the_rite_binds_wakes_the_chosen_form_and_opens_the_arena`,
`a_firearm_binds_without_an_essence_and_wakes_once_later`, `the_rite_is_done_once`,
`a_weapon_in_a_stall_or_a_trade_is_no_form`, `the_warden_s_fall_wakes_nothing`,
`one_who_woke_at_the_warden_keeps_its_essence`); infuse within the form, the fee, the
refusals (`tests/economy.rs`); the kit; rearm.

## 5. The ladder

As rebuilt on 2026-12-24 (START.md 5 is the contract; package J4):

- **The body skill is no step's.** A character has its Attack, its Guard and its Body skill
  from the first second (`Build::kit_slots_in`: nothing locks the body skill; `locked::TRICK`
  is a bit nobody sets). Rejected: "the Gate opens the trick" (the trick *is* the body
  skill).
- **What opens what is data**: `assets/content/journey.toml`, a stage's `opens`. The Yard
  opens the Second move, the Gate the Weapon skill (the code's `spell`), the rite the
  Signature and the arena. The hub reads the stages from the pack (`gm_hub::ladder`; the
  constant `LADDER` is gone) and sends what is still locked in the gear reading; it rides
  in `Worn` (the zone and the client compile the same kit), and `Build::kit_slots_in` drops
  what is not earned. The signature needs the Essence.
- **In order.** A pass is written once every *fought* stage before it is behind the
  character, and not before (START.md 5, "In order"; since the afternoon of 2026-12-24:
  until then the hub took any pass at any time and only the cells waited). One that comes
  early opens nothing, pays nothing and wakes nothing (`gm_hub::ladder::first_comes`,
  `Passed::waits_for`); the role trials of a fight wait with its stage. The cells' own
  rule stands under it (`locked_by`): a cell opens once its stage's trial and that of
  every fought stage before it have passed, whatever an operator's hand has written. A
  stage no fight passes (the first blow, the rite) holds nothing back. The rooms of the
  dungeon are shut the same way (`gm_bsp::shut_rooms`), so the hub's word is the backstop.
- **The steps are trials**: `yard` (town, encounter `yard`), `gate`, `hall`, `antechamber`,
  `warden` (dungeon). They ask for **the player's own part** (`own` in trials.toml, per mille;
  0: not asked): **100 at the four before the Warden and 50 at his, or `acts`: so many blows
  landed, blows taken or heals that were needed** (decided 2026-12-25, START.md 5; the measure is
  COMPANIONS.md 11). What a body gives itself (a kit, its own Regen) is no part;
  a party of one is measured against everybody who fought the encounter.
  The part is the candidate's own work in that fight (`Entry::work`, one measure with the
  loot's share since 2026-12-24: what it fought, what it guarded while it held the fight,
  what it mended and what it helped; COMPANIONS.md 11) against the same of its whole
  party (itself, its party's people, their companions), or the blow that felled the
  encounter's last creature (`Ledger::felled`, `Standing.own`, `Standing.last_blow`,
  `Failure::OwnShare`). The squad's work is not its commander's; a tank that never deals
  damage and a healer that only heals have their part; a body that never acts has none
  whatever was aimed at it. A role trial (`warden_leader` and the three others) asks for
  its lens instead.
- **Among people.** The part is of the candidate's own party's work, and each of a
  party's people is asked his share of the number (`TrialDef::asks`: two are asked half). Rejected:
  the part of everybody's work (two friends who are not a party, each with a squad at the Warden,
  would thin each other, and a stranger who hits hard could fail a newcomer's step). (Until
  2026-12-25 each was asked the whole of it, which at 1% cost nobody anything; at a tenth, with two
  squads at one foe, an Elder who heals had the Hall in 9 of 24 and a Huntress the Gate in 15 of 24;
  asked half, both in 24 of 24.)
- **A stage pays once**, at the first pass of its trial (`Economy::pass_trial`: the trial's
  row and the pay in one transaction, under `journey` in the coin ledger and the item
  log): the Yard 1 silver; the Hall 2 silver, and a refill: the kits up to 3 and the shot of
  the firearm in hand to its cap (30 and 20 silver until 2026-12-24: the owner's scale,
  ECONOMY.md 12.1). What finds no room is not paid. The coin is paid once an account, the
  refill once a character (ECONOMY.md 9.2).
- **Arrival** is the first blow: the zone reports the trial `arrival` when a character that
  has not passed it lands a hit on any other body in the town, whatever it hit and however.
- **The zone says it in facts**: `Unlocked { stage, cell, ability }` when a reading opens a
  cell, the signature or the arena, and `TrialResult` at every verdict (PROTOCOL.md 44).
  The client draws both (CLIENT.md 4.8); the chat lines of before ("You have earned ...")
  are gone since it does (2026-12-24).
- **Four masters.** A post named `yard#2` is another post of the encounter `yard`: its
  clearing is judged by the trial `yard` (`gm_ai::encounter_base`). Since 2026-12-25 a trial may
  name its `creature` too, and then every post of that creature is its fight, whatever the map
  calls it (`gm_ai::post_name`: `spar` is `yard#spar`). A client is never sent a name with `#`.
- **Whose news.** `Encounter { name, state }` goes to the people of the parties on the
  encounter's ledger and to nobody else: `Engaged` when one's party first deals or takes
  a blow there (its squad's count), `Reset` or `Cleared` to those who were told, `Reset`
  to a party that goes out while others fight on. An encounter whose creatures only
  stand (a dummy's) tells nobody. Rejected: "everybody within the leash and 1024 units",
  as built before (a newcomer in the gateway read "yard: engaged" and "yard#2: engaged"
  for other people's fights).
- HUD: the MP bar after `yard`; one line saying what to do next.
- The arena runs with `--requires rite`: it is for the bound, and the rite is an act at an
  altar (START.md 3.2, section 4 above). For some hours of 2026-12-24, while the altar
  still refused, it ran with `--requires warden,rite` (any one of a zone's trials opens
  it). play.sh grants its bots the pass.
- Town: the Yard, a sparring master in a ring of sand (a slow, telegraphed, parryable
  swing). Since 2026-12-23 at three posts, `yard`, `yard#2` and `yard#3`, outside the practice
  ground; a fourth, encounter `spar`, stands inside it (BUILDING.md, "The town"). Since
  2026-12-25 he is a teacher at all four: he strikes nobody first, and three rounds, not his
  health, are the pass (START.md 5, "The Sparring Master teaches").
- **The practice ground lifts the locks and passes no step** (START.md 3.3, as built
  2026-12-24, `gm-server/src/zone/practice.rs`). Inside a `gm_area` marked `practice` a
  body may have every cell (`Worn.locked` 0 while the state lasts: nothing is earned by
  it and no `Unlocked` is told), a rack's weapon in place of its own and that weapon's
  form as the signature. A fight with a trial's creature that a practising body took
  part in is judged `Practised` at its clearing, for every candidate: no pass and
  nothing on the hub's books, whatever anyone's part was; the first blow (`arrival`)
  counts all the same. A
  cooldown follows its ability through every such change (section 4), so stepping over
  the ground's edge resets none.
- Dungeon (`gm-tools map gen-dungeon`): the gate's sentinels become a shield-bearer; a pack
  in the passage (`hall`); bleeding adds before the stair (`antechamber`) with a shrine
  (`gm_shrine`: E cleanses, on the run too; since 2026-12-24 the room's pass asks for it, START.md 5); a campfire (`gm_campfire`: near it the client shows
  "Insert: sit"); the Warden was the rite until 2026-12-23 (START.md 3.2). Maps and
  content rebuilt.

Tests: the kit by passes (`gm-content` `the_ladder_locks_the_cells_not_earned`, `gm-hub`
`cells_open_in_the_order_of_the_stages`, `the_ladder_opens_its_cells_in_order`,
`a_stage_pays_its_reward_once`); the ledger's last blow and helpers (`gm-core`); whose news
and the second master (`gm-ai` `tests/ladder.rs`); the arena's refusal; the gm-ai map tests.

As built (the rooms as rebuilt on 2026-12-23, COMPANIONS.md 12): the shield-bearer stands in
the gate's portal and the pack of three in the hall, leashed to it, so the steps come in their order on the walk; `antechamber` passes a
trial and opens nothing. Venom Thorn leaves Venom (MATRIX.md 8: 1 a second a dose, two at most,
until a shrine or a person's own cleanse takes it off; since 2026-12-25); the shrine stands
in an alcove of the antechamber out of the venomers' sight; the campfire is in the threshold, its fire drawn by
the client as a forge's is. The arena's refusal is the zone gate the companions test proves
(`requires`); play.sh passes its bots (`pass_bots`: the characters of the accounts it marked, HUB.md 2.1) and has `pass NAME STAGE` for standing at a stage and `rite NAME FORM` for trying a
signature. Minds: a shield that waits for an opening swings after 2 s; the raider counts a
creature at the post nearest to it; after a post the raider sits 15–60 s, and a companion
sits when its commander does (MATRIX.md 24).

## Not built

MP draughts and the respawn's half pools (the director's to decide); the premium NPC that
re-forms an Essence; the six element blows folded into one; the Essence's glow.

## Review

Claude (Fable 5.1) on the code of the five steps, 2026-10-23. Taken: Cleanse, Dispel and the
shrine take only dispellable slots (the verb's `dispellable` was stored nowhere and read
nowhere; a blow's stagger is applied without it, and it survives a Purify, a Healing Spring
pulse and the shrine now); the hub's reading carries the protocol's `Essence`, not a tuple
converted at once; `gear_in`'s doc comment back on `gear_in`; `Bsp::points` not capped by the
creature posts' limit; the seat's eye drop named; the rest tests on one helper. Left as it
is: `test_content.rs` mirrors every new row (the fixture test asks it to); `Mover.away` (four
places suffice, a kit has one signature); the `away`/`rearm` and the ladder's SQL.

Gemini 3.1 Pro on the code of "In order" (START.md 5), 2026-12-24. Nothing taken; three
findings, each read against the code: "a body at a corner of a shut room slides in along the
other face" (it is within a unit of the nearer face all the way, which is along the outside);
"the client is not sent the journey after a pass" (`take_reading` sends it, from the reading
in the hub's answer); "a pass the hub could not be given leaves the client waiting" (it is told
in words, `said.pass_not_recorded`, and the room comes back for it).

Gemini 3.1 Pro on the plan with the code it touches, 2026-10-22. Taken:
- `rearm` must move cooldowns by `AbilityId`, not by kit index (step 4 says so).
- The kit cannot see trial passes: the ladder's stage rides in the gear reading and `Worn`.
- The share costs need the pool's maximum: the mover has the sheet.
- Reload and the command stance stand a sitter up.
- `Status::ALL` takes the new statuses.

Not taken:
- "A charge that stops early leaves the actor idle until the arc": the arc is timed at the
  charge's end, 0.4 s at most, and hits the body it stopped against; a test proves it.
- "The taunt must know it is new": it does, by the taunter it last saw.
- "A signature shifts the active indices": the hotbar reads the kit, and no preset has one.
- "Derived travels on the wire": both sides compute it from the build.
- "Fury needs its own attacker field": damage dealt is already scaled by `1 − weaken`;
  the attacker's weaken is Weaken's magnitude less Fury's.

Gemini 3.1 Pro on the code of step 5. Taken: a step opens its cell only when the steps
before it have passed (a hall cleared by running past the gate opens nothing until the gate
falls); play.sh registers its sparring bots before it passes them. Not taken: "the client
never copies `locked`" (it gets the whole `Worn` from the zone); "no shrine in a fight"
(it stands out of the venomers' sight: stepping back to it is the lesson); "the raider waits
on dead companions" (it looks only at the living); "the hand's place is not `weapon`" (it is).

Gemini 3.1 Pro on the code of step 4. Taken: an ability that leaves the kit while cooling
waits aside (`Mover.away`) and comes back as it was, so swapping weapons away and back
resets no signature. Not taken: "the zone refits with the old Essence" (the slot takes the
reading's before the refit) and "the infusion's reading is dropped" (its argument is the
item, not the order).

Gemini 3.1 Pro on the code of step 3. Taken: the dash test's name. Not taken: "Mend at 4 as
the plan said": the plan follows the measurement now.

Gemini 3.1 Pro on the code of steps 1 and 2. Taken: a taunter that dies no longer holds a
creature for the rest of the taunt; a SIT pressed on the frame a rise ends is not lost.
Not taken: "sit while a move key is held": the next frame's move would stand the body up.
