//! What is put away (LOOK.md 6.7): where a thing lies on a body that does not hold it, and
//! how it comes there from the hand.
//!
//! **A thing has a station** ([`Lay`], its row of `grips.toml`): slung over the shoulder with
//! its grip up ([`Station::Down`]), slung with its business end up ([`Station::Up`]), or flat
//! on the back ([`Station::Flat`], a shield). The row says nothing of a body.
//!
//! **A body has a back** ([`Back`]): the rear of its trunk, its shoulders and its head,
//! measured once from its own mesh and posed with it. [`stations`] lays a thing against that
//! back as a plank is laid against a wall: out until nothing of the back is in it, tipped to
//! lie along it, what is put away second over the first. A thing whose lower end would stand
//! in the ground is leaned further over and drawn up along itself until it is clear.
//! So one rule holds for a body that stands, runs, sits down and sits; a new weapon needs its
//! row, a new body nothing.
//!
//! **The way there** ([`Way`]): from the hand up past the shoulder and down behind it, the
//! hand going with it ([`crate::grip::hold_at`]) until it lies.

use glam::{Mat3, Mat4, Quat, Vec3};

use crate::format::Model;
use crate::mannequin::MeshData;
use crate::rest::Ground;
use crate::rig::{BONES, body_bone, bone};

/// How a thing lies when it is put away.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Station {
    /// Across the back, its grip over the shoulder of the hand that takes it, its business
    /// end down towards the other hip: a sword.
    #[default]
    Down,
    /// Across the back, its business end up over that shoulder, its middle on the middle of
    /// the back: a staff, a spear.
    Up,
    /// Flat on the middle of the back, its top up and its face out: a shield.
    Flat,
}

impl Station {
    pub const ALL: [Station; 3] = [Station::Down, Station::Up, Station::Flat];
}

/// A prop's row for the back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lay {
    pub station: Station,
    /// From the upright, degrees, on a body that stands.
    pub lean: f32,
    /// About its own haft, degrees: 0, its flat on the back.
    pub roll: f32,
}

impl Default for Lay {
    fn default() -> Lay {
        Lay::SLUNG
    }
}

impl Lay {
    pub const SLUNG: Lay = Lay {
        station: Station::Down,
        lean: 32.0,
        roll: 0.0,
    };
}

/// The side of a square of a body's back, and the length of a slice of a prop, units.
const SQUARE: f32 = 2.0;
const CELL: f32 = 1.5;
/// What is put away stands this far off the back (cloth lies over it, and a spine bends
/// between its joints), and this far off the ground.
const OFF: f32 = 1.4;
const CLEAR: f32 = 0.5;
/// Beside a thing the back may stand out past its face by so much a unit: the back's edge
/// comes under it slowly and not at once.
const BESIDE: f32 = 2.5;
/// Along the haft nothing further off than this is looked at.
const NEAR: f32 = 4.0;
/// The furthest a thing is tipped to lie along the back, as a slope; and what a slope costs
/// beside standing off (units for a slope of one).
const TIP_MOST: f32 = 0.35;
const TIP_COSTS: f32 = 14.0;

/// A point of a back's skin with its bones and their weights.
#[derive(Clone, Copy, Debug)]
struct Spot {
    at: Vec3,
    joints: [u8; 4],
    weights: [f32; 4],
}

/// The rear of a body: its rearmost skin in every square of it.
#[derive(Clone, Debug, Default)]
pub struct Back {
    spots: Vec<Spot>,
}

type Corner = (Vec3, [u8; 4], [f32; 4]);

/// Points of a triangle's face no further than `apart` from each other, as shares of its
/// corners.
fn over_face(a: Vec3, b: Vec3, c: Vec3, apart: f32, mut each: impl FnMut(Vec3, [f32; 3])) {
    let longest = (b - a).length().max((c - a).length()).max((c - b).length());
    let n = (longest / apart).ceil().max(1.0) as usize;
    for i in 0..=n {
        for j in 0..=n - i {
            let (u, v) = (i as f32 / n as f32, j as f32 / n as f32);
            each(a + (b - a) * u + (c - a) * v, [1.0 - u - v, u, v]);
        }
    }
}

impl Back {
    /// The back of a mesh whose joints rest at `pivots`: `corner` gives a vertex by its index.
    pub fn of_mesh(
        pivots: &[Vec3; BONES],
        indices: impl Iterator<Item = usize>,
        corner: impl Fn(usize) -> Corner,
    ) -> Back {
        let broad = pivots[bone::UPPER_ARM_L].y.abs();
        let mut cells = std::collections::BTreeMap::<(i32, i32), Spot>::new();
        let mut three = Vec::with_capacity(3);
        for i in indices {
            three.push(corner(i));
            let [a, b, c] = three[..] else { continue };
            three.clear();
            over_face(a.0, b.0, c.0, CELL * 0.7, |at, share| {
                // (A point goes with the corner it is nearest.)
                let near = (0..3).max_by(|x, y| share[*x].total_cmp(&share[*y]));
                let (_, joints, weights) = [a, b, c][near.unwrap_or(0)];
                let main = (0..4).max_by(|x, y| weights[*x].total_cmp(&weights[*y]));
                let main = body_bone(joints[main.unwrap_or(0)] as usize);
                let trunk = matches!(
                    main,
                    bone::HIPS | bone::SPINE | bone::CHEST | bone::NECK | bone::HEAD
                );
                // (A shoulder's plate is of the arm or of the collar, and lies on the back.)
                let shoulder = matches!(
                    main,
                    bone::CLAVICLE_L | bone::CLAVICLE_R | bone::UPPER_ARM_L | bone::UPPER_ARM_R
                ) && at.y.abs() <= broad;
                // (The seat is skinned to the thighs down from the hips.)
                let seat = matches!(main, bone::THIGH_L | bone::THIGH_R)
                    && at.z >= pivots[bone::THIGH_L].z.min(pivots[bone::THIGH_R].z);
                if !trunk && !shoulder && !seat {
                    return;
                }
                let cell = (
                    (at.y / SQUARE).floor() as i32,
                    (at.z / SQUARE).floor() as i32,
                );
                let spot = Spot {
                    at,
                    joints,
                    weights,
                };
                let rear = cells.entry(cell).or_insert(spot);
                if at.x < rear.at.x {
                    *rear = spot;
                }
            });
        }
        Back {
            spots: cells.into_values().collect(),
        }
    }

    pub fn of_model(model: &Model) -> Back {
        let pivots = model.pivots.map(Vec3::from);
        let corner = |i: usize| {
            let v = &model.vertices[i];
            let weights = v.weights.map(|w| f32::from(w) / 255.0);
            (model.position(i), v.joints, weights)
        };
        Back::of_mesh(&pivots, model.indices.iter().map(|i| *i as usize), corner)
    }

    pub fn of_generated(mesh: &MeshData) -> Back {
        let corner = |i: usize| (mesh.positions[i], mesh.joints[i], mesh.weights[i]);
        Back::of_mesh(
            &mesh.pivots,
            mesh.indices.iter().map(|i| *i as usize),
            corner,
        )
    }

    fn posed(&self, skin: &[Mat4; BONES]) -> impl Iterator<Item = Vec3> {
        self.spots.iter().map(|s| {
            (0..4)
                .filter(|k| s.weights[*k] > 0.0)
                .map(|k| skin[s.joints[k] as usize].transform_point3(s.at) * s.weights[k])
                .sum()
        })
    }
}

/// A prop as a row of slices along its haft (X), each the box of what is in it.
#[derive(Clone, Debug, Default)]
pub struct Outline {
    slices: Vec<(Vec3, Vec3)>,
}

impl Outline {
    /// The outline of a prop; nothing of what is too large for a body to carry.
    pub fn of_model(model: &Model) -> Outline {
        const MOST: f32 = 128.0;
        if (0..model.vertices.len()).any(|i| model.position(i).length() > MOST) {
            return Outline::default();
        }
        let mut slices = std::collections::BTreeMap::<i32, (Vec3, Vec3)>::new();
        for t in model.indices.chunks_exact(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| model.position(i as usize));
            over_face(a, b, c, CELL * 0.7, |at, _| {
                let k = (at.x / CELL).floor() as i32;
                let s = slices.entry(k).or_insert((at, at));
                *s = (s.0.min(at), s.1.max(at));
            });
        }
        Outline {
            slices: slices.into_values().collect(),
        }
    }

    /// The same turned about its haft.
    fn rolled(&self, degrees: f32) -> Outline {
        if degrees == 0.0 {
            return self.clone();
        }
        let q = Quat::from_rotation_x(degrees.to_radians());
        let slice = |&(lo, hi): &(Vec3, Vec3)| {
            let corners = [
                Vec3::new(lo.x, lo.y, lo.z),
                Vec3::new(lo.x, lo.y, hi.z),
                Vec3::new(hi.x, hi.y, lo.z),
                Vec3::new(hi.x, hi.y, hi.z),
            ];
            let turned = corners.map(|c| q * c);
            let least = turned.iter().fold(Vec3::MAX, |a, b| a.min(*b));
            (least, turned.iter().fold(Vec3::MIN, |a, b| a.max(*b)))
        };
        Outline {
            slices: self.slices.iter().map(slice).collect(),
        }
    }

    fn reach(&self) -> (Vec3, Vec3) {
        if self.slices.is_empty() {
            return (Vec3::ZERO, Vec3::ZERO);
        }
        (self.slices.iter()).fold((Vec3::MAX, Vec3::MIN), |a, s| (a.0.min(s.0), a.1.max(s.1)))
    }

    /// How far a point is under the thing's inner face in its slice `s`, beside it less.
    fn under(s: &(Vec3, Vec3), p: Vec3) -> f32 {
        let off = |x: f32, lo: f32, hi: f32| (lo - x).max(x - hi).max(0.0);
        let beside = off(p.x, s.0.x, s.1.x).hypot(off(p.y, s.0.y, s.1.y));
        p.z - s.0.z - BESIDE * beside
    }
}

/// A thing to be put away.
#[derive(Clone, Copy)]
pub struct Thing<'a> {
    pub lay: Lay,
    pub outline: &'a Outline,
    /// The hand it goes from is the left: it is slung over the left shoulder.
    pub left: bool,
}

/// The body it is put on, as it is posed.
#[derive(Clone, Copy)]
pub struct Bearer<'a> {
    pub pivots: &'a [Vec3; BONES],
    pub skin: &'a [Mat4; BONES],
    /// Its back, and those of what it wears over it.
    pub backs: &'a [&'a Back],
    pub ground: &'a Ground,
    /// How far down it is: 0 standing, 1 at rest on the ground.
    pub down: f32,
}

/// Where a thing's axes are on a back, in the back bone's space: its haft along the slope,
/// its flat out of the back.
fn axes(station: Station, lean: f32, left: bool) -> Quat {
    let side = if left { 1.0 } else { -1.0 };
    let (sin, cos) = lean.to_radians().sin_cos();
    let along = match station {
        Station::Down => Vec3::new(0.0, -side * sin, -cos),
        Station::Up | Station::Flat => Vec3::new(0.0, side * sin, cos),
    };
    let out = Vec3::NEG_X;
    Quat::from_mat3(&Mat3::from_cols(along, out.cross(along), out)).normalize()
}

/// One thing being laid.
struct Laying<'a> {
    on: &'a Bearer<'a>,
    /// The back bone's space in the body's.
    bone: Mat4,
    lay: Lay,
    left: bool,
    outline: Outline,
    reach: (Vec3, Vec3),
    /// What it lies on, in the back bone's space.
    under: &'a [Vec3],
}

impl Laying<'_> {
    /// The thing's place at the share `t` of its way over: 0, as on a body that stands; to 1 it
    /// is leaned to `LEANED`, to 2 drawn up along itself and leaned a little more, to 3 laid
    /// across. (Flat things are drawn up.)
    fn place(&self, t: f32) -> Mat4 {
        const LEANED: [f32; 3] = [50.0, 62.0, 86.0];
        let part = |k: f32| (t - k).clamp(0.0, 1.0);
        let p = self.on.pivots;
        let (lo, hi) = self.reach;
        let side = if self.left { 1.0 } else { -1.0 };
        let shoulder = p[bone::UPPER_ARM_L] - p[bone::PROP_BACK];
        if self.lay.station == Station::Flat {
            // Out of the way of the arm that is leaned on: over to the other side.
            let broad = (hi.y - lo.y) * 0.5 - (shoulder.y.abs() - 1.5);
            // (A sitting body's stands on the ground behind it, or near it.)
            let up = (hi.x - lo.x) * 0.3 * (t - self.on.down);
            let at = Vec3::new(0.0, broad.max(0.0) * self.on.down, up);
            let turned = axes(Station::Flat, self.lay.lean, self.left);
            let middle = Vec3::new(-(lo.x + hi.x) * 0.5, -(lo.y + hi.y) * 0.5, 0.0);
            return Mat4::from_rotation_translation(turned, at) * Mat4::from_translation(middle);
        }
        let lean = self.lay.lean;
        let lean = lean
            + (LEANED[0].max(lean) - lean) * part(0.0)
            + (LEANED[1] - LEANED[0]) * part(1.0)
            + (LEANED[2] - LEANED[1]) * part(2.0);
        let turned = axes(self.lay.station, lean, self.left);
        let up = 0.3 * (hi.x - lo.x) * part(1.0);
        let (at, along) = match self.lay.station {
            // (Its grip a hand over the shoulder and a little within it.)
            Station::Down => (
                Vec3::new(0.0, side * 0.75 * shoulder.y.abs(), 2.1 * shoulder.z),
                -up,
            ),
            _ => (Vec3::ZERO, up - (lo.x + hi.x) * 0.5),
        };
        Mat4::from_rotation_translation(turned, at)
            * Mat4::from_translation(Vec3::new(along, 0.0, 0.0))
    }

    /// How far out of what it lies on a thing placed `at` has to be, and the slope it is tipped
    /// to about its middle to lie along it.
    fn rests(&self, at: &Mat4) -> (f32, f32) {
        let to = at.inverse();
        // How far out each slice has to be.
        let mut needs = vec![f32::MIN; self.outline.slices.len()];
        for p in self.under {
            let p = to.transform_point3(*p);
            // (Only the slices it is near: what is further off along the haft asks nothing.)
            let slices = &self.outline.slices;
            let from = slices.partition_point(|s| s.1.x < p.x - NEAR);
            let near = needs[from..].iter_mut().zip(&slices[from..]);
            for (need, s) in near.take_while(|(_, s)| s.0.x <= p.x + NEAR) {
                *need = need.max(Outline::under(s, p));
            }
        }
        let middle = self.middle();
        let far = |tip: f32| {
            (needs.iter().zip(&self.outline.slices))
                .map(|(need, s)| need - tip * ((s.0.x + s.1.x) * 0.5 - middle))
                .fold(0.0, f32::max)
        };
        // (Convex in the slope: its least is closed in on by thirds.)
        let costs = |tip: f32| far(tip) + TIP_COSTS * tip * tip;
        let (mut a, mut b) = (-TIP_MOST, TIP_MOST);
        for _ in 0..14 {
            let third = (b - a) / 3.0;
            if costs(a + third) < costs(b - third) {
                b -= third;
            } else {
                a += third;
            }
        }
        let tip = (a + b) * 0.5;
        (far(tip) + OFF, tip)
    }

    fn middle(&self) -> f32 {
        (self.reach.0.x + self.reach.1.x) * 0.5
    }

    /// `at`, moved out and tipped so.
    fn moved(&self, at: &Mat4, (out, tip): (f32, f32)) -> Mat4 {
        let middle = self.middle();
        *at * Mat4::from_translation(Vec3::new(middle, 0.0, out))
            * Mat4::from_rotation_y(-tip.atan())
            * Mat4::from_translation(Vec3::new(-middle, 0.0, 0.0))
    }

    /// How far the lowest of it is over the ground.
    fn over(&self, at: &Mat4) -> f32 {
        let ground = self.on.ground;
        let to = self.bone * *at;
        let up = to.transpose().transform_vector3(ground.normal);
        let from = (to.w_axis.truncate() - Vec3::Z * ground.over[0]).dot(ground.normal);
        let lowest = |s: &(Vec3, Vec3)| {
            let least = |a: f32, lo: f32, hi: f32| (a * lo).min(a * hi);
            least(up.x, s.0.x, s.1.x) + least(up.y, s.0.y, s.1.y) + least(up.z, s.0.z, s.1.z)
        };
        let least = self.outline.slices.iter().map(lowest);
        from + least.fold(f32::MAX, f32::min)
    }

    /// Its place, in the back bone's space.
    fn laid(&self) -> Mat4 {
        let mut place = self.place(0.0);
        let mut rests = self.rests(&place);
        if self.over(&self.moved(&place, rests)) < CLEAR {
            // The first share of its way over that clears the ground, found for the tip it has
            // here, then for the one it has there.
            for _ in 0..2 {
                place = self.place(self.clear(rests));
                rests = self.rests(&place);
            }
        }
        let at = self.moved(&place, rests);
        // (What is left of it, straight up.)
        let short = (CLEAR * 0.5 - self.over(&at)).max(0.0);
        let up = self.bone.inverse().transform_vector3(Vec3::Z * short);
        Mat4::from_translation(up) * at
    }

    /// The least share of its way over at which it is clear of the ground.
    fn clear(&self, rests: (f32, f32)) -> f32 {
        const STEP: f32 = 0.125;
        let over = |t: f32| self.over(&self.moved(&self.place(t), rests));
        let (mut t, mut before) = (0.0, over(0.0));
        while before < CLEAR && t < 3.0 {
            let now = over(t + STEP);
            if now >= CLEAR {
                return t + STEP * (CLEAR - before) / (now - before).max(1e-3);
            }
            (t, before) = (t + STEP, now);
        }
        t
    }
}

/// What was put away, as points to lie the next on: its outer corners.
fn outer(outline: &Outline, at: &Mat4) -> Vec<Vec3> {
    let mut points = Vec::new();
    for (lo, hi) in &outline.slices {
        let x = (lo.x + hi.x) * 0.5;
        let n = ((hi.y - lo.y) / CELL).ceil().max(1.0) as usize;
        for k in 0..=n {
            let y = lo.y + (hi.y - lo.y) * k as f32 / n as f32;
            points.push(at.transform_point3(Vec3::new(x, y, hi.z)));
        }
    }
    points
}

/// Where the things of a body lie when they are put away, in the body's space, the first
/// against its back and the second over it.
pub fn stations(on: &Bearer, things: [Option<Thing>; 2]) -> [Mat4; 2] {
    let bone = on.skin[bone::PROP_BACK] * Mat4::from_translation(on.pivots[bone::PROP_BACK]);
    let to = bone.inverse();
    let mut under: Vec<Vec3> = Vec::new();
    if things.iter().any(Option::is_some) {
        let skin = on.backs.iter().flat_map(|b| b.posed(on.skin));
        under.extend(skin.map(|p| to.transform_point3(p)));
    }
    let mut out = [bone; 2];
    for (thing, at) in things.into_iter().zip(&mut out) {
        let Some(thing) = thing else { continue };
        let outline = thing.outline.rolled(thing.lay.roll);
        let laid = Laying {
            on,
            bone,
            lay: thing.lay,
            left: thing.left,
            reach: outline.reach(),
            outline,
            under: &under,
        };
        let place = laid.laid();
        let points = outer(&laid.outline, &place);
        *at = bone * place * Mat4::from_rotation_x(thing.lay.roll.to_radians());
        under.extend(points);
    }
    out
}

/// The way of a thing from the hand to its station.
#[derive(Clone, Copy, Debug)]
pub struct Way {
    /// Where the hand has it, and where it lies.
    pub from: Mat4,
    pub to: Mat4,
    pub station: Station,
    pub left: bool,
    /// The shoulder it goes over, and the arm's length.
    pub shoulder: Vec3,
    pub arm: f32,
    /// How far the body stands out past that shoulder's joint: its plates.
    pub plates: f32,
}

/// From the turn `a` to the turn `b`, `t` of the way: the haft by the shorter arc, and the
/// thing about its haft beside it.
fn swung(a: Quat, b: Quat, t: f32) -> Quat {
    let arc = Quat::from_rotation_arc(a * Vec3::X, b * Vec3::X);
    let rest = (arc * a).inverse() * b;
    let about = 2.0 * rest.x.atan2(rest.w);
    let about =
        (about + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
    (Quat::IDENTITY.slerp(arc, t) * a * Quat::from_rotation_x(about * t)).normalize()
}

impl Way {
    /// `t` of the way: 0 in the hand, 1 where it lies. What is slung goes up past the
    /// shoulder, its business end up and back, and down behind it; a shield goes round the
    /// arm it hangs on.
    pub fn at(&self, t: f32) -> Mat4 {
        let out = if self.left { 1.0 } else { -1.0 };
        let turn = |m: &Mat4| Quat::from_mat3(&Mat3::from_mat4(*m)).normalize();
        let (a, c) = (turn(&self.from), turn(&self.to));
        let (from, to) = (self.from.w_axis.truncate(), self.to.w_axis.truncate());
        let flat = self.station == Station::Flat;
        // By two places on its way: out before the shoulder (a long blade held across the body
        // comes round before it, not through it), and out beside it or behind it.
        let plates = self.plates / self.arm;
        let (before, behind) = match self.station {
            Station::Flat => (Vec3::new(0.0, 1.2, -0.4), Vec3::new(-0.7, 1.2, -0.1)),
            Station::Up => (
                Vec3::new(0.6, 1.2, 0.0),
                Vec3::new(-1.8 - 1.5 * plates, 1.5, 0.1),
            ),
            Station::Down => (Vec3::new(0.6, 1.2, 0.2), Vec3::new(0.1, 1.5, 0.6)),
        };
        let by = [before, behind].map(|at| {
            let at = Vec3::new(at.x, (at.y + plates) * out, at.z);
            self.shoulder + at * self.arm
        });
        let b = if flat {
            swung(a, c, 0.5)
        } else {
            // Its flat beside the head: thin where the head is.
            let back = if self.station == Station::Up {
                0.0
            } else {
                -0.5
            };
            let up = Vec3::new(back, 0.25 * out, 0.85).normalize();
            let flat = Vec3::Y * (a * Vec3::Z).y.signum();
            let flat = (flat - up * flat.dot(up)).normalize();
            Quat::from_mat3(&Mat3::from_cols(up, flat.cross(up), flat)).normalize()
        };
        let bend = |a: Vec3, b: Vec3, c: Vec3| a.lerp(b, t).lerp(b.lerp(c, t), t);
        let place = bend(from, by[0], by[1]).lerp(bend(by[0], by[1], to), t);
        let bend = |a: Quat, b: Quat, c: Quat| swung(swung(a, b, t), swung(b, c, t), t);
        let turned = swung(bend(a, b, b), bend(b, b, c), t);
        Mat4::from_rotation_translation(turned, place)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mannequin::{self, Shape};
    use crate::pose::{Pose, skin_matrices};
    use crate::rest::Fit;
    use crate::rig::FRAMES;

    /// A bar along the haft, `long` before the grip and `behind` it, so broad and so thick.
    fn bar(behind: f32, long: f32, broad: f32, thick: f32) -> Outline {
        let slices = (0..((behind + long) / CELL).ceil() as i32).map(|k| {
            let x = -behind + k as f32 * CELL;
            (
                Vec3::new(x, -broad, -thick),
                Vec3::new((x + CELL).min(long), broad, thick),
            )
        });
        Outline {
            slices: slices.collect(),
        }
    }

    fn things() -> Vec<(&'static str, Lay, Outline)> {
        let slung = |station| Lay {
            station,
            ..Lay::SLUNG
        };
        vec![
            ("dagger", Lay::SLUNG, bar(4.0, 12.0, 1.0, 0.5)),
            ("great blade", Lay::SLUNG, bar(8.0, 46.0, 4.0, 1.0)),
            ("pike", slung(Station::Up), bar(26.0, 40.0, 1.0, 1.0)),
            (
                "door",
                Lay {
                    station: Station::Flat,
                    lean: 0.0,
                    roll: 0.0,
                },
                bar(16.0, 16.0, 12.0, 2.0),
            ),
        ]
    }

    /// The four frames' bodies, standing and at rest on the ground.
    fn each(mut look: impl FnMut(&Bearer, &str)) {
        for frame in FRAMES {
            let mesh = mannequin::build(frame, &Shape::MANNEQUIN);
            let fit = Fit::of_mesh(mesh.pivots, mesh.bone_mask, || mesh.weighed());
            let back = Back::of_generated(&mesh);
            let rest = fit.resting(1.0, 0.0, 0.0, false, &Ground::LEVEL);
            for (down, pose) in [(0.0, Pose::REST), (1.0, rest)] {
                let skin = skin_matrices(&mesh.pivots, mesh.bone_mask, &pose);
                let on = Bearer {
                    pivots: &mesh.pivots,
                    skin: &skin,
                    backs: &[&back],
                    ground: &Ground::LEVEL,
                    down,
                };
                look(&on, &format!("{frame:?}, down {down}"));
            }
        }
    }

    /// How deep the deepest point of a back is under a thing's inner face.
    fn sunk(points: impl Iterator<Item = Vec3>, at: &Mat4, outline: &Outline) -> f32 {
        let to = at.inverse();
        points
            .map(|p| to.transform_point3(p))
            .flat_map(|p| outline.slices.iter().map(move |s| (p, s)))
            .filter(|(p, s)| p.cmpge(s.0).x && p.cmple(s.1).x && p.y >= s.0.y && p.y <= s.1.y)
            .map(|(p, s)| p.z - s.0.z)
            .fold(f32::MIN, f32::max)
    }

    #[test]
    fn what_is_put_away_lies_on_the_back_and_out_of_the_ground() {
        each(|on, who| {
            for (what, lay, outline) in things() {
                for left in [false, true] {
                    let thing = Thing {
                        lay,
                        outline: &outline,
                        left,
                    };
                    let [at, _] = stations(on, [Some(thing), None]);
                    assert!((at.determinant() - 1.0).abs() < 1e-3, "{who}, {what}");
                    let deep = sunk(on.backs[0].posed(on.skin), &at, &outline);
                    assert!(deep < 0.3, "{who}: the back is {deep} in the {what}");
                    let low = (outline.slices.iter())
                        .flat_map(|s| [s.0, s.1, Vec3::new(s.1.x, s.0.y, s.0.z)])
                        .map(|p| at.transform_point3(p).z)
                        .fold(f32::MAX, f32::min);
                    assert!(low > 0.0, "{who}: the {what} is at {low}");
                }
            }
        });
    }

    #[test]
    fn the_second_thing_lies_over_the_first() {
        each(|on, who| {
            let [(_, _, _), (_, blade, first), _, (_, door, second)] = &things()[..] else {
                panic!("four things");
            };
            let thing = |lay: &Lay, outline, left| Thing {
                lay: *lay,
                outline,
                left,
            };
            let two = [thing(blade, first, false), thing(door, second, true)];
            let [under, over] = stations(on, two.map(Some));
            let deep = sunk(outer(first, &under).into_iter(), &over, second);
            assert!(deep < 0.3, "{who}: the blade is {deep} in the door");
        });
    }

    #[test]
    fn the_way_to_the_back_begins_in_the_hand_ends_there_and_has_no_jump() {
        each(|on, who| {
            for (what, lay, outline) in things() {
                for left in [false, true] {
                    let thing = Thing {
                        lay,
                        outline: &outline,
                        left,
                    };
                    let [to, _] = stations(on, [Some(thing), None]);
                    let shoulder = on.pivots[if left {
                        bone::UPPER_ARM_L
                    } else {
                        bone::UPPER_ARM_R
                    }];
                    let from = Mat4::from_rotation_translation(
                        Quat::from_rotation_y(-0.6),
                        shoulder + Vec3::new(8.0, 0.0, -12.0),
                    );
                    let way = Way {
                        from,
                        to,
                        station: lay.station,
                        left,
                        shoulder,
                        arm: 16.0,
                        plates: 0.0,
                    };
                    assert!(way.at(0.0).abs_diff_eq(from, 1e-3), "{who}, {what}");
                    assert!(way.at(1.0).abs_diff_eq(to, 1e-3), "{who}, {what}");
                    for k in 0..40 {
                        let [a, b] = [k, k + 1].map(|k| way.at(k as f32 / 40.0));
                        let [p, q] = [a, b].map(|m| m.w_axis.truncate());
                        assert!(p.distance(q) < 6.0, "{who}, {what}: step {k}");
                        let turned = a
                            .x_axis
                            .truncate()
                            .angle_between(b.x_axis.truncate())
                            .to_degrees();
                        assert!(turned < 20.0, "{who}, {what}: turns {turned} at {k}");
                    }
                }
            }
        });
    }
}
