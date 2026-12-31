# The three modes — v0 (2026-10-07), proposed; section 11 (rounds, kits, the quartermaster) built the same evening (15d)

Status: a design, nothing built. The director on 2026-10-07: "The Action type (GTA style) /
FPS / 3rd person RPG should be 3 different modes that are not interchangeable during play,
it should be pre selected by character. If character is gun type, you get FPS view, holding
gun, having number of bullets, recoil, spread etc, take as much of mechanics as you can from
Counter-Strike 1.6. GTA style is more like MapleStory 2 or Blade & Soul, where you have
skills and try to combine them and gank. 3rd person RPG should be mouse driven, WASD is ok
as it is in Ether Saga, but focus lock should work with target-actions where you execute an
action and wait for your char to get into range and attack."

What was built instead, and is wrong by this: one control scheme with two cameras, `V`
switching first and third person at any moment (CLIENT.md 4.5, VOCABULARY.md 9). The
camera was treated as a viewport; the director means three **games** on one simulation.

Code follows this document; changes to both go in one commit. The numbers are proposed
(section 9); the director tunes them with the GM hand (GM.md) where it reaches.

## 1. Principles

1. **A mode is the character's, not a key.** It is chosen with the build and shown on the
   archetype at creation (CLIENT.md 4.3). `V`, `--third-person` and the `third_person`
   setting go. A respec at the trainer may change the mode as it changes anything else
   of the build (MATRIX.md 9.1: never in a fight); it takes effect at the `Respawned`.
   (Since 2026-12-23, MATRIX.md 25 and START.md 3.1: there is no trainer, and until the
   rite binds its build a character changes its mode itself, with its points and its
   elements, as often as it wants, out of a fight. It changes **live**: the zone's
   `BuildApplied` carries the build with the new mode, and the camera, the keys and the
   bare hands follow on the connection the client has. From the rite on the mode is
   fixed with the rest.)
2. **One simulation, one vocabulary** (VOCABULARY.md 1) still: the verbs, the matrix, the
   bodies, the zone are the same for all three. What a mode adds on the server is listed
   here and nowhere else: a firearm's magazine, recoil and inaccuracy (section 3), the
   chains and the knockdown (4), aim at a named target (5). Everything else is camera,
   control and HUD.
3. **Each mode plays like its root**: Counter-Strike 1.6; MapleStory 2 and Blade & Soul;
   Ether Saga and Tales of Pirates. Where a root and a decision of the plan conflict, the
   decision is written here with its price (bullets, 3.6).
4. **Imbalance is the point** (PLAN.md 4.1). A gun kills at range and by the head; an
   action body cannot be hit while it rolls; an RPG body never misses what it has
   targeted. The counter to each is in the other two and in the ground.

## 2. Which mode

The build carries it, as content (`builds.toml`, `gm-core::build::Build`):

```toml
mode = "fps" | "action" | "rpg"      # "gun" until 2026-10-20 (MATRIX.md 20); a stored "gun" reads as fps
```

Validated with the build (`BuildError`): `gun` needs a primary with a `firearm` block
(3.2) or one marked `gun_melee` (the knife held as the weapon, `knife_hands`: the gun
mode's bare hands, BODIES.md 6.7); `action` and `rpg` may not hold a firearm. The client reads the mode from the build it is
given at `Content` and at every `Respawned` and sets its camera, its controls and its HUD
from it; the zone reads it from the same build for the rules of sections 3 and 5.

| | Gun | Action | RPG |
|---|---|---|---|
| Root | Counter-Strike 1.6 | MapleStory 2, Blade & Soul | Ether Saga, Tales of Pirates |
| Camera (at a wall: 14) | first person, the view model (LOOK.md 6.4) | over the shoulder, as today (110 u back) | orbit, far and high (240 u back, 90 up); right drag turns it, wheel zooms |
| The body faces | the view | where it goes; the camera at a swing | where it goes, or its target |
| Aim | the eye ray, through the cone of 3.4; tested from the eye (15) | the camera ray re-aimed from the eyes (today's), plus the magnet of 4.2 | the zone's, at the target (5.3) |
| Movement | WASD, crouch, jump; walk is quiet | WASD, crouch, dodge | WASD about the camera, or a click on the ground; crouch |
| Attack | hold or tap the mouse; reload | combos and cancels on the hotbar | a target, then actions that wait for range |
| HUD | crosshair that opens, ammo, health | hotbar with cooldowns, combo counter | target frame, hotbar, the ground marker |
| Presets | musketeer (new) | blade, ironclad, shade | frostweaver, mender |

The presets' modes are a proposal; an archetype in `action` could as well be `rpg`. The
tavern's list and the people page say the mode with the frame (`blade: striker in mail,
action`).

## 3. FPS (the gun mode until 2026-10-20): first person, Counter-Strike 1.6

### 3.1 What is kept from the root

Magazine and reserve; a reload that takes its time; a rate of fire per weapon; a recoil
pattern that is the weapon's and can be learned; a cone that opens with movement, with the
air and with sustained fire and closes when standing still or crouched; a tap, a burst, a
spray as three different decisions; a headshot; the knife as the fast and silent fallback;
a weapon that slows the body by its weight; a scope that narrows the view; no iron sights,
no sprint, no leaning, no regeneration.

### 3.2 The firearm, as content

A `firearm` block on a primary whose steps launch a bolt (`Verb::Projectile`); validated
with the ability (VOCABULARY.md 11):

```toml
[[ability]]
key = "musket"
slot = "primary"
prop = "musket"
firearm = { magazine = 1, reserve = 24, reload_ms = 2800, cycle_ms = 1200, fire = "bolt",
            headshot = 4.0, scope = 0,
            recoil = [[0.0, 2.4]],
            cone = { stand = 0.6, crouch = 0.3, move = 3.0, air = 8.0, shot = 1.2, recover_ms = 400 } }
[[ability.step]]
at_ms = 0
projectile = { speed = 20000, gravity = 0.02, ... spread = 0 }
```

| field | means | range |
|---|---|---|
| `magazine`, `reserve` | rounds in the weapon and carried; the reserve refills at a respawn and at an ammo pickup (ITEMS.md: a stack of rounds is an item). Section 11 proposes the reserve becomes a stack carried and bought, with a hard cap | 1–100, 0–400 |
| `reload_ms` | the reload, a script of its own: `R`, or an empty magazine with rounds carried begins it by itself (since 2026-10-08; before, the trigger had to be pulled on the empty magazine); a stagger interrupts it and the rounds are not lost; a switch of weapon cancels it | 500–6,000 |
| `cycle_ms` | the time between two shots; replaces the primary's cooldown | 50–3,000 |
| `fire` | `auto` (held), `semi` (a click a shot), `bolt` (a click a shot and the body works the action for the cycle; no shot while moving faster than a walk) | |
| `headshot` | the multiplier for a hit in the head band (3.5) | 1–5 |
| `scope` | 0 none; else the zoom (2 = FOV 45, 4 = FOV 20): the secondary mouse button toggles it, the view model is not drawn and the body walks at `move_scale` while scoped | 0, 2, 4 |
| `recoil` | the pattern: the view's kick after the n-th shot of a spray as (yaw, pitch) in degrees, cumulative; past the end it repeats the last; the index resets after `recover_ms` without a shot | up to 32 pairs, each within ±6° |
| `cone` | inaccuracy in degrees (3.4): `stand`, `crouch`, `scoped` (a quarter of `stand` when absent), `move`, `air`, `shot`, `recover_ms` | each 0–15; `recover_ms` 100–2,000 |

### 3.3 Recoil

The pattern is applied twice, to the same effect: the **client** kicks the own view by the
n-th pair after the n-th shot (a punch angle that decays over 150 ms, CS's `v_punchangle`),
and the **zone** turns the n-th bolt's direction by the pair *before* it, the pattern as
it stands after the shots so far, before it rolls the cone. The first shot of a spray is
turned by nothing: it flies where the crosshair is, as the root's does. The player who
pulls the mouse against the pattern lands the spray; the pattern is in the content, so it
can be learned from the file as it was learned from the game. A recoil is not spread: it
is deterministic and shared, and it is what makes the gun a skill.

**The bolt flies from the eye, along the look** (since 2026-12-25, section 15): what is
under the sight, with nothing between the eye and it, is what is hit, however near something
stands beside the line. It is seen to leave the weapon. (From 2026-10-07 until then it left
the muzzle, the projectile's `spawn`, for the point the eye's ray meets, `Zone::eye_ray_point`:
right at that point and beside the line all the way to it. The other two styles' shots are
let go so still.) A bolt aimed at a target (5.3) is led to it from the weapon as before.

### 3.4 The cone

The bolt's direction, after the recoil, is rolled uniformly inside a cone shaped as the
root's (its `m_flAccuracy`: still is nearly exact, a run is a lottery, a spray grows with
the square of its count, a pause forgets it):

```
base  +  move × share(speed / max speed)  +  air (while airborne)  +  shot × min((n / 4)², 4)
```

- `base` is `stand`; `crouch` while the body is crouched on the ground (the duck time
  done, section 12: the body comes down `CROUCH_DROP` = 22 u, the eye, the top of its
  hitbox and the drawn body alike, and its world hull is half as tall); `scoped`
  while the scope is up (the scope is what makes the shot: the musket's is 0.05°, its
  `stand` 6°, so a shot without the scope is the root's no-scope).
- `share(s)` is 0 up to half the body's speed (Shift's walk, a crouched creep), 1 from
  four fifths, smooth between (`sim::move_share`): a walk is as good as standing, a run
  opens the whole of `move`.
- `n` is the index of the shot in its spray (0 for the first, so the first adds nothing);
  the spray is forgotten `recover_ms` after a shot, so click, pause, click is three first
  shots. By the fourth shot the spray adds `shot`, by the eighth four times it.

Today's `spread_deg` on a projectile
(zone.rs, the uniform roll in a cone) is this with a constant cone; a firearm's bolt sets
`spread = 0` and takes the cone from here. The client draws the cone as the crosshair that
opens: four lines whose gap is the cone at 1,024 units. The zone's roll is the only roll;
the client predicts the kick and the opening, never the shot.

### 3.5 The head

The hull is a cylinder (MATRIX.md 3); CS has hit groups, we have none. **The head band is the
top 12 units of the hull** (a sixth of a striker). A bolt that enters the hull within the band
is a headshot: the packet is multiplied by `headshot` **before** armour (MATRIX.md 7 gets a
step: hit zone). Melee arcs and areas have no head. **Crouching shortens the hitbox**: the
capsule loses `CROUCH_DROP` (22 u since 2026-10-22, 16 before) off its top while the body
is crouched, so the band moves down with the body and a shot at a standing head passes over
a crouched one; the rewind of PROTOCOL.md 7.4 remembers the posture with the position, so
the capsule a bolt or a blade is resolved against is as short as the body was when the
shooter saw it. Since 2026-10-22 the crouch is every mode's and has a world hull of its own,
half the standing one, and a crouch in the air lifts the feet (the crouch-jump): section 12.
Everyone sees it: the body squats (the shared animation set lays the squat over any stance,
MODELS.md 9) and its name and numbers come down with it; the `CROUCHED` flag of the entity
record carries it (PROTOCOL.md 26).

### 3.6 Bullets are bolts, fast

PLAN.md 4.2 decided projectiles, never hitscan, for the aimbot's sake. A bullet is a bolt
at **20,000 u/s**: across the longest sight line in the arena (about 2,000 u) in a tenth of
a second, a lead of a body's width on a runner at full speed. It is swept per tick as every
bolt is, with the forward step against where targets were (PROTOCOL.md 7.4), so the shot
lands where the shooter saw the body, minus that tenth. If the director finds it does not
feel like the root, hitscan for `firearm`s is a day's work on the same rewind: the forward
step collapsed to one sweep, the aim statistics of ANTICHEAT.md 4 unchanged. Decided by
playing it, not here.

### 3.7 Weapons in hand

Three on the keys of the root: `1` the primary (the gun), `2` the secondary (a pistol, a
firearm with a `cone` of its own, or a thrown knife), `3` the knife (a dagger as every body
has a fist: `melee_arc` at full speed, silent). A gun slows the body by its `move_scale`
while in hand, the knife not at all. The guard slot is empty in this mode (a `gun` build
may not buy one: no parry with a musket). Actives stay (a dash, a vanish); `Shift` walks
(half speed, no footsteps, SOUND.md), not guards. The weapons it wears are the ones these
hands hold (ITEMS.md 2, 2026-10-08): a musket, a pistol, a dagger; a staff or a sword is
refused in words and greyed in the bag. The mode stays the character's: no weapon worn
turns a gunman into a bladesman mid-fight (1, 8).

### 3.8 On the wire and in the HUD

The own body's snapshot carries `magazine: u8, reserve: u16, reloading: bool` (the stranger
sees the stance only). The HUD: bottom right the magazine over the reserve, in the ammo
glyph's colour when below a magazine; bottom left health and stamina; the crosshair of 3.4
(since 2026-12-25 one sight for this style and Action: 15.3);
no hotbar, the three weapons as a strip that lights the one in hand; the hit marker and
the numbers of LOOK.md 13.8 as now. Sound: a shot is loud (the reach of the thunderclap),
the reload and the empty click audible at 400 u.
(2026-12-24, the HUD of LOOK.md 3: the magazine and the reserve stand on a plate bottom
right, red under half a magazine, with "Reloading" beside them; the bars are the own
plate's, top left; the three weapons are the first cells of the bar, the one in hand lit,
and the pistol's cell is there under a padlock until the second move is earned.)

## 4. Action: third person, combos (MapleStory 2, Blade & Soul)

### 4.1 What is kept from the root

Free aim from behind the shoulder; skills with stages that chain into each other when the
key is pressed again in time; a dodge that cannot be hit; animation cancels that are
themselves a skill; knockdowns and launches that open a body to a follow-up; a party that
chains its controls on one body — the gank — and diminishing returns so a chain ends.

### 4.2 The magnet

A melee arc with `assist = 30` turns the body, at the swing's start, up to 30° toward the
nearest living enemy body within `reach × 1.5` that it can see; the zone does it and the
client predicts it, both from the same bodies. Bolts and areas are not assisted. Today's
camera-to-muzzle re-aim stays for everything else.

### 4.3 Chains

```toml
[[ability]]
key = "sword"
chain = { next = "sword_2", window_ms = 400 }
```

While `sword`'s recovery runs and for `window_ms` after it, the same slot plays `sword_2`
instead, a full ability with its own numbers and its own `chain`; the third of a chain
usually knocks down. A chain's members cost nothing in the kit: they come with the first.
The hotbar's cell shows the stage (I, II, III) while the window is open; the combo counter
of 4.6 counts hits in one chain.

### 4.4 Cancels and the dodge

An ability may name what may cut it: `cancel = "recovery"` on a `MoveSelf` (the dash)
means a dash pressed during another ability's recovery ends that recovery now. The dash
with `evades = 150` cannot be hit for its first 150 ms: bolts, arcs and areas pass. It
costs stamina as now, so a body dodges twice, then takes the hit. This is the counter to
the gun: a roll through the shot.

### 4.5 Down, up and the chain's end

Two statuses (MATRIX.md 8, VOCABULARY.md 5.4): `Knockdown(ms)` (the body is on the ground,
cannot act or guard, takes hits in full, rises when the time is out) and `Launched(ms)`
(in the air, same, and falls into a `Knockdown` of half the time); since MATRIX.md 16 a
third, `Taunt(ms)` (the body and its view turned to the taunter and held). **Diminishing
returns**: the second control of the same kind on one body within 10 s lasts half, the
third does nothing and the body is immune to that kind for 10 s. The party frame shows the
mark on the target so a gank is timed, not spammed.

### 4.6 Controls and HUD

As today: the primary on the left button, the secondary on the right, the guard on `X`
(Ctrl until 2026-10-22, when Ctrl became every mode's crouch, section 12), the first
active on `Shift` and the actives on `1`–`4`, the dodge on `Space` when the build has a
dash (jump is the dash without one, and Space with Ctrl held), the crouch on Ctrl. The HUD keeps the hotbar with its cooldowns and gets a combo counter at the
right of the crosshair (hits in the current chain, fading two seconds after the last).
(The keys as they are now, per platform: the table of section 13.)
(2026-12-24: every cell says its name under it and shows the cap of its key; the cells not
earned yet stand in their places with where they are earned; the plate top middle is the
body the own hand hit or that hit the own body in the last 8 s: LOOK.md 3.2, 3.4.)

## 5. RPG: third person, mouse driven, target-actions (Ether Saga, Tales of Pirates)

### 5.1 What is kept from the root

The camera orbits and the body does not turn with it; WASD moves about the camera; a
click on the ground sends the body there; a click on a body targets it and `Tab` cycles;
an action with a target walks the body into range and then lands, every time; a guard is
held. (The root's repeating primary is not kept: nothing fires by itself, the pace of a
fight is the player's, the director's call of 2026-10-08.)

### 5.2 Target

A left click on a body, `Tab` the nearest visible enemy not yet cycled, `Esc` clears. **An
enemy** is one of another side (4.2), and never one the content calls `npc` (the smith): the
guard, the magnet, `Tab`, the lock (16), a homing bolt (17), a finger beside a body and a taunt
all go by `Company::is_enemy`'s rule.
The zone keeps such a body `unhurt`; the client knows it from the roster's kinds and the pack,
and tells its prediction (`ClientState::set_unhurt`). The
target frame on the HUD (name, build's frame, health as a bar: a targeted stranger's
health goes on the wire to the one who targets it, as a creature's does for everybody,
COMPANIONS.md 8.1). A target is lost when it dies, leaves the zone or has not been seen
for 5 s. (2026-12-24, LOOK.md 3.4: the plate shows the chosen target's name from the table,
its health as numbers and a bar, its elements and what it is weak to; with no target
chosen, the body last fought, as in the other styles. A double red ring lies under it.)

**One of the town's people, picked** (2026-12-27). Nothing that harms is pressed at one that
nothing hurts, and the body does not walk up for it: a key, a right tap, a cast that waited for
its click and the fight that goes on by itself are let go with "{name} is no enemy of yours.",
and nothing is spent. A second click on them speaks to them: the body walks to where `E`
reaches (`NPC_REACH`), and what `E` opens there opens (the smith's wares); any other order ends
that walk. The cursor stays a hand over them. Until then a second click on the smith struck
him, and `2` spent Shield Bash. A friend, a stranger and a player of one's own side are no
townspeople: an action asked at them is pressed, and whether it hurts is friendly fire's to say
(MATRIX.md 26).

### 5.3 Target-actions

An action pressed with a target:

- **in range and seen**: it fires, aimed by the zone at the target. A `melee_arc` turns the
  body to face it; a `projectile` is launched with the mind's lead (`gm_ai::fighter::lead`,
  the companions' own, from where the target was at the attacker's view tick, where the
  bolt is spawned and stepped forward) and the content's spread; an aimed `area_effect`
  is put on the target; a cone from the body is a blow like the arc's: the body turns, holds
  the turn through the tick the cone leaves in, and the cone goes the way it faces (below). The frame's yaw and pitch stay the camera's for the view: **the aim of an RPG body
  is never the client's** (ANTICHEAT.md 4's statistics skip it: there is nothing to measure);
  With a movement key held it is the same (2026-12-27; until then the key let the action go in
  the tick it was asked, in reach or not, without a word): it fires at the target and the body
  walks on about the camera as the keys say. Pressed during a blow it goes off as the blow ends,
  if the target is still in reach then; one whose cooldown runs is let go. Of an order to fight
  (5.7) this is the one blow that was asked;
- **out of range or unseen**: the body turns and walks toward the target along the nav grid
  (COMPANIONS.md 7, built on the client from the same map in 14 ms) until it is in range,
  then fires. One action waits; a new one replaces it; a movement key or a ground click
  cancels it. The walk is made of ordinary frames the client produces, so prediction and
  the ledger are untouched. **Somebody who stands in the way is walked round** (`rpg/round.rs`,
  2026-12-27), on every walk of this style: the grid is the map's and knows no bodies, so the
  body turns aside before it meets them, to the side that needs the smaller turn and leads past
  (no wall there, no edge). One's own squad is walked through. Where nobody can get past (a
  crowd, a doorway that somebody fills) it stands, and after five seconds within 96 units the
  order is let go: "Something is in the way." Until then the only way round was a side step to a
  side taken from the clock, along the camera's sideways: with the camera across the walk that
  was the walk's own direction, and the body hung at a training dummy for good, without a word;
- **the primary** is an action like the others: one press, one shot. It repeated every
  cooldown on the target until 2026-10-08; the director plays the spam himself.

Range is the ability's: a melee arc's `reach`, a bolt's `range`, an area's `origin: Aim`
radius, the length of a cone from the body. Content names a bolt's range where a weapon has one of its own (the musket 1500, the
carbine 1200, the pistol 700); else it is 600, **or the bolt's flight when that is less**
(speed over lifetime, less its drag; since 2026-12-24). Until then it was 600 flat: Illusion
Slash flies 450 and a throwing knife 300, so from 538 units the owner's slash was aimed at a
sparring master, flew straight at him and ended in the air. The flight is the length of the
path, so for a bolt that falls it is an upper bound: over level ground it reaches a little
less, which the 95% below and the bolt's own and the target's thickness more than cover. A
`range` longer than the flight is refused when content loads, by the ability's name.

**A cone before the body** (2026-12-27). The director, of Frost Breath: "say you stay 4m right
of the target in classic mode and face forward, so the target is on the left ... on cast, your
character runs 4m left towards target, faces forward and does 360 red circle ... Expected outcome
was, turn towards target, if in range, cast it", and the breath goes "in front of character (not
in camera direction)". It is a rule of the shape and not of that row (`AreaEffect::reach`):

- a cone (or a box) from the body's own feet or eyes, when it is the first thing of an ability
  that aims, is a target-action as far as it is long, unless the row names a `range`. Until then
  its range was 0: the client walked it to 64 units and the zone did not turn the body;
- the turn is held through the tick the script ends in. A script that ends with its last step
  lets its cone go in that very tick, and until then the turn was over one tick too soon: the
  cone would have gone the camera's way;
- it opens where the **body** faces, level (`Player::area_dir`): the frame's pitch is a camera's
  or a click's, and a cone from the feet along it dips into the floor (Flame Burst placed 126
  units ahead caught nobody nearer than 79). A mind's body the same: it looks from its eyes at a
  middle, and a cone along that line missed who stood nearest. In Action and First Person the
  player aims, and the cone goes along his sight as before;
- without a target it asks for **an enemy**, as a cloud before the weapon does, and not for the
  ground (`How::Close`); a click on the ground still places it, and it goes that way;
- the turn **follows the target** until the area leaves the body (2026-12-28, `step_mover`):
  the turn was taken once, at the press, and a body that walked on through a wind-up of 400
  ms (a movement key held: seen on the stage) breathed along the old bearing, beside a target
  it had passed. While a script with a target still has an area to let go from the body
  itself, the body is turned to where that target stands in each tick; from the release on
  it faces the way it breathed, through the row's recovery (VOCABULARY.md 6). A target that
  is gone leaves the turn where it was.

A body counts by its edge, as in every shape: at 128 units a striker's middle may stand 41
degrees off the axis of a cone of 35 to each side and be caught.

**What a press beyond the range does** (2026-12-24, the first point above made exact): the
body walks until it is within range and in sight, then acts, for every action alike, skills
and the weapon's attack. It is refused in one case: no path leads to the target, or to the
point a cast was placed on. The action is let go and a toast says so ("No path leads close
enough for Illusion Slash. Walk closer yourself."); until then it was dropped without a word.
Rejected: refusing every far press with "too far" (the genre walks, and the primary did), and
the zone refusing it (it does not judge range, below).

**Without a target** (2026-10-19; until then an action fired where the body faced, as in
the action mode without the magnet) a key is a **cast waiting for a click**: the cursor
becomes the cast's (`Hover::Cast`, the cell cursor) and the next left click says where.
On a body, the body is targeted and the action asked at it as above. On the ground, the
cast is **placed** there (`Rpg::placed`): the body walks toward the point until it is
within the ability's range, then presses once, and the frame's yaw and pitch are the line
from the eye to the point while the cast waits and while its script runs (`Rpg::aim_from`),
so an aimed area lands on the point and a bolt or a blow goes that way; the body turns
there with the zone's yaw. `Esc`, a movement key or another key lets a waiting cast go; a
movement key lets a placed one go but not the aim of one already pressed. (2026-12-27: the clicked
place is a `Spot`, the point on the floor, which also says where a body stands on it. An area is
aimed at the floor, and its range is judged from the eye to it. Until then it was aimed at the
place to stand, 24 units over the floor, and the line from the eye met the ground about twice as
far away as the click. A bolt or a blow keeps the higher point, so that it does not fly into the
floor before the click. What stands in the line still stops an area: before a fence it lies at
its foot, at a body at theirs. While the skill runs, the movement keys walk about the camera and
not about the aim.) The director,
2026-10-19: "sanctuary should be placed with mouse, as many attacking skills ... if nothing
is selected, or is deselected, then using skill changes cursor to skill cast cursor and it
should attack where mouse clicks". (2026-12-25: while a cast waits, a line over the bar says
what to click, "Mend: click whom to heal", "an enemy", "where to use it", and the cast's
picture hangs at the pointer, on a plate: the system's cell cursor is a thin cross, and a
player pressed Mend seven times in a dark room without finding it. `hud_view/waits.rs`; under a
finger the line alone. No rule changed: a second press waits on; Mend is a dart and never mends
its caster; with somebody picked the key asks at him at once.)
(2026-12-28: **what goes off all round the body waits for nobody**: Thorn Ring, Earth Pulse,
Frost Nova, a bellow. The director: "as this is self targeted, we don't actually need target
selected nor someone to be in range, just bam, around self". Until then such a key waited for a
click with nobody picked, and with somebody picked the body walked up to them. Now it goes off at
once where the body stands, facing as it did, whoever is picked; with a movement key held it goes
off on the walk. It is told by the row (`How::Round` and no range; `rpg/alone.rs`, `round`), not by
the key. A blade's whole turn, Whirlwind, has its reach: with nobody picked it spins at once, to
somebody picked the body still walks up. The zone needed no change: it turns nobody for an ability
without a range.)
(2026-12-28: **what is brought down on the floor before the body** (`Origin::Ahead`: Ground Slam)
goes at the one picked as a cone does: the body turns, and walks up only from farther than the
far edge of its round. With nobody picked it differs from a cone: it asks for no click and goes
off at once the way the body faces (`rpg/alone.rs`, `before`). It strikes round the place where
the weapon lands, so nobody behind the body.)
(2026-12-28: **Earthshaker** is the second of these, 200 units round a point 44 ahead: nobody picked,
at once as the body faces, and whoever stands within 156 behind it is struck too; one picked, the
body turns and walks up only from farther than 244. **Entangle** is as Arrow Rain: laid under the one
picked, or a click on a place.)
(2026-12-28, Arrow Rain, as it was and is: at the one picked the body turns, walks into range and
shoots, and the rain is laid where they stand as the arrow leaves, 0.4 s after the press; with
nobody picked it waits for a click on a place.)
(2026-12-28: **so does what lands on the caster alone**: Quickening, Will of Steel, Harden, Slip,
Vanish, Primal Rage. The rule is the row's shape, `Ability::on_the_caster_alone`: every step is a
status with `target = "actor"`. No click, no walk, no turn, the target stays picked. The line that
asks for a click also no longer shows for the one frame between a press and the tick that reads
its row (`Rpg::waits`), which Thorn Ring's sheet had caught.)
(2026-12-26: that line and the lesson that teaches the skill had a rule each and said opposite
things: Frost Nova "click an enemy" over the bar and "Then click the ground" in the lesson, Seal
of Silence the other way round. Both ask `teach.rs` `How::click` now. **An enemy** for what is
struck or thrown at one body: a blow, a bolt, a charge, a cloud before the weapon, a cone (since
2026-12-27), and Dispel,
which strips what helps its target. **Whom to heal** for a dart that heals. **The ground** for
everything else: an area aimed at a place (Seal of Silence, Quake, Sanctuary), what goes off all
round the body (Frost Nova, Whirlwind), what is one's own.)
(2026-12-27: any order asked at a target takes a waiting cast and its line away; until then a
cast that had waited stayed on the screen through the blows after it. With the keyboard alone
nothing waits for a click: 13.1.)

The range is the client's to judge, before it presses (it walks until the target is within
95% of it). The zone does not judge it again on the press: its live picture and the
client's interpolated one differ by a stride at the edge, and until 2026-10-19 a press let
go there found the target "out of range", skipped the turn and swung the camera's way,
beside a target to the left or right (the director's bug). Now a target in sight is turned
to and led at, at any distance; only an aimed area still asks for its own range to be put
under the target, else it goes where the body faces.

**Whoever stands between, the body goes at the one picked** (2026-12-28). The director, of Frost
Breath and Flame Burst in Classic, the camera forward and the Yard's dummies in a row to his left:
"dummy number 2 is selected, from my same position, so target is behind the first target, that fully
disengages character facing target when using the skill", and from 8 m "after getting in the range,
it turns in camera direction and shoots, 90 degree in wrong direction". The client asks for a line
past the walls before it presses; the press asked for one past the bodies too, found the first dummy
in it, skipped the turn and left the frame's yaw, the camera's. (The distance was no cause: 5, 5.8
and 9 m at one with nobody between always turned.) Now:

- the turn asks what the client asked, a line that only a wall or a shut door hides
  (`CollisionWorld::trace_walls`), for every ability with a range, blows and bolts too, in the zone
  and in the client's prediction alike, and for the target locked in the action mode;
- in Classic a player's press at a target that a wall does hide by then, or who is gone, does not
  begin and costs nothing: the frame's yaw is the camera's and nobody's aim. (Such a press is a
  target that slipped behind a corner in the last moment; pressed again, the body walks into sight.)
  What carries the body (a dash, a leap) begins all the same and goes where the keys say; in the
  action mode the press goes where the player aims, as before. Rejected: turning to a target behind
  a wall, which would tell a changed client where a hidden body stands.

**In sight** is one question everywhere (`gm_core::sim::sees`: the guard, the magnet of 4.2, Tab,
the walk into range; a target-action's turn asks it past the bodies, above): a line from the eyes to the middle of the body, which
ends a unit before that body's own box, wherever it meets it. A wall, a shut door or another body
in between hides; the body never hides itself. (Until 2026-12-26 the line ended a fixed 20 units
before the middle. The box is 32 by 32 and its corner 22.6 from the middle, more along a line that
slopes, so near the map's diagonals an enemy stood in his own way: from 34 to 56 degrees off an
axis at 60 units, from 30 to 60 beside him, the blow went the camera's way and the magnet did not
turn. Rejected: a larger number, which a slope or a crouch outgrows again.)

**The guard faces an enemy** (2026-12-26; a new player held Ctrl at the Sparring Master, who
walks round his pupil, and read "Face him" at every blow). While a block is held, and from a
parry's press to the end of its recovery, a player's body in this mode is turned, tick by tick:

1. to the enemy that is picked, when he is in sight or within 128 units (a body that near is
   always sent, PROTOCOL.md 5, and a companion who steps between must not turn the guard away);
2. with none picked, or a friend, to the nearest enemy in sight;
3. with no enemy in sight the camera's way, as an action without a target goes.

The arc of the block and of the parry is measured from there, and everybody sees the body turned
so. Let go, the body stands as it was left (10.3). The zone and the client's prediction do the
same (`guard_faces_enemy` in `step_mover`), and only the facing changes: the keys still walk about
the camera. A taunt's hold comes before it. A mind's frames carry the body's own aim and not a
camera's, so companions and creatures guard as their minds turn them (`Company::camera_frames`),
and in the action mode the guard is the player's to aim. Until then the frame's yaw, the camera's,
was the guard's, while the body was drawn as it was left. Rejected: the way the body is drawn (the
zone does not know it, and an enemy walks round it); picking the nearest at the press (the next
key would act on somebody the player never picked).

### 5.4 On the wire

`InputFrame` grows for every mode (bits are cheap in the ledger, PROTOCOL.md 4): `target:
u32` (0 none) and `order: u8` (none, the ability in `ability` at the target, move to the
point). A ground click is a `MoveTo` the client resolves to frames; it is not sent. The
zone validates: a target must be a body the sender is being sent, the range the content's,
the sight the zone's trace.

### 5.5 Controls and HUD

Left button: target or move, and on the target the primary at it (the first click picks,
the next attacks, as in Tales of Pirates and Ether Saga: the cursor is a crosshair over the
target, a hand over another body and over one of the town's people, whom the second click
speaks to, 5.2, the cell while a key waits for its click, 5.3); right
drag: the camera, a right tap on the target the secondary at it; wheel: 120–400 u; `Tab`, `Esc`; the hotbar on `1`–`6` (the primary on `1` and the secondary on `2` join it: the root's bar is one bar; this line said `1`–`8` until 2026-12-23, which the code never did: `8` is an item cell's); `Shift`
guards; `Space` jumps; Ctrl crouches (section 12). The keys per platform: section 13. A ground marker where the body is going; the target frame top
centre; a ring under the target (LOOK.md 13). (2026-12-24: with the pointer resting on a
cell of the bar a tip stands over it, LOOK.md 3.2.)

A press on a companion's row in the squad's plate is one on the companion (it is picked, and
a cast that waits goes to it), and one on the plate is never one on the ground behind it (until
2026-12-25 the body walked off there).

**That every click is a blow is told** (2026-12-25). Somebody new to the game picked a dummy,
waited four seconds, clicked again, saw one blow and waited nine more: "thinks the game is
stuck". What told him was a hand that turns into a thin cross 15 pixels wide, the ring, and on
a phone the ring alone. Now, when an enemy was picked and nothing asked at it for 0.6 s,
"Click again to attack" ("Tap again to attack" under a finger) stands over its name, until the
first thing is asked (`Rpg::waits_for_a_click`); whoever clicks twice never sees it. **A bolt
that meets somebody else** on its way to the target says "Something is in the way.", once a
pick (`Rpg::met`), and an action that comes to nothing for want of stamina or mana says that:
until then all three were silent. **No dot** stands in the middle of the frame in this style:
it aims with the pointer.

### 5.6 On a phone (2026-10-08)

The director opened the page on a phone and nothing answered a tap (WEB.md 3.5). A touch
screen plays every mode now, with the RPG mode the one made for it:

| | RPG | action and gun |
|---|---|---|
| walk | a tap on the ground (5.5); the stick is not drawn | a stick on the left of the frame, around where the finger landed |
| camera | a drag anywhere; two fingers for the distance | a drag on the right |
| target / primary | a tap on a body, then on the target | a tap on the right: one blow, one shot |
| secondary | a long press on the target, or the second move's button bottom right | the second move's button bottom right, held |
| jump, guard, abilities | the hotbar's cells, as their keys; Shift's cell guards while held; no jump | `jump` bottom right; the hotbar's cells (`X` guards, `LMB`/`RMB` fire) |
| menu, Tab | `menu` top right (Escape); no Tab: tap the next body | `menu` top right |

(2026-12-24, LOOK.md 3: a finger's buttons are round plates with their words: `Menu` and
`Sit` under the tracker's corner top right, the second move and the jump bottom right, over
the bar's line where the bar reaches under them, `Use` above them while something is in
reach; the cells have no key caps, and `Hot(n)` is the `n`th cell the bar shows: a locked one
does nothing. The same evening, after the first session was walked at a phone's size: none
is smaller than a cell, 44 dots (`Menu` and `Sit` were 36); `Sit` stands beside `Menu` where a
long tracker leaves no room under it; the second button says `Scope` in the gun mode, where
it said `2`; they are drawn over the names in the world and not under them; and each is on the
frame's record, `hud.touch.menu`, `.sit`, `.jump`, `.second`, `.use`, for a script and for a
layout's test. **In the RPG mode a tap beside an enemy is at it** (`Rpg::near`): within 16 dots
of its body on the glass, or on its name over its head, and in sight; a body across the Yard is
ten dots wide on a phone, and a tap at it was a walk to the ground behind it. Friends are left
out: near them one walks. **A long press has been drawn four times**, not only held 0.45 s:
over a frame that takes half a second the quickest tap was heard of as one, and did nothing. The
objective's paper is a control too: a finger on it opens the journey's map, CLIENT.md 4.5.2,
which has no key on the glass.)

(2026-12-25, from the playtest: **`Menu` and `Sit` stand in the top right corner, one under the
other, and never move.** They hung under the tracker, whose height is what it has to say: `Menu`
was 107 dots down on arrival, 168 in a fight with `Sit` beside it, 149 after it, and where `Sit`
had been `Menu` was. The tracker stands left of them now (`layout::FINGER_COLUMN`, 52 dots), and
the plate of the one fought and the banner keep to what is between it and the own plate. Under
the tallest tracker was the other place; it is the middle of the thumb's room for looking. The
chat has its way in on a phone: **Say something** in the finger's menu opens the line, with
`Send` and `Close` beside it, for a phone's keyboard has no Escape.)

The HUD and the screens are drawn larger on a touch screen (WEB.md 3.5: the device's pixel
ratio as the scale, so a cell is finger-sized), and the controls appear from the first
finger seen. **Proposed numbers**, for the director to play: the stick's rim at 56 dots and
its dead zone of an eighth; a long press at 0.45 s; a tap's primary held 0.12 s; a swipe
across the width half a turn (`touch::LOOK_GAIN` 3 counts a CSS pixel); the stick's share
of the width 45 %. The canvas's text fields (a new character's name, the stall's prices)
type from the phone's keyboard through a box of the page's (WEB.md 3.6); the page's
strip to fullscreen and the menu's Fullscreen button are WEB.md 3.7; the chat line is
not a field of the toolkit and has no keyboard on a phone yet (WEB.md 10).

### 5.7 The switch: keep striking (2026-12-25)

**Off for everybody.** On the settings page of who plays this style: "Classic: keep striking
the picked enemy" (`Settings::keep_striking`, saved with the others). It is there for the
owner to try both on one build. 5.1 stands: he took the repeating primary out on 2026-10-08,
and asked for "first click highlights target and then cursor changes into attack cursor which
activates normal attack".

On, one click (or `1`) on an enemy is an order (`rpg/fight.rs`): the body walks up and strikes
with the weapon's first move, its chain included, until the enemy is dead or another order
comes: a click on the ground or on another enemy, a walking key, Escape, `Z`. `Tab` moves the
fight on to the next. It strikes as often as a hand that clicks without rest (a test holds the
two to one blow in thirty seconds). A skill's key is one use, then the striking goes on. What the
player presses during a blow he did not time is not lost in it: `Shift` holds the next blow
back and the guard comes up as this one ends, an item's key is used then. It strikes nobody who
is no enemy (`BodySide::Foe`), shoots at nobody with somebody else in the line (it goes round
the target to the nearest place with a clear one, as the companions do), and is let go with a
word when no path leads there, when the enemy stands in a room that is shut, and when five
seconds of walking brought it no nearer. Out of stamina it waits, says so once, and goes on.

## 6. What goes

`Viewport` in the client (`app.rs`) becomes `Mode`, read from the build. `V`, `buttons::
VIEWPORT`, `--third-person`, `third_person` in the settings and the page's `third-person=1`
flag (WEB.md 5) are removed. VOCABULARY.md 9's table is rewritten to this document's; the
command stance (COMPANIONS.md 5) keeps its key in every mode.

## 7. Phase plan (proposed: Phase 15 in three parts, the editor to 16, the body's look to 17)

| part | builds | played when |
|---|---|---|
| 15a Action | `mode` in the build and the mode fixed on the client; the toggle gone; the magnet, chains, cancels, the dodge, knockdown and launch with diminishing returns; two chains in content (sword, dagger); the combo counter | the director chains a sword three times into a knockdown, rolls through a firebolt |
| 15b Gun | the firearm block, magazine and reload, cycle, recoil and the cone, the head band, the three weapons, the ammo HUD; the musketeer preset; a pistol and a second long gun in content | a spray controlled against the pattern lands; a crouched tap at 1,500 u lands a headshot; the empty click |
| 15c RPG | the target, the target frame, target-actions with the walk, the ground click on the nav grid, the orbit camera; `range` in content; the aim statistics skipping RPG bodies | a frostweaver clicks a dummy, presses the shard, walks into range and lands it; `Tab` across three spar bots |

Where CONTENT.md, LOOK.md and PROTOCOL.md say "Phase 15" they mean the editor (now 16) and
by "Phase 16" the body's look (now 17); they are not rewritten.

Action first because it is today's play made a mode and the smallest step; the gun second
because it is the most new code; the RPG last because it changes the wire. The order is the
director's.

## 8. Deliberately absent (v1)

Wall penetration, a buy menu, iron sights, sprint, leaning, a hard lock in the action mode,
a body walking round other bodies, a mode changed mid-fight, a fourth mode.

## 9. Proposed numbers and open decisions

Every number above. Open for the director: **the presets' modes** (2); **hitscan or a bolt
at 20,000 u/s** (3.6); **the head band** at 12 units and ×4; **whether an RPG body's aim
is the zone's** (5.3: it makes the RPG body the one that never misses and never cheats,
and the gun body the one that can do both); **whether a mode change is a respec** (1); the
**diminishing returns** of 4.5 and whether creatures are under them; **what a body does
when its target walks out of sight** (waits in place, as proposed).

## 10. As built

### 10.1 The action mode (15a, 2026-10-07)

Built as sections 2 and 4 say, with these readings:

- **The mode is in the build** (`Build.mode`, `builds.toml` `mode`), validated with it
  (`BuildError::GunNeedsRanged`, `FirearmNeedsGun`, `GunHasNoGuard`, `NotSlottable`);
  a build stored before it is read as `action`. The camera follows the mode of the sheet
  the zone sent (`Content`, `BuildApplied`); `V` is a key offline and in a replay only,
  `--third-person` likewise, the `third_person` setting is read and dropped.
- **Chains** are `chain = { next, window_ms }` on an ability and the stages are
  `slot = "extra"` abilities that come with it into the kit (`Kit::chain_next`; the
  kit may hold twelve now, `MAX_ABILITIES`). The pressed slot plays the next stage from
  the moment the running stage is past its last active window (`script_commit`) until
  `window` after it ends; the hotbar's cell shows the stage (II, III). The sword and the
  dagger chain three deep; the third puts the body down (`sword_3`: Knockdown 1.2 s;
  `dagger_3`: Launched 300 u/s up for 0.9 s). The second cut's knockback is 60, not the
  first's 150: a chain's early blows must not carry the body out of the third's reach.
- **The magnet** is `assist` on a melee arc (30° on the chains' arcs): the nearest enemy
  within reach and a half and in sight (5.3: the mover's world holds the other bodies as
  solids, so the line ends where the body's own box begins).
  The zone reads friend and foe by team and party; the client, which is not told
  parties, reads everyone on another team as an enemy and, in the wild, everyone: a
  swing predicted toward an ally there is corrected by the zone's reading. Neither turns it
  to one that nothing hurts (5.2).
- **The dodge** is the dash's `iframes_ms = 150` (already in the vocabulary) with
  `cancel = "recovery"`; Space plays the kit's dash while it is ready, else jumps.
- **Knockdown and Launched** are statuses 14 and 15: no action, guard or movement; the
  `DOWN` stance; diminishing returns per kind (`Player::controls`, ten seconds), creatures
  under them too. (A crouch had no hull of its own until 2026-10-08: 10.2.)
- **The combo counter**: the own blows within two seconds of each other, right of the aim.
- The input frame carries `held` and `target` for every mode (PROTOCOL.md 23), so the
  wire changes once for the three parts.

### 10.2 The gun mode (15b, 2026-10-07)

Built as section 3 says, with these readings:

- **The firearm** is a `firearm` block on a primary or a secondary (`Firearm` in the
  vocabulary, VOCABULARY.md 11 for its ranges); its cycle is the ability's cooldown. The
  mover keeps a `GunState` per hand (magazine, reserve, the reload under way, the last
  shot and the index in the spray); a spawn fills both. The musket (one round, bolt
  action, a kick of 2.4°), the pistol (eight, a click a shot) and the carbine (25, held,
  a pattern of 25 pairs) are content; the pistol has a model of its own since the
  director played it (2026-10-07: `gm-tools content synth pistol`, LOOK.md 13.10), the
  carbine is drawn as the musket until it has one.
- **The kick** is applied twice, as 3.3 says: the client's view is punched by the pair
  after the shot (`Action::Fire.kick`) and the punch falls to a third in 60 ms; the zone
  turns the bolt by the pattern before the shot (`Action::Fire.turn`, `Firearm::turn`)
  before it rolls the cone. The frames sent carry the mouse's aim, never the punch.
- **The cone** (`gm_core::sim::cone_deg`) is the same function on both sides: the HUD's
  crosshair opens by it, the zone rolls in it, added to the bolt's own spread. A crouch
  is the button held on the ground (Ctrl or X; X was C until 2026-10-22, when C became the
  character sheet's key, MATRIX.md 23): the body comes down 16 u (`CROUCH_DROP`,
  `Mover::crouched`: the eye, the hitbox's top and the drawn body; the own camera eases
  to it) and creeps at half speed; the head band moves down with the hitbox (3.5, since
  2026-10-08). Walking is Shift at half the axes.
- **The head band** (`HEAD_BAND` = 12 u, ×`headshot`, before armour) is read where the
  bolt's sweep meets the capsule, against the rewound capsule as the hit itself is.
- **The reload**: `R`, or an empty magazine with rounds carried, which begins the reload
  by itself the tick after the last shot (since 2026-10-08: the director asked for it;
  before, the trigger had to be pulled on the empty magazine, held on an auto); it ends
  by itself; a stagger or a knockdown drops it and keeps the rounds, and the empty
  magazine begins it again once the body can; a switch of weapon drops it. The stance `RELOAD`. The bolt action fires standing or
  walking, never above half the body's speed.
- **In hand** `1 2 3` (the gun, the pistol, the knife) and the actives on `4`–`7`;
  the hand is what everyone sees held (LOOK.md 6.2: the zone says a `Look` when it
  changes; the own view model reads it from the predicted mover the same frame) and
  the view model is held in the own body's hands by the weapon's row (LOOK.md 6.4);
  the reload lowers and works the view model (LOOK.md 6.4);
  Ctrl crouches; the secondary mouse button toggles the scope of a firearm that has one
  (2 or 4: the field of view and the mouse divided by it, the view model hidden, a
  mask with its lines; no gun in content had one until 2026-10-07, when the musket got
  `scope = 2`, the root's Scout, so the button did nothing the director could see); the own block of the snapshot carries both hands' rounds and
  whether the one in hand is being reloaded, and the client adopts them.
- **The HUD**: the four lines of the crosshair at the cone's angle, the magazine over
  the reserve bottom right (red under half a magazine), "reloading", the hotbar as the
  three weapons (the one in hand lit) and the actives.
- Not built: wall penetration, a scope model; the `musket` at 20,000 u/s is 3.6's bolt,
  hitscan is not built. (The ammo item came the same evening: section 11.)
- **The director played it (2026-10-07, evening)**: "the sniper scope mode seems way
  less precise", "the bullet should leave black mark in environment for some time as it
  is in CS 1.6", "making target slow down for a second or two when hit taken", "our hit
  animation highlight is misleading since it's always centering no matter where we hit".
  Built the same evening (protocol v13, content v4):
  - **The scope is the shot**: while the scope is up the standing (or crouching) cone is
    a quarter of itself (`SCOPED_CONE` 0.25, in `cone_deg` on both sides, so the
    crosshair shows it); the move, the air and the spray open it as before. The mouse is
    still divided by the zoom.
  - **Tagging**: every bullet (the musket's, the pistol's, the carbine's) carries an
    `on_hit` Slow of 0.5 for 1,500 ms, refreshed by the next hit: the body hit walks at
    half speed for a moment, as the root's does. Content, not code.
  - **Bullet marks**: a bolt at 10,000 u/s or more that meets the world says
    `ZoneEvent::Impact { at, normal }`; everyone in the zone gets `FromZone::Impact` and
    draws a dark disc of 3.5 u on the wall, lifted 0.6 u off it, for 20 s (the last 4 s
    fading), 160 at most, the oldest forgotten first. Bodies leave no mark (the blood of
    the root is Phase 17's, with the body's look).
  - **The hit where it landed**: `ZoneEvent::Hit` and `FromZone::Hit` carry `at`; the
    gold number and a spark are drawn at the point of the hull the bolt or the blade
    met (LOOK.md 13.11), the head band's shots at the head. Nothing is drawn at the
    centre of the screen that was not before (the crosshair itself does not react).
    2026-12-30 (TB-220, START.md 5, "Toma's questions"): `ZoneEvent::Hit` also carries
    `ability`, the `AbilityId` of the swing, bolt or area that landed it, fixed when that was
    made (0 for a status's pulse, a riposte, and anything no ability names), and
    `ZoneEvent::Carried { actor, ability }` tells that a body's script was carried through,
    its last step resolved (a recovery cut short afterwards takes nothing back; a script cut
    before its last step is not told). The zone reads both to judge a cell's own use; nothing
    a body does, takes or is sent changed, and neither is on the wire.
  - **The rounds**: the director: "no way to use rounds from inventory, they should be
    auto equipped or something". They are: a stack carried is the reserve, nothing is
    equipped; the hub's logs show his balls and carbine rounds bought at 14:39–14:43 and
    spent within seconds. What was missing was the word: a stack of rounds now says
    which gun it loads ("loads the Musket: carried is loaded, R reloads") in the
    inventory and at the stall. A stack of rounds for a gun that is not in the build
    loads nothing, and says so. The kit heals 30 (a third of a body of about 100 since
    MATRIX.md 22; it was 300 of 1,000, and 50 was nothing).
- **The director played it a third time (2026-10-07, night)**: "using scope, from not
  that far, I always see the bullet mark to the upper right of crosshair ... CS 1.6 was
  great at this, spread was very dependant of fire rate and movement, when very still,
  it would be like 99.9% precise ... I'd even say this was not as much of spread issue
  as it is inaccuracy caused by some other shift bug. Also make CTRL crouch". It was a
  shift, twice (content v5):
  - **The kick was on the shot that fired it**: the zone turned the n-th bolt by the
    n-th pair, so the musket's one ball flew 2.4° *above* the crosshair every time (at
    500 u, 21 u up). Now the bolt is turned by the pattern before the shot (3.3): the
    first shot of a spray flies true, the second is where the first's kick put the gun.
  - **The bolt flew parallel to the look** from a muzzle 4 u right and 2 u below the
    eye, so the mark was 4 right and 2 down of the crosshair at any range (under a 2×
    scope, a hand's width). Now the bolt leaves the muzzle for the point the eye ray
    meets (3.3): the mark is under the crosshair.
  - **The cone has the root's shape** (3.4): `scoped` in content (the musket 0.05°, its
    `stand` 6° so a no-scope is a no-scope), a run opens the move's share and a walk or
    a creep none, the spray's share grows with the square of its count instead of its
    count, and the spray is forgotten after `recover_ms` (not twice it): click, pause,
    click. The pistol's `stand` 0.8 (was 1.0), the carbine's 0.45 (0.5), the moves 3–4,
    the airs 8–10.
  - **Ctrl crouches** as it did (and C); what was missing was anything to see or feel:
    the eye now drops 10 u and the body creeps at half speed while the button is held
    on the ground, on both sides (`Mover::crouched`); the own camera eases the drop
    over about a tenth of a second. The hull does not change (the head band stays), a
    stranger is drawn standing.
- **The crouch seen (2026-10-08)**: "can we do crouch animation and target resize so all
  can see and have different hit zone for players who are crouching? so it looks and
  feels more like CS 1.6". Built as 3.5 now says (protocol v14):
  - **The hitbox shortens**: `capsule_at` takes the posture and drops `CROUCH_DROP` off
    the capsule's top; `Mover::capsule` passes its own, the zone's `History` records
    (origin, crouched) per body per tick and the bolt's sweep, the head band's reading
    and the melee wedge all take the rewound posture with the rewound origin. The band
    is read against the shortened top, so a crouched head is a headshot at the crouched
    height and nothing at the standing one (the test: a level musket shot that was a
    headshot on a standing blade at 300 u flies over it crouched; aimed 2.1° down it is
    a headshot again).
  - **The drop is 16 u** (was 10): the eye, the capsule's top and the drawn body all by
    the same number, so the body stands where its hitbox is. A striker's 56 becomes 40
    (the root halves 72 to 36; a capsule of our radius cannot lose that much and stay a
    body). The director may want it deeper or shallower: it is one constant.
  - **Everyone sees it**: `flags::CROUCHED` (bit 8; the flags are nine bits now) on
    every body's record; the client draws the squat (`gm_model::anim::crouch`: the
    thighs 75° forward, the knees folded 137°, the body lowered by the drop, the feet
    where they were; the idle's hanging arms bend to the thighs; a creep rocks the legs
    with the cycle instead of striding) over any stance but the kneeling command, cross-
    faded like a change of stance; a name, a health bar and a hit's number hang 16 u
    lower (`fx::chest_of`). The own body in the third person squats from its prediction
    and is no longer sunk into the floor by the eye's drop (it was lowered twice before:
    the hull origin was taken from the dropped eye). The RPG target pick and the bots'
    aim (`sense::Body::centre`) use the shortened capsule. The fitting room of
    `gm-tools content look` has two crouched columns at the end (still, creeping).
  - **Not changed**: the world hull (no crouching under things), the crouch in the air
    (the button counts on the ground only), the cone's `crouch` value (content, as it
    was).

### 10.3 The RPG mode (15c, 2026-10-07)

Built as section 5 says, with these readings:

- **The target** is the client's (`rpg.rs`): a left click picks the body under the
  pointer (the ray through the last frame's projection against the capsules) or the
  ground there; Tab cycles the enemies in sight by distance; Escape lets go. The frame's
  `target` carries it to the zone, which sends that body's health back (PROTOCOL.md 23)
  and shows it in the frame top centre; a stranger's whole is read as the band's top,
  1,500, a creature's as its own.
- **Target-actions**: `1` the primary, `2` the secondary, `3`–`6` the actives; with a
  target they wait (`Rpg::act`) until the body is within the ability's `range` (95% of
  it) and in sight, then press once; a new press is a new action (the primary repeated
  until 2026-10-08, when the director played it: the spam is the player's). Out of range
  the body walks toward the target on the nav grid (`gm_ai::nav`, built on the
  client from the map at the first click, seeded where the body stands); a click on the
  ground is the same walk. Without a target a key presses at once, as in the action
  mode, with the bolt flying level.
- **The zone's part** (gm-core): an activation with a target within `range` and in
  sight turns the body to it for the script (`lock_yaw`), a bolt is led to it
  (`sim::aim::lead`, the companions' own) and an aimed area is put under its feet; a
  target out of range or unseen leaves the action as it would be without one. The
  statistics of ANTICHEAT.md 4 skip a body in this mode: the replay's roster carries the
  mode (replay format 2).
- **The camera** orbits the body's centre (`camera.rs`, 14: 240 u back and 90 up, the
  wheel from 120 to 400, pitched between 5° and 80° down, 20° at an entry since
  2026-12-24, by itself steeper before a wall: 14.5), the pointer is free, the
  secondary button held turns it; the frames carry the camera's yaw and a level pitch,
  the body faces where it goes (LOOK.md 13.9), or its target while a target-action's
  turn holds it, or whom it guards against (5.3), and **between actions it stands as it was
  left**: facing the way it last walked, or the target it last turned to, while the camera orbits (the director,
  2026-10-08 midday: "char should face direction it last stopped at, or was left at";
  it was drawn at the camera's yaw, swinging round with every drag of the orbit). An
  action without a target fires the camera's way, so the body turns to it for the
  script and keeps that facing after. (PR 28 of 2026-10-09 made the frame carry the body's
  own yaw instead, so an untargeted cast flew where the body last walked; the director
  the next morning: "my caster was previously mouse controlled and now that is lost ...
  just revert to previous thing": reverted, PR 29. The camera aims the free cast.) Every body in this mode is drawn by the rule, the
  own and the ones seen (snapshot flag `RPG`, protocol v15); `S` walks the body toward
  the camera facing that way, not a backpedal. The own body is drawn facing where the
  mover does while a target-action's turn holds it (`lock_yaw`, predicted on the client
  with the nearby bodies); until 2026-10-08 it was drawn at the camera's yaw, so the
  frostweaver cast its shard facing away from the dummy while everyone else saw it turn. The tracer the client lets fly
  from the hand at the launch (the zone's bolt shows a round trip later) is led to the
  target as the zone leads its bolt, in sight and (since 2026-12-24) at any distance; it flew
  the look's way, the camera's in this mode, and the director saw the shard leave for
  the horizon. The zone's lead is taken from where the target was at the tick the
  attacker saw (the history's), as the forward step of PROTOCOL.md 7.4 spawns the bolt
  there: until 2026-10-08 it was led from where the target stood now, so the bolt got
  to the point a round trip before the target did and missed every walker, while the
  tracer, led from the client's older picture, flew true, and the director saw his
  shard go to the target and the zone's bolt fly on elsewhere.
- **Marks**: a ring where the body is going, one under the target in its side's colour (red a foe's, LOOK.md 3.7).
- **The buttons** (2026-10-08, the director: "LMB and RMB now seem completely removed
  from 3rd person mouse rpg ... maybe first click highlights target and then cursor
  changes into attack cursor which activates normal attack? it does so in tales of
  pirates and ether saga"): a left click on a body that is not the target picks it; on
  the target it asks for the primary at it, the same target-action `1` asks for (the
  walk into range, one press); on the ground a walk. The pointer shows what a click
  would do (`Rpg::hover`, the window's own cursors: a crosshair over the target, a hand
  over another body, the arrow elsewhere). A right tap on the target, let go within 0.4 s
  without turning the orbit by a degree, is the secondary at it; a right drag is the
  camera as before.
- Not built: a body walking round other bodies (the grid knows the map only), a
  target kept five seconds out of sight (it is let go when it leaves the frame's
  knowledge), the people page's and the tavern's word of the mode.

## 11. Rounds, kits and the quartermaster (2026-10-07, built as 15d: 11.7)

The director, after reading 10.2: "lets put NPC in town for potions (health kits) and
ammunition. Also there should be strict limit how much ammo one can carry, same as in CS,
it's a trade of for FPS, they do still have knife option though." The root's buy menu is
a town stall here, and the root's carry limit is a stack's cap. Proposed and approved the
same evening ("I agree, do it that way and then redeploy"); 11.7 says what was built.

### 11.1 A stack is an item

A third item kind in items.toml beside `weapon` and `armour`: `stack`, with no layers,
no materials and a cap. Four templates:

```toml
[[template]]
id = "ball"          # the musket's
kind = "stack"
cap = 30             # the root's AWP carries 30; the musket drops a body in one or two
[[template]]
id = "pistol_round"
kind = "stack"
cap = 64
[[template]]
id = "carbine_round"
kind = "stack"
cap = 90             # the root's rifles carry 90
[[template]]
id = "kit"
kind = "stack"
cap = 5
heals = 50           # health, over the use (11.3)
```

A firearm names its stack: `firearm = { ammo = "ball", ... }` replaces `reserve`
(VOCABULARY.md 11 and the validator: the stack must exist and be `kind = "stack"`).

The hub (ECONOMY.md, ITEMS.md 4) gets one column, `items.quantity` (1–1,000, default 1).
A stack is one row and one slot; `move_item` into a holder that already carries a stack
of the template **merges** up to the cap and refuses the rest in words ("That is too
many. The limit is Musket Ball ×30."): that is the strict limit, and it holds for a stall's sale, a trade
and a grant alike. A stack never splits in v1 (one drag moves it whole). Gear keeps
`quantity = 1` and never merges. The same column answers ECONOMY.md 9's open question on
stacking materials, if the director wants it answered the same way; nothing here needs it.

### 11.2 The reserve is the stack

The mover's `reserve` is read from the inventory: the quantity of the stack the firearm
names, zero when none is carried. A **reload takes rounds off the stack** and the zone
tells the hub once per reload (`EconOp::Consume { item, n }`, one of the five requests a
second an account has; a reload is never that frequent). The magazine stays with the
body: a respawn **no longer fills anything**; the body comes back with the rounds it died
with in the gun and whatever the stack holds. When both are empty the trigger clicks and
`3` is the knife, as the director says. A spawn into a zone with no stack carried: the
magazine is full once (the gun was issued loaded), and that is all.

The own block of the snapshot already carries `magazine` and `reserve`; the HUD changes
nothing but what the reserve means. The stranger sees the stance only, as now.

### 11.3 The kit

`F` uses a kit in every mode (the potion of the action and the RPG modes, the medkit of the
gun; it is a `buttons::USE` bit, protocol v12, in bit 14 of the two reserved). Since
2026-10-08 the kit is one of the **item cells** of the hotbar (LOOK.md 3.2): four cells on
`F`, `8`, `9`, `0`, each holding a stack the character carries, the kit on `F` unless
moved; `USE` names the cell (`use_slot`, protocol v18) and the zone uses one of that
cell's stack, whatever its template does (a kit heals). What follows holds for every
cell. It is a script of **1,500 ms** whatever the zone's tick rate (a town's 20 Hz as a fight's 64): the
hand lowers the weapon (the view model as the reload), the body walks at half speed, a
stagger or a knockdown interrupts it and keeps the kit; it ends with a `Healed` event of
`heals` (the numbers of LOOK.md 13.8 show it) and one kit fewer on the stack (`Consume` to
the hub). Refused at full health and in the air, and while the hands are busy (a script, a
dash, a reload, the command stance), staggered or down, or with no kit carried. **A press
is a press** (`USE` is edge-triggered): one that is refused is not kept for when it would
be allowed; the player presses again. So **a refusal is said** (2026-10-08: the co-owner
pressed `F` after a hit and nothing happened, and nothing said why), as a toast in the words
table's sentences (`said.item_*`, `NotUsed::said`, 2026-12-24): what is in the way, and when to
press again. "Your hands are busy with a move. Use it when the move is over."; "You are
reloading. ..."; "You are using one already."; "Not in the air. ..."; "You are staggered. ...";
"You are at full health."; "You have no Bandage left."; for a key with nothing set on it, how
to set something; "Not while you are dead." (since 2026-12-26). (Until 2026-12-24 the four words
of the code stood there: `hands busy`, one word for a blow, a reload and a use under way.) While
the inventory or a stall is open the sentence stands in its window's own line: a toast is not
drawn under a window (CLIENT.md 4.7). The inventory's **Use** asks the next tick for the cell
itself (`Input::use_asked`) and presses no key: a window that is up lets go of every key and
button meant for the game, each frame (`Input::let_go`), and until 2026-12-26 it let go of that
press too, so Use did nothing. The kits carried show in
their cell, `×3`, in every mode. No regeneration still (3.1).

### 11.4 The quartermaster

A second stall bot in `play.sh people`, **Quartermaster**, on the market tile next to the
Keeper's, strolling as the Keeper does. Its twelve slots list stacks: three stacks of each
kind, granted by `hubctl --grant-item Quartermaster ball 10` (the grant takes a quantity
for a `stack`), and `people` grants again whenever its stall stands empty, as it does for
the Keeper today. Prices in silver, proposed: ten balls 1 s, sixteen pistol rounds 1 s,
thirty carbine rounds 1 s 50 c, one kit 2 s. A buy that would pass the cap is refused in
words before any coin moves; the root sells the remainder at full price, we do not.

The ledger keeps its principles (ECONOMY.md 1): the stacks come from `source` as every
grant does, the coin goes to the bot's purse, not to the sink; the player's stall sells a
stack as the Keeper's does, so a player who buys cheap in town and sells dear at the arena
is doing what the economy is for. A fixed NPC price is a ceiling the players' market lives
under, as the root's buy menu is.

### 11.5 Phase 15d and acceptance

Content v3 (the stack templates, `ammo` on the three firearms), hub v1.8 (the column, the
merge, `Consume`, the grant's quantity), protocol v12 (`USE`, kits on the own block),
the bot's `--sell-at` listing stacks, the quartermaster in `people`, `F` and the kit
script on both sides. Played when: a musketeer buys thirty balls, a thirty-first is
refused in words, spends them in the arena, the counter runs to 0, the trigger clicks, the
knife kills; dies with two in the magazine and comes back with two; a kit at a third
health heals 50 over a second and a half and a hit during it keeps the kit.

### 11.6 Open for the director (decided 2026-10-07: as proposed)

The caps (30, 64, 90, 5) and the prices; whether a death keeps the magazine (as proposed)
or empties it, the root's way; whether the kit works in all three modes or the gun's only;
`F` for the kit; whether materials stack by the same column now; whether a body dropped
to the ground drops its stacks (ITEMS.md 9 asks the same of gear).

### 11.7 As built (15d, 2026-10-07)

Built as 11.1–11.5 say, with these readings:

- **Content v3**: `kind = "stack"` with `cap` and `heals` in items.toml (ball 30,
  pistol_round 64, carbine_round 90, kit 5 heals 50; `layers = []`); `firearm.ammo`
  names the stack and `reserve` is gone from the firearm block (VOCABULARY.md 11:
  `Firearm.ammo`, a key of at most 48 characters, and `load_dir` refuses an ammo that is
  not a stack of items.toml). The musket got `scope = 2` the same day.
- **Hub v11**: migration 0011 (`items.quantity`, 1–1,000). The one item mover
  (`move_item_stacking`) merges a stack arriving in a `character` or `storage` holder
  onto the row of its template there and refuses past the cap in words (`said.stack_full`),
  **before** anything moves; the trade commit does the same once
  both sides' things have changed hands (since 2026-12-24, ECONOMY.md 6) and refuses the
  trade whole (since 2026-12-27 before anything moves, told to both: `said.trade_limit`); the spent row lets go of whatever still names it (a
  listing just sold, a trade just committed). A stack arriving where no stack of its
  template is stays a row, within the cap. Stacks into a stall or escrow never merge (a
  listing is a row). `ZoneEconOp::Consume { character, item, quantity }` lowers a stack
  (gone at nothing, `consume` in the item log, the second item sink) and answers the
  reading; a refusal (not carried, fewer than asked) is logged and the reading answers
  anyway. `StallBuy` answers `Gear` (the reading after the buy) instead of `Done`.
  `GearReading.stacks` (item, template, quantity, heals) rides with the gear at the
  claim, after a wear, a buy and a consume, and `HubNotice::Gear { character, reading }`
  goes to the character's zone after a session's request moved items without the zone's
  hand (the storage, a stall of its own, a craft, a decomposition, a trade: both sides).
  `gm-hub --grant-item NAME STACK HOW_MANY` grants a stack (`grant_stack`: onto the stack
  carried, up to the cap). `PLAYER_VERSION` 4: `ItemSummary.quantity` and `cap` (0 for
  what is not a stack); a stack's `what` is `ball ×25 of 30`, a kit's `does` is
  `heals 50, used with F`.
- **The simulation**: `GunState.reserve` is set by `Zone::set_stacks` from the reading
  (the quantity of the stack the firearm's `ammo` names; the kits are the stacks that
  heal, `Player.kit_heal` what one heals); `fill_guns` fills the magazine only. A
  reload moves rounds from the reserve to the magazine as before; the zone compares the
  reserve before and after a body's frames and says `ZoneEvent::RoundsLoaded { id, hand,
  rounds }`, the server tells the hub `Consume` on the row the slot remembers and lowers
  its copy at once. A respawn keeps the magazines and the kits (`Zone::respawn`); a body
  that joins a zone has its guns issued full once.
- **The kit, an item cell** (LOOK.md 3.2): `buttons::USE` (bit 14; bit 15 stays
  reserved) with the cell in `Input.use_slot` (1-based; 0 is the first cell's: protocol
  v18), `F`, `8`, `9`, `0` on the client, in every mode: the client reads them before the
  mode's own keys (2026-10-08: the RPG mode built its frame another way and never read
  `F`, so it did nothing there, in the browser and the native client alike;
  `Input::sim_input` reads them first now, and a client test presses each in the three
  modes). `Mover.bar` (`BAR_CELLS` 4 counts), `use_until`, `use_cell` and `used`;
  `item_step` begins a use on the press when `item_refusal` finds nothing against the
  cell (`ItemRefusal`: `Empty`, `InTheAir`, `Moving` for a script, a dash or the command
  stance, `Reloading`, `Using` for a use under way, `Staggered` for a stagger or a knockdown;
  its `word` is the log's, the player's sentence is the client's: 11.3); `kit_use_ticks(dt)` is `KIT_USE_MS` 1,500 at the zone's rate (it was
  96 ticks of the combat rate, which a town at 20 Hz played as 4.8 s); a stagger or a
  knockdown drops it with the item kept; it ends with one fewer in the cell and `used`
  naming the cell, on which the zone applies what the cell's template does
  (`Player.bar_heals[cell]`: a `Healed` with the body as its own source, the green
  number), says `ItemUsed { id, cell }`, logs `item used` (body, character, cell,
  template, left) and tells the hub to consume one of the template the slot's bar names
  for the cell. A heal's use begun at full health is cleared by the zone the same tick,
  also one begun in the step that ended the use before it (which used to run on and
  spend a kit for nothing), and the client drops it on the next snapshot (`using` 0).
  The body walks at half speed meanwhile and fires nothing; the stance `anim::USE` (15);
  the view model is lowered and worked as for a reload (`kit_progress`). The own block
  carries `bar` (four counts) and `using` (the cell, 3 bits; protocol v18), and the
  client adopts them, and the guns' rounds, from a snapshot that differs in them (a stack
  bought at a stall, a grant while in the zone): before, it took them only with a
  correction of position or status, so the HUD counted the kits of the claim until the
  next hit. `Zone::set_stacks(id, stacks, bar)` counts each cell's stack from the reading
  and its bar (`GearReading.bar`, ITEMS.md 4).
- **The HUD**: the item cells of the hotbar (LOOK.md 3.2): the kit's icon or name, `×N`,
  the sweep while the hands are at it, bare at none; and a toast after a press that
  used nothing, why (11.3): the client tells it from its
  predicted body (`item_refusal`) or from its health (`at full health`), logs `item F:
  <why>`, and `--report` says `items=F:kit:3,...` and `item_refused=<words>` with dashes
  for spaces. The inventory names a stack `ball ×25` and arranges the bar (ITEMS.md
  6.1).
- **The quartermaster**: `play.sh people` spawns a second stall bot, Quartermaster, on
  the square (`--sell-at 10`: ten silver a listing; 100 until 2026-12-24, when the Yard's 30
  silver was to buy a newcomer a stack), granted twelve stacks (three of ten
  balls, three of sixteen pistol rounds, three of thirty carbine rounds, three kits of
  one) whenever it carries nothing; a keeper bot lists every stack it carries beside
  what can be worn. The prices of 11.4 are approximated: every listing is the same (a kit
  included) until the bot's `--sell-at` takes a price per template.
  **Since 2026-12-25 it does** (`--sell-at ladder`: ECONOMY.md 12.2, the price ladder): a
  lot and its price are rows of items.toml (`lot`, `price`), the supplier is handed a lot a
  slot and asks a silver a lot: one bandage, ten balls, sixteen pistol rounds, thirty
  carbine rounds. 11.4's table had the bandage at twice ten balls and thirty carbine
  rounds at one and a half times; the bandage is at one because it heals 30 now (50 then)
  and a newcomer's first silver is one, and there is no half silver. The owner, that day:
  "for 5s player should be able to buy some rounds, as FPS might have used all up in the
  run, few base rounds maybe should be purchasable for that": five silver are a full pouch
  of thirty balls and two bandages.
- Tests: `gm-hub` `stacks_merge_to_the_cap_and_are_spent_through_the_zone` (the grant
  onto the stack and at the cap, the inventory's words, the reading, `Consume` and its
  refusal, a stall's sale onto the buyer's stack, the refusal past the buyer's cap with
  no coin moved, the books balanced); the gun tests of `gm-core` set the duel's stacks;
  `gm-core` `a_kit_heals_when_pressed_with_free_hands_and_a_refused_press_says_why` (the
  use and its heal at 64 and at 20 Hz, cleared at full health, refused with no kit, in
  the air and with the hands busy, the refused press not kept); `gm-client`
  `f_is_the_kit_in_every_mode` (the four item keys, the three modes),
  `a_kit_that_is_refused_says_what_is_in_the_way`,
  `the_item_cells_follow_the_abilities_a_gap_apart` and `bag::tests`
  `a_stack_is_set_on_the_bar_by_a_drag_and_the_hub_keeps_it`; `gm-hub` `tests/items.rs`
  (the bar's default, `SetBar`, `Bar`, gear refused, kept when emptied);
  `gm-server` `tests/items.rs` `a_kit_bought_at_a_stall_heals_on_a_press_and_is_kept_at_full_health`
  (the real protocol: bought at the stall, the zone's reading after the buy on the own
  block's first cell, hurt by the keeper, the press, 1.5 s, the heal, the hub's stack at
  two, kept at full health; then the kit moved to the third cell through the hub, `F`
  finding nothing and the third cell's key healing); and `scripts/check-items.sh
  --desktop` / `--browser` buy the kits at the Keeper's stall beside the sword, drag them
  onto `bar 8` in the inventory, and press `F` (now empty: `nothing to use`) by UI script
  (`key F`, CLIENT.md 9) and by a real keyboard, and `8` (`at full health`) by a real
  keyboard; in both browser builds, the WebGL2 buyer a frostweaver (the RPG mode) who
  presses `F` at full health; the zone log must show no `item used`.
- Not built: a stack that splits (one drag moves it whole); a ground pickup of a stack
  (ITEMS.md knows no ground screen); a price per template at a bot's stall; the kit's
  own motion (the reload's is borrowed); the stranger's `USE` stance drawn (it reads as
  idle until the body's look, Phase 17).

## 12. The crouch in every mode, and the crouch-jump (2026-10-22)

The director: "we need CTRL to make all character crouch, not only FPS and also make
animations and hitboxes reflect that. Also should be possible to crouch while jumping, copy
that from counter strike 1.6, allows for squeezing through tighter spaces and jumping
'effectively' higher".

### 12.1 The root, measured

Counter-Strike 1.6 (ReGameDLL's `pm_shared`): the standing hull is 72 tall, the duck hull
36, half; the eye 53 over the feet standing (`VEC_VIEW` 17 over a centre 36 up) and 30
ducked (`VEC_DUCK_VIEW` 12 over a centre 18 up). On the ground a duck takes 0.4 s
(`TIME_TO_DUCK`): the view sinks over it on a spline while the body still stands, and at its
end the origin moves down so the feet stay. In the air the duck is done at once and the
origin stays: the hull keeps its centre, the feet come up 18 and the head down 18, and a
45 u jump clears about 63 (the crouch-jump). Getting up is at once: on the ground round the
feet, in the air round the centre, and not at all while the standing hull would start in
solid. A duck begun on the ground and not yet done when the body leaves it is done in the
air: a crouch pressed with the jump, or a little before it, is a crouch-jump. Ducked, the
body moves at a third of its pace.

### 12.2 Ours

- **Keys**: Ctrl crouches in every mode. `X` keeps its part in each: the FPS mode's crouch
  beside Ctrl (a browser keeps Ctrl+W: WEB.md 3.4), the action mode's guard (its only key
  now; Ctrl guarded until today), nothing in the RPG mode (Shift guards there). The action
  mode's Space is the dodge while the kit's dash is ready (4.6); with Ctrl held it is a
  jump, so Ctrl then Space (or both at once) is a crouch-jump there with the dash ready or
  not. A phone has no crouch button yet. In a browser Shift and Ctrl trade places (the
  director's word the same evening, WEB.md 3.4): Shift crouches, Shift then Space is the
  crouch-jump, and Ctrl does Shift's part (the gun's walk, the first ability, the RPG
  guard).
- **A hull half as tall**: `Hull::Crouch`, 32 × 32 × 28, standing on the player's feet
  (mins −24, maxs +4 about the origin), so every "feet = origin + mins" stays true in both
  postures and nothing new goes on the wire. qbsp builds the clip hulls a target game names
  and no others; Quake's are a point, the player and the large hull, and Hexen II's hull 3
  is a crouching player, (−16, −16, −12) to (16, 16, 16): 28 tall, half ours and as wide.
  `gm-tools map build` compiles the map a second time with `-hexen2` and merges hull 3's
  clip trees and their planes into the Quake map (`gm-tools map crouch MAP.map MAP.bsp`
  does it to a built map): the clipnodes appended, a plane added only where the map has no
  identical one, each model's fourth head node (which Quake leaves at 0) set. Every other
  lump is byte for byte as it was; the four maps grew by 0.4–5.1 KB. The tracer reads the
  tree 12 u up its origin (`gm_bsp::CROUCH_TREE_MINS_Z`) and gives the plane back in ours.
  The zone refuses a map without the hull; the client and the tools fall back to the
  standing tree on one.
- **Down on the ground**: over `DUCK_SECS` = 0.4 s, the root's. The eye sinks over it on the
  root's spline (`Mover::duck`, `duck_curve`), the body still stands (its hull, its hitbox,
  its pace); at its end the hull is the crouched one where the feet are. A press let go
  before then never crouches, and the next press starts the time again: a crouch spammed
  faster than 0.4 s moves the eye and nothing else (the head band does not bob with it).
- **Down in the air**: at once, round the hull's centre: the origin rises `CROUCH_TUCK`
  (14 u, half of what the hull loses) so the feet come up 14 and the head down 14. A jump
  that peaks at 45.6 u clears a ledge of about 59. A crouch under way on the ground when a
  jump leaves it is done in the air the next frame, tucked; one done on the very frame a
  jump leaves waits that frame, so a crouch pressed with the jump is a crouch-jump.
- **Up**: when the button is let go, at once, if the standing hull is in open space where
  it would stand: round the feet on the ground, round the centre in the air (the origin
  goes back down the tuck). Else the body stays down and tries again every frame: under a
  low ceiling it creeps on crouched until it is out; in the air with the ground nearer than
  the tuck under its feet it lands crouched and stands on its feet there. Only a
  player-sized body crouches. A staggered or downed body keeps the posture it was struck
  in (it cannot jump either): no crouching down to shrink the hitbox while helpless, no
  getting up.
- **The eye**: 24 over the feet crouched, at the crouched origin (`Hull::Crouch.eye_height`
  0), 4 under the crouched top as Quake 3 keeps its own (the near plane is 4 u): 22 lower
  than standing. In the air the tuck lifts it 14 back, so a crouch there lowers the view 8.
- **The hitbox and the body**: `CROUCH_DROP` 22 (16 until today): the capsule's top, the
  head band with it, and the drawn head, never shorter than the capsule's width (a
  colossus's 60 crouches to 38 over its radius of 18). The capsule stands on the hull's
  feet, so in the air it follows the tuck: its bottom up 14, its top down 8. The drawn
  body squats fully, as the root's crouch does: the thighs 95° forward, the knees folded
  158°, the hips down `anim::SQUAT` (20.6 u of a striker) with the feet where they were,
  the back upright but for a 10° lean that brings the head the last of the 22 down; in
  the air the same fold is the tuck. A striker's head is at 34, its hull's top at 28: as
  in the root, the crouched body is drawn a little taller than its hull, which nobody sees
  from the eye. Names, health bars and numbers come down 22 with the head.
- **The pace**: half while crouched, on the ground and in the air (the root's is a third;
  ours was half since 15b, kept). The cone's `crouch` base counts once the crouch is done
  and only on the ground.
- **Bodies in each other's way**: the zone's boxes are each body's hull this tick, so a
  crouched body is a shorter obstacle; the client predicts with the crouched box of a body
  whose record says `CROUCHED`. Reconciliation adopts the zone's posture (and its hull)
  before it nudges the rounded position, and a posture the zone saw a frame apart is a
  soft correction (adopted and replayed).
- **Drawing the tuck**: the origin moves 14 at once in the air. The own view and the own
  body take that move back and let it go at the eye's pace (`View::lift`, from
  `Mover::stance_lift`), so the camera sinks the 8 smoothly instead of rising 14 and
  falling 22. Another body is interpolated between snapshots and its squat cross-fades over
  0.12 s; it may bob a few units at a tuck. The own body in the third person squats from
  the first frame of a crouch under way, as its eye begins to sink; everyone else sees it
  stand until the crouch is done, as its hitbox does.

- **The action mode walks along its camera**: its frame's yaw is the aim re-aimed through
  the crosshair (4.1), and that yaw bent toward a near wall's point 24 u to the right of
  the body (17° at 80 u, more nearer), so a walk straight at the crawl hole went into the
  wall beside it, and every walk at a wall curved right. The client keeps the re-aimed
  yaw for the aim and turns the keys' axes by the difference, so the keys walk where the
  camera looks (nothing on the wire changes).
- **Where to try it**: the south-west corner of the town's Yard (`town/yard.rs`,
  `crouch_course`; until 2026-12-23 the old town's north street): a wall round the corner,
  104 u high, with a crawl hole 40 u high that only a crouch goes through, and beside the
  hole a stack of crates 52 u high, which a jump (45.6 u) does not reach and a crouch-jump (59.6 u)
  does; from the crates a crouch-jump clears the wall into the little court behind it. No other
  map has anything only a crouch gets under or onto: the arena's low cover is 40 u (a jump
  clears it), its base walls 96.

### 12.3 Review (Gemini 3.1 Pro on the design, before coding)

Six findings. Taken: (1) a crouch done on the frame a jump leaves the ground is a crouched
jump with no tuck, while the root's duck time lets the jump go first: the duck time of
12.2 copies the root's, and a crouch that would be done on a jump's frame waits it; (5) an
instant crouch lets a player bob the head band 22 u every frame: the duck time again (the
root added its own against the same). Already handled: (2) BSP29's 16-bit clip node
children (the merge refuses past 32,767 and says to build the map as BSP2); (3) the merged
nodes cut along the merged planes (renumbered); (4) the plane's distance given back in the
engine's origin (the trace's shift is taken out of it); (6) the posture changes cannot put
a body into solid (the crouched box lies inside the standing one, and getting up is tested).

Gemini 3.1 Pro on the code, after: four findings. Taken: a staggered or downed body could
crouch and get up, shrinking its hitbox while helpless: it keeps its posture now (12.2).
Not taken: getting up in the air "through a thin floor" (the standing box round the same
centre contains the whole crouched box, so its test covers everything between); a lift
missed when a reconciliation replays a tuck (only when the zone corrects the posture,
which snaps the position as any correction does); a remote body "snapping into the floor"
at a tuck (the squat cross-fades over 0.12 s and keeps the feet at the hull's bottom: the
few units of bob already noted).

### 12.4 As built (2026-10-22)

`gm-core`: `Hull::Crouch`, `CROUCH_DROP` 22, `CROUCH_TUCK`, `DUCK_SECS`, `crouch_step`
(before the frame's movement; it reads the ground afresh, as the movement is about to: the
flag of the last frame does not know a spawn), `Mover::duck` and `Mover::stance_lift`,
`capsule_at` never shorter than its width, the cone's base from the posture.
`gm-bsp`: the crouched tree and its shift, `Bsp::has_crouch_hull`. `gm-tools`: `map crouch`
and the merge in `map build`; the four maps carry the hull; the town's crouch yard (the
town rebuilt: qbsp, vis, light, the hull). `gm-server`: refuses a map
without it. `gm-net`: the crouched box of a crouched body in prediction, the posture
adopted at reconciliation. `gm-model`: the full squat. `gm-client`: Ctrl crouches in every
mode, `X` guards in the action mode, the eye eased from the mover's with the tuck taken
back, the HUD's cone from the posture, names and heal numbers lower over a crouched head.
No protocol change: the record's `CROUCHED` now also means the crouched hull and is set in
the air too; a client with the old maps is refused by the map's hash (PROTOCOL.md 8).

Tests: `gm-core` `a_crouch_on_the_ground_takes_the_duck_time_and_the_eye_sinks_over_it`,
`a_crouch_goes_under_what_a_stand_cannot_and_stays_down_under_it` (a slab 36 u up stops a
standing body at its face and lets a crouched one under, keeps it down under it, lets it
stand past it), `a_crouch_jump_lands_on_a_ledge_a_jump_cannot_reach` (a 52 u ledge: a plain
jump falls back, a crouch pressed with the jump or 12 frames before it lands on top),
`in_the_air_a_crouch_keeps_the_centre_and_getting_up_waits_for_room`,
`a_helpless_body_keeps_the_posture_it_was_struck_in`, `every_mode_crouches`; `gm-client`
`ctrl_crouches_in_every_mode_and_x_keeps_its_part` (and Space with Ctrl is a jump, not
the dodge), `the_keys_walk_along_the_camera_whatever_the_aim`. **Run, not only tested**
(2026-10-22, a private hub and town from the branch's release build, a real client at
1080p on an Xvfb driven by xdotool, the positions the hub saved at a graceful logout): an
action-mode soldier crouches at the crawl hole, goes through it into the yard (y 984), and
crouch-jumps onto the crates (z 76, Ctrl then Space); an FPS soldier's plain jump stops at
the crates' face (z 24), its crouch-jump (Space then Ctrl 40 ms later) landed on them once
and fell short once on timing, as the root's does; the RPG soldier squats on Ctrl; the FPS
eye drops to the hole.
(the FPS, action and RPG presets), the two older crouch tests at the new numbers (a scoped
shot aimed 3° down at 300 u is a headshot on a crouched blade); `gm-bsp`
`the_crouched_hull_stands_on_the_same_feet_and_is_half_as_tall` (on the test room: floor,
ceiling, walls, contents, the plane's distance) and
`every_committed_map_carries_the_crouched_hull`; `gm-bsp` `tests/crouch_yard.rs` on the
town itself (the hole stops a stand at the wall and lets a crouch through; a jump at the
crates falls back off their face, a crouch-jump lands on top); `gm-model` the squat's head
down 22 with the feet where they were, for every frame.

Not built: a crouch button on a phone; a remote body's bob at a tuck smoothed away; the RPG
mode's click-to-walk through a passage only a crouch fits (the nav grid is the standing
hull's); the root's third of a pace (ours stays a half).

## 13. The keys, by style and platform (2026-12-23)

The keys of 3.7, 4.6, 5.5, 5.6 and 12 were written down where each was built, and the
client had them the same way: 62 `KeyCode` matches across `app/input.rs` and
`app/online.rs`, the hotbar's labels as strings of their own (a finger on a cell found its
key by reading the label), two constants that swapped Shift and Ctrl in a browser, and a
Keys page that told every player every style's keys.

Now there is one table, `crates/gm-client/src/keys.rs`: `Action` is what the hands can do,
and a row of `TABLE` says that a control (a key by its place on the keyboard, a mouse
button, the mouse's move, a drag, the wheel, or a finger's control) does an action in
some of the three styles on some of three platforms: a keyboard natively, a keyboard in a
browser (Shift and Ctrl trade places, WEB.md 3.4), fingers (5.6). Who reads it:

- **The input code**: `Input::holds`, `pressed` and `take` ask whether a key of an action
  is down; a key pressed in the game is `keys::actions(key, style, platform)`, and what an
  action opens is `keys::screen_key` (one line an action).
- **The hotbar**: a cell is an action (`cell_actions`), its cap `keys::cap(action, style,
  platform)`, and a finger on it holds the first key of that action.
- **The Keys page** of the menu (CLIENT.md 4.5): `keys::page(style, platform, gm)`, the
  rows of the style played on what the hands are on. The action style's Space is one row: it
  jumps, and is the dash of a body that has one.
- **Nothing under fingers** (2026-12-25): `keys::cap` is empty there, whatever is asked. The
  finger's words in the table below (`bar`, `second`, `tap`) are this document's and the
  log's; a phone's screens say what a finger does in sentences (`ui.fingers`, a lesson's
  `text_touch`), since a key cap with `bar` in it told nobody anything.
- **A key is bound by its place, and its cap shows what is printed there** (2026-12-26). The
  hands of a QWERTZ, an AZERTY or a Dvorak keyboard lie where a US keyboard's do, so no
  binding moves; the letter in the cap, in a lesson and on the Controls page is the one on
  the player's own key: sitting down is `Y` on a QWERTZ keyboard, the walk `Z Q S D` on an
  AZERTY one. In a browser the page asks `navigator.keyboard.getLayoutMap()` at the start
  and each time the window gets the focus back (`gmLayout`, WEB.md 5), and
  `keys::set_layout` keeps it for `keys::cap_of`, where every cap comes from. The letters'
  26 places only: digits, Space, Ctrl, the arrows and the mouse are called the same
  everywhere. The US letter stays where the browser does not say (Firefox, Safari), where
  the key prints something else than ASCII (a Cyrillic keyboard has the Latin letter on it
  as well), and in the desktop client: winit 0.30 has no way to ask for the layout. The
  table below is a US keyboard's.
- Later: the teaching lines (`{key:name}`, the names of `keys::ACTIONS`) and the creation
  cards.

The table, printed from the code: `keys::tests::the_modes_doc_prints_the_table` fails when
this block and `TABLE` differ (`GM_WRITE_KEYS_DOC=1 cargo test -p gm-client the_modes_doc`
writes it). A cell lists every control of the action there, the one a key cap shows first;
`bar` is the action's own cell of the hotbar under a finger, the other finger's words are
the controls of 5.6. Where an older section of this document disagrees, this is right.

<!-- keys:begin -->
| action | action keys | action in a browser | action fingers | rpg keys | rpg in a browser | rpg fingers | fps keys | fps in a browser | fps fingers |
|---|---|---|---|---|---|---|---|---|---|
| `forward` | W, Up | W, Up | stick | W, Up | W, Up |  | W, Up | W, Up | stick |
| `back` | S, Down | S, Down | stick | S, Down | S, Down |  | S, Down | S, Down | stick |
| `left` | A, Left | A, Left | stick | A, Left | A, Left |  | A, Left | A, Left | stick |
| `right` | D, Right | D, Right | stick | D, Right | D, Right |  | D, Right | D, Right | stick |
| `look` | Mouse | Mouse | drag | Right drag | Right drag | drag | Mouse | Mouse | drag |
| `zoom` |  |  |  | Wheel | Wheel | pinch |  |  |  |
| `pick` |  |  |  | LMB | LMB | tap |  |  |  |
| `jump` | Space | Space | jump | Space | Space |  | Space | Space | jump |
| `dodge` | Space | Space | jump |  |  |  |  |  |  |
| `crouch` | Ctrl | Shift |  | Ctrl | Shift |  | Ctrl, X | Shift, X |  |
| `walk` |  |  |  |  |  |  | Shift | Ctrl |  |
| `sit` | Z, Insert | Z, Insert | sit | Z, Insert | Z, Insert | sit | Z, Insert | Z, Insert | sit |
| `attack` | LMB | LMB | tap, bar | 1 | 1 | bar | LMB | LMB | tap |
| `second` | RMB | RMB | second, bar | 2, RMB | 2, RMB | second, hold, bar |  |  |  |
| `scope` |  |  |  |  |  |  | RMB | RMB | sights |
| `guard` | X | X | bar | Shift | Ctrl | bar |  |  |  |
| `quick_skill` | Shift | Ctrl |  |  |  |  |  |  |  |
| `skill1` | 1 | 1 | bar | 3 | 3 | bar | 4 | 4 | bar |
| `skill2` | 2 | 2 | bar | 4 | 4 | bar | 5 | 5 | bar |
| `skill3` | 3 | 3 | bar | 5 | 5 | bar | 6 | 6 | bar |
| `skill4` | 4 | 4 | bar | 6 | 6 | bar | 7 | 7 | bar |
| `item1` | F | F | bar | F | F | bar | F | F | bar |
| `item2` | 8 | 8 | bar | 8 | 8 | bar | 8 | 8 | bar |
| `item3` | 9 | 9 | bar | 9 | 9 | bar | 9 | 9 | bar |
| `item4` | 0 | 0 | bar | 0 | 0 | bar | 0 | 0 | bar |
| `weapon1` |  |  |  |  |  |  | 1 | 1 | bar |
| `weapon2` |  |  |  |  |  |  | 2 | 2 | bar |
| `weapon3` |  |  |  |  |  |  | 3 | 3 | bar |
| `reload` | R | R |  |  |  |  | R | R |  |
| `next_target` |  |  |  | Tab | Tab |  |  |  |  |
| `lock` | Tab | Tab |  |  |  |  |  |  |  |
| `use` | E | E | use | E | E | use | E | E | use |
| `character` | C | C |  | C | C |  | C | C |  |
| `gear` | O | O |  | O | O |  | O | O |  |
| `skills` | K | K |  | K | K |  | K | K |  |
| `bag` | I | I |  | I | I |  | I | I |  |
| `journey` | J | J | journey | J | J | journey | J | J | journey |
| `people` | P | P |  | P | P |  | P | P |  |
| `gm` | G |  |  | G |  |  | G |  |  |
| `menu` | Esc | Esc | menu | Esc | Esc | menu | Esc | Esc | menu |
| `controls` | F1 | F1 |  | F1 | F1 |  | F1 | F1 |  |
| `chat` | Enter | Enter |  | Enter | Enter |  | Enter | Enter |  |
| `report` | F9 | F9 |  | F9 | F9 |  | F9 | F9 |  |
| `stall_open` | B | B |  | B | B |  | B | B |  |
| `stall_close` | N | N |  | N | N |  | N | N |  |
| `travel` | T | T |  | T | T |  | T | T |  |
| `preset1` | F5 | F5 |  | F5 | F5 |  | F5 | F5 |  |
| `preset2` | F2 | F2 |  | F2 | F2 |  | F2 | F2 |  |
| `preset3` | F3 | F3 |  | F3 | F3 |  | F3 | F3 |  |
| `preset4` | F4 | F4 |  | F4 | F4 |  | F4 | F4 |  |
| `viewport` | V | V |  | V | V |  | V | V |  |
<!-- keys:end -->

**13.1 The keyboard alone** (2026-12-26). Josip: "Add option to use keyboard only. So wasd
are current actions, but arrows should turn camera instead. Also, since theres no left and
right mouse buttons, the keybinds for those should be 1 and 2". It is a box on the Settings
page (`Settings::keyboard_only`, off to begin with, and not shown under fingers). With it
on, `keys::binds` leaves out every row of the mouse and every arrow that walks, and puts
`keys::ALONE` in their place:

| what | action | Classic | first person |
|---|---|---|---|
| turn and tilt the view | the arrows | the arrows | the arrows |
| the left button | `1` attacks | as it was, `1` | `1` fires |
| the right button | `2` is the second | as it was, `2` | `2` is the sights |
| what stood on those digits | skills on `3` to `6` | as it was | weapons on `3` to `5`, skills on `6` to `9`, items on `F`, `0`, `H` and `L` |

A held arrow turns the view at 150 degrees a second, and less through a scope. Classic
loses the wheel's zoom and the click that picks: `Tab` picks. The game does not take the
pointer (`App::set_grab`): it stays free for the screens, and a click in the world does
nothing. The sights' key toggles a scoped gun's scope as the right button did
(`game_key_press`). The hotbar's caps and the Keys page read the same table, so they show
these keys, and the first lesson says "The arrow keys turn the view." So does a new character's
"How do you play?" (since 2026-12-27; until then it kept its sentences about the mouse, showed one
arrow of the four and no key at all for Classic's first row): Classic's first row has walking, `Tab`
and `1` there, its last one the arrows and no zoom, and
`with_the_keyboard_alone_every_row_has_its_keys_and_names_no_mouse` holds it. The four arrows are
one cap wherever keys are drawn, "Arrows" (`keys::caps`, where all four do an action): four caps
pushed the Keys page's words under the next column's keys. The table above is
the one with a mouse; `the_keyboard_alone_asks_for_no_mouse_and_gives_no_key_two_jobs`
holds this one, `the_keyboard_alone_is_read_as_the_table_says` the input code that reads
it, and `the_controls_of_the_keyboard_alone_name_no_mouse` the Keys page. On the Settings
page the Classic style's "invert" and "jolt" boxes share a row under a mouse too, as they
did under fingers: the page was one unit taller than a window may be with one more box.

**In Classic no key of the bar waits for a click** (2026-12-27; a cast without a target did, 5.3,
and nothing could answer it: Dash worked only at a picked enemy). With somebody picked a key asks
at them, as in 5.3. With nobody picked it acts at once, by the same `How::click` that tells the
mouse what to click (`rpg/alone.rs`, the one place):

- **an enemy**: the one `Tab` would pick is picked and the action asked at them. With nobody in
  sight it goes the way the body faces, level;
- **what carries the body** (Dash, Leap, Blink; not a charge, which is for an enemy): the way
  the movement keys hold, else the way the body faces. With a movement key held at the press it
  goes that way with an enemy picked too: it is the way out of a blow;
- **the ground**: what goes off round the body or is the body's own goes off where it stands. What is
  aimed at a place lands before the body, at no more than its range and 320 units, on the
  ground, and before a wall if there is one;
- **whom to heal**: the most hurt of the own squad and party in range and in sight, by the part of
  the health that is left, also with an enemy picked, who stays picked. Nobody hurt: nothing is
  spent, and a toast says so. The wire tells a squad member's full health but not a party
  member's, for whom the most that was seen counts as full; of a team-mate outside the party it
  tells no health at all, so they are not found.

The way the body faces is the way it is drawn, not the camera's (5.1: a body that walked toward
the camera stands looking at it). While the skill runs the body is turned that way, and the
movement keys still walk about the camera. A press during a blow goes off as the blow ends (a
Dash that cuts a recovery, in it); one whose cooldown runs is let go.

Open: the screens are still a pointer's (a menu's button, a vendor's row, the settings'
own box are clicked: the first switching-on needs a pointer, or the line
`keyboard_only = true` in the settings file); the lessons after the first still name the
mouse ("left mouse button", "Click"); a script's `hold` knows no arrow, so no scripted run
turns the view with one.

**No binding changed.** `app/keys_pin.rs` lists every pair of (style, platform, control)
and action as it was on 2026-12-23 before the table: 355 pairs (291 of a keyboard and
mouse on the two keyboards, 64 of fingers). It was written against the old input code
and passed there: `every_key_does_what_it_did` presses each of 79 keys and three mouse
buttons alone in each style on each keyboard (492 askings) and reads what the frame's
input, the RPG style's keys and the screens' keys make of it, which answers 223 of the
pairs; the other 132 (the mouse in the RPG style, the scope's toggle, the stall, report
and developer's keys, everything of fingers) are in methods of `App` that need a window,
and were pinned by reading. The same test passes on the code that reads the table, with
one helper of the test changed (the screens' keys are asked of `screen_keys`, where they
were asked of the two `match`es it replaced), and `keys::tests::the_table_is_the_pinned_pairs`
holds the table to all 355 and to nothing else but the one new key. (358 and 226 when
it was written: the browser diet, merged the same day, took the game master's page out of
the browser builds, so `G` is a native keyboard's alone here and a browser's table, built
without `Action::OpenGm`, has no row for it.)

**New** (leads/ui.md Q4, decided): `C` is "my character", `O` its gear, `K` its skills,
`I` the bag, `J` the journey map, `P` people, `G` the game master's page for a game
master (natively: a browser build has neither the page nor the key). `C`, `O` and `K` are
one window's tabs since 2026-12-24 (CLIENT.md 4.5.1), and `J` opens the journey's map since
the same day (4.5.2), as a finger on the objective's paper does (`Button::Journey`: with it
the fingers have one control more than the 64 pairs above).

**F1 (2026-12-25)** is the Controls page, from the game, a window and the menu: the one key
that was moved. It was `preset1`, which is F5 now; the four presets are the arena's (a build of
the pack's, worn at the next respawn there) and are asked for nowhere else, where the zone only
refused them. `the_table_is_the_pinned_pairs` has the move by name.

**What the table is not.** The keys of a screen that has the keyboard (CLIENT.md 6: a
field's editing keys, Tab, the arrows, Enter and Escape of a screen) are the toolkit's and
stay a `match` (`toolkit_key`). A replay's keys (ANTICHEAT.md 3.4) are the viewer's, not a
character's, and a UI script's `hold W 1.5` (CLIENT.md 9) names a place on the keyboard,
which the game then reads through the table as it reads a person's. Where a finger's tap,
drag and stick land is geometry (`touch_zone`): the
table names those controls for the Keys page and does not move them. `reload` is the
action style's too because `R` always sent the button there (to no gun); the Keys page
lists it for FPS only. `quick_skill` is the first skill again on the little finger's key,
its own action because it is held as a button where `skill1` is a press.

**Rejected.** A table per style (three copies of the forty rows that are every style's);
keys in the content pack (they are the client's, not the game's rules, and a browser
would fetch them); keys by the letter typed (a layout moves W A S D apart: the place on
the keyboard, as before); a cap for a finger's cell (the cell is the control).

**Review** (Gemini 3.1 Pro on the old and the new input code, asked for any key that
does something else; four findings, none taken). Tab outside the RPG style no longer
reaches `ui_key`: it did nothing there (`Key::Tab if self.rpg_mode()`). The jump button
under a finger does nothing in the RPG style: no such button is drawn there
(`touch_controls`). A dodge passed to `sim_input` in the FPS style is ignored: the frame
passes one in the action style only (`online.rs`), and a kit's dash in FPS is the skill's
key. `R` is not on the action style's Keys page: meant (above).

**Not built.** A player's own bindings (they would be rows laid over `TABLE` behind
`keys::binds`, the one function every question goes through, kept in the settings); a
gamepad (built since 2026-12-31: section 18, its rows `keys::PAD` beside this table); the
squad's commands (the wire has the command stance, `buttons::COMMAND`, and
no key of the client ever set it); a crouch, a reload and the chat under a finger (5.6);
the corner's hints and the `E` prompts still spell their keys themselves
(`app/screens.rs`).

## 14. The eye of the third person (2026-12-24)

"The camera goes into the own back near a wall" (the seventh and eighth deploy, at the
shrine of the Antechamber; the same in every corner). Both third-person cameras were one
line from the body to the place the style wants, cut at the first wall and brought 6 u back
along it. The line starts in the body, so a wall at the back put the eye into the back, and
the frame was the inside of it. `crates/gm-client/src/camera.rs` is the one camera of both
styles now, on every platform. It is the client's alone: nothing of it is on the wire or in
the simulation, and the FPS style never asks it.

### 14.1 Where the eye stands

- **A boom from a post.** The boom begins at a post beside the head and not in the body:
  over the right shoulder in the action style (24 u to the right, 12 over the eyes), over the
  crown in the RPG one (10 u over it), and runs to where the style has always had the eye.
  In the open the eye is where it was, to a hundredth of a unit, but for the two large bodies
  (the Brute, the Veteran): 16 u over their eyes and not 12, so that it clears their crown.
- **With no room behind**, the boom is short, down to nothing, and the eye is at the post,
  looking where it looked: beside the head in the action style, over it in the RPG one. The
  body is then mostly or wholly out of the frame, as it is beside or under the eye, until
  there is room behind it again.
- **A post slides along a wall it meets**, and where the eye would still end in the body
  another is taken: the style's own, the other of the two, the left shoulder, before the
  face, behind. The first with room now, in 0.1 s and in 0.2 s; back to the style's own once
  that has had room for a quarter of a second. The eye goes from one to the next round the
  head and not through it. Where none has room (a cell hardly larger than the body) the eye
  is in the head and the body is not drawn: none of the places tried on the maps (14.4) is
  such a one.
- **What is swept is the lens**, the eye and the corners of the near plane, not a point: the
  near plane is 4 u ahead and 7.4 u from the eye at its corners, and a point 6 u from a wall
  let it cut the wall open.
- **Always**: outside the body's box (the hull's sides, the hitbox's height), a clear line to
  the body's own eyes, nothing before the near plane.
- **And both shoulders in sight** where the boom's length can give it: a door's jamb or a
  pillar beside the boom hid half of the body, with the line to the head just clear of it.
- The aim of the action style (4.1) is taken from the same rig as the frame
  (`Rig::eye`): a shot goes where the middle of the picture is, in a corner too.

### 14.2 How it moves

- **In before the wall.** The turn and the walk of the last frames are carried on for 0.2 s,
  in four steps, and the boom is drawn in at the pace that has it short when the wall is
  there (the whole of it in 0.2 s). A pillar passing behind the body used to take the eye
  85 u nearer at once (253 in the RPG style). What is so now is held whatever the pace:
  after a jerk of the mouse the eye does jump rather than look out of a wall.
- **Out slowly** (a time constant of 0.22 s), and never in again on the way.
- A body the zone puts elsewhere (more than 96 u in a frame) takes the eye along at once.

### 14.3 What it sees through

- **The own body thins** as the eye comes nearer to it than 46 u, to an eighth of its pixels
  at 22 u: an even 4 by 4 pattern in the characters' shader (`characters::Veil`), its weapon
  and armour with it. It costs no blending, no order of drawing and no uniform: the share
  goes in two numbers of the block that were always 1.
- **Who stands between the eye and the own body** is thinned to three tenths, in both styles, in
  a tenth of a second and back (2026-12-25: a companion's back filled a quarter of the frame in
  the first second of a fight); and whoever is as near to the eye as the own body may be, by the
  own body's own rule (`Rig::shows`). His name stays.
- **No body is drawn nearer than 8 u of depth**, and all of it from 16: the near plane at 4
  can cut none open. This is every body's, not the own one's alone: a companion standing
  where the eye is was seen from inside too. In the FPS style neither applies.

### 14.4 The numbers

`camera/tests.rs` builds its scenes and finds its places on the maps by what they are; the
two sweeps marked `ignored` print these. Fourteen scenes (a wall behind and ahead, corners,
ceilings of 94 and 58, a pillar, a thin one, a passage, a crawl hole, their dead ends), every
hitbox, every yaw, pitches from straight up to straight down, at rest and turning at 180
degrees a second:

| | until now | now |
|---|---|---|
| eyes in the body, behind a wall, or with a wall in the near plane | 41% (86,282 of 208,320) | 0 of 610,736 |
| the same on the six built maps, at rest, at the walls round every spawn, goal and shrine | 15% (35,961 of 242,352) | 0 of 242,352 |
| a wall behind, action: the frame the own body takes, one view in ten over / the most | 42% / 98% | 5% / 14% |
| a corner, action | 56% / 98% | 5% / 14% |
| a corner, RPG | 53% / 98% | 2% / 5% |
| frames in which the near plane cuts the own body, of 576 (a corner, action) | 94 | 0 |
| the eye's largest step in the picture between two frames of that turn, in a corner, action / RPG | 35 u / 105 u | 13 u / 24 u |
| the same, a pillar passing behind | 85 u / 253 u | 9 u / 24 u |

### 14.5 The Classic eye: the whole body, over the bar (2026-12-25)

Two who had never seen the game found their own body gone in this style: with the back to a
wall, where every new character arrives, the frame was a head from behind and bare ground (14.1
had kept the eye out of the body, and nothing more); and in the open her legs stood behind the
bar and her chest behind the lesson, on a phone all but the hair. The action and the FPS styles
are as 14.1 to 14.4 have them.

- **The feet stand on a line of the frame** (`camera::Orbit::feet`), just over the lane of the
  lessons, which is over the bar: `HudPlaces::feet`, from the HUD as it is laid out, so at every
  size and under a finger. The eye is where the distance (120 to 400, as before) and that line
  put it; until then it was 90 u over the body in every frame, and the feet at 82% of it.
- **Before a wall it rises, and only then comes nearer** (`answer`): it looks steeper, up to 34
  degrees, where the horizon is still in the frame, until the whole distance is free; then it
  comes nearer, no nearer than 80 u, where the body is two fifths of the frame high; then it
  rises again, up to 72. Where none of these has room (a low ceiling), it goes where the
  most of the boom is, and what is still missing is the boom's to give (14.1). It
  is up in time for a wall that the turn or the walk brings (0.45 s ahead), and sinks again
  slowly (a time constant of 1.5 s), so that it does not nod through a row of narrow rooms. The
  pitch the player gave is kept, and is what it sinks to. The yaw is the player's alone: no walk
  turns it (what looked so, in the dungeon, was the eye jumping before the walls).
- **It stays on the body's side of a wall** (2026-12-26, `walled_off`). With the wheel all the way
  out, six metres into the Yard, the eye passed over the wall behind and stood outside: it had its
  line to the head and the shoulders, and the wall's top lay over the legs and the lower quarter of
  the frame. A place is taken now only when no wall stands between the body and the point under the
  eye, seen level from the crown: what is lower than the crown is none, nor what is narrower than
  48 u (a post), nor ground one can walk on (a hillside behind who walks down it). The way is the
  same, steeper, then nearer, then steeper. And the shins are in sight where the first two parts of
  it can give that; behind what one cannot look over (a fence at the heels) it stays where it was.
  From every spawn's first ten metres, at 240 and 400: of 5,678 views something stood before the
  body in 216, now in 24 (narrow pillars, the smithy's low room); a third of the body behind
  something at the places below, at 400: 803 of 13,752, now 341. The action style's eye is as it was.
- **A style taken in the zone** (the Build page) brings its own view: the pitch goes to that
  style's own and the eye from its old place to the new one in 0.45 s, out of the head when it
  comes from the FPS style; a drag of the player's ends the first. The target and every order of
  this style are let go.

Measured by `camera/tests.rs` and the same looks through the camera of the day before: 13,752 views,
eight ways round at every spawn, goal and shrine of the ten built maps and at the walls round
each; and the walk from the dungeon's entry through its goals, 12,848 frames at 60 a second in
eight fixed directions (240 u off, a caster):

| | until now | now |
|---|---|---|
| the whole body in the frame | 80% (11,000) | 99.8% (13,724) |
| and over the lesson's lane and the bar | 0 | 99.7% (13,710) |
| the walk: the whole body in the frame | 93.6% | 100% |
| of the frame, walls nearer than six tenths of the way to the body | 15.5% | 7.0% |
| the eye's steps of more than 12 u between two frames / the largest | 265 / 153 u | 55 / 111 u |

The steps that are left are what 14.2 holds "whatever the pace": a door's jamb or a lintel that
comes between the eye and the head from one frame to the next.

**Rejected.** To rise only, up to 72 degrees, with the whole distance kept (built and looked at):
before the Yard's wall a new character saw the ground around her from above, and neither the gate
nor the sky. The body in the middle of what the HUD leaves free: in a wide frame that is over the
middle, and half of the picture is the ground behind it. A line that follows the lesson, up and
down with it: the picture would move whenever a sentence comes.

**Known limits.** Looking up more than 50 degrees the eye is at the body's knees, and a wall
that closes in behind takes it over the head with the body in the way: up to 72 u in one
frame. In places narrower than any of the game's (a passage 40 wide and 64 high, the dead
end of a crawl hole) a turn takes it from one post to another by up to 55 u in a frame.

**Rejected.** Fading alone, with the eye left in the back (one sees through it, and the
crosshair is still behind it); the first person at a wall (the style is not the player's to
lose, and 5's clicks need the body); widening every line of the old camera (it still ends in
the body); a wider hull of the map's for the sweep (32 u across: it stops 16 u from every
wall, and invisible walls for bodies stop it too); easing the eye's place in the world (the
picture swims behind the mouse; the boom and the post are eased, in the view's own frame).

## 15. First Person: what the sight shows is what is hit (2026-12-25)

A playtester who had never seen the game stood a metre and a half from a training dummy, his
sight on the Sparring Master ten metres behind it and 85 pixels clear of the dummy's arm. Eight
arrows, eight hits on the dummy. "In First Person this is the whole game." Each arrow was a
white flash a third of the frame wide, his bow had a dot two pixels wide for a sight, and its
right button, which the style's card names, did nothing.

### 15.1 The shot

- **An FPS kit's bolts are let go from the eye.** `Kit::from_build` turns every projectile of the
  kit with `Projectile::along_the_sight`: its `spawn` is the eyes. Its speed, its drop, its spread
  and its cone stay the content's. It is done in the kit because everybody reads the kit: the
  zone that flies the bolt, the client's prediction, a mind's and a bot's aim, and the replay's
  statistics (by the shot's own origin). Nothing is new on the wire, and the zone believes
  nothing it did not believe: it has the eye and the look of the tick as it always had.
- **Near the eye the shot is as thin as the sight** (`sim::aim::sight_radius`): nearer than ten
  metres its thickness is less by as much as the body is nearer, 0.3 u for an arrow beside a
  dummy a metre and a half off, and never covers more than four pixels of the shooter's picture
  at 1080. From ten metres on it is what it was: 15.6 says why.
- **Why it was hit** (measured on the zone, a level sight, the near body's middle 48 u ahead):
  the bolt began 16 ahead, 4 right and 2 below the eye and came back to the line only at the far
  man, so at the dummy it was still 3.7 u to the right; it was 2 u thick to a side; and the
  dummy's hull was a colossus's, 18 u to a side, where its picture ends at 12.9 (its arms) and
  6.5 (its sack). A body on the right took the shot with its middle up to 23 u off the line of
  sight, one on the left up to 18. Now it is the hull's own edge on both sides (within 0.3 u), and the
  dummy's hull is a caster's (`creatures.toml`: 13 u), as wide as its arms.
- **The point it came back to was the present's.** `eye_ray_point` looked for a body where it
  stands now, while the bolt is flown through the world the shooter saw (PROTOCOL.md 7.4): a
  body that had stepped into the line since then moved the point to itself, and the shot past
  it went wide of the far target. A line from the eye asks for no point.
- **The owner's word on it.** On 2026-10-07 (10.2) he always saw the scoped mark up and right
  of the crosshair, and asked for the root's: the bolt then flew parallel to the look from the
  muzzle. The root tests a shot from the eye. The mark is under the crosshair as before, and
  now also when something stands near.
- **What stays**: a shot takes its time (PLAN.md 4.2: no hitscan) and drops. Under a level
  sight a bow's arrow is 6 u low at ten metres, 26 at twenty and 58 at thirty, in every style.
- **The other two styles are as they were**, and the same fault can be met in Action: its shot
  leaves the weapon for the point under the sight, 2 u thick, so a body whose middle is 18 to 23
  u to the right of the line from the eye takes it (hull 18; the bow and the crossbow, a body
  48, 96 and 320 u off), and none on the left; and the eye of its picture is 24 u to the right of
  the body's, so what the picture shows clear may stand before the body. A Classic shot is led
  to its target by the zone and takes whom it meets.

### 15.2 What is seen

The own bolt is drawn from the weapon in the view (the content's `spawn`, turned with the look)
in one straight line at one pace to the point under the sight, and on the tested line from there
(`fx::FromHand`). **Only powder flashes**: the "muzzle flash" of every shot was the bolt's own
head, a halo 12 u to a side, drawn 16 u before the eye. A weapon with a `firearm` keeps it (the
musket's cloud, as it was). Any other's bolt is drawn smaller the nearer it is to the eye, under
320 u: at 1920 by 1080 an arrow's halo is 27 pixels to a side where it was 530.

### 15.3 The sight

One sight for the two styles that aim with the middle of the frame, First Person and Action
(the page's playtester on a phone, in Action: "I looked for it in the picture for a minute";
it was two pixels wide whatever the screen). A dot and four arms, bone on a dark edge, drawn at
the interface's scale: 18 dots across and its edge, 40 pixels at 1920 by 1080, 58 at 2560 by
1440 and on a phone's glass (three of its pixels to one of the page's).
The arms stand as far from the dot as the shot may stray (the firearm's cone, 3.4; a bow's
`spread`), and never nearer than 4 dots. In First Person, under it, for what drops, two short
marks: where the shot is at twenty metres and at thirty. Classic has a pointer and no sight.
(`hud_view/sight.rs`; until now the four arms were a firearm's alone.)

### 15.4 The right button

With a firearm that has a scope: the scope, as before. With what shoots and is no firearm (a bow,
a crossbow, a staff, a wand): **a closer look while it is held**, the frame half as near again in
0.12 s and the mouse as much slower. It is the picture's alone: the shot is the same shot, and
nothing of it is on the wire. With a pistol or the knife: nothing, as the root (no iron sights,
section 8).

### 15.5 What was not hit

Two bolts at the Shield-bearer 24 metres off, "and a bolt that misses says nothing" (the
playtest's B-47). Now:

- **Where an own bolt meets the world it is seen to**: a breath of dust, thirty pixels across at
  1080 at the least however far off, and of an arrow or a crossbow's bolt (what pierces) the shaft
  itself with its feathers, standing the way it flew for twenty seconds. In every style; the client's alone, from
  the bolt it draws. A bullet has its black mark (10.2). Of another's arrow nothing stays: the
  wire says that it is gone and not what it met. (On a wall it is weaker than in the ground: the
  wall cuts the dust in half, and the arrow lies under the sight's own marks until one looks away.)
- **The sight says what is out of reach.** With a body under it that the shot would not get to
  (its flight is over before, or it has dropped under the body's feet: `falls_short`), the sight
  opens: no dot, the arms' ends alone, dim. The crossbow's bolt at a man's feet 24 metres off is
  such a shot, at his chest it is not.
- **The way's mark gives way under the sight** in First Person and Action: within 18 dots of it
  the plate goes and the mark is a third as strong. It stood on the man one aimed at.

### 15.6 The numbers

The film of the playtest, from his own spot (44 u from the dummy's middle, 18 beside the line of
sight): eight arrows of eight on the dummy before, eight of eight on the Sparring Master after.

The arena's First Person shooters: a preset Soldier of that style with each weapon in its hand
against the seven presets in their own gear, eight against eight, both sides, six seeds of a
minute (`gm-bot`, `tests/arena.rs`, `first_person_shooters`; ignored, run by hand). The share of
the kills it took, the mean of the seven, and its kills in all:

| weapon | before | from the eye, no thickness at all | as built |
|---|---|---|---|
| musket | 50% (361) | 42% (224) | 45% (280) |
| bow | 28% (116) | 27% (72) | 25% (96) |
| crossbow | 30% (116) | 27% (97) | 29% (141) |
| wand | 67% (475) | 50% (260) | 63% (396) |

(The spread from seed to seed was not measured: the bow's three points and the crossbow's one may
be chance. The brain that aims there faces the middle of its enemy from its own eyes, with no lead: the same
code as in every style.) A line without thickness cost them a third of their kills, so the shot
is thin only near the eye. What the musket still loses is, by the geometry (it was not measured
apart), its scatter without the scope: the cone of 3.4 opens from the eye, as the sight shows it,
and no longer from 20 u before it, a fifteenth of the way at ten metres. With the scope up it has
none to speak of. Whether its `stand` of 6 degrees should be 5.6 for that is the owner's.

**Rejected.** The bolt from the muzzle with near bodies left out of its way (what is near enough
to be left out is a number nobody can see); the muzzle's offset closing within the first metres
(it still leaves beside the line, and a body at arm's length still takes it); the shot without
drop, so that the dot is right at every distance, or let go as much higher (PLAN.md 4.2 decided
that what flies drops: the marks say by how much, and the choice is the owner's); a shot with no
thickness at all (built first: the arena's First Person shooters lost a third of their kills,
15.6); slimmer hulls for everybody (they are the balance's).

## 16. The lock (2026-12-26)

Josip: "When targeting, make sure it is possible to lock target, by clicking tab and if
there is an enemy in front of player. Clicking tab again removes the lock. When player is
locked, it will always face toward the target, similar in dark souls lock. Lock does not
work in fps mode. Add this as optional setting in the menu, controls".

**The switch.** A box at the foot of the Controls page, "Tab locks on an enemy: the view
stays on it" (`Settings::target_lock`, `target_lock` in the settings file). The third
person's two styles show it where there is a Tab; First Person and fingers have none.
**It is off to begin with** (the director's: a scripted run plays with the settings a new
file has, and the journey's scripts press `Tab` in the Classic style; switched on for
everybody it would have turned their camera).

**The action style.** `Tab` (`keys::Action::Lock`, a new row of the table) locks on the
enemy in front: of the enemies within 30 m, within 45 degrees of the middle of the view
and in sight, the one nearest the middle; of two as near it, the nearer
(`lock::in_front`). With nobody there "No enemy in front to lock on." stands over the bar.
`Tab` again lets go. While it holds, the view comes round to the enemy each frame (a time
constant of 0.08 s), turn and tilt, aimed from the third person's eye so that the middle
of the frame, the sight, is on it; the mouse and the arrows of 13.1 do not turn the view.
The body looks where the view does in this style, so it faces the enemy and goes round it
sideways. A ring lies under the enemy, as under a Classic target, and the plate top middle
is its plate. It is let go when it dies or leaves, when the own body dies, when it is
further than 40 m, when it was out of sight for 5 s (the Classic target's own five
seconds), and with the zone.

**The Classic style.** Its target is the lock: `Tab` picks as it did (the nearest enemy in
sight not yet gone through), and with the switch on a `Tab` on a picked one lets it go, so
the next `Tab` picks the next. While an enemy is picked the camera comes round behind the
body toward it (the turn only: how far down it looks stays the player's), and the body is
drawn looking at it and side-stepping round it where it ran facing its way
(`facing::own_look`'s `free`). A picked body of the own side is not locked on.

**First Person** has no lock.

Where it is: `app/lock.rs` (the rule, the turn, the two tests of them), `look_frame`,
`game_key_press`, `rpg_cycle`, `menu/controls.rs` (the box and its test,
`the_lock_has_a_box_on_the_controls_of_the_third_person`). **Not checked at a window with
an enemy in it**: that takes a zone's stack, which this change did not start; the rule and
the turn are tested by themselves, the rest was read.

Open: a way to go to the next enemy without letting go (Dark Souls has the right stick);
whether the lock should be on to begin with; a lesson that tells of it; others see a
locked Classic body turn as before (its travel), since the wire says nothing of a lock.

## 17. The homing upgrade (2026-12-27)

Josip: "there should be a special upgrade for weapon which makes primary range ability
homing. It makes that cast or throw or fireing following the target, when tab locked or if
it was aimed by crossover. Add a toggle of this in menu>settings. I'll later create some
special quest or craft to get this ability, but for now testing, do a toggle."

**The switch.** A box on the Settings page, "Homing shots" ("Homing shots (for testing)"
until 2026-12-27, when a third box came into its row)
(`Settings::homing`, off to begin with, none under fingers), beside the window's. The
client tells its zone (`FromClient::Homing`, PROTOCOL.md 60, on arrival and when it
changes) and the zone keeps it on the body (`Player::homing`). It is every player's to
switch until a quest or a craft gives it: then the zone sets the same flag and the box
goes.

**What homes.** The bolts of the body's first move (`Kit::primary`), in every style, and
nothing else: no second move, no skill, no area.

**Whom it follows**, decided as the bolt is let go (`Zone::fire`):

1. the target the shot names (`Input::target`), when it is an enemy in sight: a Classic
   body's target, and the action style's lock (16), which the client names while the
   upgrade is on, so the zone leads the bolt at it as it leads a Classic body's;
2. else the living enemy the look from the eye first meets before the world, within
   16,384 units: whom the sight was on. In the third person the body's look is the one
   through the middle of the frame (4.1), so this is the body under the dot.

Nobody of the own side is followed, nor one that nothing hurts (5.2), and with nobody to
follow the bolt flies as it always did.

**How it flies.** Each tick its velocity turns toward the middle of whom it follows by at
most 240 degrees a second, the short way round, its pace kept (`gm_core::sim::home`); it
does not fall while it follows. It follows where the body was at the tick it is stepped
for, so the steps that catch it up with the shooter's view (PROTOCOL.md 7.4) follow the
body as the shooter saw it. It goes round no wall: what stands between stops it. When the
one it follows dies it flies on as a bolt like any other, and falls again.

**What is seen.** The own bolt leaves the hand at once, with the switch on as without it, and
is one bolt to its end (since 2026-12-27; until then only the zone's was drawn, a round trip
and the delay of all other bodies later, so that within some 11 m nothing flew). While the
zone's bolt of the shot is not there to be shown, the drawn one turns by the zone's rule
(`gm_core::sim::home`) after whom the client takes it to follow: the target the shot names,
else the enemy its own picture has under the sight; with neither it flies straight. From then
on it is drawn where the zone's is (`Effects::ride`), and a gap between the two closes at half
the bolt's pace, so it never jumps. Its end, its impact and the wait of the hit's number for it
are those of any own bolt (LOOK.md 13.8).

Tests: `gm-core` (the turn: 3.75 degrees a tick at 64, its pace kept, straight back too;
a crossbow's bolt let go at an enemy 1,500 units off who then runs aside is missed without
the upgrade and lands with it, at the pace it left with; an ally under the sight is not
followed), the client (the settings file, the box; one bolt in every frame from the hand to
its end, without a jump, at delays of 5, 40 and 100 ms each way).

Open: **not played in a zone**; a chain's later stages of the first move do not home;
with the lock on and the upgrade on, every move of the action style is led at the locked
one, as a Classic body's is (the zone turns the body to a named target for any move with a
range); the numbers (240 degrees, no fall) are the director's.

## 18. The game pad (2026-12-31)

The PS4 port's first step (`~/ps4dev/gm-port/PLAN.md`, the pre-stage): a DualShock 4 plays
the desktop client, built so that the console's own pad library has only to fill the same
state. Josip: "DualShock support is wanted and is done first".

**One state, any backend** (`crates/gm-client/src/pad.rs`). A `pad::State` is what a pad is
doing: connected or not, the buttons a bit each by the DualShock's names (`pad::Control`:
Cross, Circle, Square, Triangle, L1, R1, L2, R2, L3, R3, Options, Share, PS, the touch pad's
click, the d-pad), the two sticks (−1 to 1, y down, as the DualShock and the PS4's library
report them) and the triggers' travel (0 to 1). A `pad::Backend` is asked for it once a
frame and never blocks. Natively on Linux it is `pad/linux.rs`: the kernel's input devices
read directly, sysfs for what a device is and its node for its events, a thread a device
blocking in `read` (no libudev, no crate, no `unsafe`, which the client forbids). It finds a
DualShock 4 on USB and Bluetooth (054c:05c4, 054c:09cc, 054c:0ba0), a DualSense (0ce6,
0df2), and any other pad the kernel reads by its gamepad codes, one pad at a time, Sony's
first; it looks for one once a second while there is none, and a read that fails (pulled
out) lets every control go. **On the PS4** (2026-12-31, stage 3 of the port, docs/PS4.md 9) it
is `pad/ps4.rs`: the console's own library (libScePad through the port's `gm-ps4` crate), the
first user's pad, opened at once and again a second after a failure, its newest state read
each frame (`scePadReadState` never waits) into the same `State` (the bits of the
toolchain's header, the sticks' bytes −1 to 1, the triggers' 0 to 1), its light bar the
HUD's warm lamp colour; Share and PS are never reported there; **Options, L3 and R3 held
together for 2 s end the client** (nothing of the game is bound to the three at once; the PS
button's "Close application" is the system's); while the console's keyboard on the screen is
up its presses are the dialog's and the game reads the pad at rest. A test's and a script's
hand is `pad::Fake`, a run that reads none `pad::Absent`. A browser reads no pad: the pad's code is not in its builds (the Gamepad
API was not taken in, to keep both `.wasm` files as they are).

**The same inputs as the keys** (`app/pad_view.rs`). A control pressed in the game does the
actions this table gives it in the style played, and they are held in `Input` beside the
keys (`PadHeld`): `Input::holds`, `pressed` and `take` answer for both, so the frame sent to
the zone is the one a key would have made (the wire, `gm-net` and `gm-core` did not change).
What opens a screen opens it through `keys::screen_key`, the lock, the scope and the
viewport switch as their keys do, a cell not earned yet says where it is earned. What a
press did is let go with its control, whatever is held by then. The left stick is the walk
(a finger's stick's place in `Input::axes`: the keys first), analog: half the push, half the
speed. The right stick turns the view at a rate, as the keyboard alone's arrows do (13.1),
and in Classic with R1 held it is the wheel's zoom. Read before the look, so a stick turns
the view in the frame it moved in.

**Dead zone and curve.** A stick's first 0.12 of travel (radial: a diagonal as a straight
push) is rest, the rest is stretched to the whole so that the first step past the line is a
small one, and the last 0.05 is the whole (few sticks reach 1 at every angle). The look's
push is squared (half the push turns a quarter as fast); its speed is a step of 1 to 10, 60
to 330 degrees a second, 180 at the step to begin with. Triggers are down from 0.35 of their
travel and up again under 0.25. In the settings (CLIENT.md 8): `pad_look`, `pad_invert` (the
look's up and down the other way, apart from the mouse's), `pad_dead_zone` (hundredths).

**The table.** Taken from what 4.6 and 5.5 put under the mouse and the keys: the weapon's
two moves on the triggers (R2 the left button, L2 the right), the guard held on L1 (the
action style's X, Classic's Shift), the jump on Cross (and the action style's dash, as Space
is), the crouch held on Circle, the thing in reach on Square, sitting on Triangle; the four
skills are the face buttons with **R1 held** (the second set, as a cross bar is: R1 alone
does nothing), the item bar the d-pad, Options the menu, the touch pad the journey's map. R3
is the lock where there is one (the action style's Tab, 16: Dark Souls' R3) and the next
enemy in Classic (its Tab). In Classic no key of the bar waits for a click while the pad is
the hands' last, as with the keyboard alone (13.1): with nobody picked a skill and R2 go at
the one R3 would pick, or as 13.1 says of each kind. First Person, which has no guard and no
lock, has its reload on L1, the soft walk on L3 and its three weapons on R1 and the d-pad.
What is a row of the menu (my character, its gear and skills, people, the game master's
page) is opened there; the inventory is R1 and the touch pad, the Controls page R1 and
Options, the chat R1 and the d-pad's left; the stall's two keys R1 and L1, R1 and L2; the
report R1 and R3; the developer's travel and viewport R1 and R2, R1 and L3. Not on the pad:
the action style's Shift (its first skill again, which R1 and Square are) and its R (a
reload sent to no gun, 13), Classic's click (R3 picks), the arena's four presets (F5, F2 to
F4, a test of the pack's builds). Share and PS are read and bound to nothing: the PS4 keeps
them. Printed from `keys::PAD` (`keys::tests::the_modes_doc_prints_the_pad_s_table`):

<!-- pad:begin -->
| action | action | rpg | fps |
|---|---|---|---|
| `forward` | L stick | L stick | L stick |
| `back` | L stick | L stick | L stick |
| `left` | L stick | L stick | L stick |
| `right` | L stick | L stick | L stick |
| `look` | R stick | R stick | R stick |
| `zoom` |  | R1+R stick |  |
| `jump` | Cross | Cross | Cross |
| `dodge` | Cross |  |  |
| `crouch` | Circle | Circle | Circle |
| `walk` |  |  | L3 |
| `sit` | Triangle | Triangle | Triangle |
| `attack` | R2 | R2 | R2 |
| `second` | L2 | L2 |  |
| `scope` |  |  | L2 |
| `guard` | L1 | L1 |  |
| `skill1` | R1+Square | R1+Square | R1+Square |
| `skill2` | R1+Triangle | R1+Triangle | R1+Triangle |
| `skill3` | R1+Circle | R1+Circle | R1+Circle |
| `skill4` | R1+Cross | R1+Cross | R1+Cross |
| `item1` | D-pad up | D-pad up | D-pad up |
| `item2` | D-pad right | D-pad right | D-pad right |
| `item3` | D-pad down | D-pad down | D-pad down |
| `item4` | D-pad left | D-pad left | D-pad left |
| `weapon1` |  |  | R1+D-pad up |
| `weapon2` |  |  | R1+D-pad right |
| `weapon3` |  |  | R1+D-pad down |
| `reload` |  |  | L1 |
| `next_target` |  | R3 |  |
| `lock` | R3 |  |  |
| `use` | Square | Square | Square |
| `bag` | R1+Touch pad | R1+Touch pad | R1+Touch pad |
| `journey` | Touch pad | Touch pad | Touch pad |
| `menu` | Options | Options | Options |
| `controls` | R1+Options | R1+Options | R1+Options |
| `chat` | R1+D-pad left | R1+D-pad left | R1+D-pad left |
| `report` | R1+R3 | R1+R3 | R1+R3 |
| `stall_open` | R1+L1 | R1+L1 | R1+L1 |
| `stall_close` | R1+L2 | R1+L2 | R1+L2 |
| `travel` | R1+R2 | R1+R2 | R1+R2 |
| `viewport` | R1+L3 | R1+L3 | R1+L3 |
<!-- pad:end -->

**Its words.** Where the game names a key (the bar's caps, the prompt and the lessons, a
toast's `{k.action}`), it names the pad's control once the pad was the hands' last device (a
press, a stick), and the keyboard's again after a key or the mouse (`App::words_platform`,
`Pad::named`). The face buttons and the d-pad are pictures in a cap (`ui::kit`'s `picture`:
no face of the bundle holds them), spelled ("R1+Square") where a sentence is plain text and
on the frame's record. The Controls page lists the pad's controls then, with the pad's look
speed and its invert under its second column (CLIENT.md 4.5); a line of several actions of
one hand is one cap there (`keys::joined`: the four skills "R1+" and the four face buttons;
four caps of "R1+" each were wider than the page). **The screens' caps on things to press**
name the pad's control that presses them while the pad is named (2026-12-31, stage 3 of the
port: the PS4 has no keyboard; `Ui::pad`, `Ui::drawn_cap`): a cap there is its key's promise
(CLIENT.md 3), and on the screens the pad's Cross is Enter and Circle is Escape, so Enter's cap
is drawn as Cross, Escape's as Circle, and a letter's, a digit's or a function key's as
nothing (the pad goes to such a thing by the focus and presses it with Cross). The press is
heard by the key's own cap as before, so a keyboard beside the pad keeps its promise; with
the keyboard used last the caps are the keys' again. The Controls page's lock box names the
hands' key (`{binding}`: Tab, R3). Still the keyboard's: the inventory's item cells show the
bar's caps (the d-pad's, with the pad named), which on the inventory are its cells' names, not
presses.

**On the screens** the pad moves the focus and a pointer of its own, and Cross presses
(CLIENT.md 3, "A pad on the screens"); typing stays the keyboard's on the desktop, behind
the one hook the PS4's keyboard on the screen answers (`pad::Typing`, CLIENT.md 3).

**A player with no pad** sees and feels nothing new: no pad, no `Platform::Pad`, no line of
the Controls page, no pointer of the pad's; the scan is a look at sysfs once a second. A run
nobody plays (a benchmark, a script, a UI script, a gate) reads none of the machine's pads
unless started with `--pad`; a UI script can plug in one of its own (CLIENT.md 9.1).

**The check** (Gate P of the port): the tests of `pad::tests` (the dead zone and the curve,
each control to its action in each style, the second set let go as it was pressed, plug and
unplug, the screens' keys, the Linux backend against a sysfs of a test's own), `keys::tests`
(this table, nothing done twice, nothing lost but the rows above), the menu's and the
toolkit's; `examples/virtual_pad.rs` makes a virtual DualShock 4 through `/dev/uinput` that
the kernel and the client take for a real one
(`pad::tests::the_kernel_reads_a_virtual_dualshock`, ignored without a writable
`/dev/uinput`), and `scripts/check-pad.sh` plays the windowed client with it on a display of
its own.

Rejected: gilrs (it needs libudev's headers, which the build machine does not have, and
brings a crate tree for what is 600 lines); keys pressed for the pad (a pad's hold and a
key's would let each other go: the pad holds actions); a pad's own row per screen key in the
toolkit (the focus and the arrows reach everything already: CLIENT.md 3).

Open: the lock is the switch of 16 (`target_lock`, off to begin with) on the pad as on Tab
(asked at gate 4 of the port); rumble (the light bar is the HUD's lamp colour on the PS4); the
DualShock's touch surface (only its click is read); a second pad; the presets on the pad.
