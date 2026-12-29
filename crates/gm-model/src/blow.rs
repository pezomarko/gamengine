//! The weapon leads, the hands follow (LOOK.md 6.8, EQUIPMENT.md 5.3).
//!
//! **A blow is a path of the weapon** ([`Blow`], `[blow.NAME]` of `grips.toml`): where its
//! grip is and where its haft and its edge point, moment by moment, in the same terms as a
//! hold's stance ([`Stance`]: the body's own frame, lengths of its own arm), and how the
//! trunk is turned and leaned under it. The trunk stands as the path says and the arms are
//! solved onto the weapon on each body each frame by the solver the stances have
//! ([`lead`]: [`crate::grip::carry`], then [`crate::grip::second_hand`]), over whatever the
//! clip of the blow plays for the hips and the legs. A path's moments are counted in the blow's own
//! parts and not in seconds ([`Blow::at`]): 0 its start, 1 the moment it lands, 2 the end of
//! its active part, 3 its end; the clip under it is stretched by the same marks, so the
//! weapon lands on the server's tick whatever either's own timing is. One path a kind of
//! blow serves every prop of every length on every body; a new weapon needs no clip.
//!
//! **What is held keeps out of its holder** ([`keep_clear`]): a prop's outline
//! ([`Outline`], measured from its model when the bundle is built) against the body's head
//! and trunk ([`Flesh`], measured from its mesh), in every frame of everything that is not
//! lying down. What would go through is turned about the fist, or pushed out with it, by
//! as little as takes it out. A clip written for another weapon, a longer blade, a broader
//! body: none of them asks for a number.
//!
//! **A shot kicks** ([`Kick`]): the stance of what is aimed is knocked back along its bore
//! and tipped up for a moment after the shot, and the arms go with it.

use glam::{Mat4, Quat, Vec3};

use crate::format::Model;
use crate::grip::{Grip, Limb, Rig, Stance, turn_of};
use crate::pose::{Pose, skin_matrices};
use crate::rig::{BONES, bone};

/// One moment of a blow's path: a stance at a time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Key {
    /// When, in the blow's parts: 0 its start, 1 the moment it lands (the clip's `strike`),
    /// 2 the end of its active part (the clip's `rest`), 3 its end.
    pub t: f32,
    /// As a stance's: the palm's place, the haft's and the edge's directions, the trunk's
    /// turn in degrees.
    pub at: Vec3,
    pub to: Vec3,
    pub edge: Vec3,
    pub turn: f32,
    /// The trunk leaned forward from the hips, degrees (back for less than nothing): the
    /// weight of the blow.
    pub lean: f32,
    /// How far the leading hand has slid down the haft to the rear one, 0 (where it is
    /// carried: apart, its palm under the haft) to 1 (as near as the weapon's hold lets it,
    /// `grip::Second::slide`): it slides down through the swing and goes back up after.
    pub slide: f32,
}

/// So many numbers a key is beside its time.
const KEY_NUMBERS: usize = 12;

impl Key {
    fn numbers(&self) -> [f32; KEY_NUMBERS] {
        let (a, t, e) = (self.at, self.to, self.edge);
        [
            a.x, a.y, a.z, t.x, t.y, t.z, e.x, e.y, e.z, self.turn, self.lean, self.slide,
        ]
    }
}

/// A moment of a path as it is laid: the weapon's stance, the trunk's lean, the leading
/// hand's slide.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Led {
    pub stance: Stance,
    pub lean: f32,
    pub slide: f32,
}

/// A kind of blow: the weapon's path through it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Blow {
    /// Both hands are on the weapon through it, when the weapon has a second hand's point:
    /// its place is then measured from the middle of the shoulders, as a stance of two
    /// hands is.
    pub two: bool,
    /// In the order of their times.
    pub keys: Vec<Key>,
}

/// Where the hand that holds nothing is in a blow of one hand, from its own shoulder in
/// lengths of its arm, (forward, outward, up): a fist before its own side of the chest.
const FREE_HAND: Vec3 = Vec3::new(0.30, 0.06, -0.34);

/// The arm `left` in a blow of the other hand's (LOOK.md 6.8), when it holds nothing: its
/// fist before its own side of the chest, the hand running on from the forearm. (The clip's
/// own arm was keyed for the clip's trunk, which the path has taken: on the path's trunk it
/// put a boxer's guard hand on the forehead.)
pub fn free_hand(pose: &mut Pose, rig: &Rig, left: bool) {
    let limb = Limb::of(rig, pose, left);
    let wrist = limb.shoulder + limb.way(FREE_HAND) * limb.length();
    limb.bend(rig, pose, wrist, limb.hand, 1.0);
    pose.rot[limb.arm.hand] = Quat::IDENTITY;
}

/// The last moment of a path.
pub const PHASES: f32 = 3.0;

impl Blow {
    /// Where the weapon is at `phase` (0 to 3): through the keys, smoothly (each key's
    /// speed is that of the line between its neighbours, so a path of three keys is an arc
    /// and not two lines; between two keys of the same numbers the weapon stands still), with
    /// the trunk's lean and the leading hand's slide there. `both`:
    /// the weapon is held in two hands (it has a second point). **A path begins and ends
    /// where the weapon is carried**: at `home`, its hold's stance, when it has one (a great
    /// sword from its port, a staff from upright at the side), measured from the path's own
    /// place (`shoulder`: half the shoulders' breadth in lengths of the arm, by which a
    /// stance of one hand and a path of two differ). None for a path without keys.
    pub fn at(&self, phase: f32, both: bool, home: Option<&Stance>, shoulder: f32) -> Option<Led> {
        let two = self.two && both;
        let keys = self.homed(home, two, shoulder);
        let keys = keys.as_deref().unwrap_or(&self.keys);
        let (first, last) = (keys.first()?, keys.last()?);
        let phase = phase.clamp(first.t, last.t);
        let next = keys.iter().position(|k| k.t > phase);
        let i = next.unwrap_or(keys.len() - 1).max(1) - 1;
        let j = (i + 1).min(keys.len() - 1);
        let (a, b) = (&keys[i], &keys[j]);
        let span = (b.t - a.t).max(1e-6);
        let u = ((phase - a.t) / span).clamp(0.0, 1.0);
        // (Hermite: the values at the two keys and their speeds there.)
        let speed = |k: usize| {
            let (before, after) = (
                &keys[k.saturating_sub(1)],
                &keys[(k + 1).min(keys.len() - 1)],
            );
            // (Beside a key that is the same as it, a key is a rest: nothing swings through.)
            let same = |a: &Key, b: &Key| a.t != b.t && a.numbers() == b.numbers();
            if same(before, &keys[k]) || same(&keys[k], after) {
                return [0.0; KEY_NUMBERS];
            }
            let over = (after.t - before.t).max(1e-6);
            let (p, n) = (before.numbers(), after.numbers());
            std::array::from_fn::<f32, KEY_NUMBERS, _>(|c| (n[c] - p[c]) / over)
        };
        let (pa, pb, va, vb) = (a.numbers(), b.numbers(), speed(i), speed(j));
        let (u2, u3) = (u * u, u * u * u);
        let h = [
            2.0 * u3 - 3.0 * u2 + 1.0,
            u3 - 2.0 * u2 + u,
            -2.0 * u3 + 3.0 * u2,
            u3 - u2,
        ];
        let n: [f32; KEY_NUMBERS] = std::array::from_fn(|c| {
            h[0] * pa[c] + h[1] * span * va[c] + h[2] * pb[c] + h[3] * span * vb[c]
        });
        let free = a.edge.length_squared() < 1e-6 || b.edge.length_squared() < 1e-6;
        let stance = Stance {
            at: Vec3::new(n[0], n[1], n[2]),
            to: Vec3::new(n[3], n[4], n[5]),
            edge: if free {
                Vec3::ZERO
            } else {
                Vec3::new(n[6], n[7], n[8])
            },
            states: 0,
            two,
            turn: n[9],
        };
        Some(Led {
            stance,
            lean: n[10],
            slide: n[11].clamp(0.0, 1.0),
        })
    }
}

impl Blow {
    /// The keys with the weapon's home before the first and after the last: where it is
    /// carried, at the moments 0 and 3 (where the path has no key of its own there). The
    /// home's edge, where it names none, is its neighbour's: the weapon is turned to the
    /// path's first edge as it leaves, by the fade every change of stance has. Coming home
    /// the leading hand stays as far down the haft as the last key has it: it goes back up
    /// once the weapon is carried again.
    fn homed(&self, home: Option<&Stance>, two: bool, shoulder: f32) -> Option<Vec<Key>> {
        let home = home?;
        let (first, last) = (self.keys.first()?, self.keys.last()?);
        // (A stance of one hand is measured from that hand's shoulder, one of two from the
        // middle of the two: outward by half the shoulders' breadth.)
        let out = match (home.two, two) {
            (false, true) => shoulder,
            (true, false) => -shoulder,
            _ => 0.0,
        };
        let at = |t: f32, beside: &Key, slide: f32| Key {
            t,
            at: home.at + Vec3::Y * out,
            to: home.to,
            edge: match home.edge.length_squared() > 1e-6 {
                true => home.edge,
                false => beside.edge,
            },
            turn: home.turn,
            lean: 0.0,
            slide,
        };
        let mut keys = Vec::with_capacity(self.keys.len() + 2);
        if first.t > 0.0 {
            keys.push(at(0.0, first, 0.0));
        }
        keys.extend_from_slice(&self.keys);
        if last.t < PHASES {
            keys.push(at(PHASES, last, last.slide));
        }
        Some(keys)
    }
}

/// The share of a path's lean that the neck and the head each take back: the eyes stay on
/// what is struck.
const HEAD_BACK: f32 = 0.3;

/// A moment of a blow's path laid over a pose (LOOK.md 6.8): the trunk stood upright over
/// whatever the hips do, facing where the body faces, and leaned by its `lean` degrees; then
/// the weapon placed by its stance and the holding arm bent to it ([`crate::grip::carry`],
/// which turns the trunk by the stance's `turn`, and further where the second hand could
/// not reach). The clip's own trunk and arms are gone: they were written for another
/// weapon, and a trunk that turns as it likes takes the head into the weapon's way.
pub fn lead(pose: &mut Pose, rig: &Rig, grip: &Grip, led: &Led, left: bool) {
    stand(pose, led.lean);
    crate::grip::carry_led(pose, rig, grip, &led.stance, left, led.slide);
}

/// The trunk as a path has it ([`lead`]), before the weapon is placed: upright over whatever
/// the hips do, leaned by `lean` degrees, the head held back.
pub fn stand(pose: &mut Pose, lean: f32) {
    let half = Quat::from_rotation_y((lean * 0.5).to_radians());
    let back = Quat::from_rotation_y((-lean * HEAD_BACK).to_radians());
    pose.rot[bone::SPINE] = (pose.rot[bone::HIPS].inverse() * half).normalize();
    pose.rot[bone::CHEST] = half;
    pose.rot[bone::NECK] = back;
    pose.rot[bone::HEAD] = back;
    pose.rot[bone::CLAVICLE_L] = Quat::IDENTITY;
    pose.rot[bone::CLAVICLE_R] = Quat::IDENTITY;
}

/// What a shot does to the stance of what is aimed (`kick` of a hold's row): knocked back
/// along the bore by `back` lengths of the arm and tipped up by `up` degrees, at once, and
/// let back over `secs`. Nothing where `secs` is nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Kick {
    pub back: f32,
    pub up: f32,
    pub secs: f32,
}

/// The share of its kick's time in which a kicked weapon is thrown back; over the rest it
/// comes back.
const KICK_RISE: f32 = 0.15;

impl Kick {
    /// The stance `t` seconds after the shot.
    pub fn laid(&self, stance: &Stance, t: f32) -> Stance {
        if self.secs <= 0.0 || t < 0.0 || t >= self.secs {
            return *stance;
        }
        let u = t / self.secs;
        let by = if u < KICK_RISE {
            let r = u / KICK_RISE;
            r * (2.0 - r)
        } else {
            let r = (1.0 - u) / (1.0 - KICK_RISE);
            r * r * (3.0 - 2.0 * r)
        };
        let to = stance.to.normalize_or(Vec3::X);
        let tip = (self.up * by).to_radians().tan();
        Stance {
            at: stance.at - to * (self.back * by),
            to: to + Vec3::Z * tip,
            ..*stance
        }
    }
}

/// So many stretches along its haft a prop's outline is measured in.
pub const SPANS: usize = 8;

/// A prop's shape for what must keep out of it: from `lo` to `hi` along its haft (the
/// convention's X, the grip at 0), in `SPANS` equal stretches, how far it stands off the
/// haft's axis in each: towards the edge (+Y), away from it (−Y), and to either flat (Z).
/// Measured from the prop's model ([`Outline::of_model`]) when the bundle is built: a row
/// of `grips.toml` does not write it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Outline {
    pub lo: f32,
    pub hi: f32,
    pub spans: [[f32; 3]; SPANS],
}

impl Outline {
    /// The outline of points of a prop's surface, in the convention.
    pub fn of_points(points: impl Iterator<Item = Vec3> + Clone) -> Outline {
        let (lo, hi) = points
            .clone()
            .fold((0.0f32, 0.0f32), |(lo, hi), p| (lo.min(p.x), hi.max(p.x)));
        let mut out = Outline {
            lo,
            hi,
            spans: [[0.0; 3]; SPANS],
        };
        let long = (hi - lo).max(1e-3);
        for p in points {
            let k = (((p.x - lo) / long) * SPANS as f32) as usize;
            let s = &mut out.spans[k.min(SPANS - 1)];
            *s = [s[0].max(p.y), s[1].max(-p.y), s[2].max(p.z.abs())];
        }
        out
    }

    /// The outline of a built prop: over its triangles, a point a unit or so.
    pub fn of_model(model: &Model) -> Outline {
        let mut points = Vec::new();
        for t in model.indices.chunks_exact(3) {
            let [a, b, c] = [0, 1, 2].map(|k| model.position(t[k] as usize));
            let longest = (b - a).length().max((c - a).length()).max((c - b).length());
            let n = (longest.ceil() as usize).clamp(1, 64);
            for i in 0..=n {
                for j in 0..=n - i {
                    let (u, v) = (i as f32 / n as f32, j as f32 / n as f32);
                    points.push(a + (b - a) * u + (c - a) * v);
                }
            }
        }
        Outline::of_points(points.iter().copied())
    }

    /// Whether there is one (a row read without its prop's model has none).
    pub fn known(&self) -> bool {
        self.hi > self.lo
    }

    /// The points that stand for it: at each end of each stretch and in its middle, the
    /// four corners of the box it is in there (a hammer's head is a box; round a haft the
    /// corners stand a hair off it).
    pub fn points(&self) -> impl Iterator<Item = Vec3> + '_ {
        (0..=2 * SPANS).flat_map(move |k| {
            let x = self.lo + (self.hi - self.lo) * k as f32 / (2 * SPANS) as f32;
            let (a, b) = (k.saturating_sub(1) / 2, (k / 2).min(SPANS - 1));
            let most = |c: usize| self.spans[a][c].max(self.spans[b][c]);
            [
                Vec3::new(x, most(0), most(2)),
                Vec3::new(x, most(0), -most(2)),
                Vec3::new(x, -most(1), most(2)),
                Vec3::new(x, -most(1), -most(2)),
            ]
        })
    }
}

/// One part of a body that what it holds keeps out of: about the bone `bone`, in the body
/// as it was made, a box's middle and its half-sizes. A part is a column in its box, of a
/// cut between a box's and an ellipse's; the head's (from the neck's joint up) is rounded
/// at its top, a dome as high as the column is narrow.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Part {
    pub bone: u8,
    pub mid: Vec3,
    pub half: Vec3,
}

/// The parts: the hips, the spine, the chest, the head.
pub const PARTS: usize = 4;

/// A body's head and trunk ([`Flesh::of_mesh`]); nothing where they are not known.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Flesh {
    pub parts: [Part; PARTS],
}

/// How far out of the skin a held thing is kept, units.
const CLEAR: f32 = 0.8;

impl Part {
    /// How deep `p` (in the made body) is in the part with `CLEAR` round it, and which way
    /// is out; None outside.
    fn holds(&self, p: Vec3) -> Option<(f32, Vec3)> {
        let d = p - self.mid;
        let half = self.half + Vec3::splat(CLEAR);
        if d.x.abs() >= half.x || d.y.abs() >= half.y || d.z.abs() >= half.z {
            return None;
        }
        // Across the column; and above the dome's foot, up it.
        let dome = half.x.min(half.y);
        let up = match self.bone as usize == bone::HEAD {
            true => ((d.z - (half.z - dome)) / dome).max(0.0),
            false => 0.0,
        };
        let cut = 4;
        let (qx, qy) = (d.x / half.x, d.y / half.y);
        let round = (qx.powi(cut) + qy.powi(cut)).powf(1.0 / cut as f32);
        let f = (round * round + up * up).sqrt();
        if f >= 1.0 {
            return None;
        }
        let flat = round.max(1e-3).powi(cut - 2);
        let out = Vec3::new(
            qx.powi(cut - 1) / flat / half.x,
            qy.powi(cut - 1) / flat / half.y,
            up / dome,
        );
        let out = out.normalize_or(Vec3::X);
        let reach = (Vec3::new(half.x, half.y, dome) * out).length();
        Some(((1.0 - f) * reach, out))
    }
}

impl Flesh {
    /// The parts of a mesh: over its vertices as it was made (arms out), each with the bone
    /// it hangs on most, by the heights of the bones' pivots: those between the shoulders'
    /// joints, and those beyond them that hang on the trunk or the head (a breastplate's
    /// wings, a pauldron on the chest, a hat's brim: not the arms).
    pub fn of_mesh(pivots: &[Vec3; BONES], vertices: impl Iterator<Item = (Vec3, usize)>) -> Flesh {
        let z = |b: usize| pivots[b].z;
        let broad = pivots[bone::UPPER_ARM_L].y.abs();
        let low = z(bone::THIGH_L).min(z(bone::THIGH_R));
        let bands = [
            (bone::HIPS, low, z(bone::SPINE)),
            (bone::SPINE, z(bone::SPINE), z(bone::CHEST)),
            (bone::CHEST, z(bone::CHEST), z(bone::NECK)),
            (bone::HEAD, z(bone::NECK), f32::MAX),
        ];
        let mut boxes = [(Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)); PARTS];
        let trunk = [bone::HIPS, bone::SPINE, bone::CHEST, bone::NECK, bone::HEAD];
        // What hangs on the hips below their band (a skirt, tassets, the seat) and on the
        // chest above its own (the shoulders' tops, a collar, pauldrons): the lowest and the
        // highest of them, which the two bands reach to.
        let (mut skirt, mut collar) = (low, z(bone::NECK));
        for (p, on) in vertices.filter(|(p, on)| p.y.abs() <= broad || trunk.contains(on)) {
            match on {
                bone::HIPS => skirt = skirt.min(p.z),
                bone::CHEST | bone::NECK => collar = collar.max(p.z),
                _ => {}
            }
            for (k, (b, lo, hi)) in bands.iter().enumerate() {
                // (The head's breadth is its own; its column goes down round the neck.)
                let own = match *b {
                    bone::HEAD => p.z >= z(bone::HEAD),
                    bone::HIPS => p.z < *hi && (p.z >= *lo || on == bone::HIPS),
                    bone::CHEST => {
                        p.z >= *lo && (p.z < *hi || matches!(on, bone::CHEST | bone::NECK))
                    }
                    _ => true,
                };
                let within = matches!(*b, bone::HIPS | bone::CHEST) || (p.z >= *lo && p.z < *hi);
                if within && own {
                    boxes[k] = (boxes[k].0.min(p), boxes[k].1.max(p));
                }
            }
        }
        let mut flesh = Flesh::default();
        for (k, (b, lo, hi)) in bands.iter().enumerate() {
            let (least, most) = boxes[k];
            if least.x > most.x {
                continue;
            }
            // (A band of the trunk is whole from pivot to pivot, whatever its vertices'
            // heights; the hips' reaches down to the skirt, the chest's up to the collar.)
            let (lo, hi) = match *b {
                bone::HEAD => (*lo, most.z),
                bone::HIPS => (skirt, *hi),
                bone::CHEST => (*lo, collar),
                _ => (*lo, *hi),
            };
            flesh.parts[k] = Part {
                bone: *b as u8,
                mid: Vec3::new(
                    (least.x + most.x) * 0.5,
                    (least.y + most.y) * 0.5,
                    (lo + hi) * 0.5,
                ),
                half: Vec3::new(
                    (most.x - least.x) * 0.5,
                    (most.y - least.y) * 0.5,
                    (hi - lo) * 0.5,
                ),
            };
        }
        flesh
    }

    pub fn known(&self) -> bool {
        self.parts.iter().any(|p| p.half != Vec3::ZERO)
    }
}

/// How often a thing in the body is turned and pushed in one frame before it is left.
const CLEAR_STEPS: usize = 8;
/// The length of the lever, units, at which a push is half a turn about the fist and half a
/// move of the fist: what is in the body near the fist takes the fist out with it, what is
/// in it far along the haft is turned out.
const CLEAR_LEVER: f32 = 7.0;
/// The most one step turns, radians.
const CLEAR_TURN: f32 = 0.5;

/// A place where a held thing is in a body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Inside {
    /// How deep in its skin, units; less than nothing: so far out of it, and nearer than a held thing
    /// is kept.
    pub deep: f32,
    /// Which way is out, and the deepest point of the thing, in the body's space.
    pub way: Vec3,
    pub at: Vec3,
}

/// Where what the hand `left` holds is the deepest in the body's head and trunk in a pose; none where
/// it is well clear of them.
pub fn inside(pose: &Pose, rig: &Rig, grip: &Grip, left: bool) -> Option<Inside> {
    let flesh = rig.hull.flesh;
    if !flesh.known() || !grip.outline.known() {
        return None;
    }
    let skin = skin_matrices(rig.pivots, rig.mask, pose);
    let attach = grip.attach(left, rig, &skin);
    let mut worst: Option<Inside> = None;
    for part in flesh.parts.iter().filter(|p| p.half != Vec3::ZERO) {
        let to = skin[part.bone as usize];
        let into = to.inverse() * attach;
        for q in grip.outline.points() {
            let Some((deep, way)) = part.holds(into.transform_point3(q)) else {
                continue;
            };
            let deep = deep - CLEAR;
            if worst.is_none_or(|w| deep > w.deep) {
                worst = Some(Inside {
                    deep,
                    way: turn_of(&to) * way,
                    at: attach.transform_point3(q),
                });
            }
        }
    }
    worst
}

/// What the hand `left` holds kept out of the body's head and trunk in a pose: while any
/// point of its outline is in them, the deepest is taken out the nearest way, by a turn
/// about the fist and a move of the fist, and the arm is bent again to it, `weight` of the
/// way. Whether anything was moved. (The other hand of a weapon held in two is brought to
/// the haft after this, [`crate::grip::second_hand`].)
pub fn keep_clear(pose: &mut Pose, rig: &Rig, grip: &Grip, left: bool, weight: f32) -> bool {
    let flesh = rig.hull.flesh;
    if !flesh.known() || !grip.outline.known() || weight <= 0.0 {
        return false;
    }
    let limb = Limb::of(rig, pose, left);
    let skin = skin_matrices(rig.pivots, rig.mask, pose);
    let parts = flesh.parts.map(|p| {
        let m = skin[p.bone as usize];
        (p, m.inverse(), turn_of(&m))
    });
    let seat = pose.rot[limb.arm.prop].inverse() * rig.seat(left, grip.radius);
    let lay = grip.in_hand(left);
    let (mut hand, mut palm) = (limb.hand, limb.wrist + limb.hand * limb.palm);
    let mut moved = false;
    for _ in 0..CLEAR_STEPS {
        let attach = Mat4::from_translation(palm + hand * seat) * Mat4::from_quat(hand) * lay;
        let mut worst: Option<(f32, Vec3, Vec3)> = None;
        for q in grip.outline.points() {
            let at = attach.transform_point3(q);
            for (part, to, out) in &parts {
                if part.half == Vec3::ZERO {
                    continue;
                }
                if let Some((deep, way)) = part.holds(to.transform_point3(at))
                    && worst.is_none_or(|w| deep > w.0)
                {
                    worst = Some((deep, *out * way, at));
                }
            }
        }
        let Some((deep, way, at)) = worst else { break };
        let push = way * (deep + 0.1);
        let arm = at - palm;
        let lever = arm.length_squared();
        let across = push - arm * (push.dot(arm) / lever.max(1e-6));
        let share = lever / (lever + CLEAR_LEVER * CLEAR_LEVER);
        let about = arm.cross(across) / lever.max(1e-6) * share;
        let angle = about.length().min(CLEAR_TURN);
        if angle > 1e-5 {
            hand = (Quat::from_axis_angle(about.normalize(), angle) * hand).normalize();
        }
        palm += push - across * share;
        moved = true;
    }
    if moved {
        limb.bend(rig, pose, palm - hand * limb.palm, hand, weight);
    }
    moved
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(t: f32, at: [f32; 3], to: [f32; 3]) -> Key {
        Key {
            t,
            at: Vec3::from(at),
            to: Vec3::from(to),
            edge: Vec3::Y,
            turn: t * 10.0,
            lean: t * -5.0,
            slide: t / 3.0,
        }
    }

    #[test]
    fn a_path_goes_through_its_keys_and_stands_at_its_ends() {
        let blow = Blow {
            two: true,
            keys: vec![
                key(0.0, [0.4, 0.2, -0.5], [0.5, -0.7, 0.4]),
                key(0.7, [0.2, 0.1, 0.6], [-0.5, 0.0, 0.8]),
                key(1.0, [0.7, 0.0, -0.1], [0.9, 0.0, -0.2]),
                key(3.0, [0.4, 0.2, -0.5], [0.5, -0.7, 0.4]),
            ],
        };
        let at = |phase: f32, both: bool| blow.at(phase, both, None, 0.0);
        for k in &blow.keys {
            let led = at(k.t, true).unwrap();
            let s = led.stance;
            assert!(s.at.abs_diff_eq(k.at, 1e-5) && s.to.abs_diff_eq(k.to, 1e-5));
            assert!((s.turn - k.turn).abs() < 1e-4 && (led.lean - k.lean).abs() < 1e-4 && s.two);
            assert!((led.slide - k.slide).abs() < 1e-4);
        }
        // Before the first and after the last it stands at them; a weapon of one hand is
        // one hand's on it.
        assert_eq!(at(-1.0, true), at(0.0, true));
        assert_eq!(at(9.0, true), at(3.0, true));
        assert!(!at(0.5, false).unwrap().stance.two);
        // Between two keys it moves, without a leap: a hundredth of a part is a small step.
        let mut before = at(0.0, true).unwrap().stance;
        for n in 1..=300 {
            let now = at(n as f32 / 100.0, true).unwrap().stance;
            assert!(now.at.distance(before.at) < 0.08, "{n}");
            before = now;
        }
        assert_eq!(Blow::default().at(1.0, true, None, 0.0), None);
    }

    #[test]
    fn a_path_begins_and_ends_where_the_weapon_is_carried() {
        // A path of two hands with keys inside the blow only, and a stance of one hand.
        let blow = Blow {
            two: true,
            keys: vec![
                key(0.8, [0.2, 0.1, 0.6], [-0.5, 0.0, 0.8]),
                key(2.0, [0.7, 0.0, -0.1], [0.9, 0.0, -0.2]),
            ],
        };
        let home = Stance {
            at: Vec3::new(0.38, 0.38, -0.58),
            to: Vec3::new(0.04, 0.16, 1.0),
            edge: Vec3::ZERO,
            states: 0,
            two: false,
            turn: 0.0,
        };
        for phase in [0.0, 3.0] {
            let led = blow.at(phase, true, Some(&home), 0.35).unwrap();
            // From the middle of the shoulders, the place a hand's breadth out of one.
            assert!(
                led.stance
                    .at
                    .abs_diff_eq(Vec3::new(0.38, 0.73, -0.58), 1e-5)
            );
            assert!(led.stance.to.abs_diff_eq(home.to, 1e-5) && led.stance.two);
            // (The hand is where it is carried at the start, and still down at the end.)
            assert_eq!((led.lean, led.slide), (0.0, phase * 2.0 / 9.0));
            // (Its edge is the path's first, where the stance names none.)
            assert!(led.stance.edge.abs_diff_eq(Vec3::Y, 1e-5));
        }
        // Its own keys stand; and a weapon of one hand on it is measured from its shoulder.
        let own = blow.at(0.8, true, Some(&home), 0.35).unwrap();
        assert!(own.stance.at.abs_diff_eq(Vec3::new(0.2, 0.1, 0.6), 1e-5));
        let one = blow.at(0.0, false, Some(&home), 0.35).unwrap();
        assert!(one.stance.at.abs_diff_eq(home.at, 1e-5) && !one.stance.two);
    }

    #[test]
    fn a_kick_throws_the_stance_back_and_lets_it_come_home() {
        let stance = Stance {
            at: Vec3::new(0.6, 0.4, -0.5),
            to: Vec3::X,
            edge: Vec3::Z,
            states: 0,
            two: true,
            turn: 30.0,
        };
        let kick = Kick {
            back: 0.1,
            up: 10.0,
            secs: 0.3,
        };
        assert_eq!(kick.laid(&stance, 0.0), stance);
        assert_eq!(kick.laid(&stance, 0.3), stance);
        let most = kick.laid(&stance, 0.3 * KICK_RISE);
        assert!((most.at.x - 0.5).abs() < 1e-4 && most.to.z > 0.17);
        let later = kick.laid(&stance, 0.2);
        assert!(later.at.x > most.at.x && later.at.x < 0.6);
        assert_eq!(Kick::default().laid(&stance, 0.1), stance);
    }

    #[test]
    fn an_outline_is_as_broad_as_the_prop_where_the_prop_is() {
        // A haft from −4 to 36 with a head of 6 towards the edge over its last 5 units.
        let haft = (0..=40).map(|x| Vec3::new(x as f32 - 4.0, 0.0, 0.5));
        let head = (0..=5).map(|x| Vec3::new(31.0 + x as f32, 6.0, 0.0));
        let all: Vec<Vec3> = haft.chain(head).collect();
        let o = Outline::of_points(all.iter().copied());
        assert_eq!((o.lo, o.hi), (-4.0, 36.0));
        assert_eq!(o.spans[0], [0.0, 0.0, 0.5]);
        assert_eq!(o.spans[SPANS - 1], [6.0, 0.0, 0.5]);
        let points: Vec<Vec3> = o.points().collect();
        assert_eq!(points.len(), (2 * SPANS + 1) * 4);
        assert!(points.contains(&Vec3::new(36.0, 6.0, 0.5)));
        assert!(points.contains(&Vec3::new(-4.0, 0.0, -0.5)));
        assert!(!Outline::default().known() && o.known());
    }

    #[test]
    fn a_part_holds_what_is_in_it_and_says_which_way_is_out() {
        let head = Part {
            bone: bone::HEAD as u8,
            mid: Vec3::new(1.0, 0.0, 60.0),
            half: Vec3::new(4.0, 3.5, 5.0),
        };
        assert_eq!(head.holds(Vec3::new(8.0, 0.0, 60.0)), None);
        let (deep, out) = head.holds(Vec3::new(4.0, 0.0, 60.0)).unwrap();
        assert!((deep - (4.0 + CLEAR - 3.0)).abs() < 1e-3 && out.abs_diff_eq(Vec3::X, 1e-4));
        // Its top is a dome: out of the crown is up, and a corner of its box is outside.
        let (_, out) = head.holds(Vec3::new(1.0, 0.0, 64.5)).unwrap();
        assert!(out.abs_diff_eq(Vec3::Z, 1e-4), "{out}");
        assert_eq!(head.holds(Vec3::new(4.5, 0.0, 65.0)), None);
        assert!(head.holds(Vec3::new(4.5, 0.0, 56.0)).is_some());
        let chest = Part {
            bone: bone::CHEST as u8,
            mid: Vec3::new(0.0, 0.0, 45.0),
            half: Vec3::new(4.0, 6.0, 5.0),
        };
        // (A column: out of it is never up or down.)
        let (deep, out) = chest.holds(Vec3::new(0.0, -5.0, 48.0)).unwrap();
        assert!(deep > 1.0 && out.abs_diff_eq(Vec3::NEG_Y, 1e-4));
        assert_eq!(chest.holds(Vec3::new(0.0, -5.0, 51.0)), None);
    }

    /// Two moments of the same numbers are a rest: the weapon stands between them, and comes
    /// and goes without a swing through.
    #[test]
    fn between_two_moments_of_the_same_numbers_the_weapon_stands() {
        let one = key(1.0, [0.6, 0.2, 0.1], [1.0, 0.0, 0.2]);
        let before = key(0.0, [0.3, 0.2, -0.7], [0.0, 0.0, 1.0]);
        let blow = Blow {
            two: false,
            keys: vec![before, one, Key { t: 2.0, ..one }, Key { t: 3.0, ..before }],
        };
        let at = |t: f32| blow.at(t, false, None, 0.0).expect("a path").stance.at;
        for i in 0..=20 {
            let off = at(1.0 + i as f32 * 0.05) - at(1.0);
            assert!(off.length() < 1e-5, "{i}: {off}");
        }
        // (Come to from below, and never over it.)
        let highest = (0..=60)
            .map(|i| at(i as f32 * 0.05).z)
            .fold(f32::MIN, f32::max);
        assert!((highest - 0.1).abs() < 1e-5, "{highest}");
    }
}
