//! The authoritative simulation of one zone (server only): the frame ledger, melee with lag
//! compensation, projectiles, areas, statuses, guards, deaths, respawns and respecs.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use glam::Vec3;

use crate::build::{Build, BuildError, ContentPack, Kit, Sheet, Worn};
use crate::collide::{Aabb, BodyGrid, Composite, EntityWorld, WARD_SKIN};
use crate::geom::{Capsule, ray_capsule, sweep_sphere_capsule};
use crate::matrix::{
    Aspects, AttackerStats, DOT_PULSES_PER_S, DefenderStats, Gear, STAGGER_DECAY_PER_S,
    STAGGER_IMMUNITY_MS, STAGGER_MS, resolve_damage,
};
use crate::movement::{MoveVars, yaw_vectors};
use crate::rng::Rng;
use crate::sim::aim::sight_radius;
use crate::sim::mover::{
    Action, Company, GuardState, Input, Mover, Nearby, anim, capsule_at, melee_hit_point,
    other_side, step_mover,
};
use crate::sim::{
    CONTROL_WINDOW_MS, CREDIT_BURST, DRAIN_DEPTH, HISTORY_TICKS, MAX_FRAMES_PER_TICK,
    MAX_QUEUED_FRAMES, MAX_REWIND_TICKS, OWED_FORGIVEN, PROJECTILE_OWNER_GRACE, RESERVE_FRAMES,
    RESPAWN_MS, REST_MS, REWIND_ALLOWANCE_TICKS, SILENCE_TICKS, deep_rest, tick_delta,
};
use crate::tick::{Tick, TickRate, ms_ticks};
use crate::trace::{CollisionWorld, Contents, Hull};
use crate::vocab::{
    ApplyStatus, ArchetypeFrame, AreaEffect, Bypass, DamagePacket, DamageType, EntityId, Falloff,
    Guard, Hurts, Interrupt, MeleeArc, Mode, Origin, Projectile as ProjectileDef, Riposte, Shape,
    StackRule, Status, StatusTarget, Trigger, Verb,
};

/// A bolt this fast is a bullet (MODES.md 3.6): it leaves a mark where it meets the world.
pub const BULLET_SPEED: f32 = 10_000.0;

/// Damage- and heal-over-time pulse every this many server ticks (MATRIX.md 8: 4 per second).
pub const DOT_INTERVAL_TICKS: Tick = 64 / DOT_PULSES_PER_S;
/// From this many living bodies on, a tick keeps a grid over them for its sweeps.
const GRID_FROM: usize = 24;

/// A spawn point: hull origin, facing, team (0 = any).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spawn {
    pub origin: Vec3,
    pub yaw: f32,
    pub team: u8,
}

/// Who produces a body's frames (COMPANIONS.md 2.1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Driver {
    /// A client, through the frame ledger (PROTOCOL.md 4).
    #[default]
    Client,
    /// A mind: exactly one frame per server tick, handed over with [`Zone::drive`].
    Mind,
}

/// The furthest back a frame's claimed view is believed for statistics (half a second).
pub const MAX_CLAIMED_VIEW_LAG: Tick = 32;

/// A body as the server sees it: a player, a companion or a creature.
#[derive(Clone, Debug)]
pub struct Player {
    pub id: EntityId,
    pub sheet: Sheet,
    pub mover: Mover,
    pub health: i32,
    /// The rest's HP not yet whole (SKILLS.md 2).
    rest_hp: f32,
    /// For how long the body and all the people of its party have rested with no fight,
    /// seconds: what deepens the rest (SKILLS.md 2.1).
    pub rest_shared: f32,
    /// Server tick at which it last hurt another person or was hurt by one (SKILLS.md 2.3):
    /// a blow or a status's pulse between two bodies that clients drive. `None`: never.
    /// For `PVP_REST_MS` after it no rest of this body deepens.
    pub pvp_at: Option<Tick>,
    /// Server tick at which it last landed a hit or a bane on another player's body, a
    /// companion's included, or one of its companions did (unlike `pvp_at`, which is the
    /// rest's, both ways and two clients' alone). For `PVP_REST_MS` after it no help passes
    /// between it and a body at peace (docs/WORLD.md 16; review RV11: a body at peace
    /// hardened a squad in its fight with a person; review RV12, finding 3: nor its
    /// commander, nor one who lays a Taunt or a Weaken). Only the striker's and its
    /// commander's: one blow of a stranger does not shut the help of the one it struck.
    pub strife_at: Option<Tick>,
    /// The body spares its own side (MATRIX.md 26): its blows, bolts, areas and harmful
    /// statuses do nothing to who is no enemy of its. The zone's keeper says it
    /// ([`Zone::set_spares`]); unsaid, a blow hurts whom it meets, as it always did.
    pub spares: bool,
    /// At peace (W6's D4, docs/WORLD.md 16, set by the zone on land): nothing harmful of
    /// another player's body lands on it, and nothing harmful of its lands on one, as if
    /// both spared the other ([`Zone::spared`]); a creature's (party 0) lands as always.
    pub peaceful: bool,
    /// Its player is shown the world only after the arrival ([`Player::waiting`]): the
    /// zone's keeper says it of a session's body ([`Zone::set_waits`]); unsaid, a body is
    /// in from the start, as a test's or an offline game's is.
    pub waits: bool,
    /// The weapon's homing upgrade (MODES.md 17): the bolts of the body's first move follow
    /// whom they were let go at. The zone's keeper says it ([`Zone::set_homing`]).
    pub homing: bool,
    /// The body stands on friendly ground (SKILLS.md 2.2): a town, or a place its map marks
    /// so. The zone's keeper says it ([`Zone::set_friendly`]); there the rest's own rate
    /// comes to a body on its feet too.
    pub friendly: bool,
    pub alive: bool,
    pub respawn_at: Tick,
    pub anim: u8,
    /// The ability whose script the stance shows (`AbilityId`: the pack's index and one),
    /// while the stance is a windup, a swing, a recovery or a cast; 0 otherwise. Everybody
    /// who sees the body is told (PROTOCOL.md 5), so that a swing can be drawn where it
    /// lands.
    pub acting: u16,
    /// Clamped rewind target for melee (PROTOCOL.md 7.4).
    pub view_tick: Tick,
    /// `min(13, half_rtt_ticks + 8)`; the server sets it from the measured RTT.
    pub max_rewind: Tick,
    /// The client's one-way latency in ticks as the server measured it (0 until told).
    pub half_rtt_ticks: Tick,
    pub last_input_tick: u32,
    credits: f32,
    /// `(client tick, input, clamped view tick, claimed view tick)` waiting to run,
    /// ascending by tick.
    queue: VecDeque<(u32, Input, Tick, Tick)>,
    /// The world tick the last executed frame says it was looking at, bounded to
    /// `MAX_CLAIMED_VIEW_LAG` but not to `max_rewind`: hits are resolved against the clamped
    /// tick (a client cannot buy stale targets), statistics about where a client aimed read
    /// this one (ANTICHEAT.md 4.1).
    pub view_claimed: Tick,
    pub starved_ticks: u64,
    /// The client's own frames that ran.
    pub executed_frames: u64,
    pub dropped_frames: u64,
    /// The numbers of its clock the zone lived for it with an idle frame (PROTOCOL.md 4):
    /// those its client was silent through, and those the client was past.
    pub idle_frames: u64,
    /// The ticks of the zone's the body has not lived and its client may still bring
    /// (PROTOCOL.md 4): one more for a tick in which nothing ran, one fewer for each
    /// number past the first that ran in one tick, `OWED_FORGIVEN` fewer for a tick in
    /// which a frame of the client's ran. At `SILENCE_TICKS` the zone lives the ticks.
    owed: f32,
    /// The newest number the client has sent, in time or not; `None` before the first.
    newest_input: Option<u32>,
    pub kills: u32,
    pub deaths: u32,
    /// Stagger build-up (MATRIX.md 7), server only.
    pub stagger: f32,
    /// Build applied at the next respawn.
    pub pending_build: Option<Build>,
    /// What the body wears, as its sheet read it (GEAR.md 2): kept so that a pending
    /// build, applied at the respawn, is compiled with it too.
    pub worn: Worn,
    /// Server tick of the last hit taken (statistics, diagnostics).
    pub last_hit_tick: Tick,
    /// Server tick at which it last dealt or took damage; `None`: never. The zone reads
    /// it (what a body wears does not change in a fight, ITEMS.md 5); the sim does not.
    pub fought_at: Option<Tick>,
    /// Server tick of the blow that found it at full health, the first of those it has not
    /// healed from (START.md 5): what `ZoneEvent::Killed` counts `hurt_for` from. The sim
    /// does not read it otherwise.
    pub hurt_since: Tick,
    /// In transit to another zone (HUB.md 3.3): the body stays, visible and hittable, but no
    /// frames run.
    pub ghost: bool,
    /// Held by a scene (docs/SCENES.md 4.3), in the stance the scene gives it: its frames
    /// are consumed and never run, its yaw is the zone's and not its frames', nothing
    /// hurts it or lays a bane on it, and a mind's frame for it is dropped. Its frame
    /// clock runs on. Minds do not see it (`gm-ai`'s view).
    pub staged: Option<u8>,
    /// Flips each time the zone puts the body somewhere else ([`Zone::put_at`]): a client
    /// does not glide a body between two records whose bits differ.
    pub placed: bool,
    /// Server tick at which it last dealt or took a blow that was no status's pulse;
    /// `None`: never. What a scene's `calm` and a fixture's `E` ask (a bane that ticks is
    /// no fight: one poisoned mate would shut every chest to his party).
    pub struck_at: Option<Tick>,
    pub driver: Driver,
    /// What it wears, as the damage pipeline reads it (ITEMS.md 3): nothing, until the zone
    /// is told otherwise. It stays through a respawn and a change of build.
    pub gear: Gear,
    /// What its blows and spells do, as a share of what they would (1): the zone's minds
    /// turn a lent squad's down in a room its commander is to win himself (START.md 5).
    pub harm: f32,
    /// The party the body belongs to (COMPANIONS.md 3.1): its own id until it joins another,
    /// its commander's for a companion, 0 for a creature. Damage never reads it.
    pub party: u32,
    /// Whom it follows, for a companion; 0 for everybody else. A commander and its
    /// companions walk through each other (PROTOCOL.md 7.5), companions of one squad do not.
    pub commander: EntityId,
    /// No timed respawn: the body stays down until [`Zone::revive`] (an encounter holds its
    /// dead, a creature belongs to its encounter).
    pub hold: bool,
    /// Nothing hurts it (COMPANIONS.md 8.1 `npc`): a packet lands for nothing, not even
    /// its triggers. The town's smith.
    pub unhurt: bool,
    /// A sparring partner's manners (START.md 5, the Yard); `None` for everybody else.
    pub sparring: Option<crate::sim::Sparring>,
    /// The lines this body may not cross (START.md 5, "In order"): the boxes of the rooms
    /// that are shut to it, walls to it alone (`collide::sweep_ward`). A companion has its
    /// commander's, a creature those of whoever it fights (COMPANIONS.md 9.3).
    pub wards: Vec<Aabb>,
    /// The bars of a land's gates that are shut to it (docs/WORLD.md, "A gate that opens by
    /// the journey"): walls to it alone, as the client's prediction meets them.
    pub gates: Vec<Aabb>,
    /// The same rooms as bits, and the room a creature is posted in as its bit (0: none):
    /// a creature and somebody its room is shut to are nothing to each other
    /// ([`Player::apart`]).
    pub shut: u32,
    pub room: u32,
    /// A mind's frame for the next tick.
    next: Option<Input>,
    /// Diminishing returns on controls (MODES.md 4.5), per kind (knockdown, launched,
    /// root, taunt): how many landed in a row, and the server tick of the last.
    pub controls: [(u8, Tick); 4],
    /// The body the last executed frame aimed at (MODES.md 5.2): its health goes on the
    /// wire to this one.
    pub target: EntityId,
    /// What one of each item cell's stack heals (MODES.md 11.3), from the zone's reading
    /// of the inventory and the bar; 0 until told, and for a cell that heals nothing.
    pub bar_heals: [i32; crate::sim::BAR_CELLS],
}

/// The world a body walks in: `world`, and the bars of the gates shut to it as walls to it
/// alone (docs/WORLD.md, "A gate that opens by the journey").
fn gated<'a>(
    world: &'a dyn CollisionWorld,
    gates: &'a [Aabb],
) -> Composite<'a, dyn CollisionWorld + 'a> {
    Composite {
        world,
        solids: &[],
        own: None,
        wards: gates,
    }
}

impl Player {
    /// The way a cone from this body opens (MODES.md 5.3): where the body faces, level. In
    /// the Classic style the frame's pitch is a camera's or a click's, and a mind's is the
    /// line from its eyes to its target's middle: a cone from the feet along either dips
    /// into the floor, and misses who stands nearest. Who aims by the sight himself, in the
    /// other two styles, has his cone go along it.
    pub fn area_dir(&self) -> Vec3 {
        let by_sight = self.driver == Driver::Client && self.sheet.kit.mode != Mode::Rpg;
        let pitch = if by_sight { self.mover.pitch } else { 0.0 };
        crate::sim::view_dir(self.mover.yaw, pitch)
    }

    pub fn frame(&self) -> ArchetypeFrame {
        self.sheet.build.frame
    }

    /// The body it is (BODIES.md 3.1), an index into the pack's bodies; `None` for a
    /// creature, a companion, a bot and a character from before the bodies.
    pub fn body(&self) -> Option<u16> {
        self.sheet.build.body
    }

    pub fn team(&self) -> u8 {
        self.sheet.team
    }

    pub fn capsule(&self) -> Capsule {
        self.mover
            .capsule(self.frame())
            .scaled(self.sheet.derived.scale)
    }

    /// The hitbox it had where the rewind found it (`origin`, crouched or not): as
    /// `capsule`, a boss's as large as it is drawn.
    fn capsule_then(&self, origin: Vec3, crouched: bool) -> Capsule {
        capsule_at(origin, self.mover.mv.hull, self.frame(), crouched)
            .scaled(self.sheet.derived.scale)
    }

    pub fn aabb(&self) -> Aabb {
        self.mover.aabb()
    }

    pub fn queued_frames(&self) -> usize {
        self.queue.len()
    }

    /// How far the newest number its client has sent is past the body's clock
    /// (PROTOCOL.md 5, v60): 1 or more while the client's frames come in time (one waits
    /// in reserve), 0 or less once the zone has lived a number the client had not brought.
    /// 0 before the first frame.
    pub fn input_margin(&self) -> i32 {
        self.newest_input
            .map_or(0, |n| tick_delta(n, self.last_input_tick))
    }

    /// The ticks of the zone's the body has not lived and may still be brought.
    pub fn owed(&self) -> f32 {
        self.owed
    }

    /// The account of one tick (PROTOCOL.md 4): `lived` numbers ran in it, one of them
    /// the client's own or none.
    fn settle(&mut self, lived: u32, own_ran: bool) {
        if lived == 0 {
            self.owed += 1.0;
        } else {
            self.owed -= (lived - 1) as f32;
        }
        if own_ran {
            self.owed -= OWED_FORGIVEN;
        }
        self.owed = self.owed.max(0.0);
    }

    /// Whether it hurt another person or was hurt by one within `PVP_REST_MS` of `now`
    /// (SKILLS.md 2.3): no rest of its deepens, and no help passes between it and a body at
    /// peace (docs/WORLD.md 16).
    pub fn fought_a_person_lately(&self, now: Tick, dt: f32) -> bool {
        self.pvp_at.is_some_and(|at| {
            (tick_delta(now, at).max(0) as u32) < ms_ticks(crate::sim::PVP_REST_MS, dt)
        })
    }

    /// Whether a hit landed between it and another player's body, a companion's included,
    /// within `PVP_REST_MS` of `now` ([`Player::strife_at`]).
    pub fn in_strife_lately(&self, now: Tick, dt: f32) -> bool {
        self.strife_at.is_some_and(|at| {
            (tick_delta(now, at).max(0) as u32) < ms_ticks(crate::sim::PVP_REST_MS, dt)
        })
    }

    /// A client's body whose client has sent no frame yet (docs/WORLD.md 16, "Not yet in"):
    /// its player has not seen the world (a browser on land fetches it first, seconds long,
    /// and sends nothing meanwhile). Until its first frame comes nothing hurts it or lays a
    /// bane on it, no mind sees it and every body passes through it; the session's
    /// first-input limit bounds the wait. The first frame that comes ends it, not the first
    /// that runs: one frame sent again and again stays in the queue as its reserve and
    /// never runs (review RV11, finding 1).
    pub fn waiting(&self) -> bool {
        self.waits
            && self.driver == Driver::Client
            && self.executed_frames == 0
            && self.queue.is_empty()
    }

    /// Whether the room one of the two is posted in is shut to the other, or a line that is
    /// shut to one of them stands between them (START.md 5, "In order"): neither can hurt
    /// the other or put anything on it.
    pub fn apart(&self, other: &Player) -> bool {
        self.shut & other.room != 0
            || other.shut & self.room != 0
            || self.beyond_a_line(other)
            || other.beyond_a_line(self)
    }

    /// Whether it stands in a room that is shut to it (its own legs do not bring it there).
    pub fn over_a_line(&self) -> bool {
        let own = self.aabb();
        self.wards.iter().any(|w| own.gap(w) < -WARD_SKIN)
    }

    /// Whether `other` stands in a room that is shut to this body, and it does not.
    pub fn beyond_a_line(&self, other: &Player) -> bool {
        if self.wards.is_empty() {
            return false;
        }
        let (own, there) = (self.aabb(), other.aabb());
        let within = |body: &Aabb, room: &Aabb| body.gap(room) < -WARD_SKIN;
        let mut wards = self.wards.iter();
        wards.any(|w| within(&there, w) && !within(&own, w))
    }

    pub fn max_health(&self) -> i32 {
        self.sheet.derived.health
    }

    /// Whether it dealt or took damage within the last `ticks` ticks.
    pub fn fought_within(&self, now: Tick, ticks: Tick) -> bool {
        self.fought_at
            .is_some_and(|at| (tick_delta(now, at).max(0) as u32) < ticks)
    }

    /// Whether it dealt or took a blow that was no status's pulse within the last `ticks`
    /// ticks.
    pub fn struck_within(&self, now: Tick, ticks: Tick) -> bool {
        self.struck_at
            .is_some_and(|at| (tick_delta(now, at).max(0) as u32) < ticks)
    }

    /// HP comes back only while resting, in whole points, with no event: a rest is no
    /// heal, so it draws no threat (SKILLS.md 2).
    ///
    /// A rest the whole party shares deepens (SKILLS.md 2.1): `together` says that every
    /// person of the body's party in the zone rests, `now` is the zone's tick. While that
    /// holds and the body neither dealt nor took damage for `REST_MS`, the rest gives
    /// `deep_rest` times its own, HP, ST and MP alike. The mover gave ST and MP their own
    /// rate (`step_mover`, which a client predicts); what the depth adds is the zone's, as
    /// HP is, and a client takes it as it takes a blocked blow's stamina.
    ///
    /// On friendly ground (SKILLS.md 2.2, [`Player::friendly`]) a body that does not rest
    /// has the rest's own rate all the same, sitting or on its feet, while it neither dealt
    /// nor took damage for `REST_MS`: HP and MP, and ST up to the rest's rate. That is never
    /// deep: the depth is of a rest.
    fn rest(&mut self, frame: Tick, now: Tick, dt: f32, together: bool) {
        let quiet = !self.fought_within(now, ms_ticks(REST_MS, dt));
        if !self.mover.resting(frame, dt) {
            self.rest_shared = 0.0;
            if !(self.friendly && quiet) {
                self.rest_hp = 0.0;
                return;
            }
            let d = self.sheet.derived;
            self.rest_hp += d.rest_health * dt;
            let whole = self.rest_hp.floor();
            self.rest_hp -= whole;
            self.health = (self.health + whole as i32).min(self.max_health());
            // (The mover gave ST its standing rate: the zone adds what the rest's is more.)
            let more = (d.rest_stamina - d.stamina_regen).max(0.0) * dt;
            if tick_delta(frame, self.mover.regen_pause_until) >= 0 {
                self.mover.stamina = (self.mover.stamina + more).min(d.stamina);
            }
            self.mover.focus = (self.mover.focus + d.rest_focus * dt).min(d.focus);
            return;
        }
        // (A fight between people keeps the rest at its own rate for five minutes.)
        let calm = together && quiet && !self.fought_a_person_lately(now, dt);
        self.rest_shared = if calm { self.rest_shared + dt } else { 0.0 };
        let deep = deep_rest(self.rest_shared);
        let d = self.sheet.derived;
        self.rest_hp += d.rest_health * deep * dt;
        let whole = self.rest_hp.floor();
        self.rest_hp -= whole;
        self.health = (self.health + whole as i32).min(self.max_health());
        let more = (deep - 1.0) * dt;
        if more > 0.0 {
            if tick_delta(frame, self.mover.regen_pause_until) >= 0 {
                self.mover.stamina = (self.mover.stamina + d.rest_stamina * more).min(d.stamina);
            }
            self.mover.focus = (self.mover.focus + d.rest_focus * more).min(d.focus);
        }
    }

    fn attacker_stats(&self) -> AttackerStats {
        let stats = self.own_stats();
        AttackerStats {
            physical_mult: stats.physical_mult * self.harm,
            elemental_mult: stats.elemental_mult * self.harm,
            ..stats
        }
    }

    /// What it hits with by its build, its gear and what is on it.
    fn own_stats(&self) -> AttackerStats {
        // The affinity and the group are a body's (BODIES.md 7.3): a preset in nothing
        // and a creature have neither.
        let affinity = match self.sheet.group {
            Some(_) => self.sheet.build.aspects,
            None => Aspects::NONE,
        };
        // Fury is Weaken the other way: damage dealt × (1 − weaken + fury).
        let statuses = &self.mover.statuses;
        AttackerStats::from_derived(
            &self.sheet.derived,
            statuses.magnitude(Status::Weaken) - statuses.magnitude(Status::Fury),
            &self.gear,
            affinity,
            self.sheet.group,
        )
    }
}

/// A swing in progress (server only).
#[derive(Clone, Debug)]
pub struct Swing {
    pub attacker: EntityId,
    pub ability: u8,
    /// What `ZoneEvent::Hit::ability` says of its blows.
    pub source: u16,
    pub arc: MeleeArc,
    pub stats: AttackerStats,
    pub active_from: Tick,
    pub active_until: Tick,
    pub view_tick: Tick,
    pub hit: Vec<EntityId>,
    /// `Hit`-targeted statuses of the steps that follow the arc, applied with each hit.
    pub on_hit: Vec<ApplyStatus>,
    /// A parry riposte: not tied to a running script.
    pub riposte: bool,
    /// A heavy blow (GEAR.md 7): a blocker pays twice.
    pub heavy: bool,
}

#[derive(Clone, Debug)]
pub struct Projectile {
    pub id: EntityId,
    pub owner: EntityId,
    pub ability: u8,
    /// The pack's name of the ability that let it go (`AbilityId`; 0 none), fixed when it is
    /// made: what `ZoneEvent::Hit::ability` says of its hits and of the areas it triggers, and
    /// what a client is told it is of (PROTOCOL.md 68).
    pub source: u16,
    pub input_tick: u32,
    pub def: ProjectileDef,
    pub stats: AttackerStats,
    pub pos: Vec3,
    pub vel: Vec3,
    pub spawned: Tick,
    pub dies: Tick,
    pub pierce_left: u8,
    pub bounces_left: u8,
    pub hit: Vec<EntityId>,
    /// The multiplier in the head band (MODES.md 3.5): a firearm's, 1 for anything else.
    pub headshot: f32,
    /// The eye a First Person shot left (MODES.md 15.1): near it the bolt is thinner
    /// ([`crate::sim::aim::sight_radius`]). `None` for one that left the weapon.
    pub sight: Option<Vec3>,
    /// Whom it follows (MODES.md 17): a homing bolt's target, while that lives.
    pub homing: Option<EntityId>,
}

/// How long an instant area (one pulse, no duration) stays on the wire after its pulse,
/// so that it is in a snapshot and the shockwave can be seen where it struck.
pub const INSTANT_AREA_ECHO_MS: u32 = 100;

/// A pulsing volume (VOCABULARY.md 5.3), server only.
#[derive(Clone, Debug)]
pub struct Area {
    pub id: EntityId,
    pub owner: EntityId,
    pub ability: u8,
    /// The pack's name of the ability that made it, as a bolt's ([`Projectile::source`]): what
    /// `ZoneEvent::Hit::ability` says of its pulses' blows.
    pub source: u16,
    pub def: AreaEffect,
    pub stats: AttackerStats,
    pub origin: Vec3,
    /// Facing for cones.
    pub dir: Vec3,
    pub next_pulse: Tick,
    pub ends: Tick,
    pub pulses: u32,
}

impl Area {
    /// Largest extent, for the wire and for drawing.
    pub fn radius(&self) -> f32 {
        self.def.shape.extent()
    }
}

/// Recent origins per entity for melee rewinds.
#[derive(Clone, Debug, Default)]
pub struct History {
    /// Per recorded tick: each living body's hull origin and whether it was crouched
    /// (MODES.md 3.5: the rewound capsule is as short as the body was).
    frames: VecDeque<(Tick, Vec<Recorded>)>,
}

/// One body in a tick of the history: its id, its hull origin, whether it crouched.
pub type Recorded = (EntityId, Vec3, bool);

impl History {
    pub fn record(&mut self, tick: Tick, bodies: Vec<Recorded>) {
        self.frames.push_back((tick, bodies));
        while self.frames.len() > HISTORY_TICKS {
            self.frames.pop_front();
        }
    }

    /// Origin and posture of `id` at `tick`, or at the nearest later recorded tick.
    pub fn body_at(&self, tick: Tick, id: EntityId) -> Option<(Vec3, bool)> {
        self.frames
            .iter()
            .filter(|(t, _)| tick_delta(*t, tick) >= 0)
            .min_by_key(|(t, _)| tick_delta(*t, tick))
            .and_then(|(_, bodies)| {
                bodies
                    .iter()
                    .find(|(e, _, _)| *e == id)
                    .map(|(_, o, c)| (*o, *c))
            })
    }

    /// Origin of `id` at `tick`, or at the nearest later recorded tick.
    pub fn origin_at(&self, tick: Tick, id: EntityId) -> Option<Vec3> {
        self.body_at(tick, id).map(|(o, _)| o)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HitKind {
    Melee,
    Projectile,
    Area,
    /// Damage over time (Bleed, Burn).
    Dot,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ZoneEvent {
    Hit {
        attacker: EntityId,
        target: EntityId,
        amount: i32,
        kind: HitKind,
        /// What the target's block took off the hit (0 when it was not blocked).
        absorbed: i32,
        /// Where the blow landed (LOOK.md 13.11): a bolt's or a blade's point on the hull,
        /// the body's centre for an area or a pulse.
        at: Vec3,
        /// How its element met the body ([`crate::matrix::Aspects::matchup`]).
        matchup: Option<bool>,
        /// The ability that landed it (`AbilityId`, fixed when its swing, bolt or area was
        /// made, whatever its owner does by now): 0 for a status's pulse, a riposte (a parry's
        /// answer), and anything else no ability names.
        ability: u16,
    },
    /// A bullet met the world (MODES.md 10.2, the director 2026-10-07): where, and the
    /// surface's normal; the mark it leaves is the client's.
    Impact {
        at: Vec3,
        normal: Vec3,
    },
    Healed {
        target: EntityId,
        /// Who put the Regen there (0 = nobody).
        source: EntityId,
        /// Health actually restored: healing a full body is not healing.
        amount: i32,
    },
    /// A reload took rounds off the stack carried (MODES.md 11.2): `hand` 0 the primary,
    /// 1 the secondary. The zone's hub is told.
    RoundsLoaded {
        id: EntityId,
        hand: u8,
        rounds: u16,
    },
    /// One of an item cell's stack was used up (MODES.md 11.3, LOOK.md 3.2): the cell,
    /// 0-based; the heal is a `Healed` of its own.
    ItemUsed {
        id: EntityId,
        cell: u8,
    },
    Killed {
        victim: EntityId,
        /// 0 = the world.
        killer: EntityId,
        /// The blow that did it: how it was delivered, its damage type, and whether it was
        /// a heavy one (GEAR.md 7).
        kind: HitKind,
        dtype: DamageType,
        heavy: bool,
        /// Ticks since the victim was last at full health: 0 for one blow out of nowhere.
        hurt_for: Tick,
    },
    Respawned(EntityId),
    /// A blow or a bane would have landed on a body a scene holds (docs/SCENES.md 4.6):
    /// nothing was done to it. A status's pulse is not told.
    Spared {
        target: EntityId,
        attacker: EntityId,
    },
    ProjectileSpawned {
        id: EntityId,
        owner: EntityId,
        input_tick: u32,
        /// Ticks the projectile was stepped forward at once: how far behind the present
        /// the shooter's view of the world was, as far as the zone honours it (PROTOCOL.md
        /// 7.4).
        lag: Tick,
        /// How far behind the present the shooter's frame says its view was, bounded only
        /// by `MAX_CLAIMED_VIEW_LAG`: what its aim is judged against.
        view_lag: Tick,
        speed: f32,
        gravity: f32,
        /// Ticks it flies at most.
        lifetime: Tick,
        /// Where it left from: the muzzle, or the eye when the muzzle was in a wall.
        origin: Vec3,
    },
    ProjectileRemoved(EntityId),
    AreaSpawned {
        id: EntityId,
        owner: EntityId,
    },
    AreaRemoved(EntityId),
    Parried {
        defender: EntityId,
        attacker: EntityId,
        /// What the blow would have landed for on an open guard: a parried blow is the
        /// defender's work in full (COMPANIONS.md 11).
        raw: i32,
    },
    /// A blow that landed for nothing: the target is posted in a room that is shut to the
    /// attacker, or the other way round (START.md 5, "In order").
    Shut {
        attacker: EntityId,
        target: EntityId,
    },
    /// A blow that did nothing: the sparring partner it struck takes none of that body's now
    /// (`Sparring::takes`).
    Refused {
        attacker: EntityId,
        target: EntityId,
    },
    /// A sparring partner's swing is over and touched nobody (one that a stagger broke off
    /// is not told: it never landed).
    Missed {
        attacker: EntityId,
    },
    /// A body's script was carried through (`Mover::carried`): its last step resolved. A
    /// recovery cut short afterwards takes nothing back; a script cut before its last step (a
    /// stagger, a blow that breaks a casting, let go) is not told. `ability`: its `AbilityId`.
    Carried {
        actor: EntityId,
        ability: u16,
    },
    /// The attacker's blow cost the defender more stamina than it had.
    GuardBroken {
        defender: EntityId,
        attacker: EntityId,
    },
    Staggered(EntityId),
    StatusApplied {
        target: EntityId,
        status: Status,
        source: EntityId,
        /// It changed something: a status the target did not carry was put on it, or a
        /// cleanse or a dispel took at least one thing off. False for a refresh of one
        /// that still stood and for a cleanse that found nothing (what an encounter's
        /// ledger counts as support is the first kind, COMPANIONS.md 11).
        fresh: bool,
    },
}

/// The head band (MODES.md 3.5): a bolt entering the hull within this many units of its top
/// is a headshot.
pub const HEAD_BAND: f32 = 12.0;

/// What a firearm's shot adds to a bolt (MODES.md 3.3, 3.4), and the body it is aimed at.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Shot {
    /// Where the spray has turned the gun before this shot (MODES.md 3.3).
    pub turn: (f32, f32),
    pub cone_deg: f32,
    pub headshot: f32,
    pub target: u32,
}

/// The largest id a body, a projectile or an area gets: ids above it are the numbers a
/// zone gives parties of people (gm-server's `PARTY_BASE`), and a party is told apart
/// from a body by it.
pub const MAX_ENTITY_ID: EntityId = 0x7FFF_FFFF;

/// How far the eye ray is followed for the point a free-aimed bolt converges on
/// (MODES.md 3.3); past it the bolt flies along the look.
pub const CONVERGE_RANGE: f32 = 16_384.0;

/// The authoritative simulation of one zone.
pub struct Zone {
    pub rate: TickRate,
    pub tick: Tick,
    pub content: ContentPack,
    players: BTreeMap<EntityId, Player>,
    projectiles: Vec<Projectile>,
    areas: Vec<Area>,
    swings: Vec<Swing>,
    history: History,
    next_id: EntityId,
    rng: Rng,
    spawns: Vec<Spawn>,
    respawn_ticks: Tick,
    pub events: Vec<ZoneEvent>,
}

/// How far down a quiet client's body looks for its ground (`Zone::quiet`).
const QUIET_FALL: f32 = 4096.0;

impl Zone {
    /// `spawns` are hull-origin spawn points; an empty list spawns at the origin.
    pub fn new(rate: TickRate, seed: u64, spawns: Vec<Spawn>, content: ContentPack) -> Zone {
        Zone {
            rate,
            tick: 0,
            content,
            players: BTreeMap::new(),
            projectiles: Vec::new(),
            areas: Vec::new(),
            swings: Vec::new(),
            history: History::default(),
            next_id: 1,
            rng: Rng::new(seed),
            spawns: if spawns.is_empty() {
                vec![Spawn {
                    origin: Vec3::new(0.0, 0.0, 24.0),
                    yaw: 0.0,
                    team: 0,
                }]
            } else {
                spawns
            },
            respawn_ticks: rate.ms_to_ticks(RESPAWN_MS),
            events: Vec::new(),
        }
    }

    pub fn players(&self) -> impl Iterator<Item = &Player> {
        self.players.values()
    }

    pub fn player(&self, id: EntityId) -> Option<&Player> {
        self.players.get(&id)
    }

    pub fn player_mut(&mut self, id: EntityId) -> Option<&mut Player> {
        self.players.get_mut(&id)
    }

    pub fn projectiles(&self) -> &[Projectile] {
        &self.projectiles
    }

    pub fn areas(&self) -> &[Area] {
        &self.areas
    }

    pub fn history(&self) -> &History {
        &self.history
    }

    pub fn spawns(&self) -> &[Spawn] {
        &self.spawns
    }

    /// The team with fewer living or dead players (1 or 2); for auto-assignment.
    pub fn smallest_team(&self) -> u8 {
        let count = |t: u8| self.players.values().filter(|p| p.team() == t).count();
        if count(2) < count(1) { 2 } else { 1 }
    }

    fn alloc_id(&mut self) -> EntityId {
        let id = self.next_id;
        assert!(id <= MAX_ENTITY_ID, "entity ids exhausted");
        self.next_id += 1;
        id
    }

    /// Add a player at a free spawn point of its team. Ids are monotonic and never reused.
    /// A build that fails MATRIX.md 9 is refused.
    pub fn add_player(
        &mut self,
        world: &dyn CollisionWorld,
        build: Build,
        team: u8,
    ) -> Result<EntityId, BuildError> {
        build.validate(&self.content)?;
        let (origin, yaw) = self.free_spawn(world, Hull::Player, team);
        Ok(self.add_player_at(build, team, origin, yaw))
    }

    /// Add a player at an exact hull origin (zone handoff arrivals, tests). The build is
    /// trusted (validate it first).
    pub fn add_player_at(&mut self, build: Build, team: u8, origin: Vec3, yaw: f32) -> EntityId {
        let sheet = Sheet::new(build, &self.content, team);
        self.add_body(sheet, origin, yaw, Driver::Client)
    }

    /// Add a body with a ready sheet (a player's, a companion's or a creature's) at an exact
    /// hull origin. Its party is itself; see [`Zone::set_party`].
    pub fn add_body(&mut self, sheet: Sheet, origin: Vec3, yaw: f32, driver: Driver) -> EntityId {
        let id = self.alloc_id();
        let mover = Mover::spawn(origin, yaw, &sheet);
        let health = sheet.derived.health;
        let p = Player {
            id,
            sheet,
            mover,
            health,
            alive: true,
            respawn_at: 0,
            anim: anim::IDLE,
            acting: 0,
            view_tick: self.tick,
            view_claimed: self.tick,
            max_rewind: MAX_REWIND_TICKS,
            half_rtt_ticks: 0,
            last_input_tick: 0,
            credits: CREDIT_BURST,
            queue: VecDeque::new(),
            starved_ticks: 0,
            rest_hp: 0.0,
            rest_shared: 0.0,
            friendly: false,
            pvp_at: None,
            spares: false,
            peaceful: false,
            waits: false,
            strife_at: None,
            homing: false,
            executed_frames: 0,
            dropped_frames: 0,
            idle_frames: 0,
            owed: 0.0,
            newest_input: None,
            kills: 0,
            deaths: 0,
            stagger: 0.0,
            pending_build: None,
            worn: Worn::NONE,
            last_hit_tick: 0,
            fought_at: None,
            hurt_since: self.tick,
            ghost: false,
            staged: None,
            placed: false,
            struck_at: None,
            driver,
            gear: Gear::NONE,
            harm: 1.0,
            bar_heals: [0; crate::sim::BAR_CELLS],
            party: id,
            commander: 0,
            hold: false,
            unhurt: false,
            sparring: None,
            wards: Vec::new(),
            gates: Vec::new(),
            shut: 0,
            room: 0,
            next: None,
            controls: [(0, 0); 4],
            target: 0,
        };
        self.players.insert(id, p);
        id
    }

    /// Ticks between the pulses of a status at this zone's rate: a pulse a second
    /// (`DOT_INTERVAL_TICKS` is this at 64 Hz; a zone at 20 Hz pulsed every 0.8 s by it,
    /// and its statuses did a third of what they say).
    fn dot_interval(&self) -> Tick {
        (self.rate.hz() / DOT_PULSES_PER_S).max(1)
    }

    /// What a body wears from now on (ITEMS.md 3.3): at once, for every packet made or
    /// landing after this. Kept within the cap whatever was told.
    pub fn set_gear(&mut self, id: EntityId, gear: Gear) {
        if let Some(p) = self.players.get_mut(&id) {
            p.gear = gear.clamped();
        }
    }

    /// What a body's worn things bring to its kit (GEAR.md 2), from now on: the sheet is
    /// compiled again with the build it has, and the body is rearmed (nothing running, every
    /// cooldown ready, as at a respec), since the slots now hold other abilities. Health,
    /// stamina, focus and the place stand. A change of gear is refused in a fight (ITEMS.md
    /// 5), so nothing is interrupted that mattered. `true` when something changed.
    pub fn set_worn(&mut self, id: EntityId, worn: Worn) -> bool {
        let content = &self.content;
        let Some(p) = self.players.get_mut(&id) else {
            return false;
        };
        if p.worn == worn {
            return false;
        }
        p.worn = worn.clone();
        let sheet = Sheet::wearing(p.sheet.build.clone(), worn, content, p.team());
        let was = std::mem::replace(&mut p.sheet, sheet);
        p.mover.rearm(&was.kit, &p.sheet, p.last_input_tick);
        true
    }

    /// The stacks a body carries (MODES.md 11), as the hub reads them: `(template,
    /// quantity, heals)`, and its item bar (LOOK.md 3.2): the template on each cell. A
    /// firearm's reserve is the quantity of the stack its `ammo` names; a cell counts the
    /// stack it names and heals what that template says. Told at the claim and after
    /// every change the hub knows of.
    pub fn set_stacks(
        &mut self,
        id: EntityId,
        stacks: &[(String, u32, Option<i32>)],
        bar: &[Option<String>],
    ) {
        let Some(p) = self.players.get_mut(&id) else {
            return;
        };
        let kit = &p.sheet.kit;
        // A firearm's reserve, and a bow's arrows (GEAR.md 7): the stack the ability names.
        for (g, slot) in p.mover.guns.iter_mut().zip([kit.primary, kit.secondary]) {
            let Some(ammo) = slot.and_then(|i| kit.abilities[i as usize].ammo_stack()) else {
                continue;
            };
            g.reserve = stacks
                .iter()
                .filter(|(t, _, _)| t == ammo)
                .map(|(_, q, _)| *q)
                .sum::<u32>()
                .min(u16::MAX as u32) as u16;
        }
        for cell in 0..crate::sim::BAR_CELLS {
            let template = bar.get(cell).and_then(|t| t.as_deref());
            let of_cell = stacks
                .iter()
                .filter(|(t, _, _)| Some(t.as_str()) == template);
            p.mover.bar[cell] = of_cell
                .clone()
                .map(|(_, q, _)| *q)
                .sum::<u32>()
                .min(u16::MAX as u32) as u16;
            p.bar_heals[cell] = of_cell.filter_map(|(_, _, h)| *h).max().unwrap_or(0);
        }
    }

    /// `id` is a companion of `commander`'s from now on ([`Player::commander`]).
    pub fn set_commander(&mut self, id: EntityId, commander: EntityId) {
        if let Some(p) = self.players.get_mut(&id) {
            p.commander = commander;
        }
    }

    /// `id` spares its own side from now on, or no longer does ([`Player::spares`]).
    pub fn set_spares(&mut self, id: EntityId, spares: bool) {
        if let Some(p) = self.players.get_mut(&id) {
            p.spares = spares;
        }
    }

    /// `id` is at peace with the other players' bodies from now on, or no longer is
    /// ([`Player::peaceful`]).
    pub fn set_peaceful(&mut self, id: EntityId, peaceful: bool) {
        if let Some(p) = self.players.get_mut(&id) {
            p.peaceful = peaceful;
        }
    }

    /// Whether `attacker` spares `target`: it spares its own side, and `target` is another
    /// body that is no enemy of its; or the two are players' bodies (no creature's, party 0)
    /// and either is at peace ([`Player::peaceful`]).
    fn spared(&self, attacker: EntityId, target: EntityId) -> bool {
        let (Some(a), Some(t)) = (self.players.get(&attacker), self.players.get(&target)) else {
            return false;
        };
        attacker != target && (Self::at_peace(&self.players, a, t) || a.spares && !Self::foes(a, t))
    }

    /// Whether `attacker` spares `target` as one that spares its own side (MATRIX.md 26),
    /// peace aside: what a packet of no harm (amount 0, it lands for its triggers) is asked,
    /// as each status it carries is asked again where it lands (review RV11: Mend).
    fn spares_its_side(&self, attacker: EntityId, target: EntityId) -> bool {
        let (Some(a), Some(t)) = (self.players.get(&attacker), self.players.get(&target)) else {
            return false;
        };
        attacker != target && a.spares && !Self::foes(a, t)
    }

    /// Whether bodies `a` and `b` walk through each other for peace (docs/WORLD.md 16):
    /// both are players' own bodies (no companion's, no creature's) at peace with each
    /// other, or either is not yet in ([`Player::waiting`]). What the movement pass does,
    /// and what a client is told of each body it is sent (PROTOCOL.md 5, the status mask's
    /// bit 23), so that its prediction does the same. (A commander and its companions walk
    /// through each other besides, PROTOCOL.md 7.5; companions collide with each other and
    /// with everybody else at peace or not, review RV12, finding 4: a lent squad stands as
    /// four bodies, not in one spot.)
    pub fn passes_through(&self, a: EntityId, b: EntityId) -> bool {
        let (Some(a), Some(b)) = (self.players.get(&a), self.players.get(&b)) else {
            return false;
        };
        a.waiting()
            || b.waiting()
            || a.commander == 0 && b.commander == 0 && Self::at_peace(&self.players, a, b)
    }

    /// Whether body `p` is at peace ([`Player::peaceful`]): its own flag, or for a companion
    /// its commander's (review RV8, finding 6: no second flag to keep in step).
    fn peaceful_of(players: &BTreeMap<EntityId, Player>, p: &Player) -> bool {
        p.peaceful || p.commander != 0 && players.get(&p.commander).is_some_and(|c| c.peaceful)
    }

    /// Whether two bodies are at peace with each other (W6's D4, docs/WORLD.md 16): two
    /// players' bodies (no creature's, party 0), either of them at peace.
    fn at_peace(players: &BTreeMap<EntityId, Player>, a: &Player, t: &Player) -> bool {
        a.id != t.id
            && a.party != 0
            && t.party != 0
            && (Self::peaceful_of(players, a) || Self::peaceful_of(players, t))
    }

    /// Whether a blow, a bolt or a harmful area of `owner`'s passes `t` over where its
    /// targets are chosen (review RV8, finding 2): `t` is at peace with it, or not yet in
    /// ([`Player::waiting`]); it takes no place among them and does not stop a bolt. A
    /// body that only spares its own side (MATRIX.md 26) is not passed over: a bolt stops
    /// at the friend it meets.
    fn passed_over(
        players: &BTreeMap<EntityId, Player>,
        owner: Option<&Player>,
        t: &Player,
    ) -> bool {
        t.waiting() || owner.is_some_and(|a| Self::at_peace(players, a, t))
    }

    /// Whether a help (a boon or a cleanse) of `source`'s on `target` is refused: one of the
    /// two is at peace and the other fought a person lately (review RV8, finding 2), so a
    /// body nobody can touch does not harden a fighter, nor is it made a fighter's helper.
    /// A companion fought lately when its commander did (review RV12, finding 3: a squad is
    /// one side; a companion's blow marks its commander, [`Zone::mark_strife`]).
    fn help_refused(&self, source: EntityId, target: EntityId) -> bool {
        let (Some(a), Some(t)) = (self.players.get(&source), self.players.get(&target)) else {
            return false;
        };
        let (now, dt) = (self.tick, self.rate.dt());
        let peace = |p: &Player| Self::peaceful_of(&self.players, p);
        let strife = |p: &Player| {
            p.in_strife_lately(now, dt)
                || p.commander != 0
                    && (self.players.get(&p.commander)).is_some_and(|c| c.in_strife_lately(now, dt))
        };
        source != target && (peace(a) && strife(t) || peace(t) && strife(a))
    }

    /// A hit or a bane of `striker`'s landed on `target`: between two players' bodies (no
    /// creature's, party 0) the striker and, for a companion, its commander are in strife
    /// from now ([`Player::strife_at`], the help rule's, docs/WORLD.md 16).
    fn mark_strife(&mut self, striker: EntityId, target: EntityId) {
        let party = |id: EntityId| self.players.get(&id).map_or(0, |p| p.party);
        if striker == target || party(striker) == 0 || party(target) == 0 {
            return;
        }
        let now = self.tick;
        let commander = self.players.get(&striker).map_or(0, |p| p.commander);
        for id in [striker, commander] {
            if let Some(p) = self.players.get_mut(&id).filter(|_| id != 0) {
                p.strife_at = Some(now);
            }
        }
    }

    /// `id`'s weapon has the homing upgrade, or no longer has ([`Player::homing`]).
    pub fn set_homing(&mut self, id: EntityId, homing: bool) {
        if let Some(p) = self.players.get_mut(&id) {
            p.homing = homing;
        }
    }

    /// `id` stands on friendly ground, or no longer does ([`Player::friendly`]).
    pub fn set_friendly(&mut self, id: EntityId, friendly: bool) {
        if let Some(p) = self.players.get_mut(&id) {
            p.friendly = friendly;
        }
    }

    pub fn set_party(&mut self, id: EntityId, party: u32) {
        if let Some(p) = self.players.get_mut(&id) {
            p.party = party;
        }
    }

    /// `id`'s player sees the world only once its client has it ([`Player::waits`]).
    pub fn set_waits(&mut self, id: EntityId, waits: bool) {
        if let Some(p) = self.players.get_mut(&id) {
            p.waits = waits;
        }
    }

    /// Whether anything hurts the body (the town's people: never).
    pub fn set_unhurt(&mut self, id: EntityId, unhurt: bool) {
        if let Some(p) = self.players.get_mut(&id) {
            p.unhurt = unhurt;
        }
    }

    /// The rooms shut to a body (START.md 5, "In order"): their bits, and the boxes it
    /// cannot walk into. (A companion has its commander's, both.)
    pub fn set_shut(&mut self, id: EntityId, shut: u32, wards: Vec<Aabb>) {
        if let Some(p) = self.players.get_mut(&id) {
            p.shut = shut;
            p.wards = wards;
        }
    }

    /// The bars of the gates shut to a body (docs/WORLD.md, "A gate that opens by the
    /// journey").
    pub fn set_gates(&mut self, id: EntityId, gates: Vec<Aabb>) {
        if let Some(p) = self.players.get_mut(&id) {
            p.gates = gates;
        }
    }

    /// The lines a creature may not cross now: those of whoever it fights.
    pub fn set_wards(&mut self, id: EntityId, wards: Vec<Aabb>) {
        if let Some(p) = self.players.get_mut(&id) {
            p.wards = wards;
        }
    }

    /// The room a creature is posted in, as a bit.
    pub fn set_room(&mut self, id: EntityId, room: u32) {
        if let Some(p) = self.players.get_mut(&id) {
            p.room = room;
        }
    }

    /// A body put down somewhere else, standing still, and nothing else of it changed
    /// (START.md 5, "In order": one that is found in a room shut to it): at `origin`, or
    /// where one that comes new stands.
    pub fn put(&mut self, world: &dyn CollisionWorld, id: EntityId, origin: Option<Vec3>) {
        let team = self.players.get(&id).map_or(0, |p| p.team());
        let to = match origin {
            // (Somebody else may stand there by now.)
            Some(origin) => self.spot_near(world, origin, Hull::Player),
            None if self.spawns.is_empty() => return,
            None => self.free_spawn(world, Hull::Player, team).0,
        };
        if let Some(p) = self.players.get_mut(&id) {
            p.mover.mv.origin = to;
            p.mover.mv.velocity = Vec3::ZERO;
            p.mover.dash = None;
        }
    }

    /// Everything in the air and on the ground is gone, and every blow on its way with it: a
    /// dungeon made new (START.md 5, "Doors") begins without what the last raid threw.
    /// Each is told gone, as in [`Zone::remove_player`] (review RV12, finding 7).
    pub fn clear_thrown(&mut self) {
        let bolts = self
            .projectiles
            .drain(..)
            .map(|p| ZoneEvent::ProjectileRemoved(p.id));
        self.events.extend(bolts);
        let areas = self.areas.drain(..).map(|a| ZoneEvent::AreaRemoved(a.id));
        self.events.extend(areas);
        self.swings.clear();
    }

    /// Hold a body's respawn (or release it): a held body stays down until [`Zone::revive`].
    /// Releasing a dead body lets the timed respawn run from now.
    pub fn set_hold(&mut self, id: EntityId, hold: bool) {
        let now = self.tick;
        let respawn_ticks = self.respawn_ticks;
        if let Some(p) = self.players.get_mut(&id) {
            if p.hold && !hold && !p.alive {
                p.respawn_at = now.wrapping_add(respawn_ticks);
            }
            p.hold = hold;
        }
    }

    /// A mind's frame for the next tick (COMPANIONS.md 2.1). Ignored for client-driven bodies.
    pub fn drive(&mut self, id: EntityId, input: Input) {
        if let Some(p) = self.players.get_mut(&id)
            && p.driver == Driver::Mind
            && p.staged.is_none()
        {
            p.next = Some(input);
        }
    }

    /// Put a body back on its feet at `origin` with full pools and nothing running: a held
    /// body's respawn, or a creature restored by its encounter. Cooldowns are cleared too
    /// when `fresh` (a reset creature starts over; a respawning player keeps them).
    pub fn revive(&mut self, id: EntityId, origin: Vec3, yaw: f32, fresh: bool) {
        self.swings.retain(|s| s.attacker != id);
        let content = &self.content;
        let Some(p) = self.players.get_mut(&id) else {
            return;
        };
        let was_dead = !p.alive;
        if let Some(build) = p.pending_build.take() {
            p.sheet = Sheet::wearing(build, p.worn.clone(), content, p.team());
        }
        let (cooldowns, away) = (p.mover.cooldowns, p.mover.away);
        p.mover = Mover::spawn(origin, yaw, &p.sheet);
        if !fresh {
            p.mover.cooldowns = cooldowns;
            p.mover.away = away;
        } else {
            // Ready at once in the body's own frame clock.
            p.mover.cooldowns = [p.last_input_tick; crate::sim::MAX_ABILITIES];
        }
        p.health = p.sheet.derived.health;
        p.alive = true;
        p.stagger = 0.0;
        p.next = None;
        if was_dead {
            self.events.push(ZoneEvent::Respawned(id));
        }
    }

    /// A free place to stand near `near`: the point itself, then rings around it, where the
    /// hull is in open space, has ground under it and overlaps no living body. Falls back to
    /// `near`.
    pub fn spot_near(&self, world: &dyn CollisionWorld, near: Vec3, hull: Hull) -> Vec3 {
        let free = |origin: Vec3| -> Option<Vec3> {
            if world.point_contents(hull, origin) != Contents::Empty {
                return None;
            }
            // Reachable in a straight line from the point (not through a wall).
            if world.trace(Hull::Point, near, origin).fraction < 1.0 {
                return None;
            }
            let down = world.trace(hull, origin, origin - Vec3::Z * 96.0);
            if down.start_solid || down.fraction >= 1.0 {
                return None;
            }
            let bb = Aabb::around(down.end, hull);
            (!self
                .players
                .values()
                .any(|p| p.alive && p.aabb().overlaps(&bb)))
            .then_some(down.end)
        };
        for radius in [0.0f32, 48.0, 80.0, 112.0, 160.0] {
            let steps = if radius == 0.0 { 1 } else { 8 };
            for i in 0..steps {
                let a = i as f32 * core::f32::consts::TAU / steps as f32;
                let p = near + Vec3::new(a.cos(), a.sin(), 0.0) * radius;
                if let Some(spot) = free(p) {
                    return spot;
                }
            }
        }
        near
    }

    /// A scene holds the body, in `stance` (docs/SCENES.md 4.3). Whatever it was in the
    /// middle of ends, companions and creatures too: a move, a blow on its way, a guard,
    /// a dash; one that sat or crouched stands; one in the air is stood on the ground
    /// under it. What a cast or a blow cost stays spent.
    pub fn stage(&mut self, world: &dyn CollisionWorld, id: EntityId, stance: u8) {
        self.swings.retain(|s| s.attacker != id);
        let dt = self.rate.dt();
        let Some(p) = self.players.get_mut(&id) else {
            return;
        };
        p.staged = Some(stance);
        p.next = None;
        p.mover.let_go();
        p.mover.seat = crate::sim::Seat::Up;
        crate::sim::crouch_step(world, &mut p.mover, false, false, dt);
        let mv = &mut p.mover.mv;
        let down = world.trace(mv.hull, mv.origin, mv.origin - Vec3::Z * QUIET_FALL);
        if !down.start_solid && down.fraction < 1.0 {
            mv.origin = down.end;
        }
        mv.velocity = Vec3::ZERO;
    }

    /// The stance a held body shows from now on; nothing for one that is not held.
    pub fn pose(&mut self, id: EntityId, stance: u8) {
        if let Some(p) = self.players.get_mut(&id)
            && p.staged.is_some()
        {
            p.staged = Some(stance);
        }
    }

    /// The scene lets the body go, where it stands and as it faces.
    pub fn unstage(&mut self, id: EntityId) {
        if let Some(p) = self.players.get_mut(&id) {
            p.staged = None;
        }
    }

    /// A body put exactly there, standing, facing `yaw` with a level view, and marked as
    /// put (docs/SCENES.md 4.4). The caller has found the place free.
    pub fn put_at(&mut self, id: EntityId, origin: Vec3, yaw: f32) {
        if let Some(p) = self.players.get_mut(&id) {
            p.mover.mv.origin = origin;
            p.mover.mv.velocity = Vec3::ZERO;
            if p.mover.crouched {
                p.mover.mv.hull = Hull::Player;
                p.mover.crouched = false;
            }
            p.mover.dash = None;
            p.mover.yaw = yaw;
            p.mover.pitch = 0.0;
            p.placed = !p.placed;
        }
    }

    /// A held body turned where it stands.
    pub fn turn(&mut self, id: EntityId, yaw: f32) {
        if let Some(p) = self.players.get_mut(&id)
            && p.staged.is_some()
        {
            p.mover.yaw = yaw;
            p.mover.pitch = 0.0;
        }
    }

    /// Mark a player as a ghost (or back); a ghost's frames are consumed but never run.
    pub fn set_ghost(&mut self, id: EntityId, ghost: bool) {
        if let Some(p) = self.players.get_mut(&id) {
            p.ghost = ghost;
            if ghost {
                p.mover.reset_actions();
            }
        }
    }

    pub fn remove_player(&mut self, id: EntityId) -> Option<Player> {
        // What it threw goes with it, as its swings do: a bolt or an area whose owner is gone
        // is asked of nobody's peace (a leaver's rain fell on a body at peace) and kept on
        // hurting after its owner left (review RV11, finding 2). Each is told gone, as one
        // that lands or runs out is, so what keeps books of them lets it go (review RV12,
        // finding 7: the zone's practice kept a leaver's entries).
        self.swings.retain(|s| s.attacker != id);
        let events = &mut self.events;
        self.projectiles.retain(|p| {
            let keep = p.owner != id;
            if !keep {
                events.push(ZoneEvent::ProjectileRemoved(p.id));
            }
            keep
        });
        self.areas.retain(|a| {
            let keep = a.owner != id;
            if !keep {
                events.push(ZoneEvent::AreaRemoved(a.id));
            }
            keep
        });
        self.players.remove(&id)
    }

    /// Content changed under a running zone (GM.md 3): every body's kit is compiled
    /// against the new pack, in place. Builds, health, cooldowns and a script under way
    /// are kept; a script reads the new numbers from its next step on.
    pub fn retune(&mut self, pack: ContentPack) {
        self.content = pack;
        for p in self.players.values_mut() {
            p.sheet.kit = Kit::from_build(&p.sheet.build, &p.worn, &self.content);
        }
    }

    /// Validate a new build and apply it at the player's next respawn (MATRIX.md 9).
    pub fn request_respec(&mut self, id: EntityId, build: Build) -> Result<(), BuildError> {
        build.validate(&self.content)?;
        if let Some(p) = self.players.get_mut(&id) {
            p.pending_build = Some(build);
        }
        Ok(())
    }

    /// A game master's respec (GM.md 2): the build now, where the body stands, with full
    /// pools and nothing running. Told as a `Respawned` so the client's prediction and
    /// everyone's picture of the body switch as they do at a respawn.
    pub fn respec_now(&mut self, id: EntityId, build: Build) -> Result<(), BuildError> {
        build.validate(&self.content)?;
        let Some(p) = self.players.get(&id) else {
            return Ok(());
        };
        let (origin, yaw) = (p.mover.mv.origin, p.mover.yaw);
        self.request_respec(id, build)?;
        self.revive(id, origin, yaw, true);
        self.events.push(ZoneEvent::Respawned(id));
        Ok(())
    }

    /// A living body's own build from now on, where it stands (MATRIX.md 25): the sheet is
    /// compiled again with what it wears, and the body is rearmed for the new kit as at a
    /// change of gear (`Mover::rearm`): nothing running, no statuses, and a cooldown goes
    /// with its ability to wherever that now sits; one that leaves the kit while cooling
    /// is set aside until it comes back, and what is new is ready. The place, the item
    /// bar and the guns stand (by hand, with no more rounds than the hand had: a change is
    /// no reload), and the health, the stamina and the focus within the new maxima: no
    /// heal and no rest. Told as a `Respawned`, so that the client's prediction and
    /// everybody's picture switch. A dead body takes a build at its respawn
    /// (`request_respec`); nothing is done to one here. `Ok(false)`: nothing was done (it
    /// is the build the body has, or the body is down or not there).
    pub fn set_build(&mut self, id: EntityId, build: Build) -> Result<bool, BuildError> {
        build.validate(&self.content)?;
        let content = &self.content;
        let Some(p) = self.players.get_mut(&id).filter(|p| p.alive) else {
            return Ok(false);
        };
        // This is the newer word: a build that waited for the respawn waits no more.
        p.pending_build = None;
        if p.sheet.build == build {
            return Ok(false);
        }
        let sheet = Sheet::wearing(build, p.worn.clone(), content, p.team());
        let was = std::mem::replace(&mut p.sheet, sheet);
        let guns = p.mover.guns;
        p.mover.rearm(&was.kit, &p.sheet, p.last_input_tick);
        for (g, had) in p.mover.guns.iter_mut().zip(guns) {
            g.magazine = had.magazine.min(g.magazine);
            g.reserve = had.reserve;
        }
        p.health = p.health.min(p.sheet.derived.health);
        p.mover.stamina = p.mover.stamina.min(p.sheet.derived.stamina);
        p.mover.focus = p.mover.focus.min(p.sheet.derived.focus);
        self.swings.retain(|s| s.attacker != id);
        self.events.push(ZoneEvent::Respawned(id));
        Ok(true)
    }

    /// A game master's healing (GM.md 2): full health, stamina and focus, every cooldown
    /// ready, every status gone; where the body stands. Nothing for a dead body: that is
    /// what a respawn is for.
    pub fn make_whole(&mut self, id: EntityId) {
        let Some(p) = self.players.get_mut(&id) else {
            return;
        };
        if !p.alive {
            return;
        }
        p.health = p.sheet.derived.health;
        p.mover.stamina = p.sheet.derived.stamina;
        p.mover.focus = p.sheet.derived.focus;
        p.mover.cooldowns = [p.last_input_tick; crate::sim::MAX_ABILITIES];
        p.mover.statuses = Default::default();
        p.stagger = 0.0;
    }

    /// Queue a frame for execution (PROTOCOL.md 4). `view_tick` 0 means "no rewind". Frames
    /// already executed or already queued are ignored; a late datagram's frames still slot in
    /// ahead of newer ones (UDP reorders), so the redundancy is never wasted.
    pub fn queue_input(&mut self, id: EntityId, input_tick: u32, input: Input, view_tick: Tick) {
        let now = self.tick;
        let Some(p) = self.players.get_mut(&id) else {
            return;
        };
        if p.newest_input.is_none_or(|n| tick_delta(input_tick, n) > 0) {
            p.newest_input = Some(input_tick);
        }
        if (p.executed_frames > 0 || !p.queue.is_empty())
            && tick_delta(input_tick, p.last_input_tick) <= 0
        {
            return;
        }
        let max_rewind = p.max_rewind.min(MAX_REWIND_TICKS);
        let clamped_view = if view_tick == 0 {
            now
        } else {
            let lag = tick_delta(now, view_tick);
            if lag < 0 {
                now
            } else {
                now.wrapping_sub((lag as Tick).min(max_rewind))
            }
        };
        let pos = p
            .queue
            .partition_point(|(t, _, _, _)| tick_delta(*t, input_tick) < 0);
        if p.queue
            .get(pos)
            .is_some_and(|(t, _, _, _)| *t == input_tick)
        {
            return;
        }
        let claimed_view = if view_tick == 0 {
            now
        } else {
            let lag = tick_delta(now, view_tick).clamp(0, MAX_CLAIMED_VIEW_LAG as i32);
            now.wrapping_sub(lag as Tick)
        };
        p.queue
            .insert(pos, (input_tick, input, clamped_view, claimed_view));
        p.view_tick = clamped_view;
        while p.queue.len() > MAX_QUEUED_FRAMES {
            p.queue.pop_front();
            p.dropped_frames += 1;
        }
    }

    /// Tell the zone a client's one-way latency so `view_tick` clamps honestly.
    pub fn set_half_rtt_ticks(&mut self, id: EntityId, half_rtt_ticks: Tick) {
        if let Some(p) = self.players.get_mut(&id) {
            p.max_rewind = (half_rtt_ticks + REWIND_ALLOWANCE_TICKS).min(MAX_REWIND_TICKS);
            p.half_rtt_ticks = half_rtt_ticks;
        }
    }

    /// One server tick in the order of VOCABULARY.md 7 (steps 1–7; snapshots are the caller's).
    pub fn step(&mut self, world: &dyn CollisionWorld) {
        self.tick = self.tick.wrapping_add(1);
        let now = self.tick;
        let dt = self.rate.dt();
        let ids: Vec<EntityId> = self.players.keys().copied().collect();

        // 1 + 2: inputs and movement, players blocking each other. One shared box list per
        // tick; each mover ignores its own entry.
        let mut fires: Vec<(EntityId, u8, u8, u32, Tick, Shot)> = Vec::new();
        let mut area_spawns: Vec<(EntityId, u8, u8, u32)> = Vec::new();
        // (A body not yet in is passed through: `Player::waiting`.)
        let mut solids: Vec<(EntityId, Aabb)> = self
            .players
            .values()
            .filter(|o| o.alive && !o.waiting())
            .map(|o| (o.id, o.aabb()))
            .collect();
        // Who walks through whom: a commander and each of its companions, both ways.
        let mut squads: BTreeMap<EntityId, Vec<EntityId>> = BTreeMap::new();
        for o in self.players.values().filter(|o| o.commander != 0) {
            squads.entry(o.commander).or_default().push(o.id);
            squads.entry(o.id).or_default().push(o.commander);
        }
        // With a crowd, a grid over the boxes: each sweep looks at its neighbours only.
        let mut grid = (solids.len() >= GRID_FROM && solids.len() <= u16::MAX as usize)
            .then(|| BodyGrid::build(&solids));
        // What every mover sees of the others this tick (MODES.md 4.2, 5.3): where the
        // tick began; a swing's own rewind is the zone's.
        let nearby: Vec<Nearby> = self
            .players
            .values()
            .filter(|o| o.alive)
            .map(|o| Nearby {
                id: o.id,
                centre: o.capsule().center(),
                bounds: o.aabb(),
                velocity: o.mover.mv.velocity,
                team: o.team(),
                party: o.party,
                unhurt: o.unhurt,
            })
            .collect();
        // The parties with a person in the zone who does not rest (SKILLS.md 2.1), where
        // the tick began: a rest deepens only when all of them do. A companion is not
        // asked; whoever is down or on its way out of the zone is not either.
        let awake: BTreeSet<u32> = self
            .players
            .values()
            .filter(|o| o.alive && !o.ghost && o.commander == 0)
            .filter(|o| !o.mover.resting(o.last_input_tick, dt))
            .map(|o| o.party)
            .collect();
        // And for peace (docs/WORLD.md 16): two players' own bodies (no companion's: review
        // RV12, finding 4), either at peace ([`Zone::passes_through`]).
        let people: Vec<(EntityId, bool)> = self
            .players
            .values()
            .filter(|o| o.alive && o.party != 0 && o.commander == 0)
            .map(|o| (o.id, Self::peaceful_of(&self.players, o)))
            .collect();
        let any_peace = people.iter().any(|&(_, at_peace)| at_peace);
        let mut through: Vec<EntityId> = Vec::new();
        for &id in &ids {
            let squad = squads.get(&id).map_or(&[][..], Vec::as_slice);
            let me = people.binary_search_by_key(&id, |&(o, _)| o).ok();
            let passes = match me.filter(|_| any_peace) {
                Some(i) => {
                    let mine = people[i].1;
                    through.clear();
                    through.extend_from_slice(squad);
                    through.extend(
                        people
                            .iter()
                            .filter(|&&(o, theirs)| o != id && (mine || theirs))
                            .map(|&(o, _)| o),
                    );
                    &through[..]
                }
                None => squad,
            };
            let p = self.players.get_mut(&id).expect("id from keys");
            // (A creature has no party, 0, and no rest to share.)
            let together = p.party != 0 && !awake.contains(&p.party);
            p.credits = (p.credits + 1.0).min(CREDIT_BURST);
            // The stacks before the frames (MODES.md 11): what the frames took off them
            // is told below.
            let stacks_before = (
                p.mover.guns[0].reserve,
                p.mover.guns[1].reserve,
                p.mover.use_until,
            );
            p.stagger = (p.stagger - STAGGER_DECAY_PER_S * dt).max(0.0);
            let depth = p.queue.len();
            let mut allowed: u32 = if depth >= DRAIN_DEPTH {
                2
            } else if depth > RESERVE_FRAMES {
                1
            } else {
                0
            };
            let mut executed = 0;
            let mut actions: Vec<(u32, Tick, Action)> = Vec::new();
            let mut sink = Vec::new();
            let mut carried: Vec<u8> = Vec::new();
            if p.driver == Driver::Mind {
                // A mind's body runs exactly one frame per tick, in its own frame clock, and
                // its swings are not rewound: it has no latency to compensate.
                allowed = 0;
                // (A body a scene holds has its clock go on with a frame that is not run,
                // as a client's does: its cooldowns and boons run out through the scene.)
                let held = p.staged.is_some();
                let frame = match held {
                    true => Some(Input::default()),
                    false => p.next.take(),
                };
                if let Some(input) = frame {
                    let t = p.last_input_tick.wrapping_add(1);
                    p.last_input_tick = t;
                    p.executed_frames += 1;
                    p.view_tick = now;
                    p.view_claimed = now;
                    executed = 1;
                    if p.alive && !held {
                        let sheet = &p.sheet;
                        let gated = gated(world, &p.gates);
                        let composite = EntityWorld {
                            world: &gated,
                            solids: &solids,
                            ignore: id,
                            passes,
                            own: Some(p.mover.aabb()),
                            grid: grid.as_ref(),
                            wards: &p.wards,
                        };
                        let company = Company {
                            bodies: &nearby,
                            team: p.team(),
                            party: p.party,
                            camera_frames: false,
                        };
                        p.target = input.target;
                        step_mover(
                            &composite,
                            sheet,
                            &mut p.mover,
                            &input,
                            t,
                            dt,
                            company,
                            &mut sink,
                        );
                        p.rest(t, now, dt, together);
                        actions.extend(sink.drain(..).map(|a| (t, now, a)));
                        carried.extend(p.mover.carried.take());
                    }
                }
            }
            // A client's body lives the numbers of its clock in order and skips none
            // (PROTOCOL.md 4, 2026-12-28): the client's own frame for a number that came
            // in time, the zone's idle one for a number the client is past or was silent
            // through. Every number costs a credit, so the body's time is the zone's.
            let ledger = p.driver == Driver::Client;
            let silent = ledger && p.executed_frames > 0 && p.owed >= SILENCE_TICKS;
            if silent {
                allowed = allowed.max(1);
            }
            let mut own_ran = false;
            while ledger && executed < MAX_FRAMES_PER_TICK && p.credits >= 1.0 {
                let next = p.last_input_tick.wrapping_add(1);
                let begun = p.executed_frames > 0;
                let own = match p.queue.front().map(|f| f.0) {
                    Some(t) if !begun || t == next => {
                        if allowed == 0 {
                            break;
                        }
                        allowed -= 1;
                        p.queue.pop_front()
                    }
                    // The client is past this number: lost on the way, or never made.
                    Some(_) => None,
                    // Nothing of the client's at all: a silent body's tick, one a tick.
                    None if silent && executed == 0 => None,
                    None => break,
                };
                p.credits -= 1.0;
                executed += 1;
                let (t, input, view) = match own {
                    Some((t, input, view, claimed)) => {
                        p.view_claimed = claimed;
                        p.executed_frames += 1;
                        own_ran = true;
                        (t, input, view)
                    }
                    None => {
                        p.idle_frames += 1;
                        (next, p.mover.idle_input(), now)
                    }
                };
                p.last_input_tick = t;
                if p.staged.is_some() {
                    // Held by a scene: the frame is consumed, and its yaw is not taken
                    // (a ghost's is: the zone turned this body).
                    p.mover.buttons_prev = input.buttons;
                } else if p.alive && !p.ghost {
                    let sheet = &p.sheet;
                    let gated = gated(world, &p.gates);
                    let composite = EntityWorld {
                        world: &gated,
                        solids: &solids,
                        ignore: id,
                        passes,
                        own: Some(p.mover.aabb()),
                        grid: grid.as_ref(),
                        wards: &p.wards,
                    };
                    let company = Company {
                        bodies: &nearby,
                        team: p.team(),
                        party: p.party,
                        camera_frames: true,
                    };
                    if own.is_some() {
                        p.target = input.target;
                    }
                    step_mover(
                        &composite,
                        sheet,
                        &mut p.mover,
                        &input,
                        t,
                        dt,
                        company,
                        &mut sink,
                    );
                    p.rest(t, now, dt, together);
                    actions.extend(sink.drain(..).map(|a| (t, view, a)));
                    carried.extend(p.mover.carried.take());
                } else {
                    p.mover.yaw = input.yaw;
                    p.mover.pitch = input.pitch;
                    p.mover.buttons_prev = input.buttons;
                }
            }
            if ledger && p.executed_frames > 0 {
                p.settle(executed, own_ran);
            }
            // The stacks after (MODES.md 11.2, 11.3): a reload's rounds, a kit used, and
            // a kit use begun at full health refused before it heals nothing.
            for hand in 0..2u8 {
                let before = if hand == 0 {
                    stacks_before.0
                } else {
                    stacks_before.1
                };
                let now_reserve = p.mover.guns[hand as usize].reserve;
                if now_reserve < before {
                    self.events.push(ZoneEvent::RoundsLoaded {
                        id,
                        hand,
                        rounds: before - now_reserve,
                    });
                }
            }
            // The scripts carried through in the frames.
            for i in carried {
                let ability = p.sheet.kit.abilities.get(i as usize).map_or(0, |a| a.id.0);
                self.events.push(ZoneEvent::Carried { actor: id, ability });
            }
            // An item's use that ended in the frames (MODES.md 11.3): what its stack does,
            // a heal for now, and the word to the server (which tells the hub).
            if let Some(cell) = p.mover.used.take()
                && p.alive
            {
                let before = p.health;
                let heals = p.bar_heals.get(cell as usize).copied().unwrap_or(0);
                p.health = (p.health + heals.max(0)).min(p.max_health());
                let healed = p.health - before;
                self.events.push(ZoneEvent::ItemUsed { id, cell });
                if healed > 0 {
                    self.events.push(ZoneEvent::Healed {
                        target: id,
                        source: id,
                        amount: healed,
                    });
                }
            }
            // A heal's use begun this step at full health is cleared (MODES.md 11.3): a
            // new one, whether or not the frames ended an earlier one first (a press as
            // one ends began the next at full health and spent a kit for nothing).
            if p.mover.use_until.is_some()
                && p.mover.use_until != stacks_before.2
                && p.bar_heals
                    .get(p.mover.use_cell as usize)
                    .copied()
                    .unwrap_or(0)
                    > 0
                && p.health >= p.max_health()
            {
                p.mover.use_until = None;
            }
            // (Starved: a tick in which none of the client's own frames ran, the zone's
            // idle ones or not.)
            if !own_ran && p.driver == Driver::Client {
                p.starved_ticks += 1;
            }
            if p.alive
                && let Ok(i) = solids.binary_search_by_key(&id, |(e, _)| *e)
            {
                let (old, new) = (solids[i].1, p.aabb());
                solids[i].1 = new;
                if let Some(g) = grid.as_mut() {
                    g.moved(i as u16, &old, &new);
                }
            }
            let stats = p.attacker_stats();
            for (t, view_tick, a) in actions {
                match a {
                    // Script times are in the frame's tick space; re-anchor them to server ticks.
                    Action::Swing {
                        ability,
                        step,
                        active_from,
                        active_until,
                    } => {
                        let ab = &p.sheet.kit.abilities[ability as usize];
                        let Verb::MeleeArc(arc) = &ab.steps[step as usize].verb else {
                            continue;
                        };
                        let on_hit = hit_statuses(&ab.steps[step as usize + 1..]);
                        self.swings.push(Swing {
                            attacker: id,
                            ability,
                            source: ab.id.0,
                            arc: arc.clone(),
                            stats,
                            active_from: now
                                .wrapping_add(tick_delta(active_from, t).max(0) as Tick),
                            active_until: now
                                .wrapping_add(tick_delta(active_until, t).max(0) as Tick),
                            view_tick,
                            hit: Vec::new(),
                            on_hit,
                            riposte: false,
                            heavy: ab.heavy,
                        });
                    }
                    Action::Fire {
                        ability,
                        step,
                        turn,
                        cone_deg,
                        headshot,
                        target,
                        ..
                    } => {
                        fires.push((
                            id,
                            ability,
                            step,
                            t,
                            view_tick,
                            Shot {
                                turn,
                                cone_deg,
                                headshot,
                                target,
                            },
                        ));
                    }
                    Action::Area {
                        ability,
                        step,
                        target,
                    } => area_spawns.push((id, ability, step, target)),
                    Action::ParryOpened => {}
                }
            }
        }
        self.history.record(
            now,
            self.players
                .values()
                .filter(|p| p.alive)
                .map(|p| (p.id, p.mover.mv.origin, p.mover.crouched))
                .collect(),
        );

        // 3: melee resolution with lag compensation, then projectile and area spawns.
        self.resolve_swings(world);
        for (owner, ability, step, input_tick, view_tick, shot) in fires {
            self.fire(world, owner, ability, step, input_tick, view_tick, shot);
        }
        for (owner, ability, step, target) in area_spawns {
            self.spawn_area_from_step(world, owner, ability, step, target);
        }

        // 4: projectiles.
        self.step_projectiles(world);

        // 5: areas pulse.
        self.pulse_areas(world);

        // 6: statuses tick (damage and healing over time).
        if now.is_multiple_of(self.dot_interval()) {
            self.pulse_dots();
        }

        // 7: respawns (a held body waits for whoever holds it).
        for &id in &ids {
            let due = self
                .players
                .get(&id)
                .is_some_and(|p| !p.alive && !p.hold && tick_delta(now, p.respawn_at) >= 0);
            if due {
                self.respawn(world, id);
            }
        }
        for p in self.players.values_mut() {
            p.anim = compute_anim(p);
            p.acting = compute_acting(p);
        }
    }

    fn resolve_swings(&mut self, world: &dyn CollisionWorld) {
        let now = self.tick;
        // Everything a landed hit needs, captured before any damage is applied: applying
        // damage can remove swings (a death) or add them (a riposte), so indices do not hold.
        struct Landed {
            target: EntityId,
            attacker: EntityId,
            source: u16,
            packet: DamagePacket,
            stats: AttackerStats,
            parryable: bool,
            heavy: bool,
            on_hit: Vec<ApplyStatus>,
            dir: Vec3,
            point: Vec3,
        }
        let mut hits: Vec<Landed> = Vec::new();
        for s in self.swings.iter_mut() {
            if tick_delta(now, s.active_from) < 0 || tick_delta(now, s.active_until) >= 0 {
                continue;
            }
            let Some(attacker) = self.players.get(&s.attacker) else {
                continue;
            };
            if !attacker.alive {
                continue;
            }
            // A stagger or shock cleared the script: the swing never lands.
            if !s.riposte
                && !attacker
                    .mover
                    .script
                    .is_some_and(|sc| sc.ability == s.ability)
            {
                continue;
            }
            let eye = attacker.mover.eye();
            let yaw = attacker.mover.yaw;
            for target in self.players.values() {
                if target.id == s.attacker || !target.alive || s.hit.contains(&target.id) {
                    continue;
                }
                // (A sparring partner's blow touches only its pupil.)
                let spars = attacker.sparring.as_ref();
                if spars.is_some_and(|m| !m.pupil.contains(&target.id)) {
                    continue;
                }
                if Self::passed_over(&self.players, Some(attacker), target) {
                    continue;
                }
                if s.hit.len() >= s.arc.max_targets as usize {
                    break;
                }
                // (Its blow is one to step out of: it lands on who stands in it now, and not
                // where he stood as it began.)
                let view_tick = if spars.is_some() { now } else { s.view_tick };
                let (origin, crouched) = self
                    .history
                    .body_at(view_tick, target.id)
                    .unwrap_or((target.mover.mv.origin, target.mover.crouched));
                let cap = target.capsule_then(origin, crouched);
                let Some(point) = melee_hit_point(eye, yaw, &s.arc, &cap) else {
                    continue;
                };
                if world.trace(Hull::Point, eye, point).fraction < 1.0 {
                    continue;
                }
                let dir = (origin - attacker.mover.mv.origin)
                    .truncate()
                    .normalize_or_zero()
                    .extend(0.0);
                let scale = s.arc.cleave_falloff.powi(s.hit.len() as i32);
                s.hit.push(target.id);
                let mut packet = s.arc.damage;
                packet.amount = ((packet.amount as f32) * scale).round() as u16;
                hits.push(Landed {
                    target: target.id,
                    attacker: s.attacker,
                    source: s.source,
                    packet,
                    stats: s.stats,
                    parryable: s.arc.parryable,
                    heavy: s.heavy,
                    on_hit: s.on_hit.clone(),
                    dir,
                    point,
                });
            }
        }
        for h in hits {
            let landed = self.apply_damage(
                h.target,
                h.attacker,
                &h.packet,
                h.stats,
                h.dir,
                HitKind::Melee,
                Some(h.parryable),
                h.heavy,
                Some(h.point),
                h.source,
            );
            if landed {
                for st in &h.on_hit {
                    self.apply_status(h.target, h.attacker, st);
                }
            }
        }
        self.tell_misses();
        // Keep finished swings around briefly so late diagnostics can see them.
        self.swings.retain(|s| {
            tick_delta(now, s.active_until) < 8 && self.players.contains_key(&s.attacker)
        });
    }

    /// `Missed`: the sparring partners' swings that end this tick and touched nobody.
    fn tell_misses(&mut self) {
        let over = |s: &&Swing| {
            tick_delta(self.tick, s.active_until) == 0 && !s.riposte && s.hit.is_empty()
        };
        let landed = |s: &&Swing| {
            self.players.get(&s.attacker).is_some_and(|a| {
                let runs = a.mover.script.is_some_and(|sc| sc.ability == s.ability);
                a.alive && a.sparring.is_some() && runs
            })
        };
        let missed = self.swings.iter().filter(over).filter(landed);
        let missed: Vec<EntityId> = missed.map(|s| s.attacker).collect();
        let told = missed
            .iter()
            .map(|&attacker| ZoneEvent::Missed { attacker });
        self.events.extend(told);
    }

    #[allow(clippy::too_many_arguments)]
    fn fire(
        &mut self,
        world: &dyn CollisionWorld,
        owner: EntityId,
        ability: u8,
        step: u8,
        input_tick: u32,
        view_tick: Tick,
        shot: Shot,
    ) {
        let Some(p) = self.players.get(&owner) else {
            return;
        };
        if !p.alive {
            return;
        }
        let ab = &p.sheet.kit.abilities[ability as usize];
        let source = ab.id.0;
        let Verb::Projectile(def) = &ab.steps[step as usize].verb else {
            return;
        };
        let def = def.clone();
        let stats = p.attacker_stats();
        let eye = p.mover.eye();
        let origin = resolve_origin(p, def.spawn, None);
        // Never spawn inside a wall: fall back to the eye when the muzzle is blocked.
        let origin = if world.trace(Hull::Point, eye, origin).fraction < 1.0 {
            eye
        } else {
            origin
        };
        let lag = tick_delta(self.tick, view_tick).clamp(0, p.max_rewind as i32) as Tick;
        // (A gift goes to one of the caster's side; with none to go to it is the caster's.)
        let gift = def.a_gift();
        let to = match gift {
            true => self.gift_for(world, p, shot.target, ab.range),
            false => None,
        };
        if gift && to.is_none() {
            let by = (owner, ability, source);
            self.run_triggered(&def.on_hit, by, stats, origin, Some(owner));
            return;
        }
        // Where the bolt goes: at a target, led as a mind leads (MODES.md 5.3), when the
        // target is in sight (the range was the client's to judge); else along the look, turned
        // by the spray so far (3.3): from the eye in the First Person style (`Kit::from_build`),
        // whose sight is what is hit, and from the weapon beside it toward the point the eye's
        // ray meets in the others, so it lands there and not a hand's width to its side (the
        // director 2026-10-07, 10.2). The lead is taken
        // from where the target was at the tick the attacker saw, as the forward step
        // below spawns the bolt there: led from where the target stands now, the bolt
        // got to the point `lag` ticks before the target did and missed every walker
        // (the director 2026-10-08, 10.3).
        let led = self.lead_at(
            world,
            p,
            shot.target,
            origin,
            def.speed,
            def.gravity_scale,
            self.tick.wrapping_sub(lag),
        );
        let dir = match led {
            Some(d) => d,
            None => {
                let (ky, kp) = shot.turn;
                let look =
                    crate::sim::view_dir(p.mover.yaw + ky, (p.mover.pitch - kp).clamp(-89.0, 89.0));
                if origin == eye {
                    look
                } else {
                    let point = self.eye_ray_point(world, p, eye, look, CONVERGE_RANGE);
                    (point - origin).normalize_or_zero()
                }
            }
        };
        let dir = if dir.length_squared() < 0.5 {
            p.mover.view_dir()
        } else {
            dir
        };
        // Whom a homing bolt follows (MODES.md 17): the target the shot names, when it is an
        // enemy in sight; else the enemy the sight was on as it was let go.
        let follows = (p.homing && p.sheet.kit.primary == Some(ability))
            .then(|| {
                let named = self.target_seen(world, p, shot.target);
                named
                    .filter(|t| Self::foes(p, t))
                    .map(|t| t.id)
                    .or_else(|| self.under_the_sight(world, p, eye))
            })
            .flatten()
            .or(to);
        let owner_vel = p.mover.mv.velocity;
        let view_lag =
            tick_delta(self.tick, p.view_claimed).clamp(0, MAX_CLAIMED_VIEW_LAG as i32) as Tick;
        let spread_deg = def.spread_deg + shot.cone_deg;
        for _ in 0..def.count.max(1) {
            let shot_dir = if spread_deg > 0.0 {
                let a = self.rng.range_f32(0.0, core::f32::consts::TAU);
                let r = self.rng.next_f32().sqrt() * spread_deg.to_radians();
                let side = dir.cross(Vec3::Z).normalize_or_zero();
                let side = if side.length_squared() < 0.5 {
                    Vec3::X
                } else {
                    side
                };
                let up2 = side.cross(dir).normalize_or_zero();
                (dir + (side * a.cos() + up2 * a.sin()) * r.tan()).normalize()
            } else {
                dir
            };
            let id = self.alloc_id();
            let mut proj = Projectile {
                id,
                owner,
                ability,
                source,
                input_tick,
                stats,
                pos: origin,
                vel: shot_dir * def.speed + owner_vel * def.inherit_velocity,
                spawned: self.tick,
                // The forward step below consumes `lag` ticks of the lifetime up front.
                dies: self
                    .tick
                    .wrapping_add(def.lifetime.saturating_sub(lag).max(1)),
                pierce_left: def.pierce,
                bounces_left: def.bounce.count,
                hit: Vec::new(),
                headshot: shot.headshot,
                sight: matches!(def.spawn, Origin::SelfEyes).then_some(origin),
                homing: follows,
                def: def.clone(),
            };
            self.events.push(ZoneEvent::ProjectileSpawned {
                id,
                owner,
                input_tick,
                lag,
                view_lag,
                speed: def.speed,
                gravity: def.gravity_scale,
                lifetime: def.lifetime,
                origin,
            });
            // Forward step (PROTOCOL.md 7.4): the projectile exists at the time the attacker saw,
            // and each caught-up tick is swept against where the targets *were* at that tick, so
            // faking latency buys nothing but stale targets.
            let mut alive = true;
            for i in 0..lag {
                let at = self.tick.wrapping_sub(lag - i);
                if !self.step_projectile(world, &mut proj, Some(at)) {
                    alive = false;
                    break;
                }
            }
            if alive {
                self.projectiles.push(proj);
            } else {
                self.events.push(ZoneEvent::ProjectileRemoved(id));
            }
        }
    }

    fn step_projectiles(&mut self, world: &dyn CollisionWorld) {
        let mut projectiles = std::mem::take(&mut self.projectiles);
        let mut keep = Vec::with_capacity(projectiles.len());
        for mut proj in projectiles.drain(..) {
            if self.step_projectile(world, &mut proj, None) {
                keep.push(proj);
            } else {
                self.events.push(ZoneEvent::ProjectileRemoved(proj.id));
            }
        }
        // Projectiles spawned by expiries during the loop (none in v1) would go here.
        self.projectiles = keep;
    }

    /// One tick of one projectile. Returns `false` when it is gone. With `rewind_to`, target
    /// capsules come from the position history at that tick (forward steps at spawn).
    fn step_projectile(
        &mut self,
        world: &dyn CollisionWorld,
        proj: &mut Projectile,
        rewind_to: Option<Tick>,
    ) -> bool {
        let now = self.tick;
        if tick_delta(now, proj.dies) >= 0 {
            let at = proj.pos;
            let def = proj.def.clone();
            let by = (proj.owner, proj.ability, proj.source);
            self.run_triggered(&def.on_expire, by, proj.stats, at, None);
            return false;
        }
        if proj.def.a_gift() {
            return self.step_gift(proj, rewind_to);
        }
        let dt = self.rate.dt();
        // A homing bolt (MODES.md 17) turns toward whom it follows, where that one was at
        // the tick it is stepped for, and does not fall; with nobody left to follow it is a
        // bolt like any other.
        let followed = proj
            .homing
            .and_then(|id| self.players.get(&id))
            .filter(|t| t.alive)
            .map(|t| {
                match rewind_to.and_then(|at| self.history.body_at(at, t.id)) {
                    Some((origin, crouched)) => t.capsule_then(origin, crouched),
                    None => t.capsule(),
                }
                .center()
            });
        match followed {
            Some(centre) => proj.vel = crate::sim::home(proj.vel, centre - proj.pos, dt),
            None => {
                proj.homing = None;
                proj.vel.z -= MoveVars::QUAKE.gravity * proj.def.gravity_scale * dt;
            }
        }
        if proj.def.drag > 0.0 {
            proj.vel *= (1.0 - proj.def.drag * dt).max(0.0);
        }
        let start = proj.pos;
        let end = start + proj.vel * dt;
        let world_hit = world.trace(Hull::Point, start, end);
        let mut best: Option<(f32, EntityId)> = None;
        let grace = tick_delta(now, proj.spawned) < PROJECTILE_OWNER_GRACE as i32;
        // (A bolt that only helps, Mend's, is not passed over: review RV11.)
        let owner = self
            .players
            .get(&proj.owner)
            .filter(|_| bolt_harms(&proj.def));
        for target in self.players.values() {
            if !target.alive || proj.hit.contains(&target.id) {
                continue;
            }
            if Self::passed_over(&self.players, owner, target) {
                continue;
            }
            if target.id == proj.owner && grace {
                continue;
            }
            let cap = match rewind_to.and_then(|at| self.history.body_at(at, target.id)) {
                Some((origin, crouched)) => target.capsule_then(origin, crouched),
                None => target.capsule(),
            };
            let radius = match proj.sight {
                Some(eye) => sight_radius(proj.def.radius, eye, &cap),
                None => proj.def.radius,
            };
            if let Some(t) = sweep_sphere_capsule(start, end, radius, &cap)
                && t <= world_hit.fraction
                && best.is_none_or(|(bt, _)| t < bt)
            {
                best = Some((t, target.id));
            }
        }
        match best {
            Some((t, target)) => {
                proj.pos = start + (end - start) * t;
                proj.hit.push(target);
                let dir = proj.vel.normalize_or_zero();
                let owner = proj.owner;
                let stats = proj.stats;
                let def = proj.def.clone();
                // The head band (MODES.md 3.5): a bolt that enters the hull within the top
                // of it is multiplied before armour.
                let mut packet = def.damage;
                if proj.headshot > 1.0
                    && let Some(tp) = self.players.get(&target)
                {
                    let cap = match rewind_to.and_then(|at| self.history.body_at(at, target)) {
                        Some((origin, crouched)) => tp.capsule_then(origin, crouched),
                        None => tp.capsule(),
                    };
                    let top = cap.b.z.max(cap.a.z) + cap.radius;
                    if proj.pos.z >= top - HEAD_BAND {
                        packet.amount = ((packet.amount as f32) * proj.headshot)
                            .round()
                            .min(u16::MAX as f32) as u16;
                    }
                }
                let landed = self.apply_damage(
                    target,
                    owner,
                    &packet,
                    stats,
                    dir,
                    HitKind::Projectile,
                    None,
                    false,
                    Some(proj.pos),
                    proj.source,
                );
                if landed {
                    let by = (owner, proj.ability, proj.source);
                    self.run_triggered(&def.on_hit, by, stats, proj.pos, Some(target));
                }
                if proj.pierce_left == 0 {
                    return false;
                }
                proj.pierce_left -= 1;
                proj.pos = end;
                true
            }
            None => {
                if world_hit.start_solid {
                    return false;
                }
                if world_hit.fraction < 1.0 {
                    if proj.bounces_left > 0 && proj.def.bounce.restitution > 0.0 {
                        proj.bounces_left -= 1;
                        proj.pos = world_hit.end;
                        let n = world_hit.plane_normal;
                        proj.vel =
                            (proj.vel - n * (2.0 * proj.vel.dot(n))) * proj.def.bounce.restitution;
                        return true;
                    }
                    let at = world_hit.end;
                    let def = proj.def.clone();
                    if def.speed >= BULLET_SPEED {
                        self.events.push(ZoneEvent::Impact {
                            at,
                            normal: world_hit.plane_normal,
                        });
                    }
                    let by = (proj.owner, proj.ability, proj.source);
                    self.run_triggered(&def.on_hit, by, proj.stats, at, None);
                    return false;
                }
                proj.pos = end;
                true
            }
        }
    }

    /// `on_hit` / `on_expire` triggers: statuses on the hit entity or the actor, areas at
    /// the impact point.
    fn run_triggered(
        &mut self,
        triggers: &[Trigger],
        (owner, ability, source): (EntityId, u8, u16),
        stats: AttackerStats,
        impact: Vec3,
        hit: Option<EntityId>,
    ) {
        for t in triggers {
            match t {
                Trigger::Status(s) => match s.target {
                    StatusTarget::Actor => self.apply_status(owner, owner, s),
                    StatusTarget::Hit | StatusTarget::Area | StatusTarget::Allies => {
                        if let Some(h) = hit {
                            self.apply_status(h, owner, s);
                        }
                    }
                },
                Trigger::Area(ae) => {
                    let (origin, dir) = match self.players.get(&owner) {
                        Some(p) => (resolve_origin(p, ae.origin, Some(impact)), p.area_dir()),
                        None => (impact, Vec3::X),
                    };
                    // (Of the bolt's own ability: what a client draws and sounds it by.)
                    let by = (owner, source);
                    self.spawn_area(by, ability, ae.clone(), stats, origin, dir);
                }
            }
        }
    }

    fn spawn_area_from_step(
        &mut self,
        world: &dyn CollisionWorld,
        owner: EntityId,
        ability: u8,
        step: u8,
        target: u32,
    ) {
        let Some(p) = self.players.get(&owner) else {
            return;
        };
        if !p.alive {
            return;
        }
        let ab = &p.sheet.kit.abilities[ability as usize];
        let Verb::AreaEffect(ae) = &ab.steps[step as usize].verb else {
            return;
        };
        let ae = ae.clone();
        let stats = p.attacker_stats();
        // An aimed area goes under its target (MODES.md 5.3) when the target is within
        // the ability's range and in sight; else where the actor looks.
        let under = match (ae.origin, self.target_in_range(world, p, target, ab.range)) {
            (Origin::Aim { .. }, Some(t)) => {
                let feet = t.mover.mv.origin + Vec3::new(0.0, 0.0, t.mover.mv.hull.mins().z);
                let down = world.trace(Hull::Point, feet + Vec3::Z * 8.0, feet - Vec3::Z * 1024.0);
                Some(if down.start_solid { feet } else { down.end })
            }
            _ => None,
        };
        let origin = match (ae.origin, under) {
            (_, Some(at)) => at,
            (Origin::Aim { range }, None) => {
                // (An area that also helps, the Briar Patch, is laid under a mate at peace
                // as before; one that only harms passes over whom its owner is at peace with.)
                let helps = ae.effects.iter().any(|s| {
                    s.target != StatusTarget::Actor
                        && (s.status.is_boon() || s.status == Status::Cleanse)
                });
                self.aim_point(world, p, range, ae.harmful() && !helps)
            }
            (Origin::Ahead { distance }, None) => {
                let feet = resolve_origin(p, Origin::SelfFeet, None);
                super::floor_ahead(world, feet, p.mover.yaw, distance)
            }
            (other, None) => resolve_origin(p, other, None),
        };
        let dir = p.area_dir();
        self.spawn_area((owner, ab.id.0), ability, ae, stats, origin, dir);
    }

    /// The body `target` if it is alive, another than `p`, within `range` of `p` and in
    /// `p`'s sight (MODES.md 5.3).
    fn target_in_range(
        &self,
        world: &dyn CollisionWorld,
        p: &Player,
        target: EntityId,
        range: f32,
    ) -> Option<&Player> {
        let t = self.target_seen(world, p, target)?;
        let centre = t.capsule().center();
        ((centre - p.mover.mv.origin).truncate().length() <= range).then_some(t)
    }

    /// The body `target` if it is alive, another than `p` and in `p`'s sight, at any
    /// distance (MODES.md 5.3: range is judged by the client before it presses; a press
    /// let go at the range's edge is still at the target).
    fn target_seen(
        &self,
        world: &dyn CollisionWorld,
        p: &Player,
        target: EntityId,
    ) -> Option<&Player> {
        if target == 0 || target == p.id {
            return None;
        }
        let t = self.players.get(&target)?;
        if !t.alive {
            return None;
        }
        let centre = t.capsule().center();
        (world.trace(Hull::Point, p.mover.eye(), centre).fraction >= 1.0).then_some(t)
    }

    /// The direction from `origin` to where `target` will be when a bolt of `speed` and
    /// `gravity` let go at tick `at` gets there (MODES.md 5.3: the lead a mind takes), or
    /// `None` without a target in sight. The target is taken where the history has it at
    /// `at` (where it stands now when the history does not reach), moving as it does now.
    #[allow(clippy::too_many_arguments)]
    fn lead_at(
        &self,
        world: &dyn CollisionWorld,
        p: &Player,
        target: EntityId,
        origin: Vec3,
        speed: f32,
        gravity: f32,
        at: Tick,
    ) -> Option<Vec3> {
        let t = self.target_seen(world, p, target)?;
        let centre = match self.history.body_at(at, t.id) {
            Some((o, crouched)) => t.capsule_then(o, crouched).center(),
            None => t.capsule().center(),
        };
        let point = crate::sim::aim::lead(origin, centre, t.mover.mv.velocity, speed, gravity);
        Some((point - origin).normalize_or_zero())
    }

    /// Whether `t` is an enemy of `p`'s: on another team, or, in the wild where everybody
    /// is on one, of another party; one that nothing hurts is nobody's.
    fn foes(p: &Player, t: &Player) -> bool {
        !t.unhurt && other_side((p.team(), p.party), (t.team(), t.party))
    }

    /// Whom a gift of `p`'s goes to (`gift::whom`): the one of its side it picked, or, where the
    /// frame carries a look that aims, is aimed at. (The Classic style's frame carries the
    /// camera's: nobody picked there is nobody.)
    fn gift_for(
        &self,
        world: &dyn CollisionWorld,
        p: &Player,
        target: EntityId,
        range: f32,
    ) -> Option<EntityId> {
        let camera = p.sheet.kit.mode == Mode::Rpg && p.driver == Driver::Client;
        let look = (!camera).then(|| p.mover.view_dir());
        let ours = |t: &&Player| {
            t.id != p.id && t.alive && !other_side((p.team(), p.party), (t.team(), t.party))
        };
        let mates = self.players.values().filter(ours);
        let mates = mates.map(|t| super::gift::Mate {
            id: t.id,
            centre: t.capsule().center(),
        });
        super::gift::whom(world, p.mover.eye(), look, range, target, mates)
    }

    /// One tick of a gift on its way: to whom it is for, past everybody and everything else,
    /// and gone with that one.
    fn step_gift(&mut self, proj: &mut Projectile, rewind_to: Option<Tick>) -> bool {
        let to = proj.homing.and_then(|id| self.players.get(&id));
        let Some(t) = to.filter(|t| t.alive) else {
            return false;
        };
        let (id, cap) = match rewind_to.and_then(|at| self.history.body_at(at, t.id)) {
            Some((origin, crouched)) => (t.id, t.capsule_then(origin, crouched)),
            None => (t.id, t.capsule()),
        };
        let dt = self.rate.dt();
        match super::gift::flight(proj.pos, cap.center(), proj.def.speed, dt) {
            Some(vel) => {
                (proj.vel, proj.pos) = (vel, proj.pos + vel * dt);
                true
            }
            None => {
                let def = proj.def.clone();
                let by = (proj.owner, proj.ability, proj.source);
                self.run_triggered(&def.on_hit, by, proj.stats, proj.pos, Some(id));
                false
            }
        }
    }

    /// The living enemy the look from `eye` first meets before the world, within the range
    /// a free-aimed bolt converges in: whom a homing bolt follows when the shot names
    /// nobody (MODES.md 17).
    fn under_the_sight(
        &self,
        world: &dyn CollisionWorld,
        p: &Player,
        eye: Vec3,
    ) -> Option<EntityId> {
        let dir = p.mover.view_dir();
        let range = CONVERGE_RANGE;
        let mut reach = range * world.trace(Hull::Point, eye, eye + dir * range).fraction;
        let mut met = None;
        for o in self.players.values() {
            // (What a bolt of its would pass over, the look passes over too: review RV11.)
            if o.id == p.id || !o.alive || Self::passed_over(&self.players, Some(p), o) {
                continue;
            }
            if let Some(t) = ray_capsule(eye, dir, reach, &o.capsule()) {
                reach = t;
                met = Some(o);
            }
        }
        met.filter(|t| Self::foes(p, t)).map(|t| t.id)
    }

    /// `Origin::Aim` (VOCABULARY.md 4): the first body or world surface along the actor's view
    /// ray within `range`, dropped to the ground; under a body, its feet. Current positions:
    /// what is placed is a spot on the floor, and it does not follow anyone.
    /// The first point the ray from `eye` along `dir` meets within `range`: the world or
    /// another living body; `range` out when it meets nothing (MODES.md 3.3).
    fn eye_ray_point(
        &self,
        world: &dyn CollisionWorld,
        p: &Player,
        eye: Vec3,
        dir: Vec3,
        range: f32,
    ) -> Vec3 {
        let tr = world.trace(Hull::Point, eye, eye + dir * range);
        let mut reach = range * tr.fraction;
        for o in self.players.values() {
            // (What a bolt of its would pass over, the look passes over too: review RV11.)
            if o.id == p.id || !o.alive || Self::passed_over(&self.players, Some(p), o) {
                continue;
            }
            if let Some(t) = ray_capsule(eye, dir, reach, &o.capsule()) {
                reach = t;
            }
        }
        eye + dir * reach
    }

    /// (`passes`: the bodies its owner is at peace with, and those not yet in, are passed
    /// over, as a harmful area passes them over: review RV11.)
    pub fn aim_point(
        &self,
        world: &dyn CollisionWorld,
        p: &Player,
        range: f32,
        passes: bool,
    ) -> Vec3 {
        let eye = p.mover.eye();
        let dir = p.mover.view_dir();
        let tr = world.trace(Hull::Point, eye, eye + dir * range);
        let mut reach = range * tr.fraction;
        let mut body: Option<Vec3> = None;
        for o in self.players.values() {
            let passed = passes && Self::passed_over(&self.players, Some(p), o);
            if o.id == p.id || !o.alive || passed {
                continue;
            }
            if let Some(t) = ray_capsule(eye, dir, reach, &o.capsule()) {
                reach = t;
                body = Some(o.mover.mv.origin + Vec3::new(0.0, 0.0, o.mover.mv.hull.mins().z));
            }
        }
        // From just above the feet, or from a little short of the surface the ray met.
        let from = match body {
            Some(feet) => feet + Vec3::Z * 8.0,
            None => eye + dir * (reach - 4.0).max(0.0),
        };
        let down = world.trace(Hull::Point, from, from - Vec3::Z * 1024.0);
        if down.start_solid { from } else { down.end }
    }

    fn spawn_area(
        &mut self,
        (owner, source): (EntityId, u16),
        ability: u8,
        def: AreaEffect,
        stats: AttackerStats,
        origin: Vec3,
        dir: Vec3,
    ) {
        let id = self.alloc_id();
        let now = self.tick;
        let ends = now.wrapping_add(def.delay).wrapping_add(def.duration);
        self.areas.push(Area {
            id,
            owner,
            ability,
            source,
            next_pulse: now.wrapping_add(def.delay),
            ends,
            pulses: 0,
            def,
            stats,
            origin,
            dir,
        });
        self.events.push(ZoneEvent::AreaSpawned { id, owner });
    }

    fn pulse_areas(&mut self, world: &dyn CollisionWorld) {
        let now = self.tick;
        let echo = self.rate.ms_to_ticks(INSTANT_AREA_ECHO_MS);
        let mut areas = std::mem::take(&mut self.areas);
        let mut keep = Vec::with_capacity(areas.len());
        for mut area in areas.drain(..) {
            let instant = area.def.duration == 0;
            // An instant area pulses once; it then stays, spent, for its echo (PROTOCOL.md
            // 5): spawned, pulsed and gone within one tick it would be in no snapshot, and
            // a shockwave nobody sees cannot be read. `ends` is then when the echo ends.
            if tick_delta(now, area.next_pulse) >= 0 && !(instant && area.pulses > 0) {
                self.pulse_area(world, &area);
                area.pulses += 1;
                area.next_pulse = area.next_pulse.wrapping_add(area.def.interval.max(1));
                if instant {
                    area.ends = now.wrapping_add(echo);
                }
            }
            let done = instant && area.pulses > 0 && tick_delta(now, area.ends) >= 0
                || area.def.duration > 0 && tick_delta(area.next_pulse, area.ends) > 0;
            if done {
                self.events.push(ZoneEvent::AreaRemoved(area.id));
            } else {
                keep.push(area);
            }
        }
        self.areas = keep;
    }

    /// Whether the damage of `area`, and the banes it lays, are for `target` (`Hurts`): the
    /// sides as a status for `Allies` asks them (`apply_status`), turned round. An area whose
    /// caster has left the zone has no other side.
    fn area_hurts(&self, area: &Area, target: EntityId) -> bool {
        match area.def.hurts {
            Hurts::Everyone => true,
            Hurts::Foes => match (self.players.get(&area.owner), self.players.get(&target)) {
                (Some(o), Some(t)) => other_side((o.team(), o.party), (t.team(), t.party)),
                _ => false,
            },
        }
    }

    fn pulse_area(&mut self, world: &dyn CollisionWorld, area: &Area) {
        // Targets: capsules overlapping the shape, nearest first, bounded by max_targets.
        let mut targets: Vec<(f32, EntityId)> = Vec::new();
        let (owner, harmful) = (self.players.get(&area.owner), area.def.harmful());
        let mut passed: Vec<EntityId> = Vec::new();
        for p in self.players.values() {
            if !p.alive || (area.def.exclude_actor && p.id == area.owner) {
                continue;
            }
            // (One passed over takes no place among the targets; what the area gives besides,
            // the Briar Patch's Regen, it is given all the same, below: review RV11.)
            if harmful && Self::passed_over(&self.players, owner, p) {
                if shape_overlap(&area.def.shape, area.origin, area.dir, &p.capsule()).is_some() {
                    passed.push(p.id);
                }
                continue;
            }
            let cap = p.capsule();
            let Some(norm) = shape_overlap(&area.def.shape, area.origin, area.dir, &cap) else {
                continue;
            };
            if area.def.requires_los
                && world.trace(Hull::Point, area.origin, cap.center()).fraction < 1.0
            {
                continue;
            }
            targets.push((norm, p.id));
        }
        targets.sort_by(|a, b| a.0.total_cmp(&b.0));
        if area.def.max_targets > 0 {
            targets.truncate(area.def.max_targets as usize);
        }
        for (norm, id) in targets {
            let hurts = self.area_hurts(area, id);
            let hurt = area.def.damage.filter(|_| hurts);
            if let Some(packet) = hurt {
                let falloff = match area.def.falloff {
                    Falloff::None => 1.0,
                    Falloff::Linear => (1.0 - norm).clamp(0.0, 1.0),
                    Falloff::InverseSquare => (1.0 - norm).clamp(0.0, 1.0).powi(2),
                };
                let mut packet = packet;
                packet.amount = ((packet.amount as f32) * falloff).round() as u16;
                if packet.amount > 0 {
                    let dir = (self.players[&id].mover.mv.origin - area.origin)
                        .truncate()
                        .normalize_or_zero()
                        .extend(0.0);
                    self.apply_damage(
                        id,
                        area.owner,
                        &packet,
                        area.stats,
                        dir,
                        HitKind::Area,
                        None,
                        false,
                        None,
                        area.source,
                    );
                }
            }
            for s in &area.def.effects {
                // (`hurts = "foes"`: its banes are for whom its damage is for.)
                let bane = !s.status.is_boon() && s.status != Status::Cleanse;
                if bane && !hurts && s.target != StatusTarget::Actor {
                    continue;
                }
                match s.target {
                    StatusTarget::Actor => self.apply_status(area.owner, area.owner, s),
                    StatusTarget::Hit | StatusTarget::Area | StatusTarget::Allies => {
                        self.apply_status(id, area.owner, s)
                    }
                }
            }
        }
        for id in passed {
            for s in &area.def.effects {
                let helps = s.status.is_boon() || s.status == Status::Cleanse;
                if helps && s.target != StatusTarget::Actor {
                    self.apply_status(id, area.owner, s);
                }
            }
        }
    }

    /// Bleed, Burn, Venom and Regen pulses (MATRIX.md 8), once a second.
    fn pulse_dots(&mut self) {
        let ids: Vec<EntityId> = self.players.keys().copied().collect();
        for id in ids {
            let Some(p) = self.players.get(&id) else {
                continue;
            };
            if !p.alive {
                continue;
            }
            let slots: Vec<_> = p.mover.statuses.active().copied().collect();
            // (Venom's layers are one slot: each takes its own.)
            let layers = |s: &crate::status::StatusSlot| match s.status {
                Some(Status::Venom) => s.stacks.max(1) as f32,
                _ => 1.0,
            };
            // Fractional magnitudes accumulate across the pulses of a second so that a
            // magnitude of m deals exactly floor(m) per second, never 0 and never rounded up.
            let pulse = (self.tick / self.dot_interval()).rem_euclid(DOT_PULSES_PER_S);
            for slot in slots {
                let per = slot.magnitude * layers(&slot) / DOT_PULSES_PER_S as f32;
                let amount =
                    (per * (pulse + 1) as f32).floor() as i32 - (per * pulse as f32).floor() as i32;
                let source = slot.source;
                let stats = self
                    .players
                    .get(&source)
                    .map_or(AttackerStats::NEUTRAL, |s| s.attacker_stats());
                match slot.status {
                    Some(Status::Bleed | Status::Burn | Status::Venom) if amount > 0 => {
                        // (A death card reads from the kind what it was: `DamageType`.)
                        let dtype = match slot.status {
                            Some(Status::Burn) => DamageType::Fire,
                            Some(Status::Venom) => DamageType::Grass,
                            _ => DamageType::Pierce,
                        };
                        let packet = DamagePacket {
                            amount: amount as u16,
                            dtype,
                            bypass: if dtype == DamageType::Fire {
                                Bypass::NONE
                            } else {
                                Bypass::ARMOR
                            },
                            knockback: 0.0,
                            stagger: 0,
                        };
                        self.apply_damage(
                            id,
                            source,
                            &packet,
                            stats,
                            Vec3::ZERO,
                            HitKind::Dot,
                            None,
                            false,
                            None,
                            0,
                        );
                    }
                    Some(Status::Regen) if amount > 0 => {
                        if let Some(p) = self.players.get_mut(&id) {
                            let before = p.health;
                            p.health = (p.health + amount).min(p.max_health());
                            let healed = p.health - before;
                            if healed > 0 {
                                self.events.push(ZoneEvent::Healed {
                                    target: id,
                                    source,
                                    amount: healed,
                                });
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    /// Put a status on `target` (MATRIX.md 8), scaling the duration by the target's factor.
    pub fn apply_status(&mut self, target: EntityId, source: EntityId, s: &ApplyStatus) {
        // What harms: no boon and no cleanse (a wash takes banes off, review RV8 finding 4).
        let bane = !s.status.is_boon() && s.status != Status::Cleanse;
        // Who spares its own side (MATRIX.md 26) puts nothing harmful on it.
        if bane && self.spared(source, target) {
            return;
        }
        if !bane && self.help_refused(source, target) {
            return;
        }
        // A taunt is for enemies (MATRIX.md 8): an ally in the roar is not turned by it. A
        // status for `Allies` (VOCABULARY.md 5.4) is for the source's own side, the source
        // among them.
        if s.status == Status::Taunt || s.target == StatusTarget::Allies {
            let (Some(src), Some(t)) = (self.players.get(&source), self.players.get(&target))
            else {
                return;
            };
            let other = other_side((src.team(), src.party), (t.team(), t.party));
            let its = match s.target {
                StatusTarget::Allies => !other,
                _ => other && !t.unhurt,
            };
            if !its {
                return;
            }
        }
        if self.apart(source, target) || self.refused(source, target) {
            return;
        }
        // A body a scene holds takes no bane: not a root, a chill, a taunt or a launch
        // laid by an area that does no damage. It is told, as a blow is.
        // Nor does a body not yet in (`Player::waiting`), and nobody is told; what the zone
        // itself puts back on it (source 0: a bane it carried out of its last body) lands.
        if bane && source != 0 && self.players.get(&target).is_some_and(Player::waiting) {
            return;
        }
        if bane
            && self
                .players
                .get(&target)
                .is_some_and(|t| t.staged.is_some())
        {
            self.events.push(ZoneEvent::Spared {
                target,
                attacker: source,
            });
            return;
        }
        // The worn things (GEAR.md 6): the source's weapon gems lengthen its element's
        // status, the target's armour catalysts and gems shorten it; a status of no
        // element, or of a fixed duration, is moved by neither.
        let dealt = s
            .status
            .element()
            .filter(|_| !s.status.fixed_duration())
            .map_or(100, |e| {
                self.players
                    .get(&source)
                    .map_or(100, |p| p.gear.status_dealt[e.slot()])
            });
        let lent = self.players.get(&source).is_some_and(|p| p.commander != 0);
        let Some(t) = self.players.get_mut(&target) else {
            return;
        };
        if !t.alive {
            return;
        }
        let factor = if s.status.fixed_duration() {
            1.0
        } else {
            t.sheet.derived.status_duration
        };
        let taken = s
            .status
            .element()
            .filter(|_| !s.status.fixed_duration())
            .map_or(100, |e| t.gear.status_taken[e.slot()]);
        let worn = dealt as f32 / 100.0 * taken as f32 / 100.0;
        let mut duration = ((s.duration as f32) * factor * worn).round().max(1.0) as Tick;
        let now = t.last_input_tick;
        // Diminishing returns on controls (MODES.md 4.5): the second within ten seconds
        // lasts half, the third does nothing and the body is immune for ten seconds.
        if s.status.is_control() {
            let kind = match s.status {
                Status::Knockdown => 0,
                Status::Launched => 1,
                Status::Taunt => 3,
                _ => 2,
            };
            let window = self.rate.ms_to_ticks(CONTROL_WINDOW_MS);
            let (count, last) = t.controls[kind];
            let count = if tick_delta(self.tick, last) > window as i32 {
                0
            } else {
                count
            };
            match count {
                0 => {}
                1 => duration = (duration / 2).max(1),
                _ => {
                    t.controls[kind] = (count, self.tick);
                    return;
                }
            }
            t.controls[kind] = (count + 1, self.tick);
        }
        let outcome = if s.status == Status::Cleanse && lent {
            match t.mover.statuses.cleanse_by_companion() {
                true => crate::status::Applied::Applied,
                false => crate::status::Applied::Nothing,
            }
        } else {
            (t.mover.statuses).apply(s, duration, now, source, self.rate.dt())
        };
        if matches!(
            outcome,
            crate::status::Applied::Immune | crate::status::Applied::NoRoom
        ) {
            return;
        }
        if s.status == Status::Stagger || s.status == Status::Shock || s.status.downs() {
            // A heavy blow past its windup stands through a stagger (GEAR.md 7); a shock
            // or the ground stops it like anything else.
            let armoured = s.status == Status::Stagger && t.mover.armoured(&t.sheet.kit);
            if !armoured {
                t.mover.script = None;
                self.swings.retain(|sw| sw.attacker != target || sw.riposte);
            }
            t.mover.dash = None;
            t.mover.guard = GuardState::None;
            t.mover.lock_yaw = None;
            t.mover.chain = None;
            if s.status == Status::Launched {
                // The lift (MODES.md 4.5): the magnitude is the velocity up.
                t.mover.mv.velocity.z += s.magnitude.max(0.0);
                t.mover.mv.on_ground = false;
            }
        } else if t.mover.script.is_some_and(|sc| {
            t.sheet.kit.abilities[sc.ability as usize].interrupt == Interrupt::OnStagger
        }) && s.status == Status::Stagger
        {
            t.mover.script = None;
        }
        self.events.push(ZoneEvent::StatusApplied {
            target,
            status: s.status,
            source,
            fresh: matches!(
                outcome,
                crate::status::Applied::Applied | crate::status::Applied::Frozen
            ),
        });
        // A bane between two players' bodies is strife for who laid it, as a blow is, though
        // it does no damage (a Taunt, a Weaken: review RV12, finding 3).
        if bane {
            self.mark_strife(source, target);
        }
    }

    /// [`Player::apart`], by the two bodies' ids; one that is gone is apart from nobody.
    fn apart(&self, a: EntityId, b: EntityId) -> bool {
        match (self.players.get(&a), self.players.get(&b)) {
            (Some(a), Some(b)) => a.apart(b),
            _ => false,
        }
    }

    /// The damage pipeline of MATRIX.md 7 for one packet. `parryable` is `Some` for melee
    /// (whether the swing can be parried); projectiles pass `None` (never parried, blocked only
    /// by shields); areas and DoTs ignore guards. Returns whether the packet landed.
    #[allow(clippy::too_many_arguments)]
    #[allow(clippy::too_many_arguments)]
    fn apply_damage(
        &mut self,
        target: EntityId,
        attacker: EntityId,
        packet: &DamagePacket,
        stats: AttackerStats,
        dir: Vec3,
        kind: HitKind,
        parryable: Option<bool>,
        heavy: bool,
        at: Option<Vec3>,
        ability: u16,
    ) -> bool {
        let now = self.tick;
        let respawn_ticks = self.respawn_ticks;
        if self.apart(attacker, target) {
            // Somebody who strikes into a room that is shut to him is told so (whoever
            // reads the events says it); the creatures there do not strike at him.
            if self.players.get(&target).is_some_and(|t| t.alive) && packet.amount != 0 {
                self.events.push(ZoneEvent::Shut { attacker, target });
            }
            return false;
        }
        if self.refused(attacker, target) {
            if packet.amount != 0 {
                self.events.push(ZoneEvent::Refused { attacker, target });
            }
            return false;
        }
        // Who spares its own side (MATRIX.md 26) hurts nobody of it: nothing is told, the
        // blow met nobody.
        let spared = match packet.amount {
            0 => self.spares_its_side(attacker, target),
            _ => self.spared(attacker, target),
        };
        if spared {
            return false;
        }
        // The least health the blow leaves, where a sparring partner is in it.
        let floor = self.floor_of(attacker, target);
        let striker = self.players.get(&attacker);
        let spared = striker.is_some_and(|a| a.sparring.is_some());
        let attacker_origin = self.players.get(&attacker).map(|a| a.mover.mv.origin);
        // Nothing lands on a body a scene holds. A blow that would have is told (the scene
        // ends on it); a status's pulse is not: it does no harm while its body is held.
        if self
            .players
            .get(&target)
            .is_some_and(|t| t.alive && t.staged.is_some())
        {
            if kind != HitKind::Dot && packet.amount != 0 {
                self.events.push(ZoneEvent::Spared { target, attacker });
            }
            return false;
        }
        let Some(t) = self.players.get_mut(&target) else {
            return false;
        };
        // (Nor on a body not yet in: `Player::waiting`.)
        if !t.alive || t.unhurt || t.waiting() {
            return false;
        }
        let frame_now = t.last_input_tick;
        if t.mover.invulnerable(frame_now) {
            return false;
        }
        // A packet of amount 0 is not an attack (MATRIX.md 7): it lands for its triggers and
        // does nothing else. Nothing guards against it and it interrupts nothing.
        if packet.amount == 0 {
            return true;
        }
        // Guard (VOCABULARY.md 5.6): facing test against the attacker for melee, against
        // where the shot came from for projectiles (the shooter may have moved since).
        let guard = t.sheet.kit.guard_verb().cloned();
        let guardable = matches!(kind, HitKind::Melee | HitKind::Projectile);
        let toward = match (kind, attacker_origin) {
            (HitKind::Melee, Some(from)) => (from - t.mover.mv.origin).truncate(),
            _ => -dir.truncate(),
        };
        let (fwd, _) = yaw_vectors(t.mover.yaw);
        let facing_deg = if toward.length_squared() > 1e-6 {
            fwd.truncate()
                .dot(toward.normalize())
                .clamp(-1.0, 1.0)
                .acos()
                .to_degrees()
        } else {
            0.0
        };
        let mut block = None;
        let mut guard_broke = false;
        if guardable {
            match (t.mover.guard, &guard) {
                (GuardState::Block, Some(Guard::Block(b)))
                    if facing_deg <= b.arc_deg * 0.5
                        && (kind == HitKind::Melee || b.stops_projectiles) =>
                {
                    // A heavy blow (GEAR.md 7) costs the blocker twice; the guard pieces'
                    // frames price it (6).
                    let cost = b.stamina_per_hit as f32 * t.sheet.kit.stamina_block as f32 / 100.0
                        * if heavy { 2.0 } else { 1.0 };
                    if t.mover.stamina >= cost {
                        t.mover.stamina -= cost;
                        t.mover.regen_pause_until = frame_now
                            .wrapping_add(self.rate.ms_to_ticks(crate::sim::REGEN_PAUSE_MS));
                        block = Some(b.mitigation);
                    } else {
                        t.mover.stamina = 0.0;
                        t.mover.regen_pause_until = frame_now
                            .wrapping_add(self.rate.ms_to_ticks(crate::sim::REGEN_PAUSE_MS));
                        t.mover.guard = GuardState::None;
                        guard_broke = true;
                    }
                }
                (GuardState::Parry { until }, Some(Guard::Parry(p)))
                    if tick_delta(frame_now, until) < 0
                        && facing_deg <= p.arc_deg * 0.5
                        && parryable == Some(true) =>
                {
                    t.mover.guard = GuardState::None;
                    let on_success = p.on_success.clone();
                    let defender_stats = t.attacker_stats();
                    let open = DefenderStats {
                        aspects: t.sheet.build.aspects,
                        armour: t.sheet.derived.armour,
                        ward: t.sheet.derived.ward,
                        evasion: t.sheet.derived.evasion,
                        fortify: t.mover.statuses.magnitude(Status::Fortify),
                        evading: false,
                        exposed: t.mover.statuses.has(Status::Expose),
                        block: None,
                        gear: t.gear.taken,
                    };
                    self.events.push(ZoneEvent::Parried {
                        defender: target,
                        attacker,
                        raw: resolve_damage(packet, &stats, &open).max(0),
                    });
                    // Riposte and statuses land on the attacker.
                    for r in on_success {
                        match r {
                            Riposte::Status(s) => self.apply_status(attacker, target, &s),
                            Riposte::Swing(arc) => {
                                self.swings.push(Swing {
                                    attacker: target,
                                    ability: 0,
                                    source: 0,
                                    active_from: now.wrapping_add(arc.timing.windup),
                                    active_until: now
                                        .wrapping_add(arc.timing.windup + arc.timing.active),
                                    arc,
                                    stats: defender_stats,
                                    view_tick: now,
                                    hit: Vec::new(),
                                    on_hit: Vec::new(),
                                    riposte: true,
                                    heavy: false,
                                });
                            }
                        }
                    }
                    return false;
                }
                _ => {}
            }
        }
        // The hit lands: both are in a fight from now; and in one between people when both
        // are driven by clients (SKILLS.md 2.3: a companion and a hired copy are minds').
        let person = |p: &Player| p.driver == Driver::Client;
        let people = attacker != target
            && self.players.get(&attacker).is_some_and(person)
            && self.players.get(&target).is_some_and(person);
        // (Between two players' bodies, companions included: the help rule's, WORLD.md 16.)
        self.mark_strife(attacker, target);
        if people {
            for id in [attacker, target] {
                if let Some(p) = self.players.get_mut(&id) {
                    p.pvp_at = Some(now);
                }
            }
        }
        if let Some(a) = self.players.get_mut(&attacker) {
            a.fought_at = Some(now);
            if kind != HitKind::Dot {
                a.struck_at = Some(now);
            }
        }
        // The pulses of a status take no gear on either side (ITEMS.md 3.1): a pulse is a
        // point or two, and a factor on that is a step, not an edge.
        let geared = kind != HitKind::Dot;
        let stats = if geared {
            stats
        } else {
            AttackerStats {
                gear: [0; 9],
                on_hit: None,
                status_dealt: [100; 6],
                affinity: Aspects::NONE,
                group: None,
                ..stats
            }
        };
        let t = self.players.get_mut(&target).expect("still there");
        let d = &t.sheet.derived;
        let defender = DefenderStats {
            aspects: t.sheet.build.aspects,
            armour: d.armour,
            ward: d.ward,
            evasion: d.evasion,
            fortify: t.mover.statuses.magnitude(Status::Fortify),
            evading: t.mover.evading(frame_now),
            exposed: t.mover.statuses.has(Status::Expose),
            block,
            gear: if geared { t.gear.taken } else { [0; 9] },
        };
        let amount = resolve_damage(packet, &stats, &defender);
        let absorbed = if block.is_some() {
            let unblocked = DefenderStats {
                block: None,
                ..defender
            };
            (resolve_damage(packet, &stats, &unblocked) - amount).max(0)
        } else {
            0
        };
        if t.health >= t.max_health() {
            t.hurt_since = now;
        }
        let left = t.health - amount;
        // (What a sparring partner's blow spares it did not take.)
        let amount = if spared {
            amount.min((t.health - floor).max(0))
        } else {
            amount
        };
        t.health = left.max(floor.min(t.health));
        t.last_hit_tick = now;
        t.fought_at = Some(now);
        if kind != HitKind::Dot {
            t.struck_at = Some(now);
        }
        let knock = dir * packet.knockback * stats.knockback_dealt * d.knockback_taken;
        t.mover.mv.velocity += knock;
        if knock.z > 0.0 {
            t.mover.mv.on_ground = false;
        }
        if t.mover.script.is_some_and(|sc| {
            t.sheet.kit.abilities[sc.ability as usize].interrupt == Interrupt::OnDamage
        }) {
            t.mover.script = None;
        }
        self.events.push(ZoneEvent::Hit {
            attacker,
            target,
            amount,
            kind,
            absorbed,
            at: at.unwrap_or_else(|| t.capsule().center()),
            matchup: defender.aspects.matchup(packet.dtype),
            ability,
        });
        // Stagger build-up (guard mitigation does not reduce it), immunity window.
        let mut stagger = guard_broke;
        if packet.stagger > 0 && tick_delta(frame_now, t.mover.statuses.stagger_immune_until) >= 0 {
            t.stagger += packet.stagger as f32;
            if t.stagger >= d.stagger_threshold {
                t.stagger = 0.0;
                stagger = true;
            }
        }
        if guard_broke {
            self.events.push(ZoneEvent::GuardBroken {
                defender: target,
                attacker,
            });
        }
        if t.health <= 0 {
            t.health = 0;
            t.alive = false;
            t.deaths += 1;
            t.respawn_at = now.wrapping_add(respawn_ticks);
            let hurt_for = tick_delta(now, t.hurt_since).max(0) as Tick;
            t.mover.reset_actions();
            t.mover.mv.velocity = Vec3::ZERO;
            t.stagger = 0.0;
            self.swings.retain(|s| s.attacker != target);
            if attacker != target
                && let Some(a) = self.players.get_mut(&attacker)
            {
                a.kills += 1;
            }
            self.events.push(ZoneEvent::Killed {
                victim: target,
                killer: attacker,
                kind,
                dtype: packet.dtype,
                heavy,
                hurt_for,
            });
            return true;
        }
        if stagger {
            let rate = self.rate;
            let verb = ApplyStatus {
                status: Status::Stagger,
                duration: rate.ms_to_ticks(STAGGER_MS),
                magnitude: 1.0,
                max_stacks: 1,
                stacking: StackRule::Refresh,
                target: StatusTarget::Hit,
                dispellable: false,
            };
            self.apply_status(target, attacker, &verb);
            if let Some(t) = self.players.get_mut(&target) {
                t.mover.statuses.stagger_immune_until = frame_now
                    .wrapping_add(verb.duration)
                    .wrapping_add(rate.ms_to_ticks(STAGGER_IMMUNITY_MS));
                self.events.push(ZoneEvent::Staggered(target));
            }
        }
        // The worn weapon's catalyst (GEAR.md 6): its element's status on a blow that
        // lands, at its chance; a swing or a shot, never an area or a pulse. Rolled here,
        // by the zone's die, after everything else the blow did.
        if let Some(oh) = stats.on_hit
            && matches!(kind, HitKind::Melee | HitKind::Projectile)
            && amount > 0
            && (self.rng.below(100) as u8) < oh.chance
        {
            let chill = oh.status == Status::Chill;
            let verb = ApplyStatus {
                status: oh.status,
                duration: self.rate.ms_to_ticks(oh.duration_ms as u32).max(1),
                magnitude: oh.magnitude_pm as f32 / 1000.0,
                max_stacks: if chill { 3 } else { 1 },
                stacking: if chill {
                    StackRule::Extend
                } else {
                    StackRule::Refresh
                },
                target: StatusTarget::Hit,
                dispellable: true,
            };
            self.apply_status(target, attacker, &verb);
        }
        true
    }

    fn respawn(&mut self, world: &dyn CollisionWorld, id: EntityId) {
        let team = self.players.get(&id).map_or(0, |p| p.team());
        let (origin, yaw) = self.free_spawn(world, Hull::Player, team);
        let content = &self.content;
        let Some(p) = self.players.get_mut(&id) else {
            return;
        };
        if let Some(build) = p.pending_build.take() {
            p.sheet = Sheet::wearing(build, p.worn.clone(), content, p.team());
        }
        let cooldowns = p.mover.cooldowns;
        // The rounds in the guns and the item bar's stacks come back with the body
        // (MODES.md 11.2): a respawn refills nothing.
        let (guns, bar, away) = (p.mover.guns, p.mover.bar, p.mover.away);
        p.mover = Mover::spawn(origin, yaw, &p.sheet);
        p.mover.cooldowns = cooldowns;
        p.mover.away = away;
        p.mover.bar = bar;
        for (g, kept) in p.mover.guns.iter_mut().zip(guns) {
            g.magazine = kept.magazine.min(g.magazine);
            g.reserve = kept.reserve;
        }
        p.health = p.sheet.derived.health;
        p.alive = true;
        p.stagger = 0.0;
        self.events.push(ZoneEvent::Respawned(id));
    }

    /// A spawn point of `team` (0 = any; falls back to any team's points), with small offsets
    /// when occupied, where the hull is in open space and overlaps no living player.
    fn free_spawn(&mut self, world: &dyn CollisionWorld, hull: Hull, team: u8) -> (Vec3, f32) {
        let mut candidates: Vec<Spawn> = self
            .spawns
            .iter()
            .filter(|s| team == 0 || s.team == team || s.team == 0)
            .copied()
            .collect();
        if candidates.is_empty() {
            candidates = self.spawns.clone();
        }
        let n = candidates.len();
        let start = self.rng.below(n as u32) as usize;
        // The point itself, the eight places round it, then the sixteen round those: a
        // crowd arriving at once (squads come four bodies to a player) still finds room.
        let mut offsets: Vec<Vec3> = vec![
            Vec3::ZERO,
            Vec3::new(40.0, 0.0, 0.0),
            Vec3::new(-40.0, 0.0, 0.0),
            Vec3::new(0.0, 40.0, 0.0),
            Vec3::new(0.0, -40.0, 0.0),
            Vec3::new(40.0, 40.0, 0.0),
            Vec3::new(-40.0, -40.0, 0.0),
            Vec3::new(40.0, -40.0, 0.0),
            Vec3::new(-40.0, 40.0, 0.0),
        ];
        for a in -2..=2i32 {
            for b in -2..=2i32 {
                if a.abs() == 2 || b.abs() == 2 {
                    offsets.push(Vec3::new(a as f32 * 40.0, b as f32 * 40.0, 0.0));
                }
            }
        }
        for &off in &offsets {
            for i in 0..n {
                let s = candidates[(start + i) % n];
                let origin = s.origin + off;
                if world.point_contents(hull, origin) != Contents::Empty {
                    continue;
                }
                let bb = Aabb::around(origin, hull);
                if self
                    .players
                    .values()
                    .any(|p| p.alive && p.aabb().overlaps(&bb))
                {
                    continue;
                }
                return (origin, s.yaw);
            }
        }
        let s = candidates[start];
        (s.origin, s.yaw)
    }
}

/// `Hit`-targeted statuses among the steps that follow a verb, up to the next hitting verb.
fn hit_statuses(following: &[crate::vocab::Step]) -> Vec<ApplyStatus> {
    let mut out = Vec::new();
    for step in following {
        match &step.verb {
            Verb::ApplyStatus(s) if s.target == StatusTarget::Hit => out.push(*s),
            Verb::MeleeArc(_) | Verb::Projectile(_) | Verb::AreaEffect(_) => break,
            _ => {}
        }
    }
    out
}

/// Where a verb anchors, for the actor `p` (VOCABULARY.md 4).
fn resolve_origin(p: &Player, origin: Origin, impact: Option<Vec3>) -> Vec3 {
    let eye = p.mover.eye();
    match origin {
        Origin::SelfFeet => p.mover.mv.origin + Vec3::new(0.0, 0.0, p.mover.mv.hull.mins().z),
        Origin::SelfEyes => eye,
        Origin::Weapon { offset } => {
            let (fwd, right) = yaw_vectors(p.mover.yaw);
            eye + fwd * offset[0] + right * offset[1] + Vec3::Z * offset[2]
        }
        Origin::Point(pt) => Vec3::from(pt),
        // (Without the world to trace in, level with the feet.)
        Origin::Ahead { distance } => {
            resolve_origin(p, Origin::SelfFeet, None) + yaw_vectors(p.mover.yaw).0 * distance
        }
        // An aim is resolved against the world and the bodies (`Zone::aim_point`); where that
        // is not possible (a trigger), the impact or the eyes stand in.
        Origin::Aim { .. } | Origin::Impact => impact.unwrap_or(eye),
    }
}

/// Whether a capsule overlaps a shape at `origin` facing `dir`; returns the normalised
/// distance (0 at the centre, 1 at the edge) for falloff.
fn shape_overlap(shape: &Shape, origin: Vec3, dir: Vec3, cap: &Capsule) -> Option<f32> {
    let center = cap.center();
    match *shape {
        Shape::Sphere { radius } => {
            let d = (cap.closest_axis_point(origin) - origin).length() - cap.radius;
            (d <= radius).then(|| ((center - origin).length() / radius.max(1e-3)).min(1.0))
        }
        Shape::Cylinder { radius, height } => {
            let horiz = (center - origin).truncate().length() - cap.radius;
            let z_lo = cap.a.z - cap.radius;
            let z_hi = cap.b.z + cap.radius;
            let overlap = horiz <= radius && z_hi >= origin.z && z_lo <= origin.z + height;
            overlap.then(|| ((center - origin).truncate().length() / radius.max(1e-3)).min(1.0))
        }
        Shape::Cone {
            length,
            half_angle_deg,
        } => {
            let to = center - origin;
            let dist = to.length();
            if dist - cap.radius > length || dist < 1e-3 {
                return (dist < 1e-3).then_some(0.0);
            }
            let angle = dir
                .normalize_or_zero()
                .dot(to / dist)
                .clamp(-1.0, 1.0)
                .acos()
                .to_degrees();
            let allowance = (cap.radius / dist).min(1.0).asin().to_degrees();
            (angle - allowance <= half_angle_deg).then(|| (dist / length.max(1e-3)).min(1.0))
        }
        Shape::Box { half_extents } => {
            let he = Vec3::from(half_extents);
            let bb = Aabb::new(origin - he, origin + he);
            let cb = Aabb::new(
                cap.a - Vec3::splat(cap.radius),
                cap.b + Vec3::splat(cap.radius),
            );
            bb.overlaps(&cb)
                .then(|| ((center - origin).length() / he.length().max(1e-3)).min(1.0))
        }
    }
}

/// The stance of a body `elapsed` ticks into the script of `ability`: a swing's windup,
/// its active ticks and its recovery, or a cast. The zone says it of every body; a client
/// says it of its own from its prediction, a round trip sooner (LOOK.md 13).
pub fn script_anim(ability: &crate::vocab::Ability, elapsed: Tick) -> u8 {
    if let Some(crate::vocab::Step {
        verb: Verb::MeleeArc(arc),
        at,
    }) = ability.steps.first()
    {
        let windup_end = at + arc.timing.windup;
        let active_end = windup_end + arc.timing.active;
        return if elapsed < windup_end {
            anim::WINDUP
        } else if elapsed < active_end {
            anim::SWING
        } else {
            anim::RECOVER
        };
    }
    anim::CAST
}

/// The stance the zone gives a body for every tick of an ability's script, when nothing else
/// comes over it: its own (`script_anim`), but the dash's while a step of it has the body
/// dash, which goes before it (`compute_anim`). The bench of poses (LOOK.md 6.9) tells by it
/// what of a movement is ever seen.
pub fn script_stances(ability: &crate::vocab::Ability) -> Vec<u8> {
    let dashes = |tick: Tick| {
        // (The last begun is the one that runs; it is over with its own time.)
        let begun = ability.steps.iter().filter(|s| s.at <= tick);
        let mut last = begun.filter_map(|s| match s.verb {
            Verb::MoveSelf(m) => match m.kind {
                crate::vocab::MoveKind::Dash { duration, .. }
                | crate::vocab::MoveKind::Charge { duration, .. } => Some(s.at + duration),
                _ => None,
            },
            _ => None,
        });
        last.next_back().is_some_and(|until| tick < until)
    };
    (0..crate::build::script_duration(ability))
        .map(|tick| match dashes(tick) {
            true => anim::DASH,
            false => script_anim(ability, tick),
        })
        .collect()
}

/// The ability a stance belongs to (`Player::acting`): the running script's, while the
/// stance is the script's own.
fn compute_acting(p: &Player) -> u16 {
    if !anim::acts(p.anim) {
        return 0;
    }
    p.mover
        .script
        .and_then(|s| p.sheet.kit.abilities.get(s.ability as usize))
        .map_or(0, |a| a.id.0)
}

fn compute_anim(p: &Player) -> u8 {
    if !p.alive {
        return anim::DEAD;
    }
    if p.mover.statuses.downed() {
        return anim::DOWN;
    }
    if p.mover.statuses.staggered() {
        return anim::STAGGER;
    }
    match p.mover.seat {
        super::Seat::Down(_) => return anim::SIT,
        super::Seat::Rising(_) => return anim::RISE,
        super::Seat::Up => {}
    }
    if p.mover.reloading(p.last_input_tick) {
        return anim::RELOAD;
    }
    if p.mover.using_item(p.last_input_tick).is_some() {
        return anim::USE;
    }
    if p.mover.commanding(p.last_input_tick) {
        return anim::COMMAND;
    }
    if p.mover.dash.is_some() {
        return anim::DASH;
    }
    match p.mover.guard {
        GuardState::Block => return anim::GUARD,
        GuardState::Parry { .. } | GuardState::Whiff { .. } => return anim::PARRY,
        GuardState::None => {}
    }
    if let Some(s) = p.mover.script {
        let ab = &p.sheet.kit.abilities[s.ability as usize];
        // Script times live in the client's tick space; the last executed frame is "now".
        let elapsed = tick_delta(p.last_input_tick, s.started).max(0) as Tick;
        return script_anim(ab, elapsed);
    }
    if !p.mover.mv.on_ground {
        anim::AIR
    } else if p.mover.ground_speed() > 10.0 {
        anim::RUN
    } else {
        anim::IDLE
    }
}

/// Whether a bolt harms whom it meets: it deals damage, or carries a bane or a harmful area
/// (Mend's bolt of amount 0 and a Regen does not).
fn bolt_harms(def: &ProjectileDef) -> bool {
    def.damage.amount > 0
        || def.on_hit.iter().any(|t| match t {
            Trigger::Status(s) => {
                s.target != StatusTarget::Actor
                    && !s.status.is_boon()
                    && s.status != Status::Cleanse
            }
            Trigger::Area(a) => a.harmful(),
        })
}

/// Peace (W6's D4, docs/WORLD.md 16): with the flag off nothing changes (every other test of
/// the crate); with it on, a blow, a bolt, an area and its status between a body at peace and
/// another player's land nothing, either way; a creature's blow lands as always.
#[cfg(test)]
mod peace_tests {
    use super::*;
    use crate::collide::BoxWorld;
    use crate::sim::mover::buttons;
    use crate::sim::test_content::{self, phase2_build};

    const RATE: TickRate = TickRate::COMBAT;
    const Z: f32 = 24.0;

    fn zone_of(bodies: Vec<(Build, Vec3, f32)>) -> (Zone, Vec<EntityId>) {
        let mut zone = Zone::new(RATE, 7, Vec::new(), test_content::pack(RATE));
        let ids = bodies
            .into_iter()
            .map(|(b, o, y)| zone.add_player_at(b, 0, o, y))
            .collect();
        (zone, ids)
    }

    fn press(yaw: f32, buttons: u16) -> Input {
        Input {
            buttons,
            yaw,
            ..Input::default()
        }
    }

    /// `first` for a tick, then `then` for `ticks`, every body its own input.
    fn play(
        zone: &mut Zone,
        first: &[(EntityId, Input)],
        then: &[(EntityId, Input)],
        ticks: usize,
    ) {
        let world = BoxWorld::floor();
        for k in 0..=ticks {
            for (id, input) in if k == 0 { first } else { then } {
                let t = zone
                    .player(*id)
                    .map_or(0, |p| p.last_input_tick + p.queued_frames() as u32)
                    + 1;
                zone.queue_input(*id, t, *input, 0);
            }
            zone.step(&world);
        }
    }

    fn hurt(zone: &Zone, id: EntityId) -> i32 {
        let p = zone.player(id).unwrap();
        p.max_health() - p.health
    }

    /// A sword's blow from 48 units: (the attacker at peace, the struck at peace, the
    /// attacker a creature) -> the health it takes.
    fn blow(at_peace: [bool; 2], creature: bool) -> i32 {
        let pack = test_content::pack(RATE);
        let (mut zone, ids) = zone_of(vec![
            (phase2_build(&pack), Vec3::new(0.0, 0.0, Z), 0.0),
            (phase2_build(&pack), Vec3::new(48.0, 0.0, Z), 180.0),
        ]);
        let (a, b) = (ids[0], ids[1]);
        zone.set_peaceful(a, at_peace[0]);
        zone.set_peaceful(b, at_peace[1]);
        if creature {
            zone.set_party(a, 0);
        }
        let swing = [(a, press(0.0, buttons::PRIMARY)), (b, press(180.0, 0))];
        play(&mut zone, &swing, &swing, 12);
        hurt(&zone, b)
    }

    #[test]
    fn a_blow_between_players_lands_nothing_when_either_is_at_peace() {
        assert!(
            blow([false, false], false) > 0,
            "the blow lands between players at war"
        );
        assert_eq!(blow([false, true], false), 0, "on one at peace");
        assert_eq!(blow([true, false], false), 0, "from one at peace");
        assert!(
            blow([false, true], true) > 0,
            "a creature's blow on one at peace lands"
        );
    }

    #[test]
    fn a_bolt_lands_nothing_on_one_at_peace() {
        let pack = test_content::pack(RATE);
        let bolt = Build {
            primary: pack.find("crossbow").unwrap(),
            secondary: pack.find("kick").unwrap(),
            ..phase2_build(&pack)
        };
        for peace in [false, true] {
            let (mut zone, ids) = zone_of(vec![
                (bolt.clone(), Vec3::new(0.0, 0.0, Z), 0.0),
                (phase2_build(&pack), Vec3::new(120.0, 0.0, Z), 0.0),
            ]);
            let (a, b) = (ids[0], ids[1]);
            zone.set_peaceful(b, peace);
            let idle = [(a, press(0.0, 0)), (b, press(0.0, 0))];
            play(
                &mut zone,
                &[(a, press(0.0, buttons::PRIMARY)), (b, press(0.0, 0))],
                &idle,
                40,
            );
            assert_eq!(hurt(&zone, b) == 0, peace, "at peace {peace}");
        }
    }

    #[test]
    fn an_area_and_its_status_land_nothing_on_one_at_peace() {
        let pack = test_content::pack(RATE);
        let mut stomp = pack.build("ironclad").unwrap().clone();
        stomp.secondary = pack.find("stomp").unwrap();
        for peace in [false, true] {
            let (mut zone, ids) = zone_of(vec![
                (stomp.clone(), Vec3::new(0.0, 0.0, Z), 0.0),
                (
                    pack.build("blade").unwrap().clone(),
                    Vec3::new(100.0, 0.0, Z),
                    180.0,
                ),
            ]);
            let (a, b) = (ids[0], ids[1]);
            zone.set_peaceful(b, peace);
            let idle = [(a, press(0.0, 0)), (b, press(180.0, 0))];
            play(
                &mut zone,
                &[(a, press(0.0, buttons::SECONDARY)), (b, press(180.0, 0))],
                &idle,
                28,
            );
            let slowed = zone.player(b).unwrap().mover.statuses.has(Status::Slow);
            assert_eq!(
                (hurt(&zone, b) == 0, !slowed),
                (peace, peace),
                "at peace {peace}"
            );
        }
    }

    /// A bolt let go at a bound foe, with a third body on the line 120 units off: (the third
    /// at peace) -> (what the third took, what the foe took). (Review RV8's probe.)
    fn bolt_past(third_at_peace: Option<bool>) -> (i32, i32) {
        let pack = test_content::pack(RATE);
        let bolt = Build {
            primary: pack.find("crossbow").unwrap(),
            secondary: pack.find("kick").unwrap(),
            ..phase2_build(&pack)
        };
        // (With no third body, it stands 600 units off the line.)
        let side = if third_at_peace.is_some() { 0.0 } else { 600.0 };
        let (mut zone, ids) = zone_of(vec![
            (bolt, Vec3::new(0.0, 0.0, Z), 0.0),
            (phase2_build(&pack), Vec3::new(120.0, side, Z), 0.0),
            (phase2_build(&pack), Vec3::new(260.0, 0.0, Z), 0.0),
        ]);
        let (a, third, foe) = (ids[0], ids[1], ids[2]);
        zone.set_peaceful(third, third_at_peace == Some(true));
        let idle = [
            (a, press(0.0, 0)),
            (third, press(0.0, 0)),
            (foe, press(0.0, 0)),
        ];
        let fire = [
            (a, press(0.0, buttons::PRIMARY)),
            (third, press(0.0, 0)),
            (foe, press(0.0, 0)),
        ];
        play(&mut zone, &fire, &idle, 60);
        (hurt(&zone, third), hurt(&zone, foe))
    }

    /// Review RV8, finding 2: a body at peace on the line is passed over, and the bolt lands
    /// on the foe behind it; one at war takes it.
    #[test]
    fn a_bolt_passes_a_body_at_peace_and_lands_on_the_foe_behind() {
        let (_, alone) = bolt_past(None);
        assert!(
            alone > 0,
            "with nobody on the line the bolt lands on the foe"
        );
        let (third, foe) = bolt_past(Some(false));
        assert!(
            third > 0 && foe == 0,
            "a body at war takes it: {third} {foe}"
        );
        assert_eq!(
            bolt_past(Some(true)),
            (0, alone),
            "a body at peace is passed"
        );
    }

    /// Review RV8, finding 2: a body at peace takes no place among a blow's targets; the foe
    /// beside it takes the first target's whole share.
    #[test]
    fn a_body_at_peace_takes_no_place_among_the_targets_of_a_blow() {
        let pack = test_content::pack(RATE);
        // (the third: aside, at war, at peace) -> (what the third took, what the foe took).
        let blow = |third_at_peace: Option<bool>| {
            let side = if third_at_peace.is_some() {
                14.0
            } else {
                600.0
            };
            let (mut zone, ids) = zone_of(vec![
                (phase2_build(&pack), Vec3::new(48.0, side, Z), 180.0),
                (phase2_build(&pack), Vec3::new(0.0, 0.0, Z), 0.0),
                (phase2_build(&pack), Vec3::new(48.0, -14.0, Z), 180.0),
            ]);
            let (third, a, foe) = (ids[0], ids[1], ids[2]);
            zone.set_peaceful(third, third_at_peace == Some(true));
            let swing = [
                (a, press(0.0, buttons::PRIMARY)),
                (third, press(180.0, 0)),
                (foe, press(180.0, 0)),
            ];
            play(&mut zone, &swing, &swing, 12);
            (hurt(&zone, third), hurt(&zone, foe))
        };
        let (_, alone) = blow(None);
        let (third, behind) = blow(Some(false));
        assert!(
            third == alone && behind < alone,
            "at war: {third} {behind} of {alone}"
        );
        assert_eq!(blow(Some(true)), (0, alone), "at peace it is passed over");
    }

    /// Review RV8, finding 2: no boon passes between a body at peace and one that fought a
    /// person lately, either way; with no such fight it lands, as 368's rule has it.
    #[test]
    fn no_boon_passes_between_a_body_at_peace_and_a_fighter() {
        use crate::sim::test_content::status;
        use crate::vocab::StackRule;
        let pack = test_content::pack(RATE);
        for (fought, peace_gives) in [(false, true), (true, true), (true, false)] {
            let (mut zone, ids) = zone_of(vec![
                (phase2_build(&pack), Vec3::new(0.0, 0.0, Z), 0.0),
                (phase2_build(&pack), Vec3::new(60.0, 0.0, Z), 180.0),
            ]);
            let (unbound, fighter) = (ids[0], ids[1]);
            zone.set_peaceful(unbound, true);
            if fought {
                let now = zone.tick;
                zone.players.get_mut(&fighter).unwrap().strife_at = Some(now);
            }
            let (from, to) = match peace_gives {
                true => (unbound, fighter),
                false => (fighter, unbound),
            };
            for boon in [Status::Regen, Status::Fortify, Status::Haste] {
                let s = status(
                    boon,
                    6000,
                    2.0,
                    StackRule::Refresh,
                    1,
                    StatusTarget::Hit,
                    RATE,
                );
                zone.apply_status(to, from, &s);
                let has = zone.player(to).unwrap().mover.statuses.has(boon);
                assert_eq!(
                    has, !fought,
                    "{boon:?}, fought {fought}, from peace {peace_gives}"
                );
            }
        }
    }

    /// Review RV8, finding 6: a companion follows its commander's peace. A bound player's
    /// blow lands nothing on the companion of one at peace, nor its blow on him; with the
    /// commander at war both land.
    #[test]
    fn a_companion_follows_its_commanders_peace() {
        let pack = test_content::pack(RATE);
        for peace in [false, true] {
            let (mut zone, ids) = zone_of(vec![
                (phase2_build(&pack), Vec3::new(0.0, 0.0, Z), 0.0),
                (phase2_build(&pack), Vec3::new(48.0, 0.0, Z), 180.0),
                (phase2_build(&pack), Vec3::new(600.0, 0.0, Z), 180.0),
            ]);
            let (bound, companion, leader) = (ids[0], ids[1], ids[2]);
            zone.set_peaceful(leader, peace);
            zone.set_party(companion, leader);
            zone.set_commander(companion, leader);
            let swing = [
                (bound, press(0.0, buttons::PRIMARY)),
                (companion, press(180.0, buttons::PRIMARY)),
            ];
            play(&mut zone, &swing, &swing, 12);
            let (on_it, on_him) = (hurt(&zone, companion), hurt(&zone, bound));
            assert_eq!(
                (on_it == 0, on_him == 0),
                (peace, peace),
                "at peace {peace}"
            );
            // A companion is no player's own body: it holds at peace too (review RV12, 4).
            assert!(!zone.passes_through(bound, companion), "at peace {peace}");
        }
    }

    /// Review RV12, finding 4: the companions of a commander at peace collide with each other
    /// (PROTOCOL.md 7.5: a lent squad stands as four bodies, not in one spot), and a player's
    /// own body at peace still walks through another's; a creature holds both ways.
    #[test]
    fn the_companions_of_a_commander_at_peace_collide_with_each_other() {
        let pack = test_content::pack(RATE);
        for peace in [false, true] {
            let (mut zone, ids) = zone_of(vec![
                (phase2_build(&pack), Vec3::new(0.0, 400.0, Z), 0.0),
                (phase2_build(&pack), Vec3::new(0.0, 800.0, Z), 0.0),
            ]);
            let (commander, other) = (ids[0], ids[1]);
            let companion = |zone: &mut Zone, x: f32| {
                let at = Vec3::new(x, 0.0, Z);
                let id = zone.add_body(test_content::phase2_sheet(RATE), at, 0.0, Driver::Mind);
                zone.set_commander(id, commander);
                zone.set_party(id, commander);
                id
            };
            let (walker, stander) = (companion(&mut zone, 0.0), companion(&mut zone, 120.0));
            let creature = zone.add_body(
                test_content::phase2_sheet(RATE),
                Vec3::new(0.0, -400.0, Z),
                0.0,
                Driver::Mind,
            );
            zone.set_party(creature, 0);
            zone.set_peaceful(commander, peace);
            let world = BoxWorld::floor();
            let walk = Input {
                forward: 1.0,
                ..Input::default()
            };
            for _ in 0..RATE.ms_to_ticks(2_000) {
                feed(&mut zone, commander, press(0.0, 0));
                feed(&mut zone, other, press(0.0, 0));
                zone.drive(walker, walk);
                zone.drive(stander, Input::default());
                zone.drive(creature, Input::default());
                zone.step(&world);
            }
            let x = zone.player(walker).unwrap().mover.mv.origin.x;
            assert!(
                x < 120.0,
                "at peace {peace}: the walker at {x}, held by its mate"
            );
            assert!(!zone.passes_through(walker, stander));
            assert_eq!(zone.passes_through(commander, other), peace);
            assert!(
                !zone.passes_through(commander, creature),
                "a creature holds"
            );
            assert!(!zone.passes_through(walker, creature), "a creature holds");
        }
    }

    /// Review RV11, finding 1: the wait ends with the first frame that comes. A client that
    /// sends its one first frame again and again (it stays the reserve and never runs) is in
    /// all the same, and a sword lands on it.
    #[test]
    fn one_frame_sent_again_and_again_lets_a_body_in() {
        let pack = test_content::pack(RATE);
        let (mut zone, ids) = zone_of(vec![
            (phase2_build(&pack), Vec3::new(0.0, 0.0, Z), 0.0),
            (phase2_build(&pack), Vec3::new(48.0, 0.0, Z), 180.0),
        ]);
        let (a, b) = (ids[0], ids[1]);
        zone.set_waits(b, true);
        assert!(zone.player(b).unwrap().waiting(), "nothing sent yet");
        let world = BoxWorld::floor();
        let second = RATE.ms_to_ticks(1_000);
        for k in 0..RATE.ms_to_ticks(5_000) {
            zone.queue_input(b, 1, press(180.0, 0), 0);
            let p = zone.player(a).unwrap();
            let t = p.last_input_tick + p.queued_frames() as u32 + 1;
            let button = if k % second < 4 { buttons::PRIMARY } else { 0 };
            zone.queue_input(a, t, press(0.0, button), 0);
            zone.step(&world);
        }
        let p = zone.player(b).unwrap();
        assert_eq!((p.executed_frames, p.queued_frames()), (0, 1));
        assert!(!p.waiting(), "a frame came: it is in");
        assert!(hurt(&zone, b) > 0, "and the sword lands");
    }

    /// A bolt let go at a body at peace 400 units off, or an arrow rain laid on one 200 off:
    /// (the thrower leaves the zone once it is thrown) -> what the body at peace took.
    fn thrown(ability: &str, far: f32, leaves: bool) -> i32 {
        let pack = test_content::pack(RATE);
        let thrower = Build {
            primary: pack.find(ability).unwrap(),
            secondary: pack.find("kick").unwrap(),
            ..phase2_build(&pack)
        };
        let (mut zone, ids) = zone_of(vec![
            (thrower, Vec3::new(0.0, 0.0, Z), 0.0),
            (phase2_build(&pack), Vec3::new(far, 0.0, Z), 180.0),
        ]);
        let (a, b) = (ids[0], ids[1]);
        zone.set_peaceful(b, true);
        let world = BoxWorld::floor();
        for k in 0..RATE.ms_to_ticks(8_000) {
            let button = if k < 4 { buttons::PRIMARY } else { 0 };
            for (id, input) in [(a, press(0.0, button)), (b, press(180.0, 0))] {
                if let Some(p) = zone.player(id) {
                    let t = p.last_input_tick + p.queued_frames() as u32 + 1;
                    zone.queue_input(id, t, input, 0);
                }
            }
            zone.step(&world);
            let thrown = !zone.projectiles().is_empty() || !zone.areas().is_empty();
            if leaves && thrown && zone.player(a).is_some() {
                zone.remove_player(a);
            }
        }
        hurt(&zone, b)
    }

    /// Review RV11, finding 2: what a player threw goes with it when it leaves, and lands on
    /// nobody, a body at peace least of all.
    #[test]
    fn what_a_player_who_left_has_thrown_goes_with_it() {
        for leaves in [false, true] {
            assert_eq!(
                thrown("crossbow", 400.0, leaves),
                0,
                "a bolt, left {leaves}"
            );
            assert_eq!(
                thrown("arrow_rain", 200.0, leaves),
                0,
                "a rain, left {leaves}"
            );
        }
    }

    /// Review RV12, finding 7: what goes with a leaver is told gone (`ProjectileRemoved`,
    /// `AreaRemoved`), as what lands or runs out is, so the zone's books of live bolts and
    /// areas let it go; and so is what a dungeon made new clears (`clear_thrown`).
    #[test]
    fn what_goes_with_a_leaver_or_a_clearing_is_told_gone() {
        let pack = test_content::pack(RATE);
        for ability in ["crossbow", "arrow_rain"] {
            for clear in [false, true] {
                let thrower = Build {
                    primary: pack.find(ability).unwrap(),
                    secondary: pack.find("kick").unwrap(),
                    ..phase2_build(&pack)
                };
                let (mut zone, ids) = zone_of(vec![(thrower, Vec3::new(0.0, 0.0, Z), 0.0)]);
                let a = ids[0];
                let world = BoxWorld::floor();
                let mut k = 0;
                while zone.projectiles().is_empty() && zone.areas().is_empty() {
                    assert!(k < RATE.ms_to_ticks(4_000), "{ability}: nothing thrown");
                    feed(&mut zone, a, press(0.0, buttons::PRIMARY));
                    zone.step(&world);
                    k += 1;
                }
                let mut thrown: Vec<EntityId> = zone.projectiles().iter().map(|p| p.id).collect();
                thrown.extend(zone.areas().iter().map(|r| r.id));
                zone.events.clear();
                match clear {
                    true => zone.clear_thrown(),
                    false => drop(zone.remove_player(a)),
                }
                let told: Vec<EntityId> = (zone.events.iter())
                    .filter_map(|e| match *e {
                        ZoneEvent::ProjectileRemoved(id) | ZoneEvent::AreaRemoved(id) => Some(id),
                        _ => None,
                    })
                    .collect();
                assert_eq!(told, thrown, "{ability}, cleared {clear}");
                assert!(zone.projectiles().is_empty() && zone.areas().is_empty());
            }
        }
    }

    /// One frame more for a client's body, as a client sends them: the next number.
    fn feed(zone: &mut Zone, id: EntityId, input: Input) {
        if let Some(p) = zone.player(id) {
            let t = p.last_input_tick + p.queued_frames() as u32 + 1;
            zone.queue_input(id, t, input, 0);
        }
    }

    /// A healer's second move `ability` at a party mate 120 units off: (the healer at peace,
    /// the mate at peace, the healer's switch of 368) -> the mate had Regen at some tick.
    fn helped(ability: &str, primary: bool, peace: [bool; 2], spares: bool, ms: u32) -> bool {
        let pack = test_content::pack(RATE);
        let mut healer = phase2_build(&pack);
        match primary {
            true => healer.primary = pack.find(ability).unwrap(),
            false => healer.secondary = pack.find(ability).unwrap(),
        }
        let (mut zone, ids) = zone_of(vec![
            (healer, Vec3::new(0.0, 0.0, Z), 0.0),
            (phase2_build(&pack), Vec3::new(120.0, 0.0, Z), 180.0),
        ]);
        let (a, b) = (ids[0], ids[1]);
        zone.set_party(b, a);
        zone.set_peaceful(a, peace[0]);
        zone.set_peaceful(b, peace[1]);
        zone.set_spares(a, spares);
        let world = BoxWorld::floor();
        let button = if primary {
            buttons::PRIMARY
        } else {
            buttons::SECONDARY
        };
        let mut had = false;
        for k in 0..RATE.ms_to_ticks(ms) {
            feed(&mut zone, a, press(0.0, if k < 4 { button } else { 0 }));
            feed(&mut zone, b, press(180.0, 0));
            zone.step(&world);
            had |= zone.player(b).unwrap().mover.statuses.has(Status::Regen);
        }
        had
    }

    /// Review RV11: Mend (a gift) is no harm: it heals a mate at peace, and a mate of a healer
    /// at peace; with "No friendly fire" on too (2026-12-31: it passes over nobody, it goes
    /// to whom it is for).
    #[test]
    fn mend_heals_a_mate_at_peace() {
        let mended = |peace, spares| helped("mend", false, peace, spares, 1_500);
        assert!(mended([false, false], false), "at war, one party");
        assert!(mended([false, true], false), "the mate at peace");
        assert!(mended([true, false], false), "the healer at peace");
        assert!(mended([true, true], false), "two newcomers of one party");
        assert!(mended([false, false], true), "368's switch on");
    }

    /// Review RV11: a mate at peace in the Briar Patch is fed as the rest of the side is.
    #[test]
    fn a_briar_feeds_a_mate_at_peace() {
        let fed = |peace| helped("briar", true, peace, false, 4_000);
        assert!(fed([false, false]), "at war, one party");
        assert!(fed([false, true]), "the mate at peace");
        assert!(fed([true, true]), "two newcomers of one party");
    }

    /// Review RV11: a fight between a person and a squad's companion is strife: a body at
    /// peace fortifies neither of them, nor the companion's commander, who struck nobody
    /// (review RV12, finding 3).
    #[test]
    fn a_body_at_peace_hardens_no_squad_that_fights_a_person() {
        use crate::sim::test_content::status;
        use crate::vocab::StackRule;
        let pack = test_content::pack(RATE);
        let (mut zone, ids) = zone_of(vec![
            (phase2_build(&pack), Vec3::new(0.0, 0.0, Z), 0.0),
            (phase2_build(&pack), Vec3::new(400.0, 0.0, Z), 180.0),
            (phase2_build(&pack), Vec3::new(48.0, 200.0, Z), 180.0),
        ]);
        let (foe, commander, unbound) = (ids[0], ids[1], ids[2]);
        let lent = zone.add_body(
            test_content::phase2_sheet(RATE),
            Vec3::new(48.0, 0.0, Z),
            180.0,
            Driver::Mind,
        );
        zone.set_commander(lent, commander);
        zone.set_party(lent, commander);
        zone.set_peaceful(unbound, true);
        let world = BoxWorld::floor();
        for _ in 0..RATE.ms_to_ticks(2_000) {
            feed(&mut zone, foe, press(0.0, buttons::PRIMARY));
            feed(&mut zone, commander, press(180.0, 0));
            feed(&mut zone, unbound, press(180.0, 0));
            zone.drive(lent, press(180.0, buttons::PRIMARY));
            zone.step(&world);
        }
        assert!(hurt(&zone, foe) > 0 && hurt(&zone, lent) > 0, "they fight");
        let (now, dt) = (zone.tick, RATE.dt());
        assert!(zone.player(commander).unwrap().in_strife_lately(now, dt));
        for to in [lent, foe, commander] {
            let s = status(
                Status::Fortify,
                6000,
                0.2,
                StackRule::Refresh,
                1,
                StatusTarget::Hit,
                RATE,
            );
            zone.apply_status(to, unbound, &s);
            let has = zone.player(to).unwrap().mover.statuses.has(Status::Fortify);
            assert!(!has, "a body at peace fortifies {to} in that fight");
        }
    }

    /// Review RV12, finding 3: a bane that does no damage (the roar's Taunt, the Weaken area)
    /// laid between two players' bodies is strife for who laid it, as a blow is: a body at
    /// peace does not heal it; the one it was laid on is healed. (The bodies stand on the wild
    /// team, each its own party, as a wild zone's humans do: on one team a Taunt is refused
    /// by its own rule.)
    #[test]
    fn a_bane_with_no_damage_is_strife_for_who_laid_it() {
        use crate::sim::test_content::status;
        use crate::vocab::StackRule;
        for kind in [Status::Taunt, Status::Weaken] {
            let pack = test_content::pack(RATE);
            let mut zone = Zone::new(RATE, 7, Vec::new(), test_content::pack(RATE));
            let wild = crate::sim::TEAM_WILD;
            let mut body = |x: f32, y: f32, yaw: f32| {
                zone.add_player_at(phase2_build(&pack), wild, Vec3::new(x, y, Z), yaw)
            };
            let (bound, victim, unbound) = (
                body(0.0, 0.0, 0.0),
                body(48.0, 0.0, 180.0),
                body(48.0, 200.0, 180.0),
            );
            zone.set_peaceful(unbound, true);
            let magnitude = if kind == Status::Taunt { 1.0 } else { 0.25 };
            let bane = status(
                kind,
                4000,
                magnitude,
                StackRule::Refresh,
                1,
                StatusTarget::Area,
                RATE,
            );
            zone.apply_status(victim, bound, &bane);
            assert!(zone.player(victim).unwrap().mover.statuses.has(kind));
            let (now, dt) = (zone.tick, RATE.dt());
            assert!(zone.player(bound).unwrap().in_strife_lately(now, dt));
            let regen = status(
                Status::Regen,
                6000,
                2.0,
                StackRule::Refresh,
                1,
                StatusTarget::Hit,
                RATE,
            );
            zone.apply_status(bound, unbound, &regen);
            zone.apply_status(victim, unbound, &regen);
            let has = |id: EntityId| zone.player(id).unwrap().mover.statuses.has(Status::Regen);
            assert_eq!((has(bound), has(victim)), (false, true), "{kind:?}");
        }
    }

    /// Review RV11, finding 10: the help rule asks the one who struck, not the one struck: a
    /// newcomer heals a friend a bound player struck, and not the bound player.
    #[test]
    fn the_help_rule_asks_who_struck_not_who_was_struck() {
        use crate::sim::test_content::status;
        use crate::vocab::StackRule;
        let pack = test_content::pack(RATE);
        let (mut zone, ids) = zone_of(vec![
            (phase2_build(&pack), Vec3::new(0.0, 0.0, Z), 0.0),
            (phase2_build(&pack), Vec3::new(48.0, 0.0, Z), 180.0),
            (phase2_build(&pack), Vec3::new(48.0, 300.0, Z), 180.0),
        ]);
        let (bound, friend, newcomer) = (ids[0], ids[1], ids[2]);
        zone.set_peaceful(newcomer, true);
        let swing = [
            (bound, press(0.0, buttons::PRIMARY)),
            (friend, press(180.0, 0)),
        ];
        play(&mut zone, &swing, &swing, 12);
        assert!(hurt(&zone, friend) > 0, "struck");
        let regen = status(
            Status::Regen,
            6000,
            2.0,
            StackRule::Refresh,
            1,
            StatusTarget::Hit,
            RATE,
        );
        zone.apply_status(friend, newcomer, &regen);
        zone.apply_status(bound, newcomer, &regen);
        let has = |id: EntityId| zone.player(id).unwrap().mover.statuses.has(Status::Regen);
        assert_eq!((has(friend), has(bound)), (true, false));
    }

    /// Review RV11, finding 7: the look passes over what the bolt passes over, so a body at
    /// peace close in front does not turn a bolt from the foe behind it.
    #[test]
    fn a_body_at_peace_close_in_front_does_not_turn_a_bolt_from_the_foe_behind() {
        let pack = test_content::pack(RATE);
        // (where the third stands on the line, at peace) -> what the foe 700 units off took.
        let foe_took = |third: Option<f32>| {
            let bolt = Build {
                primary: pack.find("crossbow").unwrap(),
                secondary: pack.find("kick").unwrap(),
                ..phase2_build(&pack)
            };
            let (x, y) = match third {
                Some(x) => (x, 0.0),
                None => (60.0, 600.0),
            };
            let (mut zone, ids) = zone_of(vec![
                (bolt, Vec3::new(0.0, 0.0, Z), 0.0),
                (phase2_build(&pack), Vec3::new(x, y, Z), 0.0),
                (phase2_build(&pack), Vec3::new(700.0, 0.0, Z), 0.0),
            ]);
            let (a, third, foe) = (ids[0], ids[1], ids[2]);
            zone.set_peaceful(third, true);
            let world = BoxWorld::floor();
            for k in 0..RATE.ms_to_ticks(2_000) {
                let button = if k < 4 { buttons::PRIMARY } else { 0 };
                feed(&mut zone, a, press(0.0, button));
                feed(&mut zone, third, press(0.0, 0));
                feed(&mut zone, foe, press(0.0, 0));
                zone.step(&world);
            }
            hurt(&zone, foe)
        };
        assert!(foe_took(None) > 0, "nobody on the line: the bolt lands");
        assert!(foe_took(Some(350.0)) > 0, "one at peace half way: it lands");
        assert!(
            foe_took(Some(60.0)) > 0,
            "one at peace close in front: it lands"
        );
    }

    /// A cleanse is no harm (review RV8, finding 4): it washes a creature's venom off a
    /// party mate at war, at peace, and with the healer's "No friendly fire" on.
    #[test]
    fn a_cleanse_washes_at_war_at_peace_and_with_the_switch_on() {
        use crate::sim::test_content::status;
        use crate::vocab::StackRule;
        let pack = test_content::pack(RATE);
        // (peace on the mate, the healer's switch of 368) -> the venom is still on the mate.
        let venom_stays = |peace: bool, spares: bool| {
            let (mut zone, ids) = zone_of(vec![
                (phase2_build(&pack), Vec3::new(0.0, 0.0, Z), 0.0),
                (phase2_build(&pack), Vec3::new(60.0, 0.0, Z), 180.0),
                (phase2_build(&pack), Vec3::new(400.0, 0.0, Z), 180.0),
            ]);
            let (healer, mate, creature) = (ids[0], ids[1], ids[2]);
            zone.set_party(creature, 0);
            zone.set_party(mate, healer);
            zone.set_peaceful(mate, peace);
            zone.set_spares(healer, spares);
            let venom = status(
                Status::Venom,
                8000,
                2.0,
                StackRule::Refresh,
                1,
                StatusTarget::Hit,
                RATE,
            );
            zone.apply_status(mate, creature, &venom);
            assert!(zone.player(mate).unwrap().mover.statuses.has(Status::Venom));
            let wash = status(
                Status::Cleanse,
                0,
                0.0,
                StackRule::Refresh,
                1,
                StatusTarget::Allies,
                RATE,
            );
            zone.apply_status(mate, healer, &wash);
            zone.player(mate).unwrap().mover.statuses.has(Status::Venom)
        };
        assert!(
            !venom_stays(false, false),
            "at war, of one party: it washes"
        );
        assert!(!venom_stays(true, false), "at peace: it washes");
        assert!(!venom_stays(false, true), "with 368's switch on: it washes");
    }

    /// A session's body that has run no frame yet (RV10's finding 1, WORLD.md 16): a blow
    /// and an area's slow land nothing on it, a body walks through it; from its first frame
    /// on it is a body like any other. (Unsaid, `waits` is off: every other test.)
    #[test]
    fn a_body_not_yet_in_is_not_hurt_nor_slowed_and_is_walked_through() {
        let pack = test_content::pack(RATE);
        let mut stomp = pack.build("ironclad").unwrap().clone();
        stomp.secondary = pack.find("stomp").unwrap();
        for in_yet in [false, true] {
            // A blow and a stomp from 48 units.
            for (build, button) in [
                (phase2_build(&pack), buttons::PRIMARY),
                (stomp.clone(), buttons::SECONDARY),
            ] {
                let (mut zone, ids) = zone_of(vec![
                    (build, Vec3::new(0.0, 0.0, Z), 0.0),
                    (phase2_build(&pack), Vec3::new(48.0, 0.0, Z), 180.0),
                ]);
                let (a, b) = (ids[0], ids[1]);
                zone.set_waits(b, true);
                if in_yet {
                    let idle = [(b, press(180.0, 0))];
                    play(&mut zone, &idle, &idle, 10);
                }
                assert_eq!(zone.player(b).unwrap().waiting(), !in_yet);
                let idle = [(a, press(0.0, 0))];
                play(&mut zone, &[(a, press(0.0, button))], &idle, 28);
                let slowed = zone.player(b).unwrap().mover.statuses.has(Status::Slow);
                let touched = hurt(&zone, b) > 0 || slowed;
                assert_eq!(touched, in_yet, "in yet {in_yet}, button {button}");
            }
            // A walk forward from 64 units behind it.
            let (mut zone, ids) = zone_of(vec![
                (phase2_build(&pack), Vec3::new(-64.0, 0.0, Z), 0.0),
                (phase2_build(&pack), Vec3::new(48.0, 0.0, Z), 180.0),
            ]);
            let (a, b) = (ids[0], ids[1]);
            zone.set_waits(b, true);
            if in_yet {
                let idle = [(b, press(180.0, 0))];
                play(&mut zone, &idle, &idle, 10);
            }
            let walk = [(
                a,
                Input {
                    forward: 1.0,
                    ..press(0.0, 0)
                },
            )];
            play(&mut zone, &walk, &walk, 60);
            let x = zone.player(a).unwrap().mover.mv.origin.x;
            assert_eq!(x > 48.0, !in_yet, "in yet {in_yet}: walked to x {x}");
        }
    }
}
