//! The third-person eye (MODES.md 14): where it stands about the own body, so that it is
//! never inside the body, never behind a wall, a floor or a ceiling, and moves there
//! without a jump.
//!
//! The eye hangs on a boom. The boom starts at a **post** beside the head (over the right
//! shoulder in the action style, over the crown in the RPG one) and runs back from there.
//! In the open it is as long as its style says and the eye is where it always was. In a
//! narrow place the boom is shorter, down to nothing, and the eye is then at the post,
//! which is outside the body: a wall at the back brings the eye beside the head and not
//! into the back. When the post itself has no room, another one is taken.
//!
//! What is swept through the world is the lens, not a point: the eye and the corners of the
//! near plane, so the frame never cuts a wall open.
//!
//! The RPG style looks at the body from above and keeps the whole of it in the picture, its
//! feet on one line of the frame (over what the HUD has there). Its answer to a wall is to
//! rise before it comes nearer (`Orbit`); the boom shortens only where it cannot rise.

use glam::{Vec2, Vec3};
use gm_core::geom::Capsule;
use gm_core::movement::yaw_vectors;
use gm_core::sim::view_dir;
use gm_core::trace::{CollisionWorld, Hull};

/// The action style's boom and post (VOCABULARY.md 9): behind, to the right of the eyes
/// and over them.
pub const BACK: f32 = 110.0;
pub const SIDE: f32 = 24.0;
pub const RISE: f32 = 12.0;
/// How far over the crown the eye passes a body, and how far before the face it stands
/// where there is room for it nowhere else.
const OVER: f32 = 10.0;
const AHEAD: f32 = 26.0;
/// The body's shoulders, to each side of the head and under it: what the boom keeps in
/// sight, so that no jamb stands before half of the body.
const SHOULDER: f32 = 9.0;
const NECK: f32 = 8.0;
const SHIN: f32 = 8.0;
const WALL_SIDE: f32 = 24.0;
const WALKED_ON: f32 = 0.7;
/// The eye keeps this far from what stopped it.
const SKIN: f32 = 1.0;
/// A post is taken when the eye clears the body's box by this much, to the side and over
/// the top: the eye may pass nearer on its way from one post to another.
const CLEAR_SIDE: f32 = 0.8;
const CLEAR_TOP: f32 = 5.0;
/// The whole boom is drawn in within this many seconds of a wall that is coming, and let
/// out again at the slower pace.
const IN_SECS: f32 = 0.2;
const OUT_SECS: f32 = 0.22;
/// How far ahead the eye looks along its own turn and the body's walk, seconds.
const AHEAD_SECS: [f32; 4] = [0.05, 0.10, 0.15, 0.20];
/// The post moves over to its new place at this pace (a time constant), and goes back to
/// the style's own once that has had room for `BACK_SECS`.
const POST_SECS: f32 = 0.06;
const BACK_SECS: f32 = 0.25;
/// A turn and a walk are told from noise by the last frames together (a time constant).
const RATE_SECS: f32 = 0.05;
/// Moved further than this between two frames, the body was put there: the eye goes along.
const PUT: f32 = 96.0;
/// How steep the orbit gets by itself before a wall, degrees: at first, with the horizon
/// still in the frame; and at the most, with some twelve metres of the way ahead. Between the
/// two it comes nearer, to this share of its distance and no nearer than this, where the body
/// is two fifths of the frame high. (`answer`: a way of three parts, each tried in so many
/// steps.)
const STEEP: f32 = 34.0;
const STEEPEST: f32 = 72.0;
const CLOSE_SHARE: f32 = 0.3;
const CLOSE: f32 = 80.0;
const STEPS: u32 = 5;
const NEAREST: f32 = 60.0;
/// The whole distance, but for what the sweeps are rough by.
const FREE: f32 = 0.99;
/// It rises, and comes nearer, at this pace (a time constant), for a wall that is so far
/// ahead of the turn and the walk; and goes back at that one, slowly: through a row of narrow
/// rooms it stays up and does not nod.
const RISE_SECS: f32 = 0.15;
const SOON_SECS: [f32; 4] = [0.0, 0.15, 0.3, 0.45];
const SINK_SECS: f32 = 1.5;
/// Another style's eye takes over in this long.
const SETTLE_SECS: f32 = 0.45;
/// The own body is seen through when the eye is nearer to it than `WHOLE`, all but gone
/// at `GONE` (units from the eye to the line from its feet to its crown).
const WHOLE: f32 = 46.0;
const GONE: f32 = 22.0;
const FAINT: f32 = 0.12;
/// So much is drawn of another body that stands between the eye and the own one: who it is
/// can still be seen.
const THINNED: f32 = 0.3;
/// Nothing of any body is drawn nearer to the third person's eye than this (units of
/// depth), and all of it from twice that. It is over the near plane, which so never cuts a
/// body open.
pub const DISSOLVE: f32 = 8.0;

/// How the eye follows (MODES.md 2).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Follow {
    /// Over the shoulder, the action style.
    Shoulder,
    /// Round the body, the RPG style (MODES.md 5.5).
    Orbit(Orbit),
}

/// The RPG style's place for the eye: this far from the body, the body's feet standing on
/// this line of the frame, from its middle (0) to its lower edge (1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Orbit {
    pub dist: f32,
    pub feet: f32,
}

/// The eye as a thing with a size, its points from the eye's own.
#[derive(Clone, Copy, Debug)]
struct Lens {
    /// The middle and the corners of the near plane: what nothing may stand before.
    frame: [Vec3; 5],
    /// The eye and corners a little wider: what is swept through the world.
    swept: [Vec3; 5],
}

/// The body this frame, and the way one looks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seat {
    /// The hull's origin as drawn.
    pub centre: Vec3,
    /// The body's own eye, straight over the origin.
    pub head: Vec3,
    /// How far the body reaches over its eye.
    pub crown: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub follow: Follow,
    /// Half the near plane, across and up (`render::near_half`).
    pub lens: Vec2,
}

/// Where the eye is, how far down it looks (the seat's pitch, or steeper: the RPG style
/// before a wall), and how much of the own body is drawn (1: all of it, 0: none).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    pub eye: Vec3,
    pub pitch: f32,
    pub body: f32,
}

/// A post beside the head.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Post {
    Right,
    Over,
    Left,
    Front,
    Behind,
}

impl Post {
    /// From the head: ahead, to the right, up.
    fn at(self, crown: f32) -> Vec3 {
        // Over the shoulder, and over the crown of the tall: the eye may pass there.
        let rise = RISE.max(crown + 2.0);
        match self {
            Post::Right => Vec3::new(0.0, SIDE, rise),
            Post::Left => Vec3::new(0.0, -SIDE, rise),
            Post::Over => Vec3::new(0.0, 0.0, crown + OVER),
            Post::Front => Vec3::new(AHEAD, 0.0, 4.0),
            Post::Behind => Vec3::new(-AHEAD, 0.0, 4.0),
        }
    }
}

impl Follow {
    /// The posts in the order they are tried.
    fn posts(self) -> [Post; 5] {
        let (first, second) = match self {
            Follow::Shoulder => (Post::Right, Post::Over),
            Follow::Orbit(_) => (Post::Over, Post::Right),
        };
        [first, second, Post::Left, Post::Front, Post::Behind]
    }
}

impl Seat {
    /// The boom from the post at `at`, whole: back along the view, and in the orbit to
    /// where the body's feet stand on their line of the frame, less of that the further the
    /// post is to a side.
    fn boom(&self, at: Vec3) -> Vec3 {
        let back = -view_dir(self.yaw, self.pitch);
        match self.follow {
            Follow::Shoulder => back * BACK,
            Follow::Orbit(o) => {
                let post = self.head + Vec3::Z * Post::Over.at(self.crown).z;
                let rest = self.over_the_feet(o) - post - back * o.dist;
                let over = 1.0 - (at.truncate().length() / SIDE).min(1.0);
                back * o.dist + rest * over
            }
        }
    }

    /// Where the orbit has its eye in the open: `dist` from the body's middle along the
    /// view, and as far over that line as has the feet on theirs.
    fn over_the_feet(&self, o: Orbit) -> Vec3 {
        let ahead = view_dir(self.yaw, self.pitch);
        let (_, right) = yaw_vectors(self.yaw);
        let feet = Hull::Player.mins().z;
        let (sin, cos) = self.pitch.to_radians().sin_cos();
        let line = o.feet * self.lens.y / crate::render::NEAR;
        let over = line * (o.dist - feet * sin) + feet * cos;
        self.centre - ahead * o.dist + right.cross(ahead) * over
    }

    fn lens(&self) -> Lens {
        let ahead = view_dir(self.yaw, self.pitch);
        let (_, right) = yaw_vectors(self.yaw);
        let (x, y) = (right * self.lens.x, right.cross(ahead) * self.lens.y);
        let mid = ahead * crate::render::NEAR;
        let corners = [x + y, y - x, x - y, -x - y];
        Lens {
            frame: [
                mid,
                mid + corners[0],
                mid + corners[1],
                mid + corners[2],
                mid + corners[3],
            ],
            // A little more than the frame shows, so that a wall alongside is not touched.
            swept: [
                Vec3::ZERO,
                mid + corners[0] * 1.08,
                mid + corners[1] * 1.08,
                mid + corners[2] * 1.08,
                mid + corners[3] * 1.08,
            ],
        }
    }

    /// The body's box: the hull's sides and feet, the body's own top.
    fn body(&self, side: f32, top: f32) -> (Vec3, Vec3) {
        let (lo, hi) = (Hull::Player.mins(), Hull::Player.maxs());
        let grown = Vec3::new(side, side, 0.0);
        let mut max = self.centre + hi + grown;
        max.z = self.head.z + self.crown + top;
        (self.centre + lo - grown, max)
    }

    fn shins(&self) -> Vec3 {
        self.centre + Vec3::Z * (Hull::Player.mins().z + SHIN)
    }

    fn in_body(&self, p: Vec3) -> bool {
        let (lo, hi) = self.body(0.0, 0.0);
        p.cmpgt(lo).all() && p.cmplt(hi).all()
    }

    /// The seat in `secs` seconds, should the turn and the walk go on: no further than the
    /// body can walk.
    fn then(&self, world: &dyn CollisionWorld, rates: &Rates, secs: f32) -> Seat {
        let to = self.centre + rates.walk * secs;
        let walked = world.trace(Hull::Crouch, self.centre, to).end - self.centre;
        Seat {
            centre: self.centre + walked,
            head: self.head + walked,
            yaw: self.yaw + rates.turn.x * secs,
            pitch: (self.pitch + rates.turn.y * secs).clamp(-89.0, 89.0),
            ..*self
        }
    }
}

/// How the view turns (degrees a second, yaw and pitch) and the body walks.
#[derive(Clone, Copy, Debug, Default)]
struct Rates {
    turn: Vec2,
    walk: Vec3,
}

impl Rates {
    /// Nothing moves that a wall could come nearer by.
    fn still(&self) -> bool {
        self.turn.length() < 2.0 && self.walk.length() < 4.0
    }
}

/// The free length of `by` for the lens swept along it from `from`, and the face that
/// ends it.
fn sweep(world: &dyn CollisionWorld, lens: &Lens, from: Vec3, by: Vec3) -> (f32, Vec3) {
    let whole = by.length();
    let (mut free, mut face) = (1.0f32, Vec3::ZERO);
    for p in &lens.swept {
        let tr = world.trace(Hull::Point, from + *p, from + *p + by);
        if tr.start_solid {
            return (0.0, Vec3::ZERO);
        }
        if tr.fraction < free {
            (free, face) = (tr.fraction, tr.plane_normal);
        }
    }
    if free < 1.0 {
        ((free * whole - SKIN).max(0.0), face)
    } else {
        (whole, face)
    }
}

/// Where the lens gets to from `from` by `by`, along a wall it meets and not only to it.
fn slide(world: &dyn CollisionWorld, lens: &Lens, from: Vec3, by: Vec3) -> Vec3 {
    let dir = by.normalize_or_zero();
    let (far, face) = sweep(world, lens, from, by);
    let at = from + dir * far;
    let rest = by - dir * far;
    let along = rest - face * rest.dot(face);
    if face == Vec3::ZERO || along.length_squared() < 0.01 {
        return at;
    }
    at + along.normalize_or_zero() * sweep(world, lens, at, along).0
}

/// The share of the orbit's boom that is free for a seat, from over the crown.
fn free_share(world: &dyn CollisionWorld, seat: &Seat) -> f32 {
    let (post, lens) = (Post::Over.at(seat.crown), seat.lens());
    let boom = seat.boom(post);
    // (Under a low ceiling the post is lower, as in `Stand::new`.)
    let foot = seat.head + Vec3::Z * sweep(world, &lens, seat.head, post).0;
    let share = sweep(world, &lens, foot, boom).0 / boom.length().max(1.0);
    if share < 1.0 {
        return share;
    }
    // Free, and with both shoulders in sight from its end.
    let stand = Stand::new(world, seat, post, (0.0, 0.0));
    stand.map_or(0.0, |s| s.share()).min(1.0)
}

type Answer = (f32, f32);

/// What the orbit does about the walls round a seat: how many degrees steeper it looks, and
/// the share of its distance that it keeps. It goes a way of three parts until its whole boom
/// is free: up to `STEEP`; nearer, to `CLOSE`; and up again to `STEEPEST`. Where no part of the way has room it is
/// where the most of the boom is. (Nearer than `NEAREST` it does not plan to be: what is
/// missing then is the boom's to give.)
fn answer(world: &dyn CollisionWorld, seat: &Seat, o: Orbit) -> Answer {
    let least = (NEAREST / o.dist).min(1.0);
    let put = |(rise, near): Answer| Seat {
        pitch: seat.pitch + rise,
        follow: Follow::Orbit(Orbit {
            dist: o.dist * near,
            ..o
        }),
        ..*seat
    };
    let free = |at| free_share(world, &put(at));
    let inside = |at: Answer, legs: bool| {
        let seat = put(at);
        let eye = seat.over_the_feet(Orbit {
            dist: o.dist * at.1,
            ..o
        });
        if walled_off(world, &seat, eye) || (legs && !clear(world, eye, seat.shins())) {
            return 0.0;
        }
        free_share(world, &seat)
    };
    let (steep, top) = (
        (STEEP - seat.pitch).max(0.0),
        (STEEPEST - seat.pitch).max(0.0),
    );
    let close = (CLOSE / o.dist).clamp(CLOSE_SHARE, 1.0);
    let way = |t: f32| match t {
        ..1.0 => (steep * t, 1.0),
        1.0..2.0 => (steep, 1.0 + (close - 1.0) * (t - 1.0)),
        _ => (steep + (top - steep) * (t - 2.0), close),
    };
    first_free(2, way, |at| inside(at, true))
        .or_else(|_| first_free(3, way, |at| inside(at, false)))
        .or_else(|_| first_free(3, way, free))
        .unwrap_or_else(|((rise, near), share)| (rise, (near * share).max(least)))
}

fn first_free(
    parts: u32,
    way: impl Fn(f32) -> Answer,
    free: impl Fn(Answer) -> f32,
) -> Result<Answer, (Answer, f32)> {
    let mut best = (way(0.0), free(way(0.0)));
    if best.1 >= FREE {
        return Ok(best.0);
    }
    let mut below = 0.0;
    for k in 1..=parts * STEPS {
        let t = k as f32 / STEPS as f32;
        let share = free(way(t));
        if share >= FREE {
            let (mut low, mut high) = (below, t);
            for _ in 0..3 {
                let mid = (low + high) * 0.5;
                if free(way(mid)) >= FREE {
                    high = mid;
                } else {
                    low = mid;
                }
            }
            return Ok(way(high));
        }
        if share * way(t).1 > best.1 * best.0.1 {
            best = (way(t), share);
        }
        below = t;
    }
    Err(best)
}

fn walled_off(world: &dyn CollisionWorld, seat: &Seat, eye: Vec3) -> bool {
    let crown = seat.head + Vec3::Z * seat.crown;
    let level = Vec3::new(eye.x, eye.y, crown.z.min(eye.z));
    let (_, right) = yaw_vectors(seat.yaw);
    [0.0, WALL_SIDE, -WALL_SIDE].into_iter().all(|side| {
        let by = right * side;
        let tr = world.trace(Hull::Point, crown + by, level + by);
        tr.start_solid || (tr.fraction < 1.0 && tr.plane_normal.z < WALKED_ON)
    })
}

fn clear(world: &dyn CollisionWorld, from: Vec3, to: Vec3) -> bool {
    let tr = world.trace(Hull::Point, from, to);
    tr.fraction >= 1.0 && !tr.start_solid
}

/// Whether an eye there has a clear line to the head, and nothing before its near plane.
fn sees(world: &dyn CollisionWorld, lens: &Lens, head: Vec3, eye: Vec3) -> bool {
    clear(world, head, eye) && lens.frame.iter().all(|p| clear(world, eye, eye + *p))
}

/// Where a line enters and leaves a box, as lengths along `dir` from `from`.
fn through(from: Vec3, dir: Vec3, (lo, hi): (Vec3, Vec3)) -> Option<(f32, f32)> {
    let (mut enter, mut leave) = (f32::NEG_INFINITY, f32::INFINITY);
    for a in 0..3 {
        if dir[a].abs() < 1e-6 {
            if from[a] <= lo[a] || from[a] >= hi[a] {
                return None;
            }
            continue;
        }
        let (p, q) = ((lo[a] - from[a]) / dir[a], (hi[a] - from[a]) / dir[a]);
        enter = enter.max(p.min(q));
        leave = leave.min(p.max(q));
    }
    (enter < leave && leave > 0.0).then_some((enter, leave))
}

/// A post as the walls let it stand, and the boom from it.
struct Stand {
    lens: Lens,
    /// The head, lowered from a ceiling the lens would touch, and the shoulders.
    head: Vec3,
    shoulders: [Vec3; 2],
    foot: Vec3,
    dir: Vec3,
    whole: f32,
    /// How long the boom may be here, and between which lengths it would end in the body.
    free: f32,
    body: Option<(f32, f32)>,
    /// The eye may stand at the post itself.
    good: bool,
}

impl Stand {
    /// The post `at` (from the head: ahead, right, up) and the longest boom from it that
    /// leaves the eye outside the body's box grown by `side` and `top`, with a clear line
    /// to the head. `None` when there is no such place.
    fn new(
        world: &dyn CollisionWorld,
        seat: &Seat,
        at: Vec3,
        (side, top): (f32, f32),
    ) -> Option<Stand> {
        let lens = seat.lens();
        // The head under a ceiling lower than the lens is high: from a little lower.
        let reach = lens.swept.iter().fold(0.0f32, |a, p| a.max(p.z)) + SKIN;
        let over = world.trace(Hull::Point, seat.head, seat.head + Vec3::Z * reach);
        let head = seat.head - Vec3::Z * (reach * (1.0 - over.fraction));
        // Out to the side, then up: a low ceiling costs height and not the side.
        let (ahead, right) = yaw_vectors(seat.yaw);
        let out = ahead * at.x + right * at.y;
        let mut foot = slide(world, &lens, head, out);
        foot.z += sweep(world, &lens, foot, Vec3::Z * at.z).0;
        // At the very edge of a wall the lens may still hang over it: a little nearer.
        let mut good = sees(world, &lens, head, foot);
        for _ in 0..4 {
            if good {
                break;
            }
            foot = head + (foot - head) * 0.75;
            good = sees(world, &lens, head, foot);
        }
        let boom = seat.boom(at);
        let (whole, dir) = (boom.length(), boom.normalize_or_zero());
        let mut free = sweep(world, &lens, foot, boom).0;
        let body = through(foot, dir, seat.body(side, top));
        if let Some((enter, leave)) = body
            && free < leave
        {
            if enter < 0.0 {
                return None;
            }
            free = free.min(enter);
        }
        let mut stand = Stand {
            lens,
            head,
            shoulders: [SHOULDER, -SHOULDER].map(|s| head + right * s - Vec3::Z * NECK),
            foot,
            dir,
            whole,
            free,
            body,
            good,
        };
        stand.free = stand.before(world, free);
        Some(stand)
    }

    /// The boom at this length, or as much of it as ends before something beside it that
    /// hides the head or a shoulder or stands in the lens.
    fn before(&self, world: &dyn CollisionWorld, far: f32) -> f32 {
        let good = |far: f32| {
            let eye = self.foot + self.dir * far;
            sees(world, &self.lens, self.head, eye)
                && self.shoulders.iter().all(|s| clear(world, *s, eye))
        };
        if good(far) {
            return far;
        }
        let (mut near, mut far) = (0.0, far);
        for _ in 0..7 {
            let mid = (near + far) * 0.5;
            if good(mid) {
                near = mid;
            } else {
                far = mid;
            }
        }
        near
    }

    /// The share of the whole boom that is free.
    fn share(&self) -> f32 {
        self.free / self.whole.max(1.0)
    }

    /// The eye with this share of the boom out: before the body or behind it, whichever is
    /// nearer, where that would be in it. `None` where it may not be after all.
    fn eye(&self, world: &dyn CollisionWorld, seat: &Seat, share: f32) -> Option<Vec3> {
        let mut far = (share * self.whole).min(self.free);
        if let Some((enter, leave)) = self.body
            && far > enter
            && far < leave
        {
            let before = enter > 0.0 && (far - enter < leave - far || self.free < leave);
            far = if before { enter } else { leave };
        }
        let eye = self.foot + self.dir * self.before(world, far);
        (!seat.in_body(eye) && sees(world, &self.lens, self.head, eye)).then_some(eye)
    }
}

/// The eye of the third person: what it keeps from one frame to the next.
#[derive(Clone, Copy, Debug)]
pub struct Rig {
    /// The post it is at or on its way to, and where it is now (ahead, right, up).
    post: Post,
    at: Vec3,
    /// The share of the boom that is out.
    out: f32,
    /// How long the style's own post has had room, while another is in use.
    room: f32,
    rates: Rates,
    last: Option<Seat>,
    /// The orbit's answer to the walls as it is now (`answer`).
    rise: f32,
    near: f32,
    /// The eye from the head (ahead, right, up) as the last frame had it; and where another
    /// style had it, while the eye comes from there, and for how long it has.
    held: Vec3,
    settle: Option<(Vec3, f32)>,
}

impl Default for Rig {
    fn default() -> Rig {
        Rig {
            post: Post::Right,
            at: Vec3::ZERO,
            out: 1.0,
            room: 0.0,
            rates: Rates::default(),
            last: None,
            rise: 0.0,
            near: 1.0,
            held: Vec3::ZERO,
            settle: None,
        }
    }
}

const GROWN: (f32, f32) = (CLEAR_SIDE, CLEAR_TOP);

impl Rig {
    /// The eye at rest: what a view with no yesterday is drawn from.
    pub fn still(world: &dyn CollisionWorld, seat: &Seat) -> Shot {
        Rig::default().frame(world, seat, 0.0)
    }

    /// The view is taken up anew at the next frame (the first person, another zone).
    pub fn forget(&mut self) {
        self.last = None;
    }

    /// The first person's style was left for this one: the eye comes out of the head.
    pub fn leave_the_head(&mut self) {
        self.last = None;
        self.settle = Some((Vec3::ZERO, 0.0));
    }

    /// One frame: the eye's place for this seat, `dt` seconds after the last.
    pub fn frame(&mut self, world: &dyn CollisionWorld, wish: &Seat, dt: f32) -> Shot {
        let put = self
            .last
            .is_some_and(|l| l.centre.distance(wish.centre) > PUT);
        let other =
            |l: Seat| std::mem::discriminant(&l.follow) != std::mem::discriminant(&wish.follow);
        if put {
            self.settle = None;
        } else if self.last.is_some_and(other) {
            self.settle = Some((self.held, 0.0));
        }
        let fresh = put || self.last.is_none_or(other);
        self.measure(wish, dt, fresh);
        self.rise_before(world, wish, dt, fresh);
        let seat = &self.risen(wish);
        self.choose(world, seat, dt, fresh);
        let stand = self.reach(world, seat, dt, fresh);
        self.last = Some(*wish);
        let eye = self.place(world, seat, stand);
        let eye = self.settled(world, seat, eye, dt);
        let (ahead, right) = yaw_vectors(seat.yaw);
        let by = eye - seat.head;
        self.held = Vec3::new(by.dot(ahead), by.dot(right), by.z);
        Shot {
            eye,
            pitch: seat.pitch,
            body: body_seen(seat, eye),
        }
    }

    /// The eye for `seat` as the rig stands, moving nothing on: what the aim of a tick is
    /// taken from, so that it goes where the frame's middle shows.
    pub fn eye(&self, world: &dyn CollisionWorld, seat: &Seat) -> Vec3 {
        if self.last.is_none() {
            return Rig::still(world, seat).eye;
        }
        let seat = &self.risen(seat);
        self.place(world, seat, self.stand(world, seat))
    }

    /// How much is drawn of another body for an eye there: little of one that stands between
    /// it and the own body, and as of the own body where the eye is as near.
    pub fn shows(&self, eye: Vec3, other: &Capsule) -> f32 {
        let Some(own) = self.last else { return 1.0 };
        let feet = own.centre + Vec3::Z * (Hull::Player.mins().z + 10.0);
        let hides = |p: Vec3| {
            let to = p - eye;
            let far = to.truncate().length();
            let along = to.truncate() / far.max(1.0);
            let by = (other.center() - eye).truncate();
            let at = by.dot(along);
            let z = eye.z + to.z * at / far.max(1.0);
            let (low, high) = (other.a.z.min(other.b.z), other.a.z.max(other.b.z));
            at > 0.0
                && at < far - 8.0
                && by.perp_dot(along).abs() < other.radius + 2.0
                && z > low - other.radius
                && z < high + other.radius
        };
        let between = [feet, own.centre, own.head].into_iter().any(hides);
        let axis = Vec3::new(
            other.a.x,
            other.a.y,
            eye.z
                .clamp(other.a.z.min(other.b.z), other.a.z.max(other.b.z)),
        );
        near_seen(eye.distance(axis)).min(if between { THINNED } else { 1.0 })
    }

    /// The seat with the orbit's answer to the walls in it.
    fn risen(&self, seat: &Seat) -> Seat {
        let Follow::Orbit(o) = seat.follow else {
            return *seat;
        };
        Seat {
            pitch: (seat.pitch + self.rise).min(seat.pitch.max(STEEPEST)),
            follow: Follow::Orbit(Orbit {
                dist: o.dist * self.near,
                ..o
            }),
            ..*seat
        }
    }

    /// The orbit's answer to the walls round this seat, and to those that the turn and the
    /// walk are bringing.
    fn rise_before(&mut self, world: &dyn CollisionWorld, seat: &Seat, dt: f32, fresh: bool) {
        let Follow::Orbit(o) = seat.follow else {
            (self.rise, self.near) = (0.0, 1.0);
            return;
        };
        let (mut rise, mut near) = (0.0f32, 1.0f32);
        let soon = if self.rates.still() {
            1
        } else {
            SOON_SECS.len()
        };
        for secs in &SOON_SECS[..soon] {
            let (r, n) = answer(world, &seat.then(world, &self.rates, *secs), o);
            (rise, near) = (rise.max(r), near.min(n));
        }
        if fresh {
            (self.rise, self.near) = (rise, near);
            return;
        }
        let part = |quick: bool| 1.0 - (-dt / if quick { RISE_SECS } else { SINK_SECS }).exp();
        self.rise += (rise - self.rise) * part(rise > self.rise);
        self.near += (near - self.near) * part(near < self.near);
    }

    /// The eye on its way from where another style had it.
    fn settled(&mut self, world: &dyn CollisionWorld, seat: &Seat, eye: Vec3, dt: f32) -> Vec3 {
        let Some((from, secs)) = &mut self.settle else {
            return eye;
        };
        *secs += dt;
        let t = *secs / SETTLE_SECS;
        if t >= 1.0 {
            self.settle = None;
            return eye;
        }
        let (ahead, right) = yaw_vectors(seat.yaw);
        let from_head = *from == Vec3::ZERO;
        let start = seat.head + ahead * from.x + right * from.y + Vec3::Z * from.z;
        let at = start.lerp(eye, t * t * (3.0 - 2.0 * t));
        let good = (from_head || !seat.in_body(at)) && sees(world, &seat.lens(), seat.head, at);
        if good { at } else { eye }
    }

    /// The post as it is now, for a seat.
    fn stand(&self, world: &dyn CollisionWorld, seat: &Seat) -> Option<Stand> {
        Stand::new(world, seat, self.at, (0.0, 0.0))
    }

    /// How the view turns and the body walks, from the last frame to this.
    fn measure(&mut self, seat: &Seat, dt: f32, fresh: bool) {
        let Some(last) = self.last.filter(|_| !fresh && dt > 0.0) else {
            self.rates = Rates::default();
            return;
        };
        let turned = (seat.yaw - last.yaw + 180.0).rem_euclid(360.0) - 180.0;
        let turn = Vec2::new(turned, seat.pitch - last.pitch) / dt;
        let walk = (seat.centre - last.centre) / dt;
        let part = 1.0 - (-dt / RATE_SECS).exp();
        self.rates.turn += (turn - self.rates.turn) * part;
        self.rates.walk += (walk - self.rates.walk) * part;
    }

    /// The post: the first of the style's with room now and a moment from now. One that is
    /// in use stays until a better one has had room for a while.
    fn choose(&mut self, world: &dyn CollisionWorld, seat: &Seat, dt: f32, fresh: bool) {
        let moves = !self.rates.still();
        let soon = [AHEAD_SECS[1], AHEAD_SECS[3]].map(|s| seat.then(world, &self.rates, s));
        let has = |s: &Seat, p: Post| {
            Stand::new(world, s, p.at(s.crown), GROWN).is_some_and(|stand| stand.good)
        };
        let posts = seat.follow.posts();
        let first = posts
            .into_iter()
            .find(|p| has(seat, *p) && (!moves || soon.iter().all(|s| has(s, *p))))
            .or_else(|| posts.into_iter().find(|p| has(seat, *p)));
        let first = first.unwrap_or(Post::Front);
        let place = |p: Post| posts.iter().position(|q| *q == p);
        if fresh || place(first) > place(self.post) {
            self.post = first;
            self.room = 0.0;
        } else if first != self.post {
            self.room += dt;
            if self.room >= BACK_SECS {
                self.post = first;
                self.room = 0.0;
            }
        } else {
            self.room = 0.0;
        }
        let to = self.post.at(seat.crown);
        if fresh {
            self.at = to;
            return;
        }
        self.at += (to - self.at) * (1.0 - (-dt / POST_SECS).exp());
        // Round the head and not through it.
        let shape = Vec3::new(AHEAD, AHEAD, seat.crown + OVER);
        let share = (self.at / shape).length();
        if share < 1.0 {
            self.at = if share > 0.01 {
                self.at / share
            } else {
                Vec3::Z * shape.z
            };
        }
    }

    /// The boom: in before a wall that the turn or the walk is bringing, out when it has
    /// gone. What is so now is `place`'s to hold; the post as it is now goes with it.
    fn reach(
        &mut self,
        world: &dyn CollisionWorld,
        seat: &Seat,
        dt: f32,
        fresh: bool,
    ) -> Option<Stand> {
        let stand = self.stand(world, seat);
        let now = stand.as_ref().map_or(0.0, Stand::share);
        if fresh {
            self.out = now;
            return stand;
        }
        let mut most = 1.0f32;
        if !self.rates.still() {
            // Seen that far ahead, the wall is there no earlier than the step before.
            let mut from = 0.0;
            for secs in AHEAD_SECS {
                let then = self.stand(world, &seat.then(world, &self.rates, secs));
                let share = then.map_or(0.0, |s| s.share());
                most = most.min(share + from / IN_SECS);
                from = secs;
            }
        }
        if self.out > most {
            self.out = most.max(self.out - dt / IN_SECS);
        } else {
            let goal = most.min(now);
            if goal > self.out {
                self.out += (goal - self.out) * (1.0 - (-dt / OUT_SECS).exp());
            }
        }
        self.out = self.out.min(now);
        stand
    }

    /// The eye where the rig has it, held to what is so for this seat: outside the body,
    /// before every wall. Where the way between two posts has no room, at the post; where
    /// no post has any, in the head (the body is then not drawn).
    fn place(&self, world: &dyn CollisionWorld, seat: &Seat, stand: Option<Stand>) -> Vec3 {
        stand
            .and_then(|s| s.eye(world, seat, self.out))
            .or_else(|| {
                let posts = seat.follow.posts().into_iter();
                posts
                    .filter_map(|p| Stand::new(world, seat, p.at(seat.crown), GROWN))
                    .find_map(|s| s.eye(world, seat, self.out))
            })
            .unwrap_or(seat.head)
    }
}

/// How far a body of this frame reaches over its eye, standing or crouched (its hitbox's
/// top, 24 units of it under the hull's origin and the eye 22 over that).
pub fn crown(frame: gm_core::vocab::ArchetypeFrame) -> f32 {
    frame.capsule().1 + Hull::Player.mins().z - Hull::Player.eye_height()
}

/// How much of the own body is drawn for an eye there: all of it from `WHOLE` on, next to
/// nothing at `GONE`, and nothing from within.
fn body_seen(seat: &Seat, eye: Vec3) -> f32 {
    if seat.in_body(eye) {
        return 0.0;
    }
    let feet = seat.centre.z + Hull::Player.mins().z;
    let crown = seat.head.z + seat.crown;
    let nearest = Vec3::new(seat.centre.x, seat.centre.y, eye.z.clamp(feet, crown));
    near_seen(eye.distance(nearest))
}

/// The same for an eye this far from the line through a body.
fn near_seen(far: f32) -> f32 {
    let t = ((far - GONE) / (WHOLE - GONE)).clamp(0.0, 1.0);
    FAINT + (1.0 - FAINT) * t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests;
