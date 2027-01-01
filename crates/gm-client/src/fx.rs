//! What a fight looks like (LOOK.md 13): the place a swing lands drawn where it lands, a
//! bolt as a streak, an area as a disc on the floor with a burst when it goes off, a spark
//! on whoever is hit. Everything here is coloured, unlit, see-through triangles in the
//! world, made anew every frame from what the snapshot and the own prediction say; the
//! renderer draws them in one call after the bodies, blended, without writing depth.
//!
//! Nothing here decides anything. The wedge is the one `gm_core::sim::melee_hit_point`
//! tests (the reach and the arc of the ability the body is `acting`), so what is drawn is
//! what does the damage; the zone alone says who was hit.

use std::collections::HashMap;

use glam::{Mat4, Quat, Vec3};
use gm_core::geom::{Capsule, sweep_sphere_capsule};
use gm_core::sim::anim;
use gm_core::trace::{CollisionWorld, Hull};
use gm_core::vocab::{DamageType, Status};
use gm_model::fx::{Beat, Row, Subject};

mod arc;
mod arrow;
mod banner;
mod blade;
mod blink;
#[cfg(test)]
mod bolts_one;
mod broken;
mod cut;
mod emblem;
pub mod fire;
mod ghost;
mod gift;
#[cfg(test)]
mod gifted;
mod moves;
mod owned;
mod particles;
#[cfg(test)]
mod plain;
#[cfg(test)]
mod quake;
#[cfg(test)]
mod reach;
pub mod recipes;
mod rock;
mod rubble;
mod seal;
mod shot;
mod solid;
#[cfg(test)]
mod stay;
mod swath;
mod thorn;
mod vine;
mod wake;
#[cfg(test)]
mod warned;
mod wisp;
pub use ghost::JOINTS;
pub use moves::Way;
pub use recipes::Of;
use recipes::{AREA, Book, Ctx, MELEE, Maker, PROJECTILE, Pass, Place, STATUS};

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct FxVertex {
    pub pos: [f32; 3],
    pub color: [f32; 4],
}

type Rgba = [f32; 4];

fn fade(c: Rgba, a: f32) -> Rgba {
    [c[0], c[1], c[2], c[3] * a.clamp(0.0, 1.0)]
}

/// Degrees of arc one segment of a curve covers.
const SEGMENT_DEG: f32 = 7.5;

/// A bullet's mark on the world (MODES.md 10.2): where, which way the wall faces, how old.
struct Decal {
    at: Vec3,
    normal: Vec3,
    age: f32,
}

/// How long a bullet's mark stays, and how long its fading takes at the end.
const DECAL_SECS: f32 = 20.0;
const DECAL_FADE: f32 = 4.0;
/// The most marks kept: the oldest go first.
const DECALS_MAX: usize = 160;
/// A mark's radius, in units.
const DECAL_RADIUS: f32 = 3.5;

/// The frame's triangles.
#[derive(Default)]
pub struct FxMesh {
    pub verts: Vec<FxVertex>,
}

impl FxMesh {
    pub fn clear(&mut self) {
        self.verts.clear();
    }

    fn tri(&mut self, a: (Vec3, Rgba), b: (Vec3, Rgba), c: (Vec3, Rgba)) {
        for (p, color) in [a, b, c] {
            self.verts.push(FxVertex {
                pos: p.to_array(),
                color,
            });
        }
    }

    fn quad(&mut self, a: (Vec3, Rgba), b: (Vec3, Rgba), c: (Vec3, Rgba), d: (Vec3, Rgba)) {
        self.tri(a, b, c);
        self.tri(a, c, d);
    }

    /// A disc of radius `r` lying on a surface that faces `normal`, lifted a little off it
    /// so that it is drawn over the wall and not in it: a bullet's mark (MODES.md 10.2).
    /// Dark in the middle, fading to nothing at the rim.
    pub fn disc(&mut self, at: Vec3, normal: Vec3, r: f32, ink: Rgba) {
        let n = normal.normalize_or(Vec3::Z);
        let seed = if n.z.abs() < 0.9 { Vec3::Z } else { Vec3::X };
        let u = seed.cross(n).normalize_or(Vec3::X);
        let v = n.cross(u);
        let c = at + n * 0.6;
        let rim = fade(ink, 0.0);
        let steps = 10;
        for k in 0..steps {
            let a0 = k as f32 / steps as f32 * std::f32::consts::TAU;
            let a1 = (k + 1) as f32 / steps as f32 * std::f32::consts::TAU;
            let p0 = c + (u * a0.cos() + v * a0.sin()) * r;
            let p1 = c + (u * a1.cos() + v * a1.sin()) * r;
            self.tri((c, ink), (p0, rim), (p1, rim));
            self.tri((c, ink), (p1, rim), (p0, rim));
        }
    }

    /// A soft dark disc of two rings about `centre`: `mid` and `rim` are the points of the
    /// inner and the outer ring in order (as many of each), `dark` the darkness of the
    /// middle, and each rim point has its own share of it at the inner ring (0 where the
    /// ground under it is not the ground under the middle). A body's shadow (LOOK.md 14).
    fn shadow(&mut self, centre: Vec3, mid: &[(Vec3, f32)], rim: &[Vec3], dark: f32) {
        let ink = |a: f32| [0.0, 0.0, 0.0, a];
        let n = mid.len().min(rim.len());
        for i in 0..n {
            let j = (i + 1) % n;
            let (m0, m1) = (
                (mid[i].0, ink(dark * BLOB_MID * mid[i].1)),
                (mid[j].0, ink(dark * BLOB_MID * mid[j].1)),
            );
            self.tri((centre, ink(dark)), m0, m1);
            self.quad(m0, (rim[i], ink(0.0)), (rim[j], ink(0.0)), m1);
        }
    }

    /// A piece of a ring lying flat at `centre.z`: between the radii `r0` and `r1` and the
    /// angles `a0` and `a1` (degrees, counter-clockwise from +X, as a yaw is). `ink` gives
    /// the colours at the inner and the outer edge for a place along the angle (0 at `a0`,
    /// 1 at `a1`).
    pub fn sector_with(
        &mut self,
        centre: Vec3,
        (a0, a1): (f32, f32),
        (r0, r1): (f32, f32),
        ink: impl Fn(f32) -> (Rgba, Rgba),
    ) {
        if r1 <= r0 || a1 <= a0 {
            return;
        }
        let steps = ((a1 - a0) / SEGMENT_DEG).ceil().max(1.0) as usize;
        let at = |u: f32, r: f32| {
            let (sin, cos) = (a0 + (a1 - a0) * u).to_radians().sin_cos();
            centre + Vec3::new(cos * r, sin * r, 0.0)
        };
        for i in 0..steps {
            let (u0, u1) = (i as f32 / steps as f32, (i + 1) as f32 / steps as f32);
            let ((in0, out0), (in1, out1)) = (ink(u0), ink(u1));
            self.quad(
                (at(u0, r0), in0),
                (at(u0, r1), out0),
                (at(u1, r1), out1),
                (at(u1, r0), in1),
            );
        }
    }

    /// The same in one colour inside and one outside.
    pub fn sector(
        &mut self,
        centre: Vec3,
        angles: (f32, f32),
        radii: (f32, f32),
        inner: Rgba,
        outer: Rgba,
    ) {
        self.sector_with(centre, angles, radii, |_| (inner, outer));
    }

    /// A band standing on an arc of radius `r` round `centre`, from `z0` to `z1` over
    /// `centre.z`: what a blade leaves in the air. `ink` gives the colours at the lower
    /// and the upper edge for a place along the angle (0 at `a0`, 1 at `a1`).
    pub fn band_with(
        &mut self,
        centre: Vec3,
        (a0, a1): (f32, f32),
        r: f32,
        (z0, z1): (f32, f32),
        ink: impl Fn(f32) -> (Rgba, Rgba),
    ) {
        if a1 <= a0 || z1 <= z0 {
            return;
        }
        let steps = ((a1 - a0) / SEGMENT_DEG).ceil().max(1.0) as usize;
        let at = |u: f32, z: f32| {
            let (sin, cos) = (a0 + (a1 - a0) * u).to_radians().sin_cos();
            centre + Vec3::new(cos * r, sin * r, z)
        };
        for i in 0..steps {
            let (u0, u1) = (i as f32 / steps as f32, (i + 1) as f32 / steps as f32);
            let ((low0, high0), (low1, high1)) = (ink(u0), ink(u1));
            self.quad(
                (at(u0, z0), low0),
                (at(u1, z0), low1),
                (at(u1, z1), high1),
                (at(u0, z1), high0),
            );
        }
    }

    /// A piece of a ring as `sector_with`, in segments of `step` degrees: the large circles
    /// of a kit at 15 (SORCERESS-KIT.md 6: half the triangles of 7.5).
    pub fn sector_step(
        &mut self,
        centre: Vec3,
        (a0, a1): (f32, f32),
        (r0, r1): (f32, f32),
        step: f32,
        ink: impl Fn(f32) -> (Rgba, Rgba),
    ) {
        if r1 <= r0 || a1 <= a0 {
            return;
        }
        let steps = ((a1 - a0) / step).ceil().max(1.0) as usize;
        let at = |u: f32, r: f32| {
            let (sin, cos) = (a0 + (a1 - a0) * u).to_radians().sin_cos();
            centre + Vec3::new(cos * r, sin * r, 0.0)
        };
        for i in 0..steps {
            let (u0, u1) = (i as f32 / steps as f32, (i + 1) as f32 / steps as f32);
            let ((in0, out0), (in1, out1)) = (ink(u0), ink(u1));
            self.quad(
                (at(u0, r0), in0),
                (at(u0, r1), out0),
                (at(u1, r1), out1),
                (at(u1, r0), in1),
            );
        }
    }

    /// A band as `band_with`, in segments of `step` degrees, whose foot and top are a
    /// function of the place along the angle (0 at `a0`, 1 at `a1`): a blade's way that
    /// rises or falls as it crosses, thinned to a point at its ends (SOLDIER-KIT.md 2.2).
    pub fn band_along(
        &mut self,
        centre: Vec3,
        (a0, a1): (f32, f32),
        r: f32,
        step: f32,
        z: impl Fn(f32) -> (f32, f32),
        ink: impl Fn(f32) -> (Rgba, Rgba),
    ) {
        if a1 <= a0 {
            return;
        }
        let steps = ((a1 - a0) / step).ceil().max(1.0) as usize;
        let at = |u: f32, z: f32| {
            let (sin, cos) = (a0 + (a1 - a0) * u).to_radians().sin_cos();
            centre + Vec3::new(cos * r, sin * r, z)
        };
        for i in 0..steps {
            let (u0, u1) = (i as f32 / steps as f32, (i + 1) as f32 / steps as f32);
            let ((low0, high0), (low1, high1)) = (ink(u0), ink(u1));
            let ((foot0, top0), (foot1, top1)) = (z(u0), z(u1));
            self.quad(
                (at(u0, foot0), low0),
                (at(u1, foot1), low1),
                (at(u1, top1), high1),
                (at(u0, top0), high0),
            );
        }
    }

    /// A flame (SORCERESS-KIT.md 0.5): one triangle facing `eye`, its base `half` either
    /// side of `base` in one colour, its apex at `tip` in another.
    pub fn tongue(
        &mut self,
        base: Vec3,
        tip: Vec3,
        half: f32,
        eye: Vec3,
        base_ink: Rgba,
        tip_ink: Rgba,
    ) {
        let side = (tip - base).cross(eye - base);
        if side.length_squared() < 1e-9 {
            return;
        }
        let side = side.normalize() * half;
        self.tri(
            (base - side, base_ink),
            (base + side, base_ink),
            (tip, tip_ink),
        );
    }

    /// A line on the floor from `a` to `b`, `width` across.
    pub fn line(&mut self, a: Vec3, b: Vec3, width: f32, color: Rgba) {
        let along = (b - a).truncate();
        if along.length_squared() < 1e-6 {
            return;
        }
        let side = Vec3::new(-along.y, along.x, 0.0).normalize() * (width * 0.5);
        self.quad(
            (a - side, color),
            (a + side, color),
            (b + side, color),
            (b - side, color),
        );
    }

    /// A wall standing on a circle of radius `r` round `centre`, `height` high: the burst
    /// of a blast.
    pub fn wall(&mut self, centre: Vec3, r: f32, height: f32, bottom: Rgba, top: Rgba) {
        let steps = (360.0 / (SEGMENT_DEG * 2.0)) as usize;
        let at = |i: usize| {
            let (sin, cos) = (i as f32 / steps as f32 * std::f32::consts::TAU).sin_cos();
            centre + Vec3::new(cos * r, sin * r, 0.0)
        };
        let up = Vec3::Z * height;
        for i in 0..steps {
            let (p, q) = (at(i), at(i + 1));
            self.quad((p, bottom), (q, bottom), (q + up, top), (p + up, top));
        }
    }

    /// A ribbon from `tail` to `head` that faces `eye`: a bolt in flight, a spark's ray.
    pub fn streak(
        &mut self,
        tail: Vec3,
        head: Vec3,
        half_width: f32,
        eye: Vec3,
        tail_ink: Rgba,
        head_ink: Rgba,
    ) {
        let along = head - tail;
        let side = along.cross(eye - head);
        if side.length_squared() < 1e-9 {
            return;
        }
        let side = side.normalize() * half_width;
        self.quad(
            (tail - side, tail_ink),
            (tail + side, tail_ink),
            (head + side, head_ink),
            (head - side, head_ink),
        );
    }

    /// A small diamond at `at` that faces `eye`.
    pub fn glint(&mut self, at: Vec3, r: f32, eye: Vec3, color: Rgba) {
        let to = (eye - at).normalize_or(Vec3::X);
        let right = to.cross(Vec3::Z).normalize_or(Vec3::Y) * r;
        let up = right.cross(to).normalize_or(Vec3::Z) * r;
        let edge = fade(color, 0.0);
        for (p, q) in [(right, up), (up, -right), (-right, -up), (-up, right)] {
            self.tri((at, color), (at + p, edge), (at + q, edge));
        }
    }
}

/// Whose it is: what colour it is drawn in.
/// A body's shadow on the ground (LOOK.md 14): how dark its middle is, how much of that
/// is left at the inner ring, the two rings' radii, how many points each has, how far
/// under a body's feet the ground may be and still take it, and how far the ground under
/// a point of a ring may stand above or below the ground under the middle.
const BLOB_DARK: f32 = 0.66;
const BLOB_MID: f32 = 0.85;
const BLOB_RADII: (f32, f32) = (16.0, 32.0);
const BLOB_POINTS: usize = 8;
pub const BLOB_REACH: f32 = 96.0;
const BLOB_STEP: f32 = 20.0;
/// How far over the ground a shadow is drawn, so that it is over it and not in it.
const BLOB_LIFT: f32 = 0.6;
/// Beyond this from the eye a shadow lies flat: nobody sees it bend over a step there.
const BLOB_FLAT_BEYOND: f32 = 1400.0;

/// The shadows of the bodies whose feet are at `feet`, each on the ground under it: fainter
/// the higher the body is over it and gone at `BLOB_REACH`, and laid over what the ground
/// does within a step (a stair, a kerb), so that it neither floats past an edge nor sinks
/// into a riser. Where the ground under a point of its rim is further off than a step
/// (a ledge, a wall), the shadow ends there.
/// A body drawn larger than its frame (a boss, CONTENT.md 3.2) casts as much more.
pub fn blobs(world: &dyn CollisionWorld, feet: &[(Vec3, f32)], eye: Vec3, mesh: &mut FxMesh) {
    for &(at, size) in feet {
        let radii = (BLOB_RADII.0 * size, BLOB_RADII.1 * size);
        let from = at + Vec3::Z * 8.0;
        let down = world.trace(Hull::Point, from, from - Vec3::Z * (BLOB_REACH + 8.0));
        if down.start_solid || down.fraction >= 1.0 {
            continue;
        }
        let ground = down.end;
        let dark = BLOB_DARK * (1.0 - ((at.z - ground.z) / BLOB_REACH).clamp(0.0, 1.0));
        if dark <= 0.01 {
            continue;
        }
        let flat = (ground - eye).length() > BLOB_FLAT_BEYOND;
        let mut mid = [(Vec3::ZERO, 0.0); BLOB_POINTS];
        let mut rim = [Vec3::ZERO; BLOB_POINTS];
        for i in 0..BLOB_POINTS {
            let (sin, cos) = (i as f32 / BLOB_POINTS as f32 * std::f32::consts::TAU).sin_cos();
            let out = Vec3::new(cos, sin, 0.0);
            // The ground under this point of the rim, if it is within a step of the middle's.
            let top = ground + out * radii.1 + Vec3::Z * BLOB_STEP;
            let under = if flat {
                None
            } else {
                let t = world.trace(Hull::Point, top, top - Vec3::Z * 2.0 * BLOB_STEP);
                Some(t).filter(|t| !t.start_solid && t.fraction < 1.0)
            };
            let (z, share) = match (flat, under) {
                (true, _) => (ground.z, 1.0),
                (false, Some(t)) => (t.end.z, 1.0),
                (false, None) => (ground.z, 0.0),
            };
            let lift = Vec3::Z * BLOB_LIFT;
            rim[i] = Vec3::new(top.x, top.y, z) + lift;
            // The inner ring lies between the middle's ground and the rim's.
            let k = radii.0 / radii.1;
            let p = ground + out * radii.0;
            mid[i] = (
                Vec3::new(p.x, p.y, ground.z + (z - ground.z) * k) + lift,
                share,
            );
        }
        mesh.shadow(ground + Vec3::Z * BLOB_LIFT, &mid, &rim, dark);
    }
}

/// The shadows under the paperdoll's bodies (LOOK.md 14): flat, at the feet of each body
/// among `draws` (a body's own draw and what it wears stand at one place; what it holds
/// is placed by `attach`).
pub fn doll_blobs(draws: &[crate::characters::CharacterDraw], mesh: &mut FxMesh) {
    let mut done: Vec<Vec3> = Vec::new();
    for d in draws.iter().filter(|d| d.attach.is_none()) {
        let at = d.world.w_axis.truncate();
        if done.iter().any(|p| (*p - at).length() < 1.0) {
            continue;
        }
        done.push(at);
        let ring = |r: f32| {
            let mut points = [Vec3::ZERO; BLOB_POINTS];
            for (i, p) in points.iter_mut().enumerate() {
                let (sin, cos) = (i as f32 / BLOB_POINTS as f32 * std::f32::consts::TAU).sin_cos();
                *p = at + Vec3::new(cos * r, sin * r, BLOB_LIFT);
            }
            points
        };
        let mid = ring(BLOB_RADII.0).map(|p| (p, 1.0));
        mesh.shadow(
            at + Vec3::Z * BLOB_LIFT,
            &mid,
            &ring(BLOB_RADII.1),
            BLOB_DARK,
        );
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Own,
    Friend,
    Foe,
}

impl Side {
    /// Its bit of a layer's `for`.
    fn bit(self) -> u8 {
        match self {
            Side::Own => 1,
            Side::Friend => 2,
            Side::Foe => 4,
        }
    }
}

/// The wedge of a swing (VOCABULARY.md 5.1) and its times in seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Swing {
    pub reach: f32,
    pub arc_deg: f32,
    pub windup: f32,
    pub active: f32,
}

/// A body as the frame has it.
#[derive(Clone, Copy, Debug)]
pub struct Fighter {
    pub key: u32,
    pub feet: Vec3,
    /// How far over the feet a blade passes (`chest_of`); the name and the numbers hang
    /// over it.
    pub chest: f32,
    pub yaw: f32,
    pub anim: u8,
    /// The swing of the ability it is acting, when that is a swing and is known.
    pub swing: Option<Swing>,
    pub side: Side,
    /// Its health, when the frame knows it.
    pub health: Option<u16>,
}

/// How far over the feet a body's chest is: a standing body's, or a crouched one's,
/// `CROUCH_DROP` lower (MODES.md 3.5), so the name and the numbers over the head come
/// down with it.
pub fn chest_of(crouched: bool) -> f32 {
    if crouched {
        32.0 - gm_core::sim::CROUCH_DROP
    } else {
        32.0
    }
}

struct Seen {
    anim: u8,
    /// Seconds in this stance.
    since: f32,
    health: Option<u16>,
    frame: u64,
    /// The ability it was last told to act, while it has stayed in the frames.
    acted: Of,
    /// How far over its feet its chest is.
    chest: f32,
    /// Where its feet were when it was last seen.
    feet: Vec3,
    /// About where it holds what it lets go: before its chest.
    hands: Vec3,
    /// Seconds since it last stood in a parry's stance (`Effects::answers`).
    parried: f32,
}

/// A moment of a beat (LOOK.md 13.14: a slash, a spark, a burst): the look it draws, where
/// it was made, the row's numbers it draws from, what it is drawn for, how long ago it was
/// made and how long it stays.
struct Moment {
    look: u16,
    place: Place,
    row: Row,
    ctx: Ctx,
    age: f32,
    lasts: f32,
    /// The body that made it, when a layer of it stands on that body's pose; and the
    /// pose's points as they were when it was made (none: at rest), once the body was posed.
    owner: Option<u32>,
    points: Option<Option<Vec<Vec3>>>,
    /// Made on the own prediction's tick, of an area the zone has not shown yet (`let_go`):
    /// the body that let it go; taken away with a cast the zone turns out to have stopped.
    early: Option<u32>,
    /// The body it goes with, when it stands on a body and not where it was made (what a body
    /// put on itself): its place is that body's in each frame.
    with: Option<u32>,
    /// The end of an area: the look of what stood there and for how long it had, which goes on
    /// being drawn, thinner and sunk, while the end lasts.
    stood: Option<(u16, f32)>,
    /// A knife stuck in a body: that body, and where in it from its feet.
    stuck: Option<(u32, Vec3)>,
    /// A ball's spark: drawn smaller close before the eye (`shot::near_the_eye`).
    ball: bool,
}

/// An area that lies in the zone, as it was first seen: what it is of and who laid it, where
/// and how large, for how long now and the frame it was last seen in.
struct Lies {
    of: Of,
    by: Option<u32>,
    place: Place,
    row: Row,
    ctx: Ctx,
    /// Seconds from one of its pulses to the next, 0 for one that does not pulse.
    every: f32,
    age: f32,
    frame: u64,
    /// It warned, and its blow has been drawn: what is left of it in the zone shows nothing.
    struck: bool,
}

impl Lies {
    /// How far from one of its pulses it is, in seconds.
    fn off_pulse(&self) -> f32 {
        let since = self.age.rem_euclid(self.every.max(1e-3));
        since.min(self.every - since)
    }
}

/// How near one of an area's pulses, in seconds, the zone's word of a blow is to be that
/// pulse's: the word and the area are drawn by one clock, a few frames apart at the most.
const PULSE_NEAR: f32 = 0.15;

/// An area a body's own prediction let go (`Effects::let_go`): its release is in the air
/// already, and the zone's area of it, when it comes, makes no second one.
struct LetGo {
    by: u32,
    of: Of,
    age: f32,
}

/// How long the zone's area of a release drawn early is waited for: past it the area is
/// taken for another cast's (a round trip and the others' delay are well under it, and no
/// cooldown of an area is).
const LET_GO_SECS: f32 = 1.0;

/// A status a body is seen to carry (`Effects::carries`): for how long now, and the frame it
/// was last seen in.
struct Carried {
    key: u32,
    bit: u8,
    age: f32,
    frame: u64,
}

/// An area let go whose ability has a `caught` to show, and does no blow whose word would tell
/// whom it caught: the statuses it lays say it, as the zone gives them to the bodies.
struct Catch {
    by: Option<u32>,
    of: Of,
    at: Vec3,
    radius: f32,
    lays: u32,
    /// It took the banes off whom it caught.
    washes: bool,
    age: f32,
}

/// The statuses a body was seen to get, or a bane it was seen to lose, waiting for the area
/// that laid them or washed it off: the frame that
/// has both may be told of either first.
struct Gained {
    key: u32,
    bits: u32,
    /// It lost a bane, and gained none.
    washed: bool,
    at: Vec3,
    side: Side,
    age: f32,
}

/// How long an area waits for the bodies it caught (the own one is drawn a round trip before
/// the zone's word of them), and a body for the area; how far past its edge a body's middle
/// may stand.
const CATCH_SECS: f32 = 0.6;
const GAINED_SECS: f32 = 0.2;
const CATCH_ROOM: f32 = 40.0;
/// A script that has let everything go by then is one of a tick or two: at once.
pub const AT_ONCE: f32 = 0.05;
/// An eye this near a body's own is inside it (the first person): what burns round a body that
/// carries a status is not drawn before it.
const EYE_INSIDE: f32 = 28.0;

/// How far before where a blow landed its mark is drawn for an eye that is near, in units: the
/// half of a broad body.
const HIT_BEFORE: f32 = 26.0;

/// How much of a swath's band and of its strength is left along the weapon in the first
/// person's view.
const IN_VIEW: (f32, f32) = (0.55, 0.6);

/// A lasting beat of a body whose layers on its pose wait for the frame to pose it.
struct Pending {
    key: u32,
    look: u16,
    place: Place,
    row: Row,
    t: f32,
    own: f32,
    ctx: Ctx,
}

/// What a bolt is drawn by: the ability it is of, the kind of its damage where the frame
/// knows it, and whose it is.
#[derive(Clone, Copy, Debug)]
pub struct By {
    pub of: Of,
    pub damage: Option<DamageType>,
    pub side: Side,
}

/// Where an own bolt met the world and no body (MODES.md 15.5): the dust of it, and, of an
/// arrow, the arrow, standing the way it flew.
struct Struck {
    at: Vec3,
    way: Vec3,
    arrow: bool,
    /// What stands there is a knife, not an arrow.
    knife: bool,
    age: f32,
}

/// How long the dust of it rises, how long an arrow stands, and how long its going takes; the
/// most kept, the oldest forgotten first.
const DUST_SECS: f32 = 0.45;
const STUCK_SECS: f32 = 20.0;
const STUCK_FADE: f32 = 1.5;
const STRUCK_MAX: usize = 48;
/// How much of an arrow stands out of what it struck, in units.
const STUCK_LONG: f32 = 18.0;
/// A thrown knife there: how long, and its blade's half width.
const STUCK_KNIFE: (f32, f32) = (20.0, 1.9);
/// A bolt as fast as this is a bullet: the zone tells of its mark (`Effects::impact`).
const BULLET: f32 = 10_000.0;

/// A bolt the own body let go, as its prediction has it.
#[derive(Clone, Debug)]
pub struct Shot {
    /// The client tick that let it go: the zone's bolt of it names the same (PROTOCOL.md 5).
    pub tick: u32,
    pub from: Vec3,
    pub vel: Vec3,
    /// What pulls it down, in units a second squared.
    pub fall: f32,
    pub radius: f32,
    /// How long it flies, in seconds, and how many bodies it goes through.
    pub life: f32,
    pub pierce: u8,
    /// What it is drawn by: its ability's recipe, in its damage's ink.
    pub ink: By,
}

/// How the First Person style draws the own bolt (MODES.md 3.3): what is tested flies from
/// the eye along the look, and what is seen leaves the weapon and meets that line at the
/// point under the sight.
#[derive(Clone, Copy, Debug)]
pub struct FromHand {
    /// Where the weapon lets it go, from the eye.
    pub aside: Vec3,
    /// How long it flies to the point under the sight, in seconds: on the line from there.
    pub meets: f32,
    /// The weapon burns powder: its shot leaves the barrel in a flash. Nothing else does.
    pub powder: bool,
}

/// Nearer to the eye than this a bolt let go without powder is drawn smaller, by as much as
/// it is nearer: its head's halo is 12 units to a side, and 16 from the eye that was a third
/// of the frame at every arrow.
const BOLT_NEAR: f32 = 320.0;

impl FromHand {
    /// How far beside its line the bolt is drawn after `age` seconds, and how that changes a
    /// second.
    fn at(&self, age: f32) -> (Vec3, Vec3) {
        let left = 1.0 - age / self.meets.max(1.0e-4);
        if left <= 0.0 {
            return (Vec3::ZERO, Vec3::ZERO);
        }
        (self.aside * left, -self.aside / self.meets.max(1.0e-4))
    }
}

/// The own bolt, drawn by this client from the hand to its end: one bolt, at one pace. The
/// zone's bolt of the same shot is never drawn beside it (LOOK.md 13.8): it says which way
/// the shot truly went and where it ended.
#[derive(Clone)]
struct Tracer {
    shot: Shot,
    pos: Vec3,
    age: f32,
    /// When it ends: its life, or sooner by what it met or what the zone said.
    end: f32,
    /// The zone's bolt of it, once known; how far that one's line leaves the predicted one,
    /// in units a second; and how much of that is taken by now.
    id: Option<u32>,
    bend: Vec3,
    bent: f32,
    /// Bodies it went through.
    through: Vec<u32>,
    /// How it is drawn from the weapon to its line, in the First Person style.
    hand: Option<FromHand>,
    /// It is an arrow or a crossbow's bolt: it sticks where it meets the world.
    arrow: bool,
    /// It has just met the world, and no body.
    struck: bool,
    over: bool,
    /// Its end is where it met something: a wall or a body in this picture, or what the
    /// zone's bolt met before its time was up (`heard`); and whether that was heard yet.
    met: bool,
    sounded: bool,
    homes: bool,
    follows: Option<u32>,
    /// It goes to whom it follows and meets nothing on its way (`Tracer::comes`).
    gift: bool,
    beside: Option<Vec3>,
    /// How far beside its line it is drawn, one of several let go at once (`fx/shot.rs`).
    lane: Vec3,
    /// The way it was drawn to fly, for what it leaves behind (`wake.rs`).
    path: wake::Path,
}

impl Tracer {
    fn new(shot: Shot) -> Tracer {
        Tracer {
            pos: shot.from,
            age: 0.0,
            end: shot.life,
            id: None,
            bend: Vec3::ZERO,
            bent: 0.0,
            through: Vec::new(),
            hand: None,
            arrow: false,
            struck: false,
            over: false,
            met: false,
            sounded: false,
            homes: false,
            follows: None,
            gift: false,
            beside: None,
            lane: Vec3::ZERO,
            path: wake::Path::default(),
            shot,
        }
    }

    /// Where its drawn flight ended on something, the first time this is asked after it
    /// did: its impact (FEEL.md 3.4).
    fn landed(&mut self) -> Option<Vec3> {
        let first = self.met && !self.sounded;
        self.sounded |= first;
        first.then_some(self.pos)
    }

    fn at(&self, age: f32) -> Vec3 {
        let v = self.shot.vel + self.bend * self.bent;
        self.shot.from + v * age - Vec3::Z * (0.5 * self.shot.fall * age * age)
    }

    /// How long this bolt takes to a point of its way.
    fn time_to(&self, p: Vec3) -> f32 {
        (p - self.shot.from).length() / self.shot.vel.length().max(1.0)
    }

    fn takes(&mut self, pos: Vec3, vel: Vec3) {
        self.pos = pos;
        self.shot.from = pos - vel * self.age;
        self.shot.vel = vel;
        self.shot.fall = 0.0;
        self.bend = Vec3::ZERO;
    }

    fn rides(&mut self, pos: Vec3, vel: Vec3, dt: f32) {
        let vel = if vel.length_squared() > 1.0 {
            vel
        } else {
            self.shot.vel
        };
        let beside = self.beside.unwrap_or(self.pos - pos);
        let beside = beside - beside.clamp_length_max(vel.length() * RIDE_CLOSES * dt);
        self.beside = Some(beside);
        let to = pos + beside;
        self.end -= (to - self.pos).dot(vel) / vel.length_squared();
        self.takes(to, vel);
    }

    /// How long until it is drawn at `at`, a place on its way that it has not come to yet.
    fn until(&self, at: Vec3) -> Option<f32> {
        let there = self.time_to(at);
        let turns = if self.homes { 0.5 } else { 0.0 };
        let room = 24.0 + (at - self.pos).length() * turns;
        let on_its_way = (at - self.at(there)).length() < room;
        (!self.over && on_its_way && there > self.age).then_some(there - self.age)
    }

    /// `dt` on: along its way until the first wall or body that stops it, where it is drawn
    /// once more; the frame after that it is over. Returns where its drawn flight ended
    /// this frame, when it ended on something (`landed`): the frame it is drawn at its end,
    /// or, when the zone's word of its end came after the drawn bolt had passed that place,
    /// the frame it is no longer drawn.
    fn fly(
        &mut self,
        dt: f32,
        world: &dyn CollisionWorld,
        bodies: &[(u32, Capsule)],
    ) -> Option<Vec3> {
        if self.id.is_none() && self.age > UNHEARD_SECS {
            self.end = self.end.min(self.age);
        }
        self.over |= self.age >= self.end;
        self.age += dt;
        if self.over {
            return self.landed();
        }
        if self.gift {
            return self.comes(dt, bodies);
        }
        if self.id.is_some() {
            self.bent = (self.bent + dt / BEND_SECS).min(1.0);
        }
        let was = self.pos;
        let followed = bodies.iter().find(|(id, _)| self.follows == Some(*id));
        if let Some((_, cap)) = followed {
            let vel = self.shot.vel + self.bend * self.bent;
            self.age -= dt;
            self.takes(was, gm_core::sim::home(vel, cap.center() - was, dt));
            self.age += dt;
        }
        let next = self.at(self.age.min(self.end));
        let wall = world.trace(Hull::Point, was, next).fraction;
        let mut met: Vec<(f32, u32)> = bodies
            .iter()
            .filter(|(id, _)| !self.through.contains(id))
            .filter_map(|(id, cap)| {
                let mut radius = self.shot.radius;
                if self.hand.is_some() {
                    radius = gm_core::sim::aim::sight_radius(radius, self.shot.from, cap);
                }
                sweep_sphere_capsule(was, next, radius, cap).map(|f| (f, *id))
            })
            .filter(|(f, _)| *f <= wall)
            .collect();
        met.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut stop = wall;
        self.struck = wall < 1.0;
        for (f, id) in met {
            if self.through.len() >= self.shot.pierce as usize {
                stop = f;
                self.struck = false;
                break;
            }
            self.through.push(id);
        }
        self.pos = was.lerp(next, stop);
        if stop < 1.0 {
            self.end = self.age;
            self.met = true;
        }
        if self.age >= self.end {
            self.landed()
        } else {
            None
        }
    }
}

/// What a number over a body says (LOOK.md 13.8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blow {
    /// The own hand took this off another body.
    Dealt,
    /// The own body lost this.
    Taken,
    /// The own body got this back.
    Healed,
    /// The own hand's Regen gave another body this back.
    Mended,
    /// The own hand's blow was all taken by a block.
    Blocked,
    /// Another's hand took this off another body (13.13): small.
    Seen,
    /// Another's Regen gave another body this back (13.13): small.
    SeenHealed,
    /// A word about the own guard (START.md 5): it came too early, too late.
    Word(&'static str),
}

/// A number in the air: what a blow did, where, and for how long now.
struct Number {
    at: Vec3,
    amount: u32,
    blow: Blow,
    age: f32,
    /// The blow's element met its match in the body it landed on: `true` where the
    /// body is weak to it, `false` where it shrugs it off.
    matchup: Option<bool>,
}

/// A number over a body as the HUD draws it: the body's head in the world, the words,
/// the colour with its fading in it, and how far it has floated (0 at birth, 1 at the
/// end, quick at first).
#[derive(Clone, Debug, PartialEq)]
pub struct Pop {
    pub at: Vec3,
    pub text: String,
    pub ink: Rgba,
    pub lift: f32,
    pub blow: Blow,
    /// "Weak!" (`true`) or "Resisted" (`false`) after the number.
    pub matchup: Option<bool>,
}

/// An own bolt the zone has said nothing of is drawn this long: longer than a word of it
/// takes over a bad line.
const UNHEARD_SECS: f32 = 0.6;
/// The zone's line is taken over this long, so that the bolt is never seen to jump to it.
const BEND_SECS: f32 = 0.1;
const RIDE_CLOSES: f32 = 0.5;
/// An own bolt that ended is remembered this long: the zone's bolt of it still comes.
const TRACER_KEPT_SECS: f32 = 2.0;
/// A body that was hit is lit for this long.
const FLASH_SECS: f32 = 0.14;
/// A number floats this long, and fades over the last part of it.
const NUMBER_SECS: f32 = 1.1;
const NUMBER_FADE: f32 = 0.35;

/// A bolt of which nothing more is known: drawn by the projectile's own recipe, in the ink
/// of no known damage.
pub const BOLT: By = By {
    of: Of::Unknown,
    damage: None,
    side: Side::Foe,
};

/// A word of the zone's about a blow (FEEL.md 3.5), kept from its arrival until it is
/// shown: what it says, whose hand or Regen it was (0: the world's), and its stamp, the
/// zone's tick as reckoned when it came (`Told::due` says when it is shown).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Word {
    pub stamp: u32,
    pub by: u32,
    pub said: Said,
}

/// What a word of the zone's says.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Said {
    /// A blow took `amount` off `on`'s health where it landed (`at`), after its block took
    /// `absorbed`; `matchup` as `Pop::matchup`; `killed`: it was the death blow; `ability`:
    /// what struck, as a sample's `acting` (0: no ability's).
    Hit {
        on: u32,
        at: Vec3,
        amount: u32,
        absorbed: u32,
        matchup: Option<bool>,
        killed: bool,
        ability: u16,
    },
    /// A Regen gave `on` back `amount`.
    Healed { on: u32, amount: u32 },
    /// The own parry turned `by`'s blow (`MomentKind::Parried`).
    Parried,
}

/// What a frame knows of a blow to come from a word's striker (`Told::due`, FEEL.md 3.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Coming {
    /// Nothing: it is not in the frame, or neither winds up nor is about to strike.
    Nothing,
    /// It winds up, drawn so or in a sample the render tick has not reached, and the
    /// wind-up's end has not come.
    WindUp,
    /// A strike of its is still to be drawn: a sample the render tick has not reached
    /// turns it to the swing, or ends its wind-up.
    Strike,
}

/// The words told and not shown yet, in the order they came.
#[derive(Default)]
pub struct Told {
    words: Vec<Word>,
    /// Words of another's blow on the own body, shown as they came (F2), kept for their
    /// striker's hold, which waits for its drawn strike (`strikers`, FEEL.md 3.6).
    strikers: Vec<Word>,
}

/// The most words kept: many times a render delay's worth of a crowded arena's blows.
const TOLD_MAX: usize = 256;

impl Told {
    pub fn push(&mut self, word: Word) {
        if self.words.len() == TOLD_MAX {
            self.words.remove(0);
        }
        self.words.push(word);
    }

    /// The zone says `victim` died: the last hit told on it was its death blow, whose sound
    /// is the death's (SOUND.md 3).
    pub fn killed(&mut self, victim: u32) {
        let last = self.words.iter_mut().rev().find_map(|w| match &mut w.said {
            Said::Hit { on, killed, .. } if *on == victim => Some(killed),
            _ => None,
        });
        if let Some(killed) = last {
            *killed = true;
        }
    }

    /// Nothing told is shown any more (a zone left).
    pub fn clear(&mut self) {
        self.words.clear();
        self.strikers.clear();
    }

    /// The words of another's blow on the own body shown already (`due`) whose striker is now
    /// drawn at its strike, by the rule another's blow waits by: whose striker's pose a word
    /// holds there (`held_by`; the own body's hold was made as the word came).
    pub fn strikers(&mut self, t: u32, hold: u32, coming: impl Fn(u32) -> Coming) -> Vec<Word> {
        let mut due = Vec::new();
        self.strikers.retain(|w| {
            let waits = match coming(w.by) {
                Coming::Strike => true,
                Coming::WindUp => t < w.stamp.saturating_add(hold),
                Coming::Nothing => false,
            };
            let now = t >= w.stamp && !waits;
            if now {
                due.push(*w);
            }
            !now
        });
        due
    }

    /// The words due at `t`, the whole tick the render tick has reached (as a whole number:
    /// a single holds every tick only to 2^24), in the order they came (FEEL.md 3.5):
    /// a word is due when the render tick has reached its stamp, and a blow of another's
    /// hand no sooner than its striker's drawn strike. `coming` says what the frame knows
    /// of a blow to come from a body, by its id: while a strike of the striker's is still
    /// to be drawn, the word waits for it; while the striker winds up and the end has not
    /// come, at most `hold` ticks past its stamp (a far band's interval: the strike's
    /// sample comes up to that much after the swing's tick, in a wire without loss). The
    /// own hand's blow (`me`'s) is due as it comes,
    /// the own swing being drawn in the present (FEEL.md 9), save one whose own bolt is
    /// drawn still `inbound` to where it landed; so is a blow on the own body, whose
    /// stagger, health and knock-back come with the snapshot (FEEL.md 3.5, review RA1 F2).
    pub fn due(
        &mut self,
        t: u32,
        me: u32,
        hold: u32,
        coming: impl Fn(u32) -> Coming,
        inbound: impl Fn(Vec3) -> bool,
    ) -> Vec<Word> {
        let mut due = Vec::new();
        self.words.retain(|w| {
            let now = match w.said {
                Said::Hit { at, .. } if w.by == me => !inbound(at),
                Said::Hit { on, .. } if on == me => {
                    if self.strikers.len() < TOLD_MAX {
                        self.strikers.push(*w);
                    }
                    true
                }
                _ => {
                    let waits = match coming(w.by) {
                        Coming::Strike => true,
                        Coming::WindUp => t < w.stamp.saturating_add(hold),
                        Coming::Nothing => false,
                    };
                    t >= w.stamp && !waits
                }
            };
            if now {
                due.push(*w);
            }
            !now
        });
        due
    }
}

/// The fight's effects between frames: what was seen of each body, and what is still in
/// the air.
#[derive(Default)]
pub struct Effects {
    /// The recipes the beats are drawn by (LOOK.md 13.14), and what the zone's pack and the
    /// own kit say of their abilities.
    book: Book,
    seen: HashMap<u32, Seen>,
    /// What each body acts this frame, and its cast's seconds: told while the scene is
    /// built (`acting`), forgotten when the frame ends.
    acts: HashMap<u32, (Of, f32)>,
    areas: HashMap<u32, Lies>,
    /// How many of the zone's ticks a second is (`paced`).
    hz: f32,
    /// The areas let go early whose zone's area has not come yet.
    let_go: Vec<LetGo>,
    /// Where the weapons that leave a swath were drawn, oldest first (`posed`): of each body, for
    /// each of what the book's swaths are swept by (`Book::sweepers`).
    swung: HashMap<u32, Vec<Vec<swath::Swung>>>,
    /// The bodies winding up a blow whose strike shows some of the way before it (`lead`): posed
    /// this frame so that it is remembered.
    watched: Vec<u32>,
    /// The own body when its weapon was last in the first person's view, and the frame.
    armed: Option<(u32, u64)>,
    /// Where each of the zone's bolts was first seen, when last, and for how long now: its
    /// streak reaches no further back than that.
    bolts: HashMap<u32, (Vec3, u64, f32)>,
    /// What the others' bolts leave in the air behind them, and what is on its way to the place
    /// of an area (`wake.rs`).
    wakes: HashMap<u32, wake::Wake>,
    /// The others' bolts that break by a look of their own where they meet the world
    /// (`broken.rs`).
    aloft: HashMap<u32, broken::Aloft>,
    /// The far end of what the own right hand holds, and the frame it was there (`fx/arc.rs`).
    root: Option<(u64, Vec3)>,
    /// What each of the others' bolts was first drawn by (`owned.rs`).
    owned: HashMap<u32, owned::Owned>,
    flights: Vec<wake::Flight>,
    /// The moments in the air, by what they stand on: a body's (a slash), a hit's (a
    /// spark), a place's (a burst). Drawn in that order.
    moments: [Vec<Moment>; 3],
    /// The beats of this frame whose layers stand on a pose (`posed` draws them).
    pending: Vec<Pending>,
    /// Whose blow the next word shown is (`hit_of`): what it last acted.
    striker: Option<(Option<u32>, Of)>,
    /// Whether the zone said which ability that blow is of (`hit_by`).
    told: bool,
    /// Where the eye was when the last frame's effects were drawn: what a body's beat
    /// faces, whose layers are drawn before the frame's eye is told.
    eye: std::cell::Cell<Vec3>,
    tracers: Vec<Tracer>,
    numbers: Vec<Number>,
    decals: Vec<Decal>,
    struck: Vec<Struck>,
    flashes: HashMap<u32, f32>,
    /// The statuses with a look that bodies carry, what each body carried when it was last
    /// seen, and what its colours are multiplied by for it, with the frame that said so.
    carried: Vec<Carried>,
    masks: HashMap<u32, (u32, u64, Side)>,
    tints: HashMap<u32, ([f32; 3], u64)>,
    catches: Vec<Catch>,
    gained: Vec<Gained>,
    /// The bodies that may be put elsewhere at once (`blink.rs`).
    blinked: blink::Blinks,
    /// What comes to a body by a bolt that is no blow (`fx/gift.rs`).
    gifts: gift::Gifts,
    /// What the bodies' weapons let go as they shoot (`fx/shot.rs`).
    shots: shot::Shots,
    /// The bodies that carry themselves along or through the air (`moves`).
    going: HashMap<u32, moves::Going>,
    /// The bodies that have just come down from a leap: of which, and how long ago.
    landed: HashMap<u32, (Of, f32)>,
    frame: u64,
    dt: f32,
    /// 1 when the own body was just hurt, running down to 0: the frame's red edge.
    pub own_hurt: f32,
    /// Sparks and slashes made so far: what the strike test counts.
    #[cfg(test)]
    pub(crate) sparked: u32,
    #[cfg(test)]
    pub(crate) slashed: u32,
}

impl Effects {
    /// Effects that draw by the recipes of `book`.
    pub fn with(book: Book) -> Effects {
        Effects {
            book,
            ..Effects::default()
        }
    }

    /// Effects that draw by the committed bundle's recipes, for tests.
    #[cfg(test)]
    pub(crate) fn shipped() -> Effects {
        Effects::with(Book::shipped(None))
    }

    /// A frame begins: everything in the air is `dt` older.
    pub fn begin(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 0.25);
        self.dt = dt;
        self.frame += 1;
        self.pending.clear();
        self.watched.clear();
        for list in &mut self.moments {
            for m in list.iter_mut() {
                m.age += dt;
            }
            list.retain(|m| m.age < m.lasts);
        }
        for l in &mut self.let_go {
            l.age += dt;
        }
        self.let_go.retain(|l| l.age < LET_GO_SECS);
        self.swung.retain(|_, swept| {
            for places in swept.iter_mut() {
                for s in places.iter_mut() {
                    s.age += dt;
                }
                places.retain(|s| s.age < swath::KEPT_SECS);
            }
            swept.iter().any(|places| !places.is_empty())
        });
        self.tracers.retain(|t| t.age < t.end + TRACER_KEPT_SECS);
        self.wakes_on(dt);
        self.shots_begin(dt);
        for f in self.flashes.values_mut() {
            *f -= dt / FLASH_SECS;
        }
        self.flashes.retain(|_, f| *f > 0.0);
        for n in &mut self.numbers {
            n.age += dt;
        }
        self.numbers.retain(|n| n.age < NUMBER_SECS);
        for d in &mut self.decals {
            d.age += dt;
        }
        self.decals.retain(|d| d.age < DECAL_SECS);
        for s in &mut self.struck {
            s.age += dt;
        }
        self.struck
            .retain(|s| s.age < if s.arrow { STUCK_SECS } else { DUST_SECS });
        self.own_hurt = (self.own_hurt - dt * 3.0).max(0.0);
        self.caught(dt);
        self.gifts_begin(dt);
    }

    /// Whom the areas let go lately caught, by the statuses the zone gave the bodies near
    /// them: a `caught` of each, once.
    fn caught(&mut self, dt: f32) {
        for c in &mut self.catches {
            c.age += dt;
        }
        self.catches.retain(|c| c.age < CATCH_SECS);
        let mut found = Vec::new();
        let clean = self.book.status(Status::Cleanse.index());
        self.gained.retain_mut(|g| {
            let near = |c: &&Catch| (g.at - c.at).truncate().length() < c.radius + CATCH_ROOM;
            let laid = |c: &&Catch| c.by != Some(g.key) && c.lays & g.bits != 0;
            let by = self.catches.iter().filter(near).find(laid);
            // (A wash is seen on whoever it cleaned, the caster too, and looks the same
            // whatever washed him. It cleans its caster's side: what a foe of the caster's lost
            // there had run out.)
            let foe = |side: Side| side == Side::Foe;
            let ours = |c: &Catch| {
                let caster = c.by.and_then(|by| self.masks.get(&by));
                caster.is_none_or(|(_, _, side)| foe(*side) == foe(g.side))
            };
            let mut near_ones = self.catches.iter().filter(near);
            let washed = g.washed && near_ones.any(|c| c.washes && ours(c));
            found.extend(by.map(|c| (c.of, g.at, g.side)));
            found.extend(clean.filter(|_| washed).map(|of| (of, g.at, g.side)));
            g.age += dt;
            by.is_none() && !washed && g.age < GAINED_SECS
        });
        for (of, at, side) in found {
            let place = Place {
                at,
                ..Place::default()
            };
            let ctx = Ctx {
                side,
                harmful: true,
                damage: None,
            };
            let (maker, row) = (Maker::Verb(AREA), Row::default());
            self.moment(Beat::Caught, of, maker, place, row, ctx, None);
        }
    }

    /// A body of the frame carries the statuses of `mask`: each that has a recipe of its own
    /// (`status/<key>`, LOOK.md 13.14) draws its `mark` on it while it is there, its `ends`
    /// once as it goes, and their `tint`s are the body's (`tint`). Whoever put it on, and
    /// whoever looks: the mask is the zone's word, the own body's its prediction's. Told once
    /// a frame of every body alive, with `fighter`.
    pub fn carries(&mut self, f: &Fighter, mask: u32, mesh: &mut FxMesh) {
        let (frame, dt) = (self.frame, self.dt);
        let had = self.masks.insert(f.key, (mask, frame, f.side));
        let (was, last) = had.map_or((mask, 0), |(was, last, _)| (was, last));
        let was = if last + 1 == frame { was } else { mask };
        let place = Place {
            body: true,
            feet: f.feet,
            chest: f.chest,
            yaw: f.yaw,
            ..Place::default()
        };
        self.boons_lost(f.key, was, mask);
        let washed = was & !mask & banes() != 0;
        if mask & !was != 0 || washed {
            self.gained.push(Gained {
                key: f.key,
                bits: mask & !was,
                washed,
                at: f.feet + Vec3::Z * f.chest,
                side: f.side,
                age: 0.0,
            });
        }
        let ctx = Ctx {
            side: f.side,
            harmful: false,
            damage: None,
        };
        let row = Row::default();
        let mut tint = [1.0; 3];
        let mut dye = |k: [f32; 3]| (0..3).for_each(|i| tint[i] *= k[i]);
        let inside = (self.eye.get() - f.feet - Vec3::Z * gm_model::fx::EYE_UP).length();
        for bit in 0..gm_core::vocab::Status::ALL.len() as u8 {
            let (now, before) = (mask >> bit & 1 != 0, was >> bit & 1 != 0);
            if !now && !before {
                continue;
            }
            let Some(of) = self.book.status(bit) else {
                continue;
            };
            let maker = Maker::First(PROJECTILE);
            if !now {
                let made = self.moments[0].len();
                self.moment(Beat::Ends, of, maker, place, row, ctx, None);
                for m in &mut self.moments[0][made..] {
                    m.with = Some(f.key);
                }
                continue;
            }
            let of_it = |c: &&mut Carried| (c.key, c.bit) == (f.key, bit);
            let age = match self.carried.iter_mut().find(of_it) {
                Some(c) => {
                    (c.age, c.frame) = (c.age + dt, frame);
                    c.age
                }
                None => {
                    self.carried.push(Carried {
                        key: f.key,
                        bit,
                        age: 0.0,
                        frame,
                    });
                    0.0
                }
            };
            let Some(look) = self.book.find(of, Beat::Mark, maker) else {
                continue;
            };
            dye(self.book.tint(look, age, 0.0, &ctx));
            if inside > EYE_INSIDE {
                let (eye, pass) = (self.eye.get(), Pass::Unposed);
                self.book
                    .draw(look, &place, &row, age, 0.0, &ctx, eye, pass, mesh);
            }
        }
        for m in self.moments.iter().flatten() {
            if m.with == Some(f.key) {
                dye(self.book.tint(m.look, m.age, m.lasts, &m.ctx));
            }
        }
        self.tints.insert(f.key, (tint, frame));
    }

    /// What the colours of a body are multiplied by for what it carries (`carries`).
    pub fn tint(&self, key: u32) -> [f32; 3] {
        self.tints.get(&key).map_or([1.0; 3], |(tint, _)| *tint)
    }

    /// The share of the player's own body that is drawn, for what it carries (`carries`).
    pub fn own_drawn(&self) -> f32 {
        let own = self.carried.iter().filter(|c| c.key == crate::avatars::OWN);
        own.filter_map(|c| {
            let of = self.book.status(c.bit)?;
            let look = self.book.find(of, Beat::Mark, Maker::First(PROJECTILE))?;
            Some(self.book.drawn(look, c.age))
        })
        .product()
    }

    /// The recipes of the bundle, resolved for the zone's pack when there is one (LOOK.md
    /// 13.14): what every beat is drawn by from here on.
    pub fn know(
        &mut self,
        manifest: Option<&gm_model::manifest::Manifest>,
        pack: Option<&gm_core::build::ContentPack>,
    ) {
        self.book = Book::new(manifest, pack);
    }

    /// How many ticks a second the zone runs: what the times of the pack's rows are told in.
    pub fn paced(&mut self, rate: gm_core::tick::TickRate) {
        self.hz = rate.hz() as f32;
    }

    /// The own kit, by the pack's ids of its slots (cheap when it has not changed).
    pub fn kit(&mut self, kit: &gm_core::build::Kit) {
        self.book.kit(kit);
    }

    /// A body acts an ability this frame: its beats are drawn by that row's recipe; `cast`
    /// is its cast's time in seconds, 0 for a blow. Told before `fighter`, every frame.
    pub fn acting(&mut self, key: u32, of: Of, cast: f32) {
        self.acts.insert(key, (of, cast));
    }

    /// The ability the body `key` was last told to act, while it has stayed in the frames:
    /// what its bolt, its area and its blow's word are drawn by where the wire names none.
    pub fn acted(&self, key: u32) -> Of {
        self.seen.get(&key).map_or(Of::Unknown, |s| s.acted)
    }

    /// What another body's bolt is drawn at and by: its owner's last acted ability, where
    /// that row names a recipe of its own (its size and its damage's ink then); else a bolt
    /// of which nothing more is known, at 3 units.
    pub fn bolt_of(&self, owner: u32, side: Side) -> (f32, By) {
        self.bolt_as(self.acted(owner), side)
    }

    /// As `bolt_of`, of a bolt of the ability `of`.
    fn bolt_as(&self, of: Of, side: Side) -> (f32, By) {
        match self.book.bolt(of) {
            (damage, radius) if self.book.named(of) && radius > 0.0 => {
                (radius, By { of, damage, side })
            }
            _ => (3.0, By { side, ..BOLT }),
        }
    }

    /// The next word shown is of a blow of the body `striker`: its spark is drawn by the
    /// recipe of what that body last acted.
    pub fn hit_of(&mut self, striker: u32) {
        self.striker = Some((Some(striker), self.acted(striker)));
    }

    /// As `hit_of`, of a blow the zone says the `ability` of (`FromZone::Hit`, a sample's
    /// `acting`): its spark is that one's, whatever its striker has begun since; where it says
    /// none, as `hit_of`.
    pub fn hit_by(&mut self, striker: u32, ability: u16) {
        self.hit_of(striker);
        self.told = ability != 0;
        if self.told {
            self.striker = Some((Some(striker), Of::acting(ability)));
        }
    }

    /// The next word shown is of a pulse of a lasting harm on the body `key` (its statuses in
    /// `carries`): its spark is that status's own `hit` where one harm alone can have made it
    /// and has one, else the plain spark; never the `hit` of the blow that put it there, once a
    /// second again.
    pub fn hit_by_pulse(&mut self, key: u32) {
        let mask = self.borne(key);
        let harms = [Status::Bleed, Status::Burn, Status::Venom];
        let mut borne = harms.iter().filter(|s| mask & (1 << s.index()) != 0);
        let of = match (borne.next(), borne.next()) {
            (Some(harm), None) => self.book.status(harm.index()),
            _ => None,
        };
        let has = |of: &Of| {
            self.book
                .find(*of, Beat::Hit, Maker::First(MELEE))
                .is_some()
        };
        self.striker = Some((None, of.filter(has).unwrap_or(Of::Unknown)));
    }

    /// The statuses the body `key` was last drawn with (`carries`).
    pub fn borne(&self, key: u32) -> u32 {
        self.masks.get(&key).map_or(0, |(mask, ..)| *mask)
    }

    /// The next word shown is of a blow of the ability `of`.
    pub fn hit_as(&mut self, of: Of) {
        self.striker = Some((None, of));
    }

    /// A moment of `beat` is made: by the recipe of `of`, else of the verb that makes it;
    /// nothing where neither draws the beat.
    #[allow(clippy::too_many_arguments)]
    fn moment(
        &mut self,
        beat: Beat,
        of: Of,
        maker: Maker,
        place: Place,
        row: Row,
        ctx: Ctx,
        owner: Option<u32>,
    ) {
        let Some(look) = self.book.find(of, beat, maker) else {
            return;
        };
        let list = match beat.subject() {
            Subject::Body | Subject::Bolt => 0,
            Subject::Hit => 1,
            Subject::Place => 2,
        };
        self.moments[list].push(Moment {
            look,
            place,
            row,
            ctx,
            age: 0.0,
            lasts: self.book.lasts(look, &row),
            owner: owner.filter(|_| self.book.posed(look)),
            points: None,
            early: None,
            with: None,
            stood: None,
            stuck: None,
            ball: false,
        });
    }

    /// The body `by` put on itself what its ability `of` gives its caster alone (a boon): the
    /// ability's `release`, on that body, which it goes with from there. The own body's is
    /// told by its prediction, on the tick of the press; another's by its cast's one tick
    /// (`fighter`), where a frame samples it. One that is wound up first (a stance taken) is
    /// told by `fighter` of every body, at the end of its wind-up.
    pub fn on_himself(&mut self, by: u32, of: Of, place: Place, side: Side) {
        let made = self.moments[2].len();
        let ctx = Ctx {
            side,
            harmful: false,
            damage: None,
        };
        let maker = Maker::First(PROJECTILE);
        self.moment(
            Beat::Release,
            of,
            maker,
            place,
            Row::default(),
            ctx,
            Some(by),
        );
        for m in &mut self.moments[2][made..] {
            m.with = Some(by);
        }
        // (What stands at the place and not on the body stays there: the smoke he leaves.)
        let place = Place {
            body: false,
            at: place.feet,
            ..place
        };
        if (self.moments[2][made..].iter()).any(|m| self.book.left_there(m.look)) {
            self.moment(Beat::Release, of, maker, place, Row::default(), ctx, None);
        }
    }

    /// An area is let go: the moment it lands (a spell's `release`; made by a bolt, that
    /// bolt's `impact`), at its place, and, where it goes out from a body itself
    /// (`Book::afoot`), by that body too: the layers that stand on the body and its pose
    /// (a breath from between the hands) are drawn there, its feet where the area lies; on
    /// the pose of `by`, or at rest where the frame does not know the body.
    fn released(&mut self, of: Of, place: Place, row: Row, ctx: Ctx, by: Option<u32>) {
        let beat = if self.book.verb(of) == Some(PROJECTILE) {
            Beat::Impact
        } else {
            Beat::Release
        };
        self.moment(beat, of, Maker::Verb(AREA), place, row, ctx, None);
        let caught = self.book.find(of, Beat::Caught, Maker::Verb(AREA));
        self.catching(by, of, place.at, row.radius, caught.is_some());
        if beat == Beat::Release && self.book.afoot(of) {
            let (sin, cos) = place.yaw.to_radians().sin_cos();
            let body = Place {
                body: true,
                feet: place.at - Vec3::new(cos, sin, 0.0) * self.book.ahead(of),
                chest: chest_of(false),
                afoot: true,
                ..place
            };
            let made = self.moments[2].len();
            self.moment(beat, of, Maker::Verb(AREA), body, row, ctx, by);
            for m in &mut self.moments[2][made..] {
                m.with = by.filter(|_| self.book.stands_for(m.look));
            }
        }
    }

    /// An area of `of` pulses at `at`: whom it catches is told by what the bodies near it get
    /// (`shows`: its recipe has a `caught` for that) or lose.
    fn catching(&mut self, by: Option<u32>, of: Of, at: Vec3, radius: f32, shows: bool) {
        let washes = self.book.washes(of);
        if shows || washes {
            self.catches.push(Catch {
                by,
                of,
                at,
                radius,
                lays: if shows { self.book.lays(of) } else { 0 },
                washes,
                age: 0.0,
            });
        }
    }

    /// The body `by` lets an area go on this frame's predicted tick (the own body's: LOOK.md
    /// 13.14, "At once"): its release is made now, where the body stands and the way it
    /// faces, and the zone's area of it, a round trip later, makes none (`area`). `radius`
    /// and `arc` as `area` takes them.
    pub fn let_go(&mut self, by: u32, of: Of, lies: (Vec3, f32), radius: f32, harmful: bool) {
        let made: Vec<usize> = self.moments.iter().map(Vec::len).collect();
        let (place, row, ctx) = self.area_of(of, lies, radius, None, harmful);
        self.released(of, place, row, ctx, Some(by));
        for (list, from) in self.moments.iter_mut().zip(made) {
            for m in &mut list[from..] {
                m.early = Some(by);
            }
        }
        self.let_go.retain(|l| !(l.by == by && l.of == of));
        self.let_go.push(LetGo { by, of, age: 0.0 });
    }

    /// The zone stopped the cast of `by` before it was let go (a stagger, a refusal): what
    /// its prediction drew early of it is taken away, and nothing waits for its area.
    pub fn not_let_go(&mut self, by: u32, of: Of) {
        if !self.let_go.iter().any(|l| l.by == by && l.of == of) {
            return;
        }
        self.let_go.retain(|l| !(l.by == by && l.of == of));
        for list in &mut self.moments {
            list.retain(|m| m.early != Some(by));
        }
    }

    /// Where an area lies and what its beats draw from: its place and the way it was cast,
    /// its size and its cone's whole angle (the caller's, else what the book knows of the
    /// row: all round for a disc, and for a row it does not know).
    fn area_of(
        &self,
        of: Of,
        lies: (Vec3, f32),
        radius: f32,
        arc: Option<f32>,
        harmful: bool,
    ) -> (Place, Row, Ctx) {
        let place = Place {
            at: lies.0,
            // (`off` and the row's arc are about the way it was cast.)
            yaw: lies.1,
            ..Place::default()
        };
        let row = Row {
            radius,
            reach: radius,
            arc_deg: arc.unwrap_or_else(|| self.book.arc(of)),
            delay: self.book.warns(of) as f32 / self.hz.max(1.0),
            ..Row::default()
        };
        let ctx = Ctx {
            side: Side::Foe,
            harmful,
            damage: self.book.bolt(of).0,
        };
        (place, row, ctx)
    }

    /// The bodies whose beats have layers standing on their pose this frame (LOOK.md
    /// 13.14): the frame poses each and says so (`posed`).
    pub fn posing(&self) -> Vec<u32> {
        let moments = self.moments.iter().flatten().filter_map(|m| m.owner);
        let moments = moments.chain(self.rooted().then_some(crate::avatars::OWN));
        let mut keys: Vec<u32> = self.pending.iter().map(|p| p.key).chain(moments).collect();
        keys.extend(&self.watched);
        keys.extend(self.shots_posing());
        keys.sort_unstable();
        keys.dedup();
        keys
    }

    /// The points of a pose the layers stand on: which hand's prop each is of (the first
    /// two are the palms themselves) and where it is in the prop's space.
    pub fn points(&self) -> Vec<(bool, Vec3)> {
        self.book.points()
    }

    /// Where the weapon of `key` is this frame, kept for each of what the swaths are swept by.
    fn swing_on(&mut self, key: u32, points: &[Vec3], quiet: bool) {
        let swept = self.swung.entry(key).or_default();
        for (i, [palm, tip]) in self.book.sweepers(points).enumerate() {
            if swept.len() <= i {
                swept.push(Vec::new());
            }
            swept[i].push(swath::Swung {
                age: 0.0,
                palm,
                tip,
                quiet,
            });
        }
    }

    /// The own body's weapon in the first person's view: its frame and how far it reaches. A
    /// blow whose swath has a `lead` is drawn along it there, thinner than in the world for it
    /// is a hand's width from the eye; no other swath is.
    pub fn in_view(&mut self, key: u32, held: (Mat4, f32), eye: Vec3, mesh: &mut FxMesh) {
        self.armed = Some((key, self.frame));
        let made = self.moments[0].iter().filter(|m| m.owner == Some(key));
        let strikes = made.filter(|m| self.book.led(m.look)).count();
        if strikes == 0 && !self.watched.contains(&key) {
            return;
        }
        let (weapon, reach) = held;
        let mut points: Vec<Vec3> = self.book.points().iter().map(|(_, at)| *at).collect();
        points[recipes::TIP] = Vec3::X * reach;
        for p in &mut points {
            *p = weapon.transform_point3(*p);
        }
        self.swing_on(key, &points, true);
        let swung: Vec<&[swath::Swung]> = self.swung[&key].iter().map(Vec::as_slice).collect();
        let before = mesh.verts.len();
        let made = self.moments[0].iter().filter(|m| m.owner == Some(key));
        for m in made.filter(|m| self.book.led(m.look)) {
            let (row, ctx) = ((&m.row, m.age, m.lasts), &m.ctx);
            let swung = (&swung[..], IN_VIEW.0);
            self.book.swaths(m.look, row, ctx, eye, swung, mesh);
        }
        for v in &mut mesh.verts[before..] {
            v.color[3] *= IN_VIEW.1;
        }
    }

    /// The body `key` is posed: the layers of its beats that stand on its pose are drawn,
    /// on `points` (as `points` lists them) or at rest where no pose was drawn (the own
    /// body in the first person, a body out of the models' reach). A moment keeps the
    /// points it was made on.
    pub fn posed(&mut self, key: u32, points: Option<&[Vec3]>, eye: Vec3, mesh: &mut FxMesh) {
        self.root_is(key, points);
        let looks = self.pending.iter().filter(|p| p.key == key).map(|p| p.look);
        let made = self.moments.iter().flatten();
        let made = made.filter(|m| m.owner == Some(key)).map(|m| m.look);
        let sweeps = looks.chain(made).any(|look| self.book.sweeps(look));
        if let Some(points) = points.filter(|p| p.len() > recipes::TIP)
            && (sweeps || self.watched.contains(&key))
        {
            self.swing_on(key, points, !sweeps);
        }
        let book = &self.book;
        let armed = self.armed == Some((key, self.frame));
        // (In the first person its swaths were drawn along the weapon in view: `in_view`.)
        let swept = self.swung.get(&key);
        let swept = swept.filter(|_| !(armed && points.is_none()));
        let swung: Vec<&[swath::Swung]> = swept.into_iter().flatten().map(Vec::as_slice).collect();
        let swung = &swung[..];
        for p in self.pending.iter().filter(|p| p.key == key) {
            let pass = Pass::Posed(points);
            let row = (&p.row, p.t, p.own);
            book.swaths(p.look, row, &p.ctx, eye, (swung, 1.0), mesh);
            let place = Place { armed, ..p.place };
            book.draw(p.look, &place, &p.row, p.t, p.own, &p.ctx, eye, pass, mesh);
        }
        let moments = self.moments.iter_mut().flatten();
        for m in moments.filter(|m| m.owner == Some(key)) {
            let made = m.points.get_or_insert_with(|| points.map(<[Vec3]>::to_vec));
            let pass = Pass::Posed(made.as_deref());
            let row = (&m.row, m.age, m.lasts);
            book.swaths(m.look, row, &m.ctx, eye, (swung, 1.0), mesh);
            let place = Place { armed, ..m.place };
            let before = mesh.verts.len();
            book.draw(
                m.look, &place, &m.row, m.age, m.lasts, &m.ctx, eye, pass, mesh,
            );
            // (At rest, the own fist in the first person: a hand's width from the eye, a blow's
            // sparks there are drawn smaller about it, as its hit is.)
            let fist = place.feet + Quat::from_rotation_z(place.yaw.to_radians()) * book.palm();
            let near = book.near(m.look, (fist - eye).length());
            if m.points.as_ref().is_some_and(Option::is_none) && near < 1.0 {
                for v in &mut mesh.verts[before..] {
                    v.pos = (fist + (Vec3::from(v.pos) - fist) * near).into();
                }
            }
        }
        self.shots_posed(key, points, eye, mesh);
    }

    /// A spark where a blow landed: one a blow (FEEL.md 3.5), by the `hit` of what its
    /// striker last acted.
    fn spark(&mut self, at: Vec3, on: Option<u32>) {
        let (by, of) = self.striker.take().unwrap_or_default();
        let told = std::mem::take(&mut self.told);
        // (What its striker laid down a while ago strikes at its pulses, whatever that body
        // does since: where the word of a blow does not say which of the two it was.)
        let pulsed = |l: &&Lies| {
            let far = (at - l.place.at).truncate().length();
            !told
                && by.is_some()
                && l.by == by
                && l.ctx.harmful
                && l.every > 0.0
                && l.off_pulse() < PULSE_NEAR
                && far < l.row.radius + CATCH_ROOM
        };
        let of = self.areas.values().find(pulsed).map_or(of, |l| l.of);
        // (The way it came: from its striker, level at the height it landed at; and as a facing
        // for a recipe that shows it: `toward` in its `hit`.)
        let striker = by.and_then(|by| self.seen.get(&by));
        let vel = striker.map_or(Vec3::ZERO, |s| {
            (at - s.feet).with_z(0.0).normalize_or_zero()
        });
        let shows = self.book.shows_the_way(of);
        let to = (self.eye.get() - at).normalize_or_zero();
        // (A blow the zone names is this striker's for sure: its swing is looked for two frames
        // further back, for at a few frames a second its word comes that much after it.)
        let within = swath::STRUCK_SECS + if told { 2.0 * self.dt } else { 0.0 };
        self.a_ball_struck(by, of, at);
        let place = Place {
            at: self.on_the_skin(of, at, on, vel),
            whence: by.and_then(|by| self.chest(by)),
            blade: by
                .and_then(|by| {
                    let swung = self.swung.get(&by)?.first()?;
                    swath::way_of_the_blade(swung, to, within)
                })
                .unwrap_or_default(),
            vel,
            yaw: if shows {
                vel.y.atan2(vel.x).to_degrees()
            } else {
                0.0
            },
            ..Place::default()
        };
        let ctx = Ctx {
            side: Side::Foe,
            harmful: true,
            damage: self.book.bolt(of).0,
        };
        let made = self.moments[1].len();
        // (Of nothing known, or a harm's pulse: the plain spark, no weapon's mark.)
        self.moment(
            Beat::Hit,
            of,
            Maker::First(STATUS),
            place,
            Row::default(),
            ctx,
            None,
        );
        let stuck = on.and_then(|key| Some((key, at - self.seen.get(&key)?.feet)));
        for m in &mut self.moments[1][made..] {
            m.stuck = stuck.filter(|_| self.book.sticks(m.look));
            m.ball = self.book.a_gun(of);
            if let Some((_, off)) = &mut m.stuck
                && self.book.shows(m.look, gm_model::fx::Shape::Arrow)
            {
                *off = shot::to_the_body(*off, vel);
            }
        }
        #[cfg(test)]
        {
            self.sparked += 1;
        }
    }

    /// A number over a body's head: the own healings come from the own health
    /// (`fighter`), every blow's number from the zone's word of it (`hit`, `seen_hit`,
    /// `taken`).
    fn number(&mut self, at: Vec3, amount: u32, blow: Blow) {
        self.numbers.push(Number {
            at,
            amount,
            blow,
            age: 0.0,
            matchup: None,
        });
    }

    /// The zone's word that the own hand landed a blow on the body `key`, now due
    /// (FEEL.md 3.5): `amount` came off its health where it landed (`at`) after its
    /// block took `absorbed`. The spark there, the body lit when it lost health, the number
    /// from the wound (LOOK.md 13.11) in gold, or "Blocked". `matchup`: how the blow's
    /// element met the body's (`Pop::matchup`).
    pub fn hit(&mut self, at: Vec3, key: u32, amount: u32, absorbed: u32, matchup: Option<bool>) {
        self.spark(at, Some(key));
        if amount > 0 {
            self.flashes.insert(key, 1.0);
        }
        let blocked = amount == 0 && absorbed > 0;
        let blow = if blocked { Blow::Blocked } else { Blow::Dealt };
        self.number(at, amount, blow);
        if let Some(n) = self.numbers.last_mut() {
            n.matchup = matchup.filter(|_| !blocked);
        }
    }

    /// A word over the own head: why the own guard did not turn a teacher's blow.
    pub fn word(&mut self, head: Vec3, word: &'static str) {
        self.number(head, 0, Blow::Word(word));
    }

    /// The zone's word of a blow on the own body, now due (FEEL.md 3.5): `amount` off its
    /// health. The spark at its chest, the body lit, the frame's edge red for a third of a
    /// second, the number lost over its head (LOOK.md 13.8). A blow all blocked shows
    /// nothing, as the health that did not fall showed nothing.
    pub fn taken(&mut self, chest: Vec3, head: Vec3, amount: u32) {
        if amount == 0 {
            return;
        }
        self.spark(chest, Some(crate::avatars::OWN));
        self.flashes.insert(crate::avatars::OWN, 1.0);
        self.own_hurt = 1.0;
        self.number(head, amount, Blow::Taken);
    }

    /// The zone says a bullet met the world at `at`, a surface facing `normal`: a dark
    /// mark there for a while (MODES.md 10.2), the oldest forgotten past `DECALS_MAX`.
    pub fn impact(&mut self, at: Vec3, normal: Vec3) {
        if self.decals.len() >= DECALS_MAX {
            self.decals.remove(0);
        }
        self.decals.push(Decal {
            at,
            normal,
            age: 0.0,
        });
        self.bullet_ends(at, normal);
    }

    /// The zone's word that another's hand landed on another body, `key`, now due
    /// (FEEL.md 3.5): `amount` off its health at `at`. The spark there, the body lit when
    /// it lost health, whether or not this client knows its health, and a small number
    /// (LOOK.md 13.13). A blow all blocked has its spark alone; the fight is somebody
    /// else's.
    pub fn seen_hit(&mut self, at: Vec3, key: u32, amount: u32) {
        self.spark(at, Some(key));
        if amount > 0 {
            self.flashes.insert(key, 1.0);
            self.number(at, amount, Blow::Seen);
        }
    }

    /// The zone says a Regen gave the body whose head is at `head` `amount` health
    /// back: the own hand's (`own`) large, another's small (LOOK.md 13.13).
    pub fn healed(&mut self, head: Vec3, amount: u32, own: bool) {
        let blow = if own { Blow::Mended } else { Blow::SeenHealed };
        self.number(head, amount, blow);
    }

    /// The numbers in the air, as the HUD draws them (LOOK.md 13.8): what was dealt in
    /// gold, what was taken in red, what was healed (either way) in green, a block in grey;
    /// what others dealt or healed in paler, thinner inks (13.13); each floats up, quickly
    /// at first, and fades out at the end.
    pub fn numbers(&self) -> Vec<Pop> {
        self.numbers
            .iter()
            .map(|n| {
                let t = (n.age / NUMBER_SECS).clamp(0.0, 1.0);
                let left = ((NUMBER_SECS - n.age) / NUMBER_FADE).clamp(0.0, 1.0);
                let (text, ink) = match n.blow {
                    Blow::Dealt => (n.amount.to_string(), [1.0, 0.88, 0.40, 1.0]),
                    Blow::Taken => (format!("\u{2212}{}", n.amount), [1.0, 0.30, 0.24, 1.0]),
                    Blow::Healed | Blow::Mended => {
                        (format!("+{}", n.amount), [0.45, 1.0, 0.50, 1.0])
                    }
                    Blow::Blocked => (
                        gm_words::w(gm_words::W::UiHudBlocked).to_string(),
                        [0.75, 0.78, 0.85, 1.0],
                    ),
                    Blow::Word(word) => (word.to_string(), [1.0, 0.80, 0.55, 1.0]),
                    Blow::Seen => (n.amount.to_string(), [0.95, 0.90, 0.72, 0.7]),
                    Blow::SeenHealed => (format!("+{}", n.amount), [0.70, 0.95, 0.72, 0.7]),
                };
                Pop {
                    at: n.at,
                    text,
                    ink: fade(ink, left),
                    lift: 1.0 - (1.0 - t) * (1.0 - t),
                    blow: n.blow,
                    matchup: n.matchup,
                }
            })
            .collect()
    }

    /// One body of the frame: its windup is drawn on the floor as it fills, a swing that
    /// begins leaves its slash, the own health going up its number. A fall of its health
    /// shows nothing of its own: every loss of health is told as a `Hit`, and the zone's
    /// word of it shows it, on the drawn blow, once (FEEL.md 3.5: `hit`, `seen_hit`,
    /// `taken`).
    pub fn fighter(&mut self, f: &Fighter, mesh: &mut FxMesh) {
        let (frame, dt) = (self.frame, self.dt);
        let (of, cast) = self.acts.get(&f.key).copied().unwrap_or_default();
        let seen = self.seen.entry(f.key).or_insert(Seen {
            anim: f.anim,
            since: 0.0,
            health: f.health,
            frame,
            acted: Of::Unknown,
            chest: f.chest,
            feet: f.feet,
            hands: f.feet,
            parried: f32::MAX,
        });
        seen.chest = f.chest;
        seen.feet = f.feet;
        let (sin, cos) = f.yaw.to_radians().sin_cos();
        seen.hands = f.feet + Vec3::new(cos * 18.0, sin * 18.0, f.chest + 12.0);
        seen.parried = if f.anim == anim::PARRY {
            0.0
        } else {
            seen.parried + dt
        };
        if of != Of::Unknown {
            seen.acted = of;
        }
        let entered = seen.anim != f.anim || seen.frame + 1 < frame;
        // Drawn in its wind-up the frame before and in its recovery now, a blow struck in
        // between: its swing was shorter than a frame, or than its band's interval, so no
        // frame drew it. It is a swing that begins, as the sound hears it (SOUND.md 3): its
        // slash is made on the frame its clip passes the strike (FEEL.md 3.2).
        let unseen_swing =
            seen.frame + 1 == frame && seen.anim == anim::WINDUP && f.anim == anim::RECOVER;
        if entered {
            seen.anim = f.anim;
            seen.since = 0.0;
        } else {
            seen.since += dt;
        }
        seen.frame = frame;
        // (The own body has no name over its head to clear; its numbers start lower.)
        let over_head = f.feet + Vec3::Z * (f.chest + 26.0);
        // Healed: the own health went up, from a body that was alive (a respawn is not a
        // healing).
        if let (Some(was), Some(now)) = (seen.health, f.health)
            && now > was
            && was > 0
            && f.side == Side::Own
        {
            self.numbers.push(Number {
                at: over_head,
                amount: (now - was) as u32,
                blow: Blow::Healed,
                age: 0.0,
                matchup: None,
            });
        }
        seen.health = f.health;
        let since = seen.since;
        let looses = f.anim == anim::CAST && !entered && since >= cast && since - dt < cast;
        let place = Place {
            body: true,
            feet: f.feet,
            chest: f.chest,
            yaw: f.yaw,
            ..Place::default()
        };
        let ctx = Ctx {
            side: f.side,
            harmful: true,
            damage: self.book.bolt(of).0,
        };
        for m in self.moments.iter_mut().flatten() {
            if m.with == Some(f.key) && m.place.body {
                m.place = place;
            } else if m.with == Some(f.key) {
                // (It stands where it came to him: it goes as far as he does.)
                m.place.at += f.feet - std::mem::replace(&mut m.place.feet, f.feet);
            }
            if let Some((_, off)) = m.stuck.filter(|(key, _)| *key == f.key) {
                m.place.at = f.feet + off;
            }
        }
        self.gift_cast(f, of, cast, since);
        // (What takes its time is let go as its time is up, by the own body too; what goes at
        // once the own body's prediction told, `on_himself`.)
        let put_on = if cast > AT_ONCE {
            looses
        } else {
            entered && f.anim == anim::CAST && f.side != Side::Own
        };
        self.shoots_at_once(f, of, cast, entered);
        if put_on {
            self.blinks(f.key, of);
        }
        self.leapt(f);
        if put_on && self.book.own(of) {
            self.on_himself(f.key, of, place, f.side);
        }
        // What is laid where the body aims is let go by the body too: the layers of its
        // `release` that stand on a body or its pose (arrows leaving the bow for the sky) are
        // drawn on this one as its wind-up ends. The place's own come with its area (`area`).
        // (A row whose script ends there, without a `recovery_ms`, shows none.)
        if looses && cast > 0.0 && self.book.aimed(of) {
            let maker = Maker::Verb(AREA);
            let row = Row::default();
            self.moment(Beat::Release, of, maker, place, row, ctx, Some(f.key));
        }
        // A cast shows from its first tick, while it lasts (FEEL.md 1.1).
        // (To the moment it is let go: a body held in the cast after it, by its row's
        // `recovery_ms`, gathers nothing more.)
        if f.anim == anim::CAST && cast > 0.0 && since < cast {
            let row = Row {
                cast,
                ..Row::default()
            };
            if let Some(look) = self.book.find(of, Beat::Cast, Maker::First(PROJECTILE)) {
                self.book.draw(
                    look,
                    &place,
                    &row,
                    since,
                    cast,
                    &ctx,
                    self.eye.get(),
                    Pass::Unposed,
                    mesh,
                );
                if self.book.posed(look) {
                    let (key, t, own) = (f.key, since, cast);
                    self.pending.push(Pending {
                        key,
                        look,
                        place,
                        row,
                        t,
                        own,
                        ctx,
                    });
                }
            }
        }
        let Some(swing) = f.swing else { return };
        let row = Row {
            reach: swing.reach,
            arc_deg: swing.arc_deg,
            windup: swing.windup,
            active: swing.active,
            ..Row::default()
        };
        match f.anim {
            anim::WINDUP => {
                if self.book.leads(of) {
                    self.watched.push(f.key);
                }
                if let Some(look) = self.book.find(of, Beat::Windup, Maker::Verb(MELEE)) {
                    self.book.draw(
                        look,
                        &place,
                        &row,
                        since,
                        swing.windup,
                        &ctx,
                        self.eye.get(),
                        Pass::Unposed,
                        mesh,
                    );
                    if self.book.posed(look) {
                        let (key, t, own) = (f.key, since, swing.windup);
                        self.pending.push(Pending {
                            key,
                            look,
                            place,
                            row,
                            t,
                            own,
                            ctx,
                        });
                    }
                }
            }
            _ if (f.anim == anim::SWING && entered) || unseen_swing => {
                let made = self.moments[0].len();
                self.moment(
                    Beat::Strike,
                    of,
                    Maker::Verb(MELEE),
                    place,
                    row,
                    ctx,
                    Some(f.key),
                );
                // A frame old as it is made: its first frame shows the blade leaving.
                if let Some(slash) = self.moments[0].get_mut(made) {
                    slash.age = dt;
                }
                #[cfg(test)]
                {
                    self.slashed += 1;
                }
            }
            _ => {}
        }
    }

    /// A bolt in flight, as the snapshot has it. `ink` is what it is drawn by (its
    /// ability's recipe and its damage's ink, when the frame knows what it is). Its streak
    /// grows behind it from where it was first seen: never back through its shooter, or
    /// into the camera behind the shoulder.
    #[allow(clippy::too_many_arguments)]
    pub fn projectile(
        &mut self,
        id: u32,
        pos: Vec3,
        vel: Vec3,
        radius: f32,
        ink: By,
        eye: Vec3,
        mesh: &mut FxMesh,
    ) {
        let (frame, dt) = (self.frame, self.dt);
        let seen = self.bolts.entry(id).or_insert((pos, frame, 0.0));
        if seen.1 != frame {
            seen.2 += dt;
        }
        seen.1 = frame;
        let (flown, age) = ((pos - seen.0).length(), seen.2);
        self.gift_flies(id, ink.of, pos);
        self.aloft(id, (pos, vel), radius, ink);
        let pos = pos + self.lane(ink.of, id, vel);
        self.wakes(id, (pos, vel), radius, ink);
        self.aloft(id, (pos, vel), radius, ink);
        // (One that passes the eye is no larger to it than it is `shot::TRAIL_NEAR` off.)
        let before = mesh.verts.len();
        self.bolt(pos, vel, radius, ink, (flown, age), eye, mesh);
        shot::a_bolt_near_the_eye(pos, eye, &mut mesh.verts[before..]);
    }

    /// A bolt as its ability's `travel` draws it (the projectile's own: a streak along its
    /// way, as long as the bolt is fast and never longer than the `flown` units it has
    /// come, and a bright head in a halo): at `pos`, going `vel`, so long in the air.
    #[allow(clippy::too_many_arguments)]
    fn bolt(
        &self,
        pos: Vec3,
        vel: Vec3,
        radius: f32,
        by: By,
        (flown, age): (f32, f32),
        eye: Vec3,
        mesh: &mut FxMesh,
    ) {
        let maker = Maker::Verb(PROJECTILE);
        let Some(look) = self.book.find(by.of, Beat::Travel, maker) else {
            return;
        };
        let place = Place {
            at: pos,
            vel,
            flown,
            ..Place::default()
        };
        let row = Row {
            radius,
            speed: vel.length(),
            ..Row::default()
        };
        let ctx = Ctx {
            side: by.side,
            harmful: true,
            damage: by.damage,
        };
        self.book
            .draw(look, &place, &row, age, 0.0, &ctx, eye, Pass::Unposed, mesh);
    }

    /// The own body let a bolt go, as its prediction says: shown at once, from the hand.
    pub fn launch(&mut self, shot: Shot) {
        self.tracers.push(Tracer::new(shot));
    }

    /// The same in the First Person style: tested from the eye, seen from the weapon.
    pub fn launch_from_hand(&mut self, shot: Shot, mut hand: FromHand) {
        // (A firearm's leaves the barrel's mouth, where the view has it: `fx/shot.rs`.)
        if let Some(tip) = self.view_tip().filter(|_| hand.powder) {
            let (aside, reach) = (tip - shot.from, hand.meets * shot.vel.length());
            hand.aside = aside * (reach / (2.0 * aside.length().max(1.0))).min(1.0);
        }
        self.tracers.push(Tracer {
            hand: Some(hand),
            ..Tracer::new(shot)
        });
    }

    /// The bolt just let go is an arrow's kind (`Struck`).
    pub fn it_sticks(&mut self) {
        if let Some(t) = self.tracers.last_mut() {
            t.arrow = true;
        }
    }

    pub fn it_homes(&mut self, follows: Option<u32>) {
        if let Some(t) = self.tracers.last_mut() {
            (t.homes, t.follows) = (true, follows);
        }
    }

    pub fn ride(&mut self, tick: u32, id: u32, pos: Vec3, vel: Vec3) {
        let dt = self.dt;
        let mut of_it = self.tracers.iter_mut().filter(|t| t.shot.tick == tick);
        if let Some(t) = of_it.find(|t| t.homes && !t.over && t.id == Some(id)) {
            t.rides(pos, vel, dt);
        }
    }

    /// The own bolts in the air fly on by this frame's time, among the bodies as drawn.
    /// Returns where the drawn flights that ended on the world or on a body this frame
    /// ended, each with the client tick that let its bolt go (`Shot::tick`): the own bolts'
    /// impacts, heard there and then by the ability of that shot (FEEL.md 3.4).
    pub fn fly(
        &mut self,
        world: &dyn CollisionWorld,
        bodies: &[(u32, Capsule)],
    ) -> Vec<(Vec3, u32)> {
        let dt = self.dt;
        self.shots_settle(world);
        let (mut landed, mut came, mut broke) = (Vec::new(), Vec::new(), Vec::new());
        for t in &mut self.tracers {
            if t.age == 0.0 {
                let aside = t.hand.map_or(Vec3::ZERO, |hand| hand.at(0.0).0);
                t.path.goes(0.0, t.shot.from + aside + t.lane);
            }
            let ended = t.fly(dt, world, bodies);
            if !t.over {
                let aside = t.hand.map_or(Vec3::ZERO, |hand| hand.at(t.age).0);
                t.path.goes(t.age, t.pos + aside + t.lane);
            }
            let Some(at) = ended else {
                continue;
            };
            landed.push((at, t.shot.tick));
            if !t.struck {
                came.push((t.shot.ink.of, at));
            }
            if !t.struck || t.shot.vel.length() >= BULLET {
                continue;
            }
            let vel = t.shot.vel - Vec3::Z * (t.shot.fall * t.age);
            // (A look of its own where it broke, and no dust; an arrow stands there all the same.)
            let breaks = self.book.breaks(t.shot.ink.of, t.shot.vel);
            if breaks {
                broke.push((t.shot.ink, at, vel, t.shot.radius));
                if !t.arrow {
                    continue;
                }
            }
            if self.struck.len() >= STRUCK_MAX {
                self.struck.remove(0);
            }
            self.struck.push(Struck {
                at,
                way: vel.normalize_or(Vec3::X),
                arrow: t.arrow && !self.book.stands_there(t.shot.ink.of),
                knife: t.arrow && {
                    let maker = Maker::Verb(PROJECTILE);
                    let look = self.book.find(t.shot.ink.of, Beat::Travel, maker);
                    look.is_some_and(|look| self.book.shows(look, gm_model::fx::Shape::Knife))
                },
                age: if breaks { DUST_SECS } else { 0.0 },
            });
        }
        for (ink, at, vel, radius) in broke {
            self.breaks(ink, at, vel, radius);
        }
        for (of, at) in came {
            self.arrives(of, at);
        }
        landed
    }

    /// Whether an own bolt is in the air, or was a moment ago.
    pub fn flying(&self) -> bool {
        !self.tracers.is_empty()
    }

    /// The own bolts this frame draws: what the strike test and a script's `wait bolt` ask
    /// of the drawn flight.
    pub(crate) fn bolts_drawn(&self) -> usize {
        self.tracers.iter().filter(|t| !t.over).count()
    }

    /// Whether an own bolt drawn from the hand is still on its way to `at` (LOOK.md 13.8:
    /// the zone's word of a bolt's hit comes before the drawn bolt is there).
    pub fn inbound(&self, at: Vec3) -> bool {
        self.tracers.iter().any(|t| t.until(at).is_some())
    }

    /// Whether the own bolt let go at client tick `tick` is drawn from the hand (or was).
    pub fn flies(&self, tick: u32) -> bool {
        self.tracers.iter().any(|t| t.shot.tick == tick)
    }

    /// The zone's bolt `id` of the shot of `tick`: it was at `at` when first heard of, and,
    /// once it is gone, last at `gone` with so many seconds of its way unseen after that.
    /// The drawn one takes its line and its end, never its pace. A shot of several bolts
    /// is drawn as one until they are heard of, then as each.
    pub fn heard(&mut self, tick: u32, id: u32, at: Vec3, gone: Option<(Vec3, f32)>) {
        let of_it = |t: &Tracer| t.shot.tick == tick;
        let mut drawn = self.tracers.iter();
        let i = match drawn.position(|t| of_it(t) && t.id.is_none_or(|known| known == id)) {
            Some(i) => i,
            None => {
                let Some(first) = self.tracers.iter().find(|t| of_it(t)) else {
                    return;
                };
                let mut another = Tracer::new(first.shot.clone());
                (another.pos, another.age, another.over) = (first.pos, first.age, first.over);
                (another.hand, another.arrow) = (first.hand, first.arrow);
                (another.homes, another.follows) = (first.homes, first.follows);
                self.tracers.push(another);
                self.tracers.len() - 1
            }
        };
        let t = &mut self.tracers[i];
        if t.gift {
            // (It goes to the same body by the same rule: that it is known is enough.)
            t.id = Some(id);
            return;
        }
        if t.id.is_none() {
            t.id = Some(id);
            let age = t.time_to(at);
            if age > 0.01 {
                let aside = (at - t.at(age)) / age;
                t.bend = aside - aside.project_onto(t.shot.vel);
            }
        }
        // Gone short of its time (half a tick of slack: the zone's bolt flies its lifetime
        // whole, its forward step included): it met something there, which this client's
        // picture may not have.
        if let Some((last, more)) = gone {
            let stopped = t.time_to(last) + more;
            if stopped < t.end {
                t.end = stopped;
                t.met |= stopped < t.shot.life - more * 0.5;
            }
        }
    }

    /// An area on the floor, of the ability `of`: what its `stands` draws while it is
    /// there (the area's own: a disc with a rim and a ring running outward), and the frame
    /// it is first seen the moment it landed (a spell's `release`; made by a bolt, that
    /// bolt's `impact`: a burst). `lies` is where it lies and the way it was cast (a
    /// cone's own way, as the zone says it: a recipe's `arc = "row"` is about it), `arc`
    /// its cone's whole angle where the caller knows it; else what the book knows of the
    /// ability's row (all round for a disc, and for a row it does not know). `by` is the
    /// body that let it go, where the frame knows it: an area that goes out from that body
    /// is released by it (`released`), and one its own prediction let go already (`let_go`)
    /// is not released again.
    #[allow(clippy::too_many_arguments)]
    pub fn area(
        &mut self,
        id: u32,
        lies: (Vec3, f32),
        radius: f32,
        arc: Option<f32>,
        harmful: bool,
        (of, by): (Of, Option<u32>),
        mesh: &mut FxMesh,
    ) {
        let frame = self.frame;
        let fresh = self.areas.get(&id).is_none_or(|l| l.frame + 1 < frame);
        // (Another's is known by what its caster last acted, and he acts on while it lies: it
        // stays what it was when first seen.)
        let of = match self.areas.get(&id) {
            Some(l) if !fresh && l.of != Of::Unknown => l.of,
            _ => of,
        };
        let (place, row, ctx) = self.area_of(of, lies, radius, arc, harmful);
        let every = self.book.every(of) as f32 / self.hz.max(1.0);
        // (What carries it lands first: until then its age is what is left of that.)
        let carried = self.carried_secs(of);
        let age = if fresh {
            let early = self
                .let_go
                .iter()
                .position(|l| Some(l.by) == by && l.of == of);
            match early {
                // (The zone's word of what was drawn early: it stays, whatever comes.)
                Some(i) => {
                    let l = self.let_go.remove(i);
                    let moments = self.moments.iter_mut().flatten();
                    for m in moments.filter(|m| m.early == Some(l.by)) {
                        m.early = None;
                    }
                }
                None if carried > 0.0 => self.carried_to(id, by, of, place.at, carried),
                None => self.released(of, place, row, ctx, by),
            }
            -carried
        } else {
            let before = self.areas[&id].age;
            let age = before + self.dt;
            if before < 0.0 && age >= 0.0 {
                self.released(of, place, row, ctx, by);
            }
            if before >= 0.0 && every > 0.0 && (age / every).floor() > (before / every).floor() {
                self.catching(by, of, place.at, row.radius, false);
                self.moment(Beat::Pulse, of, Maker::Verb(AREA), place, row, ctx, None);
            }
            age
        };
        // (What warns of a blow is over as its row's delay is, which is when the harm is told:
        // the zone's word that it is gone comes a few frames behind that.)
        let struck = !fresh && self.areas[&id].struck;
        let strikes = !struck && row.delay > 0.0 && age >= row.delay && self.book.warned(of);
        let lies = Lies {
            of,
            by,
            place,
            row,
            ctx,
            every,
            age,
            frame,
            struck: struck || strikes,
        };
        if strikes {
            self.over(&lies);
        }
        let shown = age >= 0.0 && !lies.struck;
        self.areas.insert(id, lies);
        if let Some(look) = self.book.find(of, Beat::Stands, Maker::Verb(AREA))
            && shown
        {
            self.book.draw(
                look,
                &place,
                &row,
                age,
                0.0,
                &ctx,
                self.eye.get(),
                Pass::Unposed,
                mesh,
            );
        }
    }

    /// What is in the air: the bullets' marks, the own tracers, then the moments (the
    /// slashes, the sparks, the bursts), each by its beat's look.
    pub fn draw(&self, eye: Vec3, mesh: &mut FxMesh) {
        self.eye.set(eye);
        for d in &self.decals {
            let left = ((DECAL_SECS - d.age) / DECAL_FADE).clamp(0.0, 1.0);
            mesh.disc(
                d.at,
                d.normal,
                DECAL_RADIUS,
                [0.02, 0.02, 0.02, 0.85 * left],
            );
        }
        for s in &self.struck {
            struck(mesh, s, eye);
        }
        self.wakes_drawn(eye, mesh);
        for t in self.tracers.iter().filter(|t| !t.over) {
            let shot = &t.shot;
            let vel = shot.vel + t.bend * t.bent - Vec3::Z * (shot.fall * t.age);
            let Some(hand) = &t.hand else {
                let flown = (t.pos - shot.from).length();
                let at = t.pos + t.lane;
                self.bolt(at, vel, shot.radius, shot.ink, (flown, t.age), eye, mesh);
                continue;
            };
            let (aside, closing) = hand.at(t.age);
            let at = t.pos + aside + t.lane;
            let flown = (at - shot.from - hand.aside).length();
            let before = mesh.verts.len();
            self.bolt(
                at,
                vel + closing,
                shot.radius,
                shot.ink,
                (flown, t.age),
                eye,
                mesh,
            );
            let near = (at - eye).length() / BOLT_NEAR;
            if !hand.powder && near < 1.0 {
                for v in &mut mesh.verts[before..] {
                    v.pos = (at + (Vec3::from(v.pos) - at) * near).into();
                }
            }
        }
        // (What lay there until the last frame and does not in this one: its end is made as the
        // frame ends, and begins here.)
        let gone = |l: &&Lies| l.frame != self.frame && !l.struck;
        for l in self.areas.values().filter(gone) {
            for (beat, t) in [(Beat::Stands, l.age), (Beat::Ends, 0.0)] {
                let ends = self.book.find(l.of, Beat::Ends, Maker::Verb(AREA));
                let look = self.book.find(l.of, beat, Maker::Verb(AREA));
                if let Some(look) = look.filter(|_| ends.is_some()) {
                    let (place, row, pass) = (&l.place, &l.row, Pass::Unposed);
                    self.book
                        .draw(look, place, row, t, 0.0, &l.ctx, eye, pass, mesh);
                }
            }
        }
        for m in self.moments.iter().flatten() {
            let draw = |pass, mesh: &mut FxMesh| {
                self.book.draw(
                    m.look, &m.place, &m.row, m.age, m.lasts, &m.ctx, eye, pass, mesh,
                );
            };
            if let Some((stood, age)) = m.stood {
                let place = Place {
                    gone: m.age / m.lasts.max(1e-3),
                    ..m.place
                };
                let (t, pass) = (age + m.age, Pass::Unposed);
                self.book
                    .draw(stood, &place, &m.row, t, 0.0, &m.ctx, eye, pass, mesh);
            }
            let before = mesh.verts.len();
            draw(Pass::Unposed, mesh);
            let near = self.book.near(m.look, (m.place.at - eye).length());
            if near < 1.0 && !m.place.body {
                // (And before the body it is on, which fills as much of such a frame.)
                let at = m.place.at;
                let to = at + (eye - at).normalize_or_zero() * (HIT_BEFORE * (1.0 - near));
                for v in &mut mesh.verts[before..] {
                    v.pos = (to + (Vec3::from(v.pos) - at) * near).into();
                }
            }
            if m.ball {
                shot::near_the_eye(m.place.at, eye, &mut mesh.verts[before..]);
            }
            // (An area let go by a body the frame was not told: no pose is asked for, and
            // what stands on one is drawn at rest over where the area lies.)
            if m.owner.is_none() && m.place.afoot {
                draw(Pass::Posed(None), mesh);
            }
        }
    }

    /// An area is over: its `ends` is made, over what it stood for.
    fn over(&mut self, l: &Lies) {
        let (maker, made) = (Maker::Verb(AREA), self.moments[0].len());
        self.moment(Beat::Ends, l.of, maker, l.place, l.row, l.ctx, None);
        let stood = self.book.find(l.of, Beat::Stands, maker);
        for m in &mut self.moments[0][made..] {
            m.stood = stood.map(|look| (look, l.age));
        }
    }

    /// The frame ends: what was not seen in it is forgotten.
    pub fn end(&mut self) {
        let frame = self.frame;
        self.gifts_end();
        self.seen.retain(|_, s| s.frame == frame);
        self.acts.clear();
        self.carried.retain(|c| c.frame == frame);
        self.masks.retain(|_, (_, last, _)| *last == frame);
        self.tints.retain(|_, (_, last)| *last == frame);
        let seen = &self.seen;
        self.going.retain(|key, _| seen.contains_key(key));
        self.landed.retain(|key, _| seen.contains_key(key));
        let over = self.areas.extract_if(|_, l| l.frame != frame);
        let over = over.map(|(_, l)| l).filter(|l| !l.struck);
        for l in over.collect::<Vec<_>>() {
            self.over(&l);
        }
        self.bolts.retain(|_, (_, last, _)| *last == frame);
        self.blinks_end();
        self.aloft_end();
        self.owned_end();
    }

    /// How brightly a body that was just hit is lit: 1 down to 0.
    pub fn flash(&self, key: u32) -> f32 {
        self.flashes.get(&key).copied().unwrap_or(0.0).max(0.0)
    }
}

/// The statuses a cleanse takes off, a bit each.
fn banes() -> u32 {
    let kept = |s: &&Status| !s.is_boon() && !s.is_instant();
    Status::ALL
        .iter()
        .filter(kept)
        .fold(0, |m, s| m | 1 << s.index())
}

/// What an own bolt left where it met the world: a breath of dust, never smaller on the screen
/// than thirty pixels across at 1080 so that a miss is seen at thirty metres; and an arrow's
/// shaft with its feathers across its end, which is all of it that its shooter sees.
fn struck(mesh: &mut FxMesh, s: &Struck, eye: Vec3) {
    let far = (s.at - eye).length();
    if s.age < DUST_SECS {
        let t = s.age / DUST_SECS;
        let r = (8.0 + 14.0 * t).max(far * 0.022);
        let ink = [0.86, 0.80, 0.68, 0.85 * (1.0 - t)];
        mesh.glint(s.at - s.way * 6.0, r, eye, ink);
    }
    if !s.arrow {
        return;
    }
    let left = ((STUCK_SECS - s.age) / STUCK_FADE).clamp(0.0, 1.0);
    if s.knife {
        let inks = [[0.10, 0.06, 0.04, left], [0.72, 0.78, 0.86, left]];
        mesh.knife(s.at, s.way, STUCK_KNIFE, None, eye, inks);
        return;
    }
    let wood = [0.30, 0.20, 0.11, left];
    let feather = [0.82, 0.80, 0.74, left];
    let tail = s.at - s.way * STUCK_LONG;
    mesh.streak(tail, s.at, 0.4_f32.max(far * 0.0008), eye, wood, wood);
    let across = s.way.cross(Vec3::Z).normalize_or(Vec3::Y);
    let wide = 2.2_f32.max(far * 0.0045);
    for vane in [across + s.way.cross(across), across - s.way.cross(across)] {
        let vane = vane * (wide * std::f32::consts::FRAC_1_SQRT_2);
        mesh.streak(tail - vane, tail + vane, wide * 0.25, eye, feather, feather);
    }
}

/// Whose a body is, as the ring round its feet says by its shape as well as its colour
/// (START.md 7.1: colour is never the only sign).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ring {
    /// The own body: one whole line, gold.
    Own,
    /// One of the own squad: a dashed line, blue.
    Ally,
    /// The one fought: two lines, red.
    Foe,
    /// One the player chose that is no foe: one thin line, pale.
    Chosen,
}

/// The ring of a body's side (LOOK.md 13), outside the ring of its elements.
pub fn side_ring(mesh: &mut FxMesh, feet: Vec3, ring: Ring) {
    let at = feet + Vec3::Z * 0.6;
    match ring {
        Ring::Own => {
            let ink = [0.95, 0.78, 0.35, 0.9];
            mesh.sector(at, (0.0, 360.0), (16.0, 17.6), ink, ink);
        }
        Ring::Ally => {
            let ink = [0.45, 0.70, 1.0, 0.9];
            for k in 0..12 {
                let a0 = k as f32 * 30.0;
                mesh.sector(at, (a0, a0 + 18.0), (16.0, 17.6), ink, ink);
            }
        }
        Ring::Foe => {
            let ink = [1.0, 0.36, 0.28, 0.9];
            mesh.sector(at, (0.0, 360.0), (15.6, 16.8), ink, ink);
            mesh.sector(at, (0.0, 360.0), (18.4, 19.6), ink, ink);
        }
        Ring::Chosen => {
            let ink = [0.93, 0.90, 0.82, 0.85];
            mesh.sector(at, (0.0, 360.0), (16.0, 17.2), ink, ink);
        }
    }
}

/// How near to a shut room its edge is seen, how far along it, and how high.
const WARD_SEEN: f32 = 256.0;
const WARD_REACH: f32 = 192.0;
const WARD_HEIGHT: f32 = 128.0;
/// The side of the squares it is made of.
const WARD_CELL: f32 = 16.0;
/// How much of it there is at its brightest: seen, and seen through (at 0.55 and 0.32 the room
/// behind it was a fog, on a capture of 2026-12-24).
const WARD_INK: f32 = 0.22;

/// The edge of a room that is shut to the own body (START.md 5, "In order"): a pale sheet
/// on the faces of its box the body stands before, brightest where the body would meet it
/// and gone a few steps to either side, so that a wall nobody else sees is seen by the one
/// it stops. What the map has before it (the walls beside a doorway) hides it.
pub fn ward(mesh: &mut FxMesh, room: &gm_core::collide::Aabb, feet: Vec3, time: f32) {
    let (lo, hi) = (room.mins, room.maxs);
    for (across, along) in [(0usize, 1usize), (1, 0)] {
        for (plane, before) in [
            (lo[across], lo[across] - feet[across]),
            (hi[across], feet[across] - hi[across]),
        ] {
            // Before this face, near it, and opposite some of it.
            let beside = (lo[along] - feet[along]).max(feet[along] - hi[along]);
            if !(0.0..WARD_SEEN).contains(&before) || beside > WARD_REACH {
                continue;
            }
            let near = 1.0 - before / WARD_SEEN;
            let at = |a: f32, z: f32| {
                let mut p = Vec3::ZERO;
                (p[across], p[along], p.z) = (plane, a, z);
                p
            };
            let ink = |a: f32, z: f32| {
                let off = (a - feet[along]).hypot((z - feet.z - 40.0) * 1.5) / WARD_REACH;
                let wave = 0.75 + 0.25 * (z * 0.09 - time * 2.4 + (a * 0.05).sin() * 1.6).sin();
                let light = (1.0 - off).max(0.0) * near * near * wave;
                [0.62, 0.80, 1.0, WARD_INK * light]
            };
            let (a0, a1) = (
                lo[along].max(feet[along] - WARD_REACH),
                hi[along].min(feet[along] + WARD_REACH),
            );
            let (z0, z1) = (lo.z.max(feet.z - 24.0), hi.z.min(feet.z + WARD_HEIGHT));
            let steps = |from: f32, to: f32| ((to - from) / WARD_CELL).ceil().max(0.0) as usize;
            for i in 0..steps(a0, a1) {
                let a = a0 + i as f32 * WARD_CELL;
                let b = (a + WARD_CELL).min(a1);
                for k in 0..steps(z0, z1) {
                    let z = z0 + k as f32 * WARD_CELL;
                    let up = (z + WARD_CELL).min(z1);
                    mesh.quad(
                        (at(a, z), ink(a, z)),
                        (at(b, z), ink(b, z)),
                        (at(b, up), ink(b, up)),
                        (at(a, up), ink(a, up)),
                    );
                }
            }
        }
    }
}

/// The ring at a body's feet in the colours of its aspects (MODELS.md 9: whatever a body
/// wears, its elements are read at a glance): one aspect the whole ring, two a half each,
/// none (neutral, MATRIX.md 5) no ring.
pub fn aspect_ring(mesh: &mut FxMesh, feet: Vec3, yaw: f32, aspects: u8) {
    let which: Vec<usize> = (0..crate::avatars::ASPECT_COLOURS.len())
        .filter(|i| aspects & (1 << i) != 0)
        .take(2)
        .collect();
    let at = feet + Vec3::Z * 0.5;
    for (k, a) in which.iter().enumerate() {
        let c = crate::avatars::ASPECT_COLOURS[*a];
        let ink = [c[0], c[1], c[2], 0.85];
        let angles = match (which.len(), k) {
            (1, _) => (0.0, 360.0),
            (_, 0) => (yaw, yaw + 180.0),
            _ => (yaw + 180.0, yaw + 360.0),
        };
        mesh.sector(at, angles, (11.0, 14.0), ink, ink);
        mesh.sector(at, angles, (8.5, 11.0), fade(ink, 0.0), fade(ink, 0.45));
    }
}

/// What one frame's effects came to (LOOK.md 13.6): the triangles of the renderer's one
/// draw of them and the bytes it uploads for them (all of them, 28 a vertex), over the
/// frames counted, as the mean and the most. A frame is counted once by its number: a
/// bench draws its first frame again while its crowd's models load.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tally {
    pub frames: u64,
    verts: u64,
    most: u64,
    last: Option<u64>,
}

impl Tally {
    /// Frame `n`'s effects, whole, as they go to the renderer.
    pub fn count(&mut self, n: u64, mesh: &FxMesh) {
        if self.last == Some(n) {
            return;
        }
        self.last = Some(n);
        let verts = mesh.verts.len() as u64;
        self.frames += 1;
        self.verts += verts;
        self.most = self.most.max(verts);
    }

    /// `fx_tris_avg= fx_tris_max= fx_bytes_avg= fx_bytes_max=`: the names the gates read.
    pub fn fields(&self) -> String {
        let bytes = std::mem::size_of::<FxVertex>() as u64;
        let mean = self.verts as f64 / self.frames.max(1) as f64;
        format!(
            "fx_tris_avg={:.1} fx_tris_max={} fx_bytes_avg={:.0} fx_bytes_max={}",
            mean / 3.0,
            self.most / 3,
            mean * bytes as f64,
            self.most * bytes
        )
    }
}

/// The offline crowd in a fight (`--crowd-fx KINDS`, LOOK.md 13.6): the native client's,
/// for its benches, as the crowd itself is (WEB.md 9).
#[cfg(not(target_arch = "wasm32"))]
pub mod crowd {
    use super::*;

    /// One kind of what a body in a fight draws, as the offline crowd draws it: what every
    /// body has (the rings at its feet, its shadow), what a wind-up's recipe draws (nothing, for
    /// one that names none), a blow's slash, a bolt
    /// in flight, an area and its burst, a hit's spark and light (its number is the HUD's,
    /// which no bench draws).
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Kind {
        Rings,
        Shadow,
        Wedge,
        Slash,
        Bolt,
        Area,
        Hit,
    }

    impl Kind {
        pub const EVERY: [Kind; 7] = [
            Kind::Rings,
            Kind::Shadow,
            Kind::Wedge,
            Kind::Slash,
            Kind::Bolt,
            Kind::Area,
            Kind::Hit,
        ];

        pub fn name(self) -> &'static str {
            match self {
                Kind::Rings => "rings",
                Kind::Shadow => "shadow",
                Kind::Wedge => "wedge",
                Kind::Slash => "slash",
                Kind::Bolt => "bolt",
                Kind::Area => "area",
                Kind::Hit => "hit",
            }
        }
    }

    /// The kinds the crowd draws: any of them, one by one, so that each is priced by difference.
    /// A kind may begin at a frame of the bench (`area@120`), so that the first frame it is
    /// drawn in comes after everything else is warm and is timed against the frames after it;
    /// without one it is under way from before the first frame.
    ///
    /// A kind may name the recipe it is drawn by (`slash=KEY`, `bolt=KEY`, `area=KEY`,
    /// `hit=KEY`: a key of the bundle's `fx.toml`; `wedge` and `slash` are one blow's, and
    /// share theirs): the crowd then acts that recipe's beats in place of its verb's, so
    /// that a kit's recipes are priced by the same bench (LOOK.md 13.14).
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct Kinds {
        set: u16,
        from: [u64; Kind::EVERY.len()],
        recipes: [Option<String>; Kind::EVERY.len()],
    }

    /// (A bit a kind: one more kind than the set has bits would make `all` none.)
    const _: () = assert!(Kind::EVERY.len() < u16::BITS as usize);

    impl Kinds {
        pub fn all() -> Kinds {
            Kinds {
                set: (1 << Kind::EVERY.len()) - 1,
                ..Kinds::default()
            }
        }

        pub fn has(&self, kind: Kind) -> bool {
            self.set & (1 << kind as u8) != 0
        }

        /// Whether the kind is drawn at frame `n` of the bench.
        pub fn at(&self, kind: Kind, n: u64) -> bool {
            self.has(kind) && n >= self.from[kind as usize]
        }

        /// The recipe a kind is drawn by, when the flag names one.
        pub fn recipe(&self, kind: Kind) -> Option<&str> {
            self.recipes[kind as usize].as_deref()
        }

        /// The first frame of the bench a kind begins at, of those that begin at one.
        pub fn first(&self) -> Option<u64> {
            Kind::EVERY
                .into_iter()
                .filter(|k| self.has(*k))
                .map(|k| self.from[k as usize])
                .filter(|from| *from > 0)
                .min()
        }

        /// `all`, `none`, or names joined by commas, each with the recipe it is drawn by and
        /// the frame it begins at if any (`rings,bolt=firebolt@120`); after `all`, kinds
        /// with their recipes and frames (`all,slash=sword`).
        pub fn parse(list: &str) -> Result<Kinds, String> {
            let mut words = list.split(',').map(str::trim).peekable();
            let mut kinds = match words.peek().copied() {
                Some("all") => Kinds::all(),
                Some("none") if list.trim() == "none" => return Ok(Kinds::default()),
                _ => Kinds::default(),
            };
            if kinds.set != 0 {
                words.next();
            }
            for word in words {
                let (name, from) = word.split_once('@').unwrap_or((word, "0"));
                let (name, recipe) = match name.split_once('=') {
                    Some((name, recipe)) if !recipe.is_empty() => (name, Some(recipe)),
                    Some(_) => return Err(format!("{word:?}: no recipe after =")),
                    None => (name, None),
                };
                let kind = Kind::EVERY.into_iter().find(|k| k.name() == name);
                let Some(kind) = kind else {
                    let names: Vec<&str> = Kind::EVERY.iter().map(|k| k.name()).collect();
                    return Err(format!(
                        "{word:?} is not a kind of effect: all, none, or some of {} (each maybe @FRAME)",
                        names.join(",")
                    ));
                };
                kinds.set |= 1 << kind as u8;
                kinds.from[kind as usize] = from
                    .parse()
                    .map_err(|_| format!("{word:?}: the frame after @ is not a number"))?;
                if recipe.is_some() {
                    kinds.recipes[kind as usize] = recipe.map(str::to_string);
                }
            }
            Ok(kinds)
        }

        /// As `parse` reads them: `all`, `none`, or the names, with their recipes and frames.
        pub fn names(&self) -> String {
            if *self == Kinds::all() {
                return "all".into();
            }
            let names: Vec<String> = Kind::EVERY
                .into_iter()
                .filter(|k| self.has(*k))
                .map(|k| {
                    let mut name = k.name().to_string();
                    if let Some(recipe) = self.recipe(k) {
                        name = format!("{name}={recipe}");
                    }
                    match self.from[k as usize] {
                        0 => name,
                        from => format!("{name}@{from}"),
                    }
                })
                .collect();
            if names.is_empty() {
                "none".into()
            } else {
                names.join(",")
            }
        }
    }

    /// A frame of the crowd's fight is this long, whatever the frame rate: a bench's frames are
    /// the fight's, and a run at 60 frames a second shows it at its pace.
    const FIGHT_HZ: f32 = 60.0;
    /// A member's round, in frames (two seconds), and how many frames into it a member is
    /// ahead of the one before it: prime to the round, so that no two members of a crowd of
    /// fewer than 120 are at the same moment of it.
    const ROUND: u64 = 120;
    const STAGGER: u64 = 37;
    /// The round, in frames from its start. The sword's blow (`assets/content/abilities.toml`
    /// `sword`: a wind-up of 150 ms, 60 active, a recovery of 300); a cast of 0.2 s, then its
    /// bolt for 0.4 s at 1,200 units a second (another's bolt: the fixed colour, radius 3); an
    /// area of radius 128 under the member for 0.6 s, its first frame a burst (a foe's hurts,
    /// a friend's helps); a blow landing on it, which lights it.
    const WINDING: std::ops::Range<u64> = 0..9;
    const STRIKING: std::ops::Range<u64> = 9..13;
    const RECOVERING: std::ops::Range<u64> = 13..31;
    const CASTING: std::ops::Range<u64> = 40..52;
    const FLYING: std::ops::Range<u64> = 52..76;
    const STANDING_IN: std::ops::Range<u64> = 70..106;
    const STRUCK: u64 = 100;
    /// The crowd's blow, and what its recovery lasts.
    pub const SWING: Swing = Swing {
        reach: 72.0,
        arc_deg: 90.0,
        windup: 0.15,
        active: 0.06,
    };
    pub const RECOVERY: f32 = 0.3;
    /// And its cast, to the bolt.
    pub const CAST: f32 = 0.2;
    const BOLT_SPEED: f32 = 1200.0;
    const AREA_RADIUS: f32 = 128.0;
    /// The whole angle of the crowd's area for a recipe that draws inside its row's arc (a
    /// cone's, cast the way the member faces): the staff's cones' 70 degrees.
    const AREA_ARC: f32 = 70.0;

    /// A member of the offline crowd as its fight needs it: its key (its index in the crowd),
    /// where its feet are, which way it faces, and its elements.
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct Member {
        pub key: u32,
        pub feet: Vec3,
        pub yaw: f32,
        pub aspects: u8,
    }

    /// The points of a pose (as `Effects::points` lists them) of a body that swings a
    /// sword level round its chest, so much of the swing done: from behind its right side to
    /// before its left.
    pub fn swing_pose(points: &[(bool, Vec3)], feet: Vec3, yaw: f32, done: f32) -> Vec<Vec3> {
        let (sin, cos) = (yaw - 100.0 + 170.0 * done).to_radians().sin_cos();
        let way = Vec3::new(cos, sin, 0.0);
        let palm = feet + Vec3::Z * 34.0 + way * 18.0;
        // (The weapon's own frame: its haft along the way it points, its edge the way it goes.)
        let edge = Vec3::new(-sin, cos, 0.0);
        let at = |p: Vec3| palm + way * p.x + edge * p.y + Vec3::Z * p.z;
        let mut pose: Vec<Vec3> = points.iter().map(|(_, p)| at(*p)).collect();
        pose[recipes::TIP] = palm + way * 40.0;
        pose
    }

    /// The offline crowd in a fight (`--crowd-fx`, LOOK.md 13.6): every member, on a round
    /// that is a function of the frame's number and its index alone (no clock, nothing
    /// random), drawn through what the online frame draws a fight with: the zone's word of a
    /// blow (`seen_hit`: the spark, the light), the body (`fighter`: the wedge, the slash), a
    /// bolt (`projectile`), an area (`area`: the disc, the burst), the rings at its feet; then
    /// `draw` and `end`, as `App::marks` does. Its shadow is the frame's (`blobs`).
    pub struct CrowdFight {
        pub kinds: Kinds,
        /// The recipes its beats are drawn by (LOOK.md 13.14): the bundle's, so that what
        /// the bench prices is what the interpreter draws.
        book: Book,
        /// Whose the crowd's blow, bolt, area and hit are: the recipes the flag names, else
        /// nobody's known (their verbs' recipes).
        acts: [Of; 4],
        effects: Effects,
        mesh: FxMesh,
        /// The frame `mesh` is of.
        at: Option<u64>,
    }

    impl CrowdFight {
        pub fn new(kinds: Kinds, book: Book) -> CrowdFight {
            let of = |kind: Kind| match kinds.recipe(kind) {
                None => Of::Unknown,
                Some(key) => {
                    let of = book.recipe(key);
                    if of == Of::Unknown {
                        log::warn!(
                            "--crowd-fx: `{key}` is no recipe of the bundle: its verb's is drawn"
                        );
                    }
                    of
                }
            };
            let blow = match of(Kind::Slash) {
                Of::Unknown => of(Kind::Wedge),
                named => named,
            };
            CrowdFight {
                acts: [blow, of(Kind::Bolt), of(Kind::Area), of(Kind::Hit)],
                kinds,
                effects: Effects::with(book.clone()),
                book,
                mesh: FxMesh::default(),
                at: None,
            }
        }

        /// Where member `i` is in its round at frame `n`, and which round of its it is.
        fn round(n: u64, i: usize) -> (u64, u64) {
            let t = n + STAGGER * i as u64;
            (t % ROUND, t / ROUND)
        }

        /// The stance member `i` is drawn in at frame `n`, whatever the kinds drawn: a bench
        /// with some of them and one with none draw the same bodies.
        pub fn stance(n: u64, i: usize) -> u8 {
            let (q, _) = CrowdFight::round(n, i);
            if WINDING.contains(&q) {
                anim::WINDUP
            } else if STRIKING.contains(&q) {
                anim::SWING
            } else if RECOVERING.contains(&q) {
                anim::RECOVER
            } else if CASTING.contains(&q) {
                anim::CAST
            } else {
                anim::IDLE
            }
        }

        /// Frame `n`: the effects stepped to it from the frame before, or, when it is not the
        /// next (the first, or a jump), anew from a whole round before it, which is all that
        /// is still drawn of the past (a number lives 1.1 s, a round 2 s): what is drawn is
        /// the frame number's alone, and every frame, the first too, is one of a fight under
        /// way (the first frame bursts no more areas than any other, and a slash struck
        /// before it is still in the air). The same frame again draws the same.
        pub fn frame(&mut self, n: u64, members: &[Member], eye: Vec3) {
            if self.at == Some(n) {
                return;
            }
            // Stepped a round ahead of the frame's number, at the same moment of every
            // member's round: the round before frame 0 is there to begin from.
            let t = n + ROUND;
            let from = match self.at {
                Some(at) if at + 1 == n => t,
                _ => {
                    self.effects = Effects::with(self.book.clone());
                    n
                }
            };
            for k in from..=t {
                self.mesh.clear();
                self.step(k, members, eye);
            }
            self.at = Some(n);
        }

        fn step(&mut self, n: u64, members: &[Member], eye: Vec3) {
            // (A step is a round ahead of the bench's frame: the round before the first frame
            // is the bench's frame 0, under way for the kinds that begin at none.)
            let (kinds, bench) = (&self.kinds, n.saturating_sub(ROUND));
            let has = |k: Kind| kinds.at(k, bench);
            let [blow, bolt, area, hit] = self.acts;
            let (fx, mesh) = (&mut self.effects, &mut self.mesh);
            fx.begin(1.0 / FIGHT_HZ);
            for (i, m) in members.iter().enumerate() {
                let (q, round) = CrowdFight::round(n, i);
                let id = (m.key << 12) | (round as u32 & 0xfff);
                let (sin, cos) = m.yaw.to_radians().sin_cos();
                let (forward, right) = (Vec3::new(cos, sin, 0.0), Vec3::new(sin, -cos, 0.0));
                // A friend every other member, the one fought the first, the squad the next
                // three friends: one ring of each side a fight has.
                let friend = i % 2 == 1;
                // The zone's word of a blow on it, shown before the bodies (FEEL.md 3.5).
                if has(Kind::Hit) && q == STRUCK {
                    fx.hit_as(hit);
                    fx.seen_hit(m.feet + Vec3::Z * chest_of(false) + forward * 8.0, m.key, 7);
                }
                if has(Kind::Rings) {
                    match i {
                        0 => side_ring(mesh, m.feet, Ring::Foe),
                        1 | 3 | 5 => side_ring(mesh, m.feet, Ring::Ally),
                        _ => {}
                    }
                    aspect_ring(mesh, m.feet, m.yaw, m.aspects);
                }
                if has(Kind::Wedge) || has(Kind::Slash) {
                    // What the body is told it does: the wind-up only where its wedge is
                    // drawn, the swing only where its slash is.
                    let anim = match q {
                        q if WINDING.contains(&q) && has(Kind::Wedge) => anim::WINDUP,
                        q if STRIKING.contains(&q) && has(Kind::Slash) => anim::SWING,
                        q if RECOVERING.contains(&q) && has(Kind::Slash) => anim::RECOVER,
                        _ => anim::IDLE,
                    };
                    let side = if friend { Side::Friend } else { Side::Foe };
                    let body = Fighter {
                        key: m.key,
                        feet: m.feet,
                        chest: chest_of(false),
                        yaw: m.yaw,
                        anim,
                        swing: Some(SWING),
                        side,
                        health: None,
                    };
                    fx.acting(m.key, blow, 0.0);
                    fx.fighter(&body, mesh);
                }
                if has(Kind::Bolt) && FLYING.contains(&q) {
                    // Across the crowd, never at the camera it faces.
                    let aside = if friend { -right } else { right };
                    let vel = aside * BOLT_SPEED;
                    let from = m.feet + Vec3::Z * 40.0 + forward * 16.0;
                    let age = (q - FLYING.start) as f32 / FIGHT_HZ;
                    let by = By { of: bolt, ..BOLT };
                    fx.projectile(id, from + vel * age, vel, 3.0, by, eye, mesh);
                }
                if has(Kind::Area) && STANDING_IN.contains(&q) {
                    let (lies, arc) = ((m.feet, m.yaw), Some(AREA_ARC));
                    let of = (area, Some(m.key));
                    fx.area(id, lies, AREA_RADIUS, arc, !friend, of, mesh);
                }
            }
            // (No pose is drawn here: what a beat draws on one stands at rest, but for the
            // swing, whose swath is where the weapon went.)
            let points = fx.points();
            for key in fx.posing() {
                let member = members.iter().enumerate().find(|(_, m)| m.key == key);
                let pose = member.and_then(|(i, m)| {
                    let (q, _) = CrowdFight::round(n, i);
                    let struck = q.checked_sub(STRIKING.start)?;
                    let done = struck as f32 / (STRIKING.end - STRIKING.start) as f32;
                    (has(Kind::Slash) && q < RECOVERING.end)
                        .then(|| swing_pose(&points, m.feet, m.yaw, done.min(1.0)))
                });
                fx.posed(key, pose.as_deref(), eye, mesh);
            }
            fx.draw(eye, mesh);
            fx.end();
        }

        /// How brightly the member `key` is lit: the blow that landed on it (`Body::lit`).
        pub fn lit(&self, key: u32) -> f32 {
            self.effects.flash(key)
        }

        /// The frame's triangles, but for the shadows.
        pub fn mesh(&self) -> &FxMesh {
            &self.mesh
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        /// A crowd as `place_crowd` stands it before a camera at the origin looking along
        /// +x: rows of ten, 48 units apart, the first 160 out, every member facing it.
        fn crowd(len: usize) -> Vec<Member> {
            (0..len)
                .map(|i| Member {
                    key: i as u32,
                    feet: Vec3::new(
                        160.0 + (i / 10) as f32 * 48.0,
                        (i % 10) as f32 * 48.0 - 216.0,
                        0.0,
                    ),
                    yaw: 180.0,
                    aspects: 1 << (i % 6),
                })
                .collect()
        }

        /// A fight drawn by the committed bundle's recipes.
        fn fight_of(kinds: Kinds) -> CrowdFight {
            CrowdFight::new(kinds, Book::shipped(None))
        }

        const EYE: Vec3 = Vec3::new(0.0, 0.0, 56.0);

        fn drawn(fight: &mut CrowdFight, n: u64, members: &[Member]) -> Vec<FxVertex> {
            fight.frame(n, members, EYE);
            fight.mesh().verts.clone()
        }

        /// LOOK.md 13.6: what the fight draws is the frame's number's alone. Two fights
        /// draw the same vertices frame by frame and light the same bodies; one begun at
        /// a frame draws what the first drew there; a frame drawn twice (a bench whose
        /// crowd's models are still loading) is the same twice, and the next after it too.
        #[test]
        fn the_fight_is_the_frames_number_alone() {
            let members = crowd(16);
            let mut a = fight_of(Kinds::all());
            let mut b = fight_of(Kinds::all());
            let light =
                |f: &CrowdFight| -> Vec<f32> { members.iter().map(|m| f.lit(m.key)).collect() };
            let mut frames = Vec::new();
            let mut lit = Vec::new();
            for n in 0..=300 {
                let first = drawn(&mut a, n, &members);
                assert_eq!(first, drawn(&mut b, n, &members), "frame {n}");
                assert_eq!(light(&a), light(&b), "lit, frame {n}");
                frames.push(first);
                lit.push(light(&a));
            }
            assert!(frames.iter().all(|f| !f.is_empty()));
            assert!(
                lit.iter().flatten().any(|l| *l > 0.5),
                "a blow lights a body"
            );
            // A fight under way from its first frame: every round draws what the one before
            // drew, the first round too, so a bench's means are a round's whatever its length.
            for n in 0..=180 {
                assert_eq!(frames[n], frames[n + 120], "frame {n} and a round on");
                assert_eq!(lit[n], lit[n + 120], "lit, frame {n} and a round on");
            }
            for n in [0, 37, 119, 120, 121, 250, 300] {
                let mut late = fight_of(Kinds::all());
                assert_eq!(
                    drawn(&mut late, n, &members),
                    frames[n as usize],
                    "begun at {n}"
                );
                assert_eq!(light(&late), lit[n as usize], "lit, begun at {n}");
            }
            let mut again = fight_of(Kinds::all());
            for n in 0..=100 {
                drawn(&mut again, n, &members);
            }
            assert_eq!(drawn(&mut again, 100, &members), frames[100]);
            assert_eq!(drawn(&mut again, 101, &members), frames[101]);
        }

        /// Each kind draws alone, so that it is priced by difference, and all of them
        /// together draw what each drew, frame by frame; none draws nothing, and the
        /// shadows are the frame's (`blobs`). The rings: every member's element (two
        /// discs, 192 triangles), the one fought's two lines (192), the squad's dashes (72
        /// each). No bolt flies at the camera the crowd faces.
        #[test]
        fn each_kind_draws_alone_and_all_of_them_together() {
            let members = crowd(16);
            let tris = |kinds: Kinds| -> Vec<usize> {
                let mut f = fight_of(kinds);
                (0..240)
                    .map(|n| drawn(&mut f, n, &members).len() / 3)
                    .collect()
            };
            let one = |kind: Kind| Kinds::parse(kind.name()).unwrap();
            let all = Kinds::all;
            assert!(tris(Kinds::default()).iter().all(|t| *t == 0), "none");
            assert!(
                tris(one(Kind::Shadow)).iter().all(|t| *t == 0),
                "the frame's"
            );
            let rings = 16 * 192 + 192 + 3 * 72;
            assert!(tris(one(Kind::Rings)).iter().all(|t| *t == rings));
            let mut sum = vec![0; 240];
            for kind in Kind::EVERY {
                let alone = tris(one(kind));
                let none = matches!(kind, Kind::Shadow | Kind::Wedge);
                assert!(none || alone.iter().any(|t| *t > 0), "{kind:?}");
                for (s, t) in sum.iter_mut().zip(alone) {
                    *s += t;
                }
            }
            assert_eq!(sum, tris(all()));
            let mut bolts = fight_of(one(Kind::Bolt));
            for n in 0..120 {
                for v in drawn(&mut bolts, n, &members) {
                    assert!(v.pos[0] > 120.0, "frame {n}: a bolt at {:?}", v.pos);
                }
            }
        }

        /// LOOK.md 13.14 (review RA1, B2): the fight draws by the recipes, so that the bench
        /// prices what the interpreter draws. Without a book it draws the rings and nothing
        /// of a blow, a bolt, an area or a hit; a kind that names a recipe draws that
        /// recipe's beats in place of its verb's (a test recipe here: a glint for a
        /// wind-up, a wall for a strike), the other kinds as before.
        #[test]
        fn the_fight_draws_by_the_recipes() {
            let members = crowd(16);
            let rings = 16 * 192 + 192 + 3 * 72;
            let mut bare = CrowdFight::new(Kinds::all(), Book::default());
            for n in 0..120 {
                assert_eq!(drawn(&mut bare, n, &members).len() / 3, rings, "frame {n}");
            }
            let book = Book::new(Some(&recipes::tests::own_recipes()), None);
            let blows = |kinds: &str| -> Vec<usize> {
                let mut f = CrowdFight::new(Kinds::parse(kinds).unwrap(), book.clone());
                (0..120)
                    .map(|n| drawn(&mut f, n, &members).len() / 3)
                    .collect()
            };
            let (plain, named) = (blows("wedge,slash"), blows("wedge,slash=test/blade"));
            assert_ne!(plain, named);
            // A glint is 4 triangles, a wall 48: every frame is some of each and no wedge.
            assert!(named.iter().all(|t| t % 4 == 0) && named.iter().any(|t| *t >= 48));
            assert_eq!(
                blows("wedge,slash=nothing/there"),
                plain,
                "an unknown recipe: the verb's"
            );
            assert_eq!(blows("bolt,area"), {
                let mut f = fight_of(Kinds::parse("bolt,area").unwrap());
                (0..120)
                    .map(|n| drawn(&mut f, n, &members).len() / 3)
                    .collect::<Vec<_>>()
            });
        }

        #[test]
        fn the_kinds_are_read_as_the_flag_names_them() {
            assert_eq!(Kinds::parse("all"), Ok(Kinds::all()));
            assert_eq!(Kinds::parse("none"), Ok(Kinds::default()));
            let two = Kinds::parse("bolt, rings").unwrap();
            assert!(two.has(Kind::Bolt) && two.has(Kind::Rings) && !two.has(Kind::Area));
            assert_eq!(two.names(), "rings,bolt");
            assert_eq!(Kinds::all().names(), "all");
            assert_eq!(Kinds::default().names(), "none");
            let every: Vec<&str> = Kind::EVERY.iter().map(|k| k.name()).collect();
            assert_eq!(Kinds::parse(&every.join(",")), Ok(Kinds::all()));
            assert!(Kinds::parse("rings,glow").is_err());
            assert!(Kinds::parse("").is_err());
            let late = Kinds::parse("shadow,area@120").unwrap();
            assert!(late.at(Kind::Shadow, 0) && late.at(Kind::Area, 120));
            assert!(!late.at(Kind::Area, 119) && !late.at(Kind::Bolt, 500));
            assert_eq!(late.names(), "shadow,area@120");
            assert_eq!(Kinds::parse(&late.names()), Ok(late));
            assert!(Kinds::parse("area@soon").is_err());
            // A kind may name the recipe it is drawn by, after `all` too.
            let named = Kinds::parse("all,slash=sword,bolt=firebolt@60").unwrap();
            assert!(named.has(Kind::Rings) && named.at(Kind::Bolt, 60));
            assert!(!named.at(Kind::Bolt, 59));
            assert_eq!(named.recipe(Kind::Slash), Some("sword"));
            assert_eq!(named.recipe(Kind::Bolt), Some("firebolt"));
            assert_eq!(named.recipe(Kind::Area), None);
            assert_eq!(Kinds::parse(&named.names()), Ok(named));
            assert!(Kinds::parse("bolt=").is_err() && Kinds::parse("all,glow").is_err());
        }

        /// A kind that begins at a frame (`area@120`) draws nothing before it; on that frame
        /// every area then under way appears at once, each with its burst (the first frame a
        /// bench times against those after it); from a round after it on, the fight is the
        /// one that had it all along.
        #[test]
        fn a_kind_begins_at_its_frame() {
            let members = crowd(16);
            let mut late = fight_of(Kinds::parse("area@120").unwrap());
            let mut always = fight_of(Kinds::parse("area").unwrap());
            for n in 0..360 {
                let (a, b) = (
                    drawn(&mut late, n, &members),
                    drawn(&mut always, n, &members),
                );
                match n {
                    0..120 => assert!(a.is_empty(), "frame {n}"),
                    120 => assert!(!a.is_empty() && a != b, "frame {n}"),
                    240.. => assert_eq!(a, b, "frame {n}"),
                    _ => {}
                }
            }
        }
    }
}

#[cfg(test)]
mod pin;

#[cfg(test)]
mod tests {
    use super::*;

    const SWORD: Swing = Swing {
        reach: 72.0,
        arc_deg: 90.0,
        windup: 0.09,
        active: 0.045,
    };

    fn body(anim: u8, health: Option<u16>) -> Fighter {
        Fighter {
            key: 7,
            feet: Vec3::new(100.0, 50.0, 0.0),
            chest: 30.0,
            yaw: 90.0,
            anim,
            swing: Some(SWORD),
            side: Side::Foe,
            health,
        }
    }

    /// START.md 5, "In order": the edge of a shut room is seen by whoever stands before it,
    /// on the face he stands before and nowhere else; not from afar, and not from inside.
    #[test]
    fn a_shut_room_s_edge_is_drawn_before_whoever_it_stops() {
        let room = gm_core::collide::Aabb::new(
            Vec3::new(100.0, -400.0, 0.0),
            Vec3::new(900.0, 400.0, 256.0),
        );
        let drawn = |x: f32, y: f32| {
            let mut mesh = FxMesh::default();
            ward(&mut mesh, &room, Vec3::new(x, y, 0.0), 1.0);
            mesh.verts
        };
        let near = drawn(84.0, 0.0);
        assert!(!near.is_empty() && near.iter().all(|v| v.pos[0] == 100.0));
        assert!(near.iter().all(|v| (0.0..=128.0).contains(&v.pos[2])));
        let brightest = |verts: &[FxVertex]| verts.iter().map(|v| v.color[3]).fold(0.0, f32::max);
        let light = brightest(&near);
        assert!((WARD_INK * 0.5..=WARD_INK).contains(&light), "{light}");
        assert!(brightest(&drawn(-100.0, 0.0)) < brightest(&near) * 0.3);
        for (x, y) in [(-400.0, 0.0), (84.0, 700.0), (500.0, 0.0)] {
            assert!(drawn(x, y).is_empty(), "from {x} {y}");
        }
    }

    /// Every vertex of what a body's frame drew.
    fn frame(fx: &mut Effects, f: &Fighter, dt: f32) -> Vec<FxVertex> {
        let mut mesh = FxMesh::default();
        fx.begin(dt);
        fx.fighter(f, &mut mesh);
        fx.draw(Vec3::new(0.0, 0.0, 60.0), &mut mesh);
        fx.end();
        mesh.verts
    }

    #[test]
    fn a_sector_stays_between_its_radii_and_its_angles() {
        let mut mesh = FxMesh::default();
        let c = Vec3::new(10.0, -4.0, 3.0);
        mesh.sector(c, (45.0, 135.0), (20.0, 72.0), [1.0; 4], [1.0; 4]);
        assert_eq!(mesh.verts.len() % 3, 0);
        assert!(mesh.verts.len() >= 6 * 12, "a segment every 7.5 degrees");
        for v in &mesh.verts {
            let p = Vec3::from(v.pos) - c;
            let (r, a) = (p.truncate().length(), p.y.atan2(p.x).to_degrees());
            assert!((19.99..=72.01).contains(&r), "radius {r}");
            assert!((44.9..=135.1).contains(&a), "angle {a}");
            assert_eq!(p.z, 0.0);
        }
        // Nothing for an empty one.
        let n = mesh.verts.len();
        mesh.sector(c, (10.0, 10.0), (0.0, 5.0), [1.0; 4], [1.0; 4]);
        mesh.sector(c, (0.0, 90.0), (5.0, 5.0), [1.0; 4], [1.0; 4]);
        assert_eq!(mesh.verts.len(), n);
    }

    /// A frame of a body that swings its sword, `done` of the swing behind it, seen by `EYE`.
    fn swung(fx: &mut Effects, f: &Fighter, done: f32, dt: f32) -> Vec<FxVertex> {
        const EYE: Vec3 = Vec3::new(100.0, -220.0, 190.0);
        let mut mesh = FxMesh::default();
        fx.begin(dt);
        fx.fighter(f, &mut mesh);
        let points = fx.points();
        for key in fx.posing() {
            let pose = crowd::swing_pose(&points, f.feet, f.yaw, done);
            fx.posed(key, Some(&pose), EYE, &mut mesh);
        }
        fx.draw(EYE, &mut mesh);
        fx.end();
        mesh.verts
    }

    /// LOOK.md 13.14, the blows (2027-01-01): a wind-up draws nothing, on the floor or off it;
    /// the body's clip is the wind-up.
    #[test]
    fn a_windup_draws_nothing() {
        let mut fx = Effects::shipped();
        for anim in [anim::IDLE, anim::WINDUP, anim::WINDUP] {
            assert!(swung(&mut fx, &body(anim, None), 0.0, 0.016).is_empty());
        }
    }

    #[test]
    fn a_swing_leaves_one_slash_that_sweeps_and_fades() {
        let mut fx = Effects::shipped();
        swung(&mut fx, &body(anim::WINDUP, None), 0.0, 0.016);
        let first = swung(&mut fx, &body(anim::SWING, None), 0.2, 0.016);
        assert_eq!(fx.moments[0].len(), 1);
        // Still swinging the frame after: no second slash, and more of it behind the blade.
        let later = swung(&mut fx, &body(anim::SWING, None), 0.5, 0.016);
        assert_eq!(fx.moments[0].len(), 1);
        assert!(later.len() > first.len(), "{} {}", later.len(), first.len());
        // It is gone within half a second, though the body stands there still.
        for _ in 0..30 {
            swung(&mut fx, &body(anim::IDLE, None), 1.0, 0.016);
        }
        assert!(fx.moments[0].is_empty());
        assert!(swung(&mut fx, &body(anim::IDLE, None), 1.0, 0.016).is_empty());
        // A second swing is a second slash.
        swung(&mut fx, &body(anim::SWING, None), 0.0, 0.016);
        assert_eq!(fx.moments[0].len(), 1);
    }

    /// LOOK.md 13.14, the blows (2027-01-01): the sword's three, its thrust and every blow that
    /// names no recipe: nothing of them lies on the floor at any moment, a weapon in the hand or
    /// none; nothing is drawn at the wind-up but the maul's and the drill's tell; the strike is
    /// gone 0.35 s after it began and the hit as long after it landed; and a frame holds no more
    /// than 800 of their vertices, at 60 frames a second, at 120 and at 144.
    #[test]
    fn a_blow_lies_on_no_floor_and_is_soon_gone() {
        let pack = recipes::shipped_pack();
        let mut heavy = Vec::new();
        let mut blows = vec!["sword", "sword_2", "sword_3", "thrust"];
        // (The long and heavy blades, 2027-01-01.)
        blows.extend([
            "katana",
            "claymore",
            "greatsword",
            "scythe",
            "axe",
            "greataxe",
        ]);
        // (The short blades, the spear and the fists, 2027-01-01.)
        blows.extend(["dagger", "dagger_2", "dagger_3", "knife", "knife_hands"]);
        blows.extend(["spear", "fists", "fists_2"]);
        // (The blunt weapons'; and two a creature's, whose long wind-up is told at the head.)
        blows.extend(["staff", "mace", "hammer", "hammer_sweep", "warhammer"]);
        let told = ["maul", "drill"];
        blows.extend(told);
        for (key, hz) in blows
            .into_iter()
            .flat_map(|k| [60.0, 120.0, 144.0].map(|hz| (k, hz)))
        {
            let at = pack.abilities.iter().position(|a| a.key == key);
            let of = Of::Pack(at.expect(key) as u16 + 1);
            for bare in [false, true] {
                let mut fx = Effects::with(Book::shipped(Some(&pack)));
                let (dt, mut most) = (1.0 / hz, 0);
                let (windup, active) = (0.15_f32, 0.06_f32);
                let (mut t, mut struck, mut drew) = (0.0_f32, false, false);
                while t < 1.2 {
                    let stance = match t {
                        t if t < windup => anim::WINDUP,
                        t if t < windup + active => anim::SWING,
                        t if t < 0.6 => anim::RECOVER,
                        _ => anim::IDLE,
                    };
                    let f = body(stance, None);
                    const EYE: Vec3 = Vec3::new(100.0, -220.0, 190.0);
                    let mut mesh = FxMesh::default();
                    fx.begin(dt);
                    fx.acting(f.key, of, 0.0);
                    if !struck && t > windup + 0.1 {
                        struck = true;
                        fx.hit_of(f.key);
                        fx.seen_hit(f.feet + Vec3::new(0.0, 60.0, 40.0), 9, 5);
                    }
                    fx.fighter(&f, &mut mesh);
                    let points = fx.points();
                    // (Swung, it does not stand: it is taken on and back a little.)
                    let done = ((t - windup) / active).max(0.0);
                    let done = done.min(1.0 + 0.05 * (done - 1.0));
                    let mut pose = crowd::swing_pose(&points, f.feet, f.yaw, done);
                    if bare {
                        pose[recipes::TIP] = pose[1];
                    }
                    for body in fx.posing() {
                        fx.posed(body, Some(&pose), EYE, &mut mesh);
                    }
                    fx.draw(EYE, &mut mesh);
                    fx.end();
                    for v in &mesh.verts {
                        let over = v.pos[2] - f.feet.z;
                        assert!(over > 4.0, "{key} at {t:.3}: {over} over the floor");
                    }
                    let n = mesh.verts.len();
                    let tells = told.contains(&key);
                    assert!(t >= windup || n == 0 || tells, "{key} at its wind-up");
                    assert!(t < windup + 0.1 + dt + 0.35 || n == 0, "{key} at {t:.3}");
                    (most, drew) = (most.max(n), drew || n > 0);
                    t += dt;
                }
                println!("{key} bare {bare} at {hz}: {most} vertices");
                assert!(drew, "{key} at {hz}: nothing");
                if most > 800 {
                    heavy.push((key, hz, most));
                }
            }
        }
        assert!(heavy.is_empty(), "{heavy:?}");
    }

    /// LOOK.md 13.14, PROTOCOL.md 68 (the second half joined, 2027-01-01): a blow's hit is drawn
    /// by the row the ZONE names, not by what its striker acts by then. A body chops with the
    /// sword and begins a kick before the word of the hit comes: the hit is the sword's cut,
    /// down the way the blade went, and not the kick's burst. So too at eight frames a second,
    /// where the word comes two frames after the swing (its cut fell back to a level line).
    #[test]
    fn a_hit_is_of_the_blow_the_zone_names_and_keeps_its_blade_s_way() {
        let pack = recipes::shipped_pack();
        let id = |key: &str| pack.find(key).expect(key) + 1;
        let (sword, kick) = (id("sword"), id("kick"));
        for hz in [60.0_f32, 8.0] {
            let mut fx = Effects::with(Book::shipped(Some(&pack)));
            let own =
                |of: u16| Book::shipped(Some(&pack)).find(Of::acting(of), Beat::Hit, MELEE_OF);
            assert_ne!(own(sword), own(kick));
            const MELEE_OF: Maker = Maker::First(MELEE);
            const EYE: Vec3 = Vec3::new(100.0, -220.0, 190.0);
            let (dt, windup, active) = (1.0 / hz, 0.15_f32, 0.06_f32);
            let (mut t, mut made) = (0.05_f32, None);
            while made.is_none() {
                // (The kick begins 0.04 s after the sword's strike is over, the word of the
                // sword's hit comes 0.19 s after it.)
                let kicks = t >= windup + active + 0.04;
                let stance = match t {
                    t if t < windup => anim::WINDUP,
                    t if t < windup + active => anim::SWING,
                    _ if kicks => anim::WINDUP,
                    _ => anim::RECOVER,
                };
                let f = body(stance, None);
                let mut mesh = FxMesh::default();
                fx.begin(dt);
                fx.acting(f.key, Of::acting(if kicks { kick } else { sword }), 0.0);
                fx.fighter(&f, &mut mesh);
                // (A chop: the head comes down before the body, from over it to its knee.)
                let done = ((t - windup) / active).clamp(0.0, 1.0);
                let mut pose = crowd::swing_pose(&fx.points(), f.feet, f.yaw, 0.5);
                let (sin, cos) = (80.0 - 110.0 * done).to_radians().sin_cos();
                let fwd = Quat::from_rotation_z(f.yaw.to_radians()) * Vec3::X;
                pose[recipes::TIP] = pose[1] + (fwd * cos + Vec3::Z * sin) * 40.0;
                for body in fx.posing() {
                    fx.posed(body, Some(&pose), EYE, &mut mesh);
                }
                fx.draw(EYE, &mut mesh);
                if t >= windup + active + 0.19 {
                    fx.hit_by(f.key, sword);
                    fx.seen_hit(f.feet + Vec3::new(0.0, 60.0, 40.0), 9, 5);
                    made = fx.moments[1].last().map(|m| (m.look, m.place.blade));
                }
                fx.end();
                t += dt;
            }
            let (look, blade) = made.expect("a hit");
            assert_eq!(Some(look), own(sword), "at {hz}: the sword's own hit");
            assert!(blade.z < -0.4, "at {hz}: the cut goes {blade}, not down");
        }
    }

    /// LOOK.md 13.14, the short blades and the fists: a fist's sparks stand at the fist, and in
    /// the first person, where it is a hand's width from the eye and no pose is drawn, they are
    /// as much smaller as its hit is; from afar they are as large as the recipe says.
    #[test]
    fn a_fist_near_the_eye_does_not_fill_the_view() {
        let pack = recipes::shipped_pack();
        let at = |key| pack.abilities.iter().position(|a| a.key == key).unwrap() as u16 + 1;
        for key in ["fists", "fists_2"] {
            let wide = |eye: Vec3| {
                let mut fx = Effects::with(Book::shipped(Some(&pack)));
                let (mut wide, f) = (0.0_f32, body(anim::WINDUP, None));
                let fist = f.feet + Quat::from_rotation_z(f.yaw.to_radians()) * fx.book.palm();
                for n in 0..14 {
                    // (The strike begins as the wind-up ends.)
                    let f = body(if n < 2 { anim::WINDUP } else { anim::SWING }, None);
                    let mut mesh = FxMesh::default();
                    fx.begin(1.0 / 60.0);
                    fx.acting(f.key, Of::Pack(at(key)), 0.0);
                    fx.fighter(&f, &mut mesh);
                    for body in fx.posing() {
                        fx.posed(body, None, eye, &mut mesh);
                    }
                    fx.end();
                    let far = |v: &FxVertex| (Vec3::from(v.pos) - fist).length();
                    wide = mesh.verts.iter().map(far).fold(wide, f32::max);
                }
                wide
            };
            let feet = body(anim::SWING, None).feet;
            let (near, whole) = (wide(feet + Vec3::Z * 58.0), wide(feet + Vec3::Z * 400.0));
            assert!(
                whole > 15.0 && near < whole * 0.25,
                "{key}: {near}, {whole}"
            );
        }
    }

    /// FEEL.md 3.5: a blow's word lights the body it took health from, whether or not its
    /// health is known, with one spark where it landed; the fall of a known health shows
    /// nothing of its own, the own body's neither; a blow all blocked lights nothing.
    #[test]
    fn a_struck_body_is_lit_by_the_word_and_its_health_shows_nothing_more() {
        let mut fx = Effects::shipped();
        frame(&mut fx, &body(anim::IDLE, Some(100)), 0.016);
        assert!(frame(&mut fx, &body(anim::IDLE, Some(80)), 0.016).is_empty());
        assert_eq!((fx.flash(7), fx.sparked), (0.0, 0), "the health alone");
        let mut own = body(anim::IDLE, Some(50));
        own.side = Side::Own;
        frame(&mut fx, &own, 0.016);
        frame(
            &mut fx,
            &Fighter {
                health: Some(30),
                ..own
            },
            0.016,
        );
        assert_eq!((fx.own_hurt, fx.sparked), (0.0, 0), "the own health alone");
        // The words: another's blow on a stranger, the own hand's, a blow on the own body.
        fx.begin(0.016);
        fx.seen_hit(Vec3::new(100.0, 50.0, 30.0), 8, 12);
        fx.hit(Vec3::new(100.0, 50.0, 30.0), 7, 20, 0, None);
        fx.taken(Vec3::ZERO, Vec3::Z * 26.0, 5);
        assert_eq!((fx.flash(8), fx.flash(7)), (1.0, 1.0));
        assert_eq!((fx.flash(crate::avatars::OWN), fx.own_hurt), (1.0, 1.0));
        assert_eq!(fx.sparked, 3, "one a blow");
        // All blocked: the spark (and the own hand's "Blocked"), nobody lit.
        fx.begin(0.5);
        fx.seen_hit(Vec3::ZERO, 9, 0);
        fx.hit(Vec3::ZERO, 10, 0, 14, None);
        fx.taken(Vec3::ZERO, Vec3::Z * 26.0, 0);
        assert_eq!((fx.flash(9), fx.flash(10), fx.sparked), (0.0, 0.0, 5));
    }

    /// FEEL.md 3.5: when the zone's words are due. Another's blow: when the render tick has
    /// reached its stamp, and not while its striker winds up, for at most a band interval
    /// past the stamp, nor while a strike of its is still to be drawn; the own hand's as it
    /// comes, unless the own bolt is drawn on its way there; a healing and a parry at their
    /// stamps.
    #[test]
    fn the_words_are_due_on_the_drawn_blow() {
        let me = 1;
        let hit = |stamp: u32, by: u32| Word {
            stamp,
            by,
            said: Said::Hit {
                on: 5,
                at: Vec3::ZERO,
                amount: 3,
                absorbed: 0,
                matchup: None,
                killed: false,
                ability: 0,
            },
        };
        let due = |told: &mut Told, t: f32, winding: bool, inbound: bool| {
            let coming = |id: u32| match (id == 4, winding) {
                (true, true) => Coming::WindUp,
                _ => Coming::Nothing,
            };
            told.due(t.floor() as u32, me, 6, coming, |_| inbound).len()
        };
        let mut told = Told::default();
        told.push(hit(100, 4));
        assert_eq!(
            due(&mut told, 99.9, false, false),
            0,
            "not before the stamp"
        );
        assert_eq!(
            due(&mut told, 100.0, true, false),
            0,
            "its striker winds up"
        );
        assert_eq!(due(&mut told, 105.9, true, false), 0);
        assert_eq!(
            due(&mut told, 106.0, true, false),
            1,
            "a band interval at most"
        );
        told.push(hit(100, 4));
        assert_eq!(
            due(&mut told, 101.0, false, false),
            1,
            "the strike is drawn"
        );
        // A strike of its striker's still to be drawn holds the word past the count.
        told.push(hit(100, 4));
        let strikes = |_| Coming::Strike;
        assert_eq!(told.due(120, me, 6, strikes, |_| false).len(), 0);
        assert_eq!(due(&mut told, 121.0, false, false), 1, "drawn now");
        // A striker not in the frame (or the world) holds nothing.
        told.push(hit(100, 3));
        assert_eq!(due(&mut told, 100.0, true, false), 1);
        // The own hand's: as it comes, and once the own bolt is there.
        told.push(hit(100, me));
        assert_eq!(
            due(&mut told, 94.0, false, true),
            0,
            "the bolt is on its way"
        );
        assert_eq!(due(&mut told, 94.0, false, false), 1);
        // A healing and a parry: at their stamps, in the order they came.
        told.push(Word {
            stamp: 100,
            by: me,
            said: Said::Healed { on: 5, amount: 4 },
        });
        told.push(Word {
            stamp: 101,
            by: 4,
            said: Said::Parried,
        });
        assert_eq!(due(&mut told, 99.0, false, false), 0);
        let both = told.due(101, me, 6, |_| Coming::Nothing, |_| false);
        assert!(matches!(
            both[..],
            [
                Word {
                    said: Said::Healed { .. },
                    ..
                },
                Word {
                    said: Said::Parried,
                    ..
                }
            ]
        ));
        // The death blow is the last hit told on the body.
        told.push(hit(110, 4));
        told.push(hit(111, 4));
        told.killed(5);
        let killed: Vec<bool> = told
            .due(120, me, 6, |_| Coming::Nothing, |_| false)
            .iter()
            .map(|w| matches!(w.said, Said::Hit { killed: true, .. }))
            .collect();
        assert_eq!(killed, [false, true]);
    }

    #[test]
    fn an_area_bursts_once_inside_its_round() {
        let mut fx = Effects::shipped();
        let mut mesh = FxMesh::default();
        for _ in 0..3 {
            fx.begin(0.016);
            fx.area(
                3,
                (Vec3::new(0.0, 0.0, 10.0), 0.0),
                64.0,
                None,
                true,
                (Of::Unknown, None),
                &mut mesh,
            );
            fx.end();
        }
        assert_eq!(fx.moments[2].len(), 1);
        for v in &mesh.verts {
            let p = Vec3::from(v.pos);
            assert!(p.truncate().length() <= 80.0 && p.z < 60.0, "{p}");
        }
        // Not seen for a frame, then again: another area as far as anyone can tell.
        fx.begin(0.016);
        fx.end();
        fx.begin(0.016);
        fx.area(
            3,
            (Vec3::ZERO, 0.0),
            64.0,
            None,
            true,
            (Of::Unknown, None),
            &mut mesh,
        );
        assert_eq!(fx.moments[2].len(), 2);
    }

    #[test]
    fn a_bolt_is_a_streak_behind_its_head() {
        let mut fx = Effects::shipped();
        let mut mesh = FxMesh::default();
        let (pos, vel) = (Vec3::new(50.0, 0.0, 30.0), Vec3::new(900.0, 0.0, 0.0));
        let eye = Vec3::new(0.0, -200.0, 40.0);
        // Where it is first seen, it is a head alone: the streak grows as it flies, and
        // never reaches back behind its shooter (the camera, behind the shoulder).
        fx.begin(0.016);
        fx.projectile(9, pos, vel, 3.0, BOLT, eye, &mut mesh);
        let behind = mesh.verts.iter().map(|v| v.pos[0]).fold(f32::MAX, f32::min);
        assert!(behind >= pos.x - 15.1, "a head alone at first: {behind}");
        fx.end();
        fx.begin(0.016);
        let mut mesh = FxMesh::default();
        let pos = pos + Vec3::X * 200.0;
        fx.projectile(9, pos, vel, 3.0, BOLT, eye, &mut mesh);
        let behind = mesh.verts.iter().map(|v| v.pos[0]).fold(f32::MAX, f32::min);
        assert!((pos.x - 64.0..pos.x - 40.0).contains(&behind), "{behind}");
        // Its head is a halo several times its size, so it is seen end-on too.
        let wide = mesh
            .verts
            .iter()
            .map(|v| (Vec3::from(v.pos) - pos).length())
            .fold(0.0, f32::max);
        assert!(wide >= 15.0, "{wide}");
        // Standing still (its first sample): the head alone, its two diamonds.
        let n = mesh.verts.len();
        fx.projectile(10, pos, Vec3::ZERO, 3.0, BOLT, eye, &mut mesh);
        assert_eq!(mesh.verts.len() - n, 24);
    }

    /// The own Illusion Slash as the owner threw it (2026-12-24): 1200 units a second for
    /// 0.4 s along +x.
    fn slash() -> Shot {
        Shot {
            tick: 7,
            from: Vec3::new(0.0, 0.0, 40.0),
            vel: Vec3::new(1200.0, 0.0, 0.0),
            fall: 0.0,
            radius: 12.0,
            life: 0.4,
            pierce: 2,
            ink: BOLT,
        }
    }

    /// Frames of 60 a second until nothing is drawn: when, and where each bolt drawn is.
    /// `told` is what the zone says that frame.
    fn flight(
        shot: Shot,
        bodies: &[(u32, Capsule)],
        mut told: impl FnMut(&mut Effects, f32),
    ) -> Vec<(f32, Vec<Vec3>)> {
        let world = gm_core::collide::BoxWorld::floor();
        let mut fx = Effects::shipped();
        fx.launch(shot);
        let mut frames = vec![(0.0, vec![fx.tracers[0].pos])];
        for n in 1..240 {
            let now = n as f32 / 60.0;
            fx.begin(1.0 / 60.0);
            told(&mut fx, now);
            fx.fly(&world, bodies);
            let up: Vec<_> = fx.tracers.iter().filter(|t| !t.over).collect();
            let mut mesh = FxMesh::default();
            fx.draw(Vec3::new(0.0, -300.0, 60.0), &mut mesh);
            assert_eq!(mesh.verts.is_empty(), up.is_empty(), "drawn as it is flown");
            if !up.is_empty() {
                frames.push((now, up.iter().map(|t| t.pos).collect()));
            }
        }
        assert!(fx.tracers.is_empty(), "forgotten in the end");
        frames
    }

    /// From the hand to its end at one pace, one bolt in every frame, whenever the zone's
    /// word of it comes and however far on its way the zone has it by then.
    #[test]
    fn the_own_bolt_flies_one_line_at_one_pace() {
        let at = |x: f32| Vec3::new(x, 0.0, 40.0);
        // On a good line: heard of 0.11 s after the launch, 360 units out; gone at 480. With
        // 125 ms of round trip: 0.26 s after it, at the end of its flight already.
        for (first, when) in [(360.0, 0.11), (480.0, 0.26)] {
            let frames = flight(slash(), &[], |fx, now| {
                if now >= when {
                    let gone = (now >= when + 0.15).then_some((at(480.0), 0.05));
                    fx.heard(7, 31, at(first), gone);
                }
            });
            for (now, bolts) in &frames {
                assert_eq!(bolts.len(), 1, "one bolt at {now}");
                let want = (1200.0 * now).min(480.0);
                assert!((bolts[0] - at(want)).length() < 1.0, "{now}: {}", bolts[0]);
            }
            let (now, _) = frames.last().unwrap();
            assert!((0.39..0.43).contains(now), "it ends with its life: {now}");
        }
        // One the zone never speaks of (it was not let go there) is not drawn for long.
        let long = Shot {
            life: 3.0,
            ..slash()
        };
        let (now, _) = *flight(long, &[], |_, _| {}).last().unwrap();
        assert!((0.55..0.65).contains(&now), "{now}");
    }

    /// It stops at the first body it does not go through, and where the zone's stopped.
    #[test]
    fn the_own_bolt_ends_where_it_met_something() {
        let body = |x: f32| Capsule {
            a: Vec3::new(x, 0.0, 16.0),
            b: Vec3::new(x, 0.0, 56.0),
            radius: 16.0,
        };
        let end = |shot: Shot, bodies: &[(u32, Capsule)]| {
            flight(shot, bodies, |_, _| {}).last().unwrap().1[0].x
        };
        let bodies = [(3, body(100.0)), (4, body(200.0)), (5, body(300.0))];
        // Two let it through: it ends at the third's near side, its own size before it.
        assert!((end(slash(), &bodies) - 272.0).abs() < 1.0);
        let stops = Shot {
            pierce: 0,
            ..slash()
        };
        assert!((end(stops.clone(), &bodies) - 72.0).abs() < 1.0);
        // The zone's met something at about 240 that is not in this client's picture.
        let last = Vec3::new(240.0, 0.0, 40.0);
        let frames = flight(stops, &[], |fx, now| {
            if now > 0.1 {
                fx.heard(7, 31, last, Some((last, 0.0)));
            }
        });
        assert!((frames.last().unwrap().1[0].x - 240.0).abs() < 1.0);
    }

    /// FEEL.md 3.4: the drawn bolt says where its flight ended on something, on the frame
    /// it is drawn there, once: a body (or a wall) in this picture, or where the zone's bolt
    /// stopped short of its time though nothing is there here; not where its time ran out.
    #[test]
    fn the_own_bolt_says_where_it_landed() {
        let body = Capsule {
            a: Vec3::new(300.0, 0.0, 16.0),
            b: Vec3::new(300.0, 0.0, 56.0),
            radius: 16.0,
        };
        let ends = |bodies: &[(u32, Capsule)], told: &dyn Fn(&mut Effects, f32)| {
            let world = gm_core::collide::BoxWorld::floor();
            let mut fx = Effects::shipped();
            fx.launch(Shot {
                pierce: 0,
                ..slash()
            });
            let mut ends = Vec::new();
            for n in 1..120 {
                fx.begin(1.0 / 60.0);
                told(&mut fx, n as f32 / 60.0);
                for (at, _) in fx.fly(&world, bodies) {
                    ends.push((at, fx.bolts_drawn()));
                }
            }
            ends
        };
        // A body: once, at its near side, its own size before it, drawn there that frame.
        let e = ends(&[(3, body)], &|_, _| {});
        assert_eq!(e.len(), 1, "{e:?}");
        assert!((e[0].0.x - 272.0).abs() < 1.0 && e[0].1 == 1, "{e:?}");
        // Its time up in the air: nothing.
        assert!(ends(&[], &|_, _| {}).is_empty());
        // The zone's bolt stopped at 240, short of its time: there.
        let last = Vec3::new(240.0, 0.0, 40.0);
        let e = ends(&[], &|fx, now| {
            if now > 0.1 {
                fx.heard(7, 31, last, Some((last, 0.0)));
            }
        });
        assert_eq!(e.len(), 1, "{e:?}");
        assert!((e[0].0.x - 240.0).abs() < 1.0 && e[0].1 == 1, "{e:?}");
        // The zone's bolt flew its whole time: nothing.
        let whole = Vec3::new(480.0, 0.0, 40.0);
        let e = ends(&[], &|fx, now| {
            if now > 0.1 {
                fx.heard(7, 31, whole, Some((whole, 0.0)));
            }
        });
        assert!(e.is_empty(), "{e:?}");
    }

    /// The zone's word of a hit comes before the own bolt is drawn at the wound: the word
    /// waits for it (`Told::due`, `Effects::inbound`), and its number and its spark with it.
    /// A blow of another kind is shown at once.
    #[test]
    fn a_hit_is_shown_when_the_own_bolt_arrives() {
        let world = gm_core::collide::BoxWorld::floor();
        let mut fx = Effects::shipped();
        let mut told = Told::default();
        fx.launch(slash());
        let word = |at: Vec3, amount: u32| Word {
            stamp: 0,
            by: 1,
            said: Said::Hit {
                on: 5,
                at,
                amount,
                absorbed: 0,
                matchup: None,
                killed: false,
                ability: 0,
            },
        };
        let mut shown = Vec::new();
        for n in 1..30 {
            // (A frame hears the zone before its effects begin.)
            if n == 6 {
                told.push(word(Vec3::new(240.0, 3.0, 40.0), 6));
                told.push(word(Vec3::new(0.0, 80.0, 40.0), 9));
            }
            fx.begin(1.0 / 60.0);
            fx.fly(&world, &[]);
            for w in told.due(0, 1, 6, |_| Coming::Nothing, |at| fx.inbound(at)) {
                if let Said::Hit { at, amount, .. } = w.said {
                    fx.hit(at, 5, amount, 0, None);
                }
            }
            let texts: Vec<_> = fx.numbers().into_iter().map(|p| p.text).collect();
            shown.push((n as f32 / 60.0, texts));
        }
        let first = |text: &str| {
            let at = shown.iter().find(|(_, t)| t.iter().any(|t| t == text));
            at.expect("shown").0
        };
        assert!((first("9") - 0.1).abs() < 0.001);
        assert!((first("6") - 0.2).abs() < 0.02, "{}", first("6"));
    }

    /// The zone's spread: a shot of three is one bolt until the zone's are heard of, then
    /// three, each eased onto its own line and none at another pace.
    #[test]
    fn the_own_bolts_take_the_zones_lines() {
        let lines = [-4.0, 1.0, 5.0_f32];
        let place = |k: usize, x: f32| Vec3::new(x, x * lines[k] / 200.0, 40.0);
        let frames = flight(slash(), &[], |fx, now| {
            if now >= 0.15 {
                for k in 0..3 {
                    fx.heard(7, 31 + k as u32, place(k, 200.0), None);
                }
            }
        });
        assert_eq!(frames[3].1.len(), 1);
        let (now, bolts) = frames.last().unwrap();
        assert_eq!(bolts.len(), 3);
        for (k, b) in bolts.iter().enumerate() {
            let want = place(k, (1200.0 * now).min(480.0));
            assert!((*b - want).length() < 1.0, "{b} is not on {want}");
        }
        for pair in frames.windows(2) {
            let (was, is) = (pair[0].1[0], pair[1].1[0]);
            assert!((is.y - was.y).abs() < 4.0, "no jump aside: {was} to {is}");
        }
    }

    /// An arrow of the First Person style (MODES.md 3.3), let go at the origin along x with
    /// a body's hull 480 units off under the sight, drawn at 60 frames a second from the eye:
    /// for each frame where its head is drawn, and how large it stands on the screen (the
    /// widest it reaches from the head, over its distance).
    fn first_person(powder: bool) -> Vec<(Vec3, f32)> {
        let world = gm_core::collide::BoxWorld::floor();
        let eye = Vec3::new(0.0, 0.0, 46.0);
        let shot = Shot {
            from: eye,
            vel: Vec3::new(1600.0, 0.0, 0.0),
            radius: 2.0,
            life: 3.0,
            pierce: 0,
            ..slash()
        };
        let hand = FromHand {
            aside: Vec3::new(16.0, -4.0, -2.0),
            meets: 478.0 / 1600.0,
            powder,
        };
        let man = Capsule::upright(Vec3::new(494.0, 0.0, 0.0), 14.0, 80.0);
        let mut fx = Effects::shipped();
        fx.launch_from_hand(shot, hand);
        let mut frames = Vec::new();
        for _ in 0..60 {
            let mut mesh = FxMesh::default();
            fx.draw(eye, &mut mesh);
            if mesh.verts.is_empty() {
                break;
            }
            // (The last triangles are the head's core: each begins at its middle.)
            let head = Vec3::from(mesh.verts[mesh.verts.len() - 3].pos);
            let halo = &mesh.verts[mesh.verts.len() - 24..];
            let wide = halo
                .iter()
                .map(|v| (Vec3::from(v.pos) - head).length())
                .fold(0.0, f32::max);
            frames.push((head, wide / (head - eye).length()));
            fx.begin(1.0 / 60.0);
            fx.fly(&world, &[(9, man)]);
        }
        frames
    }

    /// It is seen to leave the weapon and go straight, at one pace, to the point under the
    /// sight, though it is tested from the eye.
    #[test]
    fn a_first_person_shot_is_drawn_from_the_weapon_to_the_point_under_the_sight() {
        let frames = first_person(false);
        let (hand, end) = (Vec3::new(16.0, -4.0, 44.0), Vec3::new(478.0, 0.0, 46.0));
        assert!((frames[0].0 - hand).length() < 0.01, "{}", frames[0].0);
        let last = frames.last().unwrap().0;
        assert!((last - end).length() < 0.5, "it ends at {last}");
        let way = (end - hand).normalize();
        for pair in frames.windows(2) {
            let (was, is) = (pair[0].0, pair[1].0);
            let off = (is - hand).reject_from_normalized(way).length();
            assert!(off < 0.05, "{is} is {off} beside the way");
            let step = (is - was).dot(way);
            assert!(
                step <= 26.0 && (step > 25.0 || is == last),
                "a step of {step}"
            );
        }
    }

    /// An arrow does not go off like a gun (the playtest's A-28): at 1920 by 1080 its head's
    /// halo is never wider than 30 pixels to a side, from the bow to the far end of its way,
    /// where the shot of a weapon with powder fills half the frame's height at the barrel.
    #[test]
    fn only_powder_flashes_at_the_weapon() {
        // The frame's half height at 1080 pixels and 75 degrees, in pixels a unit at a unit.
        let far = 540.0 / 37.5_f32.to_radians().tan();
        let arrow = first_person(false);
        for (n, (at, wide)) in arrow.iter().enumerate() {
            assert!(
                wide * far < 30.0,
                "frame {n} at {at}: {} pixels",
                wide * far
            );
            assert!(wide * far > 10.0, "frame {n} at {at}: seen, {}", wide * far);
        }
        let ball = first_person(true);
        assert!(ball[0].1 * far > 400.0, "{} pixels", ball[0].1 * far);
        // Far off the two are one picture.
        assert_eq!(ball[14], arrow[14]);
    }

    /// A bolt that hits nobody is seen to land (the playtest's B-47): an arrow stands where it
    /// struck the wall and is gone after a while; a spell's bolt leaves its dust alone, a
    /// bullet nothing (the zone tells of its mark), and one that met a body nothing either.
    #[test]
    fn a_miss_is_seen_where_it_lands() {
        let mut world = gm_core::collide::BoxWorld::floor();
        world.push(Vec3::new(300.0, -99.0, 0.0), Vec3::new(320.0, 99.0, 99.0));
        let man = Capsule::upright(Vec3::new(200.0, 0.0, 0.0), 14.0, 56.0);
        // How many triangles are drawn half a second after it landed, and how long any are.
        let seen = |arrow: bool, speed: f32, bodies: &[(u32, Capsule)]| {
            let mut fx = Effects::shipped();
            fx.launch(Shot {
                vel: Vec3::X * speed,
                pierce: 0,
                life: 3.0,
                ..slash()
            });
            if arrow {
                fx.it_sticks();
            }
            let (mut lasts, mut later) = (0, 0);
            for n in 1..=1400 {
                fx.begin(1.0 / 60.0);
                fx.fly(&world, bodies);
                let mut mesh = FxMesh::default();
                fx.draw(Vec3::new(0.0, 0.0, 46.0), &mut mesh);
                if !mesh.verts.is_empty() {
                    lasts = n;
                }
                if n == 50 {
                    later = mesh.verts.len() / 3;
                }
            }
            (later, lasts as f32 / 60.0)
        };
        let (shaft, secs) = seen(true, 1200.0, &[]);
        assert_eq!(shaft, 6, "the shaft and its two feathers");
        assert!((secs - 0.25 - STUCK_SECS).abs() < 0.1, "{secs}");
        let (_, secs) = seen(false, 1200.0, &[]);
        assert!((secs - 0.25 - DUST_SECS).abs() < 0.1, "{secs}");
        for (speed, bodies) in [(20_000.0, vec![]), (1200.0, vec![(9, man)])] {
            let (_, secs) = seen(true, speed, &bodies);
            assert!(secs < 0.3, "{speed}: nothing stays, {secs}");
        }
    }

    /// What the online frame draws through this file for one scripted fight: two bodies
    /// winding up and swinging (one a swing no frame drew), the own body struck and healed,
    /// the zone's words, two bolts, two areas, the own bolt, a bullet's mark, the rings of
    /// every side and the shadows; the frames' vertices in order, by their bits.
    fn online_fight() -> (usize, u64) {
        let world = gm_core::collide::BoxWorld::floor();
        let eye = Vec3::new(0.0, -300.0, 60.0);
        let hammer = Swing {
            reach: 76.0,
            arc_deg: 80.0,
            windup: 0.3,
            active: 0.08,
        };
        let mut fx = Effects::shipped();
        let (mut count, mut hash) = (0, 0xcbf2_9ce4_8422_2325_u64);
        for n in 0..60u32 {
            let mut mesh = FxMesh::default();
            fx.begin(1.0 / 60.0);
            match n {
                5 => fx.launch(Shot {
                    tick: 5,
                    from: Vec3::new(0.0, -280.0, 40.0),
                    vel: Vec3::new(0.0, 1200.0, 0.0),
                    fall: 0.0,
                    radius: 4.0,
                    life: 0.4,
                    pierce: 0,
                    ink: By {
                        of: Of::Unknown,
                        damage: Some(DamageType::Fire),
                        side: Side::Own,
                    },
                }),
                12 => fx.impact(Vec3::new(40.0, 200.0, 30.0), Vec3::NEG_Y),
                17 => fx.seen_hit(Vec3::new(-60.0, 80.0, 32.0), 8, 9),
                25 => fx.hit(Vec3::new(100.0, 50.0, 30.0), 7, 20, 0, Some(true)),
                30 => fx.taken(
                    Vec3::new(0.0, -280.0, 32.0),
                    Vec3::new(0.0, -280.0, 58.0),
                    12,
                ),
                _ => {}
            }
            let struck = Capsule {
                a: Vec3::new(0.0, 120.0, 16.0),
                b: Vec3::new(0.0, 120.0, 56.0),
                radius: 16.0,
            };
            fx.fly(&world, &[(9, struck)]);
            let a = match n {
                5..15 => anim::WINDUP,
                15..19 => anim::SWING,
                19..37 => anim::RECOVER,
                _ => anim::IDLE,
            };
            fx.fighter(&body(a, None), &mut mesh);
            let b = match n {
                20..38 => anim::WINDUP,
                38..51 => anim::RECOVER,
                _ => anim::IDLE,
            };
            let friend = Fighter {
                key: 8,
                feet: Vec3::new(-60.0, 80.0, 0.0),
                yaw: 45.0,
                anim: b,
                swing: Some(hammer),
                side: Side::Friend,
                ..body(anim::IDLE, None)
            };
            fx.fighter(&friend, &mut mesh);
            let own = Fighter {
                key: crate::avatars::OWN,
                feet: Vec3::new(0.0, -280.0, 0.0),
                side: Side::Own,
                swing: None,
                health: Some(match n {
                    0..30 => 100,
                    30..40 => 88,
                    _ => 95,
                }),
                ..body(anim::IDLE, None)
            };
            fx.fighter(&own, &mut mesh);
            if (10..30).contains(&n) {
                let p = Vec3::new(-200.0 + 30.0 * n as f32, 150.0, 40.0);
                fx.projectile(
                    50,
                    p,
                    Vec3::new(1800.0, 0.0, 0.0),
                    3.0,
                    BOLT,
                    eye,
                    &mut mesh,
                );
            }
            if (40..46).contains(&n) {
                fx.projectile(
                    51,
                    Vec3::new(30.0, 90.0, 50.0),
                    Vec3::ZERO,
                    2.0,
                    BOLT,
                    eye,
                    &mut mesh,
                );
            }
            if (20..51).contains(&n) {
                fx.area(
                    60,
                    (Vec3::new(80.0, 160.0, 0.0), 0.0),
                    128.0,
                    None,
                    true,
                    (Of::Unknown, None),
                    &mut mesh,
                );
            }
            if (45..60).contains(&n) {
                fx.area(
                    61,
                    (Vec3::new(-90.0, 40.0, 0.0), 0.0),
                    64.0,
                    None,
                    false,
                    (Of::Unknown, None),
                    &mut mesh,
                );
            }
            fx.draw(eye, &mut mesh);
            fx.end();
            side_ring(&mut mesh, Vec3::new(0.0, -280.0, 0.0), Ring::Own);
            side_ring(&mut mesh, Vec3::new(-60.0, 80.0, 0.0), Ring::Ally);
            side_ring(&mut mesh, Vec3::new(100.0, 50.0, 0.0), Ring::Foe);
            aspect_ring(&mut mesh, Vec3::new(100.0, 50.0, 0.0), 90.0, 0b1);
            aspect_ring(&mut mesh, Vec3::new(-60.0, 80.0, 0.0), 45.0, 0b10_0100);
            let feet = [
                (Vec3::new(0.0, -280.0, 0.0), 1.0),
                (Vec3::new(100.0, 50.0, 40.0), 1.0),
                (Vec3::new(0.0, 1800.0, 0.0), 1.3),
            ];
            blobs(&world, &feet, eye, &mut mesh);
            count += mesh.verts.len();
            for v in &mesh.verts {
                for x in v.pos.iter().chain(&v.color) {
                    for byte in x.to_bits().to_le_bytes() {
                        hash = (hash ^ byte as u64).wrapping_mul(0x0100_0000_01b3);
                    }
                }
            }
        }
        (count, hash)
    }

    /// What an online frame draws through this file is what it drew before the offline
    /// crowd's fight came (LOOK.md 13.6, 2026-12-24): pinned on the branch's tip before
    /// that package (f6ceeed1), by the vertices' bits. A package that means to change what
    /// the online frame draws changes these numbers and says so in LOOK.md 13. (AP6a: a
    /// slash is a frame old as it is made, FEEL.md 3.2; it was 229,620 vertices. 2027-01-01: no
    /// wedge, a blow nobody poses leaves no slash, and an area draws nothing on the floor,
    /// LOOK.md 13.14; it was 229,182, of which the blows took 21,954 and the area 5,604. The
    /// join of that day: nine of its trails are nearer its eye than `shot::TRAIL_NEAR` and are
    /// drawn in five pieces for one, 216 vertices more than 201,624; with every trail a streak
    /// the frame was that one to the bit.)
    #[test]
    fn the_online_frame_draws_what_it_drew() {
        assert_eq!(online_fight(), (201_840, 13_512_626_103_368_890_866));
    }

    /// LOOK.md 13.6: a frame's effects are counted once by its number, as the mean and the
    /// most a frame, in triangles and in the bytes uploaded for them (28 a vertex).
    #[test]
    fn a_frame_is_counted_once() {
        let mut tally = Tally::default();
        let mut mesh = FxMesh::default();
        mesh.sector(Vec3::ZERO, (0.0, 90.0), (0.0, 10.0), [1.0; 4], [1.0; 4]);
        assert_eq!(mesh.verts.len(), 72);
        tally.count(0, &mesh);
        tally.count(0, &mesh);
        mesh.sector(Vec3::ZERO, (90.0, 180.0), (0.0, 10.0), [1.0; 4], [1.0; 4]);
        tally.count(1, &mesh);
        assert_eq!(tally.frames, 2);
        assert_eq!(
            tally.fields(),
            "fx_tris_avg=36.0 fx_tris_max=48 fx_bytes_avg=3024 fx_bytes_max=4032"
        );
        assert_eq!(
            Tally::default().fields(),
            "fx_tris_avg=0.0 fx_tris_max=0 fx_bytes_avg=0 fx_bytes_max=0"
        );
    }

    #[test]
    fn numbers_float_up_and_fade() {
        let mut fx = Effects::shipped();
        let mut mesh = FxMesh::default();
        let own = |health: u16| Fighter {
            side: Side::Own,
            ..body(anim::IDLE, Some(health))
        };
        let me = own(100);
        fx.begin(0.016);
        fx.fighter(&me, &mut mesh);
        // The zone's word of a blow on the own body: "-30" in red, the health's fall alone
        // saying nothing (FEEL.md 3.5). The zone's word of the own hand's blow is gold.
        fx.begin(0.016);
        fx.fighter(&own(70), &mut mesh);
        let other = Fighter {
            key: 2,
            side: Side::Foe,
            health: Some(50),
            ..me
        };
        fx.fighter(&other, &mut mesh);
        fx.fighter(
            &Fighter {
                health: Some(20),
                ..other
            },
            &mut mesh,
        );
        assert!(fx.numbers().is_empty());
        fx.taken(Vec3::ZERO, Vec3::Z * 58.0, 30);
        fx.hit(Vec3::new(100.0, 0.0, 70.0), 2, 30, 0, None);
        fx.hit(Vec3::new(100.0, 0.0, 70.0), 2, 0, 12, None);
        let pops = fx.numbers();
        let texts: Vec<&str> = pops.iter().map(|p| p.text.as_str()).collect();
        assert_eq!(texts, ["\u{2212}30", "30", "Blocked"]);
        assert_eq!(pops[0].blow, Blow::Taken);
        assert_eq!(pops[1].blow, Blow::Dealt);
        assert!(pops.iter().all(|p| p.lift < 0.05 && p.ink[3] > 0.99));
        // Healed from alive: green. Up from dead (a respawn): not a healing.
        fx.begin(0.016);
        fx.fighter(&own(90), &mut mesh);
        assert_eq!(fx.numbers()[3].text, "+20");
        fx.begin(0.016);
        fx.fighter(&own(0), &mut mesh);
        fx.begin(0.016);
        fx.fighter(&own(100), &mut mesh);
        assert_eq!(fx.numbers().len(), 4, "no -90 of the health, and no +100");
        // Half way it has floated most of its way; at the end it is faded and gone.
        // (A frame is at most a quarter of a second to the effects.)
        fx.begin(0.25);
        fx.begin(0.25);
        let p = &fx.numbers()[0];
        assert!(p.lift > 0.7 && p.lift < 0.9, "{}", p.lift);
        fx.begin(0.25);
        fx.begin(0.25);
        let p = &fx.numbers()[0];
        assert!(p.ink[3] < 0.5 && p.ink[3] > 0.0, "{}", p.ink[3]);
        fx.begin(0.2);
        assert!(fx.numbers().is_empty());
        // Somebody else's fight (13.13): small, pale, no word for a block; another's
        // Regen on another body is a small "+", the own hand's the large one.
        fx.begin(0.016);
        fx.seen_hit(Vec3::new(100.0, 0.0, 70.0), 2, 17);
        fx.seen_hit(Vec3::new(100.0, 0.0, 70.0), 2, 0);
        fx.healed(Vec3::new(100.0, 0.0, 90.0), 8, false);
        fx.healed(Vec3::new(100.0, 0.0, 90.0), 9, true);
        let pops = fx.numbers();
        let texts: Vec<&str> = pops.iter().map(|p| p.text.as_str()).collect();
        assert_eq!(texts, ["17", "+8", "+9"]);
        assert_eq!(pops[0].blow, Blow::Seen);
        assert_eq!(pops[1].blow, Blow::SeenHealed);
        assert_eq!(pops[2].blow, Blow::Mended);
        assert!(
            pops[0].ink[3] < 0.8 && pops[2].ink[3] > 0.99,
            "another's is paler"
        );
    }
}
