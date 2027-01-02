//! The predicted part of a player: abilities, guard, statuses and movement for one tick.
//! Runs identically on the client (prediction) and the server (authority).

use glam::Vec3;

use crate::build::Sheet;
use crate::collide::{Aabb, sweep_box};
use crate::geom::Capsule;
use crate::matrix::{Derived, EVADING_GRACE_TICKS};
use crate::movement::{
    MoveInput, MoveVars, PlayerState, categorize_position, player_move, yaw_vectors,
};
use crate::sim::{
    BAR_CELLS, COMMAND_EXIT_MS, KIT_USE_MS, MAX_ABILITIES, REGEN_PAUSE_MS, REST_MS, STAND_MS,
    tick_delta,
};
use crate::status::Statuses;
use crate::tick::{Tick, ms_ticks};
use crate::trace::{CollisionWorld, Hull, Trace};
use crate::vocab::{
    Ability, ArchetypeFrame, FireMode, Guard, MeleeArc, Mode, MoveKind, StatusTarget, Verb,
};

/// Button bits (PROTOCOL.md 4). Movement direction is in the axes, not here.
pub mod buttons {
    pub const JUMP: u16 = 1 << 0;
    pub const CROUCH: u16 = 1 << 1;
    pub const PRIMARY: u16 = 1 << 2;
    pub const SECONDARY: u16 = 1 << 3;
    pub const GUARD: u16 = 1 << 4;
    pub const ABILITY1: u16 = 1 << 5;
    pub const ABILITY2: u16 = 1 << 6;
    pub const ABILITY3: u16 = 1 << 7;
    pub const ABILITY4: u16 = 1 << 8;
    /// Pressed: sit down, or stand up (SKILLS.md 2).
    pub const SIT: u16 = 1 << 9;
    pub const VIEWPORT: u16 = 1 << 10;
    /// Held: the command stance (COMPANIONS.md 5.1).
    pub const COMMAND: u16 = 1 << 11;
    /// Pressed: reload the firearm in hand (MODES.md 3.2).
    pub const RELOAD: u16 = 1 << 12;
    /// Held: the scope is up (MODES.md 3.2), on a firearm that has one.
    pub const SCOPE: u16 = 1 << 13;
    /// Pressed: use a kit (MODES.md 11.3), in every mode.
    pub const USE: u16 = 1 << 14;
    /// Bit 15 must be zero on the wire.
    pub const RESERVED: u16 = 0x8000;
}

/// Animation states carried in snapshots (`anim`). Cosmetic; the client never simulates them.
pub mod anim {
    pub const IDLE: u8 = 0;
    pub const RUN: u8 = 1;
    pub const AIR: u8 = 2;
    pub const WINDUP: u8 = 3;
    pub const SWING: u8 = 4;
    pub const RECOVER: u8 = 5;
    pub const DASH: u8 = 6;
    pub const DEAD: u8 = 7;
    pub const GUARD: u8 = 8;
    pub const PARRY: u8 = 9;
    pub const CAST: u8 = 10;
    pub const STAGGER: u8 = 11;
    /// In the command stance: everyone sees a commander is at it (COMPANIONS.md 5.1).
    pub const COMMAND: u8 = 12;
    /// On the ground, knocked down or launched (MODES.md 4.5).
    pub const DOWN: u8 = 13;
    /// Working the firearm's reload (MODES.md 3.2).
    pub const RELOAD: u8 = 14;
    /// Using a kit (MODES.md 11.3): the weapon lowered, the hands at the body.
    pub const USE: u8 = 15;
    /// Sitting (SKILLS.md 2).
    pub const SIT: u8 = 16;
    /// Getting up from it, for the `STAND_MS` that takes: still seated in every rule
    /// ([`sits`]), and seen to rise by everybody.
    pub const RISE: u8 = 17;
    /// On the knees (LOOK.md 13.14). Only the zone says it: a scene names it for its cast
    /// (the rite), and the director holds a person whose row `kneels` in it (docs/WORLD.md
    /// 16). Whoever sits down at an altar by himself rests (`SIT`).
    pub const KNEEL: u8 = 18;

    /// A body the rules hold to be seated: down, or not yet up.
    pub fn sits(state: u8) -> bool {
        matches!(state, SIT | RISE | KNEEL)
    }

    /// The stances of a running script: the ones a body's `acting` ability goes with.
    pub fn acts(state: u8) -> bool {
        matches!(state, WINDUP | SWING | RECOVER | CAST)
    }
}

/// Marker for "no cast animation" lookups.
pub const CAST_ANIM_NONE: u8 = 0xff;

/// One tick of input in simulation units (dequantized from the wire frame).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Input {
    pub buttons: u16,
    pub yaw: f32,
    pub pitch: f32,
    pub forward: f32,
    pub side: f32,
    /// Ability slot activated this tick (1-based), 0 = none.
    pub ability: u8,
    /// The weapon in hand of a gun build (MODES.md 3.7): 0 the primary, 1 the secondary,
    /// 2 the knife. Other modes ignore it.
    pub held: u8,
    /// The body an activation this tick is aimed at (MODES.md 5.3); 0 = none.
    pub target: u32,
    /// The item cell a press of `USE` this tick uses (LOOK.md 3.2, MODES.md 11.3):
    /// 1-based, 0 = none (a `USE` without a cell is the first cell's, the kit's by
    /// default).
    pub use_slot: u8,
}

/// A body near the mover, as the magnet (MODES.md 4.2) and a target-action (5.3) read it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nearby {
    pub id: u32,
    pub centre: Vec3,
    pub bounds: Aabb,
    pub velocity: Vec3,
    pub team: u8,
    pub party: u32,
    pub unhurt: bool,
}

pub fn other_side(mine: (u8, u32), its: (u8, u32)) -> bool {
    its.0 != mine.0 || (its.0 == crate::sim::TEAM_WILD && its.1 != mine.1)
}

/// What the mover sees of the others this tick: the living bodies, and the mover's own
/// team and party to tell an enemy from a friend (an enemy is on another team, or, in the
/// wild where everybody is on one, in another party; one that nothing hurts is nobody's).
#[derive(Clone, Copy, Debug)]
pub struct Company<'a> {
    pub bodies: &'a [Nearby],
    pub team: u8,
    pub party: u32,
    pub camera_frames: bool,
}

impl Company<'_> {
    pub const NONE: Company<'static> = Company {
        bodies: &[],
        team: 0,
        party: 0,
        camera_frames: false,
    };

    pub fn is_enemy(&self, b: &Nearby) -> bool {
        !b.unhurt && other_side((self.team, self.party), (b.team, b.party))
    }

    pub fn find(&self, id: u32) -> Option<&Nearby> {
        self.bodies.iter().find(|b| b.id == id)
    }
}

/// A firearm's state in a hand (MODES.md 3.2), predicted like everything of the mover.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GunState {
    pub magazine: u8,
    pub reserve: u16,
    /// A reload under way ends at this frame tick.
    pub reload_until: Option<Tick>,
    /// The last shot's frame tick, and the index of the next shot in the spray.
    pub last_shot: Tick,
    pub spray: u8,
}

/// A running ability script.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Script {
    pub ability: u8,
    pub started: Tick,
    pub next_step: u8,
    pub ends: Tick,
    /// A firearm's: the index of this shot in its spray (MODES.md 3.3).
    pub shot: u8,
    /// The body the activation was aimed at (MODES.md 5.3); 0 = none.
    pub target: u32,
}

/// An active `MoveSelf::Dash` or `Charge`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dash {
    pub dir: Vec3,
    pub speed: f32,
    pub until: Tick,
    /// Charge: ends when the way is blocked.
    pub stop_on_hit: bool,
}

/// Guard state (VOCABULARY.md 5.6). Times are frame ticks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuardState {
    #[default]
    None,
    /// Block held.
    Block,
    /// Parry window open until the tick.
    Parry { until: Tick },
    /// Missed parry: recovering until the tick, no actions.
    Whiff { until: Tick },
}

/// Everything the client predicts for its own entity. Plain `Copy` data so a prediction ring
/// can store one per tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mover {
    pub mv: PlayerState,
    pub yaw: f32,
    pub pitch: f32,
    pub stamina: f32,
    pub focus: f32,
    pub buttons_prev: u16,
    pub script: Option<Script>,
    /// Tick at which each slot is ready again.
    pub cooldowns: [Tick; MAX_ABILITIES],
    /// Abilities that left the kit while cooling (`AbilityId`, ready at): a swap back finds
    /// them as they were (SKILLS.md 4). Id 0 is an empty place.
    pub away: [(u16, Tick); 4],
    pub dash: Option<Dash>,
    pub guard: GuardState,
    pub statuses: Statuses,
    /// Evading (MATRIX.md 6) until this frame tick.
    pub evade_until: Tick,
    /// Invulnerable until this frame tick (`MoveSelf.iframes`).
    pub iframes_until: Tick,
    /// Stamina regeneration resumes at this frame tick.
    pub regen_pause_until: Tick,
    /// In the command stance until this frame tick: it is pushed ahead on every frame that
    /// holds the `command` button, so it also covers standing up after the release.
    pub command_until: Tick,
    /// The yaw the body is held at until a frame tick: the magnet's turn (MODES.md 4.2)
    /// or the turn toward a target (5.3); the frame's yaw is the view meanwhile.
    pub lock_yaw: Option<(f32, Tick)>,
    /// A chain's window (MODES.md 4.3): the slot that was pressed, the kit index of the
    /// next stage, the frame tick the window closes.
    pub chain: Option<(u8, u8, Tick)>,
    /// The weapon in hand (MODES.md 3.7) and the firearms' state: the primary's, the
    /// secondary's.
    pub held: u8,
    pub guns: [GunState; 2],
    /// The item bar (LOOK.md 3.2, MODES.md 11.3): how many of each cell's stack the body
    /// carries, read from the inventory by the zone and adopted from the own block by the
    /// client; a use under way, the frame tick it ends at and the cell it is of; and the
    /// cell whose use ended this frame, for the zone (which knows what the stack does) to
    /// take.
    pub bar: [u16; BAR_CELLS],
    pub use_until: Option<Tick>,
    pub use_cell: u8,
    pub used: Option<u8>,
    /// The kit index of the script carried through this frame: its last step resolved, for the
    /// zone to take (`ZoneEvent::Carried`). A recovery cut short afterwards takes nothing back;
    /// a script cut before its last step (a stagger, a blow that breaks a casting, let go)
    /// leaves it empty.
    pub carried: Option<u8>,
    pub seat: Seat,
    /// Crouching (MODES.md 3.4, 3.5, 10.2): the button held, on the ground or in the
    /// air, in every mode. The world hull is `Hull::Crouch` (half the player's), the eye,
    /// the top of the hitbox and the body are lower by `CROUCH_DROP`, the head band with
    /// them, and the body walks at half speed. Let go, it stands when there is room.
    pub crouched: bool,
    /// How far this frame's crouch or rise moved the origin up: `CROUCH_TUCK` for a
    /// crouch in the air, minus it for a rise there, 0 otherwise. The client draws the
    /// move away and lets it go, so neither the view nor the body jumps.
    pub stance_lift: f32,
    /// A crouch on the ground under way (`DUCK_SECS`): 0 none, 1 done, the eye sinking
    /// between while the body still stands.
    pub duck: f32,
}

impl Mover {
    pub fn new(origin: Vec3, yaw: f32) -> Mover {
        Mover {
            mv: PlayerState::new(origin),
            yaw,
            pitch: 0.0,
            stamina: 100.0,
            focus: 100.0,
            buttons_prev: 0,
            script: None,
            cooldowns: [0; MAX_ABILITIES],
            away: [(0, 0); 4],
            dash: None,
            guard: GuardState::None,
            statuses: Statuses::default(),
            evade_until: 0,
            iframes_until: 0,
            regen_pause_until: 0,
            command_until: 0,
            lock_yaw: None,
            chain: None,
            held: 0,
            guns: [GunState::default(); 2],
            bar: [0; BAR_CELLS],
            use_until: None,
            use_cell: 0,
            used: None,
            carried: None,
            seat: Seat::Up,
            crouched: false,
            stance_lift: 0.0,
            duck: 0.0,
        }
    }

    /// A fresh mover with the sheet's pools full.
    pub fn spawn(origin: Vec3, yaw: f32, sheet: &Sheet) -> Mover {
        let mut m = Mover::new(origin, yaw);
        m.stamina = sheet.derived.stamina;
        m.focus = sheet.derived.focus;
        m.fill_guns(sheet);
        m
    }

    /// Every firearm loaded once (the gun is issued full: MODES.md 11.2); the reserve is
    /// the stack carried, which the zone sets when it reads the inventory, and a respawn
    /// keeps both (`Zone::respawn`).
    pub fn fill_guns(&mut self, sheet: &Sheet) {
        let kit = &sheet.kit;
        for (g, slot) in self.guns.iter_mut().zip([kit.primary, kit.secondary]) {
            *g = GunState::default();
            if let Some(f) = slot.and_then(|i| kit.abilities[i as usize].firearm.as_ref()) {
                g.magazine = f.magazine;
            }
        }
    }

    /// Swinging a heavy blow (GEAR.md 7): once begun, a stagger does not stop it, on the
    /// zone or in the prediction. (The blow lands on the first active tick, so an armour
    /// that began after the windup would guard nothing: a heavy swing is committed from
    /// its first frame.)
    pub fn armoured(&self, kit: &crate::build::Kit) -> bool {
        self.script
            .is_some_and(|sc| kit.abilities[sc.ability as usize].heavy)
    }

    /// The ability the primary mouse button fires (MODES.md 3.7): the weapon in hand in
    /// the FPS mode, the primary elsewhere. A firearm with nothing in it and nothing to
    /// load plays the knife (BODIES.md 7: out of ammo, a ranged body is melee).
    pub fn in_hand(&self, kit: &crate::build::Kit) -> Option<u8> {
        if kit.mode != crate::vocab::Mode::Fps {
            return kit.primary;
        }
        let slot = match self.held {
            1 => kit.secondary,
            2 => kit.knife,
            _ => kit.primary,
        };
        if let Some(i) = slot
            && kit.abilities[i as usize].firearm.is_some()
            && let g = &self.guns[self.held.min(1) as usize]
            && g.magazine == 0
            && g.reserve == 0
            && let Some(knife) = kit.knife
        {
            return Some(knife);
        }
        slot
    }

    /// The firearm in hand and its state, if the weapon in hand is one.
    pub fn gun_in_hand<'a>(
        &self,
        kit: &'a crate::build::Kit,
    ) -> Option<(&'a crate::vocab::Firearm, &GunState)> {
        let slot = self.in_hand(kit)?;
        let f = kit.abilities[slot as usize].firearm.as_ref()?;
        Some((f, &self.guns[self.held.min(1) as usize]))
    }

    /// The frame of a tick nobody played (PROTOCOL.md 4): no key, no press, and the body
    /// looking and holding what it did. The zone lives a client body's tick with it when
    /// the client brought none, and the client predicts the same of a number it skips.
    pub fn idle_input(&self) -> Input {
        Input {
            yaw: self.yaw,
            pitch: self.pitch,
            held: self.held,
            ..Input::default()
        }
    }

    pub fn reloading(&self, now: Tick) -> bool {
        self.guns[self.held.min(1) as usize]
            .reload_until
            .is_some_and(|u| tick_delta(now, u) < 0)
    }

    /// An item in use at frame tick `now` (MODES.md 11.3): the cell it is of.
    pub fn using_item(&self, now: Tick) -> Option<u8> {
        self.use_until
            .is_some_and(|u| tick_delta(now, u) < 0)
            .then_some(self.use_cell)
    }

    /// How far a use under way has come at `now` (0 just begun, 1 done), for the cell's
    /// sweep; `None` without one.
    pub fn use_progress(&self, now: Tick, dt: f32) -> Option<f32> {
        let until = self.use_until?;
        let left = tick_delta(until, now).max(0) as f32;
        let whole = kit_use_ticks(dt).max(1) as f32;
        Some((1.0 - left / whole).clamp(0.0, 1.0))
    }

    /// The eye: the hull's, `CROUCH_DROP` lower while crouched (MODES.md 3.5), and
    /// sinking toward that over a crouch under way on the ground, as the root's view does
    /// over its duck time.
    pub fn eye(&self) -> Vec3 {
        self.mv.eye_position() - Vec3::Z * (CROUCH_DROP * duck_curve(self.duck))
    }

    /// Unit view direction from yaw and pitch (positive pitch looks down).
    pub fn view_dir(&self) -> Vec3 {
        view_dir(self.yaw, self.pitch)
    }

    pub fn aabb(&self) -> Aabb {
        Aabb::around(self.mv.origin, self.mv.hull)
    }

    /// Hitbox capsule for `frame`, standing on the hull's feet, `CROUCH_DROP` shorter
    /// while crouched (MODES.md 3.5).
    pub fn capsule(&self, frame: ArchetypeFrame) -> Capsule {
        capsule_at(self.mv.origin, self.mv.hull, frame, self.crouched)
    }

    pub fn ground_speed(&self) -> f32 {
        self.mv.ground_speed()
    }

    pub fn blocking(&self) -> bool {
        self.guard == GuardState::Block
    }

    /// Evading at frame tick `now` (MATRIX.md 6).
    pub fn evading(&self, now: Tick) -> bool {
        self.dash.is_some() || tick_delta(now, self.evade_until) < 0
    }

    pub fn invulnerable(&self, now: Tick) -> bool {
        tick_delta(now, self.iframes_until) < 0
    }

    /// In the command stance at frame tick `now` (COMPANIONS.md 5.1): no movement of its own,
    /// no activation, no guard.
    pub fn commanding(&self, now: Tick) -> bool {
        tick_delta(now, self.command_until) < 0
    }

    pub fn seated(&self) -> bool {
        self.seat != Seat::Up
    }

    /// Seated for `REST_MS`: HP and MP come back, ST faster (SKILLS.md 2).
    pub fn resting(&self, now: Tick, dt: f32) -> bool {
        matches!(self.seat, Seat::Down(since)
            if tick_delta(now, since) >= ms_ticks(REST_MS, dt) as i32)
    }

    /// The first frame tick of the rest the body sits for; `None` on its feet.
    pub fn rests_from(&self, dt: f32) -> Option<Tick> {
        match self.seat {
            Seat::Down(since) => Some(since.wrapping_add(ms_ticks(REST_MS, dt))),
            _ => None,
        }
    }

    /// What a rest `deep` times its own gives in frame `now` beyond the rest's own rate,
    /// which [`step_mover`] gave (SKILLS.md 2.1): the zone's word, and a client's forecast.
    pub fn deepen(&mut self, d: &Derived, deep: f32, now: Tick, dt: f32) {
        let more = (deep - 1.0) * dt;
        if more <= 0.0 {
            return;
        }
        if tick_delta(now, self.regen_pause_until) >= 0 {
            self.stamina = (self.stamina + d.rest_stamina * more).min(d.stamina);
        }
        self.focus = (self.focus + d.rest_focus * more).min(d.focus);
    }

    /// What friendly ground gives a body that does not rest in frame `now` beyond its
    /// standing rate (SKILLS.md 2.2): the zone's word, and a client's forecast.
    pub fn soothe(&mut self, d: &Derived, now: Tick, dt: f32) {
        let more = (d.rest_stamina - d.stamina_regen).max(0.0) * dt;
        if tick_delta(now, self.regen_pause_until) >= 0 {
            self.stamina = (self.stamina + more).min(d.stamina);
        }
        self.focus = (self.focus + d.rest_focus * dt).min(d.focus);
    }

    fn can_sit(&self, now: Tick) -> bool {
        self.mv.on_ground
            && self.script.is_none()
            && self.dash.is_none()
            && self.guard == GuardState::None
            && self.using_item(now).is_none()
            && !self.commanding(now)
    }

    /// Forget every running thing (death, respawn); cooldowns survive.
    /// The body rearmed for another kit (GEAR.md 2) at frame tick `now`: nothing running,
    /// no guard, no statuses, the guns filled for the kit; the pools and the place stand.
    /// A swap resets no cooldown (SKILLS.md 4): an ability in both kits keeps its own
    /// wherever it now sits, one that leaves while cooling is set aside until it comes back.
    pub fn rearm(&mut self, from: &crate::build::Kit, sheet: &Sheet, now: Tick) {
        self.reset_actions();
        let before = self.cooldowns;
        let kept = |id| sheet.kit.abilities.iter().any(|a| a.id == id);
        for (slot, ability) in from.abilities.iter().enumerate().take(MAX_ABILITIES) {
            if !kept(ability.id) && tick_delta(before[slot], now) > 0 {
                self.away.rotate_right(1);
                self.away[0] = (ability.id.0, before[slot]);
            }
        }
        self.cooldowns = [0; MAX_ABILITIES];
        for (slot, ability) in sheet.kit.abilities.iter().enumerate().take(MAX_ABILITIES) {
            if let Some(was) = from.abilities.iter().position(|a| a.id == ability.id)
                && was < MAX_ABILITIES
            {
                self.cooldowns[slot] = before[was];
            } else if let Some(i) = self.away.iter().position(|&(id, _)| id == ability.id.0) {
                self.cooldowns[slot] = self.away[i].1;
                self.away[i] = (0, 0);
            }
        }
        self.fill_guns(sheet);
    }

    pub fn reset_actions(&mut self) {
        self.let_go();
        self.statuses.clear();
        self.seat = Seat::Up;
    }

    /// Whatever the body is in the middle of ends: a move, a guard, a dash and the moment it
    /// cannot be touched in, a reload, a kit's use. What was done to it stays, and one that
    /// sits goes on sitting.
    pub fn let_go(&mut self) {
        self.script = None;
        self.dash = None;
        self.guard = GuardState::None;
        self.evade_until = 0;
        self.iframes_until = 0;
        self.command_until = 0;
        self.lock_yaw = None;
        self.chain = None;
        for g in &mut self.guns {
            g.reload_until = None;
            g.spray = 0;
        }
        self.use_until = None;
    }
}

/// Sitting (SKILLS.md 2).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Seat {
    #[default]
    Up,
    /// Down since this frame tick.
    Down(Tick),
    /// Standing up until this frame tick.
    Rising(Tick),
}

/// Sit on a SIT press; any press of the body's own, a move or a SIT stands it up over
/// `STAND_MS`; a stagger, a shock or the ground stands it up at once.
fn seat_step(m: &mut Mover, input: &Input, pressed: u16, now: Tick, dt: f32, knocked: bool) {
    const ACTS: u16 = buttons::SIT
        | buttons::JUMP
        | buttons::CROUCH
        | buttons::PRIMARY
        | buttons::SECONDARY
        | buttons::GUARD
        | buttons::ABILITY1
        | buttons::ABILITY2
        | buttons::ABILITY3
        | buttons::ABILITY4
        | buttons::COMMAND
        | buttons::RELOAD
        | buttons::USE;
    let moving = input.forward != 0.0 || input.side != 0.0;
    let acts = pressed & ACTS != 0 || input.ability != 0 || moving;
    if let Seat::Rising(until) = m.seat
        && tick_delta(now, until) >= 0
    {
        m.seat = Seat::Up;
    }
    m.seat = match m.seat {
        _ if knocked => Seat::Up,
        Seat::Down(_) if acts => Seat::Rising(now.wrapping_add(ms_ticks(STAND_MS, dt))),
        Seat::Up if pressed & buttons::SIT != 0 && !moving && m.can_sit(now) => Seat::Down(now),
        seat => seat,
    };
}

pub fn view_dir(yaw: f32, pitch: f32) -> Vec3 {
    let (sy, cy) = yaw.to_radians().sin_cos();
    let (sp, cp) = pitch.to_radians().sin_cos();
    Vec3::new(cp * cy, cp * sy, -sp)
}

/// The hitbox capsule of a body of `frame` whose hull origin is `origin`: standing on the
/// hull's feet, its top `CROUCH_DROP` lower while `crouched` (MODES.md 3.5), so the head
/// band moves down with the body and a shot at a standing head passes over a crouched one.
/// Never shorter than its width (a colossus's 60 crouches to 38 over a radius of 18). In
/// the air the feet a crouch lifted lift the capsule with them.
pub fn capsule_at(origin: Vec3, hull: Hull, frame: ArchetypeFrame, crouched: bool) -> Capsule {
    let (radius, height) = frame.capsule();
    let height = if crouched {
        (height - CROUCH_DROP).max(2.0 * radius)
    } else {
        height
    };
    Capsule::upright(origin + Vec3::new(0.0, 0.0, hull.mins().z), radius, height)
}

/// What a mover asked the authoritative side to do this tick. The client ignores these (or
/// spawns cosmetic previews); the server resolves them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Swing {
        ability: u8,
        step: u8,
        active_from: Tick,
        active_until: Tick,
    },
    Fire {
        ability: u8,
        step: u8,
        /// Where the spray has turned the gun before this shot, (yaw, pitch) degrees
        /// (MODES.md 3.3): the zone turns the bolt by it.
        turn: (f32, f32),
        /// A firearm's kick after this shot, (yaw, pitch) degrees (MODES.md 3.3), and the
        /// cone it is rolled in (3.4); zero for anything but a firearm.
        kick: (f32, f32),
        cone_deg: f32,
        /// The bolt's multiplier in the head band (MODES.md 3.5); 1 for anything else.
        headshot: f32,
        /// The body it is aimed at (MODES.md 5.3); 0 = where the body looks.
        target: u32,
    },
    Area {
        ability: u8,
        step: u8,
        target: u32,
    },
    /// A parry window opened (the server resolves hits against it).
    ParryOpened,
}

const DASH_VARS: MoveVars = MoveVars {
    friction: 0.0,
    edge_friction: 1.0,
    accelerate: 0.0,
    air_accelerate: 0.0,
    ..MoveVars::QUAKE
};

/// A floor's least normal z (gm-core's movement: a surface steeper than this is a wall).
const FLOOR_Z: f32 = 0.7;

/// The speed across the ground above which the ground's clip can lift a body off a floor
/// (docs/SKILLS.md 3.1): on the steepest floor (45 degrees) the clip turns half of it into
/// vertical speed, and at 180 u/s gm-core's movement lets a body leave the ground. No body
/// runs that fast (a walker turning at 330 reaches 348); a held move does, and what it
/// leaves, until friction has taken it.
const LIFT_SPEED: f32 = 360.0;

/// How far past its own run a body's speed goes by turning (a walker at 330 u/s reaches 348):
/// a body faster than its run by more than this is carried by something else. Since main's
/// 7a47b676 the fastest runs at 379.5 u/s (474 hasted), over [`LIFT_SPEED`]: the rule takes the
/// larger of the two (docs/SKILLS.md 3.1, 2026-12-27).
const TURN_OVERSHOOT: f32 = 1.1;

/// Whether the cure of docs/SKILLS.md 3.1 holds in `world`: a land's world says so by
/// asking for the slide's step (`CollisionWorld::slide_steps_off`, docs/WORLD.md 4), and
/// every world that wraps it (the zone's, the client's prediction) answers as it does; no
/// map asks, so on a map every move is what it was, to the bit.
fn holds_to_ground<W: CollisionWorld + ?Sized>(world: &W) -> bool {
    world.slide_steps_off()
}

/// The world every move is swept through on a land (a held move's since K18, every frame's
/// since 2026-12-27): a face steeper than a floor that a sweep runs into, and that would turn
/// it upward, meets it as a wall (its normal laid level), so the body slides along the face
/// and does not climb it.
struct Held<'a, W: ?Sized>(&'a W);

impl<W: CollisionWorld + ?Sized> CollisionWorld for Held<'_, W> {
    fn trace(&self, hull: Hull, start: Vec3, end: Vec3) -> Trace {
        let mut t = self.0.trace(hull, start, end);
        let n = t.plane_normal;
        let d = end - start;
        if n.z > 0.0 && n.z < FLOOR_Z && d.x * n.x + d.y * n.y < 0.0 {
            // What the slide's clip would leave of the sweep: upward, it would climb.
            let clipped_z = d.z - n.z * d.dot(n);
            if clipped_z > d.z.max(0.0) {
                t.plane_normal = Vec3::new(n.x, n.y, 0.0).normalize();
            }
        }
        t
    }

    fn point_contents(&self, hull: Hull, point: Vec3) -> crate::trace::Contents {
        self.0.point_contents(hull, point)
    }

    fn trace_walls(&self, hull: Hull, start: Vec3, end: Vec3) -> Trace {
        self.0.trace_walls(hull, start, end)
    }

    fn slide_steps_off(&self) -> bool {
        self.0.slide_steps_off()
    }

    fn fixture_boxes(&self) -> &[Aabb] {
        self.0.fixture_boxes()
    }
}

/// One frame of gm-core's movement in which no clip lifts the body (docs/SKILLS.md 3.1):
/// the vertical speed a clip gives beyond what the frame gives without one (gravity, a
/// jump) is taken off again, and a body with a floor under it then stands on it. `held`: a
/// held move's frame, swept through [`Held`].
fn move_unlifted<W: CollisionWorld + ?Sized>(
    world: &W,
    vars: &MoveVars,
    mv: &mut PlayerState,
    mi: &MoveInput,
    dt: f32,
    held: bool,
) {
    // Where the frame starts, as `player_move`'s own first look finds it.
    let mut first = *mv;
    categorize_position(&world, &mut first);
    let jumps = mi.jump && first.on_ground && !first.jump_held;
    let free = if jumps {
        first.velocity.z + vars.jump_velocity - vars.gravity * dt
    } else if first.on_ground {
        0.0
    } else {
        first.velocity.z - vars.gravity * dt
    };
    if held {
        player_move(&Held(world), vars, mv, mi, dt);
    } else {
        player_move(&world, vars, mv, mi, dt);
    }
    // A clip may take speed away (a landing) but give none upward.
    let most = free.max(0.0);
    if mv.velocity.z > most {
        mv.velocity.z = most;
        categorize_position(&world, mv);
    }
}

/// One frame of a body moved by its keys (no dash, no script): gm-core's movement as
/// [`step_mover`] runs it, with what a land asks of it (docs/WORLD.md 4). The land's tools
/// walk their bodies by this, so that where they say a body walks the zone moves it (review
/// RV15, 3: they called `player_move` bare and still climbed what a body no longer climbs).
pub fn keys_move<W: CollisionWorld + ?Sized>(
    world: &W,
    vars: &MoveVars,
    mv: &mut PlayerState,
    mi: &MoveInput,
    dt: f32,
) {
    // What a held move leaves is spent along the ground, not up it.
    let lift = LIFT_SPEED.max(vars.max_speed * TURN_OVERSHOOT);
    if holds_to_ground(world) && mv.velocity.truncate().length() > lift {
        move_unlifted(world, vars, mv, mi, dt, false);
    } else if holds_to_ground(world) {
        // On a land no face steeper than a floor turns a sweep upward, on foot or in
        // the air (docs/WORLD.md 4, 2026-12-27): the air control clipped into such a
        // face climbed it at 64 frames a second.
        player_move(&Held(world), vars, mv, mi, dt);
    } else {
        player_move(&world, vars, mv, mi, dt);
    }
}

/// Advance one mover by one tick: statuses, guard, ability activation, script steps, movement,
/// regeneration. `now` is the **client tick of the frame** on both sides (the server passes the
/// frame's tick, never its own), so cooldowns, scripts, statuses and dashes elapse identically
/// even when the server runs two frames in one tick. `company` is what the mover sees of the
/// others: the magnet (MODES.md 4.2) and a target-action (5.3) read it.
#[allow(clippy::too_many_arguments)]
pub fn step_mover<W: CollisionWorld + ?Sized>(
    world: &W,
    sheet: &Sheet,
    m: &mut Mover,
    input: &Input,
    now: Tick,
    dt: f32,
    company: Company<'_>,
    actions: &mut Vec<Action>,
) {
    let kit = &sheet.kit;
    let d = &sheet.derived;
    let pressed = input.buttons & !m.buttons_prev;
    m.buttons_prev = input.buttons;
    m.yaw = input.yaw;
    m.pitch = input.pitch;
    // A held yaw (the magnet's turn, the turn toward a target) stands in for the frame's
    // while it lasts; the view is the frame's still.
    match m.lock_yaw {
        Some((yaw, until)) if tick_delta(now, until) < 0 => m.yaw = yaw,
        Some(_) => m.lock_yaw = None,
        None => {}
    }
    // A body that winds up an area it lets go out from itself at a target (a breath) keeps
    // turned to that target until it is let go (MODES.md 5.3): it may walk meanwhile, at its
    // `move_scale`, and the area leaves the way the body faces. From then on the turn
    // stands as it was.
    if let (Some(s), Some((_, until))) = (m.script, m.lock_yaw)
        && s.target != 0
        && let Some(ab) = kit.abilities.get(s.ability as usize)
        && ab
            .steps
            .iter()
            .skip(s.next_step as usize)
            .any(|st| matches!(&st.verb, Verb::AreaEffect(ae) if ae.from_the_body()))
        && let Some(b) = company.find(s.target)
    {
        let yaw = yaw_toward(m.mv.origin, b.centre);
        m.lock_yaw = Some((yaw, until));
        m.yaw = yaw;
    }
    m.statuses.expire(now);
    // Taunted (MATRIX.md 8): the body is turned to whoever taunted it and held there,
    // tick by tick, while the taunt lasts and the taunter is in sight of the wire; the
    // client's view follows the mover's yaw while the hold stands (CLIENT.md).
    if let Some(by) = m.statuses.taunted_by()
        && let Some(b) = company.find(by)
        && let Some(until) = m.statuses.get(crate::vocab::Status::Taunt).map(|s| s.until)
    {
        let yaw = yaw_toward(m.mv.origin, b.centre);
        m.lock_yaw = Some((yaw, until));
        m.yaw = yaw;
    }
    // Stagger interrupts everything (MATRIX.md 8); the server already cleared the script
    // when it applied the status, the client follows at reconciliation. A body on the
    // ground (MODES.md 4.5) is as helpless.
    let staggered = m.statuses.staggered() || m.statuses.downed();
    if staggered {
        // A heavy blow past its windup is not stopped by a stagger (GEAR.md 7): the swing
        // lands; everything else the stagger takes, it takes.
        if !m.armoured(&sheet.kit) {
            m.script = None;
        }
        m.guard = GuardState::None;
        m.lock_yaw = None;
        m.chain = None;
        for g in &mut m.guns {
            g.reload_until = None;
        }
        m.use_until = None;
    }

    seat_step(
        m,
        input,
        pressed,
        now,
        dt,
        staggered || m.statuses.has(crate::vocab::Status::Shock),
    );

    // The command stance (COMPANIONS.md 5.1): it begins on a frame that holds the button
    // while nothing runs, lasts while the button is held and for the exit time after.
    if input.buttons & buttons::COMMAND != 0
        && !staggered
        && (m.script.is_none() || m.commanding(now))
    {
        m.command_until = now.wrapping_add(command_exit_ticks(dt)).wrapping_add(1);
    }
    let commanding = m.commanding(now);
    // In the stance or seated the body does nothing of its own: the frame is read as if only
    // the view angles had been sent.
    let stance_input;
    let (input, pressed) = if commanding || m.seated() {
        m.guard = GuardState::None;
        stance_input = Input {
            buttons: 0,
            forward: 0.0,
            side: 0.0,
            ability: 0,
            ..*input
        };
        (&stance_input, 0)
    } else {
        (input, pressed)
    };

    guard_step(sheet, m, input, pressed, now, dt, staggered, actions);

    // The weapon in hand (MODES.md 3.7): a switch cancels a reload under way.
    if kit.mode == Mode::Fps && input.held != m.held && input.held <= 2 && !staggered {
        m.guns[m.held.min(1) as usize].reload_until = None;
        m.held = input.held;
    }
    let primary = m.in_hand(kit);
    let auto = primary
        .and_then(|i| kit.abilities[i as usize].firearm.as_ref())
        .is_some_and(|f| f.fire == FireMode::Auto);
    let slot = if input.ability > 0 && (input.ability as usize) <= kit.actives.len() {
        kit.actives[input.ability as usize - 1]
    } else if pressed & buttons::PRIMARY != 0 || (auto && input.buttons & buttons::PRIMARY != 0) {
        primary
    } else if pressed & buttons::SECONDARY != 0 && kit.mode != Mode::Fps {
        kit.secondary
    } else if pressed & buttons::ABILITY1 != 0 {
        kit.actives[0]
    } else if pressed & buttons::ABILITY2 != 0 {
        kit.actives[1]
    } else if pressed & buttons::ABILITY3 != 0 {
        kit.actives[2]
    } else if pressed & buttons::ABILITY4 != 0 {
        kit.actives[3]
    } else {
        None
    };
    if let Some(slot) = slot
        && !staggered
        && m.using_item(now).is_none()
    {
        try_activate(world, sheet, m, slot as usize, now, dt, input, company);
    }
    reload_step(sheet, m, pressed, now, staggered);
    item_step(m, pressed, input.use_slot, now, dt, staggered);

    if let Some(mut s) = m.script {
        let ab = &kit.abilities[s.ability as usize];
        let elapsed = tick_delta(now, s.started).max(0) as Tick;
        let was = s.next_step as usize;
        while (s.next_step as usize) < ab.steps.len()
            && ab.steps[s.next_step as usize].at <= elapsed
        {
            resolve_step(
                world,
                sheet,
                m,
                input,
                &ab.steps[s.next_step as usize].verb,
                &s,
                s.next_step,
                now,
                dt,
                company,
                actions,
            );
            s.next_step += 1;
        }
        // Carried through: its last step resolved in this frame.
        if was < ab.steps.len() && s.next_step as usize == ab.steps.len() {
            m.carried = Some(s.ability);
        }
        m.script = if tick_delta(now, s.ends) >= 0 {
            None
        } else {
            Some(s)
        };
    }
    // A chain's window closes by itself (MODES.md 4.3).
    if m.chain
        .is_some_and(|(_, _, until)| tick_delta(now, until) >= 0)
    {
        m.chain = None;
    }

    // Movement scale: the script, the guard, the scope, then statuses on top of the
    // sheet's speed.
    let mut scale = m
        .script
        .map_or(1.0, |s| kit.abilities[s.ability as usize].move_scale);
    match (m.guard, kit.guard_verb()) {
        (GuardState::Block, Some(Guard::Block(b))) => scale *= b.move_speed_scale,
        (GuardState::Parry { .. } | GuardState::Whiff { .. }, _) => scale *= 0.5,
        _ => {}
    }
    if input.buttons & buttons::SCOPE != 0
        && let Some((f, _)) = m.gun_in_hand(kit)
        && f.scope > 0
        && let Some(i) = primary
    {
        scale *= kit.abilities[i as usize].move_scale;
    }
    if m.reloading(now)
        && let Some(i) = primary
    {
        scale *= kit.abilities[i as usize].move_scale.max(0.5);
    }
    // An item is used walking (MODES.md 11.3).
    if m.using_item(now).is_some() {
        scale *= 0.5;
    }
    let jump = input.buttons & buttons::JUMP != 0 && !staggered;
    // A crouch is a half-speed creep in a hull half as tall (MODES.md 3.4, 3.5), on the
    // ground or in the air.
    let jumps = jump && !m.mv.jump_held && m.dash.is_none();
    // A staggered or downed body is helpless (MATRIX.md 8, MODES.md 4.5): it keeps the
    // posture it was struck in, as it cannot jump, and cannot shrink its hitbox at will.
    let want = if staggered {
        m.crouched
    } else {
        input.buttons & buttons::CROUCH != 0
    };
    crouch_step(world, m, want, jumps, dt);
    if m.crouched {
        scale *= 0.5;
    }
    let vars = MoveVars {
        max_speed: d.max_speed * m.statuses.speed_scale(),
        ..MoveVars::QUAKE
    };
    match m.dash {
        Some(dsh)
            if tick_delta(dsh.until, now) > 0 && !m.statuses.has(crate::vocab::Status::Root) =>
        {
            m.mv.velocity.x = dsh.dir.x * dsh.speed;
            m.mv.velocity.y = dsh.dir.y * dsh.speed;
            let mi = MoveInput {
                yaw: m.yaw,
                forward: 0.0,
                side: 0.0,
                jump: false,
            };
            if holds_to_ground(world) {
                move_unlifted(world, &DASH_VARS, &mut m.mv, &mi, dt, true);
            } else {
                player_move(&world, &DASH_VARS, &mut m.mv, &mi, dt);
            }
            if dsh.stop_on_hit && m.mv.velocity.truncate().length() < dsh.speed * BLOCKED {
                m.dash = None;
                (m.mv.velocity.x, m.mv.velocity.y) = (0.0, 0.0);
                strikes_where_it_stops(kit, m, now);
            }
        }
        _ => {
            m.dash = None;
            let mi = MoveInput {
                yaw: input.yaw,
                forward: input.forward.clamp(-1.0, 1.0) * scale,
                side: input.side.clamp(-1.0, 1.0) * scale,
                jump,
            };
            keys_move(world, &vars, &mut m.mv, &mi, dt);
        }
    }

    let resting = m.resting(now, dt);
    if tick_delta(now, m.regen_pause_until) >= 0 {
        let rate = if resting {
            d.rest_stamina
        } else {
            d.stamina_regen
        };
        m.stamina = (m.stamina + rate * dt).min(d.stamina);
    }
    if resting {
        m.focus = (m.focus + d.rest_focus * dt).min(d.focus);
    }
    guard_faces_enemy(world, kit.mode, m, input.target, now, company);
}

fn guard_faces_enemy<W: CollisionWorld + ?Sized>(
    world: &W,
    mode: Mode,
    m: &mut Mover,
    target: u32,
    now: Tick,
    company: Company<'_>,
) {
    if mode != Mode::Rpg
        || !company.camera_frames
        || m.guard == GuardState::None
        || m.lock_yaw.is_some()
    {
        return;
    }
    let (at, eye) = (m.mv.origin, m.eye());
    let in_sight = |b: &Nearby| sees(world, eye, b.centre, &b.bounds);
    let always_sent = |b: &Nearby| (b.centre - at).length() <= ALWAYS_SENT_WITHIN;
    let picked = company
        .find(target)
        .filter(|b| company.is_enemy(b) && (always_sent(b) || in_sight(b)));
    let nearest_seen = || {
        let mut nearest: Option<(&Nearby, f32)> = None;
        for b in company.bodies.iter().filter(|b| company.is_enemy(b)) {
            let far = (b.centre - at).truncate().length_squared();
            if nearest.is_none_or(|(_, least)| far < least) && in_sight(b) {
                nearest = Some((b, far));
            }
        }
        nearest.map(|(b, _)| b)
    };
    if let Some(b) = picked.or_else(nearest_seen) {
        let yaw = yaw_toward(at, b.centre);
        m.lock_yaw = Some((yaw, now.wrapping_add(1)));
        m.yaw = yaw;
    }
}

/// The block/parry state machine (VOCABULARY.md 5.6).
#[allow(clippy::too_many_arguments)]
fn guard_step(
    sheet: &Sheet,
    m: &mut Mover,
    input: &Input,
    pressed: u16,
    now: Tick,
    dt: f32,
    staggered: bool,
    actions: &mut Vec<Action>,
) {
    let kit = &sheet.kit;
    let Some(gi) = kit.guard else {
        m.guard = GuardState::None;
        return;
    };
    match kit.guard_verb() {
        Some(Guard::Block(_)) => {
            let want = input.buttons & buttons::GUARD != 0
                && !staggered
                && m.script.is_none()
                && m.stamina > 0.0;
            m.guard = if want {
                GuardState::Block
            } else {
                GuardState::None
            };
        }
        Some(Guard::Parry(p)) => match m.guard {
            GuardState::Parry { until } if tick_delta(now, until) >= 0 => {
                m.guard = GuardState::Whiff {
                    until: now.wrapping_add(p.whiff_recovery),
                };
            }
            GuardState::Whiff { until } if tick_delta(now, until) >= 0 => {
                m.guard = GuardState::None;
            }
            GuardState::None | GuardState::Block => {
                let ab = &kit.abilities[gi as usize];
                let ready = tick_delta(now, m.cooldowns[gi as usize]) >= 0;
                if pressed & buttons::GUARD != 0
                    && !staggered
                    && m.script.is_none()
                    && ready
                    && m.stamina >= kit.guard_cost(ab)
                {
                    m.stamina -= kit.guard_cost(ab);
                    if ab.cost.stamina > 0 {
                        m.regen_pause_until = now.wrapping_add(ms_ticks(REGEN_PAUSE_MS, dt));
                    }
                    let ready_at = now.wrapping_add(ab.cooldown.ticks.max(1));
                    m.cooldowns[gi as usize] = ready_at;
                    if let Some(g) = ab.cooldown.group {
                        for (i, other) in kit.abilities.iter().enumerate() {
                            if other.cooldown.group == Some(g) {
                                m.cooldowns[i] = ready_at;
                            }
                        }
                    }
                    m.guard = GuardState::Parry {
                        until: now.wrapping_add(p.window),
                    };
                    actions.push(Action::ParryOpened);
                } else if m.guard == GuardState::Block {
                    m.guard = GuardState::None;
                }
            }
            _ => {}
        },
        None => m.guard = GuardState::None,
    }
}

/// The reload of the firearm in hand (MODES.md 3.2): `R`, or an empty magazine with
/// rounds carried, which reloads by itself; it ends by itself, a stagger drops it and the
/// rounds are kept (and the empty magazine begins it again once the body can).
fn reload_step(sheet: &Sheet, m: &mut Mover, pressed: u16, now: Tick, staggered: bool) {
    let kit = &sheet.kit;
    if kit.mode != Mode::Fps || m.held > 1 {
        return;
    }
    let Some(f) = m
        .in_hand(kit)
        .and_then(|i| kit.abilities[i as usize].firearm.as_ref())
    else {
        return;
    };
    let g = &mut m.guns[m.held as usize];
    match g.reload_until {
        Some(until) if tick_delta(now, until) >= 0 => {
            let take =
                (f.magazine - g.magazine.min(f.magazine)).min(g.reserve.min(u8::MAX as u16) as u8);
            g.magazine += take;
            g.reserve -= take as u16;
            g.reload_until = None;
        }
        Some(_) => {}
        None => {
            // An empty magazine with rounds carried reloads by itself, trigger or not.
            let asked = pressed & buttons::RELOAD != 0 || g.magazine == 0;
            if asked
                && !staggered
                && g.magazine < f.magazine
                && g.reserve > 0
                && m.script.is_none()
                && m.use_until.is_none()
            {
                g.reload_until = Some(now.wrapping_add(f.reload.max(1)));
                g.spray = 0;
            }
        }
    }
}

/// Why a press of `USE` begins no item's use (MODES.md 11.3); the client words each for
/// the player. The zone's own refusal, at full health, is not the mover's to know: it
/// clears the use the same tick (`Zone::step`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemRefusal {
    /// The cell is empty: nothing of its stack is carried, or nothing is set on it.
    Empty,
    /// The body is in the air.
    InTheAir,
    /// A move has the hands: a script (a blow, a cast, a skill), a dash, the command
    /// stance.
    Moving,
    /// The gun is being loaded.
    Reloading,
    /// Another use is under way.
    Using,
    /// Staggered or down.
    Staggered,
}

impl ItemRefusal {
    /// The word the log and the report say (MODES.md 11.7); a player reads a sentence of
    /// the words table (`said.item_*`), which this crate does not have.
    pub fn word(self) -> &'static str {
        match self {
            ItemRefusal::Empty => "nothing to use",
            ItemRefusal::InTheAir => "not in the air",
            ItemRefusal::Moving => "in a move",
            ItemRefusal::Reloading => "reloading",
            ItemRefusal::Using => "using one already",
            ItemRefusal::Staggered => "staggered",
        }
    }
}

/// The cell a frame's `use_slot` names (1-based on the wire), 0-based; `None` for one
/// the bar does not have. A `USE` with no cell named is the first cell's.
pub fn bar_cell(use_slot: u8) -> Option<usize> {
    let cell = use_slot.max(1) as usize - 1;
    (cell < BAR_CELLS).then_some(cell)
}

/// Why the item of `cell` (0-based) pressed now would be refused, `None` when its use
/// would begin (MODES.md 11.3): what `item_step` asks before it begins one, and what the
/// client says of a press that began nothing. `staggered` is the body's stagger or
/// knockdown.
pub fn item_refusal(m: &Mover, cell: usize, now: Tick, staggered: bool) -> Option<ItemRefusal> {
    if m.bar.get(cell).is_none_or(|n| *n == 0) {
        Some(ItemRefusal::Empty)
    } else if staggered {
        Some(ItemRefusal::Staggered)
    } else if !m.mv.on_ground {
        Some(ItemRefusal::InTheAir)
    } else if m.using_item(now).is_some() {
        Some(ItemRefusal::Using)
    } else if m.reloading(now) {
        Some(ItemRefusal::Reloading)
    } else if m.script.is_some() || m.dash.is_some() || m.commanding(now) {
        Some(ItemRefusal::Moving)
    } else {
        None
    }
}

/// An item's use (MODES.md 11.3, LOOK.md 3.2): `USE` pressed with a cell named, on the
/// ground, with something in the cell and the hands free, begins it; it ends by itself
/// after `KIT_USE_MS`, one fewer in the cell, and `used` says which cell for the zone,
/// which knows what the stack does (a kit heals) and reads it the same step. A stagger or
/// a knockdown drops it with the item kept (the stagger block above). A press that is
/// refused is not kept: `USE` is a press, not a wish (the HUD says why, and the player
/// presses again).
fn item_step(m: &mut Mover, pressed: u16, use_slot: u8, now: Tick, dt: f32, staggered: bool) {
    match m.use_until {
        Some(until) if tick_delta(now, until) >= 0 => {
            m.use_until = None;
            let cell = m.use_cell as usize;
            if let Some(n) = m.bar.get_mut(cell) {
                *n = n.saturating_sub(1);
                m.used = Some(m.use_cell);
            }
        }
        Some(_) => {}
        None => {
            if pressed & buttons::USE != 0
                && let Some(cell) = bar_cell(use_slot)
                && item_refusal(m, cell, now, staggered).is_none()
            {
                m.use_until = Some(now.wrapping_add(kit_use_ticks(dt)));
                m.use_cell = cell as u8;
            }
        }
    }
}

/// What `ab` takes from the pools: its stamina at the frame's share, its focus, and its
/// shares of the maxima (SKILLS.md 3).
pub fn cost_of(sheet: &Sheet, ab: &crate::vocab::Ability) -> (f32, f32) {
    let d = &sheet.derived;
    (
        sheet.kit.blow_cost(ab) + ab.cost.stamina_share as f32 * d.stamina / 1000.0,
        ab.cost.focus as f32 + ab.cost.focus_share as f32 * d.focus / 1000.0,
    )
}

/// Frames an item's use takes (`KIT_USE_MS`, the kit's and every stack's for now) at the
/// tick length `dt`: 1.5 s in a town at 20 Hz as in a fight at 64.
pub fn kit_use_ticks(dt: f32) -> Tick {
    ms_ticks(KIT_USE_MS, dt)
}

/// Frames a body needs to stand up from the command stance, at the tick length `dt`.
pub fn command_exit_ticks(dt: f32) -> Tick {
    ms_ticks(COMMAND_EXIT_MS, dt)
}

/// The cone a firearm's bolt is rolled in now (MODES.md 3.4), in degrees, shaped as the
/// root's: the stance's base (`scoped` while the scope is up), the move's share past a
/// walk, the air's, and the spray's growing with the square of the shots within `recover`
/// of the last. `shot` is the index of the shot in its spray (0 for the first).
#[allow(clippy::too_many_arguments)]
pub fn cone_deg(
    f: &crate::vocab::Firearm,
    max_speed: f32,
    m: &Mover,
    g: &GunState,
    crouched: bool,
    scoped: bool,
    shot: u8,
    now: Tick,
) -> f32 {
    let base = if scoped && f.scope > 0 {
        f.cone.scoped
    } else if crouched && m.mv.on_ground {
        f.cone.crouch
    } else {
        f.cone.stand
    };
    let speed = m.mv.ground_speed() / max_speed.max(1.0);
    let spray = if shot > 0 && tick_delta(now, g.last_shot) <= f.cone.recover as i32 {
        (shot as f32 / 4.0).powi(2).min(4.0)
    } else {
        0.0
    };
    base + f.cone.moving * move_share(speed)
        + if m.mv.on_ground { 0.0 } else { f.cone.air }
        + f.cone.shot * spray
}

/// The move's share of the cone at a fraction of the body's speed (MODES.md 3.4): a
/// creep up to half speed is as good as standing, a run from four fifths is all of it,
/// smooth between.
pub fn move_share(speed: f32) -> f32 {
    let t = ((speed - CREEP_SPEED) / (RUN_SPEED - CREEP_SPEED)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The fraction of the body's speed up to which the move opens no cone (Shift's walk is
/// half), and the fraction from which it opens all of it (MODES.md 3.4).
pub const CREEP_SPEED: f32 = 0.5;
pub const RUN_SPEED: f32 = 0.8;

/// The scoped cone content does not name: this fraction of the standing one
/// (MODES.md 3.4).
pub const SCOPED_CONE: f32 = 0.25;

/// How far a crouch brings the body down, in units (MODES.md 3.4, 3.5): the eye, the top
/// of the hitbox capsule (and so the head band) and the drawn body, all by the same
/// amount. The eye goes from 46 over the feet to 24, inside the crouched hull's 28
/// (`Hull::Crouch`, half the standing 56 as Counter-Strike halves its 72), and a
/// striker's head from 56 to 34: as in the root, the crouched body is drawn a little
/// taller than its hull, which nobody sees from the eye.
pub const CROUCH_DROP: f32 = 22.0;

/// How far a crouch in the air lifts the feet, in units (MODES.md 3.5): the crouched hull
/// keeps the standing one's centre there, as Counter-Strike's duck in the air does, so the
/// feet come up half of what the hull loses and the head comes down the other half. A jump
/// that peaks at 45.6 u clears a ledge 14 u higher crouched: the crouch-jump.
pub const CROUCH_TUCK: f32 = (Hull::Player.maxs().z - Hull::Crouch.maxs().z) * 0.5;

/// How long a crouch takes on the ground, in seconds (MODES.md 3.5): the root's duck time.
/// The eye sinks over it while the body still stands, walks at its pace and keeps its
/// hitbox; at its end the body is crouched where its feet are. A body that leaves the ground
/// before then (a jump pressed with the crouch or just after it) is crouched at once in the
/// air, tucked: the crouch-jump. A crouch in the air and getting up are at once.
pub const DUCK_SECS: f32 = 0.4;

/// The root's spline over a crouch under way: slow out of the stand, slow into the crouch.
pub fn duck_curve(duck: f32) -> f32 {
    let t = duck.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The posture (MODES.md 3.5), before the frame's movement; `jumps` says a jump is pressed
/// this frame (it leaves the ground if the body is on it). Down: on the ground over
/// `DUCK_SECS`, the feet staying where they are;
/// in the air at once, the hull keeping its centre so the feet come up `CROUCH_TUCK`. The
/// crouched box lies inside the standing one either way, so a crouch is always free. Up,
/// once the button is let go: the standing hull where the feet are on the ground, or round
/// the same centre in the air, if it is in open space there; else the body stays down
/// (under a low ceiling, or with the ground nearer than the tuck under its feet) and tries
/// again the next frame. Only a player-sized body crouches.
pub fn crouch_step<W: CollisionWorld + ?Sized>(
    world: &W,
    m: &mut Mover,
    want: bool,
    jumps: bool,
    dt: f32,
) {
    m.stance_lift = 0.0;
    // Whether the body is on the ground now, as the movement is about to find: the flag of
    // the last frame does not know a spawn, a blow's lift or a ledge walked off.
    if want != m.crouched && matches!(m.mv.hull, Hull::Player | Hull::Crouch) {
        crate::movement::categorize_position(&world, &mut m.mv);
    }
    let jumping = jumps && m.mv.on_ground;
    if !want {
        m.duck = 0.0;
        if m.crouched {
            let lift = if m.mv.on_ground { 0.0 } else { -CROUCH_TUCK };
            let at = m.mv.origin + Vec3::Z * lift;
            let t = world.trace(Hull::Player, at, at);
            if !t.start_solid && !t.all_solid {
                m.mv.origin = at;
                m.mv.hull = Hull::Player;
                m.crouched = false;
                m.stance_lift = lift;
            }
        }
        return;
    }
    if m.crouched || m.mv.hull != Hull::Player {
        return;
    }
    if !m.mv.on_ground {
        m.mv.origin.z += CROUCH_TUCK;
        m.stance_lift = CROUCH_TUCK;
    } else {
        // A crouch done the frame a jump leaves would be a crouched jump: it waits a frame
        // and is done in the air.
        m.duck = (m.duck + dt / DUCK_SECS).min(1.0);
        if m.duck < 1.0 - DUCK_DONE || jumping {
            return;
        }
    }
    m.duck = 0.0;
    m.mv.hull = Hull::Crouch;
    m.crouched = true;
}

/// Short of 1 by less than this, a crouch under way is done: the frames of `DUCK_SECS`
/// added up in `f32` land a hair under it.
const DUCK_DONE: f32 = 1e-3;

/// Line of sight from `eye` to a body's `centre` through the mover's world, which holds
/// the other bodies as solids: the trace stops a unit before the body's own `bounds`,
/// wherever the line meets them, so the body itself is not in its own way.
pub fn sees<W: CollisionWorld + ?Sized>(world: &W, eye: Vec3, centre: Vec3, bounds: &Aabb) -> bool {
    let line = line_to(eye, centre, bounds);
    line.start_solid || world.trace(Hull::Point, eye, line.end).fraction >= 1.0
}

/// The same past every body: only a wall or a shut door hides. It is what the client asks
/// before it presses at a target (its world there holds no bodies), and so what the press
/// asks too (MODES.md 5.3).
fn sees_past_bodies<W: CollisionWorld + ?Sized>(world: &W, eye: Vec3, b: &Nearby) -> bool {
    let line = line_to(eye, b.centre, &b.bounds);
    line.start_solid || world.trace_walls(Hull::Point, eye, line.end).fraction >= 1.0
}

fn line_to(eye: Vec3, centre: Vec3, bounds: &Aabb) -> Trace {
    let skin = Vec3::splat(OWN_BOX_SKIN);
    let own = Aabb::new(bounds.mins - skin, bounds.maxs + skin);
    sweep_box(Hull::Point, eye, centre, &own)
}

const OWN_BOX_SKIN: f32 = 1.0;
const ALWAYS_SENT_WITHIN: f32 = 128.0;

/// The yaw from `from` to `to`, in degrees, as the mover's yaw is.
pub fn yaw_toward(from: Vec3, to: Vec3) -> f32 {
    let d = to - from;
    d.y.atan2(d.x).to_degrees()
}

/// The shortest turn from `a` to `b`, degrees in `-180..=180`.
fn turn_between(a: f32, b: f32) -> f32 {
    let mut d = (b - a) % 360.0;
    if d > 180.0 {
        d -= 360.0;
    } else if d < -180.0 {
        d += 360.0;
    }
    d
}

/// What a press of a slot would come to on a frame (`press_now`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    /// The ability begins.
    Begins,
    /// Its cooldown runs.
    Cooling,
    /// The purse it is paid from has too little in it.
    NoStamina,
    NoFocus,
    /// The hands are at something else, or the body can do nothing now.
    Busy,
}

/// What a press of `slot` would come to on the frame `now`: `step_mover`'s own answer, tried
/// on a copy, for whoever presses in a player's place (MODES.md 5.3, the order to fight). An
/// open chain's next stage is what the press plays.
pub fn press_now<W: CollisionWorld + ?Sized>(
    world: &W,
    sheet: &Sheet,
    m: &Mover,
    slot: u8,
    now: Tick,
    dt: f32,
) -> Press {
    let kit = &sheet.kit;
    let next = m
        .chain
        .filter(|(from, _, until)| *from == slot && tick_delta(now, *until) < 0);
    let plays = next.map_or(slot, |(_, next, _)| next) as usize;
    let Some(ab) = kit.abilities.get(plays).filter(|_| plays < MAX_ABILITIES) else {
        return Press::Busy;
    };
    let helpless = m.statuses.staggered() || m.statuses.downed();
    let free = !helpless && m.using_item(now).is_none() && !m.commanding(now) && !m.seated();
    let mut tried = *m;
    let input = Input::default();
    if free
        && try_activate(
            world,
            sheet,
            &mut tried,
            slot as usize,
            now,
            dt,
            &input,
            Company::NONE,
        )
    {
        return Press::Begins;
    }
    let (stamina, focus) = cost_of(sheet, ab);
    if tick_delta(now, m.cooldowns[plays]) < 0 {
        Press::Cooling
    } else if !free || m.script.is_some() {
        Press::Busy
    } else if m.stamina < stamina {
        Press::NoStamina
    } else if m.focus < focus {
        Press::NoFocus
    } else {
        Press::Busy
    }
}

/// Where a press at a target sends the body (`mark_of`).
enum Mark {
    /// Turned this way.
    At(f32),
    /// As the frame has it.
    AsAimed,
    /// Nowhere: the press does not begin.
    Hidden,
}

/// The part of a charge's speed under which its way is blocked. A body is a box: met at its
/// middle along the map's diagonal it lets seven tenths of the speed slide by its side, and
/// at a half (until 2026-12-31) a charge ran past the one it was aimed at.
const BLOCKED: f32 = 0.75;

/// A charge that is stopped is at its end: what its script does there (the blow of a Bull
/// Rush) comes on the next tick and not when the whole run would have been over, with the
/// body running on the spot until then (2026-12-31).
fn strikes_where_it_stops(kit: &crate::build::Kit, m: &mut Mover, now: Tick) {
    let Some(s) = &mut m.script else { return };
    let steps = &kit.abilities[s.ability as usize].steps;
    let Some(next) = steps.get(s.next_step as usize) else {
        return;
    };
    let elapsed = tick_delta(now, s.started).max(0) as Tick;
    let early = next.at.saturating_sub(elapsed.wrapping_add(1));
    s.started = s.started.wrapping_sub(early);
    s.ends = s.ends.wrapping_sub(early);
}

/// The way to the target a press names (MODES.md 5.3): the body turns to it for the script,
/// at any distance and whoever stands between. Range is the client's to judge before it
/// presses (it walks until the target is within it); the zone does not re-judge it here, as
/// its live picture and the client's interpolated one differ by a stride at the edge, and a
/// press let go at the edge then swung the camera's way, beside the target (the director
/// 2026-10-19). A body in the line did the same until 2026-12-28, as the client asks for a
/// line past walls alone.
///
/// A target behind a wall or gone is not turned to. A player's frame in Classic carries the
/// camera's yaw, which is nobody's aim: there such a press does not begin and costs nothing,
/// but for what carries the body, which goes where the keys say.
fn mark_of<W: CollisionWorld + ?Sized>(
    world: &W,
    mode: Mode,
    m: &Mover,
    ab: &Ability,
    target: u32,
    company: Company<'_>,
) -> Mark {
    if target == 0 || ab.range <= 0.0 {
        return Mark::AsAimed;
    }
    let seen = company
        .find(target)
        .filter(|b| sees_past_bodies(world, m.eye(), b));
    let carries =
        |v: &Verb| matches!(v, Verb::MoveSelf(go) if !matches!(go.kind, MoveKind::Charge { .. }));
    match seen {
        Some(b) => Mark::At(yaw_toward(m.mv.origin, b.centre)),
        None if mode == Mode::Rpg
            && company.camera_frames
            && !ab.steps.iter().any(|s| carries(&s.verb)) =>
        {
            Mark::Hidden
        }
        None => Mark::AsAimed,
    }
}

/// Start the pressed slot's ability, or what its chain or its target make of it.
#[allow(clippy::too_many_arguments)]
fn try_activate<W: CollisionWorld + ?Sized>(
    world: &W,
    sheet: &Sheet,
    m: &mut Mover,
    pressed_slot: usize,
    now: Tick,
    dt: f32,
    input: &Input,
    company: Company<'_>,
) -> bool {
    let kit = &sheet.kit;
    // A chain's window (MODES.md 4.3): the pressed slot plays the next stage.
    let mut slot = pressed_slot;
    let mut chained = false;
    if let Some((from, next, until)) = m.chain
        && from as usize == pressed_slot
        && tick_delta(now, until) < 0
    {
        slot = next as usize;
        chained = true;
    }
    if slot >= kit.abilities.len().min(MAX_ABILITIES) {
        return false;
    }
    let ab = &kit.abilities[slot];
    let mark = mark_of(world, kit.mode, m, ab, input.target, company);
    if matches!(mark, Mark::Hidden) {
        return false;
    }
    if let Some(s) = m.script {
        // A script in its recovery is cut short by its chain's next stage or by a dash
        // that cancels (MODES.md 4.4); nothing else starts while one runs.
        let elapsed = tick_delta(now, s.started).max(0) as Tick;
        let running = &kit.abilities[s.ability as usize];
        let in_recovery = elapsed >= crate::build::script_commit(running);
        let cancels = matches!(
            ab.steps.first().map(|st| &st.verb),
            Some(Verb::MoveSelf(ms)) if ms.cancel_recovery
        );
        if in_recovery && (chained || cancels) {
            m.script = None;
            m.lock_yaw = None;
        } else {
            return false;
        }
    }
    if matches!(m.guard, GuardState::Parry { .. } | GuardState::Whiff { .. }) {
        return false;
    }
    if tick_delta(now, m.cooldowns[slot]) < 0 {
        return false;
    }
    if kit.elemental[slot] && m.statuses.silenced() {
        return false;
    }
    let (stamina, focus) = cost_of(sheet, ab);
    if m.stamina < stamina || m.focus < focus {
        return false;
    }
    // A shot that draws on a stack without a magazine (GEAR.md 7: the bow's arrows): one
    // of the reserve, or nothing.
    if ab.firearm.is_none() && ab.ammo_stack().is_some() {
        let hand = if kit.primary == Some(slot as u8) {
            0
        } else if kit.secondary == Some(slot as u8) {
            1
        } else {
            return false;
        };
        let g = &mut m.guns[hand];
        if g.reserve == 0 {
            return false;
        }
        g.reserve -= 1;
    }
    // A firearm (MODES.md 3.2): a round in the magazine, no reload under way, and a
    // bolt-action worked standing or walking.
    let mut shot = 0;
    if let Some(f) = &ab.firearm {
        if m.held > 1 || m.in_hand(kit) != Some(slot as u8) {
            return false;
        }
        let g = &mut m.guns[m.held as usize];
        if g.magazine == 0 || g.reload_until.is_some() {
            return false;
        }
        if f.fire == FireMode::Bolt && m.mv.ground_speed() > sheet.derived.max_speed * 0.5 + 1.0 {
            return false;
        }
        if tick_delta(now, g.last_shot) > f.cone.recover as i32 {
            g.spray = 0;
        }
        shot = g.spray;
        g.spray = g.spray.saturating_add(1);
        g.last_shot = now;
        g.magazine -= 1;
    }
    m.stamina -= stamina;
    m.focus -= focus;
    if stamina > 0.0 {
        m.regen_pause_until = now.wrapping_add(ms_ticks(REGEN_PAUSE_MS, dt));
    }
    // Attacking drops a held block.
    if m.guard == GuardState::Block {
        m.guard = GuardState::None;
    }
    let ready_at = now.wrapping_add(ab.cooldown.ticks.max(1));
    m.cooldowns[slot] = ready_at;
    if let Some(g) = ab.cooldown.group {
        for (i, other) in kit.abilities.iter().enumerate() {
            if other.cooldown.group == Some(g) {
                m.cooldowns[i] = ready_at;
            }
        }
    }
    let ends = now.wrapping_add(kit.durations[slot]);
    m.script = Some(Script {
        ability: slot as u8,
        started: now,
        next_step: 0,
        ends,
        shot,
        target: input.target,
    });
    m.chain = match (ab.chain, kit.chain_next.get(slot).copied().flatten()) {
        (Some(c), Some(next)) => Some((pressed_slot as u8, next, ends.wrapping_add(c.window))),
        _ => None,
    };
    // (Through the tick the script ends in: a script that ends with its last step, a
    // cone's, lets it go in that very tick, and the frame's yaw is the camera's.)
    if let Mark::At(yaw) = mark {
        m.lock_yaw = Some((yaw, ends.wrapping_add(1)));
        m.yaw = yaw;
    }
    true
}

#[allow(clippy::too_many_arguments)]
fn resolve_step<W: CollisionWorld + ?Sized>(
    world: &W,
    sheet: &Sheet,
    m: &mut Mover,
    input: &Input,
    verb: &Verb,
    script: &Script,
    step: u8,
    now: Tick,
    dt: f32,
    company: Company<'_>,
    actions: &mut Vec<Action>,
) {
    let ability = script.ability;
    match verb {
        Verb::MeleeArc(arc) => {
            // The magnet (MODES.md 4.2): at the swing's start the body turns, up to the
            // arc's assist, toward the nearest enemy within reach and a half that it sees.
            if arc.assist_deg > 0.0 && m.lock_yaw.is_none() {
                let eye = m.eye();
                let near = company
                    .bodies
                    .iter()
                    .filter(|b| company.is_enemy(b))
                    .map(|b| (b, (b.centre - m.mv.origin).truncate().length()))
                    .filter(|(b, dist)| {
                        *dist <= arc.reach * 1.5 && sees(world, eye, b.centre, &b.bounds)
                    })
                    .min_by(|a, b| a.1.total_cmp(&b.1));
                if let Some((b, _)) = near {
                    let want = yaw_toward(m.mv.origin, b.centre);
                    let turn = turn_between(m.yaw, want).clamp(-arc.assist_deg, arc.assist_deg);
                    let yaw = m.yaw + turn;
                    m.lock_yaw =
                        Some((yaw, now.wrapping_add(arc.timing.windup + arc.timing.active)));
                    m.yaw = yaw;
                }
            }
            actions.push(Action::Swing {
                ability,
                step,
                active_from: now.wrapping_add(arc.timing.windup),
                active_until: now.wrapping_add(arc.timing.windup + arc.timing.active),
            })
        }
        Verb::Projectile(_) => {
            let ab = &sheet.kit.abilities[ability as usize];
            let (turn, kick, cone_deg, headshot) = match &ab.firearm {
                Some(f) => {
                    let g = &m.guns[m.held.min(1) as usize];
                    let crouched = m.crouched;
                    let scoped = input.buttons & buttons::SCOPE != 0;
                    let cone = cone_deg(
                        f,
                        sheet.derived.max_speed,
                        m,
                        g,
                        crouched,
                        scoped,
                        script.shot,
                        now,
                    );
                    (f.turn(script.shot), f.kick(script.shot), cone, f.headshot)
                }
                None => ((0.0, 0.0), (0.0, 0.0), 0.0, 1.0),
            };
            actions.push(Action::Fire {
                ability,
                step,
                turn,
                kick,
                cone_deg,
                headshot,
                target: script.target,
            })
        }
        Verb::AreaEffect(_) => actions.push(Action::Area {
            ability,
            step,
            target: script.target,
        }),
        Verb::ApplyStatus(s) => {
            // Self-targeted statuses are predicted; hit/area targets are the server's.
            if s.target == StatusTarget::Actor {
                m.statuses.apply(s, s.duration, now, 0, dt);
            }
        }
        Verb::MoveSelf(ms) => {
            let (fwd, right) = yaw_vectors(input.yaw);
            let wish = fwd * input.forward + right * input.side;
            let dir = if wish.length_squared() > 1e-4 {
                wish.normalize()
            } else {
                yaw_vectors(m.yaw).0
            };
            let fwd = yaw_vectors(m.yaw).0;
            let duration = match ms.kind {
                MoveKind::Dash { speed, duration } => {
                    m.dash = Some(Dash {
                        dir,
                        speed,
                        until: now.wrapping_add(duration),
                        stop_on_hit: false,
                    });
                    duration
                }
                MoveKind::Charge {
                    speed,
                    duration,
                    stop_on_hit,
                } => {
                    m.dash = Some(Dash {
                        dir: fwd,
                        speed,
                        until: now.wrapping_add(duration),
                        stop_on_hit,
                    });
                    duration
                }
                MoveKind::Leap { forward, up } => {
                    m.mv.velocity += dir * forward + Vec3::new(0.0, 0.0, up);
                    m.mv.on_ground = false;
                    ms_ticks(250, dt)
                }
                MoveKind::Blink { distance } => {
                    // Hull-traced along the facing; never through geometry (VOCABULARY.md 5.5).
                    let start = m.mv.origin;
                    let end = start + fwd * distance;
                    let tr = world.trace(m.mv.hull, start, end);
                    if !tr.start_solid && !tr.all_solid {
                        m.mv.origin = crate::movement::nudge_position(world, m.mv.hull, tr.end);
                    }
                    m.mv.velocity = Vec3::ZERO;
                    0
                }
            };
            m.evade_until = now.wrapping_add(duration).wrapping_add(EVADING_GRACE_TICKS);
            if ms.iframes > 0 {
                m.iframes_until = now.wrapping_add(ms.iframes);
            }
        }
        // Guard verbs live in the guard slot, never in a script.
        Verb::Guard(_) => {}
    }
}

/// Wedge test of VOCABULARY.md 5.1 against one capsule. Returns the point to trace line of
/// sight to when the capsule is inside the arc.
pub fn melee_hit_point(eye: Vec3, yaw: f32, arc: &MeleeArc, target: &Capsule) -> Option<Vec3> {
    let center = target.center();
    let to = center - eye;
    let horiz = to.truncate();
    let dist = horiz.length();
    if dist - target.radius > arc.reach {
        return None;
    }
    let half_height = (target.b.z - target.a.z) * 0.5 + target.radius;
    if to.z.abs() > arc.half_height + half_height {
        return None;
    }
    if dist > 1e-3 {
        let (fwd, _) = yaw_vectors(yaw);
        let cos = fwd.truncate().dot(horiz) / dist;
        let angle = cos.clamp(-1.0, 1.0).acos().to_degrees();
        let allowance = (target.radius / dist.max(target.radius))
            .min(1.0)
            .asin()
            .to_degrees();
        if angle - allowance > arc.arc_deg * 0.5 {
            return None;
        }
    }
    Some(target.closest_axis_point(eye))
}
