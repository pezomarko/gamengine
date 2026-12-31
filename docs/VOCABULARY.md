# Entity Vocabulary

Status: v0.4, Phase 7 (v0.3 of Phase 3 with sections 5.2–5.6 tightened and 14 added; section
15 adds the driver of a body, `Origin::Aim`, zero packets and the command stance). This document is the contract for
phases 2–7. `gm-core::vocab` mirrors it as plain data types; when the two disagree, this document
wins and the code is wrong. Changes to either require changing both in the same commit.

## 1. Principles

1. One simulation, one vocabulary. Genres (FPS, third-person, tactical) are camera, control
   scheme and HUD. They never add server rules, with one stated exception: the tactical
   viewport's sight through the squad is a grant, so its price, the command stance (section
   15), is a rule of the simulation. A body is driven by a client or by a mind; either way it
   is the same body and the frames it runs are the same inputs.
2. Six server verbs. Every ability, spell, weapon and monster attack is a timed script of verbs
   with parameters. There is no ability-specific server code path.
3. The server resolves every verb. The client predicts its own movement and `MoveSelf`, shows
   local previews of the rest, and reconciles.
4. Parameters are data in the content repository, validated at load against the ranges in
   section 11. Out-of-range content fails to load; it never fails at runtime.

## 2. Units and time

| Quantity | Unit | Notes |
|---|---|---|
| Length | world unit (u) | Quake unit. 32 u = 1 m by convention. Player hull 32 × 32 × 56 u, eyes 22 u above the hull origin. |
| Time | tick | Combat zones 64 Hz (15.625 ms). Towns 20 Hz. Content authors write milliseconds; `TickRate::ms_to_ticks` rounds **up** so nothing resolves earlier than authored. |
| Angle | degree | Yaw 0 = +X, counter-clockwise seen from above. Pitch positive = looking down. Quake conventions, Z up. |
| Speed | u/s | Gravity 800 u/s² (deliberately 2.5 g). |
| Damage | integer points | No fractions on the wire. |

## 3. Entities

- `EntityId`: u32, zone-local.
- Every simulated entity has origin, velocity, view yaw/pitch, a collision hull and party/guild
  tags. Tags are for **UI only**. Damage never reads them (PLAN.md 4.4).
- Combatants add attributes (STR, AGI, CON, INT, SPR), resources (health, stamina, focus), an
  archetype frame, one or two aspects (no armour class since 2026-10-17, MATRIX.md 4), statuses and a kit (abilities and a
  guard). Derived-stat formulas, the type matrix and the point budget live in `MATRIX.md`.
- **Hitbox** = a capsule from the archetype frame table. Never from the mesh (PLAN.md 2.9).
  **World collision** uses the same 32 × 32 × 56 hull for every player archetype in year one; the
  BSP has exactly two hull sizes and a fatter hull would not fit the same doors.

| Frame | Capsule radius | Capsule height |
|---|---|---|
| Colossus | 18 u | 60 u |
| Striker | 14 u | 56 u |
| Caster | 13 u | 56 u |
| Infiltrator | 12 u | 52 u |

## 4. Common parameter types

- **Timing** `{ windup, active, recovery }` in ticks. The verb resolves during `active`.
  `recovery` is the vulnerable window; whether it can be cancelled is an ability property.
- **Cost** `{ stamina, focus }`: ST and MP (MATRIX.md 23). Since 2026-10-22 a primary costs
  nothing, every other skill costs MP, and ST is spent by the guard alone.
- **Cooldown** `{ ticks, group }`; abilities in the same group share one cooldown.
- **DamagePacket** `{ amount, type, bypass, knockback, stagger }`. `type` is one of the three
  physical kinds (Slash, Pierce, Blunt) or the six elements (Fire, Water, Grass, Electric,
  Ground, Air) of MATRIX.md 5; `bypass` is a set of `ARMOR`, `MAGIC_SHIELD`, `EVASION`: the RPS "true
  bypasses" of PLAN.md 3.2.
- **Shape**: `Sphere{radius}`, `Cylinder{radius, height}`, `Cone{length, half_angle}`,
  `Box{half_extents}`.
- **Origin**: `SelfFeet`, `SelfEyes`, `Weapon{offset}` (forward, right, up in the actor's view
  frame), `Point`, `Aim{range}` (the spot on the floor the actor looks at, section 15; areas
  only), `Impact` (where the triggering projectile hit), `Ahead{distance}` (2026-12-28; areas
  only, at most 160: on the floor so far before the body, the way it faces, short of a wall that
  is nearer; down a stair or a slope of 48 units, and level with the feet over a deeper drop.
  `sim::floor_ahead`: the zone strikes there and the client draws there. A row says
  `origin = { ahead = 44 }`; its range is the shape's far edge, `distance` and its radius).
- **Falloff**: `None`, `Linear`, `InverseSquare`.

Friendly fire is not a parameter. It is always on for every verb that deals damage.

## 5. Verbs

### 5.1 MeleeArc

A swing that hits every capsule inside a wedge in front of the attacker.

Parameters: `reach` (u), `arc` (deg), `half_height` (u), `timing`, `damage`, `max_targets`,
`cleave_falloff` (damage multiplier per extra target), `parryable`, `hit_stop` (ticks).

Resolution: on each `active` tick the server rewinds nearby capsules to the attacker's view tick
(bounded to 200 ms, PLAN.md 11.3) and tests the wedge. Each entity is hit at most once per swing.
A hull trace from the attacker's eyes to the target's capsule centre must be clear (no hitting
through walls). If the target is guarding toward the attacker, section 5.6 applies first.

`hit_stop` (since 2026-12-24, FEEL.md 3.6): ticks a landing blow holds the poses of its striker
and of the body struck **in the picture alone**, in whole ticks of the zone's rate (rounded up,
as every time of a row). Nothing in the simulation, the prediction or the wire reads it: it is
not one of the frozen combat numbers (START.md 1), and a row's `hit_stop_ms` changes no fight.

### 5.2 Projectile

Everything ranged: bolts, arrows, thrown axes, fireballs. **No hitscan, no homing** (PLAN.md 4.2).

Parameters: `speed`, `gravity_scale`, `radius`, `lifetime`, `damage`, `pierce`, `bounce
{count, restitution}`, `drag`, `spawn: Origin`, `inherit_velocity`, `spread` (deg), `count`,
`on_hit: [Trigger]`, `on_expire: [Trigger]`. A **Trigger** is an `ApplyStatus` (on the entity
hit, or on the shooter with `target: Actor`) or an `AreaEffect` (anchored at `Impact`). The
lists are typed rather than `[Verb]` so the vocabulary stays non-recursive and wire-encodable;
projectiles that spawn projectiles are deliberately impossible.

Resolution: spawned on the server at the attacker's view tick, never rewound. Every tick the
server sweeps the projectile hull against the world and against every capsule in range,
including the shooter's allies. A hit applies `damage` and then runs `on_hit` with
`Origin::Impact` available (the status lands after the damage, MATRIX.md 7). A world hit runs
`on_hit` at the impact point with no entity; `bounce` reflects off the world instead while
bounces remain; expiry runs `on_expire` at the last position. The shooter's own capsule is
ignored for the first 2 ticks after spawn. In a First Person kit every
projectile is let go from the eyes, whatever its row says, and is thinner near them (MODES.md 15). The client spawns a predicted copy and reconciles it
by id.

**A gift** (2026-12-31) is the one bolt that seeks: a bolt whose `damage` is 0 and whose `on_hit`
is nothing but statuses with `target = "allies"` (`Projectile::a_gift`; the content refuses the
word on any other bolt). It goes to one body of the caster's side and to nobody else: the one
picked, when that one is in the row's reach and in sight; in the styles that aim, the one nearest
the sight, within 9 degrees of it. It flies there over an arc at the row's `speed` and meets
nobody on its way, friend, foe or wall (`gm-core::sim::gift`, one flight for the zone and for the
own client's drawing), and its statuses land as it comes. With nobody to go to it is the caster's
own, at the tick it is let go. A foe is never given it, whoever is picked. Mend is the one row.

### 5.3 AreaEffect

A volume that pulses.

Parameters: `shape`, `origin`, `delay`, `duration` (0 = one instant pulse), `interval`, `damage`
(optional), `hurts` (`Everyone`, what a row that says nothing means, | `Foes`), `effects: [ApplyStatus]`, `falloff`, `max_targets`, `requires_los`, `exclude_actor`.

Resolution: first pulse at `delay`, then every `interval` until `duration`. Targets are the
capsules overlapping the shape, nearest first up to `max_targets`; with `requires_los`, a trace
from the origin to the capsule centre must also be clear. Damage is scaled by `falloff` from the
centre (`Linear` = 1 − d/r, `InverseSquare` = (1 − d/r)²). `effects` with `target: Area` land on
every target after its damage, with `target: Allies` on those of them on the caster's side
(the caster among them; MATRIX.md 17's briar);
`target: Actor` lands on the caster once per pulse. The caster is
a target like anyone else unless `exclude_actor` is set,
which content uses for shockwaves that originate at the caster's own feet. `hurts = "foes"`
(2026-12-29, the director: "fix briar patch self inflicting damage and ally damage") keeps the
damage and (since 2026-12-31) the banes among its `effects` to those not of the caster's side:
`Allies`' own test turned round, so the caster, the team and in the wild the party take none, and
a creature or a dummy does; a boon among the `effects`, and what is for the `allies`, goes by its
own `target` alone. Its owner gone, it hurts nobody. The rows that say it: the briar, and since
2026-12-31 Fireball's burst (no longer does a fireball at your feet burn you), Frost Nova,
Thunderclap, Seal of Silence (it would else have silenced the caster's own side) and Venom Cloud
(`poison_cloud`, whose whole harm is its Bleed). An area a bolt lets go (`on_hit`, `on_expire`) is
of the bolt's own ability (2026-12-31; it was of the kit's first slot): what a client draws and
sounds it by. Areas ignore guards.
A cone opens the way the actor faces: level in the Classic style and for a mind, along the sight
in the other two (since 2026-12-27, MODES.md 5.3). A body is in it when its edge is, not its middle.
The area is sent to clients as an entity (its origin and largest extent) for drawing only.

### 5.4 ApplyStatus

Parameters: `status`, `duration`, `magnitude`, `max_stacks`, `stacking` (`Refresh` |
`Extend` | `Independent`), `target` (`Actor` | `Hit` | `Area` | `Allies`), `dispellable`.
`Allies` is `Area` kept to the caster's side (team, or party among the wild), and in a bolt's
`on_hit` what makes it a gift (5.2): damage does not
check sides unless its area says so (`hurts`, 5.3; section 8), a status may, as `Taunt` lands on enemies only (MATRIX.md 8).

Initial status set: `Slow`, `Haste`, `Root`, `Bleed`, `Burn`, `Chill` (stacks to `Freeze`),
`Shock` (interrupts), `Silence`, `Stagger`, `Fortify`, `Weaken`, `Expose` (grants `ARMOR`
bypass to attackers), `Regen`, `Stealth`; Phase 15d added `Knockdown` and `Launched` (MODES.md 4.5), v5 of
MATRIX.md `Taunt` (a body turned to the status's source and held there; MATRIX.md 16), and
2026-12-25 `Venom` (damage that stays until it is washed off; MATRIX.md 8). Exact semantics, stacking and immunity windows are
MATRIX.md 8. Statuses act through multipliers on `MoveVars`, resources and damage packets.
`Stealth` reduces the distance at which the entity is included in snapshots; **nothing ever
bypasses PVS culling** (PLAN.md 8).

Targets: `Actor` statuses are predicted on the client (self-buffs resolve in `step_mover` on both
sides). `Hit` means every entity the previous hitting verb of the same ability hit: a step
`ApplyStatus { target: Hit }` after a `MeleeArc` is attached to that swing and lands with each
hit, after the hit's damage; inside a projectile's `on_hit` it lands on the entity hit. `Area`
is only valid inside an `AreaEffect`'s `effects`. An entity holds at most 8 status slots; a ninth
application is refused.

Resolution: statuses tick after all verbs in a tick (section 7); damage and healing over time
pulse four times a second. Durations run in the target's frame ticks, like cooldowns.

### 5.5 MoveSelf

The actor moves itself. Predicted on the client, authoritative on the server.

Parameters: `kind` = `Dash{speed, duration}` | `Leap{forward, up}` | `Charge{speed, duration,
stop_on_hit}` | `Blink{distance}`, `cancelable`, `keep_friction`, `iframes` (default 0).

Resolution: overrides or adds to the actor's movement for the duration. `Dash` follows the
movement wish (or the facing when standing); `Charge` always follows the facing and, with
`stop_on_hit`, ends when the way is blocked by a wall or a body. `Blink` is hull-traced along the
facing on the ground plane and requires line of sight; it never passes through geometry and
leaves the actor with no velocity. Every `MoveSelf` makes the actor **evading** (MATRIX.md 6)
for its duration plus 2 ticks. Invulnerability frames are 0 unless a kit explicitly buys them:
dodging is positional.

### 5.6 Guard: Block and Parry

`Block { arc, mitigation, stamina_per_hit, stops_projectiles, move_speed_scale }`: while held,
attacks arriving from within `arc` of the defender's facing lose `mitigation` of their damage and
cost stamina. Shields stop projectiles; weapons do not.

`Parry { arc, window, whiff_recovery, on_success: [Riposte] }`: an attack resolving inside the
`window` from within `arc` is negated and `on_success` runs on the attacker: a **Riposte** is an
`ApplyStatus` (typically Stagger) or a `MeleeArc` swung by the defender. Missing the window costs
`whiff_recovery`, during which nothing can be activated. Projectiles cannot be parried; only
swings with `parryable` set can. [OPEN: kits that parry projectiles.]

The guard lives in the build's guard slot (MATRIX.md 9) and is held or pressed with the `guard`
button; it is never a step of a script. Blocking from behind does nothing: the attacker (or the
shot's origin) must be within `arc` of the defender's facing. A blocked hit costs
`stamina_per_hit` and pauses stamina regeneration; a hit the defender cannot pay for breaks the
guard (MATRIX.md 7). Attacking releases a held block; a parry window or its whiff recovery
refuses activations.

## 6. Abilities are timed verb scripts

```
Ability {
  id, name, cost, cooldown,
  steps: [ { at: ticks, verb } ],   // relative to activation
  move_scale: 0..1,                  // movement multiplier while the script runs
  interrupt: Never | OnDamage | OnStagger,
  recovery: ticks                    // the script goes on so long after its last verb
}
```

**`recovery`** (2026-12-28, `recovery_ms` in a row; 0 where a row says none). A script ended
with its last verb: a cone was let go and the body was free in the same tick, so a pose held
"while the breath is out" could not be said. With a recovery the script lasts so much longer
(`build::script_duration`): the body stays in its stance, turned to its target, at the row's
`move_scale`, and begins nothing else. It is time after the commitment (`script_commit` is
unchanged), so it ends as a blow's recovery does: a stagger ends it, and an ability that cuts
recoveries (a dash, MODES.md 4.4) cuts it. `build::script_release` is the tick everything has
left the body by (the last verb's own end); what a client shows of a cast (its gathering, its
charge's sound) runs to that tick and not to the script's end. The staff's six
second moves (Frost Breath, Flame Burst, Gust, Static Shock, Thorn Ring, Earth Pulse) hold
500 ms, and since the same day so do Ground Slam and Arrow Rain; Earthshaker holds 600.

Examples (values illustrative, tuning happens in playtests):

| Ability | Script |
|---|---|
| Crossbow shot | at 120 ms: `Projectile{speed 2400, gravity 0.4, radius 1, damage 45 pierce}`; cooldown 1.8 s; move 0.6 |
| Fireball | at 400 ms: `Projectile{speed 900, gravity 0, radius 6, on_hit: [AreaEffect{Sphere 96, damage 30 fire, effects: [ApplyStatus Burn 3 s]}]}`; interrupt OnDamage |
| Greatsword overhead | at 350 ms: `MeleeArc{reach 80, arc 60, active 4 ticks, damage 70 slash, max_targets 3, cleave 0.7}`; recovery 500 ms |
| Shield wall | `Guard::Block{arc 150, mitigation 0.8, stamina 12/hit, stops_projectiles}`; move 0.5 |
| Dash | `MoveSelf::Dash{speed 900, 10 ticks}`; cost 25 stamina |
| Healing circle | `AreaEffect{Cylinder r 128 h 96, duration 6 s, interval 1 s, effects: [ApplyStatus Regen]}` — heals enemies standing in it too |

### 6.1 The six ways an ability goes (2026-12-28)

What a player is told of where an ability goes is one of six, agreed with the director. The tip
of a hotbar cell says it after the cell's kind ("Signature · On yourself"); it is read from the
row's steps (`teach.rs`, `How::goes`), never written by hand.

| Type | Rows |
|---|---|
| At a target | a bolt that harms, a charge, a blow that strikes one |
| In front of you | a cone, an area before the body, a blow that strikes several |
| Around you | an area at the feet, a blow of the whole turn |
| At a place on the ground | an area that is aimed |
| On yourself ("On a friend, or yourself" for a gift, 5.2) | every step a status on the actor; a guard |
| Movement | any step that moves the body, but for a charge |

What is on yourself goes off at the press, whoever is picked (MODES.md 5.3).

## 7. Tick order (server)

1. Apply this tick's inputs: statuses expire, guard state, ability activations, script steps
   (`Actor` statuses and `MoveSelf` resolve here on both sides).
2. Movement for every mover (`gm-core::movement`), with `MoveSelf` overrides, players in
   ascending id order blocking each other.
3. `MeleeArc` swings resolve (with lag compensation) and their `Hit` statuses land; then
   `Projectile` spawns (forward-stepped), then `AreaEffect` spawns.
4. Projectiles step and resolve hits (with `on_hit` triggers).
5. Area effects pulse.
6. Statuses tick: damage and healing over time (every 16 ticks), stagger build-up decays.
7. Respawns (a pending respec takes effect here), loot eligibility (contribution ledger, Phase 5),
   contract state machines (Phase 5).
8. Snapshots: PVS filter, distance bands, delta encode (PROTOCOL.md).

## 8. Friendly fire and collision

Damage never checks team, party, guild or alliance (PLAN.md 4.4), but for an area whose row says
`hurts = "foes"` (5.3, since 2026-12-29; its banes too since 2026-12-31). Collision: player-player
capsule sweeps always; projectiles collide with every capsule except the shooter's own for the
first 2 ticks. Team-kill statistics feed the reputation ledger. A body that begins a step
inside another body is not held by it for that step (PROTOCOL.md 7.5): overlap is an accident
of spawning or blinking, never a prison.

## 9. Genre compilation

Since 2026-10-07 the genres are the **modes** of MODES.md: three games on this one
vocabulary, each chosen with the character's build (`Build.mode`), never switched in play.

| Mode | Aim source | Movement | What this document adds for it |
|---|---|---|---|
| Gun | the eye ray, kicked by the firearm's pattern and rolled in its cone (MODES.md 3.3, 3.4) | full, crouch, jump; a walk | `Firearm` on a primary or secondary (magazine, reload, cycle, fire mode, recoil, cone, headshot, scope); the head band (MODES.md 3.5) |
| Action | the camera ray resolved to a world point and re-aimed from the eyes, plus the magnet of a melee arc (`assist_deg`) | full; a dash that is untouchable (`iframes`) and cuts a recovery (`cancel_recovery`) | `Chain` on an ability (the next stage within a window); the statuses `Knockdown` and `Launched` under diminishing returns (MODES.md 4.5) |
| RPG | the zone's, at the frame's `target`, when it is within the ability's `range` and in sight; else as the action mode without the magnet | full about the camera, or a walk the client makes of a click | `range` on every ability (a melee arc's reach, an aimed area's, a cone's length, a bolt's as content names it) |

The tactical viewport was removed on 2026-10-06 (COMPANIONS.md 6); the command stance
(section 15) keeps its key in every mode.

## 10. Deliberately absent

No hitscan. No homing. No team check in damage. No default invulnerability frames. No stat
that scales with level (there are no levels). No ability-specific server code.

## 11. Validation ranges

| Parameter | Range |
|---|---|
| `MeleeArc.reach` | 0–160 u |
| `MeleeArc.arc`, `Guard.arc` | 0–360° |
| `Projectile.speed` | 1–20,000 u/s (a bolt; a bullet at the top, MODES.md 3.6) |
| `Projectile.lifetime` | 1 tick – 20 s |
| `AreaEffect` radius / length | 0–512 u |
| `Dash`/`Charge` speed | 0–1600 u/s |
| `Blink.distance` | 0–384 u |
| `Ability.steps[].at` | 0–10 s |
| `Ability.move_scale`, `Block.mitigation` | 0–1 |
| `Ability.recovery` | 0–2 s |
| `ApplyStatus.duration`, `max_stacks`, `Parry.window` | ≥ 1 |
| `MeleeArc.assist_deg` | 0–90° |
| `Ability.range` | 0–4096 u |
| `Chain.window` | ≤ 2 s; the next stage exists, is an `extra`, and the chain never comes round |
| `Firearm.magazine`, `ammo` | 1–100; a stack template's key of at most 48 characters, or empty (MODES.md 11.2: the reserve is the stack carried; `reserve` left the block on 2026-10-07) |
| `Firearm.reload`, `cycle` | a tick–6 s, 50 ms–3 s |
| `Firearm.headshot`, `scope` | 1–5, one of 0, 2, 4 |
| `Firearm.recoil` | at most 32 pairs, each within ±6° |
| `Firearm.cone` | `stand`, `crouch`, `scoped`, `moving`, `air`, `shot` each 0–15°, `recover` 100 ms–2 s; a firearm's steps launch a bolt |

## 12. Open questions

Which kits may parry projectiles. Whether `Stealth` distance stays a status magnitude.
(`Origin::Target` is gone: section 15.)

## 13. Phase 2 implementation notes

`gm-core::sim` implements sections 5.1, 5.2 and 5.5 (`MeleeArc`, `Projectile`, `MoveSelf`
dash/leap) and the tick order of section 7 for players and projectiles. `AreaEffect`,
`ApplyStatus`, `Guard` and `Blink` are parsed and validated but do not resolve yet (Phase 3).

Every player carries the same three-ability kit until point-buy exists (Phase 3). The numbers
are placeholders for netcode work, not tuning:

| Slot | Button | Script | Cooldown | Move scale |
|---|---|---|---|---|
| Sword | primary | at 0: `MeleeArc{reach 72, arc 90°, half_height 40, windup 90 ms, active 45 ms, recovery 160 ms, damage 35 slash, knockback 150, max_targets 3, cleave 0.7}` | 300 ms | 0.6 |
| Crossbow | secondary | at 125 ms: `Projectile{speed 1800, gravity 0.3, radius 2, lifetime 3 s, damage 40 pierce, knockback 100, spread 0.3°, spawn Weapon(16, 4, −2)}` | 1.5 s | 0.7 |
| Dash | ability 1 | at 0: `MoveSelf::Dash{900 u/s, 150 ms}`, 30 stamina | 1 s | 1.0 |

Health 100, stamina 100 regenerating 15/s, respawn 3 s after death at a free spawn point.
(Historical: the Phase 2 numbers. Since MATRIX.md v2, 2026-10-06, the sword is 60 slash at
150/60/300 ms and 600 ms, the crossbow a primary of 80 pierce at 1.8 s, and health 700–1,500;
`gm_core::sim::test_content::phase2_build` keeps the Phase 2 kit shape over the current
numbers.)

Timing rule: script clocks run in the **client's frame ticks** on both sides (the server passes
each frame's tick to `step_mover`, never its own tick), so cooldowns and dash durations elapse
identically even when the server runs two of a client's frames in one tick. The melee active
window is re-anchored to server ticks when the swing is created.

Animation states carried in snapshots (`sim::anim`): idle, run, air, windup, swing, recover,
dash, dead. They are derived on the server and never simulated on the client.

Damage never checks teams (section 8): the crossbow test in `sim.rs` fires through an ally and
hits it.

## 14. Phase 3 implementation notes

`gm-core::sim` now resolves every verb of section 5: `AreaEffect` (server), `ApplyStatus`
(`Actor` on both sides, `Hit`/`Area` on the server), `Guard` block and parry, and every
`MoveSelf` kind including `Blink` and `Charge`. The Phase 2 placeholder kit is gone: every
player runs a validated `Build` (MATRIX.md 9) compiled against the zone's content pack
(`assets/content`, MATRIX.md 10), and the zone sends that pack to every client after `Welcome`.

Animation states carried in snapshots (`sim::anim`): idle, run, air, windup, swing, recover,
dash, dead, guard, parry, cast, stagger. Derived on the server, never simulated on the client.
(Later ones: command, down, reload, use, sit, and since 2026-12-25 rise and kneel, PROTOCOL.md 56.)

The vocabulary became non-recursive in v0.3: `Trigger` (projectile hits), `[ApplyStatus]`
(area effects) and `Riposte` (parries) replaced `[Verb]`. Nothing content could express before
is lost; projectile chains were never allowed by the validator.

## 15. Phase 7: drivers, aimed areas, zero packets, the command stance

- **Drivers.** A body's frames come from a client (through the frame ledger, PROTOCOL.md 4)
  or from a mind (`gm-ai`), which hands the zone one `Input` per server tick. A mind's body
  runs exactly one frame a tick in its own frame clock; its swings are not rewound. Nothing
  else in the simulation knows the difference (COMPANIONS.md 2.1).
- **`Origin::Aim { range }`** (1..=1,024 u) replaces `Origin::Target`: the first body or world
  surface along the actor's view ray within `range`, dropped to the ground (under a body:
  its feet; with nothing in the way: the point at `range`). Current positions, no rewind,
  nothing homes: what is placed is a spot on the floor. Only an `AreaEffect` may use it.
- **A packet of amount 0 is not an attack**: no damage, knockback or stagger, not blocked,
  parried or evaded, interrupts nothing; only its triggers land (MATRIX.md 7). The healer's
  dart is such a packet with Regen on whoever it hits, friend or foe.
- **The command stance.** Button bit 11 held, while no script runs and the body is not
  staggered, puts the body in the stance; it lasts while the bit is held and 400 ms after.
  In it the frame is read as view angles only: no movement, no jump, no action, no guard.
  It is stepped in `step_mover` on both sides of the wire, like the guard; the snapshot's
  own-entity flag `commanding` settles a disagreement. Animation state 12, `command`.
- **Creatures** are builds without a budget (`CreatureDef`): attributes may leave the floors and the points,
  health is set by content (up to 60,000), and they may slot abilities marked `creature`,
  which no player build can. Everything else is the build rules.
- Animation states: idle, run, air, windup, swing, recover, dash, dead, guard, parry, cast,
  stagger, command.
