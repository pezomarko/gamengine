//! The hand's shape (MODELS.md 9.2, 2026-12-27): a layer over whatever pose the body is in.
//! A clip moves the body's 24 bones and says nothing of fingers; this says how each hand is
//! closed, from what is in it. Nothing here is a number of a body or of a weapon: the fingers'
//! lengths, their flesh and the palm are measured on the body's own mesh, and the haft comes
//! with its radius.
//!
//! Everything is worked out in the hand bone's space at rest, which is the model's own axes
//! (the T-pose: the palms down, the fingers straight out), from the palm's pivot (`prop_r`,
//! `prop_l`), in units (32 to a metre).

use glam::{Mat3, Mat4, Quat, Vec2, Vec3};

use crate::pose::{Pose, grip_left, grip_right, prop_attach, prop_attach_left};
use crate::rig::{BONES, FINGERS, HAND_BONES, JOINTS, bone};

/// A centimetre, in units.
pub const CM: f32 = 0.32;
/// The radius of a haft nobody has said anything of.
pub const HAFT: f32 = 2.0 * CM;
/// A hand goes from one shape to another in this long.
const BLEND_SECS: f32 = 0.12;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Right,
    Left,
}

impl Side {
    pub const BOTH: [Side; 2] = [Side::Right, Side::Left];

    pub fn hand(self) -> usize {
        match self {
            Side::Right => bone::HAND_R,
            Side::Left => bone::HAND_L,
        }
    }

    /// The palm's pivot.
    pub fn palm(self) -> usize {
        match self {
            Side::Right => bone::PROP_R,
            Side::Left => bone::PROP_L,
        }
    }

    /// The first of its finger bones.
    pub fn fingers(self) -> usize {
        match self {
            Side::Right => bone::FINGERS_R,
            Side::Left => bone::FINGERS_L,
        }
    }

    /// Out along the arm.
    fn out(self) -> Vec3 {
        match self {
            Side::Right => Vec3::NEG_Y,
            Side::Left => Vec3::Y,
        }
    }

    /// The way a haft lies in this hand: the grip's business end (LOOK.md 6.3).
    fn haft(self) -> Vec3 {
        match self {
            Side::Right => grip_right(),
            Side::Left => grip_left(),
        }
        .x_axis
        .truncate()
    }
}

/// How a hand is held.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum HandShape {
    /// Flat, a palm on the ground or a wall: the fingers as the model has them, the thumb,
    /// which hangs in the T-pose, level beside them.
    Open,
    /// An empty hand's: the fingers a little bent.
    #[default]
    Relaxed,
    /// Closed on nothing.
    Fist,
    /// Closed round a haft of this radius (units), the thumb the other way round.
    Round { radius: f32 },
}

/// One hand's rotations, a bone of `Side::fingers` each, as a `Pose` has them.
pub type Bent = [Quat; HAND_BONES];
const STRAIGHT: Bent = [Quat::IDENTITY; HAND_BONES];

/// How far each joint of a finger bends, knuckle first, in degrees.
const FINGER_GIVES: [f32; JOINTS] = [92.0, 108.0, 85.0];
/// The thumb's: its root swings from one of these to the other (degrees up from straight
/// out), its two joints bend.
const THUMB_ROOT: (f32, f32) = (-125.0, -10.0);
const THUMB_GIVES: [f32; JOINTS] = [THUMB_ROOT.1 - THUMB_ROOT.0, 65.0, 85.0];
/// How far along the haft the thumb may lean to lie beside the forefinger (a sine).
const LEANS: f32 = 0.85;
/// Round a thin haft it is too long to come round beside the forefinger, and lies further
/// along it: so far, until its tip is nearer than `THUMB_ON`.
const THUMB_FURTHER: [f32; 5] = [0.0, 1.0 * CM, 2.0 * CM, 3.0 * CM, 4.0 * CM];
const THUMB_ON: f32 = 0.3 * CM;
/// How much of the flesh of its bones keeps the haft away.
const THUMB_FIRM: [f32; JOINTS] = [0.0, 0.5, 1.0];
/// A fist closes on this.
const FIST: f32 = 0.7 * CM;
/// A relaxed hand is on its way round a haft of `RELAXED_ON`, each finger so far, thumb first:
/// the little finger hangs the most bent.
const RELAXED: [f32; FINGERS] = [0.08, 0.26, 0.31, 0.37, 0.43];
const RELAXED_ON: f32 = 2.0 * CM;
/// The solver's steps, in degrees: how a joint is bent until it touches (halved that many
/// times where it does), and how far the first two are let go again so that the tip is on the
/// haft and not past it.
const STEP: f32 = 12.0;
const HALVES: usize = 5;
const LET_GO: [f32; 8] = [0.0, 4.0, 9.0, 16.0, 25.0, 36.0, 50.0, 68.0];

/// What a fingertip pointing straight at the haft counts, against one so far off it.
const AIMS: f32 = 1.2 * CM;

/// The palm's outline (`Hand::palm`): the haft lies across it, and rests on what stands out
/// most, the ball of the thumb or the pads under the knuckles, where it is thick enough.
const PALM_STEPS: usize = 11;
const PALM_STEP: f32 = 1.0 * CM;
const PALM_FROM: f32 = -5.5 * CM;
/// And so far along the haft to each side.
const PALM_WIDE: f32 = 3.0 * CM;

/// Places along a bone at which its flesh is known.
const STATIONS: usize = 6;

/// A finger as it is modelled.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Finger {
    /// Its joints' places, and its tip.
    at: [Vec3; JOINTS + 1],
    /// How far the skin of the pad stands from the line of each bone, at `STATIONS` even
    /// steps along it, the first after its joint; 0 where the mesh has no vertex.
    flesh: [[f32; STATIONS]; JOINTS],
}

/// A hand's measures.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Hand {
    /// Thumb first; `None` for a body without them (a mannequin, an old upload).
    fingers: Option<[Finger; FINGERS]>,
    /// How far under the palm's pivot the palm's skin is, a `PALM_STEP` at a time across the
    /// haft, from the wrist's side (`PALM_FROM`) to the knuckles'.
    palm: [f32; PALM_STEPS],
}

/// Both hands of a body, measured once when its model is read. (The default's have no palm and
/// no fingers.)
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hands {
    right: Hand,
    left: Hand,
    /// A number of these measures' own.
    key: u64,
}

/// The plane a haft is seen end on in: `x` out along the fingers, `y` out of the back of the
/// hand, `along` the haft.
#[derive(Clone, Copy)]
struct Plane {
    x: Vec3,
    along: Vec3,
}

impl Plane {
    fn of(side: Side, along: Vec3) -> Plane {
        let along = Vec3::new(along.x, along.y, 0.0).normalize_or(Vec3::X);
        let x = side.out();
        let x = (x - along * x.dot(along)).normalize_or(side.out());
        Plane { x, along }
    }

    fn flat(&self, p: Vec3) -> Vec2 {
        Vec2::new(p.dot(self.x), p.z)
    }

    /// A direction `deg` degrees up from straight out, leaning `lean` (a sine) along the haft.
    fn dir(&self, deg: f32, lean: f32) -> Vec3 {
        let (sin, cos) = deg.to_radians().sin_cos();
        (self.x * cos + Vec3::Z * sin) * (1.0 - lean * lean).sqrt() + self.along * lean
    }
}

/// A frame of a bone: its line, and where the flesh of its pad looks.
fn frame(line: Vec3, pad: Vec3) -> Mat3 {
    let line = line.normalize_or(Vec3::X);
    let pad = (pad - line * pad.dot(line)).normalize_or(line.any_orthonormal_vector());
    Mat3::from_cols(line, pad, line.cross(pad))
}

impl Hand {
    fn of_mesh<I>(side: Side, pivots: &[Vec3; BONES], mask: u64, vertices: I) -> Hand
    where
        I: Iterator<Item = (Vec3, [u8; 4], [f32; 4])>,
    {
        let first = side.fingers();
        let pivot = pivots[side.palm()];
        let whole = (0..HAND_BONES).all(|i| mask & (1 << (first + i)) != 0);
        let at = |f: usize, j: usize| pivots[first + f * JOINTS + j] - pivot;
        let line = |f: usize, j: usize| {
            let k = j.min(JOINTS - 2);
            (at(f, k + 1) - at(f, k)).normalize_or(side.out())
        };
        let mut long = [0.0f32; FINGERS];
        let mut flesh: [[Vec<Vec2>; JOINTS]; FINGERS] = Default::default();
        let mut palm = [0.0f32; PALM_STEPS];
        let across = Plane::of(side, side.haft());
        for (p, joints, weights) in vertices {
            let Some(k) = (0..4).find(|k| weights[*k] > 0.5) else {
                continue;
            };
            let (b, p) = (joints[k] as usize, p - pivot);
            if b == side.hand() && p.dot(across.along).abs() < PALM_WIDE {
                let step = ((p.dot(across.x) - PALM_FROM) / PALM_STEP).floor();
                if (0.0..PALM_STEPS as f32).contains(&step) {
                    let deep = &mut palm[step as usize];
                    *deep = deep.max(-p.z);
                }
            }
            if !(first..first + HAND_BONES).contains(&b) {
                continue;
            }
            let (f, j) = ((b - first) / JOINTS, (b - first) % JOINTS);
            let (from, line) = (at(f, j), line(f, j));
            if j == JOINTS - 1 {
                long[f] = long[f].max((p - from).dot(line));
            }
            let pad = pad_at_rest(f, from, line);
            flesh[f][j].push(Vec2::new((p - from).dot(line), (p - from).dot(pad)));
        }
        Hand {
            fingers: (whole && long.iter().all(|l| *l > 0.0)).then(|| {
                std::array::from_fn(|f| {
                    let at = std::array::from_fn(|j| match j {
                        JOINTS => at(f, JOINTS - 1) + line(f, JOINTS - 1) * long[f],
                        j => at(f, j),
                    });
                    let flesh = std::array::from_fn(|j| outline(&flesh[f][j], at[j + 1] - at[j]));
                    Finger { at, flesh }
                })
            }),
            palm,
        }
    }

    fn numbers(&self) -> impl Iterator<Item = f32> + '_ {
        let fingers = self.fingers.iter().flatten();
        let fingers = fingers.flat_map(|f| {
            let at = f.at.iter().flat_map(|p| p.to_array());
            at.chain(f.flesh.iter().flatten().copied())
        });
        self.palm.iter().copied().chain(fingers)
    }

    /// How far out of the palm the middle of a haft of `radius` lies when it is held.
    fn seat(&self, radius: f32) -> f32 {
        let steps = self.palm.iter().enumerate().map(|(i, deep)| {
            let from = PALM_FROM + i as f32 * PALM_STEP;
            // (The nearest of the step to the haft's middle.)
            let off = 0.0f32.clamp(from, from + PALM_STEP).abs();
            (deep, off)
        });
        steps
            .filter(|(_, off)| *off < radius)
            .map(|(deep, off)| deep + (radius * radius - off * off).sqrt())
            .fold(radius, f32::max)
    }

    /// The fingers closed round a haft of `radius` that lies along `along` in the palm; the
    /// thumb round it too, or, of a `fist`, over the fingers.
    fn round(&self, side: Side, along: Vec3, radius: f32, fist: bool) -> Bent {
        let Some(fingers) = &self.fingers else {
            return STRAIGHT;
        };
        let plane = Plane::of(side, along);
        let middle = Vec3::NEG_Z * self.seat(radius);
        let mut out = STRAIGHT;
        let mut put = |f: usize, turned: [Mat3; JOINTS]| {
            let mut above = Mat3::IDENTITY;
            for (j, m) in turned.into_iter().enumerate() {
                out[f * JOINTS + j] = Quat::from_mat3(&(above.transpose() * m)).normalize();
                above = m;
            }
        };
        for (f, finger) in fingers.iter().enumerate().skip(1) {
            put(f, finger.close(&plane, middle, radius));
        }
        // The thumb lies beside the forefinger, towards the business end.
        let thick = |f: usize| fingers[f].flesh[1].into_iter().fold(0.0, f32::max);
        let beside = fingers[1].at[0].dot(plane.along) + thick(1) + thick(0);
        if fist {
            let bones = fingers[2].close(&plane, middle, radius);
            let last = (0..JOINTS).fold(fingers[2].at[0], |at, j| {
                let share = if j == JOINTS - 1 { 0.4 } else { 1.0 };
                at + bones[j] * (fingers[2].at[j + 1] - fingers[2].at[j]) * share
            });
            let over = plane.flat(last - middle).length() + thick(2);
            let on = (fingers[1].at[0] + fingers[2].at[0]).dot(plane.along) * 0.5;
            put(0, fingers[0].oppose(&plane, middle, over, on).0);
            return out;
        }
        let mut best = f32::MAX;
        for further in THUMB_FURTHER {
            let (thumb, gap) = fingers[0].oppose(&plane, middle, radius, beside + further);
            if gap.abs() < best {
                best = gap.abs();
                put(0, thumb);
            }
            if best < THUMB_ON {
                break;
            }
        }
        out
    }
}

/// Where the pad of a bone looks in the T-pose: a finger's down, the thumb's at the hollow
/// under the palm that it closes on.
fn pad_at_rest(finger: usize, from: Vec3, line: Vec3) -> Vec3 {
    let to = if finger == 0 {
        Vec3::new(0.0, 0.0, -5.0 * CM) - from
    } else {
        Vec3::NEG_Z
    };
    (to - line * to.dot(line)).normalize_or(Vec3::NEG_Z)
}

/// The outline of a bone's pad from its vertices (along the bone, out of the pad): between two
/// of them it is straight.
fn outline(points: &[Vec2], bone: Vec3) -> [f32; STATIONS] {
    let long = bone.length();
    std::array::from_fn(|k| {
        let (a, b) = (k as f32, k as f32 + 2.0);
        let of = |p: &Vec2| p.x / long * STATIONS as f32;
        let near = points.iter().filter(|p| (a..=b).contains(&of(p)));
        near.map(|p| p.y).fold(0.0, f32::max)
    })
}

/// A finger bent: the direction of each bone, in degrees up from straight out, and its lean.
#[derive(Clone, Copy)]
struct Bend {
    deg: [f32; JOINTS],
    lean: [f32; JOINTS],
    /// How far its last bone's skin is from the haft.
    gap: f32,
}

/// What a finger closes on, and which way: `turn` is -1 for the fingers, which go over the
/// haft and back under it, 1 for the thumb, which goes under it and up before it.
struct Closing<'a> {
    finger: &'a Finger,
    plane: &'a Plane,
    middle: Vec3,
    radius: f32,
    turn: f32,
    gives: [f32; JOINTS],
    /// How far along the haft it is to end; `None`: where its knuckle is.
    beside: Option<f32>,
}

impl Closing<'_> {
    fn long(&self, j: usize) -> f32 {
        (self.finger.at[j + 1] - self.finger.at[j]).length()
    }

    fn lean(&self, j: usize, at: Vec3) -> f32 {
        self.beside.map_or(0.0, |b| {
            ((b - at.dot(self.plane.along)) / self.long(j)).clamp(-LEANS, LEANS)
        })
    }

    /// How far the skin of bone `j` is from the haft when it goes from `at` at `deg`; less than
    /// nothing when it is in it, or in the palm.
    fn gap(&self, j: usize, at: Vec3, deg: f32) -> f32 {
        let d = self.plane.dir(deg, self.lean(j, at));
        let pad = self.plane.dir(deg + 90.0 * self.turn, 0.0);
        let first = self.plane.flat(self.finger.at[0] - self.middle).x;
        // (The ball of the thumb is the palm's flesh, and gives; half of it the web's.)
        let soft = if self.turn > 0.0 { THUMB_FIRM[j] } else { 1.0 };
        let flesh = self.finger.flesh[j].map(|f| f * soft);
        let gaps = flesh.iter().enumerate().map(|(k, flesh)| {
            let along = d * self.long(j) * ((k + 1) as f32 / STATIONS as f32);
            let bone = self.plane.flat(at + along - self.middle);
            let skin = bone + self.plane.flat(pad * *flesh);
            // (The palm's skin is where the haft touches it: a fingertip stops there.)
            let palm = if self.turn < 0.0 && bone.x < first - self.long(0) * 0.4 {
                self.radius - bone.y
            } else {
                f32::MAX
            };
            // (The tip is as thick on its nail's side.)
            let back = if j == JOINTS - 1 && k + 2 >= STATIONS {
                bone - self.plane.flat(pad * *flesh)
            } else {
                bone
            };
            (skin.length().min(back.length()) - self.radius).min(palm)
        });
        gaps.fold(f32::MAX, f32::min)
    }

    /// The farthest bone `j` goes from `from`, `least` at the least, before it touches.
    fn touch(&self, j: usize, at: Vec3, from: f32, least: f32) -> f32 {
        let clear = |bend: f32| self.gap(j, at, from + self.turn * bend) >= 0.0;
        let most = self.gives[j];
        // (A joint may start in the haft's way, and bend clear of it.)
        let mut bend = least;
        while bend < most && !clear(bend) {
            bend += STEP;
        }
        if bend >= most {
            return least;
        }
        while bend < most && clear((bend + STEP).min(most)) {
            bend = (bend + STEP).min(most);
        }
        let (mut bend, mut over) = (bend, (bend + STEP).min(most));
        for _ in 0..HALVES {
            let half = (bend + over) * 0.5;
            if clear(half) {
                bend = half;
            } else {
                over = half;
            }
        }
        bend
    }

    /// Joint after joint until each touches, and the first two let go again as far as brings
    /// the last bone's skin nearest to the haft.
    fn close(&self, start: f32) -> Bend {
        let mut best = (f32::MAX, [0.0; JOINTS], 0.0);
        let first = self.touch(0, self.finger.at[0], start, 0.0);
        // (In the haft is worse than off it.)
        let off = |gap: f32| gap.max(-4.0 * gap);
        for back in LET_GO {
            let a = start + self.turn * (first - back).max(0.0);
            let at = self.finger.at[0];
            let in_it = off(self.gap(0, at, a).min(0.0));
            let at = at + self.plane.dir(a, self.lean(0, at)) * self.long(0);
            let second = self.touch(1, at, a, 0.0);
            for ease in LET_GO {
                let b = a + self.turn * (second - ease).max(0.0);
                let in_it = in_it + off(self.gap(1, at, b).min(0.0));
                let at = at + self.plane.dir(b, self.lean(1, at)) * self.long(1);
                let c = b + self.turn * self.touch(2, at, b, 0.0);
                let gap = self.gap(2, at, c);
                // (A pad laid on it is better than a tip that points into it; and the tighter
                // hand of two alike.)
                let tip = at + self.plane.dir(c, self.lean(2, at)) * self.long(2);
                let to_haft = -self.plane.flat(tip - self.middle).normalize_or_zero();
                let aims = self
                    .plane
                    .flat(self.plane.dir(c, 0.0))
                    .dot(to_haft)
                    .max(0.0);
                let cost = in_it + off(gap) + AIMS * aims + (back + ease) * 0.004 * CM;
                if cost < best.0 {
                    best = (cost, [a, b, c], gap);
                }
            }
        }
        let mut at = self.finger.at[0];
        let lean = std::array::from_fn(|j| {
            let lean = self.lean(j, at);
            at += self.plane.dir(best.1[j], lean) * self.long(j);
            lean
        });
        Bend {
            deg: best.1,
            lean,
            gap: best.2,
        }
    }
}

impl Hand {
    /// The thumb brought up from its root until its tip is level with it.
    fn open(&self) -> Bent {
        let mut bent = STRAIGHT;
        if let Some([thumb, ..]) = &self.fingers {
            let line = thumb.at[JOINTS] - thumb.at[0];
            let level = line.with_z(0.0).normalize_or(line.normalize_or(Vec3::X));
            bent[0] = Quat::from_rotation_arc(line.normalize_or(level), level);
        }
        bent
    }
}

impl Finger {
    fn turned(&self, thumb: bool, plane: &Plane, turn: f32, bend: Bend) -> [Mat3; JOINTS] {
        std::array::from_fn(|j| {
            let line = self.at[j + 1] - self.at[j];
            let rest = pad_at_rest(usize::from(!thumb), self.at[j], line.normalize());
            let pad = plane.dir(bend.deg[j] + 90.0 * turn, 0.0);
            frame(plane.dir(bend.deg[j], bend.lean[j]), pad) * frame(line, rest).transpose()
        })
    }

    /// Over the haft, down behind it and back under it.
    fn close(&self, plane: &Plane, middle: Vec3, radius: f32) -> [Mat3; JOINTS] {
        let closing = Closing {
            finger: self,
            plane,
            middle,
            radius,
            turn: -1.0,
            gives: FINGER_GIVES,
            beside: None,
        };
        self.turned(false, plane, -1.0, closing.close(0.0))
    }

    /// The thumb: from the wrist's side, under the haft and up before it, ending `beside` so
    /// far along the haft; and how far off it its tip is left.
    fn oppose(
        &self,
        plane: &Plane,
        middle: Vec3,
        radius: f32,
        beside: f32,
    ) -> ([Mat3; JOINTS], f32) {
        let closing = Closing {
            finger: self,
            plane,
            middle,
            radius,
            turn: 1.0,
            gives: THUMB_GIVES,
            beside: Some(beside),
        };
        let bend = closing.close(THUMB_ROOT.0);
        (self.turned(true, plane, 1.0, bend), bend.gap)
    }
}

impl Hands {
    /// `vertices` gives each vertex's place in the T-pose, its bones and their weights.
    pub fn of_mesh<I>(pivots: &[Vec3; BONES], mask: u64, vertices: impl Fn() -> I) -> Hands
    where
        I: Iterator<Item = (Vec3, [u8; 4], [f32; 4])>,
    {
        let hand = |side| Hand::of_mesh(side, pivots, mask, vertices());
        let (right, left) = (hand(Side::Right), hand(Side::Left));
        let numbers = right.numbers().chain(left.numbers());
        // (FNV-1a over the bits.)
        let key = numbers.fold(0xcbf2_9ce4_8422_2325u64, |h, n| {
            (h ^ u64::from(n.to_bits())).wrapping_mul(0x0100_0000_01b3)
        });
        Hands { right, left, key }
    }

    /// `of_mesh`, of an ingested model.
    pub fn of_model(model: &crate::Model) -> Hands {
        Hands::of_mesh(&model.pivots.map(Vec3::from), model.bone_mask, || {
            (0..model.vertices.len()).map(|i| {
                let v = &model.vertices[i];
                (
                    model.position(i),
                    v.joints,
                    v.weights.map(|w| w as f32 / 255.0),
                )
            })
        })
    }

    fn of(&self, side: Side) -> &Hand {
        match side {
            Side::Right => &self.right,
            Side::Left => &self.left,
        }
    }

    /// Whether the body has fingers to bend.
    pub fn fingers(&self, side: Side) -> bool {
        self.of(side).fingers.is_some()
    }

    /// THE one place that knows how deep the palm is: from the palm's pivot, which is inside
    /// the hand, to the middle of a haft of `radius` lying on the palm, in the hand bone's
    /// space.
    pub fn seat(&self, side: Side, radius: f32) -> Vec3 {
        Vec3::NEG_Z * self.of(side).seat(radius)
    }

    /// Where what a hand holds is drawn, in the pose `skin`: `pose::prop_attach` or
    /// `prop_attach_left`, and out of the flesh when it is a haft (`radius`). What hangs from
    /// the arm (a shield, a book on it) has none, and stays at the pivot. Every picture of a
    /// thing in a hand comes by here: the game's, the screens' before it, the tools'.
    pub fn attach(
        &self,
        side: Side,
        radius: Option<f32>,
        pivots: &[Vec3; BONES],
        skin: &[Mat4; BONES],
    ) -> Mat4 {
        let at = match side {
            Side::Right => prop_attach(pivots, skin),
            Side::Left => prop_attach_left(pivots, skin),
        };
        radius.map_or(at, |r| self.seated(side, r, skin, at))
    }

    /// `attach`, a place at the palm's pivot, moved out of the flesh to the seat of a haft of
    /// `radius`; `skin` is the pose the body is in.
    pub fn seated(&self, side: Side, radius: f32, skin: &[Mat4; BONES], attach: Mat4) -> Mat4 {
        let by = skin[side.hand()].transform_vector3(self.seat(side, radius));
        Mat4::from_translation(by) * attach
    }

    /// A hand of this body in `shape`, a haft lying as the grip has it.
    pub fn bent(&self, side: Side, shape: HandShape) -> Bent {
        let round = |radius| self.round(side, side.haft(), radius);
        match shape {
            HandShape::Open => self.of(side).open(),
            HandShape::Relaxed => {
                let round = round(RELAXED_ON);
                std::array::from_fn(|k| Quat::IDENTITY.lerp(round[k], RELAXED[k / JOINTS]))
            }
            HandShape::Fist => self.of(side).round(side, side.haft(), FIST, true),
            HandShape::Round { radius } => round(radius),
        }
    }

    /// A hand closed round a haft of `radius` whose business end points `along` in the hand
    /// bone's space (for a weapon that lies another way than the grip's).
    pub fn round(&self, side: Side, along: Vec3, radius: f32) -> Bent {
        self.of(side).round(side, along, radius, false)
    }
}

/// The shapes solved so far: a body's hand is closed round a haft once (half a millisecond),
/// whoever wears the body and however often it is drawn.
#[derive(Default)]
pub struct Solved(Vec<(u64, Side, HandShape, Bent)>);

impl Solved {
    /// More than every body of a full place with every weapon; then it starts anew.
    const MOST: usize = 1024;

    fn bent(&mut self, hands: &Hands, side: Side, shape: HandShape) -> Bent {
        let known = |k: &&(u64, Side, HandShape, Bent)| (k.0, k.1, k.2) == (hands.key, side, shape);
        if let Some(k) = self.0.iter().find(known) {
            return k.3;
        }
        if self.0.len() >= Self::MOST {
            self.0.clear();
        }
        let bent = hands.bent(side, shape);
        self.0.push((hands.key, side, shape, bent));
        bent
    }
}

/// A body's two hands in motion: what shape each is in, and on its way to.
#[derive(Clone, Copy, Debug)]
pub struct Shapes {
    shape: [Option<HandShape>; 2],
    from: [Bent; 2],
    to: [Bent; 2],
    left: [f32; 2],
    of: Option<u64>,
}

impl Default for Shapes {
    fn default() -> Self {
        Shapes {
            shape: [None; 2],
            from: [STRAIGHT; 2],
            to: [STRAIGHT; 2],
            left: [0.0; 2],
            of: None,
        }
    }
}

impl Shapes {
    /// `dt` seconds on, the right and the left hand wanting `shapes`: over `pose`, whatever
    /// made it.
    pub fn lay(
        &mut self,
        solved: &mut Solved,
        hands: &Hands,
        shapes: [HandShape; 2],
        dt: f32,
        pose: &mut Pose,
    ) {
        if self.of != Some(hands.key) {
            *self = Shapes {
                of: Some(hands.key),
                ..Shapes::default()
            };
        }
        for (i, side) in Side::BOTH.into_iter().enumerate() {
            if !hands.fingers(side) {
                continue;
            }
            if self.shape[i] != Some(shapes[i]) {
                self.from[i] = self.now(i);
                self.to[i] = solved.bent(hands, side, shapes[i]);
                // (A body first seen is in its shape already.)
                self.left[i] = if self.shape[i].is_some() { 1.0 } else { 0.0 };
                self.shape[i] = Some(shapes[i]);
            }
            self.left[i] = (self.left[i] - dt / BLEND_SECS).max(0.0);
            pose.rot[side.fingers()..side.fingers() + HAND_BONES].copy_from_slice(&self.now(i));
        }
    }

    fn now(&self, i: usize) -> Bent {
        let t = 1.0 - self.left[i];
        if t >= 1.0 {
            return self.to[i];
        }
        std::array::from_fn(|k| self.from[i][k].lerp(self.to[i][k], t))
    }
}

/// `pose` with its hands in `shapes`, right and left: a still.
pub fn shaped(hands: &Hands, shapes: [HandShape; 2], pose: Pose) -> Pose {
    shaped_with(&mut Solved::default(), hands, shapes, pose)
}

/// `shaped`, of one still after another.
pub fn shaped_with(
    solved: &mut Solved,
    hands: &Hands,
    shapes: [HandShape; 2],
    mut pose: Pose,
) -> Pose {
    Shapes::default().lay(solved, hands, shapes, 0.0, &mut pose);
    pose
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mannequin::{self, MeshData, Shape as Figure};
    use crate::rig::{ALL_BONES, BODY_BONES, FINGER_BONES};
    use gm_core::vocab::ArchetypeFrame;

    /// The mannequin with a skin on its fingers: a vertex under each bone, a tip.
    fn handed() -> MeshData {
        let mut mesh = mannequin::build(ArchetypeFrame::Striker, &Figure::MANNEQUIN);
        for side in Side::BOTH {
            for f in 0..FINGERS {
                let at = |j: usize| mesh.pivots[side.fingers() + f * JOINTS + j];
                let tip = at(2) + (at(2) - at(1));
                let ends = [at(0), at(1), at(2), tip];
                for j in 0..JOINTS {
                    for k in 1..=8 {
                        let p = ends[j].lerp(ends[j + 1], k as f32 / 8.0);
                        mesh.positions.push(p + Vec3::NEG_Z * 0.7 * CM);
                        mesh.normals.push(Vec3::NEG_Z);
                        mesh.uvs.push([0.0; 2]);
                        let bone = (side.fingers() + f * JOINTS + j) as u8;
                        mesh.joints.push([bone, 0, 0, 0]);
                        mesh.weights.push([1.0, 0.0, 0.0, 0.0]);
                    }
                }
            }
        }
        mesh
    }

    fn hands(mesh: &MeshData) -> Hands {
        Hands::of_mesh(&mesh.pivots, mesh.bone_mask, || mesh.weighed())
    }

    #[test]
    fn a_haft_lies_on_the_palm_and_a_thicker_one_further_out() {
        let mesh = handed();
        let hands = hands(&mesh);
        for side in Side::BOTH {
            let seat = |cm: f32| hands.seat(side, cm * CM);
            let deep = seat(1.0);
            assert_eq!((deep.x, deep.y), (0.0, 0.0), "straight out of the palm");
            assert!(deep.z < -CM, "{deep}");
            assert!(seat(2.0).z < deep.z && seat(4.0).z < seat(2.0).z);
            // What is on the arm stays at the pivot; a haft moves by its seat, and only that.
            let skin = crate::skin_matrices(&mesh.pivots, mesh.bone_mask, &Pose::REST);
            let at = |r| hands.attach(side, r, &mesh.pivots, &skin);
            let moved = at(Some(CM)).w_axis - at(None).w_axis;
            assert!((moved.truncate() - deep).length() < 1e-4);
            assert_eq!(at(Some(CM)).x_axis, at(None).x_axis);
        }
    }

    #[test]
    fn the_shapes_bend_the_fingers_and_nothing_else() {
        let mesh = handed();
        let hands = hands(&mesh);
        assert!(hands.fingers(Side::Right) && hands.fingers(Side::Left));
        let bends = |shape| {
            let p = shaped(&hands, [shape; 2], Pose::REST);
            assert_eq!(p.rot[..BODY_BONES], Pose::REST.rot[..BODY_BONES]);
            let turned = p.rot[BODY_BONES..].iter().map(|q| q.to_axis_angle().1);
            turned.sum::<f32>()
        };
        // Open, the thumb alone moves: up beside the fingers.
        let open = shaped(&hands, [HandShape::Open; 2], Pose::REST);
        for b in BODY_BONES..BONES {
            let still = open.rot[b].angle_between(Quat::IDENTITY) < 1e-3;
            assert!(still || b == bone::FINGERS_R || b == bone::FINGERS_L, "{b}");
        }
        let skin = crate::pose::skin_matrices(&mesh.pivots, mesh.bone_mask, &open);
        for side in Side::BOTH {
            let [root, tip] = [0, JOINTS].map(|j| {
                let thumb = hands.of(side).fingers.unwrap()[0].at[j];
                let palm = mesh.pivots[side.palm()];
                skin[side.fingers()].transform_point3(palm + thumb).z
            });
            assert!((root - tip).abs() < 0.05, "{side:?}: {root} {tip}");
        }
        let relaxed = bends(HandShape::Relaxed);
        let round = bends(HandShape::Round { radius: 2.0 * CM });
        assert!(relaxed > 1.0 && relaxed < 0.6 * round, "{relaxed} {round}");
        assert!(bends(HandShape::Round { radius: 4.0 * CM }) < round);
        assert!(bends(HandShape::Fist) > 1.0);
        // The left is the right in a mirror.
        for shape in [
            HandShape::Relaxed,
            HandShape::Fist,
            HandShape::Round { radius: CM },
        ] {
            let (r, l) = (
                hands.bent(Side::Right, shape),
                hands.bent(Side::Left, shape),
            );
            for (k, (r, l)) in r.iter().zip(&l).enumerate() {
                let mirror = Quat::from_xyzw(-l.x, l.y, -l.z, l.w);
                assert!(r.dot(mirror).abs() > 0.999, "{shape:?} {k}: {r} {l}");
            }
        }
    }

    #[test]
    fn a_hand_closes_over_a_few_frames_and_a_new_body_has_it_closed() {
        let mesh = handed();
        let hands = hands(&mesh);
        let first = Side::Right.fingers() + JOINTS;
        let mut other = hands;
        other.key ^= 1;
        let (mut shapes, mut solved) = (Shapes::default(), Solved::default());
        let mut at = |body: usize, shape: HandShape, dt: f32| {
            let mut p = Pose::REST;
            let hands = if body == 1 { &hands } else { &other };
            shapes.lay(&mut solved, hands, [shape; 2], dt, &mut p);
            p.rot[first].to_axis_angle().1
        };
        let grips = HandShape::Round { radius: HAFT };
        let relaxed = at(1, HandShape::Relaxed, 0.016);
        let (soon, later) = (at(1, grips, 0.016), at(1, grips, 0.03));
        let closed = at(1, grips, 1.0);
        assert!(relaxed < soon && soon < later && later < closed);
        assert!((at(2, grips, 0.0) - closed).abs() < 1e-4);
    }

    #[test]
    fn a_body_without_fingers_is_left_alone() {
        let mesh = mannequin::build(ArchetypeFrame::Colossus, &Figure::MANNEQUIN);
        let hands = hands(&mesh);
        assert_eq!(mesh.bone_mask & FINGER_BONES, ALL_BONES & FINGER_BONES);
        assert!(!hands.fingers(Side::Right), "bones, and no skin on them");
        let p = shaped(&hands, [HandShape::Fist; 2], Pose::REST);
        assert_eq!(p, Pose::REST);
        assert!(hands.seat(Side::Right, HAFT).z < 0.0, "its palm is a palm");
    }
}
