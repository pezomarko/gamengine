# Economy

Status: v1, Phase 5. The contract for items, coin, trade, stalls, escrow contracts, boss drops,
crafting, storage, guild halls and tavern hires. PLAN.md 0, 5 and 6 are binding: small currency,
deterministic drops, no chore sinks, no listing tax, everything trades, and **every coin and item
movement is one database transaction**. `gm-hub::economy` implements this document; when they
disagree, the document wins. **Section 12.1 is the currency's scale** (the owner, 2026-12-24):
what a silver is worth, every place coin enters and leaves, and the number at each; it binds
every later price and reward. **Section 12.2 is the price ladder** (2026-12-25): what every
thing costs at that scale, on every seller, the smith and every fee, each number a row of
the content. The rest of 12 holds the proposed numbers the director has not
yet confirmed and the review log. What a character wears, what gear does, and the screens for the
inventory and a stall are ITEMS.md (Phase 11).

## 1. Principles

1. **One owner at a time.** Every item and every coin sits in exactly one *holder*. A movement
   is a single transaction that debits one holder and credits another; there is no state in
   which a thing is in two places or in none.
2. **The ledger is the truth about coin.** Every coin movement writes a ledger row in the same
   transaction. Coin enters the world only from the `source` holder (drops, and since then
   the starter's purse, a stage's pay and an operator's grant) and leaves only to the `sink`
   holder (the hire burn, and since 2026-10-19 the smith's prices, the forge's fee and the
   Essence's move): 12.1 lists every one. Money supply = the coin of every holder outside those two.
   Two invariants hold at all times and a test asserts them after every scenario (`audit`):
   created = circulating + burned, and every holder's balance = ledger in − ledger out.
3. **State machines live in the database.** Escrow and trade states are columns with check
   constraints and guarded updates (`where state = 'open'`), not flags a code path remembers to
   test. A replayed or reordered request changes nothing.
4. **Rules that protect players are structural** (PLAN.md 6): the trade window clears both
   accepts on any change and enforces a 3 s cooldown; escrow cannot be cancelled mid-run; stall
   tiles cannot overlap; loot rules cannot change in combat.
5. **No chore sinks.** No tax, durability or upkeep exists in the schema: nothing is paid
   for owning, listing, storing, travelling or dying. Coin leaves the world only where a
   player chose to buy or make something: the 30% broker burn on tavern hires, a part
   bought of the smith, the forge's fee, the Essence's move (12.1). The only item sink is
   50% decomposition.

## 2. Coin

Integer **silver**. 100 silver = 1 gold; the silver is the smallest coin there is, and a
gold is a day's good trade (12, the director's scale). Amounts are `bigint`, never negative
(check constraint), and no single amount exceeds a hundred million gold (`MAX_PRICE`);
displays use the largest unit with a colour per unit, never a long digit string (PLAN.md 6,
digit shifting). **Copper was dropped on 2026-10-03** (Phase 14, LOOK.md 7): before that
the integer was copper at 100 to the silver. Every stored number kept its value — what was
30 copper is 30 silver — because no live economy existed; a database from before Phase 14
is not carried forward.

## 3. Holders

```
holders (id, kind, owner_account, owner_character, guild_id, min_rank, capacity, coin)
kind: character | storage | stall | escrow | guild_chest | ground | source | sink
```

- `character`: one per character, **24** item slots, carries coin.
- `storage`: one per **account** (PLAN.md 1.2: per account, not per character), **60** slots.
- `stall`: one per open stall, 12 slots, holds the listed items and the coin of escrowed buy
  orders.
- `escrow`: one per contract or pending trade leg; no capacity limit, never owned by a player.
- `guild_chest`: per guild hall chest, **48** slots by default (200 at most); `min_rank` 0 is the
  free-for-all chest ("walk in, see it, take it"), higher ranks gate withdrawals only (anyone in
  the guild may deposit).
- `ground`: per zone; dropped items persist there until picked up.
- `source`, `sink`: singletons; the only way coin is created or destroyed.

Capacity is enforced in the transaction that moves an item in (`count(*) < capacity`, with the
holder row locked). Gear never stacks (PLAN.md 5.4); materials are items too in v1; **a
`stack` template** (MODES.md 11.1, 2026-10-07: rounds and kits) is one row with a `quantity`,
merged up to its cap by the one item mover. Emptied
stall and escrow holders are kept: the ledger rows that name them are their history.

## 4. Items

```
items           (id, template, holder_id, created)
item_components (item_id, layer, material)        layer: core | catalyst | frame | gem   (shard until 2026-10-16, GEAR.md 6; migration 0018)
```

Templates and materials are content (`assets/content/items.toml`): a template names its kind
(weapon, armour, component) and which layers it takes; a material names its layer and its stat
bias. Materials are named `layer/name` (`core/iron`). A **component** is an item with exactly one
component row and the `component` template; a crafted item carries one row per filled layer (PLAN.md 5.3: shard → passive trait, core →
weight/physical bias, catalyst → element, frame → speed/stamina/crit, gems → counter-meta).
Each material carries an `edge` in per mille of the item's base stats; `gm-content` refuses any
template whose best possible craft exceeds **250** (PLAN.md 0: the gear edge is capped at 25%).
The shipped best sword is exactly 250. A weapon template says what it `strikes` with and an
armour what it `guards` against; what a worn item's edges do, kind by kind, is ITEMS.md 3.

## 5. Moves and the ledger

```
coin_ledger (id, at, from_holder, to_holder, amount > 0, reason, ref)
item_moves  (id, at, item_id, from_holder, to_holder, reason, ref)
```

`move_coin` and `move_item` are the functions that change `holders.coin` and
`items.holder_id` (the trade commit moves its items in bulk under the same locks); both lock the
holder rows in ascending id order, then the item row, check the balance or the capacity, update,
and append the log row, in the caller's transaction. One lock order everywhere: crossing
movements cannot deadlock. Asking *which* holder is a character's takes no lock: it is read,
and made only when it is not there (until 2026-12-24 every asking was an `insert … on conflict
do nothing`, which waits for any transaction that has changed that row, a lock out of order:
contracts accepted at one moment, a seller of each the buyer or the leader of another, could
deadlock, and a player was told *busy, try again*). Creation and destruction (drops, crafting, decomposition) write
`item_moves` rows with a null side. Reasons are an enum: `drop`,
`trade`, `stall_sale`, `buy_order`, `escrow_lock`, `escrow_pay`, `escrow_refund`, `hire`,
`hire_burn`, `craft`, `decompose`, `deposit`, `withdraw`, `pickup`, `ground`, `grant` (an
operator's hand, ITEMS.md 4: out of the source like a drop) and `starter` (a new character's
kit, 9.1: out of the source; a stack's row carries its quantity in `ref`, as under `grant`,
and the coin's row the character).

A **worn** item (ITEMS.md 2) is moved by nothing and destroyed by nothing: `move_item` and
decomposition refuse it in words, an offer refuses it, and the database refuses whatever else
would try. A made thing of the **starter kit** (`items.starter`, 9.2) stays in its character's
inventory by the same two walls. The lock order with it: the character's row (shared, when a
zone changes what a character wears), holders, trade rows (ascending, where a stack is in more
than one), the item, the worn row.

## 6. Trade window

A trade is between two characters in the same zone. State: `open → committed | cancelled`.

- Each side has an offer (items + coin) and an `accepted` flag.
- **Mutation lock**: any change to either offer clears **both** flags, stamps `changed_at`,
  bumps the offer **version**, and marks the changed slot (the UI shows it red). `accept` is
  refused for **3 s** after the last change, and it names the version the client was showing:
  a lagging client that has not seen the latest change cannot accept it blind.
- When both flags are set, the commit runs as one transaction: every offered item must still be
  in its owner's character holder, both sides must have the coin and the capacity for the
  **net** change (incoming − outgoing); all moves happen or none. A failed commit leaves the
  trade open with both flags cleared, and writes down why (`trades.failed`: `coin`, `room`,
  `gone`, or `limit`: past the cap of a stack, by what a side holds of it after the whole swap)
  with the version the failure made (`failed_version`, migration 0030).
  `TradeView.failed` says it to both, and not whose fault it is, for as long as that is the
  version: any change to either offer makes a new one. (Until 2026-12-27 only the accept that
  failed was answered, so whoever had accepted first was told nothing. `HUB_VERSION` 38,
  `PLAYER_VERSION` 21.)
- An offered item that is destroyed (crafted with, decomposed, a stack used up) leaves every
  trade it was in, and those trades lose their accepts and get a new version.
- **The count is part of the offer** (2026-12-24). Whatever changes how many a stack holds
  (one used, a stage's or the starter's put onto it, an operator's grant, another stack
  merged into it, itself merged into another) clears both accepts of the open trades it is
  offered in and gives them a new version, as a change of the offer does
  (`recount_offers`: under the holder's lock, before the item's row is locked, so the one
  lock order holds). Until then an accept named an offer and not how many were in it: the
  seller of five kits could use four after the buyer's accept, and a reward could land on
  an offered stack and go for the price of the smaller one. Rejected: the count written
  into `trade_items` at the offer and compared at the commit. It would find the same
  thing later, after both had been shown an accept that no longer held.
- **Stacks of one kind may cross** (2026-12-24). The commit moves everything first and merges
  after, so that what one side offers is no stack for the other's to land on; the cap is
  judged on what each side holds after the whole swap. (Until then 2 kits against 3 left one
  side with 5 and the other with none.)
- What a trade wrote down of an item goes with the item (`on delete cascade`, migration 0028).
  A finished trade keeps its rows, and until 2026-12-24 such a row refused the delete of a
  stack's last unit: a kit once offered was used and came back for ever.
- Both characters must be in the same zone when the window opens.
- The hub is the only writer; clients send intents (`offer`, `retract`, `accept`, `cancel`) and
  read the offers back with `TradeView`.
- **Since Phase 12 (PARTY.md 6)** a trade is opened by the zone the two play in, when both
  asked for it standing together (`ZoneEconOp::TradeOpen { a, b }`; a session can no longer
  open one). A character has one open trade: opening another cancels the one before. A
  trade ends at a claim of either character (it went to another zone, or came back from a
  dropped connection), at an accept that finds the two in different zones, and after ten
  minutes in which nothing changed. `TradeView` also says the other's name, whether both
  are still in one zone, and how long until an accept is taken; it is read in three
  statements without a transaction. An accept checks that the caller is one of the two
  and that the trade is open before anything else.

## 7. Stalls (PLAN.md 5.5)

`stalls (id, owner_character, zone, tile_x, tile_y, opened, expires = opened + 48 h, holder_id)`
with a **unique (zone, tile_x, tile_y)**: grid-snapped, non-overlapping by constraint. One open
stall per character. No listing fee, no tax.

**In the world (Phase 6).** A map says where stalls may stand with `gm_stall_grid` entities:
rectangles of square tiles on the ground (the town's market is 6 × 5 tiles of 128 u, 160 u
apart, facing the square; at most 512 tiles per map, tile numbers unique across a map's grids).
A stall is opened **through the zone**, because only the zone knows where a body stands:
the player sends `FromClient::StallOpen` (PROTOCOL.md 8), the zone checks that the player is
alive on a tile and that the tile is free, and asks the hub (`ZoneEconOp::StallOpen {
character, tile_x, tile_y }`), which checks that the character is playing in that zone and
lets the unique constraint settle two players racing for one tile (`Taken`). The session-level
`EconOp::StallOpen` of Phase 5, which let a client name any tile from anywhere, is gone.
Closing is the owner's `FromClient::StallClose`, or the 48 h (`EconOp::StallClose`, from
anywhere, has no screen and is refused to a session since 2026-12-24, 10). The zone loads its stalls from the hub when it starts (`ZoneEconOp::Stalls`), tells
every joiner (`FromZone::Stalls`) and everyone present when one opens or closes; the hub tells
the zone when a stall closes for any reason (`HubNotice::StallClosed`). A stall is drawn as a
counter on its tile with its **keeper**: the owner's frame, armour class and avatar model as a
body that stands there whether the owner is online or not, replaced by the owner in person
while the owner stands behind the counter. Since Phase 11 a stall has a screen (ITEMS.md 6):
what it sells is looked at from anywhere (`EconOp::StallView`) and **bought standing at it**,
through the zone (`FromClient::StallBuy`, `ZoneEconOp::StallBuy`: the session-level
`EconOp::StallBuy`, which let a program buy from anywhere, is gone as `StallOpen` went). Its
keeper lists and unlists (`StallList`, `StallUnlist`) while playing in the stall's zone. The
town board has no screen yet.

- **A stall shows its cheapest thing first** (2026-12-25, 12.2: what a newcomer can afford is
  in front, at a player's stall as at a seller's): `stall_view` orders by price, then by the
  listing's age. (Until then by the listing's age alone.)
- `listings (stall_id, item_id, price)`: the item sits in the stall's holder. `buy` names the
  stall the buyer's zone saw it standing at and the price the buyer was shown, and is refused
  when the listing is not that stall's or the price differs; it moves the coin buyer → owner
  and the item stall → buyer in one transaction. An owner cannot buy from their own stall, and
  takes a listing back with `unlist` (the inventory must have room).
- `buy_orders (stall_id, template, material, price, quantity)`: the stall owner escrows
  `price × quantity` into the stall holder when posting (checked multiplication, at most 1,000
  units, prices at most 10^12); a seller fills an order by handing over a matching component
  and receives the price in the same transaction. Delivered items sit in the stall's 12 slots.
  An order cannot be cancelled while a fill is in flight (row lock); cancelling returns the
  remaining coin.
- Expiry or closing **always succeeds**: unspent coin and unsold items return to the owner,
  items to the inventory and then to the storage, which may overflow its cap. While the storage
  is over its cap nothing can be deposited and no new stall can be opened, so a stall is never
  extra storage and a full owner can never keep a tile. The hub sweeps expired stalls once a
  minute.
- The town board is a query: listings by template/material/price with the stall's tile as the
  waypoint.

## 8. Escrow contracts (carries, PLAN.md 6)

```
contracts (id, buyer, seller_party, instance, price, collateral, state, created, started, ended)
state: open → active → paid | refunded        (open → cancelled before anyone accepts)
```

- `open`: posted by the buyer; nothing is locked yet; the buyer may cancel.
- `accept` by the party leader: `price` moves buyer → escrow, optional `collateral` moves party
  leader → escrow (key runs), state `active`. From here **nobody can cancel**.
- `paid`: the zone reports "boss dead and buyer present (alive or not)"; escrow → sellers (split
  evenly, remainder to the leader), collateral back to the leader.
- `refunded`: the zone reports a wipe or an abandon vote (allowed after 5 min idle); price back
  to the buyer; collateral to the buyer too when the party abandoned. A contract still `active`
  **120 min** after it started is refunded by the hub as abandoned: stalling holds nobody's coin
  hostage.
- Only the zone named by `instance` may report, over its authenticated connection. The buyer
  cannot be among the sellers.
- The buyer cannot be kicked from the instance while `active` (zone rule). Every outcome is
  written to the public success ledger (`contracts` rows are never deleted).
- Outcome reports are idempotent: `update ... where state = 'active'` decides once.
- A contract has no screen and no zone reports one yet, so no session may post, accept or
  cancel one (since 2026-12-24, 10): until then a contract nobody reported was a way to move
  coin between two characters from anywhere.

## 9. Boss drops (PLAN.md 5.2, corrected split)

A boss kill yields **N components**, always (deterministic drops). The zone computes the split
with `gm_core::loot::split` and asks the hub to create the items (source → character holders):

1. Eligible parties: at least one living member in the arena at kill time **and** contribution
   (the damage the party dealt to the boss) at or above the **floor**: 10% of what the parties still
   standing dealt (a wiped party's damage must not turn everyone else into taggers).
2. Wiped parties get nothing. No last-hit bonus exists.
3. Shares are proportional to contribution among eligible parties, by largest remainder, with a
   **minimum of one** component per eligible party as far as the components go: with more
   eligible parties than components, the top contributors get one each and the rest none.
4. Inside a party the components go round-robin by contribution rank; a member below **40%** of
   the party's average contribution is skipped (the leech floor). Since Phase 12 a member's
   contribution here is its **work**: the damage it and its companions dealt, the healing
   they are credited with and the blows the creatures aimed at them, in points of health
   (PARTY.md 2); between parties, step 1, damage alone counts. Since 2026-12-24 work is
   the one measure of taking part (COMPANIONS.md 11): the blows count while the body
   holds the fight (an idle one's do not), support that mattered counts a little, what
   a body gives itself (a kit) is no work, and a member's contribution is its own work:
   its companions' work is the party's, not the member's.
5. Coin drops are tiny and go the same way (source → holders): a boss's `coin` (content) is
   the whole kill's, split between the people it pays (COMPANIONS.md 10); the Warden's is 2
   silver (12.1). The hub refuses a single grant above 5 gold (`max_coin_grant`, 500 silver).
   (This line said "scaled by the zone to its active population (PLAN.md 5.4)": no zone
   has ever done that, and the split makes a kill pay the same however many came.)
6. A zone grants only to characters playing in it. A component for a full inventory lands on
   the zone's ground, never nowhere.
7. **A kill pays once** (Phase 7, COMPANIONS.md 10). The zone reports a kill as one
   `GrantKill { reference, components, coin }`: the hub claims `(zone, reference)` in the
   `kills` table and creates every component and every purse in that same transaction; a
   reference that is already claimed answers `Done` and changes nothing, so the zone repeats
   its report until it is answered. A recipient who has stopped playing in the zone by then
   forfeits: no coin is made for it and its components lie on the zone's ground. A party
   that brought companions draws from the boss's `standard` list, a party of humans only
   from its `top` list (the loot ceiling of PLAN.md 5.6); the companions themselves, hired
   or lent, receive nothing.
8. **A kill gives everybody it pays one of each thing the boss names** (`each` in its
   `loot`, stacks of items.toml; 2026-12-25, 12.2: the Warden's is a bandage, the owner's
   "2-5s for a run + health kit"). It is not split and not drawn: one a recipient, told
   after its components (`FromZone::Loot.items`, `GrantKill.components`, by the stack's
   template; `HUB_VERSION` 35). The hub puts it onto the stack carried, or makes that stack
   where a slot is free; at the stack's cap, without a slot, or for one who has left the
   zone, nothing is made: it never lies on the ground, and it is in the kill's one
   transaction, so a kill reported twice gives it once.

### 9.1 The starter kit (START.md 4; built 2026-12-24)

A character with a body of its own owns, from its first second, its body's weapon (and what
the left hand holds) and three kits, and no coin (a purse of 20 until 2026-12-24: 12.1,
"nothing is given for making a character"); in the FPS mode also a musket and 30 balls.
What is in it is content (`bodies.toml` `start`, `journey.toml` `[start]`); the hub names
none of it. `gm-hub/src/starter.rs` gives it:

- **One transaction, once a character.** It locks the character's row, reads what is still
  owed (the kit while `characters.starter_at` is null; the FPS set while the mode is FPS and
  `starter_fps` is false), makes the things, wears them, moves the purse out of the source
  (reason `starter`) and marks both columns. Whoever asks at the same moment waits on the row
  and finds it given. A bag without room refuses all of it and marks nothing.
- **Asked at four moments, by the one function**: at creation; at every `Enter`, for a
  character whose grant failed after it was made; at `SetBuild`, whose first switch to FPS
  owes the musket; and by a sweep at the hub's start, before it answers anybody, for the
  characters of before the kit. At `SetBuild` it is given **inside the transaction that
  changes the build** (since 2026-12-24, MATRIX.md 25.2; `Economy::grant_owed`): an
  inventory without room for the musket and its shot refuses the change of build itself,
  and nothing is half done. (Until then the build changed, the grant failed by itself
  and waited for the next entry.)
- **Who gets nothing**: a bot's character, whose account an operator marked (HUB.md 2.1;
  until 2026-12-24 a preset's was told by the abilities slotted on its build), and one the
  rite has bound.
- **What is worn stays worn.** A thing of the kit goes on only where nothing is. The FPS
  mode's musket alone takes the right hand, and only from a weapon that mode's hands do not
  hold; what it replaces stays in the bag. Stacks fill up to their cap and no further.
  What the hands hold after that follows the style at every later change (MATRIX.md 25.2:
  the weapon a switch displaced comes back at the switch back, `hands_kept`).

**No coin, and things that stay.** The kit was a faucet of coin, 200 silver an account for
making ten characters, accepted for a day (2026-12-23); since 2026-12-24 there is no purse
(12.1), the made things are marked and cannot leave their character, and nothing at all
leaves one before the Yard: 9.2. `gm-hub --audit` shows the coin of it, if a pack ever sets
a purse again, as `starter=`.

### 9.2 What the journey gives, it gives once (the director, 2026-12-24)

An account costs nothing and holds ten characters, and nothing deletes one. So whatever a
character is handed for existing is coin for clicking, and whatever it wins in its first
minute is won ten times an account. The review of the coin code of that day (its finding
E-01) showed the way out of a new purse: a tavern hire, asked for by a character that had
entered no zone. These rules bound it. The first character of a new account loses nothing by
them but that purse and what the Hall gave beyond a third kit.

1. **Nothing is given for making a character but what it needs to play.** No coin (12.1).
2. **A stage's coin is paid once an account.** `journey_paid (account_id, stage)`, `stage`
   being the stage's trial, is claimed in the transaction of `Economy::pass_trial` as the
   character's own row of `trials` is: of two characters of one account that pass in one
   moment one is paid. Another character of the account passes, has what the stage opens and
   the stage's things, and is paid no coin; the sentence of its verdict names the character
   that was ("The coin for this went to Ana: a stage pays an account once."), and the
   client's card or banner of the pass says it where the pay would stand (CLIENT.md 4.8).
3. **The starter's made things stay with their character**: the weapon, the off hand and the
   firearm carry `items.starter`. They are worn, taken off, carried and remembered by the
   hands as any other. A trade's offer, a stall's listing, the storage, a guild's chest, the
   ground and salvage refuse them, each in a sentence; a buy order never asked for one (it
   asks for a loose part) and a contract carries coin alone. A trigger of migration 0027
   refuses whatever else would move one, as `worn_stays` does for what is worn. The stacks
   (kits, shot) are not marked: they merge with bought ones, and are used up.
4. **Before the Yard nothing leaves a character** (`Economy::past_the_yard`: the trial
   `yard`). Until it has beaten a sparring master a character puts nothing on its side of a
   trade (it may be given to), lists nothing at a stall, stores nothing, hires nobody and buys
   at no stall: "That opens after the Yard. Beat the Sparring Master there first." The doors
   no player has a screen for (10: a guild's chest, the ground, buy orders, contracts) ask the
   same, for the day one of them gets one. The smith and the forge are open, for they are
   nobody's purse. The stack's own bots are not asked: the accounts an operator marked
   (HUB.md 2.1).
5. **An address makes five accounts a day** (`gm-hub --accounts-per-day`, HUB.md 2), beside
   the login limiter.
6. **The tavern's burn is rounded up** (11): it was nothing under 4 silver, which made a hire
   the free way to hand coin on.

**What a farmer gets**, by these constants, not measured, computed as the review computed it
(its table is the two middle columns; a stage pays the Yard's 1 and the Hall's 2):

| | A purse of 20 (to 2026-12-24) | A purse of 2 (the review's reading of the scale) | Now |
|---|---|---|---|
| One account, by hire to another account, no zone entered | 140 silver (60 burned) | 20 silver (nothing burned) | **nothing**: no purse, and the hire is refused |
| One address on a public stack | 1,400 silver a minute (ten accounts a minute) | 200 silver a minute | **15 silver a day**: five accounts, a Yard and a Hall each; 5 for the Yards alone |
| One address on a stack for testing | 140,000 a minute (`--auth-per-minute 1000`) | 20,000 a minute | 3,000 a day (`--accounts-per-day 1000`) |
| One person, one account, the shipped client | 180 silver, once | 18 silver, once | **3 silver, once**, whichever of the ten pass |

By a hire three of ten of it burn (of 3 silver, one); by a trade nothing does. Beside it the
dungeon pays anybody 2 silver a raid (12.1): what an address can farm in a day, a player earns
in half an hour.

**What stays open**, for whoever tightens this next:

- *The kits.* They are not marked, so a character past the Yard can hand its three on (and a
  first-person one its 30 balls), and be refilled at the Hall if it comes empty: thirty kits
  an account for ten Yards, as much again for ten Halls. No coin is made, and another player
  has to want them; at the Quartermaster's 10 silver a kit they were the best that was left to
  a farmer by far; at the silver a kit of 2026-12-25 (12.2) they are 3 silver a character, and
  nobody pays a farmer more for one than the supplier asks.
- *The bag.* A marked thing cannot be sold, stored, dropped or broken down, so a character
  carries its starter's one to three things for good, in as many of its 24 places. A way
  to throw one away does not exist (no client asks for `drop_item` or `decompose`).
- *The count is in memory* and by address: a hub that starts again counts from nothing, and
  whoever has many addresses has five accounts for each.

*Rejected.* No coin on the ladder (a newcomer's first silver should be won in a fight); asking for the rite instead of the Yard before anything leaves a character (a newcomer
stores and buys minutes after it arrived, and an evening is not minutes); marking the stacks
(a marked kit would mark every kit bought after it).

## 10. Crafting and decomposition (PLAN.md 5.3, 5.4)

- **Craft**: a template plus component items for its layers (core and frame mandatory, the rest
  optional, up to 2 gems; nothing of a layer the template has no room for: a cuirass takes no
  catalyst). One transaction: the component items are deleted, the new item is created with
  their rows. No failure chance. No fee by a test's hand (`Economy::craft`, never a request);
  **at the forge** (ITEMS.md 6.6, 2026-10-19: the only way a player crafts) the content's
  fee, by the made thing's tier (`[[forge]]` in `items.toml` since 2026-12-24, 12.1), is
  burned in the same transaction (`craft_fee` to the sink, `ZoneEconOp::Forge`), and
  the smith's sale of a part burns its price (`smith`), a part made from the source.
- **Decompose**: an item with k component rows returns **⌊k / 2⌋** of them as component items;
  the rest are destroyed. Which ones is decided by a hash of the item id and the component's
  index (`salvage_indices`): fixed for the item, visible before decomposing, and not steerable
  by the crafter, who does not choose the id. Padding a craft with junk never raises the
  salvage above half. One transaction; refused when the holder lacks the slots. A lone
  component cannot be decomposed.
- **A session takes what a player has** (2026-12-24). The hub reads two encodings on one port
  from anybody, and a session is all `HubRequest::Econ` asks for; so the economy requests of a
  session are the ones `PlayerEcon` has, whichever encoding they come in
  (`EconOp::is_a_players`), and the rest is `Unauthorized`: `Craft` (it made the thing
  anywhere and burned nothing), `Decompose`, `StallClose`, the buy orders, the contracts (one
  posted and accepted by two characters who never met moved a collateral of any size between
  them, since no zone reports a contract), the guild chests. They have no screen; one that
  gets a screen gets its `PlayerEcon` first, and its place. There is no flag that opens them:
  the tests that need one call the `Economy` itself, and an operator has the commands of
  `gm-hub`.

## 11. Tavern hires and guild halls (PLAN.md 5.6, 5.7)

- Since Phase 12 (PARTY.md 7): a hire **names the price** it was shown and is refused when
  the listing's is another now; a listing **keeps the build** the character had when it
  was listed (`hire_listings.build`), the tavern shows that build, and a hire buys and
  keeps it (`hires.build`), whatever the owner makes of the character afterwards; a
  listing can be withdrawn (`HireUnlist`) and looked at (`HireListed`); the list says what
  each avatar is and the role a mind plays it in, in words; a listing whose build the
  content no longer has is not served.
- A character whose owner is offline can be listed for hire at a flat price. `hire` moves the
  price from the hirer: **30% to the sink**, rounded up to a whole silver (`hire_burn`; since
  2026-12-24, 9.2: a hire for a silver pays its owner nothing), the rest to the avatar's owner, and records
  the hire for a **12 h** window. Hired avatars receive flat coin only, never loot. After **3**
  hires inside a window the avatar sorts last in the tavern list (diminishing priority). An
  account cannot hire its own characters. An owner who logs in takes their character back and
  ends the hire without a refund; the tavern says so before the hirer pays.
- What a hire buys (Phase 7, COMPANIONS.md 3.3): a **copy** of the listed character (its
  name, its stored build, its model) that fights in the hirer's squad, driven by a mind,
  wherever the hirer enters a zone that lets squads in. The character itself stays offline
  and may serve several hirers at once, each paying. A hire is **active** until its 12 h are
  over, its owner enters a zone with the character, or the hirer dismisses it (`Dismiss`,
  no refund). A character holds at most its squad capacity in active hires (3; 5 with a
  leadership ability in its build) and at most one copy of any one avatar; a hire beyond
  that is refused before any coin moves, under the hirer's holder lock so two hires at once
  cannot both see room. The tavern list carries each avatar's name and build: a hirer reads
  the role from it. `Squad` lists a character's active hires.
- A guild has members with ranks and a hall with chests (`guild_chest` holders). Depositing is
  open to members; withdrawing needs `rank >= min_rank` of the chest.

## 12. The scale, proposed numbers and review log

### 12.1 The currency's scale (the owner, 2026-12-24): binding

The owner, on reading what the new journey paid a newcomer (a purse of 20 silver, 30 for
the Yard, 20 for the Hall, 30 from the Warden: a gold in the first hour):

> "20 silver should be a lot in game, rewards should be more like 1-2 silver, as stated
> early, we don't want to have players possessing and trading in thousands of gold, like
> 100g should be buy everything few times over money. Current NPCs selling stuff is just
> proof of concept, not touched by currency optimizations."

"As stated early" is his scale of 2026-10-03, below. Today's sentence is tighter at the top
and explicit at the bottom. Together they are the scale every price and every reward is
set against from now on:

| What | At his scale | Said |
|---|---|---|
| The smallest coin; a meal | 1 silver (there is no smaller coin, 2) | 2026-10-03 |
| One reward for one person: a stage's pay, a task's, a trial's first pass | 1 to 2 silver, never more | 2026-12-24 |
| A boss's coin | 2 to 3 silver for the whole party that felled it, split; not each one's | 2026-12-24 |
| A newcomer's first hour, creation to the Warden's fall | 5 to 8 silver in the purse (5 as built) | 2026-12-24 |
| Making a character | nothing in coin, ever | 2026-12-24 |
| A lot | 20 silver | 2026-12-24 |
| Standard gear (iron on oak) | 20 to 50 silver; found, earned or forged from found parts in the first days, not bought in the first hour | 2026-10-03, stands |
| A gold | a day's good trade | 2026-10-03, stands |
| Everything: the best there is for every worn place | 100 gold buys it a few times over | 2026-12-24 |
| What a player holds and trades in | never thousands of gold | 2026-12-24 |

Rules for whoever adds a price or a reward after this:

1. **A faucet gets a row in the table below before it is built**, with its number at this
   scale and its silver a minute of honest effort. A reward for one person is 1 or 2
   silver. One that can be earned again and again (a kill, a daily task) says what bounds
   it in an hour.
2. **Nothing is given for making a character, and nothing that is given once may pay more
   a minute of the effort it takes than the repeatable play it leads to** (the director,
   2026-12-24). An account holds ten characters, none can be deleted, and an account is
   free and asks for nothing: whatever a new character is handed, or wins in its first
   minute, is handed ten times an account and leaves by the trade window. A test holds the
   first half (`gm-hub/tests/journey.rs`: a new character's ledger shows no coin before the
   fight it won; the journey gate says the same of three bodies). The second half is the
   column below; two rows do not meet it, and a thing given counts as its worth.
3. **Numbers are data.** A price, a fee or a reward is a row of the content pack, not a
   constant of a crate: the table says where each is set, and names the ones that are
   still code (two since 2026-12-25: the cap on a grant and the tavern's burn; the
   Essence's fee went into the pack that day).
4. **Whole silver.** At this scale a percentage of a small price is nothing (30 per cent of
   3 silver, rounded down, is 0: the tavern's burn is rounded up for that), and a split leaves a remainder. A fee is a number by
   tier, not a share, where the things are cheap; a split hands its remainder out a silver
   each, in the split's order.
5. **The top was open, and is set by the newer sentence** (2026-12-25, 12.2). The
   2026-10-03 scale put one top item at 10 to 30 gold and one fully crafted with top stones
   near a hundred; the sentence of 2026-12-24 has a hundred gold buy *everything* a few
   times over. Both cannot hold. Nothing above the first days was retuned on 2026-12-24
   (his word: the shops are a proof of concept). The next morning he called the scale "a
   nice, good track", and the price ladder took the newer sentence: the best of every
   worn place is 30 gold 55 silver, a hundred gold three times over. The dear rows are
   three rows of data, his to move.

#### Every place coin enters the world (out of the `source`)

| Faucet | Was | Is (2026-12-24) | Where it is set | Bound | Silver a minute of honest effort (measured, below) |
|---|---|---|---|---|---|
| The starter's purse (9.1; ledger `starter`) | 20 | **nothing** | `assets/content/journey.toml` `[start] purse` | – (it was 200 silver an account, for clicking) | – |
| The Yard's first pass (`journey`, ref 2) | 30 | **1** | `journey.toml`, stage `yard`, `reward = { coin }` | **once an account** (9.2), five accounts a day an address | **over the rule**, once: the master falls 5 to 16 s after a new character arrives: 4 silver a minute of play and more; with a minute to make the character, 0.8 |
| The Hall's first pass (`journey`, ref 4) | 20, and 3 kits, the shot filled | **2**, and a refill: the kits up to 3, the shot to one full stack | `journey.toml`, stage `hall`, `reward` | the coin **once an account** (9.2), the refill once a character | **over the rule**, once: passed 58 to 76 s after the dungeon's door: 1.6 to 2.1 |
| Arrival, the Gate, the Antechamber, the Warden's pass, the rite | nothing | nothing | `journey.toml`: no `reward` | – | – |
| The Warden's coin, a kill (`drop`) | 30, split | **2**, split: all of it to one who felled him alone with a lent squad, 1 and 1 to two; and since 2026-12-25 (12.2) a bandage to each one he pays, `each` beside it | `assets/content/creatures.toml`, `warden`, `[creature.loot] coin` | **every kill**. Since 2026-12-26 (START.md 5, "Doors") nothing stands up while raiders are inside: a kill is a whole run of a dungeon made new, and what bounds it in an hour is the length of a run, with no clock of the creature's own beside it (9.8 runs an hour measured below; a strong party's hour is to be measured before a number is said for it). Until then: he stood again 120 s after he fell, so 30 kills an hour at most, 60 silver an hour for the party (9 gold an hour while he dropped 30), while his men stand again only after 600 s. **For the owner; not decided here.** Recommended (the director): his coin once a character a day, his fall as often as people like | **0.50**, the yardstick: a bound leader's whole raid with three recruits takes 242 s (the nightly dungeon gate); a newcomer's 246 to 276 s: 0.43 to 0.49 |
| The Captain's coin, a kill (`drop`; Monastery Valley's one boss, at the Spring: W6 4.3; added 2026-12-27, package K11) | – | **2**, split, as the Warden's: all of it to one who fells him alone, 1 and 1 to two; no `each` | `assets/content/creatures.toml`, `captain`, `[creature.loot] coin` | **every kill**: the Warden's rule for him (W6's D7, taken by the architect as recommended): the Warden's own coin pays every kill today (the row above; "once a character a day" is still only the director's recommendation). What bounds it is his respawn: he stands again 600 s after he falls (`respawn_s`), so 6 kills an hour at most, **12 silver an hour** for all who fell him together | estimated 0.4 to 0.5 (W6 4.7): a fight of 2 to 4 minutes and the walk back from the Spring's rest place; measured offline (COMPANIONS.md 11, the valley's fights) the fight itself, with the squad the valley lends, takes 86 to 199 s (medians by body), 76 to 206 s in all: 2 silver over about 3 minutes of fight and the walk, under the rule's half a silver a minute |
| Every other creature (sentinel, shield-bearer, cut-throat, venomer, sparring master, dummy) | nothing | nothing | `gm-core` refuses `loot` on a creature that is no boss ("no junk loot") | – | – |
| The Warden's four role trials (COMPANIONS.md 11), the arena, the Yard's practice | nothing | nothing | – | – | – |
| A zone's single grant (`ZoneEconOp::GrantCoin`, `drop`) | – | – | no zone sends it; the hub takes it | the cap below | – |
| The cap on what one report may make for one person | 5 gold | 5 gold on 2026-12-24; **20 silver** since 2026-12-25 ("a lot": the Warden's whole coin is 2, and a share above the cap refuses the kill) | code: `max_coin_grant: 20`, `crates/gm-hub/src/main.rs` | – | – |
| The operator's hand (`grant`) | any amount | any amount | `gm-hub --grant-coin NAME SILVER`; `scripts/dev/play.sh give NAME` hands 100 gold and three iron things (123 gold 45 silver until 2026-12-25) | the operator. A tool for testing, to be kept off a stack people play on: 100 gold is the owner's own sentence as a purse, the best of everything three times over (12.2) | – |

Nothing else makes coin: no creature but a boss drops, nobody buys from a player but
another player (the smith only sells), salvage returns parts, and a trade, a stall's sale,
a hire's 70 per cent and a carry's price move coin between holders without making any.

**The measure behind the last column.** The journey gate (`scripts/check-journey.sh`:
three new characters played by bots from creation to the Warden, on GitHub's runner, main
of 2026-12-24, and once on the development machine) and the nightly dungeon gate (a
preset leader with the zone's three recruits). Seconds are the game's own, from arriving
in the zone:

| | Soldier | Huntress | Elder |
|---|---|---|---|
| The Yard's master beaten, after arriving in the town | 12 (16) | 7 (6) | 12 (5) |
| The Hall passed, after the dungeon's door | 76 (66) | 63 (65) | 62 (58) |
| The Warden fallen, after the dungeon's door | 276 (274) | 246 (513, on a machine at load 150) | 263 (262) |

(The development machine's run in brackets.) The bound leader's raid: 242 s, the Warden
125 s of it. Making the character is a request for a bot and was not timed for a person.

**Where the rule stands.** The repeatable play is the dungeon: 2 silver a raid of four
minutes, half a silver a minute. Against it a new character wins its 3 silver of stage
pay in a minute and a half of fighting, and a whole first journey alone pays 5 silver in
under five minutes of play: twice the rate of a bound character who raids. So the quickest
coin in the game is still a new account's, and over the rule. In whole silver nothing between the two holds:
half a silver a minute, over the Yard's quarter of a minute or the Hall's minute, is less
than one silver. The numbers of 2026-12-24 stand as decided that day (no purse; the Yard 1,
the Hall 2, the Warden 2), and what bounds them instead is 9.2: a stage's coin once an
account, five accounts a day an address, and nothing leaving a character before the Yard:
15 silver a day an address, which half an hour of raids pays.

#### The starter's things, and what is paid in kind

A reward is worth what it would cost, whether it is coin or a thing. So a stage's things are
**a refill, not a gift** (the director, 2026-12-24): the Hall brings the healing kits up to
three and the shot of the firearm in hand up to one full stack, and a character that carries
that much is given none.

| Given | In kind | Worth at the scale (a silver a stack: a kit, 10 balls, 16 pistol rounds, 30 carbine rounds) | At the Quartermaster's 10 silver a stack today |
|---|---|---|---|
| At creation | a weapon of tin on oak (and a shield or a focus): 11 silver a made thing at the smith and the forge; 3 kits; in the first-person style a musket and 30 balls | 3 for the kits, 3 for the balls, 11 or 22 for the made things | 30 and 30 |
| The Hall's first pass | 2 silver (once an account), and what is missing of three kits and of a full stack of shot (30 balls, 64 pistol rounds or 90 carbine rounds) | **2 to one who comes as it was made**, with its three kits and its shot; to another 2 and what it used on the way, a silver a kit. To one who comes with neither, still up to 8 | 2, and 10 a kit used |

(Until then the Hall added three kits whatever was carried, to the stack's five: 8 silver's
worth to anybody. What is left of that is one way: who hands its kits and shot on before the
Hall is refilled there, once a character; 9.2, "What stays open".)

The made things are worth 11 silver each to whoever would have to buy and forge them, and
nothing to anybody else: they are marked and stay with their character (9.2).

#### Every place coin leaves the world (into the `sink`), as it stood on 2026-12-24

**Every number of this table and of the next was set again on 2026-12-25: 12.2 is what
holds.** They stay here as what the scale was read against, with what each reading would
have made of them.

| Sink | Was | Is (2026-12-24) | Where it is set | At his scale |
|---|---|---|---|---|
| The forge's fee (10; ledger `craft_fee`) | a silver per two per mille of the craft's edge, five at least: tin on oak 10, iron on oak **20**, the Warden's parts (85) 43, the best (195) 98 | **by the made thing's tier**: edge to 20 (the starter's make) **1**; to 40 (the standard) **2**; to 60 **5**; to 90 (with an element stone; the Warden's parts) **10**; to 140 **50**; to 250 **100** | `assets/content/items.toml` `[[forge]]` (it was two constants of `gm-content`) | the first four rows are set: about a tenth of the made thing's worth, so found parts are forged out of a first journey's coin. The last two keep the size the old rule gave them and wait with the top prices: a third of them (15, 35) under today's sentence |
| The smith's cheap parts (`smith`): tin 5, bronze 10, iron 15; oak 5 | the same | not changed | `items.toml` `[[material]] price` | in scale: iron on oak, bought and forged, is 15 + 5 + 2 = 22 silver, "standard gear 20 to 50", and no gear is within a first hour's 5 |
| The smith's middle parts: yew 30, ash 60; quartz 20 | the same | not changed | the same | iron on ash is 77 silver made: over "standard", under "top". The owner's |
| The smith's dear parts: steel, ironwood, garnet 150; an element stone 100 (six of them); opal 300; dragonbone, whalebone 500 | the same | **not retuned** (proof of concept) | the same | the best of every worn place, bought and forged once, is **96 gold 10 silver** today (five things at 17 or 18 gold, a ring at 7). "A hundred gold buys everything a few times over" asks for about a third: steel, ironwood, garnet 50; a stone 35; opal 1 gold; dragonbone, whalebone 1 gold 70. Under the 2026-10-03 reading (a top item 10 to 30 gold) they are in scale as they stand. And the two boss parts are in the shop only "so the test shop has them" |
| The Essence moved into another weapon (SKILLS.md 4; `essence`) | 20 | 20 (not changed) | code: `ESSENCE_FEE`, `crates/gm-hub-proto/src/protocol.rs` (the client shows it and the hub asks for the same: both hold the constant) | it was defined as "a plain sword's forging", which is 2 now. Ten times its own definition, and four first journeys of coin. **Listed, not changed**: the client shows the constant and the hub asks for the same one, so a client and a hub of two builds would disagree; it belongs in the pack, with a hub version, in the rite's package or after it |
| The tavern's broker burn (11; `hire_burn`) | 30 per cent of the price, rounded down | 30 per cent, **rounded up** (9.2) | code: `HIRE_BURN_PER_CENT`, `crates/gm-hub/src/economy.rs`; the price is the lister's | a silver at least burns at every hire (nothing did under 4 silver). The play stacks' recruits ask 1 gold 50 (`play.sh`, `--list-for-hire 150`: 45 burn); the 2026-10-03 scale had a hire at 50 silver to 2 gold, which is two to ten times "a lot": 5 to 20 silver would be this scale's. The owner's |
| Travel, repair, storage, a stall's tile, a listing, a trade, death, the rite | nothing | nothing | no such fee exists (1.5) | – |

#### What the play stacks' bots asked on 2026-12-24 (prices between players; proof of concept; 12.2 has today's)

Set by `scripts/dev/play.sh`, not by the content; the coin goes to the bot, not to the sink.

| What | Is | At his scale |
|---|---|---|
| The Keeper's, the Armourer's, the Weaponsmith's and the Outfitter's stalls: every thing, the plain make (iron on oak) and the fine (dragonbone, whalebone, a stone, opal) alike | 1 gold 20 (`--sell-at 120`) | plain: 20 to 50 silver (its parts and forging are 22). Fine: what its parts come to, 17 gold today, 5 to 6 under "a third" |
| The Quartermaster's stacks: one kit; 10 balls; 16 pistol rounds; 30 carbine rounds | 10 silver a stack (`--sell-at 10`; a gold until the journey gate's change of 2026-12-24, which counted on the Yard's 30) | **a silver a stack.** This is the one place a healing kit is sold, and the thing a newcomer's coin is for: at 10 silver a kit a first journey's 5 buys none |
| The trading partner's ask for one thing | 3 gold (`--trade-for 300`) | 20 to 50 silver |
| A recruit for twelve hours | 1 gold 50 (`--list-for-hire 150`) | 5 to 20 silver |

#### A first journey's purse

Measured twice: by `a_first_journey_leaves_five_silver_and_none_of_it_before_a_fight`
(`gm-hub/tests/journey.rs`: a new Huntress over the hub's protocol, on the shipped content,
the zones' reports as a town and a dungeon send them), and by the journey gate
(`scripts/check-journey.sh`: a Soldier, a Huntress and an Elder played by bots from
creation to the Warden on a real hub, town and dungeons, each alone with the lent squad;
it prints the purse after each payment from the hub's ledger). The same for all three:

| After | Purse | Paid there |
|---|---|---|
| Creation | 0 | nothing: no coin for making a character |
| The first blow | 0 | – |
| The Yard | 1 | 1 |
| The Gate | 1 | – |
| The Hall | 3 | 2 (and the kits to 5, the shot filled) |
| The Antechamber | 3 | – |
| The Warden's fall | 3 | – |
| The Warden's drop | **5** | 2, the whole of his coin |

On the books: three payments (`journey` 1, `journey` 2, `drop` 2), five made, nothing
burned. Two who fell him as a party have 1 each of his 2 and leave with 4
(`gm-ai/tests/party.rs`, the real dungeon offline); of three, the two first in the split's
order have 1 and the third none (until 2026-12-24 the whole remainder went to the first:
2, 0, 0).

**What 5 silver bought on 2026-12-24.** At the smith one tin or oak part (5), not a thing (a
tin thing was 5 + 5 + 1). At the forge the forging of found parts: 1 or 2 for the starter's
and the standard make, 5 on a better mount; the Warden's three parts (iron, ash, basalt) made
one thing of 85 for 10, which was three more of his kills away. A healing kit: none, while
the one stall that sold them asked 10 silver. There was no meal and no other small thing to
buy. A blind player of the next morning said it in a sentence: "The coin buys nothing"
(the playtest of 2026-12-25, B-21). **What it buys since 2026-12-25 is 12.2.**

### 12.2 The price ladder (2026-12-25): what everything costs

ECO-1 set what the game **pays** at the owner's scale (12.1); nobody had set what things
**cost**. A newcomer walked the whole start and had 5 silver, the cheapest thing for sale
was a part at 5, a bandage was 10, every made thing in the market 1 gold 20, and the smith
asked 10 silver to forge what the last boss left. The blind player of that morning: "The
coin buys nothing" (B-21), "it reads like a test table, not like a shop" (B-22), "Fee 10
silver; I have 7. I wanted to go down again at once" (B-38).

The owner, the same morning:

> "for pricing pass, we are on nice, good track here, 2-5s for a run + health kit sounds
> ok, for 5s player should be able to buy some rounds, as FPS might have used all up in the
> run, few base rounds maybe should be purchasable for that."

So the scale of 12.1 stands (20 silver is a lot; 100 gold buys everything a few times
over), and three things are fixed by his words: **a run of the dungeon pays 2 to 5 silver
and a healing kit; for 5 silver a player buys shot; and a few base rounds are within a
run's pay.** "A reward is 1 to 2 silver" (2026-12-24) and "2 to 5 for a run" are one rule:
a stage pays 1 to 2, a run is its stages and the Warden's coin.

#### What a run pays

Nothing of what the game pays in coin was changed. One thing was added: the bandage.

| | Coin | In kind | Set in |
|---|---|---|---|
| A first journey, creation to the Warden's fall, alone | **5**: the Yard 1, the Hall 2, the Warden's 2 | the Hall's refill (the kits to 3, the shot to a full stack), his three parts, **a bandage** | `journey.toml` (`reward`), `creatures.toml` (`coin`, `each`) |
| Every later run, alone with the lent squad | **2**, the Warden's | his three parts (iron, ash, basalt), **a bandage** | `creatures.toml`, `warden`, `[creature.loot]` |
| Two who fell him together | 1 each of his 2 (a first journey: 4 each) | the three parts between them (dragonbone, whalebone, basalt for a party of people only), **a bandage each** | the same |

**The bandage** (`each = ["kit"]`, 9 item 8) is the "+ health kit". It goes onto the stack
carried, up to the five one carries and never beyond, never onto the ground, and a kill
pays it once. It is worth a silver (below), so a later run is worth 3 and a first journey
6, with the parts beside. Who uses one bandage a run pays for none; who uses three pays 2.
A character that has not done the rite is given back at the dungeon's door, when it gets
up there, the bandages it used, up to three (the playtest's B-17; START.md 5, the same
day's other change), and a bandage the Warden gave counts against that as the Hall's
refill does (`ladder::bandages_back`): so it is the bound who buy.
Rejected: the bandage only as something the coin buys (the owner's sentence, as the
director read it back to him, has a run *pay* it; and at 2 silver a run a raider who pays
for his own bandages earns nothing); a refill "up to three" at every kill (it would make
the supplier's stall useless to anybody who raids); a kit for everybody in the room (the
split's list is who took part; 9).

#### The ladder

Five steps of whole silver, each about three times the one before, by what a part adds to
a made thing (its `edge`, per mille). A price is what the smith asks, and the coin is
burned. Set in `assets/content/items.toml`: a material's `price`, a stack's `lot` and
`price`.

| Silver | What | Was |
|---|---|---|
| **1** | one **bandage**; ten **musket balls**; sixteen pistol rounds; thirty carbine rounds (a *lot* of a stack: what the supplier lists in a slot) | 10 a lot, at the one stall |
| **1** | the starter's make: **tin** (core, 10), **oak** (mount, 10) | 5, 5 |
| **5** | the first better part: **bronze** (20), **yew** (18), **quartz** (gem, 10) | 10, 30, 20 |
| **15** | the standard, and what the Warden drops: **iron** (30), **ash** (25) | 15, 60 |
| **30** | an **element stone** (30, and its status on a blow); he drops basalt | 100 |
| **50** | **steel** (45), **ironwood** (35), **garnet** (20, wards fire) | 150 |
| **100** | **opal** (30, wards the item's own element) | 300 |
| **150** | a boss's own for a party of people: **dragonbone** (60), **whalebone** (45) | 500 |

**The forge's fee** (`[[forge]]`, burned), by the made thing's whole edge: about a tenth of
what its parts cost, a silver at least.

| Whole edge | What is made | Its parts at the smith | Fee | Was |
|---|---|---|---|---|
| to 20 | the starter's make: tin on oak | 2 | **1** | 1 |
| to 40 | the standard: bronze or iron on oak | 6, 16 | **2** | 2 |
| to 60 | iron on yew (48) or ash (55), or with a quartz | 20 to 30 | **3** | 5 |
| to 90 | with an element stone; **the Warden's own three parts, 85** | 46 to 60 | **5** | 10 |
| to 140 | steel and ironwood with a stone; a party's boss parts, 135 | 130 to 330 | **15** | 50 |
| to 250 | the best there is, 195 | 530 | **40** | 100 |

**A made thing is worth its parts and its forging** (`ItemContent::worth`): that is what
making it costs anybody, so it is what the stack's sellers ask for it, and a stall, the
smith and the forge never disagree about a thing. Tin on oak **3**; bronze on oak 8; iron
on oak **18**; iron on ash 33; the Warden's three **65**; a cape or a ring of a stone and a
quartz 37; the fine make of the proof-of-concept stalls (dragonbone, whalebone, a stone,
one opal) 3 gold 35 to 4 gold 70; the best sword 5 gold 70.

**The other fees.**

| What | Is | Was | Where it is set |
|---|---|---|---|
| The Essence moved into another weapon of its form (SKILLS.md 4; `essence`) | **2** | 20 | `journey.toml`, `[essence] fee`: in the pack, so the client shows what the hub asks (it was a constant both held, `ESSENCE_FEE`) |
| The tavern's broker burn | 30 per cent, rounded up | the same | code: `HIRE_BURN_PER_CENT` (a rule, not a price) |
| Travel, repair, storage, a stall's tile, a listing, a trade, death, the rite | nothing | nothing | no such fee exists (1.5) |

The Essence's fee was defined as "a plain sword's forging" and stood at 20 while that
forging came down to 2: it is at its own definition again, one run's coin.

#### What a newcomer's silver buys

| In the purse | When (alone, the first journey) | It buys |
|---|---|---|
| **1** | after the Yard | a bandage, or ten balls, or a tin or oak part |
| **2** | a later run's coin | two bandages, or twenty balls; the Essence moved into a new weapon; the forging of a standard thing from found parts |
| **3** | after the Hall | **a piece of armour of the starter's make** (tin on oak: a cuirass, a helm, a hood, trousers, a buckler) at the armour seller's stall or made at the smith's (1 + 1 + 1), for one of the four empty places a new character has; or a second weapon to try (an axe, a mace, a spear, a bow, a wand, a crossbow of tin on oak) |
| **5** | after the Warden | **the forging of his three parts into a weapon of 85** (the market's plain make is 40), exactly; or a full pouch of thirty balls and two bandages; or a piece of armour and two bandages |
| **10** | four runs after it | a recruit for twelve hours; two pieces of iron on ash made from the next drops (3 each) and bandages; a bronze thing bought and forged (5 + 1 + 2) |
| **20** ("a lot") | about ten runs: an evening | **a whole set made of the Warden's parts**: the weapon (5), a shield, a helm, a cuirass and trousers of iron on ash (3 each), a ring of basalt (2), and the Essence moved (2): 21 silver of fees. Or one standard thing bought outright (iron on oak, 18) |

What the Warden leaves is worth 60 silver at the smith and his coin is 2: gear in the
first days is still "found, earned or forged from found parts", and the coin is what turns
the parts into things. The dearest thing of the start is that set: an evening, not a month.

**The top.** The best of every worn place, bought at the smith and forged once, is **30
gold 55 silver** (five things at 5 gold 40 to 5 gold 70, a ring at 2 gold 35; it was 96
gold 10): a hundred gold buys it three times and leaves change. Held by a test
(`a_hundred_gold_buys_everything_a_few_times_over`).

#### Who sells what, and for how much

| Seller | Stock | Price | The coin |
|---|---|---|---|
| **The smith** (a creature of the town) | every material, a shelf a layer, the cheapest first | the ladder | burned (`smith`) |
| **The forge** | makes a template of parts | the fee by tier | burned (`craft_fee`) |
| **The supplier** (a bot's stall) | three lots each of bandages, balls, pistol rounds, carbine rounds; the bandages first | a silver a lot (was 10) | the bot's |
| **The armour seller** | cuirass, hood, helm, trousers, buckler **of tin on oak at 3**; robe, barbute, great helm, shield, tower shield, focus of iron on oak at 18; a cape at 37 | its worth (was 1 gold 20 for anything) | the bot's |
| **The second weapon seller** | axe, mace, spear, bow, wand, crossbow **of tin on oak at 3**; pistol, katana, claymore, greataxe, warhammer, scythe of iron on oak at 18 | its worth (was 1 gold 20) | the bot's |
| **The first weapon seller** | the six weapons the presets hold: plain (iron on oak 18, the staff on ash 33) in front, fine (3 gold 35 to 4 gold 70) behind | its worth (was 1 gold 20) | the bot's |
| **The fine goods seller** | a ring (37) and eleven things of the fine make (4 gold 15 to 4 gold 70) | its worth (was 1 gold 20) | the bot's |
| A recruit for twelve hours (the tavern) | three of the stack's own | **10** (was 1 gold 50), of which 3 burn | 7 to the bot |
| The trading partner | the newest thing he carries | its worth (was 3 gold) | the bot's |

The stalls are `scripts/dev/play.sh`'s and the bots' (`gm-bot --sell-at ladder`,
`--trade-for ladder`: the content's `worth`; a gate still passes one number). Every
template the stalls sold is still sold once (the owner's "sellers for those so I can buy
and test"); what changed is the make of eleven of them, to the starter's, so that **what a
newcomer can afford is in front** of two stalls and all of a third. A stall shows its
cheapest thing first (7). A seller whose thing was bought is handed another by `people`
and `revive`, as before.

**Nothing sold by the game comes back as coin.** Nobody but a player buys from a player:
the smith only sells, the bots' stalls only sell, the trading partner only sells, salvage
returns parts (half of them, 10), a hire pays its owner 70 per cent of what another player
paid. So no thing bought of the game, forged, salvaged or listed can be turned into more
coin than was paid for it, at any price: coin is made by a fight won and nothing else
(12.1's table, unchanged), and the audit's two invariants (1) hold across every one of
these doors.

#### Measured

All of it by bots over the real protocol, on 2026-12-25. `scripts/dev/purse.sh` plays one
newcomer: creation, the Yard, the dungeon to the Warden and the rite (`gm-bot --behaviour
journey`), then raid after raid with the three lent recruits, each in a dungeon made new
(a run as the unit of pay: the dungeon is made new when everybody has left it), and reads
the hub's books after every run.

**A newcomer's purse over three hours.** A Soldier in the Action style, 180 minutes on the
clock, on main 701756d9's programs and content (the coin the game pays is the same on this
change, which adds the bandage): the journey at the first try, then 29 raids, 29 won.

| On the clock | Purse | Runs won | What the ladder has let him buy by then, if he spent it |
|---|---|---|---|
| 6 min (the Warden's first fall) | 5 | – | the forging of his three parts, exactly (it was 10: nothing) |
| 30 min | 11 | 3 | the sword with the Essence, and one piece of iron on ash |
| 60 min | 25 | 10 | the whole set of his parts, with a ring of basalt |
| 90 min | 35 | 15 | the set, and a recruit for twelve hours |
| 120 min | 43 | 19 | the set, and a plain thing bought outright (18) |
| 150 min | 51 | 23 | the set, a plain thing bought outright, and a recruit |
| 180 min | 61 | 28 | the set, a recruit, and a quartz in each of five things (5 each) |

A run took 308 s on the clock in the median (251 to 713, with the dungeon
made new and the login; the Warden's own fight 149 s, 95 to 179): **9.8 runs and 19.5 silver an hour** once the journey is done, 20.5 over the
whole evening. Twenty silver, "a lot", is 61 minutes of raiding and nothing bought.
His bag held 21 loose parts after the seventh run and no more: every part is a slot, and
what a full bag cannot take lies on a ground nobody picks up from (9 item 6; 12.3 has the
stacking of materials as open).

**What a run uses.** A First Person Soldier (a musket, 30 balls), the pouch and the
bandages filled by the operator before every raid (`--restock`), main's programs: in 6
raids won of 6 he fired **30 balls of 30** every time, and on the journey before them all
30 and the Hall's refill. At ten balls a silver that is 3 silver of shot a run against a
later run's 2: a musket alone does not pay for its own shot, which is the trade named
under "Rejected"; the row is `lot`. The bot used no bandage in 35 raids (it never
does; three were gone in one try at the Warden for the blind player of that morning, B-17).
That measure ended after the sixth raid for a reason of its own: 20 loose parts filled the
bag, the last ball spent took the stack's slot with it, and there was no room for shot.

**Every faucet and sink, in silver an hour.**

| | Before (main 701756d9) | After | An hour |
|---|---|---|---|
| The Yard's and the Hall's first pass | 1 and 2, once an account | the same | once: 3 in the first six minutes |
| The Warden's coin, a run as the unit (measured above) | 2 a kill, split | the same | **19.5** for one who raids alone with the lent squad (9.8 runs); the same sum split between the people of a party |
| The Warden's coin by the rule until 2026-12-26 (he stood again 120 s after his fall, his men after 600 s; gone with the doors: a drop is a whole run now, the row above) | 2 a kill | the same | not run again here: 13 kills, 26 silver, at fights of 150 s (`gm-ai/tests/in_order.rs`, 2026-12-24); with the fight of 149 s measured above, 3600 / (149 + 120) = 13.4 kills, 27 silver |
| His bandage (in kind) | – | 1 a kill to each one he pays, to the five one carries | 9.8 an hour, a silver each at the supplier's |
| The Hall's refill (in kind) | the kits to 3, the shot to a full stack, once a character | the same | once: worth up to 3 + 3 silver now (it was up to 30 + 30 at the supplier's 10 a lot) |
| Shot, a musket's | 10 silver for ten balls: 30 a run | **1** for ten: 3 a run | 3 × 9.8 = 29 if every run empties the pouch (measured: it does) |
| The forge | 1, 2, 5, 10 by tier | 1, 2, 3, 5 | a run drops three parts, one forging: up to 3 to 5 a run, 29 to 49 an hour, more than the run pays |
| The Essence's move | 20 | 2 | once a new weapon |
| The smith's parts | 5 to 500 | 1 to 150 | what a player lacks: nothing in the first days but tin and oak |
| A recruit for twelve hours | 150, 45 of it burned | 10, 3 burned | twice a day |

So what a raider can spend in an hour is more than the Warden pays in it, at every tier:
coin stays short, which is what "20 silver should be a lot" asks.

**The books.** The hub's audit after each run, `created / circulating / burned / unsound`. The three
hours on main's programs: 63 / 63 / 0 / 0 (`journey` 3, `drop` 60: thirty kills). On this
change, the same script for 22 minutes (the journey and three raids): 11 / 11 / 0 / 0, the
purse 5, 7, 9, 11 as before it, and the bandages 4, 5, 5, 5: the Warden's one a kill, to the
five one carries. The journey gate (three new bodies to the Warden, and its side cases):
22 / 22 / 0 / 0, 173 steps, the purse 1, 3, 5 a body and four bandages after the one kill.
The smithy gate: 300 / 282 / 18 / 0 (iron 15, oak 1, the forging 2: `smith` 16, `craft_fee`
2; it burned 22 before). The items gate: 270 / 270 / 0 / 0. The party gate: 6 / 6 / 0 / 0
(his 2 silver as 1 and 1, his parts 2 and 1, a bandage each). **`unsound` is 0 in every
one.** Nothing was bought by a bot in the long run (no bot shops), so what the sinks take
in an hour is the table's arithmetic on measured rates, not a measured sum; a person at
the keys spends, and that measure waits for people.

#### Rejected

- **A bandage at 2 silver**, twice ten balls, as the supplier's first table had the two
  (MODES.md 11.4, 2026-10-07, at a scale that is gone): a kit healed 50 then and heals 30
  now, and a newcomer's first silver is one, the Yard's. It is the row to change if a
  bandage should weigh more.
- **Shot cheaper than a silver for ten balls** (a full pouch for a silver): a musket fires
  a ball every four seconds and the dungeon is four to five minutes, so a First Person
  raider can fire all thirty: 3 silver against a run's 2. That is the trade the owner made
  for the style on 2026-10-07 ("strict limit how much ammo one can carry ... it's a trade
  of for FPS, they do still have knife option though"), and the bow, the crossbow and the
  wand, which that style also holds, need no shot. His words of 2026-12-25 ask that some
  rounds be within 5 silver, which they are five times over.
- **Tin and oak at 5** (as they stood): a thing of the starter's make was 11 silver, more
  than two first journeys, and the four empty places stayed empty all evening.
- **A fee that is a share of the parts' price**: 12.1's rule 4 (a share of a few silver
  rounds to nothing).
- **A markup at a stall over the make's worth**: two prices for one thing, and the smith
  would undersell every seller.
- **Dropping the fine make from the stalls**, or dragonbone and whalebone from the smith:
  whether a thing is sold at all is the owner's; they stand at the ladder's top.
- **The Warden's coin raised to 3 to 5 a kill** so that every run is "2 to 5": the range
  is already the first run and the later ones, and his coin is the one faucet that repeats.

### 12.3 Proposed numbers

**Proposed (director to confirm; PLAN.md 12 lists them as open):** 24 inventory slots, 60
account storage slots, 12 stall slots, 3 s trade cooldown, the 10% party floor and 40% member
floor, the every-other-layer salvage rule. Purchasing power, as a sanity scale for content and
drop tuning, **in the director's scale of 2026-10-03** ("top gear tens of gold; fully crafted
with top stones, near a hundred"): a meal 1 silver; standard gear 20–50 silver; a boss
component 1–5 gold; a top item 10–30 gold; one fully crafted with a boss shard and two top
gems 60–100 gold; a 12 h tavern hire 50 silver – 2 gold; a carry 2–10 gold. (Before Phase
14, in copper: a meal 5 c, gear 2–5 s, a component 10–40 s, a top item 1–3 g.) **12.1
(2026-12-24) is tighter and wins where the two differ**: the bottom of this scale stands
(the meal, standard gear, the gold), its top is open with the owner.
Death-drop in contested zones and housing remain open and are not in this version.

Also proposed: stacking of materials is **not** in v1 (every component is a row and a slot;
the `quantity` column of 2026-10-07 could carry them, MODES.md 11.1);
the 120 min contract timeout; the cap on a single coin grant (1 gold before Phase 14; **5
gold** with the new scale, `MAX_GRANT` in the hub); no self-hire; one copy
of an avatar per squad; a recipient who left the zone before its kill is reported forfeits
(Phase 7).

### 12.4 Review log

**Phase 12 (2026-10-02, PARTY.md)** made trades something two people ask for standing
together, gave them ends, changed what a member's contribution to a kill is (work, not
damage alone: proposed, PARTY.md 11) and made a hire name its price and keep its build.

**Phase 11 (2026-10-02, ITEMS.md)** added what is worn and moved buying to the zone; its
proposed numbers and open decisions are ITEMS.md 9 (among them: the storage is reached from
anywhere; buy orders were filled from anywhere until 2026-12-24, 10). The economy's requests of a session are
now limited per account (five a second, twenty in hand).

**2026-10-01, design reviewed by Gemini 3.1 Pro** (before the module was finished):
- Accepted: the ledger invariant was worded as a sum of the ledger, which is volume, not supply
  (now the two `audit` invariants in 1); the every-other-layer salvage let a crafter pad with a
  junk shard to choose which expensive part survives (now ⌊k/2⌋ by an unsteerable hash); a
  stall that could not be emptied never expired and was 12 free slots on a blocked tile (close
  always succeeds, storage overflows and locks deposits and new stalls); a lagging client could
  accept an offer it had not seen (accept names the version); a party could hold escrow hostage
  by never finishing (120 min refund); guild chests had no capacity (48, at most 200); the
  minimum-one rule contradicted the more-parties-than-components rule (reworded); an owner
  logging in during a hire was undefined (defined, no refund).
- Already covered by the code: checked multiplication and bounded prices for buy orders; zero
  coin moves return before taking any lock; trade capacity as a net change.
- Rejected: collateral forfeited to the buyer on a wipe (a buyer could then sabotage a run to
  collect it; wipes are recorded on the public contract ledger instead); a minimum rank to
  deposit into guild chests (the free chest is the point of PLAN.md 5.7, and items are not free
  to create); stacking materials now (a schema change the director should decide; proposed
  above as open).

**2026-10-01, implementation reviewed by Gemini 3.1 Pro** (after the scam suite passed), and
by the author in parallel; the two reviews overlapped:
- Accepted and fixed, found by both: `trade_accept` took the trade row before the holders while
  `craft` and `decompose` took the holder before the trade row (now holders, trade rows, items
  everywhere; a destroyed item leaves its trades before any item row is locked); `stall_buy` and
  `buy_order_fill` took the listing or order row before the holders while `stall_close` and
  `buy_order_cancel` did the reverse (now holders first, then the row, re-read under the lock);
  `hire`, `contract_accept` and `contract_report` took holders one `move_coin` at a time (now
  one ordered `lock_holders` call up front; `grant_components` likewise).
- Accepted: the total of a buy order was capped at 10^12 although price and quantity are each
  bounded and their product fits (the cap on the total is gone).
- Found by the author only: every coin drop and every hire queued on the single `source` or
  `sink` row (they now keep no balance and take no lock; created and burned are sums of their
  ledger rows, with indexes on both ledger columns); `Drop` and `Pickup` were client requests,
  so a client could take anything on the zone's ground from anywhere (they are zone requests
  now: only the zone knows where a character stands); a deadlock or serialization victim was
  reported as an internal error (now `Busy`, nothing happened, repeat); `hire` read the
  avatar's location without locking the character row.
- Nothing rejected.

Measured on the development machine (debug build, Postgres 18 on the same host): the scam
suite is 15 tests in 1.6 s; the storm test (six characters trading, selling, filling, crafting,
contracting and receiving drops against each other at once) runs 792 operations in 1.4 to 1.5 s,
**520 to 560 per second**, with no deadlock victim and a sound audit, five runs out of five.
