# The start phase: from the title screen to the rite (v1, 2026-12-23)

The contract for the first thirty minutes of the game: what they are for, what was decided about
them, what was rejected and why, and which document and which package carries each part. It was
written on the day the work began. Most of it is **not built yet**: section 13 says what is on
`main`, and until a package merges the game plays as the older sections say (MATRIX.md 20,
SKILLS.md 5).

Two people decide here. **The owner** is Marko Pezo; where he said something himself it is quoted
as he wrote it. **The acting director** is Claude, deciding on his behalf under those words; the
owner can overrule any of it. Every decision below is of 2026-12-23 unless it carries another
date. Finding ids (UX-01, SD-18, ...) are those of the review board of 2026-12-16: seven
reviewers, 148 findings on main 76f3ba0. The board, the five area plans, the interface mockups and
the to-scale map plans are not in the repository; what matters of them is said here in words.

## 1. Why, and what stays

The owner, 2026-12-23:

> "there is game engine, and the game has a lot of flaws, and is only started, mostly
> proof of concept. Now we had several reviews of player journey at start, character
> selection + stats + skill... it's still fairly confusing and many things are machine
> language still. There was also review done in artifact, some things I agreed with, so I
> propose from you to build something more meaningful. Yes we can go past mem cap, we can
> go with proper models, player should have proper maps for stages and unlocking, I also
> agree with test + commit approach instead of blind commit to skills and stats. UI
> redesign is also welcome. [...] make the game really great as it was supposed to be"

> "Just let's try to get to proper game start phase where player can really enjoy that
> part and understand and start playing, later we will focus on story"

The board's verdict was "The engine is ready. The front door isn't." A new player met a permanent
build chosen blind (UX-01, SD-08), a body seen from behind in underwear (UX-03, VIS-05), content
keys on the hotbar (UX-09, CA-01), no coin and no weapon (UX-12), skills the creation screen
promised and the world took away (UX-02), and a travel list that refused without saying why
(UX-17, CA-09).

**Kept**, by the acting director:

- The engine and the interface toolkit (ARCH-01, ARCH-02). The redesign happens in the toolkit,
  the skin and the screens. Rejected: porting to another engine or UI framework.
- The three control modes, the eight bodies, the element matrix, the Essence and the ladder as
  systems. Rejected: one mode only for the start (the board offered it twice).
- **Combat numbers are frozen**, but for two defects: the shields missed the tenth cut of
  2026-10-22 (SD-06: 1, 1 and 2 ST a blocked hit, from 12, 8 and 16), and Spirit's effect on
  statuses had no floor (SD-04: held between 0.6 and 1.3). Two neighbouring rules were left alone
  and went to the owner (section 14).

**Out of scope**: the story, the loop after the rite, the social layer, combat rebalancing. Names
are plain and live in data, so the story can rename the world in one file.

**Tone**, by the owner, 2026-12-23, answering a proposal to make the Whelp older (SN-07):

> "whelps age stays as is, we don't care about 'minor' in game [...] it's a game, should be
> great and not care about ageism, political correctnes, racism or anything else, it needs to
> be real, as they were in 90s"

The Whelp is a boy of fourteen. Content and copy are frank and of their world: nothing is
softened, made vague or age-neutral for ratings, store pages or anyone's comfort. Bodies are
described plainly by sex, age and build. WORDS.md 3.1 carries the rule for copy.

## 2. The goal, and how "done" is judged

**The first thirty minutes, from the title screen to the rite, are something a new player
understands without help, enjoys, and wants to continue.** Done means all seven:

1. **Cold eyes.** A fresh reader shown only a 1080p capture of any screen between the title and
   the rite can say what it is, what each number means and what to do next. No screen needs a
   wiki.
2. **No machine language.** No content key, id, engine term or unit reaches a screen, and a lint
   in the tests keeps it so.
3. **Power in the first minute.** From "Begin" to the first blow landed, with a real weapon and
   the body's own skill, in under 60 seconds. The first unlock, with a banner, in under 5 minutes.
4. **Test, then commit.** Skills, points, elements and control style are never chosen blind or for
   ever before they were played. The commit is one explicit, explained moment.
5. **A place, with stages.** The journey runs through proper maps. Each stage is a recognisable
   place; a map of the stages shows what each unlocks; a marker leads there.
6. **It looks like a game.** Sky, fog, shadows, true-colour textures, dressed bodies seen from the
   front, enemies that look like their names, a HUD with hierarchy.
7. **It holds.** CI and the nightly gates green, the budgets of section 10 kept, the whole journey
   played by script in the real client, captured at 1080p, and running on the owner's own network.

A visual change is judged on a 1920×1080 capture of the real client (`scripts/dev/stage.sh`,
BUILDING.md, "A stage per slot"). A passing layout test is not proof of how a screen looks.

The journey, beat by beat:

1. **Title.** The game's name over a real scene; errors in words.
2. **Who are you?** Eight bodies from the front, dressed and armed. Pick one.
3. **How do you play?** Three control styles, a sentence each, and what the hands do.
4. **Name, then Begin.** The character arrives at the Yard's gateway, weapon in hand.
5. **The first minute.** Move, look, strike a dummy: a prompt each, once.
6. **The Yard.** The master teaches the guard; the rack and the build page invite trying things.
7. **The town.** The smith, the market and the purse get a line each. The road is signed.
8. **The descent.** A squad is lent. Each room looks like its lesson and ends in a banner.
9. **The Warden.** A boss that reads as one. A death says why and what to try.
10. **The rite.** The altar, the card, the commit. The Signature wakes, the arena opens.

**From the switch-over on, the beats happen in Monastery Valley's monastery (2026-12-30; Josip's
order of that day, board card TB-190; decided, not built: until the switch-over of `docs/WORLD.md`
16 today's Town is the start, as written above).** Josip: "regarding the starting point, I want it
to be in that monastery", and, asked how much moves there, "whole training ground". The ten beats
and their order stay; where they happen changes:

- **4 and 5** at the Yard's Gateway, inside the monastery's wall, above the outer court: the prior
  greets the newcomer where it arrives, and the first dummy stands within thirty metres. 2026-12-31
  (TB-199): the first spawns stand there, facing into the Yard, and the nearest dummy stands 18 to
  23 m from every one of them (in the heart 36 to 42 m, beyond the 25 m the client sees creatures
  at); the prior's post is placed by the people's card (TB-216; posted 2026-12-31 at that place,
  10 m from the first spawns, facing them: `docs/WORLD.md` 16). Rejected: the first spawns in the
  outer court (the nearest dummy 56 m off, 5 m higher and behind the Gateway). Later the same day
  (TB-201): the spawns face north-east. The first frame holds the three dummies on its left, 13
  to 17 m off, and the church with its tower on its right, at 16:9 and at 4:3. The prior's place
  is left at local (8, 12) between two fires, in that frame (`docs/WORLD.md` 16).
- **6, the Yard** is the training ground inside the monastery's wall: the practice ground with its
  racks, the range, the three rings and their masters (3.3). Beside it a monk, brother Toma, asks
  six questions that teach the kit (section 5, "Toma's questions"). They are offered: nothing
  waits for them.
- **7, the town** moves behind the rite. The smith and the market stand on the Green, about a
  kilometre down the valley, and are the first stop of a bound character on its way to the valley's
  three fights and the Narrows.
- **8 and 9** are reached by the cart track from the monastery's gate to the Old Quarry, about 660 m,
  where the Dungeon's door is.
- **10** is at the altar of the monastery's church, where Sveti Ćiril, the head of the house,
  stands. 2026-12-31 (TB-216): he stands on the dais beside the altar, on the side away from the
  Rite's witnesses, facing the one who kneels; the scene plays with him there (`docs/WORLD.md` 16).
  2027-01-01 (TB-291): a brother of the house, the sacristan, stands in the choir before the
  dais's steps, north of the axis: off the Rite's place and its marks, out of the line from the
  nave to Sveti Ćiril.

Goal 3 holds as it is: the first blow inside 60 seconds and the first unlock inside 5 minutes, on
the land as in the Town. Rejected: the arrival alone moved and the Yard left in the valley's heart
(the planning's first proposal; Josip chose the whole training ground); questions that hold the
journey back (they would move goal 3's two limits and would have to work in today's Town, which
shares `journey.toml`); a start pocket built of hills round the monastery (the wall and the 78 m
the court stands over the Green are the pocket; `docs/WORLD.md` 16). The record of the day is
`docs/world/monastery/`.

## 3. Play first, commit at the rite

The owner: "I also agree with test + commit approach instead of blind commit to skills and stats."
Everything in this section follows from that sentence.

**Creation is identity.** It asks for what a newcomer can judge: the body, the control style, the
name. The first screen is valid as it opens and one button leads on. Points and elements are not
asked: a character starts with its body's suggested spread and element (`bodies.toml`; without a
`suggest` row the spread is computed from the body's floors). The body and the name are permanent
from creation, and the screen says so. This answers UX-01, UX-06, PM-03 and CA-18. Rejected:
keeping the points on the creation screen with better explanations; a newcomer has nothing to
judge them by.

### 3.1 Unbound and bound

A character is **unbound** from creation until it performs the rite. While unbound, its thirty
points, its elements and its control style may be changed freely and as often as wanted, in the
world, alive and out of a fight, in the dungeon too. Pools are kept, so a change is no free heal.
From the rite on the character is **bound** and nothing is redone, as the owner decided on
2026-10-20.

- **Bound is derived**: the trial row `rite` exists. There is no flag to drift from it.
- **The build is the hub's.** Zones stop writing it in saves and handoffs. It changes at creation,
  in the repair at entry, and by the hub's `SetBuild`, which refuses a bound character and another
  body. Found on the way: until now a preset put on in the arena was saved as the character's own
  build, body included, so "for ever" was not true.
- **A team zone's choice is worn there and never saved**, by the bound too, who are the only ones
  the arena lets in (3.2, "What a bound character is").
- Characters that passed the old `rite` trial are bound. The others are unbound.

Rejected: a fee for each change (it taxes the people who know least); a time limit (the commit
should be an act, not a clock); a trainer (gone since 2026-10-20 and not missed).

This reopens what MATRIX.md 20 closed, for unbound characters only: MATRIX.md 20 is amended
and 25 says how it is built (J2, 2026-12-23).

### 3.2 The rite

The rite is an act, performed at an altar (`gm_altar`), and it is the commit. The Warden's fall is
a trial of its own, `warden`, and only allows the rite. The altar then raises a card: the whole
build in plain words, the weapon and the form its Essence will take, a warning that this cannot be
changed, and a box to tick. The keyboard starts on "Not yet". Walking away changes nothing: the
player may rebuild, practise, buy another weapon and come back.

Performing it is one transaction of the hub: the build is bound, the Essence wakes in the chosen
weapon, the Signature joins the bar, the arena opens.

- **Any weapon carried**, worn or in the bag, that takes a form may be chosen, the one in hand
  offered first. The Essence no longer takes the form of whatever was in hand at the kill (SD-18).
  It must be one the character's control style can hold (added 2026-12-24, seen on the card in the
  real client): the rite fixes the style for good, and the Essence moves only between weapons of one
  form, so First Person was offered its bag's dagger, and nothing else, for a Signature it could
  never have used. Its bow or crossbow is offered; with a musket alone it binds without one.
- **A firearm takes no form.** Its owner may bind without an Essence and wake it once later, at an
  altar, with a weapon that takes one.
- **Two altars**: one behind the Warden's chamber and one in the town. The dungeon's creatures
  return after 600 s and the Warden after 120, and a player who left to practise should not have to
  clear it again to bind.
  Both are named wherever the rite is the next step (2026-12-25; a winner killed on the way to the
  one had never heard of the other, B-29): the stage's own sentence in the Dungeon, and the first
  line of advice on the death card of one who falls there with nothing but the rite before him
  ("The altar in the Town will do as well.").

Rejected: binding at the Warden's death, as before (SN-03: the one story beat of the game landed
as a toast). SKILLS.md 4 is updated by J5.

**As built (2026-12-24, J5 and RITE-1; HUB.md 3.9 and PROTOCOL.md 44 and 50 carry the messages,
CLIENT.md 4.8 the card).**

- **The card is the hub's.** `Altar` at a `gm_altar` (the stall's rule of reach; alive, in
  person, out of the fight lock, neither the character nor its squad in an engaged
  encounter, and no weapon of the practice rack in its hands) is answered with `RiteCard`:
  whether the rite may be performed, the build as the
  hub holds it, the weapons that may be chosen with the form each would wake, whether the one
  in hand takes none, and the Essence that is awake already. Looking writes nothing.
- **The bind fixes the build the card showed, or nothing.** A build has a number, raised at
  every write (MATRIX.md 25.2). The card comes with the number of the build it shows; the
  bind names it; the hub, holding the character's row, refuses when the row's number is
  another ("Your build changed since the altar showed it. Look at the altar again."). A change
  of build and the rite each hold that row, so one waits for the other and reads what it
  wrote. Rejected: binding whatever the row holds (a change that landed late would be fixed
  unseen); sending the whole build back to be compared (the number says the same, and is what
  a zone already knows its body by).
- **All six stages before it** (section 5, "In order"), read from the pack, the first blow
  too. The passes are written in their order already; it is asked once more under the lock,
  because this act cannot be undone. The altar behind the Warden stands in a room that is
  shut until he is dead, so "too early" is said in the town alone: "The Rite is the end of the
  journey. Finish the Hall first.", by the client in place of a card and by the hub to a bind,
  from one place (`gm_words::order::rite_waits`).
  *(2027-01-01, TB-294: beside a person who speaks the Rite is offered only when it can be
  begun.* Sveti Ćiril stands at the church's altar, and a newcomer's `E` there asked the altar,
  was refused ("Finish Arrival first.") and never heard him. Now while a stage of the journey's
  own before the Rite is not passed and a person who speaks stands in reach, the prompt and `E`
  are the person's (`person.ciril.hello`); once the Rite can be begun, or a bound character's
  Essence can wake, the altar is offered as before, and an altar with nobody in reach refuses as
  before. The client works it out from the journey it holds and the pack's stages by the hub's
  rule (`rite::first_missing`; the client's `rite_open`, `App::altar_first`); the zone and the
  hub are unchanged. Rejected: the refusal and the greeting at one key (two lines at once); the
  person always first (the Rite would never be offered beside him); Ćiril moved out of the
  altar's reach (the land, and he belongs at it).)
- **One transaction**: the trial `rite`, the Essence's form and the item it sits in. Then
  the zone tells the client `Bound`, and what the reading after it brings: the journey, the
  kit with the Signature when the weapon in hand holds the Essence, and what opened.
- **An answer that is late is waited for.** The player is told once (`RiteLate`), and the card
  goes: its "Not yet" promises that nothing changes, and by then the rite may be done. Nothing
  else is asked for the character meanwhile; when the answer comes the rite is done or it is
  not, and the player is told which. An answer that never comes is healed by the card: it says
  `bound`.
- **The Warden's fall wakes nothing and opens nothing** since this was built: the Essence
  wakes at the rite, and the arena's zone asks for `rite` alone. A character whose Essence
  the Warden's fall woke in the hours before (SKILLS.md 4) keeps it and binds without a
  choice of weapon.

**The act is a moment (2026-12-25, RITE-2; PLAY-B's B-32: "everything points to this altar from
the title on, and then it is a button"), and since 2026-12-26 a scene the zone plays** (the row
`rite` of the scenes' table, docs/SCENES.md; the owner, 2026-12-25: "Same at the altar"). Between
"Bind this build" and the banner the game holds still for three seconds, from the hub's answer
on: the windows and the HUD go, two bars come, the eye stands beside the altar and draws in, he
is put 112 units before the altar's stone, off its step, turned to it, and kneels, the altar's
fires rise in the colour of his first element, the Essence goes over from the stone to his hands
in 22 threads of light, and the Signature is named, large and alone. Then he stands and the
banner says the rest. **Whoever of his party stands within 256 units of the stone is a witness**:
put in ranks beside him, standing, turned to the stone, shown the same scene (his colour, his
Signature's name); the companions the Dungeon lends stand among them (they sat down with him
until then, by accident). Nobody else is moved or told anything; to an onlooker he kneels and the
witnesses stand. It is told and not decided: the build is bound before the first of it, and the
scene gives nothing and takes nothing. **Nobody in it can be hurt, and a blow that would have
landed on one of them ends it at once** (docs/SCENES.md 3.3, 3.5: the Warden may stand again
behind one, section 5); so does a fight that comes into the room. A watcher may look away
(`Space` or `Esc`, from 0.6 s): his eye and his HUD are his, and the banner comes then; his body
keeps its place until the scene is over. Where the scene cannot be played (the word came late,
`RiteLate`, and he has gone from the altar; somebody of the cast fights; another scene holds
him) there is none and the banner comes alone. `crates/gm-server/src/zone/rite.rs`
(`rite_scene`), `crates/gm-client/src/app/moments/altar.rs`; CLIENT.md 4.8 and 4.11, LOOK.md
13.14. *Rejected:* a card with the name on it (one more card is what was wrong with it). *Until
2026-12-26* the client played it alone (`act.rs`, main a45ea720): a zone's scene was rejected
then because a body that cannot act for three seconds could be killed in them, which a held
body cannot be.

**What another weapon would wake is on the card (2026-12-25, B-33).** One chooses among the kinds
of weapon carried, and most carry one: the card says so ("Your Essence wakes in the weapon you
choose here. You carry one: the Sword."), says how long the signature needs until it is ready
again (B-36), and "Other weapons" puts what each of the others would wake in the build's place,
those alone that his control style holds. Whoever wants one of them chooses "Not yet" and comes
back with it.

For one day (2026-12-23 to 24) the hub wrote `rite` at the Warden's fall, which bound a
character unasked; migration 0023 took those rows back (HUB.md 3.9).

**What a bound character is** (2026-12-24). It is a character with a `rite` row, and this is
everything that is different for it:

| | Unbound | Bound |
|---|---|---|
| Points, elements, control style | free, out of a fight, as often as wanted | fixed for good. The hub refuses a change in words; the character's page draws no control |
| Body, name | fixed since creation | fixed |
| What it wears and carries, its bar | free | free. The weapon in hand still decides the kit |
| The Signature | none | on the bar while the weapon in hand holds the Essence; the smith moves the Essence to another weapon of its form for a fee (SKILLS.md 4) |
| Bound without an Essence (a firearm) | – | one late waking, at any altar, with a weapon that takes a form |
| The arena | shut: "The Arena opens when you are bound." | open |
| The dungeon's rooms | open one by one (section 5) | all open |
| The Warden's role trials | not told | told |
| The practice ground | the rack, every cell open | the same: nothing tried there leaves it |

**In the arena a ready-made build is a costume.** A character fights there as it was bound. It may
switch to one of the content's presets, worn from the next respawn until it leaves the arena and
never saved: what it bound is what it comes home as (MATRIX.md 25). This was asked as an open
question while the arena still let the unbound in (section 14 of 2026-12-23: "may they be worn
there at all?"). It stays as it is, on the acting director's word: the presets are how a build one
has not bound is tried against people, they cost and keep nothing, and the arena's balance is
measured on them. Rejected: a bound character that may wear nothing else (everybody in the arena is
bound now, so that would take the presets out of the game); a preset that stays on after the visit
(it would be the change of build the rite ended).

### 3.3 The Yard, the practice ground

Inside the practice ground a character tries what it has not earned: every weapon family from a
rack, every cell of the kit that weapon and body would have after the ladder, the weapon's
Signature form, every element, every spread, all three control styles. There are dummies, a firing
range, and a Sparring Master who hits back.

On the land the practice ground stands inside the monastery's wall from the switch-over on
(2026-12-30, section 2): the same areas under the same keys, with the same rules below. What an
answer to one of Toma's questions is, is in section 5: practising proves nothing there either.

- **Practice is a state of the zone, not items.** The rack swaps a weapon in virtually. No loaner
  exists at the hub, so none can be carried out, sold, traded, stored or broken down. Leaving the
  area, dying or travelling ends it and puts the own weapon back.
- The area is a `gm_area` with `practice "1"`. Outside it the ladder's locks hold.
- A practice weapon has no make: the gear's edge is zero. Shot is free inside the area.
- **Practising proves nothing.** A fight with a trial's creature that a practising body took part
  in passes no trial. Three of the Sparring Masters, whose trial is the Yard's, stand outside the practice
  ground; the partner inside has no trial.
- A bound character may practise weapons and forms. Its build no longer changes.

Rejected: real loaner items with a mark that the market, the trade, the storage and the smith
would each have to refuse; a separate tutorial mode (teaching happens in the world).

**As built (2026-12-24, package J6; `gm-server/src/zone/practice.rs`).** The state is the zone's
(`HubSlot::practice`): what the rack lent to each hand, whether the form is shown, and what the
end puts back. Everything that plays or shows what a body holds reads the slot, so one refit
turns it on and one turns it off.

- **Begin**: a hub's character, alive, in person, inside a `gm_area` with `practice "1"` (the
  town has two that touch: the practice ground and the range's lane), and in no fight with
  something that fights back. Every cell the weapon and the body would have is on the bar
  (`Worn.locked` is 0). Asked again, it answers the state.
- **Take**: a rack within a stall's reach (120 units): a `gm_rack`, and since 2026-12-25 every
  prop one takes for a weapon rack, marked or not (`control::is_rack`: of the three that stood
  in the Yard one was marked, and the other two answered nobody). It lends the weapons the content has
  a model and an Attack for that the body's control style holds (First Person: what shoots; the
  others: no gun), and out of First Person the pieces for the off hand (the shields, the
  focus); of the rack's `family` where the map names one. A two-handed weapon leaves the off
  hand empty, and a piece is taken only beside a one-handed weapon. Both hands are as asked:
  empty is the own again, and putting everything back needs no rack. Taking begins the
  practice.
- **Form**: the Essence form of the weapon in the main hand, the rack's or the own, as the
  Signature, whatever the character's own Essence is. A gun takes none, in words.
- **A practice weapon has no make**: while a hand holds one the gear's edge, its status on a
  blow and its mount's stamina are nought (a rack's off-hand piece: the block's stamina as
  written). What the armour takes off stands. A reading of the hub that comes meanwhile is
  kept, and the end puts the hub's numbers back.
- **Shot is free**: behind every gun a practising body holds is its stack's cap (30 balls),
  and a load takes nothing from the hub's stack, the rack's gun's and the own gun's alike. At
  the end the own gun holds what it held when the practice began, and the reserve is what the
  character carries.
- **End**: asked for (never refused); or by itself for a body that is dead, on its way to
  another zone or outside every practice ground, looked at once a tick; a body that leaves the
  zone takes the state with it. A wear is refused while a hand holds something of the rack
  ("Put the practice weapon back on the rack first."); with nothing lent, what is worn changes
  as anywhere and the practice goes on.
- **What only stands locks nothing** (decided here, 2026-12-24). The fight lock (ten seconds
  after any damage) and the dummies' encounter (engaged until fifteen seconds after its last
  blow) would make the rack a place to stand idle between two swings. So Begin, Take and Form
  ask one thing: that the body, or its squad, is on the ledger of no engaged encounter whose
  creatures do more than stand (`Director::fighting`). A blow at a dummy is no such fight: a
  weapon is taken with the last swing still in the air. The sparring partner and a master are:
  refused until that fight is cleared or lets go. A practising body's change of build asks the
  same and no more (MATRIX.md 25.1), so a spread, an element or a control style is tried between
  two blows at a dummy. Nothing is healed by any of it: the pools stand; a refit clears the
  effects on the body, as a change of gear does. Rejected: the fight lock as it guards wearing
  (the plan's first text).
- **A change of control style while practising**: the hub changes the hands with the style and
  remembers the others (MATRIX.md 25.2); the rack's weapon stays over them if the new style
  holds it and goes back by itself if not; the client is told one kit, of the hands the body
  ends with, and the state again after it, since what the rack lends follows the style.
- **Practising proves nothing, for anybody**, as built: a practising body that hurts a creature
  of an encounter with a trial, is hurt by one, puts an effect on one, or mends or puts an
  effect on somebody who fights one, marks that fight; so does a bolt or an area it loosed while
  practising for as long as that lasts, wherever the body is by then, and so does a body for as
  long as it carries an effect a practising body put on it. When the encounter is cleared the
  verdict of **every** candidate is `Practised`: no pass, nothing reported to the hub, whatever
  anyone's part was. The mark goes when the encounter is cleared or resets. `arrival` is not
  judged this way: the first blow on a dummy counts there too. (The mark was the practising body's
  alone until the review of 2026-12-24, S-13: its friend then passed the Yard beside a kit
  nobody had earned.) A stranger who practises in the range's lane cannot spoil the lesson of the
  third master's pupil any more, whose ring is across the lane's fence: since 2026-12-25 a master
  takes no blow but his pupil's (section 5). Rejected:
  taking the practising body's work off the ledger (the ledger is being rebuilt by another
  package, and a blow that fells the creature cannot be taken back).
- **A kit costs nothing there either**: one used while practising heals and is not spent at the
  hub (the bar counts what is carried again). Nothing is carried out by it but health, which a
  rest in the town gives for nothing too.
- **The player's half** (2026-12-25, `gm-client/src/rack.rs`, `app/rack_view.rs`; CLIENT.md 4.5.3).
  Until then only a bot asked, and a player who pressed `E` at a rack full of weapons got nothing
  (playtest A-22). `E` at a rack opens its window: everything that hangs there, what each would
  put on the bar, and why these hands cannot take one of another control style. *Take it* lends it
  with its Signature (the client asks for `Form(true)` by itself: a player tries a weapon, not a
  switch); *Put it back* ends the practice. "Practice" stands by the name for as long as something
  is lent, and the end is said in a sentence with its reason. The client keeps no practice with
  nothing in hand: the zone's `Begin` alone, or what a change of style leaves, opens every cell
  and makes the next fight prove nothing, and nobody would see why.
- **The man inside the practice ground is a Sparring Master like the others** (2026-12-25; until
  then this said "not built: the sparring partner as a creature of its own"). The map posts him
  as the encounter `spar`, three steps from the dummies, and no trial named that: he was the first
  man every new player met, he had the name and the face of the ones who count, he struck first,
  and beating him was nothing (three players of three that morning beat him twice). He counts now
  (section 5, "The Sparring Master teaches": a trial is of a creature, not of an encounter's name),
  and whoever fights him with something of the rack is told at once that it does not. Rejected:
  a partner under a name of his own, to be fought freely (the first man one meets had better be
  the one who teaches; a master may be fought again after he is beaten; and the map would have
  to say which of two men who look the same he is).

Tests: `gm-server/tests/practice.rs` (twelve, over the real protocol against a hub and the
town) and `zone::practice::tests` (five: death and travel, a map without a ground, the gear's
term, the marks, the rounds).

## 4. The starter kit

Nothing shown at creation is missing on arrival (UX-02, UX-12, PM-05, CA-22). A new character owns
its Body skill from the first second and arrives with:

| Body | In hand | Suggested element | Style offered first |
|---|---|---|---|
| Brute | greataxe | ground | Action |
| Veteran | crossbow | none | Action |
| Soldier | sword and shield | water | Action |
| Huntress | bow | air | Action |
| Sorceress | staff | fire | Classic |
| Elder | wand and focus | grass | Classic |
| Whelp | spear | none | Action |
| Thief | dagger | air | Action |

- **Everyone**: 3 kits, and **no coin**. The made things are of tin and oak, the smith's
  cheapest, so iron is the first upgrade. A newcomer's first silver is the Yard's, won in a
  fight; gear is found, earned or forged from found parts in the first days (ECONOMY.md 12.1).
  - *Changed 2026-12-24.* The owner: "20 silver should be a lot in game, rewards should be more
    like 1-2 silver". Until then the purse was 20 and the Yard paid 30 more, counted as "one iron
    weapon of another family at the smith (15 + 5 and a fee of 20) and change": a gold in the
    first hour, with what the Hall and the Warden paid. And the director, the same day: **nothing
    is given in coin for making a character.** An account holds ten characters, none can be
    deleted, and an account is free: a purse at creation is coin for clicking, 20 silver an
    account even at 2 a character, and it leaves by the trade window. Rejected: a purse that buys
    a weapon on the first day; a purse of 2 (it stood for an hour).
  - **The made things stay with their character** (the weapon, the off hand, the musket): worn
    and carried, and refused by a trade, a stall, the storage and salvage; and nothing at all
    leaves a character before the Yard (ECONOMY.md 9.2, 2026-12-24). The kits and the shot are
    stacks and carry no mark.
- **First Person**: a musket and 30 balls beside the body's weapon, at creation or at the first
  switch to the style, once.
- **A touch device** is offered Classic first; the other two are marked as best with a mouse and a
  keyboard.
- **No armour.** Clothes are part of each body's model, not items, and carry no numbers. A jerkin
  on everyone would hide what tells the eight apart, and a newcomer's combat numbers stay a bare
  body's. Rejected: a jerkin or a robe with trousers for everyone (the first plan of the kit).
- The hub grants it in one transaction, once a character, from the economy's source with the
  reason `starter`. Existing unbound characters get it at the hub's first start. The bots
  (the accounts an operator marked, HUB.md 2.1) get nothing.
- **It is no faucet of coin** (it was, for a day: 20 silver a character, ten characters an
  account). What is left of it, three kits a character that is past the Yard, is counted in
  ECONOMY.md 9.2.
- A new character appears at `gm_spawn` with `first "1"`, at the Yard's gateway. On the land, from
  the switch-over on, the first spawns stand at the Yard's Gateway, inside the monastery's wall,
  above the outer court (2026-12-31, TB-199; section 2).

## 5. The journey and its ladder

The journey is a fixed list of stages, and it is data: `assets/content/journey.toml`, compiled
into the content pack that the hub, the zones and the clients share (ARCH-13).

| Stage | What to do | Opens | Pays once |
|---|---|---|---|
| Arrival | strike a dummy | nothing: Attack, Guard and Body skill are there from the start | – |
| The Yard | the Sparring Master's three rounds: land blows on him, turn one of his, use the body skill | the Second move | 1 silver |
| The Gate | break the shield-bearer | the Weapon skill | – |
| The Hall | clear the pack | – | 2 silver, and a refill: the kits up to 3, the shot to a full stack |
| The Antechamber | kill the venomers **and** wash their venom off at the shrine | – (the lesson of the shrine) | – |
| The Warden | bring him down | the rite may be performed | his own loot: 3 parts and 2 silver a kill, the party's; and a bandage to each one he pays (2026-12-25) |
| The Rite | perform it at an altar | the Signature, the arena | – |

After it the map points at what the world offers next: the smith, the arena, hiring.

**Toma's questions (2026-12-30; Josip's order, board cards TB-218 to TB-222 and TB-224; decided, not built).**
Josip: "I want it to have enough quests so it will let player become somewhat familiar of the
class he plays", and "can we also add Toma Akvinski as one of the questgivers". What is decided,
and what the cards build:

- **Six questions, one for each cell of the bar**: Attack, Guard, Body skill, Second move, Weapon
  skill, Signature. A question is keyed by its cell and never by an ability's name, because a cell
  belongs to the weapon in hand and to the control style and only the Body skill is the body's
  (`gm-core`'s kit), and because the abilities are being changed. The cell's name and what it does
  are read from the content pack at the moment brother Toma asks.
- **The first three are answered in the fight with a Sparring Master**, whose three rounds
  already ask for a blow landed, a blow turned and the Body skill. The other three are deeds done
  with the cell the ladder has just opened: the Second move after the Yard's pass, the Weapon skill
  in the Dungeon after the Gate, the Signature after the rite. (Until the tester's read of
  2026-12-30 this said "in the Sparring Master's three rounds": a round can be done without the
  cell it is named for, so an answer is the cell's own use and not the round; the contract below.)
- **Offered.** A question holds nothing back: no stage, no room, no gate and no reward of the
  ladder waits for an answer.
- **A question is not a stage.** It is a row of a table of its own in the content pack, and its
  pass is a row of the hub's table of trials. The seven stages, their order, their numbers and the
  objective line's count stay as they are.
- **It pays no coin**, so ECONOMY.md 12.1 stands. An answer lights one Glagolitic letter in the
  monastery's cloister for the one who gave it.
- **No log.** The one who asks is marked in the world, the question stands under the objective
  line, and the journey's tab lists the six.
- **A cell a character does not have** (in First Person the Guard; a weapon may have no skill; a
  gun takes no form) is said to be empty, and its question is not asked. (Until 2026-12-30 this
  said "First Person has two cells", which the kit's rule does not say: First Person holds a
  second weapon, and a bow in it takes a form at the Rite.)

The full contract (what a deed is, the words, the rule for a practising body) follows this block;
it was written with the card TB-218 before the code. Rejected: forty-eight written rows, six for each body (four of the
eight starter Second moves are one ability, and a row dies when its ability is renamed); questions
as stages between the seven (the objective line's readers, the master's "stage before his" and the
coin ledger count the seven); required questions (section 2). The laws of PLAN.md 0 stand: no
levels, no experience, nobody is asked to kill or bring a number of anything.

**Toma's questions, the contract (2026-12-30, card TB-218; decided, not built; the cards TB-219 to
TB-222 and TB-224 build it and say here what they built).** *Amended three times the same day after the
tester's reads of it against the code (first seven sentences false or at odds with each
other and five cases undecided; then three places where "tells" could still not be judged; then,
with the zone built, one case too harsh): what changed is listed under "Rejected and withdrawn" at the block's end.*

*The six.* A question is a row of the pack's table of quests (`assets/content/quests.toml`,
CONTENT.md 3.5). Its row says its key, who asks (a person's role: `toma`), its cell, the trial
that opens it, whom its deed is done against, the map its deed is done on, and its letter.

| Key | Cell | Asked from | Answered by | Where | Letter |
|---|---|---|---|---|---|
| `toma_attack` | Attack | the first second | the Attack lands on a Sparring Master | the Yard's map | Az |
| `toma_guard` | Guard | the first second | the Guard turns a Sparring Master's blow | the Yard's map | Buki |
| `toma_body` | Body skill | the first second | the Body skill is used as a Sparring Master's pupil | the Yard's map | Vidi |
| `toma_second` | Second move | the Yard passed | the Second move is used | the Yard's map | Glagolje |
| `toma_weapon` | Weapon skill | the Gate passed | the Weapon skill is used | the Dungeon | Dobro |
| `toma_signature` | Signature | the Rite done | the Signature is used | the Yard's map | Jest |

"Used" for the last three is "used so that it tells", below. The Yard's map is the map the Yard's trial names
(`town`): the Town's own map today, and the land's first build, which a zone serves under the
same name and which holds the monastery (WORLD.md 16; the switch-over keeps the name). So one row
serves both, and a deed done in the old Town answers as one done in the monastery does.

The letters are the first six of Sveti Ćiril's, in their order, on the first six piers of the
cloister's east arcade (WORLD.md 16). Read together they are the old sentence the letters' names
make: *Az, Buki, Vidi, Glagolje, Dobro, Jest*.

*What an answer is.* An answer is a deed the zone sees, never a word said to brother Toma, and it
is always **the asked cell's own ability, used by the character's own body**. What "used" asks
is said cell by cell below.

- **The cell is the kit's**, not a place on the bar: the Attack, the Second move, the Guard, the
  body's own skill, the weapon's skill and the Signature as `gm-core`'s kit gives them to the
  hands, the element and the control style the character has at that moment, opened by the
  ladder. In First Person the first weapon's Attack is the Attack and the second weapon's is the
  Second move, as the kit has them.
- **So that it tells** (the Second move, the Weapon skill, the Signature). Which of two kinds an
  ability is, is read from its row, never from a list of names:
  - *An ability that deals damage of its own* (its own steps hold damage over nothing; what a
    status does later is not its own) answers when a blow that the zone knows as its own lands
    on a creature that is not of the character's side. A training dummy is such a creature. A
    blow into the air is no answer.
  - *Every other ability* (it mends, it hides, it quickens, it stands a banner, it lays a cloud,
    it roars a foe weak, it strips an effect) answers when it has been **carried through**: the
    last step of its script has resolved, whoever it reached and whether or not anybody needed
    it. A recovery cut short afterwards (by a dash, a cancel, the next blow of a chain) takes
    nothing back. A script cut before its last step (a stagger, a blow that breaks a casting,
    the body let go) is no answer.
- **The Attack lands on a Sparring Master** when a blow the zone knows as the Attack's, or a
  later blow of its chain, hits a creature of the Yard's trial, whether or not his guard took
  part of it. A blow he parries has not landed.
- **The Guard turns a Sparring Master's blow** when the character parries a blow of a creature of
  the Yard's trial, or holds its guard against one so that the guard takes some of it and is not
  broken by it. A blow that breaks the guard was not turned. A blow left by stepping out of its
  shape is no answer, for a body with a guard or without one, though the master counts it for
  his round.
- **The Body skill is used as a Sparring Master's pupil** when, in any step in which a Sparring
  Master has that character as his pupil (in his lesson, in any round of it, standing or on his
  knee), the skill's script is running on the character's own body. That is exactly what the
  master himself takes for "used": whenever he counts his third round by a skill that was truly
  used, the question is answered in the same step. It is not judged by where the skill lands or
  how it ends, for a skill that harms and for one that does not alike: he yields in that step,
  and a blow that lands after it finds a man who takes no more blows. So a skill begun in his
  lesson answers at its start, and a skill whose own blow is what begins the lesson, or that is
  still running when the lesson begins, answers at the lesson's first step. A character with no
  skill to use has an empty cell: the master's round is done for it and no question is answered.
- **Any creature of the Yard's trial will do**, the man inside the practice ground too: a
  Sparring Master is known by his kind, not by his fight's name. Each of the three is answered at
  its deed, not at a round's end and not at the Yard's pass: the master may count other things
  for a round (any blow, a companion's blow, a turned blow as two, a blow left) and none of that
  is an answer. A training dummy answers the Second move and the Signature and not the first
  three.
- **Own body.** A companion's deed, a friend's deed and a squad's deed answer nothing for anybody
  else, although the master counts a companion's blow for his pupil's round. Each character
  answers for itself, in a party as alone.
- **A practising body answers nothing** (section 3.3: something of the rack in a hand, or the
  practice ground's opened cells): it is the body's own state that is asked, at the moment of the
  deed. A fight that somebody else's practice has marked answers as any other for a body that
  does not practise: the mark guards a trial's pass, and a question's deed is the cell's own use,
  which nobody else's rack can lend. The first blow's exception for `arrival` does not reach the
  questions.
- **Once.** An answer is on the books for good, as a passed trial is, and by the same road: the
  pack carries each question among its trials as an act of its map (a key and a map, no
  encounter, as `arrival` is), so the hub takes it from a zone of that map and writes one row of
  its table of trials. It pays nothing and waits for nothing there. It survives the Rite, a
  change of weapon and a change of style. It is never taken back and never asked again.
- **The zone judges the opening.** The hub does not: the zone reports a deed only for a question
  whose opening trial the character has passed.
- **No order but the opening.** The six wait for nothing among themselves.
- **Nobody is given an answer.** A character that passed the Yard before the questions existed
  has no answers: it fights a Sparring Master again (he may be fought again after he is beaten)
  or uses the cell, and the letter is lit then. Nothing is written at a rollout.
- **Without a hub** a zone does with an answer what it does with a pass.

*It holds nothing back.* No stage, no room, no gate, no cell, no coin and no price waits for an
answer, and no answer waits for brother Toma to have been spoken to: a deed done by one who never
met him is an answer, and its letter is lit. The books hold answers only. Whether Toma was heard
is the client's to know, as a person's greeting is (WORLD.md 16, "A person who speaks").

*An empty cell.* Where the asked cell holds nothing in the character's own hands (in First Person
the Guard; a weapon may have no skill; a gun takes no form), the question is not asked and nothing
answers it: brother Toma says the cell is empty, and the journey's tab says so in the question's
row. It waits. If the hands change and the cell holds something, it is asked like any other.

*What brother Toma says.* `E` at him: he says the first question, in the table's order, that is
open, not answered and not empty, over his head as a person's greeting is said. Its sentence is
his own for the ability in the cell where the words have one, and the plain one with the
ability's name where they have none. `E` again: the next such question, and round again. With a
cell empty he says so once for it. With nothing open he says which stage he waits for; with all
six answered he says the letters' names and what they mean together.

*What a player sees.*

- **A mark over brother Toma** while he has a question that is open, not answered, not empty and
  not yet heard on this client. *(2027-01-01, TB-294.)* Drawn over his head and kept clear of by
  the names, it had a Sparring Master's name, 13 m behind him, lifted over it: seen from the
  court the star hung directly under "Sparring Master" and read as his. Now:
  - where the giver's name is drawn (within 28 m and in sight), the mark is on his name's plate,
    at its left end, and goes wherever the name is set;
  - where it is not (too far for a name: the court sees Toma from 96 m, the gate from 160 m; in
    a phone's frame, beyond the few that are named), the mark stands alone over his head as
    before, the star one walks to, but only where no name or plate stands within a plate's
    height of it, so that it is never read as another's;
  - every giver who waits has his mark, not only the first found (`HudFacts::asks`).
  Rejected: the mark on the plate only (the star from the court and the gate was lost); the
  mark directly over the plate (a name lifted over his stands on it); Toma moved away from the
  master (the land, and a second giver can stand anywhere).
- **A second line under the objective line**, smaller: what to do for the question last heard.
  It never stands before he was heard, and it goes when the question is answered. It names no
  key: the client's own lesson for a cell (section 6, `teach.*`) names the key at the moment the
  cell opens. *(2026-12-31, after the tester's read of TB-221: it is a block set apart after all
  of the stage's own lines, its task, the task's explanation and what it earns, under a rule of
  its own and the label `questions.asks` ("Brother Toma asks"), in the quieter ink, so that a
  player reads the stage whole and then, apart, what somebody asks of him: directly under the
  task it fell between a stage's task and that task's explanation, and read as part of it. While
  the client's own lesson for the same cell stands, the block waits, and shows when that lesson
  has ended. Rejected: the two standing together, which said one thing twice.)*
- **The journey's tab** lists the six under a heading of their own, each with its cell's name and
  its state: answered, with the letter's name; open, with what to do; later, with the stage it
  waits for; empty. *(2026-12-31, TB-221: on a page of the tab, reached by a button in its foot
  beside the map's, `questions.show` "Toma's questions", and back by `questions.stages`; the
  page's head is `questions.title`. The character window's 240 dots of list hold the seven
  stages and no more. The button is there from the first second, heard or not: it is how one
  who has not met him learns that somebody has questions. The tab opens on the stages at every
  opening of the window. Rejected: one scrolled column, the questions under the stages, which
  hides them until scrolled; the stages' list scrolled, five of seven shown, with the six
  always under it, which breaks the stages' list.)*
- **At an answer**: one short line (a toast, not a banner: the master may be speaking) that names
  the letter, and the letter's plaque in the cloister is lit for that character from then on
  (TB-222 gives a prop the condition `passed:<key>`; a prop knows only `open:` and `locked:`
  today).

*The words* are WORDS.md 2.9 and 4 (the families `quest` and `questsay`). Brother Toma speaks as
the rest of the game does (second person, plain, no exclamation mark), dry, and in questions. He
never says a key's name, "kit" or "trainer" (the lint bans both words), and a question never
names a body.

Rejected and withdrawn:

- **A master's round done as the answer** (this block's first text): the strike round counts any
  blow, a turned blow as two and a companion's blow as the pupil's; the turn round is done by
  stepping out; the skill round is skipped when the skill was used earlier in the fight. A round
  can be done without the cell it is named for.
- **"Whoever passed the Yard has answered the first three"** (the first text): it gave an answer
  for a round done by other means and for a cell that may have been empty, and a rule that is no
  row lights no plaque.
- **"First Person has the Attack and the Body skill"** (the first text): the kit says otherwise.
- **Practice marking a question for everybody in the fight**, as it marks a trial: see above.
- **A mend that must reach somebody who needed it.**
- **A letter for an empty cell** (the review's proposal: a lit letter would stand for nothing
  learned, and a change of hands before a stage would light it).
- **An answer only after Toma was asked** (one more row on the books and a message from the
  client for a talk that today is the client's alone; and a deed done before meeting him would be
  done for nothing).
- **A blow into the air as an answer** (the question is whether the cell is known, and a miss
  shows it is not). It holds for an ability that deals damage of its own. One that only puts an
  effect on a foe (a roar, a cloud, a stripping bolt) answers when carried through, foe or no
  foe: the zone is told of a blow by its ability and of an effect it is not, and a third fact in
  the simulation for these few was not worth its price.
- **"Ran to its end"** (the second text): a script cut in its recovery after every step had
  resolved told nothing, so a mend that had landed and was dashed out of was no answer.
- **The Body skill judged as the other cells are** (the second text): the master yields at the
  skill's start, so a harmless skill ended and a harming one landed after the fight, and only a
  pupil who used it before the third round was answered.
- **The Body skill judged only at its start** (the third text): a pupil who opened the lesson
  with the skill's own blow was not yet a pupil when it started, the master then counted it for
  his third round, and the pupil passed the Yard without the answer (the tester's third read,
  over the protocol, with a soldier's Mighty Strike).
- **A banner at each answer** (three would fall into the master's lesson).

*As built by TB-219 (2026-12-30):* the six are rows of `assets/content/quests.toml` (CONTENT.md
3.5), in the pack, each carried among the trials as an act of its map, which is how the hub writes
an answer with no new code and pays nothing for it. A row has no kind of deed (every answer is the
cell's own use); `against` names the trial whose creature the first three are done against
(`yard`), and must be a trial of a creature on the question's map. Decided on the way: the
opening is the trial whose pass opens a question (`yard`, `gate`, `rite`: a stage's, whose name
the words say); the Yard's map is `town`, the Town's and the land's (the journey's land is served
from a directory called `town`, and the switch-over keeps the Yard's row at `town`), so a question
is answered in the Town and in the valley alike, and the Weapon skill's in `dungeon`; brother Toma is
a person of `creatures.toml`, posted nowhere, so that the one who asks exists (his post, look and
words are TB-216's); his own sentences are `questsay.<ability>.ask`, a family code can ask by key.
Posted 2026-12-31 (TB-216) in the Yard on the land, in his own look (the scholar): 13 m from the
Sparring Master and off his front, beside the way to him from the dummies and the rack
(`docs/WORLD.md` 16).

*As built by TB-220 (2026-12-30):* the zone judges the deed in `gm-server`'s `zone/questions.rs`,
from the step's events after the director has read them, and the Body skill both just before
and just after (`skills_used`, with `gm-ai`'s `Director::master_of`, which says whose pupil a
character is, in a round or on his knee). The simulation tells two facts for it and nothing else (its own commits,
MODES.md): each `Hit` names the ability whose blow it was, and `Carried` names an ability whose
script's last step has resolved. An answer goes to the hub as a pass of the question's act
(`report_pass`, no card), once: it waits on the slot until the hub answers, and after a refusal
the next deed asks again; on the books, the zone puts the key on the character's journey and
sends the client `Journey`, as the hub sends no reading for a pass that is no stage's. Decided on
the way: an ability "deals damage of its own" when a step of its row is a blow, a bolt or an area
with damage over nothing, or a bolt that bursts into such an area (the burst's blows name the
bolt); a blow that names no ability (a status's pulse, a riposte) answers nothing; a body
practises when it is in the practice state or, for a thrown blow, when a bolt or an area it threw
while practising is still out (a boon of somebody else's practice on it does not count); a Body
skill row with no `against` would answer at its start with no teacher (no row has none). Changed
the same day after the tester's third read (086880ba0): the Body skill was judged once a script,
at its first step, and a Mighty Strike that opened the lesson answered nothing while the master
counted it; it is now judged in every step while it runs, before the director's step (a skill
begun in his third round, where he yields) and after it (a blow of the skill that began his
lesson in that step), which is when the master's `watch` reads it. TB-221 reads answers as
question keys in `Journey.passed` (stages and answers share that list; `ContentPack::quests` says
which is which), and must work out an empty cell from its own kit as the zone does
(`questions::cell_abilities`). TB-222's `passed:<key>` is the same list.

*As built by TB-221 (2026-12-31):* the client's half is `gm-client`'s `quests.rs` (where a
question stands for the character: answered, later, empty or open, from the pack's table, the
zone's journey and the client's own sheet), with the empty cell by `Sheet::cell_abilities`,
moved into `gm-core` so that the zone and the client read one rule. A giver of questions is
somebody who speaks by the pack's table, with no greeting of his own (`person.toma`, name and
prompt, came with this card; TB-216 keeps the row and adds his look and post). `E` at him:
`Toma::speak` (his own sentence where `questsay` has the ability's key, else the plain one;
an empty cell once a run of the client, then on). Heard: a mark `heard.<key>` among the
settings' lessons of the character (`settings.toml` natively, the browser's storage on the
web): on another device, or after a fresh settings file, he is marked again and nothing is
lost. The mark is the skin's `mark_new` where his words would stand, and none while he speaks
(`#hud.asks`; since 2027-01-01, TB-294, `#hud.asks.<entity>`, on his name's plate by
`draw_tag`, or alone by `hud_tags` where his name is not drawn); the block is the objective's
paper's last, after the stage's own lines, under
its rule and label (`#hud.question`), and waits while the lesson of its cell is up
(`quests::lesson_of`, the teaching lane's id): the question asked last on this run, else the
last `heard.` mark. Nothing is drawn over a head, words or mark, while a window is up (under
the window the words ran down across the bar; since TB-294 the mark, on a name or alone, keeps
off a window as the names do). The toast is the toasts'
lane's (`quest.<key>`), raised by a journey that brings a question's key and not at a login.
The foot of the tab's stages' page has the picked stage's line across the tab and the rule
line beside the buttons: beside three buttons the longest line had no room. Decided on the
way: with only empty cells left he says each again in turn. Changed after the tester's read:
a question whose stage has not passed is later only where the cell will hold something once
that stage opens it (`Sheet::cell_opens`: the kit with the ladder's locks lifted), and empty
where it will not (a gun's weapon skill); the Signature before the Rite stays later, as the
sheet cannot tell whether the hands will take a form. For TB-222: an answer is a question's key in `Journey.passed`, on the client as
`o.hud.journey`; the letter's name is `quest.<key>.letter`.

*As built by TB-222 (2026-12-31):* the lit letter is a prop's condition. `when` takes two more
words beside `open:` and `locked:`: `passed:<key>`, drawn once the character has that trial or
question on its journey, and `unpassed:<key>`, drawn while it has not, and for nobody's
journey (offline, or before the zone has said it: every letter stands plain). Each of the six
is two props on its pier in `cloister.csv` (WORLD.md 16, the stones), the plain one under
`unpassed:` and the designer's gilded twin under `passed:`. The client keeps the journey's
passed keys beside the open zones (`keep_gates`, every online frame), so a character who
answers in the cloister sees the letter change in the frames after the answer's journey,
where he stands. A letter has no box, and a piece's prop with a `when` writes no collider and
no shadow, so nothing of a gilded letter is in the bake or the world: the cloister's light is
the same bytes. `gm-tools map check` refuses a `passed:`/`unpassed:` key that is no trial or
question of the pack (`open:` and `locked:` are held to their form only).

*Any giver's quests (2027-01-01, card TB-306; Josip's "more quest npcs inside").* The table is
no longer brother Toma's alone: any person of the pack may give quests beside his six, by rows
of `quests.toml`, with one arm a kind of deed in the zone and one in the client. It ships no new
quest; his six behave as above, to the letter. What holds now:

- **A row names its kind of deed** by that kind's field, one a row (`QuestDef::deed`,
  `gm_core::trial::Deed`). One kind today: `cell`, with `against`, judged as this contract says.
  A later kind (to speak to people, to carry a thing to a person, to take a thing at a place:
  TB-307 to TB-309) is a field of its own, an arm in `zone/questions.rs` and one in the client's
  `quests.rs`. A quest of several parts will keep each part as an act of the pack's trials with
  a key of its own, as an answer is one, so that the hub keeps progress with no new table.
- **`letter` is optional**: a quest may light none. Where given it is 1 to 6 and lit by one
  quest of the table. **One question a cell is a giver's rule**: two givers may ask of one cell,
  and one deed answers both, each reported.
- Every quest is optional, as the six are, so no flag says so; `after` is the one rule of opening.
- **The client keeps a turn for each giver**: `E` at one does not move another's. The block
  under the objective is the quest heard last, whoever gave it, under `questions.asks` with his
  name ("Brother Toma asks"); what a giver says when all his are answered is his own
  (`person.<role>.done`; Toma's is the letters' sentence, as before). The mark over a giver is
  card TB-294's.
- **The journey's tab**: the table's first giver (brother Toma) keeps his page as it is; the
  quests of other givers stand on a page of their own (`questions.more`), reached by the same
  button (the stages, his questions, the others, the stages again), a row a quest: the giver's
  name over where it stands (done, with a letter's name where it lights one; open, with its
  `do`; later, with the stage; a cell's deed empty). While the pack has no such quest the button
  and the pages are as before.

Rejected: an "optional" flag (every quest is optional by this contract); a page for each giver
(the three quests to come have a giver each: three pages of one row); one question a cell for the
whole table (the prior could never ask of a cell Toma asks of).

*Speaking to people, and a quest's parts (2027-01-01, card TB-307; prior Dobrovit's "Count my
brethren").* Speaking to a person was the client's alone; now the zone hears of it. What holds:

- **`E` at a person who speaks** says what it said before and also tells the zone whom
  (`FromClient::Talk`, PROTOCOL.md 70), for every such person: the client keeps no rule of
  which people matter. The zone takes it as a deed only when the entity is a living person of
  the pack (an `npc` with a role) within 1.25 times the client's reach of the character's own
  living body (the two see positions a moment apart), and drops anything else without a
  word; it takes at most four a second from one connection, in the bucket of the screens'
  requests.
- **The kind `speak`**: a row names the persons to greet, by role. Each is **a part**, done in
  any order, reported and written exactly as an answer is, under an act of its own,
  `<key>_<role>`: the hub keeps the progress with no table of its own, and the zone and the
  client read it from the journey's `passed`. With every part on the books, `E` at the giver
  answers the quest. Parts count from the moment the quest is open (its `after` passed),
  whether or not the giver was heard; nobody is given a part he did not do.
- **What a giver says**, for every giver: while none of his quests is open he says his
  `hello` if he has one (the prior goes on sending newcomers to the dummies), and what he
  said before if he has none (Toma); an open quest not finished: its `ask`, again while its
  parts are in work; every part in: `E` answers it and he says its `thanks`; after that,
  `person.<role>.done`.
- **What a player sees**: under the objective, "Prior Dobrovit asks" and the quest's `do`
  with its count (`{done}` of `{max}`); every part in, its `back` line; the journey tab's
  page the same, and "Done" at the answer. On that page another giver's quest is headed by a
  name of its own (`quest.<key>.name`, asked by the words check of every quest with no cell),
  the giver's name beside it in the quieter ink: headed by the giver alone, two quests of one
  giver read alike (the tester's judgement of TB-306 in the game). The mark over the giver while the quest is open
  and not heard, and again when every part is in and he waits. At the answer a line as at
  one of Toma's, the quest's own `done` in place of a letter's.

Rejected: a rule in the client of whom to tell (bytes, and the zone knows the quests); parts as
a counter on the hub (a table of its own, where an act per part needs none); counting only after
the giver was heard (the walk a newcomer made before would be done for nothing).

*Carrying a thing (2027-01-02, card TB-308; the gardener's "Herbs for the infirmary").* The kind
`carry`: a row names the person the thing goes to (`carry = "infirmarian"`). What holds:

- **The thing is a part of the quest, not an item in the bag**: taking it is the part
  `<key>_taken`, written by the hub as every part is; handing it over answers the quest. No
  grant, no item row, no icon. Nothing is lost by dying, leaving the zone or logging out: the
  part is on the books. The words make the basket felt.
- While the quest is open, **`E` at the giver takes the thing**: he says the quest's `ask` as
  he gives it, so hearing and taking are one `E`. With it taken, **`E` at the receiver answers
  the quest** and he says its `thanks`; without it he says his own `hello`, and so does the
  giver once he has given it. The taking is one rule in the zone (`Run::takes`), whoever or
  whatever gives the thing: TB-309 adds a place, and a receiver who is the giver himself.
- **What a player sees**: the giver's mark while the quest is open and not taken; the
  receiver's mark while the thing is on its way to him (`quests::waits` answers for him too:
  somebody here has something for you to do); under the objective the giver's block with the
  quest's `do` before it is taken and its `back` (where to carry it) after; at the answer its
  `done`; on the other givers' page the row by its name.
- **The block under the objective follows the quest being worked on**, for every quest: it is
  the quest heard last or advanced last, whichever came later (a part written, a brother greeted
  or the basket taken, makes its quest the one under the objective; `quests::advanced`). Until
  then a word with brother Toma took the count of the brethren off the objective (the tester's
  judgement of TB-307). *(2027-01-02, the tester's judgement of TB-308; `quests::shown`.)* The
  rule in full: **among the quests heard on this client and still open, the one heard or
  advanced last.** Never a quest not heard (a brother greeted before the prior was heard does
  not put the count there). A hearing wins over what its own `E` writes (the gardener's basket
  heard at the `E` that also greets him for the count and gives the basket: the basket stands;
  the parts written by speaking to the person a quest was just heard from move nothing). Never
  empty while such a quest is open: when the one shown is answered, the block falls back to the
  open heard quest heard or advanced last (this connection's order, then the order the
  character's `heard` marks were learned in, which is all a new login has).

Rejected: a real item, with the hub's grant and hand-in, an item's row and picture, and rules for
selling, dropping, trading and dying with a thing that is a quest's (the plan's second round,
with the rewards).

*Taking a thing at a place (2027-01-02, card TB-309; brother Krševan's "A Ringed Stone").* The
kind `take`: a row names a place of the land by its key (`take = "<place>"`). `E` at the place,
while the quest is open, takes the thing (the part `<key>_taken`, as a carried thing's); with it
taken, `E` at the giver answers the quest, and the giver's mark stands while it is on its way
back (`QuestDef::back_to`). **The place is a `gm_goal` of the land keyed with the row's place**
(`gm_goal key=ringed_stone`): a kind of point both sides already read in the same order
(`goals_in`), which the journey's marks are, and which the land's check already holds to a cell
a body reaches. `E` within the stall's reach of it, while the quest is open and the thing not
taken, sends `FromClient::Take` with the goal's number (PROTOCOL.md 72); the zone takes it by
the shrine's rule of reach (a press a few steps early waits for them, `press.rs`) as the deed
`Told::Took`, which takes the thing of every open take quest whose place that goal is; from out
of reach it is dropped without a word. Rejected: a new kind of point (`gm_take`), which the
land's vocabulary, its check and its picture would all have to learn for what a keyed goal
already is; the place's key on the wire, where a goal's number is what `Use` already sends for a
fixture. **What a player sees** (the client, `quests::to_take`): the place has no model (the
quarry is full of stone; a mark in the land is the land's to dress), so the words carry it. Within
the stall's reach of the goal, while a quest heard on this client is open and its thing not taken,
the prompt names the place (`quest.<key>.at`) and the deed (`quest.<key>.take`), and `E` sends
`Take`; a quest not heard here gives no prompt and no `E` (the stone is not found before it is
asked for). The zone's pass of the part brings the row's `taken` line as a toast (`quests::lit`,
where a carried thing's taking, said by its giver, has none). Under the objective, while the thing
is to be taken in this map, a second line names the place and its distance in the tracker's own
sentence (`{place} · {dist}`): the journey's pointer in words, for a spot in a quarry (rejected:
a mark drawn over the place in the world, as the stage's waypoint is, which would be new drawing
code in the browser build for one quest). Taken, the block says `back` and the giver's mark
stands. *For the land's session (the tester's note, 2027-01-02):* the prompt shows only within
the stall's reach of the point (about 4 m), so the last few metres are a hunt by the distance line;
a thing in the world at the point (a heap of ringed stones, a marked block) would end the hunt,
and is the land's to dress when it will. **On the journey's page of other givers** a quest open
but not heard on this client says that its giver has a task (`questions.state_unheard`, "{who}
has a task."), not its deed, for every kind of deed: a newcomer who reads the page before the giver
is not sent to a place where nothing can be taken yet. Brother Toma's page is as it was. **The land's point**
(the card's last commit): `gm_goal key=ringed_stone` at 72491 108562 8104 in the valley's table, on
the Old Quarry's gravel floor among strewn stones, about 9 m west of the path from the signpost
before the quarry's mouth to the Dungeon's door: where a newcomer on his way there passes, off the
journey bot's line, where a body comes to rest; the land's goals count one more (23 in the first
land, 29 in the lake's, 37 in the country).

**Stages in parts (2026-12-27, K12; the valley study W6 4.1, its E8).** A stage may name its part
(`part = "valley"`; none, or `journey`: the journey's own, an empty string in the pack, so that
every table and test of the seven reads as before). The pack carries it to the hub, the zones and
every client (a field of `StageDef`, so `Content` on the wire grows by it: the protocol's number is
the integration's to take). What holds now: the tracker's "Stage n of total", the stage's card,
the Rite's card and the roster count within the stage's part (`ContentPack::in_part`); the
journey's tab names the picked stage's part over the list (the journey's title, or
`journey.part_valley`, "Monastery Valley", the row as the switch-over's words write it), counts
the done of that part, and draws a rule where a part begins. "In order" (below) holds among the journey's own stages alone: a stage of another part waits for
none and holds none back, in the world (`shut_by`: no room of it is shut) and on the books
(`ladder::first_comes`), as W6 4 asks of the valley's three (free of order, before the Rite too).
The Rite asks for the stages before it of its own part only (`rite::first_missing`). Where a
character stands is still the first stage not passed in the pack's order, so the valley's rows,
appended after the Rite, are the tracker's once it is done. No row is added to `journey.toml`
here (the valley's come with the switch-over); a second part is proved in gm-content's and the
hub's tests. Rejected: "In order" within each part (the Spring's room would be shut to an
unbound newcomer who had not cleared Orchard Wood, against W6 4); a table of its own for a part
(two lists for every reader where one field does).

**A stage's goal in its own zone (2026-12-27, K12; W6 1.3 and 7, its E9).** The tracker takes
the `gm_goal` of a stage's key in the stage's zone, and in another zone's map only where it is
no raid's (a map a raid of the pack is played in, `fixtures.toml`: the Dungeon; until review RV12,
finding 8, "a map with fixtures", which the first door on the land would have turned); else it
points `to:<zone>`. So once the Rite is
the valley's (`zone = "town"` at the switch-over), the Dungeon's altar room does not catch its
pointer and the way out does, and the Dungeon's map stays byte for byte. Rejected: W6's rule as
written, "only in the stage's zone": while the Rite is still the Dungeon's, it would point
today's Town (and the land's church) at the Dungeon's door instead of the altar beside the body,
after the raid that held the Warden has closed and a new raid's altar room is shut again;
renaming the Dungeon's goal `rite` (a rebuilt map for a client's rule).

**The way goes on by one step at a time (2026-12-25, RITE-2; B-38).** The tracker's paper said
"The Arena is open. The smith and the Tavern have more now." and pointed nowhere. Now it goes on
as it did for the stages, one thing with its mark in the world and its metres: the smith's forge,
and once it was opened the Arena, and once one stood in it that the rest is one's own and on the
map. No eighth stage: the rows are `[[after]]` of `journey.toml`, in their order, those that have
a sentence for the tracker (`stage.after.<key>_step`); nothing is passed or paid. What a character
has been shown is kept by its client, beside the lessons it had. Under the step to the forge
stands **what can be made of the parts one carries and what it costs**, which the client
asks of the hub (the forge's own question): "A new Sword of your Iron and Ash costs 5 silver
there. You have 5 silver." Where the purse does not reach, in red, what is lacking and who leaves coin. The
numbers behind it, for the owner's prices (section 14): a first journey leaves 5 silver; the
Warden's three parts cost 10 to forge, his iron and ash without the basalt 5; the Signature stays
in the old weapon until the Essence is moved, 20; what pays again is the Warden alone, 2 a kill.

**The Arena says what it is (2026-12-25, B-35).** On the first entry a banner: two sides, blue
names beside one and red ones to strike; no rounds and no prize, who falls stands again in a
moment; how one leaves. The tracker says the place and what one does there, and how many one felled
and how often one fell since one came (`HudState::kills` and `deaths`, which the next Welcome
forgets: an earlier visit and a death elsewhere are not in it). A foe's plate has a red line
(LOOK.md 13.4), there and everywhere. Not decided here, for the owner: rounds, a count or a
prize; seconds of peace after arriving (somebody was struck in his first).

- **A stage pays its coin once an account** (2026-12-24, ECONOMY.md 9.2): an account's second
  character passes the same stages, has the same cells and the Hall's refill, and no coin; its
  verdict says who had it. **The Yard opens the world's trade**: until it is passed nothing
  leaves a character (no trade, stall, storage, hire or order), and the smith and the forge are
  open.
- **The coin is at the owner's scale** (changed 2026-12-24; ECONOMY.md 12.1 is the binding table).
  Before: the Yard 30 silver, the Hall 20, the Warden's drop 30, on a purse of 20: a gold in the
  first hour. The owner: "20 silver should be a lot in game, rewards should be more like 1-2
  silver ... like 100g should be buy everything few times over". Now no reward is above 2 silver
  for one person, a boss's coin is the whole party's, and nothing is given for making a
  character. A first journey walked alone, measured (`gm-hub/tests/journey.rs`,
  `a_first_journey_leaves_five_silver_and_none_of_it_before_a_fight`; and the journey gate,
  three bodies on a real hub and zones):

  | After | Purse |
  |---|---|
  | Creation | 0 |
  | The Yard | 1 |
  | The Hall | 3 |
  | The Warden's drop | 5 (4 each for two who fell him together) |

  What that buys is ECONOMY.md 12.2, the price ladder of 2026-12-25 (the owner: "2-5s for a
  run + health kit sounds ok, for 5s player should be able to buy some rounds"): after the
  Yard a bandage or ten balls (a silver a lot at the supplier's stall); after the Hall a
  piece of armour of the starter's make for an empty place (3: at the armour seller's, or
  tin, oak and the forging at the smith's); after the Warden the forging of his three
  parts into a weapon of 85 (5, exactly the purse). Every later run pays 2 silver and a
  bandage, which the Warden drops to each one he pays. (Until then: no gear, the forging of
  those parts at 10, and a bandage at 10 at the one stall that sold them.)
  The journey gate (`scripts/check-journey.sh`) holds every number of this table on the hub's
  books, for three bodies.

- **"The Gate opens the trick" was rejected**, though the first draft had it: the trick *is* the
  body skill, which is now there from the start. The Weapon skill moved to the Gate because at the
  Hall it would arrive after the fight it is for.
- **The stairs teach what the Warden asks** (decided 2026-12-25 by the director on what three
  blind players met, package J18; it replaces what the bullets under it say of numbers, of who
  opens a fight and of the wash, where the two differ). A new player had one fight before the
  last one: the Shield-bearer struck first and the squad never waited; one raised shield, 1% of
  the work, made the Gate his; the venomers died in nine seconds without him; then the Warden
  killed him in 47.
  - **The squad holds the line** (COMPANIONS.md 9.2). In a room its commander has not passed the
    lent squad guards and heals and does no harm, whoever struck first, until he has struck,
    turned a blow on his guard, healed somebody or put something on a foe. Each row of the panel
    says so ("holds the line for you"). `hold_s` seconds (30) of doing nothing end it, and so
    does his fall or his going away: nobody's idleness freezes a fight.
  - **A stage is his by one of two ways** (`trials.toml`: `own` and `acts`; "The player's own
    part", below, has the measure of a share). A tenth of his party's work, 5% at the Warden; or
    so many of his own acts that told, of one kind: blows that landed, blows he took while he
    held the fight, heals that were needed. Or the last blow, as before. The row is what one with
    his squad is asked; of several people of one party each is asked his share of it (two: half,
    rounded up; `TrialDef::asks`), since each brings a squad to the same foes. The second way is the
    owner's rule kept ("Tank and healer should really not have to deal damage for 'pass'"): next
    to a tank and two who strike, an Elder who heals from the first second of the Warden's fight
    to the last does 8% of its work.
  - **He is told how far he is**: the tracker's bar with the mark that makes the stage his, or
    "5 of 6"; and the card, in his own terms: "Your squad carried this one. Your part 4%. A tenth
    makes it yours.", "You healed 9 times. That makes it yours."
  - **The Gate is a lesson for one.** The lent squad's harm there is 0.6 of what it is
    elsewhere (`squad_harm`, until he has passed; the Hall the same, the Antechamber 0.33), and the Shield-bearer has the Warden's Quake in
    small (`tremor`): a ring under whoever fights him that bursts a second and a half later.
  - **The Antechamber is the lesson of the shrine.** The venomers' thorn leaves **Venom**
    (MATRIX.md 8), which does not pass by itself: a shrine takes it off, or his own Purify; no
    companion's. Two are one chip with a number, and the chip says where to: "to the shrine".
    The verdict waits for whoever has venom on him when the last of them falls; the order to
    wash is given while there is venom on him and not otherwise; at the shrine the water in the
    bowl shines and the venom is seen to leave him, for a second, and then the card comes. The
    venomers throw the Warden's stone in small (`hurled_stone`): slow to leave the hand, stopped
    by a guard.
  - **The bandages he used are his again at the dungeon's door** (HUB.md 3.9), and the card of his
    death says so.
  - **What a First Person body earns at the Gate** is said as it is: its weapon has no skill, and
    the pass is the way to the Hall (`stage.gate.gives_none`).
  - **Who passes** (offline, the real dungeon, the lent squad, a leader without orders, as a
    player has none; of the fights that were won; then the fight's median length and his median
    part):

    | A new character | The Gate | The Hall | The Antechamber | The Warden |
    |---|---|---|---|---|
    | Soldier who fights | 100 of 100; 33 s; 51% | 84 of 84; 18 s; 50% | 100 of 100; 19 s; 44% | 99 of 99; 123 s; 35% |
    | Huntress who fights | 100 of 100; 35 s; 32% | 74 of 75; 20 s; 29% | 99 of 100; 16 s; 44% | 94 of 94; 121 s; 9% |
    | Elder who fights | 100 of 100; 39 s; 36% | 69 of 72; 22 s; 29% | 100 of 100; 21 s; 38% | 99 of 100; 115 s; 14% |
    | Veteran who fights (a crossbow) | 100 of 100; 44 s; 31% | 96 of 100; 23 s; 16% | 97 of 100; 19 s; 30% | 97 of 99; 110 s; 11% |
    | Elder who only heals | 99 of 100; 40 s; 18% | 70 of 70; 30 s; 21% | 98 of 100; 29 s; 29% | 98 of 99; 137 s; 8% |
    | Soldier who only guards | 87 of 87; 64 s; 38% | 61 of 61; 41 s; 27% | 87 of 87; 56 s; 16% | 68 of 68; 166 s; 11% |
    | Veteran who only guards | 66 of 66; 64 s; 32% | 60 of 60; 52 s; 22% | 66 of 66; 67 s; 20% | 5 of 5; 161 s; 6% |
    | Soldier who presses his guard once | 0 of 50 | 0 of 38 | 0 of 50 | 0 of 2 |
    | Soldier who stands there | 0 of 49 | 0 of 27 | 0 of 45 | 0 of 1 |
    | Soldier who stays out of sight | 0 of 42 | 0 of 42 | 0 of 42 | 0 of 34 |

    On main that morning: the Gate 21 to 29 s for the first three, the Hall 14 to 18, the
    Antechamber 9 to 11; a part of 17% at the Gate for the Huntress and the Elder. Everybody who
    fought in the Antechamber had venom on him (97 to 100 of 100). The Yard has no squad: who fells
    the master has the last blow and all of the work. Beside a second new Soldier with a squad of
    his own (24 raids; each is asked half) all of them have 22 to 24 of 24, but for the Soldier who
    only guards: 6 of 17 at the Gate and 13 of 16 in the Hall, because his friend has the enemy's
    eye.
  - **A commander who fights is worth more to his squad than one who hides** (B-24: ten fights of
    one player had shown neither). First tries at the Warden won, 40 raids each: the Soldier 38
    when he fights and 32 when he stays out of sight, the Huntress 35 and 25 of 39, the Elder 34 and
    28 of 38, 38 when she only heals. On main the Soldier had 34 of 40 fighting and 24 of
    30 hiding: with him and the tank at one foe the caster found no line of fire (COMPANIONS.md 9.2).
    (Offline no room is shut: 16 of the 17 tries the Huntress and the Elder lost, of 60 each, had the
    venomers still alive behind them, which the shut chamber does not let happen; with him alone
    they won 83 of 84.) His own blows are 4%
    of what his squad loses, 8% when he swings at whatever stands there (B-48).

- **The player's own part** (decided 2026-12-24 on the measure of COMPANIONS.md 11; the first
  text asked for "a quarter of the damage" at every step). The rule exists to stop the journey
  being cleared **for** someone (the lent squad used to clear the ladder for a player who stood
  still: UX-18, SD-14, PM-11). It is not a damage check.
  - **Where it is asked**: at every fought step (since 2026-12-25; for a day the Hall and the
    Antechamber asked for any work at all, and before that for nothing). Somebody who was elsewhere
    while a squad or a friend cleared the room, or stood in it and did nothing, passes nothing and
    is paid nothing (the reviews' S-06 and E-07).
  - **What is asked**: that the character took part, or struck the last blow. Taking part is one
    measure for the whole game (the loot's share reads the same; COMPANIONS.md 11 has its
    rules): what the character **fought** (damage dealt), **guarded** (the blows the foes aimed
    at it while it held the fight: guarding, using its skills, its taunt standing; a blocked or
    a parried blow in full), **mended** (healing that was needed) and **helped** (a cleanse that
    took something off an ally, a boon on an ally who then fought, a control put on a foe;
    worth little a time, and capped), against the same of its whole party: itself, its party's
    people, their lent companions. The owner, 2026-12-24: "Tank and healer should really not
    have to deal damage for 'pass', taking damage and healing should also count towards
    contribution." So a tank that never deals damage and a healer that only heals have taken
    part. A body that never acts has not, wherever it stands and whatever hits it, and one
    press of a button is not holding a fight. Of a party's people each is asked his share of the
    number (above). The last blow makes any stage one's own. Rejected: counting the blows aimed at a body only if it
    also dealt damage or healed (that morning's rule: it kept the idle body out by making a
    tank swing first).
  - **What is no part**: what a body gives itself. A kit drunk, one's own Regen, one's own
    mending spell on oneself mend the body and are nobody's work and no act: a bystander who
    stands in the swings and drinks has done nothing for the fight (the reviews' S-01, S-14).
  - **Against whom**: the candidate's own party; and when the candidate is a party of one (no
    squad, no people), everybody who fought that encounter, so that a friend outside the party
    carries nobody further than one inside it would.
  - **What a player is told**: its own part, live, while a stage asks for one
    (`FromZone::Part`: the part, what is asked, what the part is made of, and whether its
    guard counts right now), and what the part was made of on the result. A client does not
    work it out from the hits it sees. Until something counts it is a sentence of what would, for
    the body he is (a tank guards, or draws them onto itself where its weapon leaves it no guard; a
    healer heals; the others strike), and never "0%"; then how much, and how much makes it his
    (for a day the number that is asked was kept from him: B-7); then that it counts, by the one or
    two things most of his part is made of ("you healed your side and took their blows"; LOOK.md
    3.5).
  - **A stage fought and not passed says why and what now** (2026-12-24; the review build said
    "The Antechamber: not this time" and nothing more). The verdict carries it as facts
    (`TrialFailure::NotThere`: his squad had won it before he was in it; `OwnShare`: he was
    there and did too little; `Acts`: what he did and what is asked; `role`: which sentence says
    what would have counted; `back`: the seconds until the foes stand there again), and the words
    are one place's (`gm_words::part`): "Your squad did the work while you stood by. Strike, or take
    their blows on your guard, and the fight is yours. They stand again in 10 min."
  - **Measured** (2026-12-24, 8 seeds each on the real dungeon with bots that do one thing;
    COMPANIONS.md 11 has the full tables, the window's measure and what the bots do). Passes
    of 8 at the Gate and at the Warden:

    | Who | Beside the lent squad | Beside a second person who fights, and both squads |
    |---|---|---|
    | The Elder, mending and cleansing only | 8 and 8 | 7 and 8 |
    | The Veteran, guarding and bellowing only | 7; the Warden's fight is never won | 7 and 8 |
    | The Soldier, guarding only | 8; the Warden 1 of 1, 7 runs never won | 5; the Warden 6 of 6 |
    | Standing in the swings and drinking kits | 0; never reaches the Warden | 0 and 0 of 4 |
    | One press of the guard, then nothing | 0; never reaches the Warden | 0 and 0 |
    | Standing in the fight | 0; never reaches the Warden | 0; never judged at the Warden |
    | Standing back | 0 and 0 | 0 and 0 |

    A new character that never strikes loses the Warden with the lent squad alone: the squad is
    a fighter short. Where that fight was lost the tank's part was above what is asked in 49 of
    58. The Soldier has no taunt, and beside a person who fights the Gate's shield-bearer does
    not always turn on him: a guard nothing swings at is not counted. At the Hall and the
    Antechamber ("any work"): the eight bodies fighting pass 64 and 63 of 64; nobody idle
    passes; a pure healer beside a second person has nothing to mend in 2 Halls of 8 and 2
    Antechambers of 6, and the Soldier who only guards is not swung at in 3 and 2 of 8.
  - **How much** is data, a trial at a time (`own` in `trials.toml`, per mille, and `acts`; 0: not
    asked). The tables from here to the end of this bullet are of 2026-12-24, when it was 10 at the
    Yard, the Gate and the Warden: they decided what counts, and what is asked now is measured
    above. What a player reads takes the number from the data, and there is no part and no rule for
    a trial that asks nothing (a role trial).
  - **Measured** with the rule and the number as decided (offline, the real dungeon, 8 seeds a
    body, a new character with the weapon it was given beside the three lent companions;
    COMPANIONS.md 11 has all of it). Passes of 8 at the Gate and at the Warden:

    | Body | Gate | Warden |
    |---|---|---|
    | Brute | 8 | 8 |
    | Soldier | 8 | 7 of 7 |
    | Thief | 8 | 8 |
    | Whelp | 8 | 8 |
    | Sorceress | 8 | 8 |
    | Huntress | 8 | 7 of 7 |
    | Veteran | 7 | 8 |
    | Elder | 8 | 8 |

    A leader who stands back, and one who stands in the fight and never acts: 0 of 8 at either,
    with a part of exactly 0.
  - Rejected: a quarter of the damage (an equal share among four, when the lent companions are
    stronger than a new character: half the bodies could not reach it, and an Elder whose work is
    mending earned nothing); counting the blows an idle body takes (standing in
    the shield-bearer's swings was worth more than a bow's work at the Gate); lowering the number
    for the Warden alone (the gap was at every step).
- **The fight is the player's: a lent squad lets its commander open it** (2026-12-24, package
  J17, on the owner's review build: the squad killed the venomers in 12 to 22 seconds and the
  player who arrived a few seconds late had passed nothing). In the fight of a stage he has not
  passed his squad waits for him; since 2026-12-25 until he has taken part himself ("The stairs
  teach", above; COMPANIONS.md 9.2 has the rule to the letter), and on the day of the numbers
  below only until anybody had struck, or a creature had been after him for 4 seconds. Another person of the party is no lent squad: he waits for nobody,
  and nobody's squad waits for him.

  **Measured** (2026-12-24; offline, the real dungeon, `own_part` of `gm-ai/tests/dungeon.rs`
  with `GM_SILENT=1`, which is a leader who gives no orders, as a player, who has no key for
  any; and `GM_LATE_MS`: he does nothing for that long once a room's creatures can see him).
  The eight new bodies, 8 seeds each, main 7222bbe / with this package:

  | He does nothing for | Gate | Hall | Antechamber | Warden, where won | Dungeon cleared | Its median time | Party deaths |
  |---|---|---|---|---|---|---|---|
  | 0 s | 64 / 64 of 64 | 64 / 64 | 63 / 63 of 63 | 60 of 61 / 60 of 60 | 61 / 59 | 273 / 269 s | 50 / 64 |
  | 3 s | 64 / 64 | 64 / 64 | 64 / 64 | 59 of 59 / 58 of 58 | 59 / 57 | 275 / 284 s | 118 / 123 |
  | 8 s | 64 / 64 | 62 / 64 | 63 / 64 | 62 of 62 / 61 of 61 | 62 / 61 | 284 / 294 s | 51 / 70 |
  | 15 s | 63 / 63 | **51 / 60** | **43 / 64** | 60 of 60 / 62 of 62 | 60 / 62 | 283 / 294 s | 24 / 42 |

  (The Antechamber's passes include the wash, which the bot does at the shrine once the room
  is won.) Deaths and clears differ between two runs of the same rules by as much as these
  columns do, so they were measured again at 32 seeds a body: at 0 s the dungeon cleared in
  95.3% of the runs without the rule and 95.3% with it, with 1.07 and 0.97 deaths a run; at
  3 s 94.9% and 94.1%, 1.40 and 1.32. No cost was found that the measure can see. Leaving the
  Warden out of the rule (9.1 has one of his own) made no difference it could see either:
  93.8% and 95.3%.
  The other manners without orders, of 8 runs a body: the Elder who only mends passes all four
  rooms in 8 of 8, before and after; the Soldier and the Veteran who only guard pass the Gate in
  15 of 16 / 15 of 15 judged, the Hall in 14 of 16 / 15 of 15, the Antechamber in 14 of 16 / 15
  of 15 (their Warden is won once in 16 runs, before and after: a squad a fighter short); one who stands in the
  swings and one who stays out of sight pass nothing, before and after. **With orders** (the
  raid bot of the gates) nothing changes, run for run: an order opens the fight.
- **The Sparring Master teaches** (2026-12-25, package YARD-2; the acting director's word after
  three people who had never seen the game played its start: "The Sparring Master is dead before he
  has taught anything"; four left clicks, five seconds). `gm-ai/src/director/teacher.rs`; the
  numbers are rows of `trials.toml` (`creature`, `rounds`, `blows`, `knee_s`, `rest_s`) and of
  `creatures.toml` (`sight`, `spares`).
  - **Nobody in the Yard strikes first**: his `sight` is 0. He fights who strikes him, or who
    stands before him with a guard raised at him for half a second. So it is for a character and
    not for a visit: also after a return, a travel, a death.
  - **Every man of that name is the Yard**: a trial may name its `creature`, and then every post of
    it on the map is that trial's fight, whatever the map calls the encounter
    (`gm_ai::post_name`).
  - **First things first**: before the first blow on a dummy he sends one there and takes no
    blow; and the first blow is one on a dummy, where the map posts one.
  - **Rounds, not health.** Each asks for one thing, in his own voice, over his head and on the
    tracker: *land eight blows on him* (one of his turned counts as two); *turn one of his shown
    blows* (block it, parry it, or be out of its shape when it lands: the sentence says which, by
    what the hands hold); *use the body's own skill*, on whatever it is for (once in the fight is
    enough, whenever that was: a Sorceress's comes back after twenty seconds). When it is done he
    goes down on a knee, says so and what he wants next, and gets up whole after four seconds.
    After the third he yields: the pass, and the rest. No blow fells him and no blow of his kills:
    they always leave a body three tenths of its health.
  - **One pupil at a time.** Whoever else strikes him is told so and does nothing to him; there are
    four of them. So nobody passes the Yard for another, and nobody spoils it for one.
  - **His ground is the Yard**: the `gm_area`s that hang together with the one he is posted in.
    He comes to whoever fights him anywhere on it, and not a step off it; a blow from outside does
    nothing. When his pupil leaves it for five seconds, or does nothing for twenty, he says that
    it is over, and is whole. 2026-12-31 (the training ground inside the monastery's wall): a
    box that wholly holds another box of that ground is a region round it (the monastery's box
    round the Yard), not his ground, and nothing hangs together through it, also where his post
    stands in both; a box that touches or overlaps one of his without holding it hangs together
    as before. Inside the wall the Spar Master's ground is the Yard, the range and the Gateway,
    and each ring master's the rings. Rejected: taking the precinct as his ground (he would
    follow a pupil to the church), and cutting the monastery's box round the Yard (a seam
    where no area holds the eye). No ground of the Town's map or of a land before the move
    changes by it (`gm-ai` `director/teacher.rs`, `ground_of`, and its tests).
  - **A guard that failed is told why** by a word over the own head: "Early", "Late", "Mid-swing"
    (no guard comes up in an own swing), "Face him".
  - **His blow lands on who stands in its shape when it lands.** Every other creature's still lands
    on where the body stood up to half a second before (COMPANIONS.md 2.1), so that it cannot be
    left late.
  - **A tank and a healer** (the owner's word of 2026-12-24): a guard raised at him begins the
    fight, his blows turned are the first round, the second is a turned blow, and the third is the
    skill, a cleanse as much as a charge. An Elder who never lands a blow passes, in the two
    styles that have a guard.
  - **Measured** (2026-12-25; offline, 16 seeds for each body and style: `gm-ai/tests/yard.rs`,
    `table_of_the_master`). The hands are a **script's, not a person's**: it does what he asks at
    once, one shot in four goes wide, and its guard comes 0.25 to 0.9 s after the wind-up is
    seen. A person who reads his sentence first takes longer. Seconds to the pass (median) and
    the least health on the way, before and since:

    | Body | Action, Classic: before | since | First Person: before | since |
    |---|---|---|---|---|
    | Brute | 3 s, 129 of 130 | 27 s, 109 | 3 s, 129 | 29 s, 106 |
    | Veteran | 6 s, 91 of 94 | 43 s, 42 | 6 s, 91 | 38 s, 46 |
    | Soldier | 3 s, 113 of 114 | 16 s, 107 | 6 s, 112 | 29 s, 90 |
    | Huntress | 4 s, 92 of 94 | 24 s, 70 | 4 s, 92 | 20 s, 78 |
    | Sorceress | 3 s, 73 of 74 | 26 s, 50 | 3 s, 73 | 22 s, 54 |
    | Elder | 15 s, 81 of 86 | 16 s, 72 | 15 s, 81 | 17 s, 74 |
    | Whelp | 5 s, 96 of 98 | 20 s, 78 | 6 s, 96 | 29 s, 66 |
    | Thief | 4 s, 72 of 74 | 17 s, 62 | 5 s, 72 | 15 s, 62 |

    All 384 passed; the longest took 58 s (the Veteran, whose crossbow is slow), and no health
    fell under the three tenths he leaves. **Who only strikes passes with no body** (a minute, 384 of
    384 still at the second round) and does not die of it. **Who never strikes**, the guard alone:
    the Elder and the Soldier 18 s, those who parry a median of 68 s. In First Person nobody has a
    guard (MODES.md), so there the fight begins with a blow and with nothing else.
  - Rejected: more health (of eight new bodies one deals six times what another does: the health
    that keeps a Brute for ten seconds keeps a Veteran for a minute); "he does not fall until one
    blow is turned" alone (the first form of the decision: he stood at his last point of health
    before somebody who had not read it, and the skill was not asked for); a master who falls to
    his pupil's friend; a leash round his ring (an archer stood outside it and shot him to
    death while he watched).
- **The sparring master rests** (2026-12-24, package J17; `rest_s` of the trial `yard`).
  Beaten, he stays down 30 seconds, which the zone says ("The Sparring Master rests for 30 s.
  Then he waits for your first blow."), says again when he is up, and he never strikes first at
  who beat him, for as long as that one stays in the zone. Until then he stood again after five
  seconds and struck the winner while he read: a Soldier who stood still lost 35 of his 109
  health in a minute and a half. Thirty (the director's
  number, kept): the banner and the lines under it stand five seconds each, and with four
  masters nobody waits for one. A master in whose fight somebody practised is up after his five
  seconds. (Since 2026-12-25 he strikes nobody first, whoever it is, and rests on his knee.)
  Since 2027-01-01 (board card TB-259) he gets up when his rest is over wherever he knelt: a
  master who knelt within 24 units of his post used to stay seated, his rest over, until a
  blow reached him (a calm creature at home only idled, and a seat ends on a press, a move or
  a knock); now a calm creature at home presses to rise, no oftener than twice the 500 ms
  getting up takes. The picture journey sets its striker 60 units before the first master's
  post, not 78 (the sword reaches 72 and his radius is 14).
- **Nothing is earned at the arrival** (2026-12-24): what the first blow finds in his hands was
  his from the first second. `stage.arrival.gives` is empty, and the tracker has no "Earns"
  row there; the pass says what it is (`done`: "Your first blow"; `said`: a welcome, and the
  way to the Yard).
- **Doors** (decided 2026-12-25 on the owner's word, built 2026-12-26; it replaces, of "In order"
  below, "In the world", "Held outside, he is not there", "A room that is down stands again", "No
  farm", "A line holds the whole fight", "A party of mixed progress" and "A missed stage is made up
  the same way", and overrules its "Rejected: doors in the map that open for all"). The owner:
  "instead of force fields between zones, we have real doors. The mobs in a zone should guard a key
  or a chest ... killing boss/miniboss/zone should allow opening said chest with key and loot"; and
  the same morning: "no standing up, dungeon reset should happen when everyone leaves dungeon, which
  should happen automatically after 3 minutes after death of final boss". "On the books" stands
  untouched: the hub writes no pass out of its turn.
  - **A raid** is one life of the dungeon, from the moment it is made new to the next. Its doors,
    chests and keys are the zone's and nobody's: everybody inside is of the raid, whatever party he
    is in. **The dungeon is one shared zone, and that is the owner's call** (2026-12-26, asked what
    a second party meets at the door while a raid is inside): "second party or a guest, meets the
    halfway done dungeon, can continue with, can get PvPed and killed, all is good. If person comes
    to finished dungeon, before the reset, still good, will get teleported back out when timer
    hits. Maybe even better, dungeon enterance could or should be temp disabled if dungeon is
    finished and is resetting timer is counting. Unlocked after reset and respawn of everything."
    So whoever comes later joins the raid as it stands (its open doors, its open chests, its
    key), a fight between players there is part of the game, and the Town's door is shut only
    while the clock counts after the last fight. Rejected by this: one raid behind a shut door, a
    dungeon for each party, a handful of dungeons behind one door.
  - **Four doors and four chests**, placed by the map (`gm_fixture`, BUILDING.md "The vocabulary";
    the dungeon's generator derives them from its rooms and stairs) and described by the content
    (`assets/content/fixtures.toml`: a kind's parts, states, what is solid, what `E` starts;
    `gm_core::fixture`). A door stands in the mouth of the stair that leaves a room; a room's chest
    stands by the door its key is for. No door before the Gate (nobody guards anything there).
  - **A shut door is a wall to every body, blow, bolt and line of sight**: one box that the zone
    puts into the world everything is traced against (`FixtureWorld`; the movers, a dash, a blink,
    thrown things, a creature's eyes, the squad's ways), and that a client builds from the states
    the zone told it and gives to its prediction and its camera. It is a wall until the motion
    that opens it is over; then it is none, for everybody, until the dungeon is made new. Nobody is
    held by a line of his own any more, and the pale sheet is gone.
  - **A chest is its room's**: `guarded` while the room's fight is not won (a fight that is reset
    was never won), `ready` when it is, `open` when somebody pressed `E`. It gives the raid the key
    to its door; **the key is no thing**, it is "the chest is open and its door is shut", so nobody
    who leaves can strand anybody. The Warden's chest also holds his drop.
  - **`E`** at a chest or a door, by anybody who stands there, of the party that fought or not:
    alive, in reach (72), a door from its party's side; and then, in this order, what the fixture
    says ("Its guards still stand.", "It is empty. The Hall's key is the raid's.", "Locked. Its
    key lies in the Gate's chest."), the wash ("Wash the venom off at the shrine first.", to one
    who won the Antechamber and carries its venom: his party is not held by him), the fight (2 s
    after the last BLOW he gave or took, `Player::struck_at`: a venom's pulse is none; and no
    engaged ledger). The press starts the scene the kind names for the state it is in (`chest`,
    `chest_warden`, `door` of `scenes.toml`, docs/SCENES.md; shown are the key's name and model, or
    the place beyond the door): the fixture changes at the scene's `state` beat and a chest gives
    at its `gift`, each once whatever ends the scene, and one that nobody watches (bots) is over
    the next tick. A kind without a scene opens by its own motion (a lid 1.0 s, the leaves 1.2 s).
    Who is in a scene presses nothing.
  - **What a chest pays** is what its room paid before and nothing more (ECONOMY.md 12.1): the
    Warden's drop, worked out at his fall as it always was and held by his chest, by character,
    until it is opened; or until somebody it owes leaves (a travel waits for the hub's answer, 8 s
    at most; a dropped line and a stopping zone report first), when all of it goes out and the
    others are told why. The wash a character still owes when his line drops is kept for the
    body he comes back in (the shrine takes it without the venom, which went with the old body),
    until the dungeon is made new. The hub pays who is in the zone, on his way out of it or was in it last.
    **A fight that does not count for him pays him nothing**: the drop is shared among those whose
    turn the Warden's stage is. The Hall's spoils stay on its pass.
  - **Nothing stands up while raiders are inside**: the dungeon's creatures have no return of their
    own (`respawn_s = 0`) and nothing is called back. A room that WON is whole again as before (the
    party out for 5 s, 15 s of quiet with nobody of the fight in it, 15 minutes); who falls gets up
    at the entry and walks back through the doors that stand open.
  - **Who is behind his party** walks through the open door all the same, is told as a later
    room's fight begins that it will not count for him and pays him nothing, and makes his stage up
    in another raid: the books' order stands, so after the first room he misses nothing later is
    his in that raid. Three things keep that rare (the director, on the measure below): beside
    somebody of his party who has the stage already **one act that told makes it his** (`beside` in
    `trials.toml`; not the Warden's, whose pass opens the rite); **every lent squad of the party
    holds the line for him** while he stands in the room or on the stair down to it and has not
    taken part (COMPANIONS.md 9.2); and **a door waits once for a mate who is not at it** ("Ana is
    not at the door. Press again to go on without them.").
    Measured (offline, the real dungeon with its doors, the eight new bodies with the lent squad,
    leaders without orders, a pass counted in its turn alone; the door's scene puts the party at
    the sill; `own_part_of_a_starter_beside_three_recruits`, `logs/DNG-0/raid-measure/`). All four
    stages his in ONE raid, of the raids in which all four rooms were won, on main's measure
    without doors and with nothing called back / as built:

    | The newcomer | Beside | Main's measure | As built |
    |---|---|---|---|
    | fights at once | his lent squad | 126 of 127 | 128 of 128 |
    | fights at once | a second new Soldier | 94 of 96 | 87 of 96 |
    | fights at once | the preset `blade` | 110 of 128 | 116 of 123 |
    | fights at once | the preset `frostweaver` | 89 of 96 | 83 of 92 |
    | looks on 3 s a room | `blade` | 60 of 90 | 79 of 93 |
    | looks on 8 s a room | `blade` | 39 of 90 | 64 of 91 |
    | an Elder who only heals | `blade` | 9 of 20 | 22 of 23 |
    | a Soldier, a Veteran who only guard | `blade` | 16 of 47 | 33 of 47 |

    What is left is the Antechamber (6 of blade's 7 short raids, 13 of 14 at 3 s): its fight is 5 to
    12 s, the venomers stand on a gallery, and beside somebody quick it is over before a newcomer
    has landed a blow. Two newcomers together fare worse than on main's measure (87 against 94 of
    96: the Gate, the Hall and the Antechamber three each); not taken apart yet.
  - **Ways** (the squad's, the creatures', the bots'): flooded over the map and what is solid of
    the fixtures whatever their state, 12 units wider (`Fixtures::solids_ways`): a way that
    brushes a chest or a post of the Warden's door put a body against its corner for good. A shut
    door is not in it: a way through one ends at its wall. Minds steer against the walls their
    bodies meet (the bots build them from what the zone told them).
  - **A stage this raid can no longer give is told truly** (2026-12-26, after the tenth deploy:
    the Warden fell to a squad whose commander had no part in it, and the altar said "The Warden
    still lives" and the tracker "Kill the Warden." beside his body). For every fought stage of
    the dungeon: when its room is down in this raid and the stage is not the character's, the
    client reads it from the states the zone told (the chest its creatures guarded is no longer
    `guarded`, no part of that fight is this body's, and either it was down when he came or it
    has been for five seconds, by when a pass is written, counted from the fight's end and not
    anew when the chest is opened; the wash of the Antechamber is a part that stands, so who
    owes it is sent to the shrine as before). Then the tracker's task is
    "The Warden fell without your part. This raid cannot give you this stage." (or "... fell
    before you came ...": a guest in a dungeon half done), its note "The Dungeon is new when
    everybody has left it, or when its clock runs out after the Warden.", and its mark in the
    world stands on the way out, not on a room with nobody in it; the journey's map and the
    journey's tab say the same task, and their "Show me the way" leads to the same mark
    (`Online::stage_gone` is the one answer, `goal_of` the one way); the altar says "The Warden fell
    without your part. The Rite waits for you in a new Dungeon."; the result card of a fight that
    did not pass ends "This raid cannot give it any more." and that same note; the zone
    says to one who is behind, as a later fight begins, "... {stage} comes first, in a new
    Dungeon.", and to an arrival "A raid is under way: the Gate and the Hall already down. The
    Dungeon is new when everybody has left it." Sentences of the words table
    (`gm_words::order::{stage_gone, new_when, rite_gone}`); the hub's books are untouched.
  - Rejected: calling a room back once for who missed it (the owner's "no standing up"); a pass
    written early that counts later; the books' order relaxed inside a raid; a door before the Gate
    (no guard, so no chest and no key to teach with); the Gate's portcullis as a door (it stands
    inside one room).
  - **The dungeon is made new when it is empty** (built 2026-12-26, `gm-server/src/zone/raid.rs`;
    its numbers are the dungeon's row of `assets/content/raid.toml`): every creature whole on its
    post, every chest and door as at the start, nothing in the air or on the ground, nobody's fight
    or wash remembered. At once when the last one travelled out (when the other zone has him; a
    stranger who arrives meanwhile does not wait for that). The process, its port and its hub link
    stay.
  - **A lost raider's place is kept**: whose session ended without a travel (a dropped line, a
    closed window, a kick) finds his raid as it was for `empty_s` (120 s, the party's own time,
    PARTY.md 2) from the last loss, he or anybody of his party; so a mate who travels out does not
    end the raid under him. Never past the clock, and never against a stranger: his arrival makes
    it new, clock and all. (Rejected: keeping it against the stranger, who would stand in the
    half-won dungeon of somebody who may never come back.) What he owed of the wash is his again
    with the venom; and who was lost in a fight that was then won without him is told on his return
    that nothing after that room counts for him this time ("The Gate was won without you. Nothing
    after it counts for you until the Dungeon is new.").
  - **Three minutes after the Warden** (`close_s`; the owner, 2026-12-25: "3 min -> auto teleport to
    town -> everything respawns for the next raiders"). The clock starts as the raid's last
    encounter (`ends`) is cleared. Everybody inside, and whoever arrives after, is told the time
    (`FromZone::Closing`: the tracker counts) and what it means; a line at 60 and at 10 s
    (`tell_s`). At its end the zone itself hands everybody to the Town, the dead as well (they
    stand there whole), nobody having asked:
    - a scene that plays is ended and gives what it gives (docs/SCENES.md: its state and its gift,
      once each); what a chest still holds is reported to the hub first; **a bind that is out is waited for,
      never cut**, and none is asked so near the end that its answer might not come (the zone's
      patience with the hub, 10 s); both waits are `wait_s` (15 s) at most;
    - it is a state and not a moment: until the dungeon is new, whoever is inside is asked for
      every 5 s (a handoff that timed out hands its body back), and the zone lets nobody in
      ("A raid has just ended in the Dungeon. It opens new in a moment.");
    - who cannot be taken home after `wait_s` of asking (the Town is down or full, a client that
      does not follow its ticket, a zone without a hub at once) stands at the entry of a new
      dungeon, whole, his squad beside him: nobody is trapped and nobody can hold it shut.
      (Rejected: a dungeon that is not new until the last one is out. One full Town, or one client
      that ignores its ticket, would shut the start phase for everybody.)
  - **The Town's door is shut from the Warden's fall until the dungeon is new**, while somebody is
    inside (HUB.md 3.3): "A raid has just ended in the Dungeon. It opens new in 2 min 5 s, or
    sooner." A login of somebody who was in the raid is no arrival by that door: he is let back in,
    with what is left of the clock.
  - **Nobody holds a dungeon by standing in it.** Who has pressed no key, turned no way and asked
    for nothing for `idle_s` (300 s) is taken to the Town alone, and a raid as old as `longest_s`
    (an hour) begins to close as if its Warden had fallen; each is said `warn_s` (60 s) before. (A
    client sends a frame every tick whoever sits before it: the measure is that the frame is the
    same as the last, `Session::plays`. The dead are not counted: they can do nothing.)
  - **Strangers inside are one raid, and one party's clock takes the other home with it**: as the
    owner wants it (his call of 2026-12-26, above). What follows from it and is left as it is: a
    chest's and a door's scene begin only out of a fight, so whoever fights a raid at its chest
    keeps it shut for as long as he fights (measured with sixteen leaders in the Gate's room: the
    chest ready at 5 s and not open at 60 s); the raid's answer is to win that fight.
- **In order** (decided 2026-12-24 on the owner's word; it replaces "the passes are free of
  order", decided that morning). The owner, after playing main 7222bbe: "The dungeon can be dashed
  through to the warden, especially when some other NPCs are dead upon entering, it unlocks
  signature early but doesn't resolve the quest." Somebody else had cleared the Hall and the
  Antechamber; he ran through both from the Gate, beat the Warden, and had the Warden's pass and his
  Essence while his line still read the Hall. As a test on that commit: 24 seconds from entering to
  the Warden's pass, two role trials and the Essence (`gm-server/tests/in_order.rs`). The same night
  the gates showed it twice without anybody dashing: a Huntress whose squad killed the venomers in
  11 s without her, and one of two partners who missed the Hall, were given the Warden all the same.
  - **On the books.** A pass is written only when every *fought* stage before its own is behind the
    character. One that comes early is refused whole: no row, no coin, no cell, no Essence, and the
    zone says which stage comes first. The role trials of a fight wait with its stage. An act (the
    first blow, the rite) neither waits nor is waited for by this rule; the rite's own, stricter one
    stands (3.2). This is the backstop: an honest player does not meet it, because of the next two.
  - **In the world.** A character goes no further than the room of its own stage. The rooms are the
    map's `gm_area`s (BUILDING.md, "The vocabulary"): a stage's is the area of the stage's key, else
    the one its `gm_goal` stands in. The edge of a room that is shut is **a wall to that body
    alone**, in the mover the zone and the client's prediction share, worked out by both from the
    journey the hub reads: nothing is drawn back, nobody else is stopped, and no dash, leap, blink or
    blow carries anybody through. Whoever comes to it sees a pale sheet over the opening and reads
    "The Hall is shut to you until the Gate is yours." A body the zone finds in a shut room all the
    same (a saved place) is put back where it last stood outside.
  - **Held outside, he is not there.** The creatures of a shut room do not see him, neither side can
    hurt the other, and mending somebody who fights in there makes the fight nobody's of his. His
    squad stays with him; it is never held for itself.
  - **A room that is down stands again for whoever needs it.** Somebody whose stage it is stands in
    a cleared room, or has run through it to the door it opens: its creatures are back five seconds
    later (twenty after the clearing, so that a result can be read; the result says so), and
    everybody in the room is told, with a countdown for the one they come for. Not for one who has
    won the Antechamber and has the wash left: he needs the shrine, which is on this side of the
    Warden's door. Only what is long in coming back by itself (60 s and more: every room of the
    dungeon) is called; the Yard's masters keep their own time.
  - **No farm.** What was called back carries nothing: no parts, no coin. And the ordinary return
    keeps its own clock beside it, so a Warden who pays never stands sooner than he would have with
    nobody calling. Measured (`gm-ai/tests/in_order.rs`: an hour of somebody who fells him whenever
    he stands, alone, and beside one who needs him and never strikes): with a fight of 1 s 30 kills
    and 30 drops against 173 and 29; of 45 s, 22 and 22 against 55 and 19; of 150 s, 13 and 13
    against 21 and 11. The price, said when he is called and again as the fight with him begins: a
    newcomer who comes within two minutes of the Warden's last fall passes his stage on a Warden
    without a drop.
  - **A line holds the whole fight** (2026-12-25; COMPANIONS.md 9.4): the creatures a held player
    fights and his squad turn back at his line, and nothing lands across it; a creature of a stage's
    room stays in it; a fight is not begun again over somebody who stands in it, and says so when it
    is.
  - **A party of mixed progress**: each is held at his own stage. The room stands again for the one
    behind; those ahead are told for whom and may fight it beside him, and the rules of taking part
    say whose pass it is.
  - **A missed stage is made up the same way**, and it is no rare thing. Measured offline with the
    squads that wait (above), leaders who give no orders, the eight new bodies, 12 seeds each, before /
    after this rule on the same tree (a run ends at 900 s):

    | | Runs | A later pass over a missing one | Went back for a room | All four stages at the end | Median, nine of ten |
    |---|---|---|---|---|---|
    | Alone | 96 | 5 / 0 | 0 / 0 | 91 / 92 | 287, 556 s / 283, 544 s |
    | Beside a partner who fights | 96 | **35 / 0** | 0 / 52 | **60 / 96** | 266, 310 s / 288, 334 s |

    The partner's is the case that needed it: beside somebody quick (the preset `blade`) the Huntress,
    the Sorceress, the Elder and the Veteran go back for a room in 8 to 10 runs of 12, and it costs the
    two of them 22 seconds in the median. Alone it ends something else: the Warden had been woken from
    up the stair before the Antechamber was passed in 8 of 96 runs (a Huntress: 3 of 24), and is not
    any more (0 of 96, 0 of 24): the creatures of a room that is shut to him do not see him.
  - **The dungeon's door**: the play stack opens it to who has passed the Yard (`--requires yard`),
    since its first room is shut to anybody else; the travel list says so before the walk.
  - Those who have passed everything, and the bound, walk everywhere.
  - Rejected: the zone setting a body back to its room with a sentence, without the wall (the client
    would have run on and been thrown back, at every door, by a round trip); doors in the map that
    open for all (a door that is open for one is open for the next); a dungeon for each party
    (ARCH-14: what it needs is no smaller than this and is left for later); a pass that is written
    early and "counts later" (the Essence, the coin and the arena had been given by then); loot from a
    called-back Warden for whoever passes him for the first time (ten characters an account, each
    with a first time).
- **A pass is said when it is on the books.** The zone reports a pass to the hub until the hub
  answers (as it reports a kill), the hub writes the pass, its pay and what it wakes in one
  transaction, and only then is the player told; `first` and the reward on the result are the
  hub's. A pass in the moment of leaving a zone still counts. A pass the hub could not be given is
  said so, in words.
- **Progress** is `Journey { passed, bound }`: the trials passed, and whether bound. The hub tells
  the zone, the zone the client; the character list has it too.
- **Goals are in the maps.** A `gm_goal` named after the stage marks it. The client looks for the
  stage's key in this map, then `to:<the stage's zone>`, then the first creature of the stage's
  encounter. "South of the square" is never the only help (UX-10, CA-21).
- **Events are facts, not sentences**: `Unlocked` (stage, cell, ability), `TrialResult` (time, own
  share, last blow, who did what, reward, the reason of a failure), `Death` (killer, how, one piece of
  advice), `Moment` (parry, guard break, stagger), `Practice`, `Rite`, `Bound`. An unlock that
  brings this weapon nothing says so. Which key a cell is on is the client's.
- **More than one newcomer**: an encounter `yard#2` counts for the trial `yard`, so the Yard can
  post three masters. The dungeon's creatures stay shared; nobody waits ten minutes for them since
  2026-12-24 ("In order", above). Giving each party its own (ARCH-14) is left for later.
- `arrival` is passed by the first blow landed on a training dummy (on anybody, where the map
  posts none; until 2026-12-25 on anybody anywhere, and a new player was told "now find the
  Sparring Master" for having struck him). Its time against the character's creation measures
  goal 3, and the trials table shows where newcomers stop.

J1 brings every shape on the wire at once, so the version bytes move once: protocol 38, hub 25,
player 17, hub migration 0022. CONTENT.md 3.4, HUB.md 3.9 and PROTOCOL.md 44 carry the details
when it merges. The role trials (COMPANIONS.md 11) are untouched. J4 rewrites SKILLS.md 5.

## 6. The words

**`docs/WORDS.md` is the contract** (W1, merged, PR 91): the glossary, the voice, the layer and
the lint. Only the decisions are here.

- Every string a player reads comes from one file, `assets/words/en.toml`, and code asks for it by
  a typed key. One file renames the world. Rejected: names as fields in each content table (nine
  files to rename it).
- **One concept, one name.** The cells of the bar are Attack, Second move, Guard, Body skill,
  Weapon skill, Signature; the word "trick" retires. The control styles are Action, Classic and
  First Person (the code keeps `action`, `rpg`, `fps`).
- **Numbers carry their meaning**: "Weapon damage −16%" against a baseline of 10 in the attribute,
  not "blows x0.84". This reverses CLIENT.md 12.x (2026-10-09). The bars keep HP, ST and MP (the
  owner, 2026-10-22).
- **Places are plain** until the story: Town, Dungeon, Arena, the Yard, the Gate, the Hall, the
  Antechamber. The game's name is one constant, "Gamengine", until the owner names it.
- **The lint has three nets**: the table itself, everything a layout test draws, and everything
  the real client drew in a scripted journey. A list of today's violations may only shrink.
- **Servers word their sentences from the same table.** Sending codes for the client to word is
  put off: it would have changed the same messages as the journey's packages. A second language
  needs it. Croatian is not part of this phase.
- In a browser the words are a file beside the wasm, not inside it.

## 7. The interface

### 7.1 The language

**Wood holds your things; paper is the game speaking.** Dark oak with a bronze line for
instruments: bars, hotbar, bag, character. Parchment with ink for what the game tells the player:
the objective, a lesson, a banner, a result, the death and rite cards, the journey map. Keys are
drawn as keys. Each screen has one gold button, the one that leads on.

- Six text roles replace two sizes: 18, 22 and 28 px for small print, text and heads, 40 for an
  ability's name on a banner, 35 and 60 for titles, at 1080p. The intent asked for at least 14 px;
  nothing is under 18. Contrast is at least 4.5:1 on an opaque ground (CA-05).
- MedievalSharp is for fixed strings only: its small `w` reads as `u`. Names from data are in Fira
  Sans.
- Colour is never the only sign: rings differ in shape, elements show their icon and name (CA-06).
- Every window fits 640×352 dots, which is a 1280×720 frame or a phone at touch scale. Rejected:
  fractional scales (hairlines of 1.5 px and two more atlases to fetch).
- Icons are sheets of their own, loaded after the skin; a cell shows its kind's glyph until its
  picture arrives. 48 painted icons added 35.6 KB each to the finest atlas, and 97 did not fit it
  (measured 2026-12-23).

### 7.2 Ids and keys

A widget has an id (`create.begin`, `hud.cell.2`, `rite.perform`), stable when its text changes,
and scripts address it as `#id`. Until now a widget was its label, so 209 lines of five gate
scripts broke with any change of copy.

One action map says which key does what, by style and platform. The input, the key caps, the Keys
page, the creation cards and the lessons all read it (UX-14, ARCH-21). The windows: **C** Me,
**O** Gear, **K** Skills, **I** the bag, **J** the journey map, **P** people, and **G** for game
masters only.

### 7.3 The screens

Nineteen mockups are the visual contract: eighteen screens at 1920×1080 and the fight on a phone.
They are not in the repository. Where a picture and this text disagree, the picture holds for
looks and the text for behaviour.

| Screen | What it settles | Package |
|---|---|---|
| Title and login | the name over a real scene; "Account name"; errors under the fields, in words | UI-08 |
| Creation, three steps | body (words and five pips, no numbers), style, name checked as it is typed | UI-08 |
| HUD on arrival and in a fight | the player's plate, a target only when there is one, the squad in words, the objective, the waypoint or an arrow at the edge, a prompt at a usable thing | UI-06 |
| Unlock banner, stage result | the ability's icon, name, key and one line; own part and whether it counts | UI-07 |
| Death card | what killed you, up to three last hits, what to try; "Change my build" while unbound | UI-07 |
| My character: Me, Gear, Skills, Journey | one window for five (UX-13); on Me, points are changed live and the next point's worth is shown before it is spent | UI-09 |
| The journey map | the stages as one descent: done, here, locked, what each gives; "Show me the way" (built 2026-12-24: CLIENT.md 4.5.2) | UI-11 |
| The bag | docked right; an off button says why | UI-10 |
| Menu, keys, settings, signpost | a locked place says when it opens and is never picked for the player | UI-12 |
| The rite card | section 3.2 | UI-07 |

- **Locked cells are always on the bar**, in their place, with a padlock and the stage that opens
  them. The next one to be earned is lit (CA-02).
- **Five lanes for what the game says**: card, banner, lesson, prompt at a thing, toast, each with
  its place and priority. They replace one stack at the top centre. Encounter states ("yard:
  reset") are not shown at all (UX-19, CA-14).
- **Lessons come in context**: the first time something matters, one sentence with its key, one at
  a time, then never again. What was seen is remembered by the client, and so are the death card's
  last hits. Built 2026-12-24 (UI-14; CLIENT.md 4.10 has the table): twenty-two lessons and the squad's
  card, each due by a kind of thing and never by a place of a map, each ended by the thing done,
  whenever it was done. Since 2026-12-25 the one whose moment passes soonest is said, nothing
  that is not about a fight is said in one, each control style is taught once, and what a
  character's stages prove is not taught again on another machine.
- The browser builds lose the game master's page, the preset editor, the bench report and the
  fitting room, to make room for the rest.

The unlock's banner, the stage's result, the death and the rite's card are built (2026-12-24):
CLIENT.md 4.8 has the rule for each, and what was rejected.

CLIENT.md 3, 4, 6 and 9 and LOOK.md 2 and 3 carry the details, package by package.

## 8. The world

### 8.1 The look

**Painted low-poly, from one CC0 family** (Quaternius' megakits: props, and their own painted
tiles on the walls and floors). The BSP stays the structure: collision, visibility, baked light
and the nav grid come from it. The generators stay the authors of the maps.

- A gradient sky with a sun, distance fog, soft shadow discs under bodies, better-baked light.
  Every baked light has a thing that makes it: a torch, a brazier, a fire.
- **No shadow maps of the sun.** Tried in the town with 48 bodies: 3.2 to 4.0 ms a frame against
  2.9 to 3.1 on the reference iGPU at 1080p, but 118 to 188 against 63 to 70 on the software GPU
  the gates run on, at 720p. The gain over the discs is small at this camera's height.
- Rejected: KayKit's dungeon kit (complete, but its small-bodied style clashes with the bodies);
  low resolution as a deliberate style (cheaper, and it leaves the painted root); maps edited by
  hand (a generator is deterministic and tested).
- Only CC0, CC-BY with attribution, or our own. Every source is in `LICENSES.md`.

Measured on 2026-12-23 in the town at 1080p on the reference iGPU, on a loaded machine: main 0.61
to 0.70 ms a frame, the new look without props or bodies 0.91 to 1.20 ms.

### 8.2 One map vocabulary

BUILDING.md, "Maps", is the contract (merged, PR 88): one set of entities for the zone, the client
and the map tools. Places are `gm_area`, markers `gm_goal`, things to use `gm_altar` and
`gm_rack`, scenery `gm_prop`. A prop's collision and shadow are brushes, so no new collision code
is needed. `gm-tools map check` proves that every goal and post can be reached on foot.

### 8.3 The maps

The to-scale plans are not in the repository. In words:

- **The town**, about 104 × 106 m, on one axis going north, so that the whole journey is in view
  on arrival. The Yard is first: the gateway, dummies ahead on the left and racks on the right,
  the crouch course, a range with targets at 8, 16 and 24 m, all practice ground; beyond it three
  sand rings with a master each, not practice ground. Then an arch, the Square with a well and a
  signpost, and the Dungeon Road to a gatehouse between two torch-lit towers. The Smithy is west,
  the Market north-east (30 stalls, as before). The Arena Gate is east, its portcullis down and
  chained until the character is bound. The Bell Tower is the tallest thing in town, and the
  town's altar stands under it.
- **The dungeon**, five rooms, each lower than the last. The Threshold: a campfire and the squad.
  The Gate: a wall with one portal and the shield-bearer in it. The Hall: pillars, overturned
  tables, four braziers. The Antechamber: low, in green haze, the shrine its only clean light. The
  Warden's Chamber: pillars, a dais, red braziers. Behind the dais a passage leads down to the
  altar's own room, outside the Warden's reach. Worn flagstones throughout; the cracked, glowing
  floor only round the dais.
- **The title scene**: the road at dusk outside the Yard's gate, a campfire, a cart. The body
  being made stands by that fire, and "Begin" leads through that gate. It replaces the red-brick
  test room (SN-12, VIS-10).
- **The arena** keeps its geometry (a balance test fights on it) and gets banners and dust.
- **On the land** (2026-12-30, section 2; decided, not built): the Yard's parts, the gateway, the
  practice ground with its dummies, racks and crouch course, the range and the three rings, stand
  inside the wall of Monastery Valley's monastery, and a newcomer arrives at the Yard's Gateway
  above its outer court (built 2026-12-31, TB-199). The town's other parts are the valley's: the
  Green with the smith and the market, the Dungeon's door in the Old Quarry, the altar in the
  monastery's church. `docs/WORLD.md` 16 has the land. The town above stays as it is, as a map
  for tools and tests.

LOOK.md carries the style, COMPANIONS.md 12 the dungeon, BUILDING.md the maps' making.

## 9. The characters

The owner: "we can go with proper models."

- **The ceiling is 9,000 triangles a character** (3,500 before), 2,500 an overlay, 1,500 a prop,
  one 1024² atlas, for the official bodies and a player's upload alike. Triangles are cheap and
  texels are not: at 8,364 triangles a body is 877,752 bytes on the GPU (779,628 at 3,486), and a
  2048² atlas made it 2,974,904, so that 90 of 100 fitted the client's 256 MiB. Rejected with it:
  a higher ceiling for official bodies only. MODELS.md 11 has the numbers.
- **Every doll faces its camera**, three-quarter, turning until dragged.
- **A body is never bare** (SN-06). Its clothes are in its model. Armour patches paint over them,
  overlays replace them, as today. The eight differ by sex, build, head, hair, colour and one
  marker each: the Brute's bare arms, the Huntress's quiver, the Elder's shawl and stoop. The test
  is that each can be named from a black silhouette 64 pixels high.
- **The zone names the model** (`Look.body`, protocol 39), so a creature, a companion or a stall
  keeper has its own look and holds its own things. The grey mannequin is left for a model that
  has not loaded yet (VIS-07).
- **A cast of ten**: a straw dummy on a post, the sparring master, the smith, the keeper, the
  quartermaster, the Ironclad, the shield-bearer with a shield, the hooded cutthroat, the venomer,
  the Warden. **The Warden's people hide their faces** and wear black iron and rust; friends show
  theirs. Enemies are dressed humans in this phase; monsters come later.
- **The Warden is drawn 1.30 times the size, and his hitbox with him.** For bosses only. It amends
  COMPANIONS.md 15 ("no creature larger than a colossus") and comes last (CH-11). *Built
  2026-12-24:* his maul's reach grew with him (96 to 125), measured on the raid (COMPANIONS.md 15).
- **Nobody in town stands in a fighting stance** (CH-11, 2026-12-24). The smith, the five
  traders (five people, each drawn as a trader: CONTENT.md 3.2), the sparring masters and the
  lent squad stand at ease: an idle of their look's own (MODELS.md 9.1), their weapons on
  their backs until the first blow (LOOK.md 6.7), and strollers walk.
- **Clips, under the server's clock.** Authored CC0 animations play inside the server's timing: a
  blow's three parts are stretched to the ability's own ticks, so art cannot hide or shorten a
  wind-up (ARCH-09). Twelve first; thirty-two since CH-13, with a blow for every starter weapon,
  the drill and the maul. The free library has no bow, spear, kick or strafe: the bow's draw and
  the kick are keyed on the rig, the spear's thrust is the library's punch (the spear lies along
  the arm), and strafing stays the forward stride. The procedural poses stay as the fallback.
- **Portraits** of every look; the HUD shows the body the player is (VIS-13).
- **The pipeline is in the repository** (`scripts/art/`, PR 90): sources by address and
  SHA-256, Blender by image digest, one table of people, one command (ARCH-10).

Known limits on the free packs: two shirt cuts dress all eight, the Elder has a young woman's
face, and the Whelp is a small muscular man with a boy's proportions. The paid tiers would fix
that (section 14).

## 10. Budgets

The owner: "Yes we can go past mem cap." Code and art have budgets of their own now (ARCH-05);
`budgets.toml` is where they are enforced and PLAN.md 2.6 where they are explained.

**Code caps, raised once.** What was left could not hold the phase's code:

| Cap | Was | Is | Main measured |
|---|---|---|---|
| native client | 10,485,760 | 12,582,912 | 10,390,792 |
| WebGL2 wasm | 3,538,944 | 4,194,304 | 3,464,316 |
| WebGL2 wasm, packed | 1,114,112 | 1,310,720 | 1,062,541 |
| JavaScript | 196,608 | 262,144 | 185,123 |

Bytes, main 76f3ba0, 2026-12-23. The WebGPU caps did not move. A pull request still fails when the
native client is 1 MiB over its baseline; BUILDING.md says how to move the baseline on purpose.
Every client pull request reports what it adds to all three builds.

**The art budget** is what streams behind the title and is cached, for a first session from the
title to the rite:

| Share | Desktop | Phone | Measured 2026-12-23 |
|---|---|---|---|
| everything | 40 MiB | 15 MiB | 5,297,268 and 4,277,081 bytes |
| the world: tiles, scenery, maps | 12 MiB | 6 MiB | 751,624 bytes on both |
| the characters | 8 MiB | 5 MiB | 3,539,744 and 2,519,557 bytes |

2026-12-23, later: `[content] max_bundle_bytes` (1.375 MiB) holds the interface alone, the manifest
and the atlases one client fetches (1,149,418 bytes); props and clips count in the characters' share
only (CONTENT.md 4). Rejected: raising the one cap again, and leaving art counted twice.

The icon sheets have no number yet: UI-03 brings it. World art is served as static files with a
manifest of hashes, not by the hub, whose model service needs a session; the title comes before
one. Rejected: one undivided cap (the first area to finish would spend it).

## 11. Where each part is written down

A section named here is written by the package beside it, in the pull request that builds it.

| Subject | Contract | Package |
|---|---|---|
| Unbound and bound | MATRIX.md 20 and a new 25; BODIES.md 3.5; MODES.md 2 | J2 |
| The rite and the Essence | SKILLS.md 4 | J5 |
| The ladder, own share | SKILLS.md 5; COMPANIONS.md 11 | J4 |
| The journey as data | CONTENT.md 3.4 | J1 |
| The wire | PROTOCOL.md 44; HUB.md 3.9 | J1, then CH-07 |
| The starter kit, the faucet | ECONOMY.md; ITEMS.md; BODIES.md | J3 |
| Names, voice, lint | WORDS.md | W1 (merged) |
| Toolkit, screens, scripts | CLIENT.md 3, 4, 6, 9 | UI-01a and the screens' packages |
| Skin, HUD, world look | LOOK.md | UI-02, UI-06, WLD-1, WLD-2a |
| Maps and their vocabulary, captures | BUILDING.md | WLD-3 (merged), PR 87 (merged) |
| Models, clips | MODELS.md 4, 5, 9, 11 | CH-04 (merged), CH-12 |
| Art sources, the cast's rows | CONTENT.md 3.2, 7 | CH-03 (merged), CH-05, CH-07 |

## 12. The packages

Each is one pull request, named by its id in the title or the text. There is no WLD-6.

| Id | What | Id | What |
|---|---|---|---|
| **Journey** | | | |
| J0 | The two defects: shields, Spirit's floor | J5 | The rite as an act |
| J1 | The spine: the journey's data, its wire shapes, its state from hub to client | J6 | The Yard's practice state |
| J2 | Unbound and bound: `SetBuild`, saves without the build | J7 | Deaths and moments told as facts |
| J3 | The starter kit | J8 | Bots, `play.sh`, a gate that plays the journey |
| J4 | The ladder: cells, own share, rewards, results | | |
| **Words** | | | |
| W1 | The table, the crate, the table's check, WORDS.md | W5 | The servers take their sentences from the table (W6 is folded into it) |
| W2 | The client asks by key; the lint over what is drawn; the browser's file | W7 | Names outside the client: bots, sellers, the web page |
| W3 | Numbers and the generated rules line | W8 | The lint strict, the old name fields gone |
| W4 | The HUD's words as a stopgap; only if UI-06 is late | | |
| **Interface** | | | |
| UI-00 | The large files split, moves only | UI-09 | My character |
| UI-01a | Widget ids, text styles, scripts by id | UI-10 | The bag, storage, stalls |
| UI-01b | Layout, windows, cards, tooltips, focus | UI-11 | The journey map |
| UI-02 | The skin and the six faces | UI-12 | Menu, keys, settings, the signpost |
| UI-03 | Icon sheets and their pipeline | UI-13 | The browser's page |
| UI-04 | The action map | UI-14 | Lessons in context |
| UI-05 | The five lanes | UI-15 | People, trade, tavern, smithy in the new skin |
| UI-06 | The HUD | UI-16 | The gates' last steps to ids, the screens' captures |
| UI-07 | Banners and cards | browser diet | Operator tools out of the browser builds |
| UI-08 | Title, login, creation, the character list | | |
| **World** | | | |
| WLD-0 | The art budget and the code caps | WLD-5 | Scenery drawn |
| WLD-1 | Sky, sun, fog, shadow discs, flames | WLD-7 | The town |
| WLD-2a | True-colour tiles, native | WLD-8 | The dungeon |
| WLD-2b | Tiles in the browser, the two tiers | WLD-9 | The title scene |
| WLD-3 | The map vocabulary, a comparable bake, `map check` | WLD-10 | The arena dressed |
| WLD-4 | The scenery pipeline and the first 45 models | WLD-11 | The art gates and the standard views |
| **Characters** | | | |
| CH-01 | Every doll faces its camera | CH-08 | Props for the cast and the starter kits |
| CH-02 | Nobody is a mannequin; a face for every body | CH-09 | The Yard's and the town's people |
| CH-03 | The art pipeline in the repository | CH-10 | The dungeon's people and the Warden |
| CH-04 | The ceiling of 9,000 triangles | CH-11 | The Warden's size |
| CH-05 | The eight bodies dressed | CH-12 | Clips I: the format and the first twelve |
| CH-06 | The body at creation stands in the title scene | CH-13 | Clips II: weapon families, grips, the town's idles |
| CH-07 | The zone names the model | | |

**Around them**: the nightly gates repaired (PR 85), the capture harness (PR 87), and OPS-1, the
public server made safe, supervised and backed up (ARCH-19, ARCH-20). By the owner's word of
2026-12-23 every milestone build goes to that server too, not only to his own network.

What has to wait for what: J1 before every other journey package and the screens that read the
journey; UI-01a before the other interface packages; WLD-3 and WLD-4 before the maps are dressed;
CH-03 and CH-04 before any new body.

## 13. Status

As of 2026-12-23, 20:24 CET, main ee7153b. This table is a photograph: `git log origin/main` and
the list of pull requests are the truth after that.

| State | Packages |
|---|---|
| **Merged** | J0 (PR 83), UI-00 (84), the gates repaired (85), WLD-0 (86), the capture harness (87), WLD-3 (88), CH-01 (89), CH-03 (90), W1 (91), CH-04 (92) |
| **In review** | UI-04 (PR 95), WLD-4 (96), CH-02 (100) |
| **Draft** | J1 (PR 93), UI-01a (94), OPS-1 (97), CH-12 (98), W7 (99), WLD-1 (102), WLD-7 (103), WLD-8 (104) |
| **Started, no pull request yet** | the browser diet |
| **Planned** | everything else in section 12 |

**A player meets little of it yet.** What is merged and seen: every doll faces its camera, the
content's names come from the words table, two combat defects are gone, and the maps' baked
shadows have softer edges. On main the build is still fixed at creation, the Gate still opens the
body's skill, and there is no starter kit, no practice ground and no altar.

## 14. Open with the owner

Nothing below is built, and nothing waits for it.

- **The group bonus (SD-05).** A melee body's ×1.25 also multiplies its arrows and shot, so a
  Brute with a bow out-damages a Huntress. It is a rule of the owner's own combat design, not a
  defect. Recommended: the bonus by how the damage is delivered; the arena is then measured again.
- **Controls and Spirit (the other half of SD-04).** Knockdown, Launched, Root and Taunt are still
  shortened by the target's Spirit. The board proposed to exempt them; it moves arena results.
- **The paid tiers** of the packs in use: bodies $19.99, outfits $20, animations $9.99, all CC0.
  They bring a teenager's and an ordinary build, more outfits, and strafes. Recommended: yes. The
  work does not wait for them.
- **The three MegaKits in the art's mirror** (415 MB, CC0; the scenery and the tiles are made of
  them). The other archives, 470 MB, are mirrored since 2026-12-25 by the owner's word
  (CONTENT.md 7.2); these came into use after he was asked. They still download from their pages.
  Recommended: yes.
- **The coin's open ends** (ECONOMY.md 12.1, 2026-12-24). The Yard's and the Hall's silver are
  won in a minute and a half by a fresh character, ten to an account: over the rule that nothing
  given once pays more a minute than the play it leads to (the dungeon: half a silver a minute).
  Bounded since the same day by ECONOMY.md 9.2 (a stage's coin once an account, five accounts a
  day an address). The kits a character hands on once it is past the Yard are the best that is left
  to a farmer: a mark on them, or a price of a silver? The Warden pays his 2 silver at every kill, and he stands
  again after two minutes: his coin once a character a day (recommended), or every time?
  *Answered 2026-12-25 by the price ladder* (ECONOMY.md 12.2, at the owner's word "we are on
  nice, good track here"): a bandage is a silver; the top is the sentence of 2026-12-24 (the
  best of everything 30 gold 55, a hundred gold three times over, the dear parts a third of
  what they were).
- **The game's name.**
- **An end date for the WebGL2 build**, the one the browser's code cap presses on.

Closed the same day by the owner: the Whelp's age (section 1). Closed on 2026-12-24 by the acting
director: the arena's presets, which the bound may wear for the visit (3.2).

## 15. Not measured yet

- **The frame rate at the new ceiling.** The machine was loaded by other builds. What exists is
  relative: 2.4 times the triangles cost between 0.5 and 2 ms of a frame with 100 bodies.
  MODELS.md 11 carries the pending line; `scripts/check-avatars.sh --gate-fps` on a quiet machine
  settles it.
- **The own part with people at the keys.** The numbers of COMPANIONS.md 11 are the harness's
  bot (2026-12-24): a floor. Since J8 it plays the ranged bodies from range, round its own
  squad, and the Elder mends; the Antechamber still ends before some of them have done
  anything. Whether the Hall and the Antechamber can ask for a part too waits for a measure
  with people.
- **First Person through the ladder is thin.** A musket has no Second move, no Weapon skill and no
  Essence form, so three unlocks bring its owner nothing. The banners say so, the Yard's shot is
  free and the Hall refills the pouch. Making it rich needs new abilities, which are out of scope.
- **The new look in either browser build and on a phone**, scenery in a frame, and the final size
  of the new maps.
