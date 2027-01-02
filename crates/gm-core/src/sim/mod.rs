//! The shared zone simulation: players, abilities, projectiles, areas, statuses, guards,
//! melee with lag compensation, deaths and respawns, in the tick order of VOCABULARY.md 7 and
//! the contract of PROTOCOL.md 7.
//!
//! [`step_mover`] is the part both sides run: the client predicts its own [`Mover`] with it and
//! the server runs it for everyone. [`Zone`] is the authoritative container the server drives;
//! it also runs in tests without any networking.

pub mod aim;
pub mod gift;
mod mover;
mod spar;
pub mod test_content;
mod zone;

#[cfg(test)]
mod clock_tests;
#[cfg(test)]
mod tests;

pub use aim::floor_ahead;
pub use mover::{
    Action, CAST_ANIM_NONE, CREEP_SPEED, CROUCH_DROP, CROUCH_TUCK, Company, DUCK_SECS, Dash,
    GuardState, GunState, Input, ItemRefusal, Mover, Nearby, Press, RUN_SPEED, SCOPED_CONE, Script,
    Seat, anim, bar_cell, buttons, capsule_at, command_exit_ticks, cone_deg, cost_of, crouch_step,
    duck_curve, item_refusal, keys_move, kit_use_ticks, melee_hit_point, move_share, other_side,
    press_now, sees, step_mover, view_dir, yaw_toward,
};
pub use spar::Sparring;
pub use zone::{
    Area, DOT_INTERVAL_TICKS, Driver, HEAD_BAND, History, HitKind, INSTANT_AREA_ECHO_MS,
    MAX_CLAIMED_VIEW_LAG, MAX_ENTITY_ID, Player, Projectile, Shot, Spawn, Swing, Zone, ZoneEvent,
    script_anim, script_stances,
};

/// Diminishing returns on controls (MODES.md 4.5): the window within which the second of a
/// kind lasts half and the third does nothing.
pub const CONTROL_WINDOW_MS: u32 = 10_000;

use crate::tick::Tick;

/// Lag compensation bound (PROTOCOL.md 7.4): 13 ticks ≈ 200 ms at 64 Hz.
pub const MAX_REWIND_TICKS: Tick = 13;
/// Interpolation delay a legitimate client adds on top of its one-way latency (PROTOCOL.md 4).
pub const REWIND_ALLOWANCE_TICKS: Tick = 8;
/// Rewind (13) + the longest windup and active window; PROTOCOL.md 7.4.
pub const HISTORY_TICKS: usize = 32;
/// Frame ledger (PROTOCOL.md 4).
pub const MAX_FRAMES_PER_TICK: u32 = 3;
pub const CREDIT_BURST: f32 = 8.0;
pub const MAX_QUEUED_FRAMES: usize = 32;
/// Frames held back so one tick of arrival jitter never starves the simulation (one tick of
/// added latency).
pub const RESERVE_FRAMES: usize = 1;
/// Queue depth from which two frames run per tick to drain a burst.
pub const DRAIN_DEPTH: usize = 4;
/// The silence after which the zone lives a client body's ticks itself, with idle frames
/// (PROTOCOL.md 4): as many ticks owed as the bucket holds credits. Up to that many the
/// client can still bring and the ledger still run; a tick past them it could not have
/// run in time whatever came, so the zone lives it.
pub const SILENCE_TICKS: f32 = CREDIT_BURST;
/// What of a body's owed ticks is forgiven for each tick in which a frame of its client's
/// ran (PROTOCOL.md 4): a clock up to 1/64 slow, a way that grew longer and a client that
/// held back a tick owe nothing after a while; a client that sends slowly to slow its
/// body's time gains a sixty-fourth of it.
pub const OWED_FORGIVEN: f32 = 1.0 / 64.0;
/// A projectile ignores its owner's capsule this long after spawning (VOCABULARY.md 5.2).
pub const PROJECTILE_OWNER_GRACE: Tick = 2;
pub const RESPAWN_MS: u32 = 3000;
/// Seven slotted (MATRIX.md 9) and what comes with them: a chain's stages, a knife
/// (MODES.md 4.3, 3.7).
pub const MAX_ABILITIES: usize = 12;
/// Stamina regeneration pauses this long after a spend (MATRIX.md 6).
pub const REGEN_PAUSE_MS: u32 = 1000;
/// Seated this long, a body rests (SKILLS.md 2).
pub const REST_MS: u32 = 3000;
/// A rest deepens (SKILLS.md 2.1) once the body and all the people of its party have rested
/// for this long with no fight: from then on what the rest gives doubles every
/// `REST_DOUBLE_MS`, until it is `REST_DEEPEST` times the rest's own.
pub const REST_DEEP_MS: u32 = 5000;
/// A fight between people (SKILLS.md 2.3) keeps a rest from deepening for this long after
/// its last blow: five minutes.
pub const PVP_REST_MS: u32 = 300_000;
pub const REST_DOUBLE_MS: u32 = 5000;
pub const REST_DEEPEST: f32 = 16.0;

/// A homing bolt (MODES.md 17) turns toward whom it follows at most this fast, degrees a
/// second: a runner's sidestep it follows, a wall between them it does not go round.
pub const HOMING_DEG_PER_S: f32 = 240.0;

/// A homing bolt's velocity `dt` on: turned toward `to` (the way to whom it follows) by as
/// much as `HOMING_DEG_PER_S` lets it, its pace kept.
pub fn home(vel: glam::Vec3, to: glam::Vec3, dt: f32) -> glam::Vec3 {
    let speed = vel.length();
    let (from, to) = (vel.normalize_or_zero(), to.normalize_or_zero());
    if speed <= 0.0 || to == glam::Vec3::ZERO {
        return vel;
    }
    let angle = from.angle_between(to);
    let most = (HOMING_DEG_PER_S * dt).to_radians();
    if angle <= most {
        return to * speed;
    }
    // Round the axis that takes one to the other; straight back, round any that is across.
    let axis = from.cross(to);
    let axis = if axis.length_squared() > 1.0e-10 {
        axis.normalize()
    } else {
        from.any_orthonormal_vector()
    };
    glam::Quat::from_axis_angle(axis, most) * from * speed
}

/// How many times its own a rest gives that the party has shared for `secs` seconds
/// (SKILLS.md 2.1): 1 for the first `REST_DEEP_MS`, then twice as much every
/// `REST_DOUBLE_MS`, and never more than `REST_DEEPEST`.
pub fn deep_rest(secs: f32) -> f32 {
    let over = (secs - REST_DEEP_MS as f32 / 1000.0).max(0.0);
    (over * 1000.0 / REST_DOUBLE_MS as f32)
        .exp2()
        .min(REST_DEEPEST)
}
/// Standing up from a seat.
pub const STAND_MS: u32 = 500;
/// A kit's use, from the press to the heal (MODES.md 11.3).
pub const KIT_USE_MS: u32 = 1500;
/// The item bar's cells (LOOK.md 3.2): four, after the abilities.
pub const BAR_CELLS: usize = 4;
/// Standing up from the command stance takes this long (COMPANIONS.md 5.1).
pub const COMMAND_EXIT_MS: u32 = 400;
/// The team of creatures in a wild zone (COMPANIONS.md 3.1).
pub const TEAM_WILD: u8 = 3;

/// Wrapping tick difference `a - b`.
pub fn tick_delta(a: Tick, b: Tick) -> i32 {
    a.wrapping_sub(b) as i32
}
