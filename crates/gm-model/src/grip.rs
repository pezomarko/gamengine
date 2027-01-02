//! How a body holds what it holds (LOOK.md 6.3, EQUIPMENT.md 5.3): one row a prop, the
//! same for every body.
//!
//! **A prop's model is made to one convention** (CONTENT.md 3.1): its grip at the origin,
//! its haft along +X towards the business end (a blade's point, an axe's head, a muzzle, a
//! bow's upper limb), its edge towards +Y (a gun's sights, a bow's string), its flat across
//! Z. [`off_convention`] says what a built prop breaks of it.
//!
//! **A row** ([`Grip`], `grips.toml`): which hand is the weapon's own, how the convention's
//! axes lie in the fist (`turn`, `roll`), where the palm sits along the haft and how thick
//! the haft is there, the second hand's point with its thickness, and the hold's
//! **stance**: where the weapon is carried while the body does nothing with it.
//!
//! **Solved on each body.** Everything is measured from the body's own palm pivots and
//! shoulders, in lengths of its own arm: the stance places the weapon before the chest and
//! the arm is bent to it ([`carry`]), and the second hand is brought to its point on the
//! haft by its own reach ([`second_hand`]), whatever the rest of the body plays. A new body
//! needs no row; a new weapon needs one, and a model in the convention. Where a haft lies
//! on a palm is the hands' own measure ([`crate::hand::Hands::seat`]); it enters here in
//! one place, [`Rig::seat`].

use glam::{Mat3, Mat4, Quat, Vec3};
use gm_core::sim::anim;

use crate::blow::{Flesh, Kick, Outline};
use crate::format::Model;
use crate::hand::{Hands, Side};
use crate::pose::{Pose, grip_left, grip_right, skin_matrices};
use crate::rig::{BONES, bone};
use crate::stow::Lay;

/// The states a stance is held in unless its row says otherwise: standing, striding, in
/// the air, dashing. Whatever the legs play under them, the arms are the stance's.
pub const CARRIED: u32 = 1 << anim::IDLE | 1 << anim::RUN | 1 << anim::AIR | 1 << anim::DASH;

/// A body as the solver needs it: its pivots at rest, the bones it has, and its trunk's
/// hull.
#[derive(Clone, Copy, Debug)]
pub struct Rig<'a> {
    pub pivots: &'a [Vec3; BONES],
    pub mask: u64,
    pub hull: Hull,
    /// Its hands' measures (MODELS.md 9.2): where a haft is seated on a palm. Nothing for
    /// a body they are not known of (a haft is then at the palm's pivot).
    pub hands: Option<Hands>,
}

impl Rig<'_> {
    /// Half the breadth of the shoulders (joint to joint) in lengths of the arm, shoulder
    /// to palm: by so much a stance of one hand and one of two are measured apart.
    pub fn shoulder(&self) -> f32 {
        let p = self.pivots;
        let arm = (p[bone::FOREARM_R] - p[bone::UPPER_ARM_R]).length()
            + (p[bone::HAND_R] - p[bone::FOREARM_R]).length()
            + (p[bone::PROP_R] - p[bone::HAND_R]).length();
        p[bone::UPPER_ARM_R].y.abs() / arm.max(1e-3)
    }

    /// How far out of a palm's pivot a haft of `radius` is seated, in the hand bone's space
    /// (`Hands::seat`): the one place that offset enters here. The prop's attachment and
    /// the second hand's reach both go through it. Nothing for what has no haft (a
    /// radius of nothing: what hangs from the arm).
    pub fn seat(&self, left: bool, radius: f32) -> Vec3 {
        let side = if left { Side::Left } else { Side::Right };
        match self.hands {
            Some(hands) if radius > 0.0 => hands.seat(side, radius),
            _ => Vec3::ZERO,
        }
    }
}

/// How far a body's trunk stands out of its skeleton, at rest, in units: its skin before
/// the line of its shoulders' joints, and its half-breadth (its shoulders' plates with
/// it). Measured from the body's own mesh ([`Hull::of_model`]); nothing where it is not
/// known (a stance is then placed by the arm alone).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hull {
    pub front: f32,
    pub side: f32,
    /// Its head and its trunk as what a held thing keeps out of ([`crate::blow::keep_clear`]).
    pub flesh: Flesh,
}

/// A trunk of a body of ordinary build stands so far before its shoulders, in lengths of
/// its arm, and is so broad, in breadths of its shoulders' joints: what a stance's
/// numbers are written for. A broader body holds its weapon further out by the rest.
const HULL_FRONT: f32 = 0.36;
const HULL_SIDE: f32 = 1.2;

impl Hull {
    /// The hull of a mesh: over the vertices that hang on the hips, the spine or the
    /// chest, each with its bones and their weights.
    pub fn of_mesh<I>(pivots: &[Vec3; BONES], vertices: I) -> Hull
    where
        I: Iterator<Item = (Vec3, [u8; 4], [f32; 4])>,
    {
        let shoulders = (pivots[bone::UPPER_ARM_L].x + pivots[bone::UPPER_ARM_R].x) * 0.5;
        let vertices: Vec<(Vec3, [u8; 4], [f32; 4])> = vertices.collect();
        let chief = |w: &[f32; 4]| (0..4).max_by(|a, b| w[*a].total_cmp(&w[*b])).unwrap_or(0);
        let mut hull = Hull {
            flesh: Flesh::of_mesh(
                pivots,
                vertices.iter().map(|(p, j, w)| (*p, j[chief(w)] as usize)),
            ),
            ..Hull::default()
        };
        for (p, j, w) in vertices {
            let k = (0..4).max_by(|a, b| w[*a].total_cmp(&w[*b])).unwrap_or(0);
            if matches!(j[k] as usize, bone::HIPS | bone::SPINE | bone::CHEST) {
                hull.front = hull.front.max(p.x - shoulders);
                hull.side = hull.side.max(p.y.abs());
            }
        }
        hull
    }

    pub fn of_model(model: &Model) -> Hull {
        let pivots = model.pivots.map(Vec3::from);
        Hull::of_mesh(
            &pivots,
            (0..model.vertices.len()).map(|i| {
                let v = &model.vertices[i];
                (
                    model.position(i),
                    v.joints,
                    v.weights.map(|w| f32::from(w) / 255.0),
                )
            }),
        )
    }

    /// How much further forward and outward than a body of ordinary build this one holds
    /// what it carries, for an arm of `length` and shoulders `broad` apart from the middle.
    fn beyond(&self, length: f32, broad: f32) -> Vec3 {
        // (What is broad at the shoulders stands before them too: plates.)
        let side = (self.side - HULL_SIDE * broad).max(0.0);
        let front = (self.front - HULL_FRONT * length).max(0.0);
        Vec3::new(front.max(side * 0.8), side, 0.0)
    }
}

/// Where a hold's weapon is while nothing is done with it. Directions are (forward,
/// outward, up) in the body's own frame (where it faces, its own up: not its trunk's, which
/// leans and turns in a stride), outward being away from the body's middle on the side of
/// the hand that holds; lengths are the holding arm's own (shoulder to palm).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stance {
    /// The palm, from the shoulder of the holding arm; in a stance of two hands, from the
    /// middle of the two shoulders.
    pub at: Vec3,
    /// Where the haft (+X of the prop) points.
    pub to: Vec3,
    /// Where the edge (+Y of the prop) points; zero leaves the weapon turned about its
    /// haft as the wrist finds easiest.
    pub edge: Vec3,
    /// The states it is held in (bits by `gm_core::sim::anim`).
    pub states: u32,
    /// The second hand is on the haft in it.
    pub two: bool,
    /// The trunk turned in it, degrees: the shoulder of the hand that holds drawn back
    /// and the other brought forward, the head left looking ahead. What is aimed in two
    /// hands is shouldered so; with shoulders square its fore-end is out of reach.
    pub turn: f32,
}

/// The second hand's point on a weapon held in two.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Second {
    /// Along the haft from the palm of the first hand, units (towards the business end).
    /// Where the hold spreads the hands by the body's measure (`apart`), the furthest a
    /// hand may hold: below the head.
    pub at: f32,
    /// Off the haft's axis towards the edge, units: the fore-end under a barrel.
    pub off: f32,
    /// The haft's radius there, units.
    pub radius: f32,
    /// The states of a clip in which the second hand is on it (out of the stance).
    pub states: u32,
    /// How far from the first hand the second is carried, in breadths of the body's own
    /// shoulders (joint to joint), and no further than `at`: a long haft with a heavy head
    /// is carried with the hands apart. Nothing: at `at`, whatever the body (a hilt).
    pub apart: f32,
    /// Which way the second hand lies on the haft.
    pub palm: Palm,
    /// The share of that spacing that is left when the leading hand has slid down to the
    /// rear one, as it does in a blow (1: it does not slide).
    pub slide: f32,
}

/// Which way the second hand lies on a haft the first hand holds with its thumb to the
/// business end and its palm over the haft (as a fist does that carries a bar before it).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Palm {
    /// As that arm reaches it nearest.
    #[default]
    Nearest,
    /// Turned the other way than the first hand: its thumb to the business end too, so
    /// that where the first hand's palm is over the haft, its own is under it and its
    /// fingers close up round it. How a felling axe or a sledge is carried. (Where the
    /// hand is carried: slid down to the first hand in a blow, it holds as it reaches.)
    Under,
    /// As the first hand: its palm over the haft too, the two thumbs facing.
    Over,
    /// Brought round beneath it, against the side away from the edge: the hand under the
    /// fore-end of what is aimed, its sights clear.
    Beneath,
}

impl Second {
    /// A point at a fixed place, as a hilt's or a fore-end's.
    pub const fn fixed(at: f32, off: f32, radius: f32, states: u32) -> Second {
        Second {
            at,
            off,
            radius,
            states,
            apart: 0.0,
            palm: Palm::Nearest,
            slide: 1.0,
        }
    }

    /// How far along the haft from the first hand the second holds on this body: its
    /// row's place, or the body's own shoulders' breadth times `apart` where the hold
    /// spreads the hands (no further than the row's place); nearer by the hold's `slide`
    /// when the hand has `slid` down (0 to 1).
    pub fn along(&self, rig: &Rig, slid: f32) -> f32 {
        if self.apart <= 0.0 {
            return self.at;
        }
        let p = rig.pivots;
        let broad = (p[bone::UPPER_ARM_L] - p[bone::UPPER_ARM_R]).length();
        let wide = (self.apart * broad).min(self.at.abs()).copysign(self.at);
        wide * (1.0 - slid.clamp(0.0, 1.0) * (1.0 - self.slide.clamp(0.0, 1.0)))
    }
}

/// How far round the haft a palm is brought beneath it from where the forearm lays it
/// ([`Palm::Beneath`]), degrees: half the way, as far as a wrist follows.
const BENEATH: f32 = 45.0;

impl Stance {
    /// How a weapon is held up into the view by a hold without a row for it: the haft along
    /// the look and a little up, the forearm coming to it from below and outside, its elbow
    /// under the frame's edge.
    pub const VIEW: Stance = Stance {
        at: Vec3::new(0.55, -0.22, 0.55),
        to: Vec3::new(0.95, -0.06, 0.22),
        edge: Vec3::ZERO,
        states: 0,
        two: false,
        turn: 0.0,
    };
}

/// One prop's row.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grip {
    /// The left hand is the weapon's own (a bow): what the right hand "holds" is drawn in
    /// the left.
    pub left: bool,
    /// How the convention's axes lie in the fist, degrees: `turn` about the palm's normal
    /// (0: the haft through the fist, across the forearm; 90: the haft along the
    /// knuckles, a gun's bore over the fist that holds its stock), then `roll` about the
    /// haft (0: the edge to the knuckles).
    pub turn: f32,
    pub roll: f32,
    /// Where the palm sits along the haft from the model's origin, units; and `drop`, how
    /// far off the haft's axis towards the edge (a stock's handle under its bore).
    pub palm: f32,
    pub drop: f32,
    /// The radius of what the fist closes round, units.
    pub radius: f32,
    pub second: Option<Second>,
    /// Where it is while nothing is done with it, and where it is held to guard: each in
    /// its own states.
    pub stance: Option<Stance>,
    pub guard: Option<Stance>,
    /// How it is held up into the first person's view (LOOK.md 6.4): a stance in the same
    /// terms, of which only the arm's bend and the weapon's lay are read ([`in_view`]).
    /// [`Stance::VIEW`] for a hold that says nothing.
    pub view: Option<Stance>,
    /// What a shot does to its stance (what is aimed; nothing otherwise).
    pub kick: Kick,
    /// Its shape along its haft, measured from its model when the bundle is built: what
    /// keeps out of its holder ([`crate::blow::keep_clear`]). Not a row's to write.
    pub outline: Outline,
    /// How it lies when it is put away (LOOK.md 6.7).
    pub back: Lay,
}

/// The states a guard's stance is held in unless its row says otherwise.
pub const GUARDED: u32 = 1 << anim::GUARD | 1 << anim::PARRY;

impl Default for Grip {
    fn default() -> Grip {
        Grip::PLAIN
    }
}

pub(crate) struct Arm {
    pub(crate) clavicle: usize,
    pub(crate) upper: usize,
    pub(crate) fore: usize,
    pub(crate) hand: usize,
    pub(crate) prop: usize,
    /// +1 for the left arm, −1 for the right: which way along Y is outward.
    pub(crate) out: f32,
}

const fn arm(left: bool) -> Arm {
    if left {
        Arm {
            clavicle: bone::CLAVICLE_L,
            upper: bone::UPPER_ARM_L,
            fore: bone::FOREARM_L,
            hand: bone::HAND_L,
            prop: bone::PROP_L,
            out: 1.0,
        }
    } else {
        Arm {
            clavicle: bone::CLAVICLE_R,
            upper: bone::UPPER_ARM_R,
            fore: bone::FOREARM_R,
            hand: bone::HAND_R,
            prop: bone::PROP_R,
            out: -1.0,
        }
    }
}

impl Grip {
    /// The grip before there were rows: a haft through the fist, the palm at the origin.
    pub const PLAIN: Grip = Grip {
        left: false,
        turn: 0.0,
        roll: 0.0,
        palm: 0.0,
        drop: 0.0,
        radius: 0.6,
        second: None,
        stance: None,
        guard: None,
        view: None,
        kick: Kick {
            back: 0.0,
            up: 0.0,
            secs: 0.0,
        },
        outline: Outline {
            lo: 0.0,
            hi: 0.0,
            spans: [[0.0; 3]; crate::blow::SPANS],
        },
        back: Lay::SLUNG,
    };

    /// Which hand holds it: the left for what is worn in the off hand, and for a weapon
    /// whose own hand is the left.
    pub fn hand(&self, off: bool) -> bool {
        off || self.left
    }

    /// The prop's axes in the fist's: the fist's are the plain grip's (X out of the thumb's
    /// side, Y to the knuckles).
    fn lay(&self) -> Quat {
        Quat::from_rotation_z(self.turn.to_radians())
            * Quat::from_rotation_x(self.roll.to_radians())
    }

    /// The prop in the space of the hand's `prop` bone.
    pub fn in_hand(&self, left: bool) -> Mat4 {
        let fist = if left { grip_left() } else { grip_right() };
        fist * Mat4::from_quat(self.lay())
            * Mat4::from_translation(Vec3::new(-self.palm, -self.drop, 0.0))
    }

    /// Where the prop is drawn (LOOK.md 6.3) on a body in the pose `skin`: the skinning
    /// matrix of the hand's prop bone, the translation to that bone's pivot, the row's lay,
    /// and out of the palm's flesh by the haft's seat.
    pub fn attach(&self, left: bool, rig: &Rig, skin: &[Mat4; BONES]) -> Mat4 {
        let arm = arm(left);
        let seat = skin[arm.hand].transform_vector3(rig.seat(left, self.radius));
        Mat4::from_translation(seat)
            * skin[arm.prop]
            * Mat4::from_translation(rig.pivots[arm.prop])
            * self.in_hand(left)
    }

    /// Whether the second hand is on the haft in `state` (in the state's stance when
    /// `carried`: when the stance is laid).
    pub fn two_handed(&self, state: u8, carried: bool) -> bool {
        let bit = 1u32.checked_shl(state as u32).unwrap_or(0);
        match (self.second, self.stance_in(state)) {
            (Some(_), Some(s)) if carried => s.two,
            (Some(second), _) => second.states & bit != 0,
            _ => false,
        }
    }

    /// The stance held in `state`: the carry's or the guard's, if either is.
    pub fn stance_in(&self, state: u8) -> Option<Stance> {
        let bit = 1u32.checked_shl(state as u32).unwrap_or(0);
        [self.stance, self.guard]
            .into_iter()
            .flatten()
            .find(|s| s.states & bit != 0)
    }

    /// Whether a stance is held in `state`.
    pub fn carried(&self, state: u8) -> bool {
        self.stance_in(state).is_some()
    }
}

pub(crate) fn turn_of(m: &Mat4) -> Quat {
    Quat::from_mat3(&Mat3::from_mat4(*m)).normalize()
}

/// The turn that takes the direction `from` with its side `from_side` to `to` with `to_side`.
fn turn(from: Vec3, from_side: Vec3, to: Vec3, to_side: Vec3) -> Quat {
    let axes = |along: Vec3, side: Vec3| {
        let x = along.normalize_or(Vec3::X);
        let y = (side - x * side.dot(x)).normalize_or(x.any_orthonormal_vector());
        Mat3::from_cols(x, y, x.cross(y))
    };
    Quat::from_mat3(&(axes(to, to_side) * axes(from, from_side).transpose())).normalize()
}

/// The turn about `axis` that brings `now` nearest `want`, both seen along the axis.
fn roll_to(axis: Vec3, now: Vec3, want: Vec3) -> Quat {
    let flat = |v: Vec3| v - axis * v.dot(axis);
    let (a, b) = (flat(now), flat(want));
    if a.length_squared() < 1e-6 || b.length_squared() < 1e-6 {
        return Quat::IDENTITY;
    }
    Quat::from_axis_angle(axis, axis.dot(a.cross(b)).atan2(a.dot(b)))
}

/// The part of `q` that turns about `axis`, in radians.
fn twist_about(q: Quat, axis: Vec3) -> f32 {
    let along = Vec3::new(q.x, q.y, q.z).dot(axis);
    let angle = 2.0 * along.atan2(q.w);
    (angle + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}

/// An arm as it stands in a pose.
pub(crate) struct Limb {
    pub(crate) arm: Arm,
    pub(crate) shoulder: Vec3,
    /// The turn of what the upper arm hangs from, and the chest's.
    root: Quat,
    chest: Quat,
    /// The two bones' lengths, and the palm's pivot from the wrist's in the hand's space.
    upper: f32,
    fore: f32,
    pub(crate) palm: Vec3,
    /// The wrist and the hand's turn as the pose has them.
    pub(crate) wrist: Vec3,
    pub(crate) hand: Quat,
}

impl Limb {
    pub(crate) fn of(rig: &Rig, pose: &Pose, left: bool) -> Limb {
        let arm = arm(left);
        let p = rig.pivots;
        let skin = skin_matrices(p, rig.mask, pose);
        Limb {
            shoulder: skin[arm.upper].transform_point3(p[arm.upper]),
            root: turn_of(&skin[arm.clavicle]),
            chest: turn_of(&skin[bone::CHEST]),
            upper: (p[arm.fore] - p[arm.upper]).length().max(1e-3),
            fore: (p[arm.hand] - p[arm.fore]).length().max(1e-3),
            palm: p[arm.prop] - p[arm.hand],
            wrist: skin[arm.hand].transform_point3(p[arm.hand]),
            hand: turn_of(&skin[arm.prop]),
            arm,
        }
    }

    /// The arm's whole length: shoulder to palm.
    pub(crate) fn length(&self) -> f32 {
        self.upper + self.fore + self.palm.length()
    }

    /// A direction given as (forward, outward, up), in the body's own frame: where it
    /// faces and its up, whatever its trunk leans and turns to as it strides. What stands
    /// upright stays upright, and what points ahead points ahead.
    pub(crate) fn way(&self, v: Vec3) -> Vec3 {
        Vec3::new(v.x, self.arm.out * v.y, v.z)
    }

    /// The same in the chest's frame: which way an elbow stands out.
    fn by_chest(&self, v: Vec3) -> Vec3 {
        self.chest * self.way(v)
    }

    /// How far the wrist may be from the shoulder: never quite straight (an elbow that
    /// comes back from its end flies), never folded shut.
    fn span(&self) -> (f32, f32) {
        (
            (self.upper - self.fore).abs() + 0.05 * self.fore,
            (self.upper + self.fore) * 0.985,
        )
    }

    /// The arm bent so that the wrist is at `wrist` (what is out of reach is reached for)
    /// and the prop bone turned `hand` in the body's space, `weight` of the way from what
    /// the pose has. The elbow stands out down, back and outward.
    pub(crate) fn bend(&self, rig: &Rig, pose: &mut Pose, wrist: Vec3, hand: Quat, weight: f32) {
        let pole = Vec3::new(-0.45, 0.55, -1.0);
        self.bend_by(rig, pose, wrist, hand, weight, pole);
    }

    /// `bend` with the elbow out towards `pole` (forward, outward, up, of the chest).
    fn bend_by(
        &self,
        rig: &Rig,
        pose: &mut Pose,
        wrist: Vec3,
        hand: Quat,
        weight: f32,
        pole: Vec3,
    ) {
        let (a, p) = (&self.arm, rig.pivots);
        let (least, most) = self.span();
        let reach = wrist - self.shoulder;
        let far = reach.length().clamp(least, most);
        let along = reach.normalize_or(self.way(Vec3::NEG_Z));
        let pole = self.by_chest(pole);
        let side = (pole - along * pole.dot(along)).normalize_or(along.any_orthonormal_vector());
        let near = (self.upper * self.upper - self.fore * self.fore + far * far) / (2.0 * far);
        let high = (self.upper * self.upper - near * near).max(0.0).sqrt();
        let elbow = along * near + side * high;
        // In the T-pose an elbow stands out behind (−X).
        let upper = turn(p[a.fore] - p[a.upper], Vec3::NEG_X, elbow, side);
        let mut fore = turn(
            p[a.hand] - p[a.fore],
            Vec3::NEG_X,
            along * far - elbow,
            side,
        );
        // What the hand is twisted about the forearm, the forearm takes half of, as an
        // arm's two bones do.
        let own = pose.rot[a.prop];
        let whole = (hand * own.inverse()).normalize();
        let axis = (p[a.hand] - p[a.fore]).normalize_or(Vec3::Y);
        let twist = twist_about(fore.inverse() * whole, axis).clamp(-2.6, 2.6);
        fore = (fore * Quat::from_axis_angle(axis, twist * 0.5)).normalize();
        let set = |pose: &mut Pose, b: usize, q: Quat| {
            pose.rot[b] = pose.rot[b].slerp(q.normalize(), weight).normalize();
        };
        set(pose, a.upper, self.root.inverse() * upper);
        set(pose, a.fore, upper.inverse() * fore);
        set(pose, a.hand, fore.inverse() * whole);
    }
}

/// The hold's stance laid over a pose (the arm of the hand that holds; the legs and the other
/// arm keep what they play): the palm brought to its place before the body and the weapon
/// turned as the row says, `weight` of the way. Where the stance is of two hands and the
/// second cannot reach the haft with the shoulders as they are (a broad body, short arms),
/// the trunk is turned further, the other shoulder brought forward, until it can.
pub fn carry(pose: &mut Pose, rig: &Rig, grip: &Grip, stance: &Stance, left: bool, weight: f32) {
    placed(pose, rig, grip, stance, left, (weight, 0.0, false));
}

/// A moment of a blow's path placed as a stance is ([`carry`], whole), with the leading
/// hand `slid` down the haft to the rear one by so much (0 to 1: the path says how far,
/// moment by moment): the reach the trunk is turned for is to where that hand then holds.
/// And the weapon is taken out of its holder where it is placed
/// ([`crate::blow::keep_clear`]), before the reach is judged: the second hand must reach
/// it there, not where it would have gone through the body. (A hold's own stance is not:
/// its numbers were set clear, close to the body, on every body.)
pub fn carry_led(pose: &mut Pose, rig: &Rig, grip: &Grip, stance: &Stance, left: bool, slid: f32) {
    placed(pose, rig, grip, stance, left, (1.0, slid, true));
}

/// The same with the weapon left where its numbers have it, in its holder too: what the pose
/// bench measures against ([`crate::blow::keep_clear`] says of it what a blow is moved by;
/// the game draws none of this).
pub fn carry_unkept(
    pose: &mut Pose,
    rig: &Rig,
    grip: &Grip,
    stance: &Stance,
    left: bool,
    slid: f32,
) {
    placed(pose, rig, grip, stance, left, (1.0, slid, false));
}

fn placed(
    pose: &mut Pose,
    rig: &Rig,
    grip: &Grip,
    stance: &Stance,
    left: bool,
    (weight, slid, clear): (f32, f32, bool),
) {
    if weight <= 0.0 {
        return;
    }
    // The least turn beyond the stance's own at which the second hand reaches: none, or
    // found between none and the most by halving (so that it grows and shrinks smoothly
    // while a path moves the weapon, and does not leap). Where the most is not enough (a
    // broad body, short arms, a place far out), the weapon is held nearer the middle
    // before the chest at that turn, by the least share that is: found the same way.
    let turned = |more: f32, nearer: f32| {
        let mut solved = *pose;
        let held = Stance {
            at: stance
                .at
                .lerp(Vec3::new(NEAR_FRONT, 0.0, stance.at.z), nearer),
            ..*stance
        };
        place(&mut solved, rig, grip, &held, left, stance.turn + more);
        if clear {
            crate::blow::keep_clear(&mut solved, rig, grip, left, 1.0);
        }
        let reached = !stance.two || second_short(&solved, rig, grip, left, None, slid).3 <= 0.0;
        (solved, reached)
    };
    // The least of 0 to `most` at which `tried` reaches; `most` itself where none does.
    let least = |most: f32, tried: &dyn Fn(f32) -> (Pose, bool)| {
        let mut solved = tried(most);
        let (mut short, mut enough) = (0.0, most);
        for _ in 0..TURN_HALVINGS {
            if !solved.1 {
                break;
            }
            let middle = (short + enough) * 0.5;
            let now = tried(middle);
            match now.1 {
                true => (enough, solved) = (middle, now),
                false => short = middle,
            }
        }
        solved
    };
    let mut solved = turned(0.0, 0.0);
    if !solved.1 {
        solved = least(TURN_MOST, &|more| turned(more, 0.0));
    }
    // (A hold's own stance is left where its row has it: the hand that is still short
    // draws it in, [`second_hand`].)
    if !solved.1 && clear {
        solved = least(1.0, &|nearer| turned(TURN_MOST, nearer));
    }
    for b in 0..BONES {
        pose.rot[b] = pose.rot[b].slerp(solved.0.rot[b], weight).normalize();
    }
}

/// How far before the middle of the shoulders, in lengths of the arm, the place lies that a
/// weapon of two hands is held nearer to when its second hand cannot reach it where its
/// stance or its path has it: before the chest, where both hands reach on every body.
const NEAR_FRONT: f32 = 0.45;

/// The arm bent so that its hand holds the prop where `attach` has it (a thing on its way to
/// the back, LOOK.md 6.7), `weight` of the way; `over`: how far the hand is on its way over
/// the shoulder, its elbow coming up before it and its wrist let go of the haft's turn. What
/// the arm is too short for comes nearer, as much of it as the hand holds: where the prop is
/// then is given back.
pub fn hold_at(
    pose: &mut Pose,
    rig: &Rig,
    grip: &Grip,
    left: bool,
    attach: &Mat4,
    over: f32,
    weight: f32,
) -> Mat4 {
    if weight <= 0.0 {
        return *attach;
    }
    let limb = Limb::of(rig, pose, left);
    let hand = (turn_of(attach) * turn_of(&grip.in_hand(left)).inverse()).normalize();
    let palm = attach.transform_point3(Vec3::new(grip.palm, grip.drop, 0.0));
    // (A wrist bends no further than a wrist does: beyond it the hand runs on from the arm.)
    let along = Vec3::new(0.0, limb.arm.out, 0.0);
    let ahead = (palm - limb.shoulder).normalize_or(limb.way(Vec3::X));
    let straight = Quat::from_rotation_arc(hand * along, ahead) * hand;
    let hand = hand.slerp(straight, 0.75 * over);
    let wrist = palm - hand * (limb.palm + rig.seat(left, grip.radius));
    let pole = Vec3::new(-0.45, 0.55, -1.0).lerp(Vec3::new(0.7, 0.9, 0.5), over);
    let way = wrist - limb.shoulder;
    let short = (way.length() - limb.span().1).max(0.0);
    let nearer = way.normalize_or(Vec3::ZERO) * -short;
    limb.bend_by(rig, pose, wrist + nearer, hand, weight, pole);
    Mat4::from_translation(nearer * weight) * *attach
}

/// How much further than its row's `turn` a stance of two hands may turn the trunk for the
/// second hand's reach, degrees; and how often the least such turn is halved towards.
const TURN_MOST: f32 = 42.0;
const TURN_HALVINGS: usize = 6;
/// A step of the trunk's turn under a weapon whose second hand is out of reach in a clip.
const TURN_STEPS: usize = 6;
const TURN_STEP: f32 = 7.0;

/// The stance with the trunk turned `turned` degrees: the trunk's turn shared by the spine
/// and the chest and taken back by the neck and the head, then the holding arm bent.
fn place(pose: &mut Pose, rig: &Rig, grip: &Grip, stance: &Stance, left: bool, turned: f32) {
    if turned != 0.0 {
        turn_trunk(pose, turned * arm(left).out);
    }
    let limb = Limb::of(rig, pose, left);
    // The palm's place by the arm; a body broader than the ordinary holds it further out,
    // by as much as its trunk is: forward, and outward when the place is beside it.
    let broad = rig.pivots[limb.arm.upper].y.abs();
    let mut beyond = rig.hull.beyond(limb.length(), broad);
    // What is held in two hands is the body's and not one arm's: its place is measured
    // from the middle of the shoulders, which a turn of the trunk leaves where it is.
    let from = match stance.two {
        true => (limb.shoulder + Limb::of(rig, pose, !left).shoulder) * 0.5,
        false => limb.shoulder,
    };
    if stance.at.y
        <= if stance.two {
            broad / limb.length()
        } else {
            0.0
        }
    {
        beyond.y = 0.0;
    }
    let palm = from + limb.way(stance.at) * limb.length() + limb.way(beyond);
    let haft = limb.way(stance.to).normalize_or(limb.way(Vec3::X));
    let fist = turn_of(&grip.in_hand(left));
    // The weapon's turn in the body's space: its haft, and its edge where the row names one.
    let mut weapon = if stance.edge.length_squared() > 1e-6 {
        turn(Vec3::X, Vec3::Y, haft, limb.way(stance.edge))
    } else {
        Quat::from_rotation_arc(Vec3::X, haft)
    };
    let fingers = Vec3::new(0.0, limb.arm.out, 0.0);
    let mut hand = (weapon * fist.inverse()).normalize();
    if stance.edge.length_squared() <= 1e-6 {
        // Turned about its haft so that the hand runs on from the forearm: the wrist
        // found from the elbow it gives, thrice.
        let mut forearm = (palm - limb.shoulder + limb.way(Vec3::NEG_Z) * limb.fore)
            .normalize_or(limb.way(Vec3::NEG_Z));
        for _ in 0..3 {
            weapon = (roll_to(haft, hand * fingers, forearm) * weapon).normalize();
            hand = (weapon * fist.inverse()).normalize();
            let wrist = palm - hand * limb.palm;
            let mut tried = *pose;
            limb.bend(rig, &mut tried, wrist, hand, 1.0);
            let skin = skin_matrices(rig.pivots, rig.mask, &tried);
            let at = |b: usize| skin[b].transform_point3(rig.pivots[b]);
            forearm = (at(limb.arm.hand) - at(limb.arm.fore)).normalize_or(forearm);
        }
    }
    let wrist = palm - hand * limb.palm;
    limb.bend(rig, pose, wrist, hand, 1.0);
}

/// Where the second hand's wrist must be in a pose for its palm to be on the haft, the
/// hand's turn there, the forearm's way it was turned to, and how far the wrist is beyond
/// the arm's reach (nothing or less: within it). Its place on this body
/// ([`Second::along`], `slid` down the haft by so much); out of reach, slid towards the
/// first hand as far as need be, down to `SLIDE_LEAST` of the way.
fn second_short(
    pose: &Pose,
    rig: &Rig,
    grip: &Grip,
    left: bool,
    forearm: Option<Vec3>,
    slid: f32,
) -> (Vec3, Quat, Vec3, f32) {
    let Some(second) = grip.second else {
        return (Vec3::ZERO, Quat::IDENTITY, Vec3::NEG_Z, 0.0);
    };
    let other = Limb::of(rig, pose, !left);
    let skin = skin_matrices(rig.pivots, rig.mask, pose);
    let attach = grip.attach(left, rig, &skin);
    let haft = attach.transform_vector3(Vec3::X).normalize_or(Vec3::X);
    let fist = turn_of(&if left { grip_right() } else { grip_left() });
    let fingers = Vec3::new(0.0, other.arm.out, 0.0);
    let plain = (turn_of(&attach) * fist.inverse()).normalize();
    let (_, most) = other.span();
    let along = second.along(rig, slid);
    let reach = |share: f32| {
        let at = Vec3::new(grip.palm + along * share, second.off, 0.0);
        let point = attach.transform_point3(at);
        let want = forearm.unwrap_or_else(|| {
            (point - other.shoulder + other.way(Vec3::NEG_Z) * other.fore)
                .normalize_or(other.way(Vec3::NEG_Z))
        });
        // The fist round the haft with the hand running on from the forearm: with its
        // thumb to the business end (`with`), or to the butt (`against`: the same fist
        // turned over about its own fingers). Where it is carried, which is the hold's say
        // (`Palm`): with the thumb to the business end this hand is turned the other way
        // than the first, its palm under a haft the first hand's is over. A hold that does
        // not say, and a hand that has slid down to the first in a blow, has whichever
        // lays the palm on the arm's own side of the haft (the other would have the wrist
        // reach round it); the hand turns over as it slides.
        let with = (roll_to(haft, plain * fingers, want) * plain).normalize();
        let about = haft.cross(with * Vec3::Z).normalize_or(with * fingers);
        let against = (Quat::from_axis_angle(about, std::f32::consts::PI) * with).normalize();
        let wrist = |hand: Quat| point - hand * (other.palm + rig.seat(!left, second.radius));
        let far = |hand: Quat| (wrist(hand) - other.shoulder).length();
        let nearest = if far(against) < far(with) {
            against
        } else {
            with
        };
        let hand = match second.palm {
            Palm::Under => with.slerp(nearest, slid.clamp(0.0, 1.0)),
            Palm::Over => against.slerp(nearest, slid.clamp(0.0, 1.0)),
            Palm::Nearest => nearest,
            Palm::Beneath => {
                let edge = attach.transform_vector3(Vec3::Y);
                let out = rig.seat(!left, second.radius).normalize_or(Vec3::NEG_Z);
                let by = |way: f32| {
                    (Quat::from_axis_angle(haft, way * BENEATH.to_radians()) * with).normalize()
                };
                let faces = |hand: Quat| (hand * out).dot(edge);
                let (a, b) = (by(1.0), by(-1.0));
                if faces(a) > faces(b) { a } else { b }
            }
        };
        (wrist(hand), hand, want, far(hand) - most)
    };
    // Its row's point; out of reach, the furthest from the first hand that is within it
    // (found by halving: the hand slides along the haft, it does not hop).
    let (whole, least) = (reach(1.0), reach(SLIDE_LEAST));
    if whole.3 <= 0.0 || least.3 > 0.0 {
        return if whole.3 <= 0.0 { whole } else { least };
    }
    let (mut near, mut far, mut best) = (SLIDE_LEAST, 1.0, least);
    for _ in 0..6 {
        let middle = (near + far) * 0.5;
        let tried = reach(middle);
        match tried.3 <= 0.0 {
            true => (near, best) = (middle, tried),
            false => far = middle,
        }
    }
    best
}

/// How far before the other shoulder, in lengths of its arm, the place lies that a weapon
/// out of the second hand's reach is drawn towards.
const PULL_BEFORE: f32 = 0.6;

/// The least share of its row's distance from the first hand that the second hand may be
/// slid to along the haft when its point is out of reach (a broad body with short arms
/// holds its hands nearer together).
pub const SLIDE_LEAST: f32 = 0.4;

/// A body holding a weapon up into its own eyes' view (LOOK.md 6.4).
#[derive(Clone, Copy, Debug)]
pub struct InView {
    /// The body's pose; its arms are what the view shows.
    pub pose: Pose,
    /// The prop in the body's space (`Grip::attach`).
    pub prop: Mat4,
    /// Where on it the fist is closed, in the body's space: what the view places.
    pub palm: Vec3,
    /// Which arms hold it, the right one and the left one.
    pub arms: [bool; 2],
}

/// The first person's hold: the row's `view` stance on this body's own arms, by the same
/// solver and the same seat as in the world. The body is then placed about its `palm`, so
/// that neither a weapon nor a body needs a number of the view's own.
pub fn in_view(rig: &Rig, grip: &Grip) -> InView {
    // (The view shows no trunk for a broad body to hold its weapon clear of.)
    let rig = Rig {
        hull: Hull::default(),
        ..*rig
    };
    let stance = grip.view.unwrap_or(Stance::VIEW);
    let mut pose = Pose::REST;
    carry(&mut pose, &rig, grip, &stance, grip.left, 1.0);
    let two = stance.two && grip.second.is_some();
    if two {
        second_hand(&mut pose, &rig, grip, grip.left, 1.0, 0.0, Gives::Trunk);
    }
    let prop = grip.attach(grip.left, &rig, &skin_matrices(rig.pivots, rig.mask, &pose));
    InView {
        pose,
        prop,
        palm: prop.transform_point3(Vec3::new(grip.palm, grip.drop, 0.0)),
        arms: [two || !grip.left, two || grip.left],
    }
}

/// The same hold with the weapon carried to `prop` (in the space of the body at rest): the arm
/// bent after it with its shoulder where it was, or drawn after it by as much as it is out of
/// reach, and the second hand brought along. So a blow across the view moves an arm, and does
/// not swing the elbow through the frame. Returns the pose and the prop in the posed body's own
/// space, by which the body is to be placed.
pub fn in_view_at(rig: &Rig, grip: &Grip, rest: &InView, prop: Mat4) -> (Pose, Mat4) {
    let rig = Rig {
        hull: Hull::default(),
        ..*rig
    };
    let limb = Limb::of(&rig, &rest.pose, grip.left);
    let fist = prop * grip.in_hand(grip.left).inverse();
    let hand = turn_of(&fist);
    let out = limb.palm + rig.seat(grip.left, grip.radius);
    let wrist = fist.transform_point3(Vec3::ZERO) - hand * out;
    let reach = wrist - limb.shoulder;
    let short = (reach.length() - limb.span().1).max(0.0);
    let mut pose = rest.pose;
    limb.bend(
        &rig,
        &mut pose,
        wrist - reach.normalize_or_zero() * short,
        hand,
        1.0,
    );
    if rest.arms == [true; 2] {
        // (No step of the trunk: the arms would jump by it.)
        second_hand(&mut pose, &rig, grip, grip.left, 1.0, 0.0, Gives::Weapon);
    }
    let skin = skin_matrices(rig.pivots, rig.mask, &pose);
    (pose, grip.attach(grip.left, &rig, &skin))
}

/// How far the second hand's palm is from the haft in a pose, units: from the stretch of
/// the haft it may hold (its place on this body, or nearer the first hand: slid down in a
/// blow, and down to `SLIDE_LEAST` of the way where it is out of reach). What
/// [`second_hand`] brings to nothing. None for a weapon held in one hand.
pub fn second_gap(pose: &Pose, rig: &Rig, grip: &Grip, left: bool) -> Option<f32> {
    let second = grip.second?;
    let skin = skin_matrices(rig.pivots, rig.mask, pose);
    let other = arm(!left);
    let attach = grip.attach(left, rig, &skin);
    let (least, most) = (second.along(rig, 1.0) * SLIDE_LEAST, second.along(rig, 0.0));
    let point = |along: f32| attach.transform_point3(Vec3::new(grip.palm + along, second.off, 0.0));
    // (The haft lies on the palm: its middle is the seat's length out of the palm's pivot.)
    let palm = skin[other.prop].transform_point3(rig.pivots[other.prop])
        + skin[other.hand].transform_vector3(rig.seat(!left, second.radius));
    let (near, far) = (point(least), point(most));
    let along =
        ((palm - near).dot(far - near) / (far - near).length_squared().max(1e-6)).clamp(0.0, 1.0);
    Some(palm.distance(near + (far - near) * along))
}

/// What gives way when the second hand cannot reach its haft ([`second_hand`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gives {
    /// The trunk is turned under the weapon, step by step, and then the weapon is drawn in:
    /// a weapon a clip's arm holds, wherever the clip has it.
    Trunk,
    /// The weapon is drawn in by what is short; the trunk stands as it was placed. A weapon
    /// on a blow's path (LOOK.md 6.8): the trunk was turned for the reach when it was
    /// placed ([`carry`]), and a step of it now would be seen.
    Weapon,
}

/// The second hand brought to its point on the haft (EQUIPMENT.md 5.3), `weight` of the
/// way: the other arm bent by its own reach, its fist round the haft with the thumb to
/// the business end and turned about the haft so that the hand runs on from the forearm.
/// A point out of that arm's reach is first slid along the haft towards the first hand
/// (down to `SLIDE_LEAST` of the way: hands nearer together), and then what `gives` way
/// gives it ([`Gives`]): the shoulders are turned under the weapon, which stays where the
/// clip has it ([`shoulders_under`]), and the weapon is drawn in.
/// `slid`: how far the leading hand has slid down the haft to the rear one (0: where it
/// is carried; 1: as near as its hold lets it, in a blow).
pub fn second_hand(
    pose: &mut Pose,
    rig: &Rig,
    grip: &Grip,
    left: bool,
    weight: f32,
    slid: f32,
    gives: Gives,
) {
    if grip.second.is_none() || weight <= 0.0 {
        return;
    }
    let mut solved = *pose;
    if gives == Gives::Trunk && second_short(&solved, rig, grip, left, None, slid).3 > 0.0 {
        solved = shoulders_under(pose, rig, grip, left, slid);
    }
    // What is out of reach even so brings the weapon nearer: the first hand drawn, thrice
    // at most, towards a place before the other shoulder and not through it (a haft drawn
    // straight to the shoulder goes through the chest, or the head when the hands are
    // over it), and what is left then straight to the shoulder; its own turn kept. Then
    // the arm is bent, and bent once more with the hand turned to the forearm that gave
    // (which may ask the weapon a little nearer yet).
    let (mut forearm, mut pulls, mut bends) = (None, 0, 0);
    while bends < 2 {
        let (wrist, hand, want, short) = second_short(&solved, rig, grip, left, forearm, slid);
        let other = Limb::of(rig, &solved, !left);
        if short > 0.0 && pulls < 6 {
            let main = Limb::of(rig, &solved, left);
            let ahead = if pulls < 3 { PULL_BEFORE } else { 0.0 };
            let before = other.shoulder + other.by_chest(Vec3::X) * (ahead * other.length());
            let to = (before - wrist).normalize_or(Vec3::ZERO);
            let nearer = to.dot((other.shoulder - wrist).normalize_or(to)).max(0.35);
            let pull = to * ((short + 0.2) / nearer);
            main.bend(rig, &mut solved, main.wrist + pull, main.hand, 1.0);
            pulls += 1;
            continue;
        }
        other.bend(rig, &mut solved, wrist, hand, 1.0);
        let skin = skin_matrices(rig.pivots, rig.mask, &solved);
        let joint = |b: usize| skin[b].transform_point3(rig.pivots[b]);
        forearm = Some((joint(other.arm.hand) - joint(other.arm.fore)).normalize_or(want));
        bends += 1;
    }
    for b in 0..BONES {
        pose.rot[b] = pose.rot[b].slerp(solved.rot[b], weight).normalize();
    }
}

/// A pose whose second hand cannot reach the haft, with the shoulders turned under the
/// weapon until it can: the trunk turned step by step the way that brings the other
/// shoulder nearer, the head left looking where it looked, and the first arm bent again
/// so that the weapon stays where the clip has it. (Drawing the weapon in to the hand
/// instead took it through the chest, and through the head when the hands were over it.)
/// What is out of reach at the last step is reached for.
fn shoulders_under(pose: &Pose, rig: &Rig, grip: &Grip, left: bool, slid: f32) -> Pose {
    let held = Limb::of(rig, pose, left);
    let turned = |degrees: f32| {
        let mut p = *pose;
        turn_trunk(&mut p, degrees);
        Limb::of(rig, &p, left).bend(rig, &mut p, held.wrist, held.hand, 1.0);
        let short = second_short(&p, rig, grip, left, None, slid).3;
        (p, short)
    };
    let way = if turned(TURN_STEP).1 <= turned(-TURN_STEP).1 {
        1.0
    } else {
        -1.0
    };
    let mut best = turned(way * TURN_STEP);
    for step in 2..=TURN_STEPS {
        if best.1 <= 0.0 {
            break;
        }
        let next = turned(way * step as f32 * TURN_STEP);
        if next.1 >= best.1 {
            break;
        }
        best = next;
    }
    best.0
}

/// The trunk turned about the body's up by so many degrees (to the left for more than
/// nothing), shared by the spine and the chest and taken back by the neck and the head.
fn turn_trunk(pose: &mut Pose, degrees: f32) {
    let by = (degrees * 0.5).to_radians();
    let shares = [
        (bone::SPINE, 1.0),
        (bone::CHEST, 1.0),
        (bone::NECK, -1.0),
        (bone::HEAD, -1.0),
    ];
    for (b, way) in shares {
        pose.rot[b] = (Quat::from_rotation_z(by * way) * pose.rot[b]).normalize();
    }
}

/// What the cut of a prop across its haft is at a point: how far the middle of the cut
/// lies from the axis, and the cut's mean radius about its own middle, units. `x` along
/// the haft, `y` off it towards the edge; the cut is across the fist's axis when `fist`
/// is given (a gun's stock, which the fist holds across the bore), else across the haft.
/// None where the plane meets no part of the mesh within `within` of the point.
pub fn cut_at(
    model: &Model,
    grip: &Grip,
    x: f32,
    y: f32,
    fist: bool,
    within: f32,
) -> Option<(f32, f32)> {
    let lay = if fist { grip.lay() } else { Quat::IDENTITY };
    let origin = Vec3::new(x, y, 0.0);
    let local = |i: u16| lay * (model.position(i as usize) - origin);
    let mut points: Vec<Vec3> = Vec::new();
    for tri in model.indices.chunks_exact(3) {
        let c = [local(tri[0]), local(tri[1]), local(tri[2])];
        for (a, b) in [(c[0], c[1]), (c[1], c[2]), (c[2], c[0])] {
            if (a.x < 0.0) != (b.x < 0.0) {
                let p = a + (b - a) * (a.x / (a.x - b.x));
                if p.length() <= within {
                    points.push(p);
                }
            }
        }
    }
    if points.len() < 3 {
        return None;
    }
    let middle = points.iter().sum::<Vec3>() / points.len() as f32;
    let radius = points.iter().map(|p| p.distance(middle)).sum::<f32>() / points.len() as f32;
    Some((middle.length(), radius))
}

/// What a prop is, for the convention's sake: a haft with an edge (a blade, an axe, a
/// staff, a bow), a stock (what is aimed: its bore along X, a prod or a lock where they
/// are), or a plate (a shield, a book: no haft).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Haft,
    Stock,
    Plate,
}

/// What a built prop breaks of the convention and of its row (empty: nothing): the haft
/// along +X with the business end on that side, the flat across Z, and the palm's and the
/// second hand's points on the mesh with the radius the row gives.
pub fn off_convention(key: &str, model: &Model, grip: &Grip, shape: Shape) -> Vec<String> {
    let hafted = shape != Shape::Plate;
    let mut wrong = Vec::new();
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    for i in 0..model.vertices.len() {
        let p = model.position(i);
        (lo, hi) = (lo.min(p), hi.max(p));
    }
    let size = hi - lo;
    if hafted {
        if size.x < size.y || size.x < size.z {
            wrong.push(format!(
                "prop `{key}`: its length is not along +X ({:.1} by {:.1} by {:.1} units): the haft runs along X",
                size.x, size.y, size.z
            ));
        }
        if hi.x < -lo.x {
            wrong.push(format!(
                "prop `{key}`: it reaches {:.1} units behind the grip and {:.1} before it: the business end is +X",
                -lo.x, hi.x
            ));
        }
        if shape == Shape::Haft && size.z > size.y * 1.25 + 0.5 {
            wrong.push(format!(
                "prop `{key}`: it is {:.1} units across Z and {:.1} across Y: the edge is +Y, the flat across Z",
                size.z, size.y
            ));
        }
    }
    for (second, off) in off_mesh(model, grip, shape) {
        let (what, x, y, radius) = match (second, grip.second) {
            (true, Some(s)) => ("the second hand's point", grip.palm + s.at, s.off, s.radius),
            _ => ("the palm's point", grip.palm, grip.drop, grip.radius),
        };
        wrong.push(match off {
            OffMesh::Nothing => format!(
                "prop `{key}`: {what} ({x:.1}, {y:.1}) is not on the mesh: nothing of it within {:.1} units",
                near(radius)
            ),
            OffMesh::Aside(off) => format!(
                "prop `{key}`: {what} lies {off:.1} units off the middle of the haft there"
            ),
            OffMesh::Thick(measured) => format!(
                "prop `{key}`: {what} gives a radius of {radius:.2} units and the mesh there is {measured:.2}"
            ),
        });
    }
    wrong
}

/// What is wrong with the point a hand holds a prop at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum OffMesh {
    /// Nothing of the prop is there.
    Nothing,
    /// The haft's middle is so many units away from it.
    Aside(f32),
    /// The haft there has this radius, more than twice or less than half its row's.
    Thick(f32),
}

/// How far about a point a haft of that radius is looked for.
fn near(radius: f32) -> f32 {
    radius * 2.5 + 1.0
}

/// The points of a row that the prop's own mesh does not bear out: of the first hand
/// (`false`) or the second.
pub fn off_mesh(model: &Model, grip: &Grip, shape: Shape) -> Vec<(bool, OffMesh)> {
    let mut wrong = Vec::new();
    let mut on_mesh = |second: bool, x: f32, y: f32, radius: f32| {
        let Some((off, measured)) = cut_at(model, grip, x, y, !second, near(radius)) else {
            return wrong.push((second, OffMesh::Nothing));
        };
        if off > radius.max(measured) + 0.3 {
            wrong.push((second, OffMesh::Aside(off)));
        }
        if measured < radius * 0.5 || measured > radius * 2.0 {
            wrong.push((second, OffMesh::Thick(measured)));
        }
    };
    if shape != Shape::Plate {
        on_mesh(false, grip.palm, grip.drop, grip.radius);
    }
    if let Some(s) = grip.second {
        on_mesh(true, grip.palm + s.at, s.off, s.radius);
    }
    wrong
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anim::{Act, Animator, Held, Motion, row_of};
    use crate::clips::ClipSet;
    use crate::pose::{prop_attach, prop_attach_left};
    use crate::rig::{self, ALL_BONES};
    use gm_core::vocab::ArchetypeFrame;

    /// The built bundle: the set with its grips, and every body and prop a test asks for.
    fn bundle(what: &str) -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/built/content")
            .join(what)
    }

    fn set() -> ClipSet {
        ClipSet::decode(&std::fs::read(bundle("clips.gmk")).expect("clips.gmk")).expect("a set")
    }

    fn model(kind: &str, key: &str) -> Model {
        let path = bundle(kind).join(format!("{key}.gmm"));
        Model::decode(&std::fs::read(&path).expect(key)).expect(key)
    }

    /// The generated creatures (CONTENT.md 7.10). A player's body may take up any weapon, and
    /// so may whoever is cut from the same packs; a creature with an ogre's belly or a goblin's
    /// head holds what its row of `creatures.toml` gives it and nothing else, and is held to that
    /// (`a_generated_creature_carries_its_own_weapon`).
    fn generated(key: &str) -> bool {
        let home = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/gen3d/creatures");
        std::path::Path::new(home)
            .join(format!("{key}.jpg"))
            .exists()
    }

    /// Every body of the bundle that has two arms (the straw dummy has none) and may hold
    /// anything.
    fn bodies() -> Vec<(String, Model)> {
        let mut keys: Vec<String> = std::fs::read_dir(bundle("avatars"))
            .expect("avatars")
            .filter_map(|e| e.ok()?.file_name().into_string().ok())
            .filter(|n| n.ends_with(".gmm") && !n.ends_with(".etc.gmm"))
            .map(|n| n.trim_end_matches(".gmm").to_string())
            .filter(|n| !generated(n))
            .collect();
        keys.sort();
        let arms = 1u64 << bone::HAND_L | 1 << bone::HAND_R | 1 << bone::PROP_L | 1 << bone::PROP_R;
        keys.into_iter()
            .map(|k| (k.clone(), model("avatars", &k)))
            .filter(|(_, m)| m.bone_mask & arms == arms)
            .collect()
    }

    fn pivots_of(body: &Model) -> [Vec3; BONES] {
        std::array::from_fn(|b| body.pivot(b))
    }

    #[test]
    fn the_plain_grip_is_the_fist_s_own_and_a_row_lays_a_gun_along_the_knuckles() {
        let pivots = rig::rest_pivots(ArchetypeFrame::Striker);
        let skin = skin_matrices(&pivots, ALL_BONES, &Pose::REST);
        // (A body whose hands are not known: a haft at the palm's pivot.)
        let rig = Rig {
            pivots: &pivots,
            mask: ALL_BONES,
            hull: Hull::default(),
            hands: None,
        };
        let plain = Grip::PLAIN;
        assert!(
            plain
                .attach(false, &rig, &skin)
                .abs_diff_eq(prop_attach(&pivots, &skin), 1e-5)
        );
        assert!(
            plain
                .attach(true, &rig, &skin)
                .abs_diff_eq(prop_attach_left(&pivots, &skin), 1e-5)
        );
        // What is aimed: the bore (+X) along the knuckles (the right hand's fingers run
        // −Y in the T-pose), its sights (+Y) out of the thumb's side (+X), in either hand.
        let gun = Grip {
            turn: 90.0,
            roll: 180.0,
            ..Grip::PLAIN
        };
        for (left, knuckles) in [(false, -1.0), (true, 1.0)] {
            let at = gun.in_hand(left);
            assert!((at.determinant() - 1.0).abs() < 1e-5, "a rotation");
            let (bore, sights) = (at.transform_vector3(Vec3::X), at.transform_vector3(Vec3::Y));
            assert!(bore.y * knuckles > 0.95, "{bore}");
            assert!(sights.x > 0.95, "{sights}");
        }
        // The palm sits where the row says: that point of the prop is on the pivot.
        let slid = Grip {
            palm: 5.0,
            drop: -2.0,
            ..gun
        };
        let on = slid
            .attach(false, &rig, &skin)
            .transform_point3(Vec3::new(5.0, -2.0, 0.0));
        assert!(on.abs_diff_eq(pivots[bone::PROP_R], 1e-4), "{on}");
        // On a body whose hands are known the haft lies on the palm, as `Hands::attach` has
        // it: out of the pivot by the seat, the same for a row as for the plain grip.
        let hands = Hands::of_model(&model("avatars", "brute"));
        let brute = model("avatars", "brute");
        let pivots = pivots_of(&brute);
        let skin = skin_matrices(&pivots, brute.bone_mask, &Pose::REST);
        let rig = Rig {
            pivots: &pivots,
            mask: brute.bone_mask,
            hull: Hull::of_model(&brute),
            hands: Some(hands),
        };
        for (left, side) in [(false, Side::Right), (true, Side::Left)] {
            let ours = plain.attach(left, &rig, &skin);
            let theirs = hands.attach(side, Some(plain.radius), &pivots, &skin);
            assert!(ours.abs_diff_eq(theirs, 1e-4), "{ours} {theirs}");
        }
    }

    /// The body's head as a ball and its trunk as triangles, in a pose: what a carried
    /// weapon must keep out of.
    struct Flesh<'a> {
        body: &'a Model,
        head: Vec<usize>,
        trunk: Vec<[usize; 3]>,
    }

    impl<'a> Flesh<'a> {
        fn of(body: &'a Model) -> Flesh<'a> {
            let chief = |i: usize| {
                let v = &body.vertices[i];
                let most = (0..4).max_by_key(|k| v.weights[*k]).unwrap_or(0);
                v.joints[most] as usize
            };
            let trunk = [bone::HIPS, bone::SPINE, bone::CHEST, bone::NECK];
            Flesh {
                body,
                head: (0..body.vertices.len())
                    .filter(|i| chief(*i) == bone::HEAD)
                    .collect(),
                trunk: body
                    .indices
                    .chunks_exact(3)
                    .map(|t| [t[0] as usize, t[1] as usize, t[2] as usize])
                    .filter(|t| t.iter().all(|i| trunk.contains(&chief(*i))))
                    .collect(),
            }
        }

        fn skinned(&self, skin: &[Mat4; BONES], i: usize) -> Vec3 {
            let (v, at) = (&self.body.vertices[i], self.body.position(i));
            (0..4)
                .map(|k| {
                    skin[v.joints[k] as usize].transform_point3(at) * (v.weights[k] as f32 / 255.0)
                })
                .sum()
        }

        /// What of the body the line from `a` to `b` goes through: its head (a ball round
        /// the middle of the head's own vertices that holds nine in ten of them, and
        /// `round` units more: for a carried weapon two, where a seated haft will lie) or
        /// its trunk, where it runs more than `graze` units inside it (nothing: at all).
        fn struck(
            &self,
            skin: &[Mat4; BONES],
            a: Vec3,
            b: Vec3,
            (round, graze): (f32, f32),
        ) -> Option<&'static str> {
            let head: Vec<Vec3> = self.head.iter().map(|i| self.skinned(skin, *i)).collect();
            let middle = head.iter().sum::<Vec3>() / head.len().max(1) as f32;
            let mut far: Vec<f32> = head.iter().map(|p| p.distance(middle)).collect();
            far.sort_by(f32::total_cmp);
            let radius = far.get(far.len() * 9 / 10).copied().unwrap_or(0.0) + round;
            let along = ((middle - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
            if (a + (b - a) * along).distance(middle) < radius {
                return Some("head");
            }
            let way = b - a;
            let mut crossed: Vec<f32> = Vec::new();
            for t in &self.trunk {
                let [p, q, r] = t.map(|i| self.skinned(skin, i));
                let (e1, e2) = (q - p, r - p);
                let h = way.cross(e2);
                let det = e1.dot(h);
                if det.abs() < 1e-6 {
                    continue;
                }
                let s = a - p;
                let u = s.dot(h) / det;
                let c = s.cross(e1);
                let v = way.dot(c) / det;
                let w = e2.dot(c) / det;
                if u >= 0.0 && v >= 0.0 && u + v <= 1.0 && (0.0..=1.0).contains(&w) {
                    crossed.push(w);
                }
            }
            // The stretches of the line inside: from each way in to the way out after it
            // (one crossing left over: an end of the line is inside, from there to the end).
            crossed.sort_by(f32::total_cmp);
            let inside = crossed.chunks(2).map(|c| match c {
                [into, out] => out - into,
                _ => f32::MAX,
            });
            let most = inside.fold(0.0, f32::max);
            (most * way.length() > graze || (most > 0.0 && graze <= 0.0)).then_some("trunk")
        }
    }

    /// The prop's reach along its haft: the ends of the line a carried weapon is.
    fn reach(prop: &Model) -> (f32, f32) {
        (0..prop.vertices.len())
            .map(|i| prop.position(i).x)
            .fold((0.0f32, 0.0f32), |(lo, hi), x| (lo.min(x), hi.max(x)))
    }

    /// Where `name`'s body, whatever its legs play (standing, walking, jogging, sprinting, in
    /// the air, dashing) and in its guard and its parry, standing and striding, holds the
    /// prop through its own head or trunk: a line a stance.
    fn carried_through(
        set: &ClipSet,
        (name, body): (&str, &Model),
        (key, grip, (lo, hi)): &(String, Grip, (f32, f32)),
        off: bool,
    ) -> Vec<String> {
        let pivots = pivots_of(body);
        let rig = Rig {
            pivots: &pivots,
            mask: body.bone_mask,
            hull: Hull::of_model(body),
            hands: Some(Hands::of_model(body)),
        };
        let flesh = Flesh::of(body);
        let hips = pivots[bone::HIPS].z;
        let held = set.hold_of(key);
        let (hold, other) = if off { (0, held) } else { (held, 0) };
        let motion = Motion {
            clips: Some(set),
            hold,
            off: other,
            held: Some(Held {
                rig,
                right: (!off).then_some(grip),
                off: off.then_some(grip),
            }),
            ..Motion::NONE
        };
        let strides = [
            (anim::IDLE, 0.0, 6),
            (anim::RUN, 31.0, 30),
            (anim::RUN, 172.0, 20),
            (anim::RUN, 264.0, 16),
            (anim::AIR, 120.0, 6),
            (anim::DASH, 400.0, 4),
            (anim::GUARD, 0.0, 24),
            (anim::GUARD, 150.0, 16),
            (anim::PARRY, 0.0, 6),
        ];
        let mut wrong = Vec::new();
        for (state, speed, frames) in strides {
            let mut a = Animator::new(state);
            for f in 0..frames {
                let dt = 1.0 / 24.0;
                let moved = Vec3::X * speed * dt;
                let pose = a.advance_motion(state, false, dt, moved, 0.0, hips, 0.0, &motion);
                let skin = skin_matrices(&pivots, body.bone_mask, &pose);
                let at = grip.attach(grip.hand(off), &rig, &skin);
                let (tip, butt) = (
                    at.transform_point3(Vec3::X * *hi),
                    at.transform_point3(Vec3::X * *lo),
                );
                if let Some(part) = flesh.struck(&skin, butt, tip, (2.0, 0.0)) {
                    wrong.push(format!(
                        "{name} with {key}{}: through the {part} in state {state} at {speed} u/s, \
                         frame {f}",
                        if off { " in the off hand" } else { "" }
                    ));
                    break;
                }
            }
        }
        wrong
    }

    fn every_prop(set: &ClipSet) -> Vec<(String, Grip, (f32, f32))> {
        let rows = set.holds.iter().zip(&set.grips);
        rows.map(|((key, _), grip)| (key.clone(), *grip, reach(&model("props", key))))
            .collect()
    }

    /// LOOK.md 6.3: no body of the bundle carries any prop of a hold through its own head or
    /// trunk, in either hand it may be held in (`carried_through`).
    #[test]
    fn no_body_carries_a_weapon_through_its_head_or_its_trunk() {
        let set = set();
        let props = every_prop(&set);
        assert!(props.len() >= 25, "{} props with a row", props.len());
        let mut wrong = Vec::new();
        for (name, body) in bodies() {
            for prop in &props {
                wrong.extend(carried_through(&set, (&name, &body), prop, false));
                // (The off hand's: a shield, a book, and what one hand holds beside
                // another. What takes both hands is never worn there.)
                if prop.1.second.is_none() && !prop.1.left {
                    wrong.extend(carried_through(&set, (&name, &body), prop, true));
                }
            }
        }
        assert!(
            wrong.is_empty(),
            "{} faults:\n{}",
            wrong.len(),
            wrong.join("\n")
        );
    }

    /// The same of a generated creature and what its row of `creatures.toml` puts in its
    /// hands. The ogre's is a known fault, written down in CONTENT.md 7.10.3: his head sits
    /// low between his shoulders, and the maul's haft goes through it at two of his paces.
    #[test]
    fn a_generated_creature_carries_its_own_weapon() {
        let set = set();
        let props = every_prop(&set);
        let mut wrong = Vec::new();
        for (name, key, off) in [
            ("ogre", "maul", false),
            ("skeleton", "sword", false),
            ("skeleton", "shield", true),
            ("goblin", "dagger", false),
        ] {
            let prop = props.iter().find(|p| p.0 == key).expect(key);
            let body = model("avatars", name);
            wrong.extend(carried_through(&set, (name, &body), prop, off));
        }
        let (ogre, others): (Vec<_>, Vec<_>) =
            wrong.iter().partition(|w| w.starts_with("ogre with maul"));
        assert!(others.is_empty(), "{others:?}");
        assert!(ogre.len() <= 2, "worse than it was: {ogre:?}");
    }

    /// EQUIPMENT.md 3 (the owner, 2026-12-27): what has a long haft is carried and guarded
    /// in a mixed grip on every body. The hands are apart by the breadth of the body's own
    /// shoulders (no further than the prop's row lets a hand go, and nearer only where the
    /// arm does not reach); the leading hand's palm is under the haft (the haft lies on it
    /// from above) and the rear hand's is not; and in a blow the leading hand has slid down.
    #[test]
    fn a_long_haft_is_carried_with_the_hands_apart_and_the_leading_palm_under() {
        let set = set();
        let hafted: Vec<(&String, u8, &Grip)> = (set.holds.iter().zip(&set.grips))
            .filter(|(_, g)| {
                g.second
                    .is_some_and(|s| s.apart > 0.0 && s.palm == Palm::Under)
            })
            .map(|((key, hold), g)| (key, *hold, g))
            .collect();
        let keys: Vec<&str> = hafted.iter().map(|h| h.0.as_str()).collect();
        for key in ["greataxe", "warhammer", "maul", "scythe", "spear", "staff"] {
            assert!(keys.contains(&key), "{key} of {keys:?}");
        }
        assert!(!keys.contains(&"greatsword") && !keys.contains(&"crossbow"));
        let mut looked = 0;
        for (name, body) in bodies() {
            let pivots = pivots_of(&body);
            let rig = Rig {
                pivots: &pivots,
                mask: body.bone_mask,
                hull: Hull::of_model(&body),
                hands: Some(Hands::of_model(&body)),
            };
            let broad = (pivots[bone::UPPER_ARM_L] - pivots[bone::UPPER_ARM_R]).length();
            for (key, hold, grip) in &hafted {
                let second = grip.second.unwrap();
                let wide = second.at.min(second.apart * broad);
                let who = format!("{name} with {key}");
                for (state, speed) in [(anim::IDLE, 0.0), (anim::RUN, 200.0), (anim::GUARD, 0.0)] {
                    if !grip.two_handed(state, true) {
                        continue;
                    }
                    let beats = [(state, 40, speed)];
                    let (apart, rear, lead) = palms_after(&set, &rig, *hold, grip, &beats);
                    assert!(
                        apart < wide + 0.5 && apart > wide * SLIDE_LEAST - 0.5,
                        "{who} in state {state}: the hands {apart:.1} apart, of {wide:.1}"
                    );
                    assert!(
                        lead > 0.5,
                        "{who} in state {state}: the leading palm is not under ({lead:.2})"
                    );
                    assert!(
                        rear < 0.0,
                        "{who} in state {state}: the rear palm is under too ({rear:.2})"
                    );
                    looked += 1;
                }
                // Through a blow's cut the leading hand has slid down to the rear one.
                let beats = [
                    (anim::IDLE, 9, 0.0),
                    (anim::WINDUP, 9, 0.0),
                    (anim::SWING, 3, 0.0),
                ];
                let (apart, ..) = palms_after(&set, &rig, *hold, grip, &beats);
                let slid = second.along(&rig, 1.0);
                assert!(
                    apart < slid + 0.5 && slid < second.along(&rig, 0.0),
                    "{who} in a blow: the hands {apart:.1} apart, of {slid:.1}"
                );
            }
        }
        assert!(looked > 200, "{looked} stances looked at");
    }

    /// Where the two palms are on the haft after a body has stood through `beats` (a state,
    /// so many thirtieths of a second, a ground speed): how far apart along the haft, and
    /// how far the haft's middle stands above the rear palm and above the leading one (of
    /// the way from the palm to it: 1 straight above).
    fn palms_after(
        set: &ClipSet,
        rig: &Rig,
        hold: u8,
        grip: &Grip,
        beats: &[(u8, usize, f32)],
    ) -> (f32, f32, f32) {
        let act = Act {
            windup: 0.3,
            active: 0.1,
            recover: 0.3,
        };
        let motion = Motion {
            clips: Some(set),
            hold,
            act: Some(act),
            held: Some(Held {
                rig: *rig,
                right: Some(grip),
                off: None,
            }),
            ..Motion::NONE
        };
        let (pivots, hips) = (rig.pivots, rig.pivots[bone::HIPS].z);
        let mut a = Animator::new(beats[0].0);
        let mut pose = Pose::REST;
        for (state, frames, speed) in beats {
            for _ in 0..*frames {
                let moved = Vec3::X * *speed / 30.0;
                pose = a.advance_motion(*state, false, 1.0 / 30.0, moved, 0.0, hips, 0.0, &motion);
            }
        }
        let skin = skin_matrices(pivots, rig.mask, &pose);
        let to = grip.attach(false, rig, &skin).inverse();
        let up = to.transform_vector3(Vec3::Z);
        let at = |b: usize| to.transform_point3(skin[b].transform_point3(pivots[b]));
        let (rear, lead) = (at(bone::PROP_R), at(bone::PROP_L));
        let over = |p: Vec3| -Vec3::new(0.0, p.y, p.z).normalize_or_zero().dot(up);
        (lead.x - rear.x, over(rear), over(lead))
    }

    /// A blow on a path: the prop, its hold, its row, the ability whose own the blow is, the
    /// state it begins in.
    type PathBlow<'a> = (&'a String, u8, &'a Grip, Option<&'static str>, u8);

    /// Every blow of the set that goes by a path: each hold's own, and the abilities' own
    /// with the props the content gives them to.
    fn path_blows(set: &ClipSet) -> Vec<PathBlow<'_>> {
        let none = crate::clips::NONE;
        let acted: [(&str, &[&str]); 3] = [
            ("slam", &["hammer", "mace", "warhammer"]),
            ("maul", &["maul"]),
            ("scythe", &["scythe"]),
        ];
        let mut blows: Vec<PathBlow<'_>> = Vec::new();
        for ((key, hold), grip) in set.holds.iter().zip(&set.grips) {
            let own = |p: &&crate::clips::Play| {
                p.hold == *hold && p.ability == none && p.model == none && p.state == anim::WINDUP
            };
            if set
                .plays
                .iter()
                .find(own)
                .is_some_and(|p| p.path != crate::clips::NO_PATH)
            {
                blows.push((key, *hold, grip, None, anim::WINDUP));
            }
            for (ability, props) in acted {
                let row = set
                    .abilities
                    .iter()
                    .position(|a| a == ability)
                    .and_then(|at| {
                        (set.plays.iter())
                            .find(|p| p.ability == at as u16 && p.path != crate::clips::NO_PATH)
                    });
                if let Some(row) = row.filter(|_| props.contains(&key.as_str())) {
                    let state = if row.state == anim::CAST {
                        anim::CAST
                    } else {
                        anim::WINDUP
                    };
                    blows.push((key, *hold, grip, Some(ability), state));
                }
            }
        }
        blows
    }

    /// LOOK.md 6.8: on every body of the bundle, in every frame of every blow that goes by
    /// its weapon's path (a hold's own, and the abilities' that the bundle's weapons act: the
    /// slam, the maul, the scythe), no prop's haft goes through its holder's
    /// head or trunk, and on a path of two hands the second palm is within 3 cm of the haft
    /// from a fade's length after the blow begins, to its end.
    #[test]
    fn a_blow_on_its_path_keeps_the_weapon_out_of_its_holder_and_both_hands_on_it() {
        let set = set();
        let blows = path_blows(&set);
        // (Nineteen until 2026-12-31, when the pommel, of five props, got a clip of its own: what is
        // keyed is held to the same by gm-tools' `grips`.)
        assert!(blows.len() >= 14, "{} blows on a path", blows.len());
        let act = Act {
            windup: 0.3,
            active: 0.1,
            recover: 0.4,
        };
        let (mut wrong, mut frames, mut worst) = (Vec::new(), 0, 0.0f32);
        // (A haft that runs less than this far under the skin grazes a plate's edge: three
        // units, 9 cm of its length. The straw dummy is a thing and holds nothing. And two
        // are known and left, both on the Warden, who bears a maul: the thorn staff's 20
        // units of foot and the spear's 14 of butt along his skirt of plates as they come
        // home.)
        const GRAZE: f32 = 3.0;
        const KNOWN: [(&str, &str); 2] = [("warden", "thorn_staff"), ("warden", "spear")];
        for (name, body) in bodies().into_iter().filter(|(name, _)| name != "dummy") {
            let pivots = pivots_of(&body);
            let rig = Rig {
                pivots: &pivots,
                mask: body.bone_mask,
                hull: Hull::of_model(&body),
                hands: Some(Hands::of_model(&body)),
            };
            let flesh = Flesh::of(&body);
            let hips = pivots[bone::HIPS].z;
            for (key, hold, grip, ability, begins) in &blows {
                let (lo, hi) = reach(&model("props", key));
                let motion = Motion {
                    clips: Some(&set),
                    hold: *hold,
                    act: Some(act),
                    ability: *ability,
                    held: Some(Held {
                        rig,
                        right: Some(grip),
                        off: None,
                    }),
                    ..Motion::NONE
                };
                let both = row_of(&set, *begins, &motion)
                    .and_then(|p| set.blows.get(p.path as usize))
                    .is_some_and(|b| b.two && grip.second.is_some());
                let beats: &[(u8, f32)] = match *begins {
                    anim::CAST => &[(anim::IDLE, 0.4), (anim::CAST, 0.32), (anim::IDLE, 0.2)],
                    _ => &[
                        (anim::IDLE, 0.4),
                        (anim::WINDUP, 0.3),
                        (anim::SWING, 0.1),
                        (anim::RECOVER, 0.4),
                        (anim::IDLE, 0.2),
                    ],
                };
                let mut a = Animator::new(anim::IDLE);
                let (dt, mut on) = (1.0 / 60.0, 0.0);
                'blow: for (state, secs) in beats {
                    for _ in 0..(secs / dt).round() as usize {
                        let m = if anim::acts(*state) {
                            motion
                        } else {
                            Motion {
                                act: None,
                                ability: None,
                                ..motion
                            }
                        };
                        let pose =
                            a.advance_motion(*state, false, dt, Vec3::ZERO, 0.0, hips, 0.0, &m);
                        let skin = skin_matrices(&pivots, body.bone_mask, &pose);
                        let at = grip.attach(grip.hand(false), &rig, &skin);
                        let end = |x: f32| at.transform_point3(Vec3::X * x);
                        let what = ability.unwrap_or("its hold's blow");
                        let known = KNOWN.contains(&(name.as_str(), key.as_str()));
                        let through = flesh.struck(&skin, end(lo), end(hi), (0.0, GRAZE));
                        if let Some(part) = through.filter(|_| !known) {
                            wrong.push(format!("{name} with {key}, {what}: through the {part} in state {state} at {on:.2} s"));
                            break 'blow;
                        }
                        on = if anim::acts(*state) { on + dt } else { 0.0 };
                        if both && on > crate::anim::FADE_SECS + dt {
                            let off = second_gap(&pose, &rig, grip, grip.left).unwrap();
                            worst = worst.max(off);
                            if off >= 0.96 {
                                wrong.push(format!("{name} with {key}, {what}: the second hand {off:.2} off in state {state} at {on:.2} s"));
                                break 'blow;
                            }
                        }
                        frames += 1;
                    }
                }
            }
        }
        assert!(
            wrong.is_empty(),
            "{} faults:\n{}",
            wrong.len(),
            wrong.join("\n")
        );
        assert!(frames > 20_000 && worst < 0.96, "{frames} frames, {worst}");
    }

    /// EQUIPMENT.md 5.3: on every body, in every frame of every clip a two-hander's hold
    /// plays with both hands, and in its stance under every stride, the second hand's palm
    /// is within 3 cm (a unit is 3.1) of its point on the haft.
    #[test]
    fn the_second_hand_is_on_the_haft_in_every_frame_on_every_body() {
        let set = set();
        let two: Vec<(&String, u8, &Grip)> = set
            .holds
            .iter()
            .zip(&set.grips)
            .filter(|(_, g)| g.second.is_some())
            .map(|((key, hold), g)| (key, *hold, g))
            .collect();
        assert!(two.len() >= 10, "{} props held in two", two.len());
        let (mut worst, mut frames) = (0.0f32, 0);
        for (name, body) in bodies() {
            let pivots = pivots_of(&body);
            let rig = Rig {
                pivots: &pivots,
                mask: body.bone_mask,
                hull: Hull::of_model(&body),
                hands: Some(Hands::of_model(&body)),
            };
            let hips = pivots[bone::HIPS].z;
            for (key, hold, grip) in &two {
                let mut gap = |pose: &Pose, what: &str| {
                    let off = second_gap(pose, &rig, grip, grip.left).unwrap();
                    assert!(
                        off < 0.96,
                        "{name} with {key}: {off:.2} units off in {what}"
                    );
                    worst = worst.max(off);
                    frames += 1;
                };
                // Every frame of every clip the hold plays in a state of two hands.
                for play in set.plays.iter().filter(|p| p.hold == *hold) {
                    if !grip.two_handed(play.state, false) {
                        continue;
                    }
                    let clip = set.clip_of(play).unwrap();
                    for f in 0..clip.frames() {
                        let mut pose = clip.sample(f as f32 / clip.fps as f32, hips);
                        second_hand(&mut pose, &rig, grip, grip.left, 1.0, 1.0, Gives::Trunk);
                        gap(&pose, &clip.key);
                    }
                }
                // Its stance, as the player draws it under a stride and through a blow.
                let motion = Motion {
                    clips: Some(&set),
                    hold: *hold,
                    act: Some(Act {
                        windup: 0.3,
                        active: 0.1,
                        recover: 0.3,
                    }),
                    held: Some(Held {
                        rig,
                        right: Some(grip),
                        off: None,
                    }),
                    ..Motion::NONE
                };
                let carried = grip.stance.is_some_and(|s| s.two);
                let mut a = Animator::new(anim::IDLE);
                let mut on = 0.0;
                let acts = [
                    (anim::IDLE, 0.0, 0.5),
                    (anim::RUN, 200.0, 1.0),
                    (anim::WINDUP, 100.0, 0.3),
                    (anim::SWING, 0.0, 0.1),
                    (anim::RECOVER, 0.0, 0.3),
                    (anim::GUARD, 0.0, 0.6),
                    (anim::AIR, 150.0, 0.3),
                ];
                for (state, speed, secs) in acts {
                    let held = grip.two_handed(state, true);
                    let mut t = 0.0;
                    while t < secs {
                        let dt = 1.0 / 30.0;
                        let moved = Vec3::X * speed * dt;
                        let pose =
                            a.advance_motion(state, false, dt, moved, 0.0, hips, 0.0, &motion);
                        // (The hand comes to the haft over a fade's length, and is on it
                        // from then on for as long as the states keep it there.)
                        on = if held { on + dt } else { 0.0 };
                        if on > crate::anim::FADE_SECS + dt {
                            gap(&pose, &format!("the player's state {state} at {t:.2} s"));
                        }
                        t += dt;
                    }
                }
                assert!(!carried || frames > 0);
            }
        }
        assert!(frames > 10_000, "{frames} frames looked at");
        assert!(worst < 0.96, "{worst}");
    }
}
