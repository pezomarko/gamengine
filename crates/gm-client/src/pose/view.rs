//! Where the bodies are looked at from. The camera stands before the row and every body
//! turns where it stands, as on three turntables, so that no body hides another from the
//! side; it rises over them, comes nearer, and shifts.

use glam::{Mat4, Vec3};

use gm_model::rig::bone;
use gm_model::skin_matrices;

use super::bodies::{Body, Drawn, Scene};
use super::desk::Desk;
use crate::render::{fov_y_deg, view_proj_zoomed};
use crate::ui::Rect;

/// How far the camera stands off, units: far, through a long lens, so that the three are
/// seen nearly alike.
const OFF: f32 = 520.0;
/// How far apart the bodies stand, and the hands where those are looked at from near.
const APART: f32 = 60.0;
const HANDS_APART: f32 = 29.0;
/// The camera brought nearer brings the bodies nearer to each other, down to this: the three
/// stay in the frame.
const NEAREST: f32 = 28.0;
/// The height of the row's middle, and the units from the top of the frame to its foot
/// that a view begins with.
const MIDDLE: f32 = 38.0;
const TALL: f32 = 108.0;
const HAND_TALL: f32 = 50.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Front,
    Side,
    Quarter,
    Top,
    Hand,
}

impl View {
    pub const ALL: [View; 5] = [
        View::Front,
        View::Side,
        View::Quarter,
        View::Top,
        View::Hand,
    ];

    /// Its key, its words and its cap.
    pub fn shown(self) -> (&'static str, &'static str, &'static str) {
        match self {
            View::Front => ("front", "Front", "F"),
            View::Side => ("side", "Side", "S"),
            View::Quarter => ("quarter", "Quarter", "Q"),
            View::Top => ("top", "Top", "T"),
            View::Hand => ("hand", "The hand", "H"),
        }
    }
}

#[derive(Clone)]
pub struct Camera {
    /// The bodies turned from facing the camera, degrees.
    pub turn: f32,
    /// The camera over them, degrees.
    pub over: f32,
    /// Units from the top of the free part of the frame to its foot.
    tall: f32,
    /// The row shifted in the frame, units: to the right and up.
    shift: (f32, f32),
    /// Each body is moved so that its hand is in the middle of its place.
    pub hands: bool,
    /// The view that was taken, until a hand turns, shifts or nears the camera: it frames what
    /// is on the bench.
    fixed: Option<View>,
    /// It is turned as somebody was filmed, and is none of the views.
    filmed: bool,
    /// What it was framed for.
    framed: Option<Framed>,
    /// How far apart the bodies stand in it, and the units it is tall: nearer, they come nearer
    /// to each other.
    base: (f32, f32),
    /// How far a body and its weapon are seen from the body's place all through what it does: the
    /// least and the most, to the right and up, units.
    seen: ((f32, f32), (f32, f32)),
}

/// What a fixed view is framed for: the weapon, what of it is set, the bodies, the picture's
/// size. (Not the numbers: the picture stands still while one is pulled.)
#[derive(Clone, Debug, PartialEq)]
struct Framed {
    weapon: String,
    what: String,
    three: [usize; 3],
    running: bool,
    size: (f32, f32),
}

/// So many places of a movement are looked at for its widest.
const PLACES: usize = 13;
const FILMED: usize = 61;
/// The room left round what is framed, a share of it.
const ROOM: f32 = 1.06;
/// And so much more in a sheet of all the bodies.
const BROADER: f32 = 1.12;
/// The flesh about a joint, and the skull over the head's, units.
const FLESH: f32 = 4.0;
const SKULL: f32 = 13.0;
/// How near to the eye a thing is brought that is to be before all others, a share of its way:
/// more than two bodies and their weapons are deep.
const BEFORE: f32 = 0.75;

impl Camera {
    pub fn new() -> Camera {
        let mut camera = Camera {
            turn: 0.0,
            over: 0.0,
            tall: TALL,
            shift: (0.0, 0.0),
            hands: false,
            fixed: None,
            filmed: false,
            framed: None,
            base: (APART, TALL),
            seen: ((-28.0, -MIDDLE), (28.0, MIDDLE)),
        };
        camera.take(View::Quarter);
        camera
    }

    pub fn take(&mut self, view: View) {
        (self.fixed, self.framed, self.filmed) = (Some(view), None, false);
        self.shift = (0.0, 0.0);
        // (From where it is looked at now, and any other of the views holds the whole again.)
        self.hands = view == View::Hand;
        if self.hands {
            self.tall = HAND_TALL;
            return;
        }
        (self.turn, self.over) = match view {
            View::Front => (0.0, 4.0),
            // (The hand that holds towards the camera.)
            View::Side => (90.0, 4.0),
            View::Top => (0.0, 89.0),
            View::Quarter | View::Hand => (40.0, 12.0),
        };
        self.tall = TALL;
    }

    /// Whether what is seen is this view: as it was taken; near the hand, however it was turned.
    pub fn is_on(&self, view: View) -> bool {
        match view {
            View::Hand => self.hands,
            _ => self.fixed == Some(view) && !self.filmed,
        }
    }

    /// The bodies turned as somebody was filmed: `turn` degrees from facing the camera, seen
    /// from the height of his chest and framed as the fixed views are.
    pub fn as_filmed(&mut self, turn: f32) {
        self.take(View::Side);
        (self.turn, self.filmed) = (turn, true);
    }

    /// A fixed view holds the three bodies with their weapons, at the widest moment of what they
    /// do, in a picture of this size.
    pub fn frames(&mut self, desk: &Desk, picture: Rect) {
        if self.fixed.is_none() || self.hands {
            return;
        }
        let framed = Framed {
            weapon: desk.weapon.clone(),
            what: match desk.acted() {
                Some(a) => a.take.dir.display().to_string(),
                None => format!(
                    "{:?} {:?} {} {} {}",
                    desk.what,
                    desk.movement(),
                    desk.single(),
                    desk.witness.is_some(),
                    desk.stands_beside()
                ),
            },
            three: match (desk.alone(), desk.single()) {
                (true, _) => [desk.actor.unwrap_or(0); 3],
                (_, true) => [desk.three[1]; 3],
                _ => desk.three,
            },
            running: desk.running,
            size: (picture.w, picture.h),
        };
        if self.framed.as_ref() == Some(&framed) {
            return;
        }
        self.framed = Some(framed);
        (self.tall, self.shift, self.base) = (TALL, (0.0, 0.0), (APART, TALL));
        let (lo, hi) = self.reach(desk);
        self.seen = (lo, hi);
        let (w, h) = ((hi.0 - lo.0) * ROOM, (hi.1 - lo.1) * ROOM);
        let aspect = picture.w / picture.h.max(1.0);
        // (One body by itself, to be taken by its joints, is as large as the picture has room for.)
        let least = if desk.single() { 0.0 } else { TALL };
        self.tall = h.max(w / aspect).max(least);
        // (What is left at the sides goes between them: each stands over its name, or as near
        // to that as the outer two's weapons leave.)
        let wide = self.tall * aspect;
        let more = ((wide - w) * 0.5).min(wide / 3.0 - APART).max(0.0);
        self.base = (APART + more, self.tall);
        let (left, right) = (lo.0 - more, hi.0 + more);
        let least = -wide * 0.5 - left * ROOM.sqrt();
        let most = wide * 0.5 - right * ROOM.sqrt();
        let across = if least <= most {
            0.0f32.clamp(least, most)
        } else {
            (least + most) * 0.5
        };
        self.shift = (across, -(lo.1 + hi.1) * 0.5);
    }

    /// How far to the left and down, and to the right and up, of the row's middle the bodies and
    /// what they hold are seen, units.
    fn reach(&self, desk: &Desk) -> ((f32, f32), (f32, f32)) {
        let (_, stop) = desk.long();
        // (A film's cut is short in it: it is looked at more closely.)
        let (stop, places) = match desk.acted() {
            Some(a) => (a.take.long(), FILMED),
            None if desk.strikes().is_some() || desk.done().is_some() || desk.witness.is_some() => {
                (stop, PLACES)
            }
            None => (stop, 1),
        };
        let turned = Mat4::from_rotation_z(self.turn.to_radians());
        let (so, co) = self.over.to_radians().sin_cos();
        let (back, up) = (Vec3::new(co, 0.0, so), Vec3::new(-so, 0.0, co));
        let mut out = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
        for place in 0..places {
            let t = stop * place as f32 / (places.max(PLACES) - 1) as f32;
            let all = desk.outlines(t);
            for (i, points) in all.iter().enumerate() {
                let to = Mat4::from_translation(self.place(i as f32 - 1.0)) * turned;
                for (p, about) in points {
                    let p = to.transform_point3(*p) - Vec3::Z * MIDDLE;
                    // (What is nearer to the camera is seen larger.)
                    let near = OFF / (OFF - p.dot(back)).max(1.0);
                    let (x, y) = (p.y * near, p.dot(up) * near);
                    out.0 = (out.0.0.min(x - about), out.0.1.min(y - about));
                    out.1 = (out.1.0.max(x + about), out.1.1.max(y + about));
                }
            }
        }
        out
    }

    /// Every body in a cell of its own, turned as this camera has them: the camera that sees them so,
    /// and where each stands. `free`: what the row would have had.
    pub fn sheet(&self, free: Rect, cells: &[Rect]) -> (Camera, Vec<Mat4>) {
        let (lo, hi) = match self.hands {
            true => ((-28.0, -MIDDLE), (28.0, MIDDLE)),
            false => self.seen,
        };
        let cell = cells.first().map_or((1.0, 1.0), |c| (c.w, c.h));
        // (A broader body than the one it was framed for has room too.)
        let least = ((hi.0 - lo.0) / cell.0).max((hi.1 - lo.1) / cell.1);
        let unit = least.max(1e-3) * BROADER;
        let camera = Camera {
            tall: unit * free.h,
            shift: (0.0, 0.0),
            hands: false,
            ..self.clone()
        };
        let (so, co) = self.over.to_radians().sin_cos();
        let up = Vec3::new(-so, 0.0, co);
        let (mx, my) = free.centre();
        let turned = Mat4::from_rotation_z(self.turn.to_radians());
        let place = |cell: &Rect| {
            let (x, y) = cell.centre();
            let right = (x - mx) * unit - (lo.0 + hi.0) * 0.5;
            let rise = (my - y) * unit - (lo.1 + hi.1) * 0.5;
            Mat4::from_translation(Vec3::Y * right + up * rise) * turned
        };
        (camera, cells.iter().map(place).collect())
    }

    pub fn drag(&mut self, dx: f32, dy: f32) {
        self.fixed = None;
        self.turn = (self.turn + dx * 0.4 + 180.0).rem_euclid(360.0) - 180.0;
        self.over = (self.over + dy * 0.3).clamp(-30.0, 89.0);
    }

    /// The row moved with the pointer, by pixels of a free part `high` pixels tall.
    pub fn pull(&mut self, dx: f32, dy: f32, high: f32) {
        self.fixed = None;
        let unit = self.tall / high.max(1.0);
        self.shift.0 += dx * unit;
        self.shift.1 -= dy * unit;
    }

    pub fn wheel(&mut self, turns: f32) {
        if turns != 0.0 {
            self.fixed = None;
        }
        self.tall = (self.tall * 0.88f32.powf(turns)).clamp(8.0, 400.0);
    }

    /// The place of the body `i` (-1, 0, 1) in the row.
    pub fn place(&self, i: f32) -> Vec3 {
        let (apart, tall) = self.base;
        let nearer = (apart * self.tall / tall).clamp(NEAREST, apart);
        Vec3::Y * (i * if self.hands { HANDS_APART } else { nearer })
    }

    /// Where each body stands, turned: its feet at the row's place, or its hand there.
    pub fn stands(&self, drawn: &[Drawn; 3]) -> [Mat4; 3] {
        let turned = Mat4::from_rotation_z(self.turn.to_radians());
        std::array::from_fn(|i| {
            let place = self.place(i as f32 - 1.0);
            let at = match self.hands {
                true => place + Vec3::Z * MIDDLE - turned.transform_point3(drawn[i].palm),
                false => place,
            };
            Mat4::from_translation(at) * turned
        })
    }

    /// Where the eye is, and how much of the frame a unit is, for a frame of `size` pixels with the
    /// row in the middle of `free`.
    fn stood(&self, size: (f32, f32), free: Rect) -> (Vec3, f32) {
        let unit = self.tall / free.h.max(1.0);
        let (so, co) = self.over.to_radians().sin_cos();
        let back = Vec3::new(co, 0.0, so);
        let up = Vec3::new(-so, 0.0, co);
        let (mx, my) = free.centre();
        let right = (size.0 * 0.5 - mx) * unit - self.shift.0;
        let rise = (my - size.1 * 0.5) * unit - self.shift.1;
        let eye = Vec3::Z * MIDDLE + back * OFF + Vec3::Y * right + up * rise;
        (eye, unit * size.1)
    }

    /// What brings a thing nearer to the eye and leaves it where it is seen and as large: it is
    /// before whatever else is there.
    pub fn before_all(&self, size: (f32, f32), free: Rect) -> Mat4 {
        let (eye, _) = self.stood(size, free);
        let nearer = Mat4::from_scale(Vec3::splat(BEFORE));
        Mat4::from_translation(eye) * nearer * Mat4::from_translation(-eye)
    }

    /// What the camera sees, with the row in the middle of `free`, in a frame
    /// of `size` pixels.
    pub fn sees(&self, size: (f32, f32), free: Rect) -> Mat4 {
        let (eye, whole) = self.stood(size, free);
        let half = (fov_y_deg().to_radians() * 0.5).tan();
        // (`view_proj_zoomed` divides the angle, not its tangent.)
        let angle = 2.0 * (whole * 0.5 / OFF).atan();
        let zoom = (2.0 * half.atan()) / angle;
        view_proj_zoomed(eye, 180.0, self.over, size.0 / size.1.max(1.0), zoom)
    }
}

impl Desk {
    /// Of each of the three bodies `t` seconds into what it does: points of it and of what it
    /// holds, in its own space, and how much there is about each.
    fn outlines(&self, t: f32) -> [Vec<(Vec3, f32)>; 3] {
        if self.single() && !self.alone() && self.witness.is_none() {
            // (The one in the middle, all through what it does.)
            let body = self.shown()[1];
            let scenes = [Some(self.scene(false)), self.game_scene()];
            let drawn = scenes.into_iter().flatten().map(|s| s.pose(body, t, 0.0));
            let points = drawn.flat_map(|d| self.outline(body, &d)).collect();
            let beside = self.companion_at(t).filter(|_| self.stands_beside());
            let beside = beside.map(|d| self.outline(body, &d)).unwrap_or_default();
            return [beside, points, Vec::new()];
        }
        if self.alone() {
            let both = [false, true].map(|against| self.acting(against, t));
            let body = self.shown()[1];
            let all = both.iter().flatten();
            let points = all.flat_map(|d| self.outline(body, d)).collect();
            return [Vec::new(), points, Vec::new()];
        }
        if let Some(drawn) = self.acted_out_at(false, t) {
            let bodies = self.shown();
            let there = |i: usize| i == 1 || !self.single();
            return std::array::from_fn(|i| match there(i) {
                true => self.outline(bodies[i], &drawn[i]),
                false => Vec::new(),
            });
        }
        // (The game's own beside a filmed one: the picture stands still when one takes the
        // other's place.)
        let mut all = self.outlines_of(&self.scene(false), t);
        if let Some(game) = self.game_scene() {
            let more = self.outlines_of(&game, t);
            all.iter_mut().zip(more).for_each(|(a, b)| a.extend(b));
        }
        all
    }

    fn outlines_of(&self, scene: &Scene<'_>, t: f32) -> [Vec<(Vec3, f32)>; 3] {
        (self.shown()).map(|body| self.outline(body, &scene.pose(body, t, 0.0)))
    }

    /// The same of one body as it is drawn.
    fn outline(&self, body: &Body, drawn: &Drawn) -> Vec<(Vec3, f32)> {
        let skin = skin_matrices(&body.pivots, body.mask, &drawn.pose);
        let joints = skin.iter().zip(&body.pivots).enumerate();
        let mut out: Vec<(Vec3, f32)> = joints
            .filter(|(i, _)| body.mask & (1 << i) != 0)
            .map(|(i, (m, p))| {
                let about = if i == bone::HEAD { SKULL } else { FLESH };
                (m.transform_point3(*p), about)
            })
            .collect();
        let off = drawn.off.zip(self.arms.off.as_ref());
        for (at, key) in [(drawn.right, &self.arms.right)].into_iter().chain(off) {
            let Some(o) = self.set.grip_of(key).map(|g| g.outline) else {
                continue;
            };
            // (How far it stands off its haft, at either end and between.)
            let about = o.spans.iter().flatten().fold(0.0f32, |a, b| a.max(*b));
            let along = [o.lo, (o.lo + o.hi) * 0.5, o.hi];
            out.extend(along.map(|x| (at.transform_point3(Vec3::X * x), about)));
        }
        out
    }
}
