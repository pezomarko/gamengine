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

use glam::Vec3;
use gm_core::geom::{Capsule, sweep_sphere_capsule};
use gm_core::sim::anim;
use gm_core::trace::{CollisionWorld, Hull};
use gm_core::vocab::DamageType;
use gm_model::fx::{Beat, Row, Subject};

pub mod aim;
pub mod recipes;
use recipes::{AREA, Book, Ctx, GUARD, MELEE, Maker, PROJECTILE, Pass, Place};
pub use recipes::{Lands, Of};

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
    /// The seconds of the cast it was last told to act, and where its area was to land.
    cast: f32,
    lands: Lands,
    /// Where it stood in the last frame: what a word about it is drawn on.
    place: Place,
    /// Its guard, still up after `WHIFF_SECS`, met nothing: said once a guard.
    whiffed: bool,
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
}

/// One of the zone's bolts as the frames draw it: where it was first seen, in which frame
/// last and for how long now; where, how fast, how large and by what it was drawn last.
#[derive(Clone, Copy)]
struct Flight {
    first: Vec3,
    frame: u64,
    age: f32,
    pos: Vec3,
    vel: Vec3,
    radius: f32,
    by: By,
}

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
    over: bool,
    /// Its end is where it met something: a wall or a body in this picture, or what the
    /// zone's bolt met before its time was up (`heard`); and whether that was heard yet.
    met: bool,
    sounded: bool,
    /// What it met was a body (the zone's word of an end this picture's world does not
    /// have is of one); else the facing of the surface it met.
    on_body: bool,
    normal: Vec3,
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
            over: false,
            met: false,
            sounded: false,
            on_body: false,
            normal: Vec3::ZERO,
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

    /// How long until it is drawn at `at`, a place on its way that it has not come to yet.
    fn until(&self, at: Vec3) -> Option<f32> {
        let there = self.time_to(at);
        let on_its_way = (at - self.at(there)).length() < 24.0;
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
        if self.id.is_some() {
            self.bent = (self.bent + dt / BEND_SECS).min(1.0);
        }
        let was = self.pos;
        let next = self.at(self.age.min(self.end));
        let trace = world.trace(Hull::Point, was, next);
        let wall = trace.fraction;
        let mut met: Vec<(f32, u32)> = bodies
            .iter()
            .filter(|(id, _)| !self.through.contains(id))
            .filter_map(|(id, cap)| {
                sweep_sphere_capsule(was, next, self.shot.radius, cap).map(|f| (f, *id))
            })
            .filter(|(f, _)| *f <= wall)
            .collect();
        met.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut stop = wall;
        for (f, id) in met {
            if self.through.len() >= self.shot.pierce as usize {
                stop = f;
                break;
            }
            self.through.push(id);
        }
        self.pos = was.lerp(next, stop);
        if stop < 1.0 {
            self.end = self.age;
            self.met = true;
            (self.on_body, self.normal) = (stop < wall, trace.plane_normal);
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
/// An own bolt that ended is remembered this long: the zone's bolt of it still comes.
const TRACER_KEPT_SECS: f32 = 2.0;
/// A body that was hit is lit for this long.
const FLASH_SECS: f32 = 0.14;
/// A word of a hit is of a body an area caught when an area of its ability appeared no
/// longer ago than this (FEEL.md 9): 0.4 s by the zone's clock, as the sound has it, and
/// the most a frame shows an area before its tick, a quarter of a second.
const CAUGHT_SECS: f32 = 0.65;
/// How long an area that appeared, and a bolt that burst, are remembered.
const BURST_KEPT_SECS: f32 = 1.0;
/// A guard still up this long after it opened met nothing: its whiff (SOUND.md 3).
const WHIFF_SECS: f32 = 0.25;
/// A cast that ended this much short of its time is still let go, not cut: the own
/// body's by its prediction (three frames), another's by its band's interval (six ticks at
/// 64 Hz, two at 20 Hz: its first and last samples of the cast come that much late).
const OWN_SLACK: f32 = 0.05;
const BAND_SLACK: f32 = 0.1;
/// One of the zone's bolts that is gone met what stood within this long of its way on.
const GONE_SECS: f32 = 0.15;
/// The most bolts that are gone and not yet asked about (a frame asks them all, `fly`; a
/// bench that never asks keeps no more).
const GONE_MAX: usize = 64;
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
/// newest snapshot tick when it came (`Told::due` says when it is shown).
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
    /// `absorbed`; `matchup` as `Pop::matchup`; `killed`: it was the death blow.
    Hit {
        on: u32,
        at: Vec3,
        amount: u32,
        absorbed: u32,
        matchup: Option<bool>,
        killed: bool,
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
    /// drawn still `inbound` to where it landed.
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
    /// Where the area each body casts will land this frame (`aimed`): forgotten with `acts`.
    aims: HashMap<u32, Lands>,
    areas: HashMap<u32, (f32, u64)>,
    /// The zone's bolts in the frames: its streak reaches no further back than where each
    /// was first seen.
    bolts: HashMap<u32, Flight>,
    /// The zone's bolts that the last frame no longer had: what each met is asked of the
    /// world in the next (`fly`).
    gone: Vec<Flight>,
    /// The areas that appeared a moment ago, by their ability, and for how long now: a
    /// word of a hit of that ability within `CAUGHT_SECS` is of a body the area caught.
    caught: Vec<(Of, f32)>,
    /// The bolts that burst where their drawn flight ended a moment ago, by their
    /// ability: the zone's area of one makes no second burst.
    burst: Vec<(Of, f32)>,
    /// The moments in the air, by what they stand on: a body's (a slash), a hit's (a
    /// spark), a place's (a burst). Drawn in that order.
    moments: [Vec<Moment>; 3],
    /// The beats of this frame whose layers stand on a pose (`posed` draws them).
    pending: Vec<Pending>,
    /// Whose blow the next word shown is (`hit_of`): what it last acted.
    striker: Option<Of>,
    /// Where the eye was when the last frame's effects were drawn: what a body's beat
    /// faces, whose layers are drawn before the frame's eye is told.
    eye: std::cell::Cell<Vec3>,
    tracers: Vec<Tracer>,
    numbers: Vec<Number>,
    decals: Vec<Decal>,
    flashes: HashMap<u32, f32>,
    frame: u64,
    dt: f32,
    /// Whether the frame is the first person's: the own body is not drawn (`first_person`).
    first: bool,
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
        for list in &mut self.moments {
            for m in list.iter_mut() {
                m.age += dt;
            }
            list.retain(|m| m.age < m.lasts);
        }
        self.tracers.retain(|t| t.age < t.end + TRACER_KEPT_SECS);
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
        for (_, age) in self.caught.iter_mut().chain(&mut self.burst) {
            *age += dt;
        }
        self.caught.retain(|(_, age)| *age < BURST_KEPT_SECS);
        self.burst.retain(|(_, age)| *age < BURST_KEPT_SECS);
        self.own_hurt = (self.own_hurt - dt * 3.0).max(0.0);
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

    /// The own kit, by the pack's ids of its slots (cheap when it has not changed).
    pub fn kit(&mut self, kit: &gm_core::build::Kit) {
        self.book.kit(kit);
    }

    /// A body acts an ability this frame: its beats are drawn by that row's recipe; `cast`
    /// is its cast's time in seconds, 0 for a blow. Told before `fighter`, every frame.
    pub fn acting(&mut self, key: u32, of: Of, cast: f32) {
        self.acts.insert(key, (of, cast));
    }

    /// Whether the frame is drawn from the own body's eye (FEEL.md 6): no body of one's own
    /// is drawn then, and a layer said `seen = "outside"` is not drawn for it. Told before
    /// the own body's `fighter`.
    pub fn first_person(&mut self, first: bool) {
        self.first = first;
    }

    /// Where the area the body `key` casts will land (`aim::lands`), or nowhere now: where
    /// the floor layers of its `cast` that stand on the aim are drawn (LOOK.md 13.15). Told
    /// before `fighter`, every frame of the cast; untold, they are drawn at its feet.
    pub fn aimed(&mut self, key: u32, at: Option<Vec3>) {
        self.aims.insert(key, at.map_or(Lands::Nowhere, Lands::At));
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
        let of = self.acted(owner);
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
        self.striker = Some(self.acted(striker));
    }

    /// The next word shown is of a blow of the ability `of`.
    pub fn hit_as(&mut self, of: Of) {
        self.striker = Some(of);
    }

    /// A moment of `beat` is made: by the recipe of `of`, else of the verb that makes it;
    /// nothing where neither draws the beat. Returns whether one was made.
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
    ) -> bool {
        let Some(look) = self.book.find(of, beat, maker) else {
            return false;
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
            // A strike is a frame old as it is made: its first frame shows the blade
            // leaving (FEEL.md 3.2: made is drawn).
            age: if beat == Beat::Strike { self.dt } else { 0.0 },
            lasts: self.book.lasts(look, &row),
            owner: owner.filter(|_| self.book.posed(look)),
            points: None,
        });
        true
    }

    /// A lasting beat of a body, this frame: its layers that stand on the body are drawn
    /// now, those on its pose once the frame has posed it (`posed`).
    #[allow(clippy::too_many_arguments)]
    fn lasting(
        &mut self,
        look: u16,
        key: u32,
        place: Place,
        row: Row,
        (t, own): (f32, f32),
        ctx: Ctx,
        mesh: &mut FxMesh,
    ) {
        let eye = self.eye.get();
        self.book
            .draw(look, &place, &row, t, own, &ctx, eye, Pass::Unposed, mesh);
        if self.book.posed(look) {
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

    /// The zone's word that the own parry turned the blow of the body `by` (FEEL.md 2):
    /// the guard's `parried`, on the own body, turned to the attacker where the frames
    /// have it.
    pub fn parried(&mut self, by: u32) {
        let Some(own) = self.seen.get(&crate::avatars::OWN).map(|s| s.place) else {
            return;
        };
        let toward = self
            .seen
            .get(&by)
            .map(|s| (s.place.feet - own.feet).truncate())
            .filter(|d| d.length_squared() > 1.0);
        let place = Place {
            yaw: toward.map_or(own.yaw, |d| d.y.atan2(d.x).to_degrees()),
            ..own
        };
        let ctx = Ctx {
            side: Side::Own,
            harmful: true,
            damage: None,
            first: self.first,
        };
        let (of, row) = (self.book.parry(), Row::default());
        let owner = Some(crate::avatars::OWN);
        self.moment(
            Beat::Parried,
            of,
            Maker::Verb(GUARD),
            place,
            row,
            ctx,
            owner,
        );
    }

    /// The bodies whose beats have layers standing on their pose this frame (LOOK.md
    /// 13.14): the frame poses each and says so (`posed`).
    pub fn posing(&self) -> Vec<u32> {
        let moments = self.moments.iter().flatten().filter_map(|m| m.owner);
        let mut keys: Vec<u32> = self.pending.iter().map(|p| p.key).chain(moments).collect();
        keys.sort_unstable();
        keys.dedup();
        keys
    }

    /// The points of a pose the layers stand on: which hand's prop each is of (the first
    /// two are the palms themselves) and where it is in the prop's space.
    pub fn points(&self) -> Vec<(bool, Vec3)> {
        self.book.points()
    }

    /// The body `key` is posed: the layers of its beats that stand on its pose are drawn,
    /// on `points` (as `points` lists them) or at rest where no pose was drawn (the own
    /// body in the first person, a body out of the models' reach). A moment keeps the
    /// points it was made on. `first`: the pose is the own body's in the first person,
    /// where the layers take the first person's form (a third of their size, no larger than
    /// 60 pixels of 1080 lines; FEEL.md 6).
    pub fn posed(
        &mut self,
        key: u32,
        points: Option<&[Vec3]>,
        first: bool,
        eye: Vec3,
        mesh: &mut FxMesh,
    ) {
        let book = &self.book;
        for p in self.pending.iter().filter(|p| p.key == key) {
            let pass = Pass::Posed(points, first);
            book.draw(
                p.look, &p.place, &p.row, p.t, p.own, &p.ctx, eye, pass, mesh,
            );
        }
        let moments = self.moments.iter_mut().flatten();
        for m in moments.filter(|m| m.owner == Some(key)) {
            let made = m.points.get_or_insert_with(|| points.map(<[Vec3]>::to_vec));
            let pass = Pass::Posed(made.as_deref(), first);
            book.draw(
                m.look, &m.place, &m.row, m.age, m.lasts, &m.ctx, eye, pass, mesh,
            );
        }
    }

    /// A spark where a blow landed: one a blow (FEEL.md 3.5), by the `hit` of what its
    /// striker last acted.
    fn spark(&mut self, at: Vec3) {
        let of = self.striker.take().unwrap_or_default();
        let place = Place {
            at,
            ..Place::default()
        };
        let ctx = Ctx {
            side: Side::Foe,
            harmful: true,
            damage: self.book.bolt(of).0,
            first: false,
        };
        // A blow of an ability that catches bodies in an area, told while an area of it
        // has just appeared, is of a body that area caught (FEEL.md 9).
        // (Of a row that names a recipe with that beat: a verb's recipe keeps its spark.)
        let appeared = |(by, age): &(Of, f32)| *by == of && *age <= CAUGHT_SECS;
        let maker = Maker::First(MELEE);
        let catches = self.book.named(of) && self.book.catches(of);
        let caught = catches
            && self.caught.iter().any(appeared)
            && self.book.find(of, Beat::Caught, maker).is_some();
        self.moment(
            if caught { Beat::Caught } else { Beat::Hit },
            of,
            maker,
            place,
            Row::default(),
            ctx,
            None,
        );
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
        self.spark(at);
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

    /// The zone's word of a blow on the own body, now due (FEEL.md 3.5): `amount` off its
    /// health. The spark at its chest, the body lit, the frame's edge red for a third of a
    /// second, the number lost over its head (LOOK.md 13.8). A blow all blocked shows
    /// nothing, as the health that did not fall showed nothing.
    pub fn taken(&mut self, chest: Vec3, head: Vec3, amount: u32) {
        if amount == 0 {
            return;
        }
        self.spark(chest);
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
    }

    /// The zone's word that another's hand landed on another body, `key`, now due
    /// (FEEL.md 3.5): `amount` off its health at `at`. The spark there, the body lit when
    /// it lost health, whether or not this client knows its health, and a small number
    /// (LOOK.md 13.13). A blow all blocked has its spark alone; the fight is somebody
    /// else's.
    pub fn seen_hit(&mut self, at: Vec3, key: u32, amount: u32) {
        self.spark(at);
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
        let lands = self.aims.get(&f.key).copied().unwrap_or_default();
        let seen = self.seen.entry(f.key).or_insert(Seen {
            anim: f.anim,
            since: 0.0,
            health: f.health,
            frame,
            acted: Of::Unknown,
            cast: 0.0,
            lands: Lands::Untold,
            place: Place::default(),
            whiffed: false,
        });
        // (What it acted in the frames before: what a cast that ends in this one was of,
        // whatever the body goes on to.)
        let acted = seen.acted;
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
        // The stance it was drawn in the frame before and has left, for how long it was in
        // it by now, and whether its guard had whiffed: what a cast or a guard that ends
        // is judged by.
        let left = (seen.frame + 1 == frame && seen.anim != f.anim).then_some((
            seen.anim,
            seen.since + dt,
            seen.whiffed,
        ));
        if entered {
            seen.anim = f.anim;
            seen.since = 0.0;
            seen.whiffed = false;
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
        let place = Place {
            body: true,
            feet: f.feet,
            chest: f.chest,
            yaw: f.yaw,
            lands,
            ..Place::default()
        };
        if f.anim == anim::CAST && cast > 0.0 {
            (seen.cast, seen.lands) = (cast, lands);
        }
        let (was_cast, was_lands) = (seen.cast, seen.lands);
        let whiff = f.anim == anim::PARRY && since >= WHIFF_SECS && !seen.whiffed;
        seen.whiffed |= whiff;
        seen.place = place;
        let ctx = Ctx {
            side: f.side,
            harmful: true,
            damage: self.book.bolt(of).0,
            first: self.first && f.key == crate::avatars::OWN,
        };
        // A cast that ended (FEEL.md 2): let go when it ran its time, cut when it ended
        // sooner. Its release is the body's part of the beat (a flash where the bolt
        // leaves, a blast from its feet); an area that lands makes its own part.
        if let Some((anim::CAST, ran, _)) = left
            && was_cast > 0.0
        {
            let slack = match f.key == crate::avatars::OWN {
                true => OWN_SLACK,
                false => BAND_SLACK,
            };
            let beat = match ran >= was_cast - slack {
                true => Beat::Release,
                false => Beat::Cut,
            };
            let (reach, arc_deg, radius) = self.book.area(acted).unwrap_or_default();
            let row = Row {
                cast: was_cast,
                reach,
                arc_deg,
                radius,
                ..Row::default()
            };
            let ctx = Ctx {
                damage: self.book.bolt(acted).0,
                ..ctx
            };
            let place = Place {
                lands: was_lands,
                ..place
            };
            let maker = Maker::First(PROJECTILE);
            self.moment(beat, acted, maker, place, row, ctx, Some(f.key));
            // The own area lands where it was aimed, as its cast is let go: its part of
            // the release at that place is made now, by the prediction, as the own bolt is
            // drawn from the hand at once; the zone's area of it comes a round trip and a
            // render delay later (a tenth of a second of nothing between the telegraph and
            // the strike, on the stage's pictures) and then makes none. Of a row that names
            // a recipe: a verb's is drawn when the zone's area comes, as before.
            if let (Beat::Release, Lands::At(at)) = (beat, was_lands)
                && f.key == crate::avatars::OWN
                && self.book.named(acted)
                && self.book.verb(acted) == Some(AREA)
            {
                let spot = Place {
                    at,
                    ..Place::default()
                };
                let row = Row {
                    radius,
                    ..Row::default()
                };
                let ctx = Ctx {
                    side: Side::Foe,
                    first: false,
                    ..ctx
                };
                if self.moment(
                    Beat::Release,
                    acted,
                    Maker::Verb(AREA),
                    spot,
                    row,
                    ctx,
                    None,
                ) {
                    self.burst.push((acted, 0.0));
                }
            }
        }
        // A guard (FEEL.md 2): the stance names no ability, so it is the pack's parry's.
        // Its `open` while it is up; its `whiff` once, when it is still up after a whiff's
        // time; another body's that came down sooner met a blow (the own body's is told
        // by the zone: `parried`).
        if f.anim == anim::PARRY {
            let of = self.book.parry();
            if let Some(look) = self.book.find(of, Beat::Open, Maker::Verb(GUARD)) {
                self.lasting(look, f.key, place, Row::default(), (since, 0.0), ctx, mesh);
            }
            if whiff {
                let row = Row::default();
                self.moment(
                    Beat::Whiff,
                    of,
                    Maker::Verb(GUARD),
                    place,
                    row,
                    ctx,
                    Some(f.key),
                );
            }
        }
        if let Some((anim::PARRY, _, false)) = left
            && f.key != crate::avatars::OWN
            && !matches!(f.anim, anim::DEAD | anim::STAGGER | anim::DOWN)
        {
            let (of, row) = (self.book.parry(), Row::default());
            self.moment(
                Beat::Parried,
                of,
                Maker::Verb(GUARD),
                place,
                row,
                ctx,
                Some(f.key),
            );
        }
        // A cast shows from its first tick, while it lasts (FEEL.md 1.1): the glow on the
        // body, and on the floor the area it will make, where it will land (its telegraph).
        if f.anim == anim::CAST && cast > 0.0 {
            let (reach, arc_deg, radius) = self.book.area(of).unwrap_or_default();
            let row = Row {
                cast,
                reach,
                arc_deg,
                radius,
                ..Row::default()
            };
            if let Some(look) = self.book.find(of, Beat::Cast, Maker::First(PROJECTILE)) {
                self.lasting(look, f.key, place, row, (since, cast), ctx, mesh);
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
                if let Some(look) = self.book.find(of, Beat::Windup, Maker::Verb(MELEE)) {
                    self.lasting(look, f.key, place, row, (since, swing.windup), ctx, mesh);
                }
            }
            _ if (f.anim == anim::SWING && entered) || unseen_swing => {
                self.moment(
                    Beat::Strike,
                    of,
                    Maker::Verb(MELEE),
                    place,
                    row,
                    ctx,
                    Some(f.key),
                );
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
        let seen = self.bolts.entry(id).or_insert(Flight {
            first: pos,
            frame,
            age: 0.0,
            pos,
            vel,
            radius,
            by: ink,
        });
        if seen.frame != frame {
            seen.age += dt;
        }
        (seen.frame, seen.pos, seen.vel) = (frame, pos, vel);
        (seen.radius, seen.by) = (radius, ink);
        let (flown, age) = ((pos - seen.first).length(), seen.age);
        self.bolt(pos, vel, radius, ink, (flown, age), eye, mesh);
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
            first: false,
        };
        self.book
            .draw(look, &place, &row, age, 0.0, &ctx, eye, Pass::Unposed, mesh);
    }

    /// The own body let a bolt go, as its prediction says: shown at once, from the hand.
    pub fn launch(&mut self, shot: Shot) {
        self.tracers.push(Tracer::new(shot));
    }

    /// The own bolts in the air fly on by this frame's time, among the bodies as drawn.
    /// Returns where the drawn flights that ended on the world or on a body this frame
    /// ended, each with the client tick that let its bolt go (`Shot::tick`): the own bolts'
    /// impacts, heard there and then by the ability of that shot (FEEL.md 3.4).
    ///
    /// A bolt that ended on something has its ability's `impact_body` or `impact` there
    /// (FEEL.md 2): an own bolt where its drawn flight ended, and one of the zone's that
    /// the last frame no longer had where it met a body or the world on its way within a
    /// moment more (one whose time was up, or that left this client's sight, met nothing).
    pub fn fly(
        &mut self,
        world: &dyn CollisionWorld,
        bodies: &[(u32, Capsule)],
    ) -> Vec<(Vec3, u32)> {
        let dt = self.dt;
        let mut landed = Vec::new();
        let mut ends = Vec::new();
        for t in &mut self.tracers {
            if let Some(at) = t.fly(dt, world, bodies) {
                landed.push((at, t.shot.tick));
                ends.push((at, t.shot.ink, t.shot.radius, t.on_body, t.normal));
            }
        }
        // (The own body stands where the frames have it: another's bolt may have met it.)
        let own = self.seen.get(&crate::avatars::OWN);
        let own = own.map(|s| Capsule::upright(s.place.feet, 14.0, 56.0));
        for b in std::mem::take(&mut self.gone) {
            let on = b.pos + b.vel * GONE_SECS;
            let trace = world.trace(Hull::Point, b.pos, on);
            let others = bodies.iter().map(|(_, cap)| cap);
            let body = others
                .chain(own.iter().filter(|_| b.by.side != Side::Own))
                .filter_map(|cap| sweep_sphere_capsule(b.pos, on, b.radius, cap))
                .fold(f32::INFINITY, f32::min);
            let stop = trace.fraction.min(body);
            if stop < 1.0 {
                let on_body = body < trace.fraction;
                ends.push((
                    b.pos.lerp(on, stop),
                    b.by,
                    b.radius,
                    on_body,
                    trace.plane_normal,
                ));
            }
        }
        for (at, by, radius, on_body, normal) in ends {
            self.landed(at, by, radius, on_body, normal, world);
        }
        landed
    }

    /// A bolt ended on something at `at`: its `impact_body` on a body, its `impact` on the
    /// world (a mark may lie on the surface, which faces `normal`), by its ability's
    /// recipe. A bolt that bursts in an area bursts there, on the ground under it, at the
    /// area's size, once: the zone's area of it makes no second burst, and an area of it
    /// that already appeared has made it.
    fn landed(
        &mut self,
        at: Vec3,
        by: By,
        radius: f32,
        on_body: bool,
        normal: Vec3,
        world: &dyn CollisionWorld,
    ) {
        let ctx = Ctx {
            side: by.side,
            harmful: true,
            damage: by.damage,
            first: false,
        };
        let maker = Maker::Verb(PROJECTILE);
        match self.book.area(by.of).filter(|_| self.book.bursts(by.of)) {
            Some((_, _, radius)) => {
                if self.caught.iter().any(|(of, _)| *of == by.of) {
                    return;
                }
                let down = world.trace(Hull::Point, at, at - Vec3::Z * 1024.0);
                let place = Place {
                    at: if down.start_solid { at } else { down.end },
                    ..Place::default()
                };
                let row = Row {
                    radius,
                    ..Row::default()
                };
                if self.moment(Beat::Impact, by.of, maker, place, row, ctx, None) {
                    self.burst.push((by.of, 0.0));
                }
            }
            None => {
                let beat = match on_body {
                    true => Beat::ImpactBody,
                    false => Beat::Impact,
                };
                let place = Place {
                    at,
                    normal: if on_body { Vec3::ZERO } else { normal },
                    ..Place::default()
                };
                let row = Row {
                    radius,
                    ..Row::default()
                };
                self.moment(beat, by.of, maker, place, row, ctx, None);
            }
        }
    }

    /// Whether an own bolt is in the air, or was a moment ago, or a bolt of the zone's is
    /// gone whose end is still to be asked of the world (`fly`).
    pub fn flying(&self) -> bool {
        !self.tracers.is_empty() || !self.gone.is_empty()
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
                self.tracers.push(another);
                self.tracers.len() - 1
            }
        };
        let t = &mut self.tracers[i];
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
                let met = stopped < t.shot.life - more * 0.5;
                // (What this picture's world did not stop was stopped by a body.)
                t.on_body |= met && !t.met;
                t.met |= met;
            }
        }
    }

    /// An area on the floor, of the ability `of`: what its `stands` draws while it is
    /// there (the area's own: a disc with a rim and a ring running outward), and the frame
    /// it is first seen the moment it landed (a spell's `release`; made by a bolt, that
    /// bolt's `impact`: a burst).
    #[allow(clippy::too_many_arguments)]
    pub fn area(
        &mut self,
        id: u32,
        pos: Vec3,
        radius: f32,
        harmful: bool,
        of: Of,
        mesh: &mut FxMesh,
    ) {
        let frame = self.frame;
        let fresh = self.areas.get(&id).is_none_or(|(_, last)| last + 1 < frame);
        let place = Place {
            at: pos,
            ..Place::default()
        };
        let row = Row {
            radius,
            ..Row::default()
        };
        let ctx = Ctx {
            side: Side::Foe,
            harmful,
            damage: self.book.bolt(of).0,
            first: false,
        };
        let age = if fresh {
            let beat = if self.book.verb(of) == Some(PROJECTILE) {
                Beat::Impact
            } else {
                Beat::Release
            };
            // (A bolt that burst where its drawn flight ended has made this burst.)
            match self.burst.iter().position(|(by, _)| *by == of) {
                Some(i) => drop(self.burst.remove(i)),
                None => drop(self.moment(beat, of, Maker::Verb(AREA), place, row, ctx, None)),
            }
            self.caught.push((of, 0.0));
            0.0
        } else {
            self.areas[&id].0 + self.dt
        };
        self.areas.insert(id, (age, frame));
        if let Some(look) = self.book.find(of, Beat::Stands, Maker::Verb(AREA)) {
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
        for t in self.tracers.iter().filter(|t| !t.over) {
            let shot = &t.shot;
            let vel = shot.vel + t.bend * t.bent - Vec3::Z * (shot.fall * t.age);
            let flown = (t.pos - shot.from).length();
            self.bolt(t.pos, vel, shot.radius, shot.ink, (flown, t.age), eye, mesh);
        }
        for m in self.moments.iter().flatten() {
            self.book.draw(
                m.look,
                &m.place,
                &m.row,
                m.age,
                m.lasts,
                &m.ctx,
                eye,
                Pass::Unposed,
                mesh,
            );
        }
    }

    /// The frame ends: what was not seen in it is forgotten.
    pub fn end(&mut self) {
        let frame = self.frame;
        self.seen.retain(|_, s| s.frame == frame);
        self.acts.clear();
        self.aims.clear();
        self.areas.retain(|_, (_, last)| *last == frame);
        // (A bolt of the zone's that this frame did not have is gone: `fly` asks what it met.)
        let gone = self.bolts.values().filter(|b| b.frame != frame);
        self.gone.extend(gone.copied());
        if self.gone.len() > GONE_MAX {
            let over = self.gone.len() - GONE_MAX;
            self.gone.drain(..over);
        }
        self.bolts.retain(|_, b| b.frame == frame);
    }

    /// How brightly a body that was just hit is lit: 1 down to 0.
    pub fn flash(&self, key: u32) -> f32 {
        self.flashes.get(&key).copied().unwrap_or(0.0).max(0.0)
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
    /// body has (the rings at its feet, its shadow), a wind-up's wedge, a blow's slash, a bolt
    /// in flight, an area and its burst, a hit's spark and light (its number is the HUD's,
    /// which no bench draws), and a cast with the telegraph of the area it will make (drawn
    /// by a recipe the flag names: the verbs' recipes draw no cast).
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Kind {
        Rings,
        Shadow,
        Wedge,
        Slash,
        Bolt,
        Area,
        Hit,
        Cast,
    }

    impl Kind {
        pub const EVERY: [Kind; 8] = [
            Kind::Rings,
            Kind::Shadow,
            Kind::Wedge,
            Kind::Slash,
            Kind::Bolt,
            Kind::Area,
            Kind::Hit,
            Kind::Cast,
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
                Kind::Cast => "cast",
            }
        }
    }

    /// The kinds the crowd draws: any of them, one by one, so that each is priced by difference.
    /// A kind may begin at a frame of the bench (`area@120`), so that the first frame it is
    /// drawn in comes after everything else is warm and is timed against the frames after it;
    /// without one it is under way from before the first frame.
    ///
    /// A kind may name the recipe it is drawn by (`slash=KEY`, `bolt=KEY`, `area=KEY`,
    /// `hit=KEY`, `cast=KEY`: a key of the bundle's `fx.toml`; `wedge` and `slash` are one blow's, and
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
    /// The crowd's cast: its 0.2 s, how far before the member its area will land, and the
    /// area it will make, as a telegraph draws one (the largest of the first kit: a cone of
    /// 220 units and 60 degrees, a disc of 128).
    const CAST_SECS: f32 = 0.2;
    const CAST_AHEAD: f32 = 160.0;
    const CAST_AREA: (f32, f32, f32) = (220.0, 60.0, 128.0);

    /// A member of the offline crowd as its fight needs it: its key (its index in the crowd),
    /// where its feet are, which way it faces, and its elements.
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct Member {
        pub key: u32,
        pub feet: Vec3,
        pub yaw: f32,
        pub aspects: u8,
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
        /// Whose the crowd's blow, bolt, area, hit and cast are: the recipes the flag names,
        /// else nobody's known (their verbs' recipes).
        acts: [Of; 5],
        effects: Effects,
        mesh: FxMesh,
        /// The frame `mesh` is of.
        at: Option<u64>,
    }

    impl CrowdFight {
        pub fn new(kinds: Kinds, mut book: Book) -> CrowdFight {
            // (A recipe by its key is of no row: the crowd's cast has an area of its own.)
            book.bench_area(CAST_AREA);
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
                acts: [
                    blow,
                    of(Kind::Bolt),
                    of(Kind::Area),
                    of(Kind::Hit),
                    of(Kind::Cast),
                ],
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
            let [blow, bolt, area, hit, cast] = self.acts;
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
                if has(Kind::Wedge) || has(Kind::Slash) || has(Kind::Cast) {
                    // What the body is told it does: the wind-up only where its wedge is
                    // drawn, the swing only where its slash is, the cast where its cast is.
                    let casting = has(Kind::Cast) && CASTING.contains(&q);
                    let anim = match q {
                        q if WINDING.contains(&q) && has(Kind::Wedge) => anim::WINDUP,
                        q if STRIKING.contains(&q) && has(Kind::Slash) => anim::SWING,
                        q if RECOVERING.contains(&q) && has(Kind::Slash) => anim::RECOVER,
                        _ if casting => anim::CAST,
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
                    if casting {
                        // Its area will land before it: the telegraph lies there.
                        fx.acting(m.key, cast, CAST_SECS);
                        fx.aimed(m.key, Some(m.feet + forward * CAST_AHEAD));
                    } else {
                        fx.acting(m.key, blow, 0.0);
                    }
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
                    fx.area(id, m.feet, AREA_RADIUS, !friend, area, mesh);
                }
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
        /// together draw what each drew, frame by frame; none draws nothing but the cast
        /// (its verb's recipe draws none: a kit's does, when the flag names it), and the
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
                let nothing = matches!(kind, Kind::Shadow | Kind::Cast);
                assert!(nothing != alone.iter().any(|t| *t > 0), "{kind:?}");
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

        /// LOOK.md 13.15: the crowd acts a kit's cast when the flag names its recipe, so
        /// that the gate's fight prices a telegraph: the area it will make (the crowd's own,
        /// a disc of 128 units and a cone of 220) where it will land, before the member.
        /// Without a name the cast is its verb's, which draws nothing, as before.
        #[test]
        fn the_fight_acts_a_cast_and_its_telegraph() {
            let members = crowd(1);
            let ahead = members[0].feet - Vec3::X * CAST_AHEAD;
            let far = |v: &[FxVertex], from: Vec3| {
                let d = v
                    .iter()
                    .map(|v| (Vec3::from(v.pos) - from).truncate().length());
                d.fold(0.0, f32::max)
            };
            let mut seal = fight_of(Kinds::parse("cast=seal_of_silence").unwrap());
            let mut cone = fight_of(Kinds::parse("cast=flame_burst").unwrap());
            let mut plain = fight_of(Kinds::parse("cast").unwrap());
            for n in 0..ROUND {
                let casting = CASTING.contains(&n);
                let disc = drawn(&mut seal, n, &members);
                assert_eq!(!disc.is_empty(), casting, "frame {n}");
                if casting {
                    assert!((far(&disc, ahead) - CAST_AREA.2).abs() < 0.01, "at the aim");
                }
                let wedge = drawn(&mut cone, n, &members);
                if casting {
                    assert!((far(&wedge, members[0].feet) - CAST_AREA.0).abs() < 0.01);
                } else if !(CASTING.start..=CASTING.end + 30).contains(&n) {
                    assert!(wedge.is_empty(), "frame {n}: its blast is over");
                }
                assert!(
                    drawn(&mut plain, n, &members).is_empty(),
                    "the verb's: nothing"
                );
            }
            // Its release on the body: the blast, in the frames after the cast.
            let after = drawn(&mut cone, CASTING.end + 3, &members);
            assert!(after.iter().any(|v| v.pos[2] > 8.0), "flames stand");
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

    #[test]
    fn a_windup_is_drawn_where_the_swing_will_land_and_nowhere_else() {
        let mut fx = Effects::shipped();
        assert!(frame(&mut fx, &body(anim::IDLE, None), 0.016).is_empty());
        let drawn = frame(&mut fx, &body(anim::WINDUP, None), 0.016);
        assert!(!drawn.is_empty());
        let feet = body(anim::WINDUP, None).feet;
        for v in &drawn {
            let p = Vec3::from(v.pos) - feet;
            // The body faces +Y: the wedge is 45 degrees either side of it, out to the
            // reach, on the floor.
            assert!(p.truncate().length() <= SWORD.reach + 0.01);
            assert!(p.y >= -0.9 && p.x.abs() <= p.y + 2.0, "{p:?}");
            assert!(p.z < 2.0);
        }
    }

    #[test]
    fn a_swing_leaves_one_slash_that_sweeps_and_fades() {
        let mut fx = Effects::shipped();
        frame(&mut fx, &body(anim::WINDUP, None), 0.016);
        let first = frame(&mut fx, &body(anim::SWING, None), 0.016);
        assert_eq!(fx.moments[0].len(), 1);
        // Still swinging the frame after: no second slash.
        frame(&mut fx, &body(anim::SWING, None), 0.016);
        assert_eq!(fx.moments[0].len(), 1);
        // At chest height something is drawn, and more of it once the blade has passed.
        let at_chest = |verts: &[FxVertex]| verts.iter().filter(|v| v.pos[2] > 20.0).count();
        let later = frame(&mut fx, &body(anim::RECOVER, None), 0.08);
        assert!(at_chest(&later) > at_chest(&first));
        // It is gone within half a second, though the body stands there still.
        for _ in 0..30 {
            frame(&mut fx, &body(anim::IDLE, None), 0.016);
        }
        assert!(fx.moments[0].is_empty());
        assert!(frame(&mut fx, &body(anim::IDLE, None), 0.016).is_empty());
        // A second swing is a second slash.
        frame(&mut fx, &body(anim::SWING, None), 0.016);
        assert_eq!(fx.moments[0].len(), 1);
    }

    /// FEEL.md 3.2 (the first review's F5): the slash is made on the first frame whose tick
    /// has reached the strike, the frame its sound starts in, and that frame draws its
    /// blade. A slash is swept by its age, so one made at age 0 drew only the floor's wedge
    /// in its first frame and the blade a frame on: it is a frame old as it is made.
    #[test]
    fn a_slash_is_drawn_in_the_frame_it_is_made_in() {
        let at_chest = |verts: &[FxVertex]| verts.iter().filter(|v| v.pos[2] > 20.0).count();
        for (dt, blade) in [(1.0 / 30.0, 72), (1.0 / 60.0, 36), (1.0 / 144.0, 18)] {
            let mut fx = Effects::shipped();
            frame(&mut fx, &body(anim::WINDUP, None), dt);
            let made = fx.slashed;
            let first = frame(&mut fx, &body(anim::SWING, None), dt);
            assert_eq!(fx.slashed, made + 1, "made in the swing's first frame");
            assert_eq!(at_chest(&first), blade, "the blade, at {:.0} fps", 1.0 / dt);
            let second = frame(&mut fx, &body(anim::SWING, None), dt);
            assert!(
                at_chest(&second) > at_chest(&first),
                "and more of it a frame on"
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
    fn an_area_bursts_once_and_lies_on_the_floor() {
        let mut fx = Effects::shipped();
        let mut mesh = FxMesh::default();
        for _ in 0..3 {
            fx.begin(0.016);
            fx.area(
                3,
                Vec3::new(0.0, 0.0, 10.0),
                64.0,
                true,
                Of::Unknown,
                &mut mesh,
            );
            fx.end();
        }
        assert_eq!(fx.moments[2].len(), 1);
        for v in &mesh.verts {
            let p = Vec3::from(v.pos);
            assert!(p.truncate().length() <= 64.01 && (10.0..12.0).contains(&p.z));
        }
        // Not seen for a frame, then again: another area as far as anyone can tell.
        fx.begin(0.016);
        fx.end();
        fx.begin(0.016);
        fx.area(3, Vec3::ZERO, 64.0, true, Of::Unknown, &mut mesh);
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
                    Vec3::new(80.0, 160.0, 0.0),
                    128.0,
                    true,
                    Of::Unknown,
                    &mut mesh,
                );
            }
            if (45..60).contains(&n) {
                fx.area(
                    61,
                    Vec3::new(-90.0, 40.0, 0.0),
                    64.0,
                    false,
                    Of::Unknown,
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
    /// the online frame draws changes these numbers and says so in LOOK.md 13. (A slash is
    /// a frame old as it is made, FEEL.md 3.2: it was 229,620 vertices. These are the
    /// numbers the old code gave with that change, as the sound's package measured them.)
    #[test]
    fn the_online_frame_draws_what_it_drew() {
        assert_eq!(online_fight(), (229_182, 12_316_256_625_481_565_802));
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
