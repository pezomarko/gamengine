//! The entity vocabulary: the data mirror of `docs/VOCABULARY.md`.
//!
//! Every ability in every genre compiles down to six server verbs with parameters. This module
//! holds the parameter types and their validation ranges. Resolution (who gets hit, when) lives
//! in [`crate::sim`]; nothing here has behaviour beyond validation.
//!
//! Keep this file and the document in lockstep. When they disagree, the document wins and the
//! code is wrong. With the `bitcode` feature every type here is wire-encodable, so a zone can
//! send its loaded content to clients verbatim (MATRIX.md 10).

use crate::tick::{Tick, TickRate};

/// Zone-local entity identifier.
pub type EntityId = u32;

/// Damage types (MATRIX.md 4.1 and 5): three physical kinds and five elements.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
#[repr(u8)]
pub enum DamageType {
    Slash = 0,
    Pierce = 1,
    Blunt = 2,
    Fire = 3,
    Water = 4,
    Grass = 5,
    Electric = 6,
    Ground = 7,
    Air = 8,
}

impl DamageType {
    pub const ALL: [DamageType; 9] = [
        DamageType::Slash,
        DamageType::Pierce,
        DamageType::Blunt,
        DamageType::Fire,
        DamageType::Water,
        DamageType::Grass,
        DamageType::Electric,
        DamageType::Ground,
        DamageType::Air,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            DamageType::Slash => "slash",
            DamageType::Pierce => "pierce",
            DamageType::Blunt => "blunt",
            DamageType::Fire => "fire",
            DamageType::Water => "water",
            DamageType::Grass => "grass",
            DamageType::Electric => "electric",
            DamageType::Ground => "ground",
            DamageType::Air => "air",
        }
    }
}

/// The initial status set (VOCABULARY.md 5.4, semantics in MATRIX.md 8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
#[repr(u8)]
pub enum Status {
    Slow = 0,
    Haste = 1,
    Root = 2,
    Bleed = 3,
    Burn = 4,
    Chill = 5,
    Shock = 6,
    Silence = 7,
    Stagger = 8,
    Fortify = 9,
    Weaken = 10,
    Expose = 11,
    Regen = 12,
    Stealth = 13,
    /// On the ground (MODES.md 4.5): no action, no guard, no movement; hits land in full.
    Knockdown = 14,
    /// Thrown into the air, then down: a knockdown with a lift at its start.
    Launched = 15,
    /// Taunted (MATRIX.md 8, 16): the body and its view are turned to the slot's `source`
    /// and held there while it lasts; a mind under it fights the source. A control.
    Taunt = 16,
    /// Damage dealt × (1 + m): Weaken the other way (SKILLS.md 3).
    Fury = 17,
    /// Instant, never stored: removes every dispellable status that is not a boon.
    Cleanse = 18,
    /// Instant, never stored: removes every dispellable boon.
    Dispel = 19,
    /// Damage a second, a layer each, that does not pass by itself in any fight's time: a
    /// shrine washes it off (START.md 5, the Antechamber), and so does a person's cleanse; a
    /// lent or hired companion's does not.
    Venom = 20,
}

impl Status {
    pub const ALL: [Status; 21] = [
        Status::Slow,
        Status::Haste,
        Status::Root,
        Status::Bleed,
        Status::Burn,
        Status::Chill,
        Status::Shock,
        Status::Silence,
        Status::Stagger,
        Status::Fortify,
        Status::Weaken,
        Status::Expose,
        Status::Regen,
        Status::Stealth,
        Status::Knockdown,
        Status::Launched,
        Status::Taunt,
        Status::Fury,
        Status::Cleanse,
        Status::Dispel,
        Status::Venom,
    ];

    pub const fn from_index(i: u8) -> Option<Status> {
        if (i as usize) < Self::ALL.len() {
            Some(Self::ALL[i as usize])
        } else {
            None
        }
    }

    pub const fn index(self) -> u8 {
        self as u8
    }

    pub const fn name(self) -> &'static str {
        match self {
            Status::Slow => "slow",
            Status::Haste => "haste",
            Status::Root => "root",
            Status::Bleed => "bleed",
            Status::Burn => "burn",
            Status::Chill => "chill",
            Status::Shock => "shock",
            Status::Silence => "silence",
            Status::Stagger => "stagger",
            Status::Fortify => "fortify",
            Status::Weaken => "weaken",
            Status::Expose => "expose",
            Status::Regen => "regen",
            Status::Stealth => "stealth",
            Status::Knockdown => "knockdown",
            Status::Launched => "launched",
            Status::Taunt => "taunt",
            Status::Fury => "fury",
            Status::Cleanse => "cleanse",
            Status::Dispel => "dispel",
            Status::Venom => "venom",
        }
    }

    /// Stagger and Shock durations are not scaled by the defender (MATRIX.md 8); venom has
    /// none to scale: it stays till it is washed off.
    pub const fn fixed_duration(self) -> bool {
        matches!(self, Status::Stagger | Status::Shock | Status::Venom)
    }

    /// It has no time of its own: it stays until it is washed off (START.md 5).
    pub const fn lingers(self) -> bool {
        matches!(self, Status::Venom)
    }

    /// The element whose status this is (GEAR.md 6, MATRIX.md 5): what a catalyst of that
    /// element puts on a blow, and what an armour's catalyst or a gem of it wards. Fire
    /// burns, Water chills, Electric shocks, Grass weakens, Ground slows, Air exposes.
    pub const fn element(self) -> Option<crate::matrix::Element> {
        use crate::matrix::Element;
        match self {
            Status::Burn => Some(Element::Fire),
            Status::Chill => Some(Element::Water),
            Status::Shock => Some(Element::Electric),
            Status::Weaken => Some(Element::Grass),
            Status::Slow => Some(Element::Ground),
            Status::Expose => Some(Element::Air),
            _ => None,
        }
    }

    /// A status by its content name (the lowercase of its variant), or `None`.
    pub fn parse(name: &str) -> Option<Status> {
        Some(match name {
            "slow" => Status::Slow,
            "haste" => Status::Haste,
            "root" => Status::Root,
            "bleed" => Status::Bleed,
            "burn" => Status::Burn,
            "chill" => Status::Chill,
            "shock" => Status::Shock,
            "silence" => Status::Silence,
            "stagger" => Status::Stagger,
            "fortify" => Status::Fortify,
            "weaken" => Status::Weaken,
            "expose" => Status::Expose,
            "regen" => Status::Regen,
            "stealth" => Status::Stealth,
            "knockdown" => Status::Knockdown,
            "launched" => Status::Launched,
            "taunt" => Status::Taunt,
            "fury" => Status::Fury,
            "cleanse" => Status::Cleanse,
            "dispel" => Status::Dispel,
            "venom" => Status::Venom,
            _ => return None,
        })
    }

    /// A control (MODES.md 4.5): the second within ten seconds lasts half, the third does
    /// nothing, and the body is then immune to this kind for ten seconds.
    pub const fn is_control(self) -> bool {
        matches!(
            self,
            Status::Knockdown | Status::Launched | Status::Root | Status::Taunt
        )
    }

    /// Good for whoever has it: what Dispel takes and Cleanse leaves.
    pub const fn is_boon(self) -> bool {
        matches!(
            self,
            Status::Haste | Status::Fortify | Status::Regen | Status::Stealth | Status::Fury
        )
    }

    /// Applied at once and never stored.
    pub const fn is_instant(self) -> bool {
        matches!(self, Status::Cleanse | Status::Dispel)
    }

    /// The body is on the ground: it cannot act, guard or move (MODES.md 4.5).
    pub const fn downs(self) -> bool {
        matches!(self, Status::Knockdown | Status::Launched)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct AbilityId(pub u16);

/// Archetype frames decide the hitbox capsule and the animation rig, never the mesh.
/// World collision uses [`crate::trace::Hull::Player`] for all of them standing, and
/// [`crate::trace::Hull::Crouch`] crouched.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ArchetypeFrame {
    Colossus,
    Striker,
    Caster,
    Infiltrator,
}

impl ArchetypeFrame {
    /// Hitbox capsule `(radius, height)` in world units, feet to top.
    pub const fn capsule(self) -> (f32, f32) {
        match self {
            ArchetypeFrame::Colossus => (18.0, 60.0),
            ArchetypeFrame::Striker => (14.0, 56.0),
            ArchetypeFrame::Caster => (13.0, 56.0),
            ArchetypeFrame::Infiltrator => (12.0, 52.0),
        }
    }
}

/// The game a character plays (MODES.md 2): chosen with the build, never switched in play.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum Mode {
    /// First person, a firearm in hand (MODES.md 3). "FPS" since 2026-10-20 (the gun
    /// mode before); a stored "gun" reads as it.
    #[cfg_attr(feature = "serde", serde(alias = "gun"))]
    Fps,
    /// Over the shoulder, free aim, chains and the dodge (MODES.md 4).
    #[default]
    Action,
    /// The orbit camera, a target, actions that walk into range (MODES.md 5).
    Rpg,
}

impl Mode {
    pub const ALL: [Mode; 3] = [Mode::Fps, Mode::Action, Mode::Rpg];

    pub const fn name(self) -> &'static str {
        match self {
            Mode::Fps => "fps",
            Mode::Action => "action",
            Mode::Rpg => "rpg",
        }
    }

    /// By its name; "gun", the FPS mode's name until 2026-10-20, is read too.
    pub fn from_name(s: &str) -> Option<Mode> {
        if s == "gun" {
            return Some(Mode::Fps);
        }
        Mode::ALL.into_iter().find(|m| m.name() == s)
    }

    /// Seen from behind the body (the action and RPG modes) or from its eyes (FPS).
    pub const fn third_person(self) -> bool {
        !matches!(self, Mode::Fps)
    }
}

/// Windup, active and recovery windows of a verb, in ticks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct Timing {
    pub windup: Tick,
    pub active: Tick,
    pub recovery: Tick,
}

impl Timing {
    pub const fn total(self) -> Tick {
        self.windup + self.active + self.recovery
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct Cost {
    pub stamina: u16,
    pub focus: u16,
    /// Per mille of the pool's maximum, on top (SKILLS.md 3).
    pub stamina_share: u16,
    pub focus_share: u16,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct Cooldown {
    pub ticks: Tick,
    /// Abilities sharing a group share the cooldown.
    pub group: Option<u8>,
}

/// Defence layers a damage packet ignores (the RPS "true bypasses" of PLAN.md 3.2).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct Bypass(pub u8);

impl Bypass {
    pub const NONE: Bypass = Bypass(0);
    pub const ARMOR: Bypass = Bypass(1);
    pub const MAGIC_SHIELD: Bypass = Bypass(2);
    pub const EVASION: Bypass = Bypass(4);

    pub const fn contains(self, other: Bypass) -> bool {
        self.0 & other.0 == other.0
    }

    pub const fn union(self, other: Bypass) -> Bypass {
        Bypass(self.0 | other.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct DamagePacket {
    pub amount: u16,
    pub dtype: DamageType,
    pub bypass: Bypass,
    /// Impulse applied along the hit direction, u/s.
    pub knockback: f32,
    /// Stagger build-up. Statuses decide the threshold.
    pub stagger: u8,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum Shape {
    Sphere { radius: f32 },
    Cylinder { radius: f32, height: f32 },
    Cone { length: f32, half_angle_deg: f32 },
    Box { half_extents: [f32; 3] },
}

impl Shape {
    /// Its largest extent from where it lies: what the wire says of an area (PROTOCOL.md
    /// 5) and what it is drawn to; a cone's is its length.
    pub fn extent(&self) -> f32 {
        match *self {
            Shape::Sphere { radius } | Shape::Cylinder { radius, .. } => radius,
            Shape::Cone { length, .. } => length,
            Shape::Box { half_extents } => half_extents.iter().cloned().fold(0.0, f32::max),
        }
    }
}

/// Where a verb is anchored.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum Origin {
    SelfFeet,
    SelfEyes,
    /// Offset in the actor's view frame (forward, right, up).
    Weapon {
        offset: [f32; 3],
    },
    Point([f32; 3]),
    /// Where the actor aims: the first body or world surface along the view ray within
    /// `range`, dropped to the ground (under a body: its feet). Nothing homes; an area placed
    /// here stays where it was put (VOCABULARY.md 4).
    Aim {
        range: f32,
    },
    /// The impact point of the projectile that triggered this effect.
    Impact,
    /// On the floor this far before the body, the way it faces: where the head of what it
    /// brings down lands (`sim::floor_ahead`).
    Ahead {
        distance: f32,
    },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum Falloff {
    #[default]
    None,
    Linear,
    InverseSquare,
}

/// Verb 1: a swing that hits every capsule in a wedge. Resolved with melee lag compensation.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct MeleeArc {
    pub reach: f32,
    pub arc_deg: f32,
    pub half_height: f32,
    pub timing: Timing,
    pub damage: DamagePacket,
    pub max_targets: u8,
    /// Damage multiplier per additional target (1.0 = full cleave).
    pub cleave_falloff: f32,
    pub parryable: bool,
    /// Ticks the attacker's animation freezes on hit.
    pub hit_stop: Tick,
    /// The magnet (MODES.md 4.2): at the swing's start the body turns up to this many
    /// degrees toward the nearest enemy within `reach × 1.5` that it can see. 0: none.
    pub assist_deg: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct Bounce {
    pub count: u8,
    pub restitution: f32,
}

/// Verb 2: everything ranged. Bolts, arrows, fireballs, thrown axes. Never hitscan, never homing.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct Projectile {
    pub speed: f32,
    pub gravity_scale: f32,
    pub radius: f32,
    pub lifetime: Tick,
    pub damage: DamagePacket,
    /// Entities passed through before stopping.
    pub pierce: u8,
    pub bounce: Bounce,
    /// Velocity fraction lost per second.
    pub drag: f32,
    pub spawn: Origin,
    /// Fraction of the shooter's velocity added at spawn.
    pub inherit_velocity: f32,
    pub spread_deg: f32,
    /// Projectiles per activation.
    pub count: u8,
    pub on_hit: Vec<Trigger>,
    pub on_expire: Vec<Trigger>,
}

impl Projectile {
    /// The bolt as the First Person style lets it go (MODES.md 15.1): from the eye, so that
    /// what the sight is on is what it meets (and near the eye as thin as the sight:
    /// [`crate::sim::aim::sight_radius`]). All the rest of it stays its own.
    pub fn along_the_sight(&mut self) {
        self.spawn = Origin::SelfEyes;
    }

    /// Whether it is a gift (VOCABULARY.md 5.2): all it carries is for the caster's side
    /// (`target = "allies"`) and it hurts nobody. It goes to the one of the side who is picked
    /// or aimed at, else the caster has what it carries at once; it never meets another body
    /// ([`crate::sim::gift`]).
    pub fn a_gift(&self) -> bool {
        self.damage.amount == 0
            && !self.on_hit.is_empty()
            && (self.on_hit.iter())
                .all(|t| matches!(t, Trigger::Status(s) if s.target == StatusTarget::Allies))
    }
}

/// What a projectile hit or expiry triggers (VOCABULARY.md 5.2): a status on the entity hit
/// (`target: Hit`) or on the shooter (`Actor`), or an area at the impact point.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum Trigger {
    Status(ApplyStatus),
    Area(AreaEffect),
}

/// Whom an area's damage hits, and whom its banes are laid on (VOCABULARY.md 5.3, `hurts`; the
/// banes since 2026-12-31). Its boons say for themselves whom they are for (`StatusTarget`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum Hurts {
    /// Everyone in it: the caster and the caster's side as well.
    #[default]
    Everyone,
    /// Those in it who are not of the caster's side: the side `StatusTarget::Allies` gives to,
    /// turned round.
    Foes,
}

/// Verb 3: a volume that pulses.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct AreaEffect {
    pub shape: Shape,
    pub origin: Origin,
    pub delay: Tick,
    /// 0 = a single instant pulse.
    pub duration: Tick,
    pub interval: Tick,
    pub damage: Option<DamagePacket>,
    /// Whom that damage hits and its banes are laid on, of those a pulse touches.
    pub hurts: Hurts,
    /// Statuses put on every entity a pulse touches (`target: Area`) or on the caster
    /// (`Actor`).
    pub effects: Vec<ApplyStatus>,
    pub falloff: Falloff,
    pub max_targets: u8,
    pub requires_los: bool,
    /// The caster is never a target (shockwaves from the caster's own feet). Default false:
    /// a fireball at your feet burns you.
    pub exclude_actor: bool,
}

impl AreaEffect {
    /// It hurts who stands in it: it deals damage, or puts a status on them that is not a
    /// boon. What a circle on the floor shows (PROTOCOL.md 5) and what a mind steps out of.
    pub fn harmful(&self) -> bool {
        self.damage.is_some_and(|d| d.amount > 0) || self.lays_a_bane()
    }

    fn lays_a_bane(&self) -> bool {
        self.effects.iter().any(|s| {
            s.target != StatusTarget::Actor && !s.status.is_boon() && s.status != Status::Cleanse
        })
    }

    /// Nothing it does harms the caster or the caster's side: its damage is for the foes
    /// alone, and its banes with it, or it does no harm at all.
    pub fn spares_its_side(&self) -> bool {
        self.hurts == Hurts::Foes || !self.harmful()
    }

    /// Whether it goes out from the body that lets it go (its feet, its eyes, its weapon),
    /// in the tick of its step: a breath, a burst round the feet. The body's own picture
    /// shows such a one on the tick its prediction lets it go (LOOK.md 13.14), as its own
    /// bolt; one that is aimed, struck by a bolt, or waits (`delay`) is the zone's to show.
    pub fn from_the_body(&self) -> bool {
        matches!(
            self.origin,
            Origin::SelfFeet | Origin::SelfEyes | Origin::Weapon { .. } | Origin::Ahead { .. }
        )
    }

    /// How far a target-action with it reaches (MODES.md 5.3): where it is aimed, or, of a
    /// cone or a box from the body itself, the shape's own length, so that the body turns to
    /// its target and need not walk up to it; of a round before the body, its
    /// far edge. `None`: it goes off all round the body or where something struck, and nothing
    /// of it aims.
    pub fn reach(&self) -> Option<f32> {
        match (self.origin, self.shape) {
            (Origin::Aim { range }, _) => Some(range),
            (Origin::SelfFeet | Origin::SelfEyes, Shape::Cone { length, .. }) => Some(length),
            // (A box stands along the map's axes: this much of it is there whatever way.)
            (
                Origin::SelfFeet | Origin::SelfEyes,
                Shape::Box {
                    half_extents: [x, y, _],
                },
            ) => Some(x.min(y)),
            (Origin::Ahead { distance }, shape) => Some(distance + shape.extent()),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum StackRule {
    #[default]
    Refresh,
    Extend,
    Independent,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum StatusTarget {
    #[default]
    Actor,
    Hit,
    Area,
    /// `Area`, but only those on the caster's side (the caster among them): a boon an area
    /// gives its own side whoever its packets hurt (`Hurts`: MATRIX.md 17's briar). On a bolt
    /// that hurts nobody: it goes to one of the side, else to the caster (`Projectile::a_gift`).
    Allies,
}

/// Verb 4: put a status on someone. `target` `Hit` means every entity the previous step of
/// the same ability hit (or the entity a projectile hit when nested in `on_hit`); `Area`
/// means every entity an enclosing `AreaEffect` pulse touched, `Allies` those of them on
/// the caster's side; `Actor` is the caster (VOCABULARY.md 5.4).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct ApplyStatus {
    pub status: Status,
    pub duration: Tick,
    pub magnitude: f32,
    pub max_stacks: u8,
    pub stacking: StackRule,
    pub target: StatusTarget,
    pub dispellable: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum MoveKind {
    Dash {
        speed: f32,
        duration: Tick,
    },
    Leap {
        forward: f32,
        up: f32,
    },
    Charge {
        speed: f32,
        duration: Tick,
        stop_on_hit: bool,
    },
    /// Line-of-sight and hull checked; never through walls.
    Blink {
        distance: f32,
    },
}

/// Verb 5: the actor moves itself. Predicted on the client.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct MoveSelf {
    pub kind: MoveKind,
    pub cancelable: bool,
    pub keep_friction: bool,
    /// Invulnerability ticks. Default 0: dodging is positional, not a free pass.
    pub iframes: Tick,
    /// May cut another ability's recovery short (MODES.md 4.4): pressed while a script is
    /// past its active window, it ends that script and starts.
    pub cancel_recovery: bool,
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Block {
    pub arc_deg: f32,
    /// 0..1 damage removed.
    pub mitigation: f32,
    pub stamina_per_hit: u16,
    pub stops_projectiles: bool,
    pub move_speed_scale: f32,
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct Parry {
    pub arc_deg: f32,
    pub window: Tick,
    pub whiff_recovery: Tick,
    pub on_success: Vec<Riposte>,
}

/// What a successful parry does to the attacker (VOCABULARY.md 5.6): a status, or a swing
/// from the defender.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum Riposte {
    Status(ApplyStatus),
    Swing(MeleeArc),
}

/// Verb 6: block or parry.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum Guard {
    Block(Block),
    Parry(Parry),
}

/// The six verbs. Effects triggered by another verb (a projectile hit, an area pulse, a parry)
/// are typed lists of the verbs allowed there ([`Trigger`], [`ApplyStatus`], [`Riposte`]), so
/// the vocabulary is composable, non-recursive and wire-encodable.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum Verb {
    MeleeArc(MeleeArc),
    Projectile(Projectile),
    AreaEffect(AreaEffect),
    ApplyStatus(ApplyStatus),
    MoveSelf(MoveSelf),
    Guard(Guard),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum Interrupt {
    #[default]
    Never,
    OnDamage,
    OnStagger,
}

/// A verb scheduled at a tick offset from activation.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct Step {
    pub at: Tick,
    pub verb: Verb,
}

/// The next stage of a chain (MODES.md 4.3): while this ability's recovery runs and for
/// `window` ticks after it ends, the same slot plays `next` instead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct Chain {
    /// The pack's index of the next stage.
    pub next: u16,
    pub window: Tick,
}

/// How a firearm fires (MODES.md 3.2).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum FireMode {
    /// Held: a shot every cycle.
    Auto,
    /// A click a shot.
    #[default]
    Semi,
    /// A click a shot, the action worked for the cycle; no shot faster than a walk.
    Bolt,
}

/// The cone a firearm's bolt is rolled in, in degrees (MODES.md 3.4).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct Cone {
    pub stand: f32,
    pub crouch: f32,
    /// The stance's base while the scope is up (MODES.md 3.4): content gives it, or a
    /// quarter of `stand` (`sim::SCOPED_CONE`).
    pub scoped: f32,
    /// The move's share past a walk (MODES.md 3.4): nothing up to half the body's speed,
    /// all of it from four fifths.
    pub moving: f32,
    pub air: f32,
    /// The spray's share: this much on the fourth shot within `recover` of the last,
    /// growing with the square of the count to four times it by the eighth.
    pub shot: f32,
    /// The spray forgets itself this long after a shot.
    pub recover: Tick,
}

/// A firearm (MODES.md 3.2): the magazine, the reload, the cycle, the recoil pattern and
/// the cone of the primary that carries it. Its steps launch bolts as any ranged ability's.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct Firearm {
    pub magazine: u8,
    /// The stack the reserve is drawn from (MODES.md 11.2): the key of a `stack` template
    /// of items.toml. The rounds carried are that stack's quantity, read by the zone from
    /// the inventory; empty: no stack, the magazine is issued full once and that is all.
    pub ammo: String,
    pub reload: Tick,
    /// Ticks between two shots; the ability's cooldown is this.
    pub cycle: Tick,
    pub fire: FireMode,
    /// The multiplier for a bolt that enters the head band (MODES.md 3.5).
    pub headshot: f32,
    /// 0: no scope; else the zoom (2 or 4).
    pub scope: u8,
    /// The kick after the n-th shot of a spray, (yaw, pitch) in degrees, cumulative; past
    /// the end the last repeats; the index resets after `cone.recover` without a shot.
    pub recoil: Vec<(f32, f32)>,
    pub cone: Cone,
}

impl Firearm {
    /// The pattern's pair after the n-th shot (0-based) of a spray: the view's punch.
    pub fn kick(&self, index: u8) -> (f32, f32) {
        match self.recoil.last() {
            None => (0.0, 0.0),
            Some(last) => *self.recoil.get(index as usize).unwrap_or(last),
        }
    }

    /// Where the pattern has turned the gun before the n-th shot (MODES.md 3.3): nothing
    /// for the first shot of a spray, which flies where the crosshair is; the pair after
    /// the shot before for the rest.
    pub fn turn(&self, index: u8) -> (f32, f32) {
        match index {
            0 => (0.0, 0.0),
            n => self.kick(n - 1),
        }
    }
}

/// An ability is a timed script of verbs. There is no ability-specific server code.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct Ability {
    pub id: AbilityId,
    pub name: String,
    pub cost: Cost,
    pub cooldown: Cooldown,
    pub steps: Vec<Step>,
    /// Movement speed multiplier while the script runs.
    pub move_scale: f32,
    pub interrupt: Interrupt,
    /// The next stage (MODES.md 4.3), if the ability is the start or a middle of a chain.
    pub chain: Option<Chain>,
    /// A firearm's numbers (MODES.md 3.2), on a gun.
    pub firearm: Option<Firearm>,
    /// GEAR.md 7: a heavy blow (the two-handers). Blocked, it costs the blocker twice the
    /// guard's stamina; once begun, a stagger does not stop it.
    pub heavy: bool,
    /// GEAR.md 7: the stack a shot of this (a bow's arrow) draws one of, by its template key;
    /// empty for none. A firearm's is `firearm.ammo`; `ammo_stack` reads either.
    pub ammo: String,
    /// How far a target-action reaches (MODES.md 5.3): a melee arc's reach, a bolt's
    /// range as content gives it, an area's (`AreaEffect::reach`); 0 when nothing of this
    /// ability aims.
    pub range: f32,
    /// How long the script goes on after its last step (VOCABULARY.md 6): the body is
    /// held in what it did, at `move_scale`, turned to its target, and nothing else
    /// starts. Past the script's commit, so a stagger ends it and a dash that cuts
    /// recoveries cuts it, as a melee arc's recovery. 0 for most.
    pub recovery: Tick,
}

/// Validation limits (VOCABULARY.md section 11). Content outside these ranges fails to load.
impl Ability {
    /// Whether it shoots (GEAR.md 5.1): a firearm, or any step that launches a bolt (the
    /// crossbow, the bow, a wand's or a staff's bolt). What an FPS build's hands take.
    pub fn shoots(&self) -> bool {
        self.firearm.is_some()
            || self
                .steps
                .iter()
                .any(|s| matches!(s.verb, Verb::Projectile(_)))
    }

    /// Whether all it does lands on its caster alone: every step a status on him. Such a one
    /// has nobody to aim at (MODES.md 5.3).
    pub fn on_the_caster_alone(&self) -> bool {
        let his = |v: &Verb| matches!(v, Verb::ApplyStatus(st) if st.target == StatusTarget::Actor);
        !self.steps.is_empty() && self.steps.iter().all(|s| his(&s.verb))
    }

    /// The stack a shot draws on (GEAR.md 7, MODES.md 11.2): a firearm's `ammo`, else the
    /// ability's own; `None` for neither.
    pub fn ammo_stack(&self) -> Option<&str> {
        let key = match &self.firearm {
            Some(f) => f.ammo.as_str(),
            None => self.ammo.as_str(),
        };
        (!key.is_empty()).then_some(key)
    }
}

pub mod limits {
    pub const MAX_MELEE_REACH: f32 = 160.0;
    /// A bullet (MODES.md 3.6) is a bolt at 20,000 u/s: swept per tick as every bolt is.
    pub const MAX_PROJECTILE_SPEED: f32 = 20000.0;
    pub const MAX_PROJECTILE_LIFETIME_S: f32 = 20.0;
    pub const MAX_AREA_RADIUS: f32 = 512.0;
    pub const MAX_DASH_SPEED: f32 = 1600.0;
    pub const MAX_BLINK_DISTANCE: f32 = 384.0;
    pub const MAX_SCRIPT_S: f32 = 10.0;
    /// An ability's own recovery after its last step.
    pub const MAX_RECOVERY_S: f32 = 2.0;
    pub const MAX_AIM_RANGE: f32 = 1024.0;
    /// A target-action's reach (MODES.md 5.3).
    pub const MAX_RANGE: f32 = 4096.0;
    pub const MAX_ASSIST_DEG: f32 = 90.0;
    pub const MAX_CHAIN_WINDOW_S: f32 = 2.0;
    pub const MAX_MAGAZINE: u8 = 100;
    /// A content key named by another (a firearm's `ammo`): the hub's item templates
    /// are at most this long too.
    pub const MAX_KEY_LEN: usize = 48;
    pub const MAX_RELOAD_S: f32 = 6.0;
    pub const MIN_CYCLE_S: f32 = 0.05;
    pub const MAX_CYCLE_S: f32 = 3.0;
    pub const MAX_HEADSHOT: f32 = 5.0;
    pub const MAX_RECOIL_PAIRS: usize = 32;
    pub const MAX_KICK_DEG: f32 = 6.0;
    pub const MAX_CONE_DEG: f32 = 15.0;
    pub const MIN_RECOVER_S: f32 = 0.1;
    pub const MAX_RECOVER_S: f32 = 2.0;
}

#[derive(Debug, PartialEq, Eq)]
pub struct VocabError {
    pub ability: AbilityId,
    pub reason: &'static str,
}

impl core::fmt::Display for VocabError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "ability {}: {}", self.ability.0, self.reason)
    }
}

impl core::error::Error for VocabError {}

impl Ability {
    /// Check every parameter against `limits` for the given zone tick rate.
    pub fn validate(&self, rate: TickRate) -> Result<(), VocabError> {
        let err = |reason| VocabError {
            ability: self.id,
            reason,
        };
        let max_ticks = |seconds: f32| (seconds * rate.hz() as f32) as Tick;
        if self.steps.is_empty() {
            return Err(err("ability has no steps"));
        }
        if self
            .steps
            .iter()
            .any(|s| s.at > max_ticks(limits::MAX_SCRIPT_S))
        {
            return Err(err("step scheduled past the script limit"));
        }
        if self.recovery > max_ticks(limits::MAX_RECOVERY_S) {
            return Err(err("recovery past 2 s"));
        }
        if !(0.0..=1.0).contains(&self.move_scale) {
            return Err(err("move_scale outside 0..=1"));
        }
        if !(0.0..=limits::MAX_RANGE).contains(&self.range) {
            return Err(err("range outside 0..=4096"));
        }
        if let Some(c) = self.chain
            && c.window > max_ticks(limits::MAX_CHAIN_WINDOW_S)
        {
            return Err(err("chain window past 2 s"));
        }
        if let Some(f) = &self.firearm {
            if !(1..=limits::MAX_MAGAZINE).contains(&f.magazine) {
                return Err(err("magazine outside 1..=100"));
            }
            if f.ammo.len() > limits::MAX_KEY_LEN {
                return Err(err("ammo key past 48 characters"));
            }
            if f.reload == 0 || f.reload > max_ticks(limits::MAX_RELOAD_S) {
                return Err(err("reload outside a tick..=6 s"));
            }
            if f.cycle < max_ticks(limits::MIN_CYCLE_S).max(1)
                || f.cycle > max_ticks(limits::MAX_CYCLE_S)
            {
                return Err(err("cycle outside 50 ms..=3 s"));
            }
            if !(1.0..=limits::MAX_HEADSHOT).contains(&f.headshot) {
                return Err(err("headshot outside 1..=5"));
            }
            if !matches!(f.scope, 0 | 2 | 4) {
                return Err(err("scope is 0, 2 or 4"));
            }
            if f.recoil.len() > limits::MAX_RECOIL_PAIRS
                || f.recoil
                    .iter()
                    .any(|(y, p)| y.abs() > limits::MAX_KICK_DEG || p.abs() > limits::MAX_KICK_DEG)
            {
                return Err(err("recoil: at most 32 pairs within 6 degrees"));
            }
            let c = &f.cone;
            if [c.stand, c.crouch, c.scoped, c.moving, c.air, c.shot]
                .iter()
                .any(|d| !(0.0..=limits::MAX_CONE_DEG).contains(d))
            {
                return Err(err("cone outside 0..=15 degrees"));
            }
            if c.recover < max_ticks(limits::MIN_RECOVER_S).max(1)
                || c.recover > max_ticks(limits::MAX_RECOVER_S)
            {
                return Err(err("cone recover outside 100 ms..=2 s"));
            }
            if !self
                .steps
                .iter()
                .any(|s| matches!(s.verb, Verb::Projectile(_)))
            {
                return Err(err("a firearm's steps launch a bolt"));
            }
        }
        for step in &self.steps {
            validate_verb(&step.verb, rate, &err)?;
        }
        Ok(())
    }
}

fn validate_verb(
    verb: &Verb,
    rate: TickRate,
    err: &dyn Fn(&'static str) -> VocabError,
) -> Result<(), VocabError> {
    let max_ticks = |seconds: f32| (seconds * rate.hz() as f32) as Tick;
    match verb {
        Verb::MeleeArc(m) => {
            if !(0.0..=limits::MAX_MELEE_REACH).contains(&m.reach) {
                return Err(err("melee reach out of range"));
            }
            if !(0.0..=limits::MAX_ASSIST_DEG).contains(&m.assist_deg) {
                return Err(err("assist outside 0..=90 degrees"));
            }
            if !(0.0..=360.0).contains(&m.arc_deg) {
                return Err(err("melee arc out of range"));
            }
            if m.timing.active == 0 {
                return Err(err("melee arc needs an active window"));
            }
            if m.max_targets == 0 {
                return Err(err("melee arc needs max_targets >= 1"));
            }
        }
        Verb::Projectile(p) => {
            if !(1.0..=limits::MAX_PROJECTILE_SPEED).contains(&p.speed) {
                return Err(err("projectile speed out of range"));
            }
            if p.lifetime == 0 || p.lifetime > max_ticks(limits::MAX_PROJECTILE_LIFETIME_S) {
                return Err(err("projectile lifetime out of range"));
            }
            if p.count == 0 {
                return Err(err("projectile count must be >= 1"));
            }
            if p.radius < 0.0 {
                return Err(err("projectile radius negative"));
            }
            if matches!(
                p.spawn,
                Origin::Aim { .. } | Origin::Impact | Origin::Ahead { .. }
            ) {
                return Err(err(
                    "a projectile spawns at the actor, not at an aim or impact",
                ));
            }
            for t in p.on_hit.iter().chain(&p.on_expire) {
                match t {
                    Trigger::Status(st) => validate_verb(&Verb::ApplyStatus(*st), rate, err)?,
                    Trigger::Area(a) => validate_verb(&Verb::AreaEffect(a.clone()), rate, err)?,
                }
            }
        }
        Verb::AreaEffect(a) => {
            let radius = match a.shape {
                Shape::Sphere { radius } | Shape::Cylinder { radius, .. } => radius,
                Shape::Cone { length, .. } => length,
                Shape::Box { half_extents } => half_extents.iter().cloned().fold(0.0, f32::max),
            };
            if !(0.0..=limits::MAX_AREA_RADIUS).contains(&radius) {
                return Err(err("area radius out of range"));
            }
            if a.duration > 0 && a.interval == 0 {
                return Err(err("persistent area needs an interval"));
            }
            if let Origin::Aim { range } = a.origin
                && !(1.0..=limits::MAX_AIM_RANGE).contains(&range)
            {
                return Err(err("aim range out of range"));
            }
            if let Origin::Ahead { distance } = a.origin
                && !(0.0..=limits::MAX_MELEE_REACH).contains(&distance)
            {
                return Err(err("distance ahead outside 0..=160"));
            }
            if a.damage.is_none() && a.effects.is_empty() {
                return Err(err("area effect does nothing"));
            }
            if a.delay > max_ticks(limits::MAX_SCRIPT_S)
                || a.duration > max_ticks(limits::MAX_SCRIPT_S)
            {
                return Err(err("area effect delay or duration past the script limit"));
            }
            for st in &a.effects {
                validate_verb(&Verb::ApplyStatus(*st), rate, err)?;
            }
        }
        Verb::ApplyStatus(s) => {
            if s.duration == 0 && !s.status.is_instant() {
                return Err(err("status duration must be >= 1 tick"));
            }
            if s.max_stacks == 0 {
                return Err(err("status max_stacks must be >= 1"));
            }
        }
        Verb::MoveSelf(m) => match m.kind {
            MoveKind::Dash { speed, duration }
            | MoveKind::Charge {
                speed, duration, ..
            } => {
                if !(0.0..=limits::MAX_DASH_SPEED).contains(&speed) || duration == 0 {
                    return Err(err("dash/charge speed or duration out of range"));
                }
            }
            MoveKind::Leap { forward, up } => {
                if forward.abs() > limits::MAX_DASH_SPEED || up.abs() > limits::MAX_DASH_SPEED {
                    return Err(err("leap impulse out of range"));
                }
            }
            MoveKind::Blink { distance } => {
                if !(0.0..=limits::MAX_BLINK_DISTANCE).contains(&distance) {
                    return Err(err("blink distance out of range"));
                }
            }
        },
        Verb::Guard(Guard::Block(b)) => {
            if !(0.0..=1.0).contains(&b.mitigation) || !(0.0..=360.0).contains(&b.arc_deg) {
                return Err(err("block mitigation or arc out of range"));
            }
        }
        Verb::Guard(Guard::Parry(p)) => {
            if p.window == 0 || !(0.0..=360.0).contains(&p.arc_deg) {
                return Err(err("parry window or arc out of range"));
            }
            for r in &p.on_success {
                match r {
                    Riposte::Status(st) => validate_verb(&Verb::ApplyStatus(*st), rate, err)?,
                    Riposte::Swing(arc) => validate_verb(&Verb::MeleeArc(arc.clone()), rate, err)?,
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bolt() -> Verb {
        Verb::Projectile(Projectile {
            speed: 2400.0,
            gravity_scale: 0.4,
            radius: 1.0,
            lifetime: TickRate::COMBAT.ms_to_ticks(3000),
            damage: DamagePacket {
                amount: 45,
                dtype: DamageType::Pierce,
                bypass: Bypass::NONE,
                knockback: 80.0,
                stagger: 10,
            },
            pierce: 0,
            bounce: Bounce::default(),
            drag: 0.0,
            spawn: Origin::Weapon {
                offset: [16.0, 4.0, -2.0],
            },
            inherit_velocity: 0.0,
            spread_deg: 0.25,
            count: 1,
            on_hit: vec![],
            on_expire: vec![],
        })
    }

    #[test]
    fn crossbow_shot_validates() {
        let rate = TickRate::COMBAT;
        let ability = Ability {
            id: AbilityId(1),
            name: "Crossbow shot".into(),
            cost: Cost::default(),
            cooldown: Cooldown {
                ticks: rate.ms_to_ticks(1800),
                group: None,
            },
            steps: vec![Step {
                at: rate.ms_to_ticks(120),
                verb: bolt(),
            }],
            move_scale: 0.6,
            interrupt: Interrupt::OnStagger,
            chain: None,
            firearm: None,
            heavy: false,
            ammo: String::new(),
            range: 0.0,
            recovery: 0,
        };
        assert_eq!(ability.validate(rate), Ok(()));
        // Its own recovery (section 6): to 2 s.
        let held = |ms| Ability {
            recovery: rate.ms_to_ticks(ms),
            ..ability.clone()
        };
        assert_eq!(held(2000).validate(rate), Ok(()));
        assert_eq!(
            held(2100).validate(rate).unwrap_err().reason,
            "recovery past 2 s"
        );
    }

    #[test]
    fn hitscan_speeds_are_rejected() {
        let rate = TickRate::COMBAT;
        let Verb::Projectile(mut p) = bolt() else {
            unreachable!()
        };
        p.speed = 1.0e6;
        let ability = Ability {
            id: AbilityId(2),
            name: "Laser".into(),
            cost: Cost::default(),
            cooldown: Cooldown::default(),
            steps: vec![Step {
                at: 0,
                verb: Verb::Projectile(p),
            }],
            move_scale: 1.0,
            interrupt: Interrupt::Never,
            chain: None,
            firearm: None,
            heavy: false,
            ammo: String::new(),
            range: 0.0,
            recovery: 0,
        };
        assert_eq!(
            ability.validate(rate),
            Err(VocabError {
                ability: AbilityId(2),
                reason: "projectile speed out of range"
            })
        );
    }

    #[test]
    fn nested_effects_are_validated() {
        let rate = TickRate::COMBAT;
        let bad_status = Trigger::Status(ApplyStatus {
            status: Status::Bleed,
            duration: 0,
            magnitude: 0.3,
            max_stacks: 1,
            stacking: StackRule::Refresh,
            target: StatusTarget::Hit,
            dispellable: true,
        });
        let Verb::Projectile(mut p) = bolt() else {
            unreachable!()
        };
        p.on_hit.push(bad_status);
        let ability = Ability {
            id: AbilityId(3),
            name: "Poison bolt".into(),
            cost: Cost::default(),
            cooldown: Cooldown::default(),
            steps: vec![Step {
                at: 0,
                verb: Verb::Projectile(p),
            }],
            move_scale: 1.0,
            interrupt: Interrupt::Never,
            chain: None,
            firearm: None,
            heavy: false,
            ammo: String::new(),
            range: 0.0,
            recovery: 0,
        };
        assert!(ability.validate(rate).is_err());
    }

    #[test]
    fn bypass_flags_compose() {
        let b = Bypass::ARMOR.union(Bypass::EVASION);
        assert!(b.contains(Bypass::ARMOR));
        assert!(!b.contains(Bypass::MAGIC_SHIELD));
    }
}
