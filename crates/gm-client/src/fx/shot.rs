//! The moment a body lets a bolt go (LOOK.md 13.14: a bolt's `release`): a string's snap, a
//! muzzle's flash and the smoke that hangs after it. It is made at what the body holds, on the
//! pose of that frame, and stays there in the air; its forward is the way of the shot, up and
//! down with it. The own one is told by the prediction on the tick of the press; another's by
//! its one tick of a cast where a frame has it, else by the first sight of its bolt.
//!
//! In the first person the weapon is the view's, close to the eye: what leaves it is drawn
//! smaller, and nothing of it is drawn where the player looks.
//!
//! And where a bullet met the world: the zone's own word (`FromZone::Impact`), which names no
//! ability, drawn by the `impact` of the last firearm seen to shoot.

use std::collections::HashMap;

use glam::{Quat, Vec3};
use gm_core::trace::{CollisionWorld, Hull};
use gm_model::fx::{Beat, Row, Shape};

use super::recipes::{Book, Ctx, Maker, Of, PROJECTILE, Pass, Place, TIP};
use super::{AT_ONCE, BULLET, By, Effects, Fighter, FxMesh, Rgba, Side, Tracer};
use crate::avatars::OWN;

/// Two shots of one body no further apart than this are one, told twice (its cast and its bolt,
/// or the bolts of a volley): less than the fastest firearm's cycle.
const ONE_SHOT: f32 = 0.08;
/// Another's bolt first seen further than this from its body, in seconds of its flight, was not
/// let go now: it came into sight.
const FRESH_SECS: f32 = 0.3;
/// What leaves the weapon in the view, against the same seen from outside: its size, and how
/// much of it there is.
const IN_VIEW: (f32, f32) = (0.55, 0.8);
/// Nothing of it within the first of these of the line of the look, all of it from the second
/// (tangents: at 1920 pixels and a right angle of view 24 and 77 of them).
const CLEAR: (f32, f32) = (0.025, 0.08);
/// It goes this much outward of the look, to the side the weapon is on [radians]: smoke that
/// rolls straight ahead rolls onto what is aimed at.
const OUTWARD: f32 = 0.3;
/// It stays at the muzzle this long, while the weapon kicks, and hangs in the air after.
const KICK_SECS: f32 = 0.1;
/// A bullet's line is no wider than this at a unit from the eye: near it, it is a hair.
const HAIR: f32 = 0.0011;

/// A ball's end that is told this much after or before its shot is that shot's [s]; and how
/// old the line to it is as it is first drawn.
const SAME_SHOT: f32 = 0.25;
const LINE_SECS: f32 = 0.02;

/// How far before the middle of a body its skin is, about.
const BODY_HALF: f32 = 5.0;
/// And how far before it a ball's spark is, which must not be inside it.
const BEFORE_IT: f32 = 9.0;

/// A bolt's trail nearer to the eye than this is narrower by the square of the share: half its
/// width at seven tenths of it, a hair at the eye. And a bolt the zone tells of is drawn as much
/// smaller as it is nearer than this, to `BOLT_LEAST` of itself at the least: as large to the
/// eye as it is this far off. (One thrown from beside the eye at whom it looks at lay across a
/// third of the view as a pale fan for four frames, its wake too, and its halo was a fifth of
/// the view across: the join's films of two venomers, 2027-01-01. What flies at the Action
/// camera's distance and farther, 150 units, is as it was.)
pub(super) const TRAIL_NEAR: f32 = 120.0;
const BOLT_LEAST: f32 = 0.12;

/// A ball's spark nearer to the eye than this is as much smaller, to this share at the least: one
/// shot at arm's length in the first person filled the view.
const NEAR: f32 = 220.0;
const NEAR_LEAST: f32 = 0.3;

/// How far from each other the bolts of one shot are drawn, side by side: a volley's leave the
/// one string within a degree or two, and lay on each other for half their way.
const LANE: f32 = 8.0;

/// How much farther than it was last seen another's bolt may have come before it met a wall, in
/// seconds of its flight, and from how far behind there the wall is looked for.
const UNSEEN_SECS: f32 = 0.12;
const BACK: f32 = 4.0;

/// One such moment in the air.
struct Muzzle {
    key: u32,
    look: u16,
    place: Place,
    row: Row,
    ctx: Ctx,
    age: f32,
    lasts: f32,
    /// The pose's points as they were when it was made (none: at rest), once the body was posed.
    points: Option<Option<Vec<Vec3>>>,
    in_view: bool,
}

#[derive(Default)]
pub(super) struct Shots {
    muzzles: Vec<Muzzle>,
    /// How long ago each body shot last, and what.
    loosed: HashMap<u32, (f32, Of)>,
    /// Where balls met the world, the surfaces' ways out, and how long ago that was told: the
    /// zone tells it at once, and other bodies are seen to shoot a little later.
    ends: Vec<(Vec3, Vec3, f32)>,
    /// How many lines of others' balls were drawn: each is remembered under a name of its own.
    lines: u32,
    /// Up to which tick what each body acted was read (`shots_between`).
    read: HashMap<u32, u32>,
    /// What the last bullet was shot with.
    bullet: Option<Of>,
    /// The far end of the weapon in the view and the way the player looks, when there is one.
    view: Option<(Vec3, Vec3)>,
}

impl Effects {
    /// A frame begins: what the weapons let go is older.
    pub(super) fn shots_begin(&mut self, dt: f32) {
        for m in &mut self.shots.muzzles {
            m.age += dt;
        }
        self.shots.muzzles.retain(|m| m.age < m.lasts);
        self.balls_end(dt);
        for (age, _) in self.shots.loosed.values_mut() {
            *age += dt;
        }
        self.shots.loosed.retain(|_, (age, _)| *age < 1.0);
        let seen = &self.seen;
        self.shots.read.retain(|key, _| seen.contains_key(key));
    }

    /// The weapon in the first person's view this frame: its far end, and the way the player
    /// looks. None where no weapon is in the view (the scope is up, the third person).
    pub fn weapon_in_view(&mut self, view: Option<(Vec3, Vec3)>) {
        self.shots.view = view;
    }

    /// Where the weapon in the view ended, in the last frame that drew it.
    pub(super) fn view_tip(&self) -> Option<Vec3> {
        self.shots.view.map(|(tip, _)| tip)
    }

    /// The body `by` lets a bolt of `of` go at `vel`: its `release`, if its recipe has one.
    /// `in_view`: its own player sees it in the first person.
    pub fn lets_fly(&mut self, by: u32, of: Of, vel: Vec3, side: Side, in_view: bool) {
        if self.book.a_gun(of) {
            self.shots.bullet = Some(of);
        }
        if self.book.verb(of) != Some(PROJECTILE) || self.book.own(of) {
            return;
        }
        let Some(seen) = self.seen.get(&by) else {
            return;
        };
        let maker = Maker::Verb(PROJECTILE);
        let Some(look) = self.book.find(of, Beat::Release, maker) else {
            return;
        };
        let last = self.shots.loosed.insert(by, (0.0, of));
        if last.is_some_and(|(age, _)| age < ONE_SHOT) && side != Side::Own {
            return;
        }
        let place = Place {
            body: true,
            feet: seen.feet,
            chest: seen.chest,
            yaw: vel.y.atan2(vel.x).to_degrees(),
            vel,
            ..Place::default()
        };
        let row = Row {
            speed: vel.length(),
            ..Row::default()
        };
        let ctx = Ctx {
            side,
            harmful: true,
            damage: self.book.bolt(of).0,
        };
        self.shots.muzzles.push(Muzzle {
            key: by,
            look,
            place,
            row,
            ctx,
            age: 0.0,
            lasts: self.book.lasts(look, &row),
            points: None,
            in_view,
        });
    }

    /// The zone's bolt `id` of the body `owner`, as `projectile` draws it; the first time it is
    /// seen, near enough to that body, it has just been let go. (A bullet is seen once or never:
    /// what it leaves in the air begins at the hands that shot it.)
    #[allow(clippy::too_many_arguments)]
    pub fn projectile_of(
        &mut self,
        owner: u32,
        id: u32,
        (pos, vel): (Vec3, Vec3),
        radius: f32,
        ink: By,
        eye: Vec3,
        mesh: &mut FxMesh,
    ) {
        let fresh = !self.bolts.contains_key(&id);
        self.projectile(id, pos, vel, radius, ink, eye, mesh);
        let Some(seen) = self.seen.get(&owner).filter(|_| fresh) else {
            return;
        };
        let from = seen.hands;
        if (pos - from).length() < vel.length() * FRESH_SECS + 64.0 {
            if vel.length() >= BULLET {
                self.wakes_from(id, from);
            }
            self.lets_fly(owner, ink.of, vel, ink.side, false);
        }
    }

    /// How far beside its line the `k`th bolt of one shot of `of` is drawn: where it flies and
    /// what it meets is the zone's, as of any bolt.
    pub(super) fn lane(&self, of: Of, k: u32, vel: Vec3) -> Vec3 {
        let n = self.book.count(of);
        let right = vel.cross(Vec3::Z).normalize_or_zero();
        right * (((k % n.max(1)) as f32 - (n.max(1) - 1) as f32 / 2.0) * LANE)
    }

    /// The bolt just let go is one of as many as its ability lets go at once: all of them are
    /// seen from the first frame, before the zone has told of each (`heard`).
    pub fn it_is_all(&mut self) {
        let Some(mut first) = self.tracers.pop() else {
            return;
        };
        let (of, vel) = (first.shot.ink.of, first.shot.vel);
        for k in 1..self.book.count(of) {
            let mut another = Tracer::new(first.shot.clone());
            (another.hand, another.arrow) = (first.hand, first.arrow);
            (another.homes, another.follows) = (first.homes, first.follows);
            another.lane = self.lane(of, k, vel);
            self.tracers.push(another);
        }
        first.lane = self.lane(of, 0, vel);
        self.tracers.push(first);
    }

    /// Whether what flies is a ball out of a barrel with a look of its own: it is a line in the
    /// air, and no solid core is put in it.
    pub fn is_ball(&self, of: Of, vel: Vec3) -> bool {
        let maker = Maker::Verb(PROJECTILE);
        vel.length() >= BULLET && self.book.find(of, Beat::Release, maker).is_some()
    }

    /// A body whose cast is one tick long acts it in this frame: it shoots.
    pub(super) fn shoots_at_once(&mut self, f: &Fighter, of: Of, cast: f32, entered: bool) {
        if entered
            && f.anim == gm_core::sim::anim::CAST
            && f.side != Side::Own
            && cast <= AT_ONCE
            && !self.book.gift(of)
        {
            let (sin, cos) = f.yaw.to_radians().sin_cos();
            self.lets_fly(f.key, of, Vec3::new(cos, sin, 0.0), f.side, false);
            if self.book.a_gun(of) {
                self.balls_end(0.0);
            }
        }
    }

    /// What the zone told of the body `f` by tick and order (its stance and what it acts), read
    /// from the frame before to this one's tick `t`: a gun's shot is an act of one tick, and
    /// falls between two frames as often as not. One the frame itself shows is the same shot.
    pub fn shots_between(
        &mut self,
        f: &Fighter,
        t: u32,
        told: impl Iterator<Item = (u32, u8, u16)>,
    ) {
        let last = self.shots.read.insert(f.key, t).unwrap_or(t);
        let (mut was, mut shot) = (None, None);
        for (tick, stance, acting) in told.take_while(|(tick, ..)| *tick <= t) {
            let acts = (stance == gm_core::sim::anim::CAST).then_some(acting);
            if tick > last && acts.is_some() && acts != was {
                shot = acts
                    .map(Of::acting)
                    .filter(|of| self.book.a_gun(*of))
                    .or(shot);
            }
            was = acts;
        }
        if let Some(of) = shot {
            let seen = Fighter {
                anim: gm_core::sim::anim::CAST,
                ..*f
            };
            self.shoots_at_once(&seen, of, 0.0, true);
        }
    }

    /// The bodies whose shots wait for the frame to pose them.
    pub(super) fn shots_posing(&self) -> impl Iterator<Item = u32> {
        self.shots.muzzles.iter().map(|m| m.key)
    }

    /// The body `key` is posed (`Effects::posed`): what it let go is drawn where its weapon was
    /// as it did.
    pub(super) fn shots_posed(
        &mut self,
        key: u32,
        points: Option<&[Vec3]>,
        eye: Vec3,
        mesh: &mut FxMesh,
    ) {
        let (book, view) = (&self.book, self.shots.view);
        let all = book.points().len().max(TIP + 1);
        for m in self.shots.muzzles.iter_mut().filter(|m| m.key == key) {
            if m.points.is_none() && points.is_none() && m.in_view {
                let Some((tip, _)) = view else {
                    // (Through the scope there is no weapon to smoke, and the eye is on it.)
                    m.age = m.lasts;
                    continue;
                };
                m.points = Some(Some(vec![tip; all]));
            } else if let (true, true, Some((tip, _))) = (m.in_view, m.age < KICK_SECS, view) {
                m.points = Some(Some(vec![tip; all]));
            }
            let made = m.points.get_or_insert_with(|| points.map(<[Vec3]>::to_vec));
            let before = mesh.verts.len();
            let pass = Pass::Posed(made.as_deref());
            book.draw(
                m.look, &m.place, &m.row, m.age, m.lasts, &m.ctx, eye, pass, mesh,
            );
            let tip = made.as_ref().and_then(|p| p.get(TIP)).copied();
            if let (true, Some(tip)) = (m.in_view && key == OWN, tip) {
                let look = view
                    .map_or(m.place.vel, |(_, look)| look)
                    .normalize_or_zero();
                let right = (tip - eye).dot(look.cross(Vec3::Z));
                let turn = Quat::from_rotation_z(-OUTWARD * right.signum());
                for v in &mut mesh.verts[before..] {
                    let at = tip + turn * (Vec3::from(v.pos) - tip) * IN_VIEW.0;
                    v.pos = at.into();
                    v.color[3] *= IN_VIEW.1 * aside(at - eye, look);
                }
            }
        }
    }

    /// What was made where another's bolt was last seen (`broken.rs`) goes on to the wall it
    /// met, which the frame's world knows: an arrow stands in it and not before it; one that met
    /// no wall there leaves no arrow.
    pub(super) fn shots_settle(&mut self, world: &dyn CollisionWorld) {
        let (book, dt) = (&self.book, self.dt);
        self.moments[2].retain_mut(|m| {
            let vel = m.place.vel;
            if m.place.body || vel.length_squared() < 4.0 || (m.age - dt).abs() > 1e-5 {
                return true;
            }
            let from = m.place.at - vel.normalize() * BACK;
            let met = world.trace(Hull::Point, from, from + vel * UNSEEN_SECS);
            if met.fraction < 1.0 && !met.start_solid {
                m.place.at = met.end;
                return true;
            }
            !book.shows(m.look, Shape::Arrow)
        });
    }

    /// Where the spark of a blow of `of` at `at` is drawn: a ball's on the body it is on.
    pub(super) fn on_the_skin(&self, of: Of, at: Vec3, on: Option<u32>, vel: Vec3) -> Vec3 {
        let on = on.filter(|_| self.book.a_gun(of));
        let feet = on.and_then(|on| self.seen.get(&on)).map(|s| s.feet);
        feet.map_or(at, |feet| feet + sunk(at - feet, vel, BEFORE_IT))
    }

    /// A blow of `by` landed at `at`, of the ability `of`: another's ball leaves its line.
    pub(super) fn a_ball_struck(&mut self, by: Option<u32>, of: Of, at: Vec3) {
        if let Some(by) = by.filter(|by| *by != OWN && self.book.a_gun(of)) {
            self.line(by, of, at);
        }
    }

    /// Another's ball is over before a frame has it: the line it leaves in the air, from the
    /// hands that shot it to where it ended.
    fn line(&mut self, by: u32, of: Of, to: Vec3) {
        let Some(from) = self.seen.get(&by).map(|s| s.hands) else {
            return;
        };
        self.shots.lines = (self.shots.lines + 1) % 1024;
        let ink = By {
            of,
            damage: self.book.bolt(of).0,
            side: Side::Foe,
        };
        let vel = (to - from) / LINE_SECS;
        let id = u32::MAX - self.shots.lines;
        self.wakes.remove(&id);
        self.wakes(id, (to, vel.normalize_or_zero() * BULLET), 2.0, ink);
        self.wakes_from(id, from);
        // (Over as it is drawn: what is seen of it is what it left.)
        self.wakes_age(id, 1e-3);
    }

    /// The zone says a bullet met the world at `at`, a surface facing `normal`: drawn as soon as
    /// whoever shot it is seen to have.
    pub(super) fn bullet_ends(&mut self, at: Vec3, normal: Vec3) {
        self.shots.ends.push((at, normal, 0.0));
    }

    /// The balls that ended are drawn where they did, once their shots are seen.
    fn balls_end(&mut self, dt: f32) {
        for (at, normal, age) in std::mem::take(&mut self.shots.ends) {
            let gun = self.gun_just_shot();
            if gun.is_none() && age < SAME_SHOT {
                self.shots.ends.push((at, normal, age + dt));
                continue;
            }
            self.ball_ends(at, normal, gun);
        }
    }

    /// Who shot a gun last, a moment ago, and which.
    fn gun_just_shot(&self) -> Option<(u32, Of)> {
        let all = self.shots.loosed.iter();
        let guns = all.filter(|(_, (age, of))| *age < SAME_SHOT && self.book.a_gun(*of));
        let last = guns.min_by(|a, b| a.1.0.total_cmp(&b.1.0));
        last.map(|(by, (_, of))| (*by, *of))
    }

    fn ball_ends(&mut self, at: Vec3, normal: Vec3, gun: Option<(u32, Of)>) {
        let Some(of) = gun.map(|(_, of)| of).or(self.shots.bullet) else {
            return;
        };
        if let Some((by, _)) = gun.filter(|(by, _)| *by != OWN) {
            self.line(by, of, at);
        }
        let place = Place {
            at,
            vel: -normal,
            yaw: normal.y.atan2(normal.x).to_degrees(),
            ..Place::default()
        };
        let ctx = Ctx {
            side: Side::Foe,
            harmful: true,
            damage: self.book.bolt(of).0,
        };
        let (maker, row) = (Maker::Verb(PROJECTILE), Row::default());
        self.moment(Beat::Impact, of, maker, place, row, ctx, None);
    }
}

impl FxMesh {
    /// The line a bullet leaves from `tail` to `head`: as `streak`, and a hair where it is near
    /// the eye (the own player's begins at the muzzle before their face).
    pub(super) fn bullet_line(
        &mut self,
        ends: (Vec3, Vec3),
        half: f32,
        eye: Vec3,
        inks: (Rgba, Rgba),
    ) {
        // (Closer together where it is close: the width grows with the distance.)
        let at = [0.0, 0.02, 0.06, 0.16, 0.4, 1.0];
        self.thinned(ends, &at, eye, inks, |far| half.min(far * HAIR));
    }

    /// A slower bolt's trail from `tail` to `head`: as `streak`, and narrower where it is nearer
    /// the eye than `TRAIL_NEAR`.
    pub(super) fn trail_line(
        &mut self,
        (tail, head): (Vec3, Vec3),
        half: f32,
        eye: Vec3,
        inks: (Rgba, Rgba),
    ) {
        let near = |p: Vec3| (p - eye).length() / TRAIL_NEAR;
        if near(tail) >= 1.0 && near(head) >= 1.0 {
            return self.streak(tail, head, half, eye, inks.0, inks.1);
        }
        let at = [0.0, 0.2, 0.4, 0.6, 0.8, 1.0];
        let wide = |far: f32| half * (far / TRAIL_NEAR).min(1.0).powi(2);
        self.thinned((tail, head), &at, eye, inks, wide);
    }

    /// A ribbon from `tail` to `head` that faces `eye`, through the shares `at` of the way, as
    /// broad at each as `half` says of how far from the eye it is there.
    fn thinned(
        &mut self,
        (tail, head): (Vec3, Vec3),
        at: &[f32],
        eye: Vec3,
        (tail_ink, head_ink): (Rgba, Rgba),
        half: impl Fn(f32) -> f32,
    ) {
        let way = (head - tail).normalize_or_zero();
        let at: Vec<(Vec3, Vec3, Rgba)> = at
            .iter()
            .map(|u| {
                let p = tail.lerp(head, *u);
                let off = p - eye;
                let side = way.cross(off).normalize_or_zero() * half(off.length());
                let c = std::array::from_fn(|k| tail_ink[k] + (head_ink[k] - tail_ink[k]) * u);
                (p - side, p + side, c)
            })
            .collect();
        for w in at.windows(2) {
            let ((a, b, ca), (c, d, cb)) = (w[0], w[1]);
            self.tri((a, ca), (b, ca), (d, cb));
            self.tri((a, ca), (d, cb), (c, cb));
        }
    }
}

impl Book {
    /// Whether the `impact` of `of` has an arrow of its own that stands where it ended.
    pub(super) fn stands_there(&self, of: Of) -> bool {
        let look = self.find(of, Beat::Impact, Maker::Verb(PROJECTILE));
        look.is_some_and(|look| self.shows(look, Shape::Arrow))
    }
}

/// Where an arrow that met a body at `off` from its feet, flying `vel`, stands in it: a blow is
/// told where it met the body's hull, which is wider than what is seen of the body (a straw
/// man's post: an arrow stood in the air before it).
pub(super) fn to_the_body(off: Vec3, vel: Vec3) -> Vec3 {
    sunk(off, vel, BODY_HALF)
}

/// `off` from a body's feet moved on the way `vel` until it is `before` the body's middle.
fn sunk(off: Vec3, vel: Vec3, before: f32) -> Vec3 {
    let way = vel.with_z(0.0).normalize_or_zero();
    off + way * (-off.dot(way) - before).max(0.0)
}

/// Draws a ball's spark at `at` smaller close before the eye.
pub(super) fn near_the_eye(at: Vec3, eye: Vec3, verts: &mut [super::FxVertex]) {
    smaller(
        at,
        ((at - eye).length() / NEAR).clamp(NEAR_LEAST, 1.0),
        verts,
    );
}

/// Draws the bolt at `at` that the zone tells of smaller where it is nearer the eye than
/// `TRAIL_NEAR`.
pub(super) fn a_bolt_near_the_eye(at: Vec3, eye: Vec3, verts: &mut [super::FxVertex]) {
    smaller(
        at,
        ((at - eye).length() / TRAIL_NEAR).clamp(BOLT_LEAST, 1.0),
        verts,
    );
}

/// What was drawn about `at`, the share `k` of its size.
fn smaller(at: Vec3, k: f32, verts: &mut [super::FxVertex]) {
    for v in verts.iter_mut().filter(|_| k < 1.0) {
        v.pos = (at + (Vec3::from(v.pos) - at) * k).into();
    }
}

/// How much of what is at `off` from the eye is drawn, for an eye that looks along `look`:
/// nothing close to that line.
fn aside(off: Vec3, look: Vec3) -> f32 {
    let ahead = off.dot(look);
    if ahead <= 1.0 {
        return 1.0;
    }
    let out = (off - look * ahead).length() / ahead;
    let u = ((out - CLEAR.0) / (CLEAR.1 - CLEAR.0)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

#[cfg(test)]
mod tests {
    use gm_core::collide::BoxWorld;
    use gm_core::tick::TickRate;
    use gm_core::vocab::DamageType;

    use super::super::recipes::{AREA, shipped_manifest};
    use super::*;

    const EYE: Vec3 = Vec3::new(0.0, -600.0, 60.0);
    const TIP_AT: Vec3 = Vec3::new(30.0, -6.0, 52.0);

    fn content(key: &str) -> (Effects, Of) {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
        let rate = TickRate::TOWN;
        let pack = gm_content::load_dir(std::path::Path::new(dir), rate).expect("the content");
        let mut fx = Effects::default();
        fx.know(Some(&shipped_manifest()), Some(&pack));
        fx.paced(rate);
        let of = Of::acting(pack.find(key).expect(key) + 1);
        (fx, of)
    }

    fn body(fx: &mut Effects, key: u32, side: Side, mesh: &mut FxMesh) {
        let f = Fighter {
            key,
            feet: Vec3::ZERO,
            chest: 32.0,
            yaw: 0.0,
            anim: gm_core::sim::anim::IDLE,
            swing: None,
            side,
            health: None,
        };
        fx.fighter(&f, mesh);
    }

    /// Another's shot is told by its bolt the first time it is seen near its body, once however
    /// often it is seen after, and not when it came into sight from afar.
    #[test]
    fn anothers_bolt_is_let_go_once_and_at_its_body() {
        let let_go = |from: f32| {
            let (mut fx, of) = content("bow");
            let by = By {
                of,
                damage: Some(DamageType::Pierce),
                side: Side::Foe,
            };
            let mut most = 0;
            for n in 0..5 {
                let mut mesh = FxMesh::default();
                fx.begin(1.0 / 64.0);
                body(&mut fx, 9, Side::Foe, &mut mesh);
                let at = Vec3::new(from + 25.0 * n as f32, 0.0, 40.0);
                fx.projectile_of(9, 3, (at, Vec3::X * 1600.0), 2.0, by, EYE, &mut mesh);
                most = most.max(fx.shots.muzzles.len());
                fx.end();
            }
            most
        };
        assert_eq!(let_go(20.0), 1);
        assert_eq!(let_go(1200.0), 0, "it came into sight");
    }

    /// In the first person the flash, the tongue and the smoke begin at the muzzle in the view
    /// and leave the line of the look free; with the scope up nothing of them is drawn.
    #[test]
    fn what_is_aimed_at_stays_clear() {
        for key in ["musket", "carbine", "pistol"] {
            let (mut fx, of) = content(key);
            let eye = Vec3::new(0.0, 0.0, 56.0);
            let mut seen = 0;
            let mut mesh = FxMesh::default();
            fx.begin(1.0 / 60.0);
            body(&mut fx, OWN, Side::Own, &mut mesh);
            fx.lets_fly(OWN, of, Vec3::X * 20_000.0, Side::Own, true);
            for _ in 0..80 {
                let mut mesh = FxMesh::default();
                fx.weapon_in_view(Some((TIP_AT, Vec3::X)));
                fx.shots_posed(OWN, None, eye, &mut mesh);
                for v in &mesh.verts {
                    let off = Vec3::from(v.pos) - eye;
                    let out = off.y.hypot(off.z) / off.x.max(0.1);
                    assert!(v.color[3] < 0.01 || out > CLEAR.0, "{key}: {off:?}");
                }
                seen += mesh.verts.iter().filter(|v| v.color[3] > 0.1).count();
                fx.shots_begin(1.0 / 60.0);
            }
            assert!(seen > 50, "{key}: {seen} seen");
            fx.lets_fly(OWN, of, Vec3::X * 20_000.0, Side::Own, true);
            let mut mesh = FxMesh::default();
            fx.weapon_in_view(None);
            fx.shots_posed(OWN, None, eye, &mut mesh);
            assert!(mesh.verts.is_empty(), "{key}: through the scope");
        }
    }

    /// The zone names a bullet's end and not its gun: the last one shot draws it, facing out of
    /// the wall; before any was shot nothing is drawn.
    #[test]
    fn a_bullet_s_end_is_its_gun_s() {
        let (mut fx, of) = content("musket");
        let (at, out) = (Vec3::new(300.0, 0.0, 50.0), Vec3::NEG_X);
        fx.bullet_ends(at, out);
        for _ in 0..6 {
            fx.shots_begin(1.0 / 60.0);
        }
        assert!(fx.moments[2].is_empty(), "nobody is seen to shoot yet");
        let mut mesh = FxMesh::default();
        fx.begin(1.0 / 60.0);
        body(&mut fx, 9, Side::Foe, &mut mesh);
        fx.lets_fly(9, of, Vec3::X, Side::Foe, false);
        fx.shots_begin(1.0 / 60.0);
        assert_eq!(fx.wakes.len(), 1, "and its line");
        let [m] = &fx.moments[2][..] else {
            panic!("one end")
        };
        assert!(m.place.at == at && (m.place.yaw.abs() - 180.0).abs() < 1e-3);
    }

    /// Another's ball that strikes is its gun's by the zone's word, whether or not its shooter was
    /// seen to shoot, and leaves one line; a blow by hand of the same body leaves none.
    #[test]
    fn a_ball_s_blow_is_its_gun_s_and_leaves_a_line() {
        let (mut fx, of) = content("pistol");
        let Of::Pack(id) = of else { panic!("{of:?}") };
        fx.begin(1.0 / 60.0);
        body(&mut fx, 9, Side::Foe, &mut FxMesh::default());
        fx.hit_by(9, id);
        fx.seen_hit(Vec3::new(200.0, 0.0, 40.0), 8, 11);
        let hit = fx.book.find(of, Beat::Hit, Maker::Verb(PROJECTILE));
        assert_eq!(fx.moments[1].last().map(|m| m.look), hit);
        assert_eq!(fx.wakes.len(), 1, "its line");
        let (_, kick) = content("kick");
        let Of::Pack(kick) = kick else {
            panic!("{kick:?}")
        };
        fx.hit_by(9, kick);
        fx.seen_hit(Vec3::new(40.0, 0.0, 40.0), 8, 3);
        assert_ne!(fx.moments[1].last().map(|m| m.look), hit);
        assert_eq!(fx.wakes.len(), 1, "no line of a kick");
    }

    /// Another's arrow stands in the wall behind the place it was last seen at, and where there
    /// is no wall it does not stand in the air.
    #[test]
    fn anothers_arrow_stands_in_the_wall() {
        let mut world = BoxWorld::floor();
        world.push(Vec3::new(80.0, -99.0, 0.0), Vec3::new(99.0, 99.0, 99.0));
        for (y, stands) in [(0.0, Some(80.0)), (300.0, None)] {
            let (mut fx, of) = content("bow");
            fx.begin(1.0 / 64.0);
            let place = Place {
                at: Vec3::new(60.0, y, 40.0),
                vel: Vec3::X * 1600.0,
                ..Place::default()
            };
            let ctx = Ctx {
                side: Side::Foe,
                harmful: true,
                damage: None,
            };
            let maker = Maker::Verb(PROJECTILE);
            fx.moment(Beat::Impact, of, maker, place, Row::default(), ctx, None);
            let dt = fx.dt;
            fx.moments[2][0].age = dt;
            fx.shots_settle(&world);
            let at = fx.moments[2].first().map(|m| m.place.at.x.round());
            assert_eq!(at, stands);
        }
    }

    /// A shot whose one tick fell between two frames is let go all the same, once; and one that
    /// was read before is not let go again.
    #[test]
    fn a_shot_between_two_frames_is_seen() {
        use gm_core::sim::anim::{CAST, IDLE};
        let (mut fx, of) = content("pistol");
        let Of::Pack(id) = of else { panic!("{of:?}") };
        let told = [(5, IDLE, 0), (9, CAST, id), (10, IDLE, 0)];
        let mut frame = |t: u32| {
            fx.begin(0.1);
            body(&mut fx, 9, Side::Foe, &mut FxMesh::default());
            let f = Fighter {
                key: 9,
                feet: Vec3::ZERO,
                chest: 40.0,
                yaw: 0.0,
                anim: IDLE,
                swing: None,
                health: None,
                side: Side::Foe,
            };
            fx.shots_between(&f, t, told.into_iter());
            let fresh = fx.shots.muzzles.iter().filter(|m| m.age == 0.0).count();
            fx.end();
            fresh
        };
        assert_eq!([6, 12, 18].map(&mut frame), [0, 1, 0]);
    }

    /// What a shield stops of a shot shows a bolt's sparks on the shield, as of any bolt.
    #[test]
    fn a_shield_sparks_under_an_arrow_and_a_ball() {
        for key in ["bow", "volley", "crossbow", "musket", "carbine", "pistol"] {
            let (mut fx, of) = content(key);
            fx.begin(1.0 / 60.0);
            fx.acting(9, of, 0.05);
            body(&mut fx, 9, Side::Foe, &mut FxMesh::default());
            fx.stopped(false, Vec3::new(200.0, 0.0, 30.0), Vec3::ZERO, 9, 1.0);
            let shield = fx.book.block_of(1.0);
            let sparks = fx.book.find(shield, Beat::Hit, Maker::Verb(AREA));
            let last = fx.moments.iter().flatten().last().map(|m| m.look);
            assert!(sparks.is_some() && last == sparks, "{key}: {last:?}");
        }
    }

    /// An arrow's point stands at the body and not at its hull, by no more than is between them.
    #[test]
    fn an_arrow_stands_in_the_body() {
        let at = |x: f32, y: f32| to_the_body(Vec3::new(x, y, 30.0), Vec3::new(1600.0, 0.0, -90.0));
        assert_eq!(at(-16.0, 3.0), Vec3::new(-BODY_HALF, 3.0, 30.0));
        assert_eq!(at(-2.0, 3.0), Vec3::new(-2.0, 3.0, 30.0), "never back out");
    }

    /// A bullet's line is a hair at the muzzle before the eye and its own width far off.
    #[test]
    fn a_bullet_s_line_is_a_hair_at_the_eye() {
        let mut mesh = FxMesh::default();
        let (tail, head) = (Vec3::new(30.0, -6.0, -4.0), Vec3::new(1500.0, 0.0, 0.0));
        let ink = [1.0; 4];
        mesh.bullet_line((tail, head), 0.9, Vec3::ZERO, (ink, ink));
        let wide = |near: Vec3| {
            let close = mesh
                .verts
                .iter()
                .map(|v| (Vec3::from(v.pos) - near).length());
            close.fold(f32::MAX, f32::min)
        };
        assert!(wide(tail) < 0.05 && (wide(head) - 0.9).abs() < 0.01);
    }

    /// A thorn's trail that passes the eye is no fan across the view: nowhere broader, as the
    /// eye sees it, than it is `TRAIL_NEAR` off, and a hair beside the eye; far off it is the
    /// streak it was.
    #[test]
    fn a_trail_is_narrow_near_the_eye() {
        let (ink, eye, half) = ([1.0; 4], Vec3::ZERO, 3.6);
        let (tail, head) = (Vec3::new(8.0, -5.0, 0.0), Vec3::new(98.0, 40.0, -20.0));
        let mut mesh = FxMesh::default();
        mesh.trail_line((tail, head), half, eye, (ink, ink));
        let way = (head - tail).normalize();
        let seen = |v: &super::super::FxVertex| {
            let off = Vec3::from(v.pos) - tail;
            (off - way * off.dot(way)).length() / (Vec3::from(v.pos) - eye).length()
        };
        let most = mesh.verts.iter().map(seen).fold(0.0, f32::max);
        assert!(most <= half / TRAIL_NEAR * 1.01, "{most} of the view's way");
        let beside = mesh.verts.iter().map(|v| Vec3::from(v.pos) - tail);
        assert!(beside.map(Vec3::length).fold(f32::MAX, f32::min) < 0.05);
        // (As the old one did it: 0.36 of a radian at its tail, a fifth of the view.)
        let mut old = FxMesh::default();
        old.streak(tail, head, half, eye, ink, ink);
        assert!(old.verts.iter().map(seen).fold(0.0, f32::max) > 0.3);
        // Far from the eye, nothing has changed.
        let off = Vec3::new(0.0, 300.0, 0.0);
        let (mut far, mut was) = (FxMesh::default(), FxMesh::default());
        far.trail_line((tail + off, head + off), half, eye, (ink, ink));
        was.streak(tail + off, head + off, half, eye, ink, ink);
        assert_eq!(far.verts.len(), was.verts.len());
        let same = far
            .verts
            .iter()
            .zip(&was.verts)
            .all(|(a, b)| a.pos == b.pos);
        assert!(same);
        // And the bolt itself, a halo of 13 units here: 30 units from the eye it is as large
        // to it as 120 off, where and beyond which it is untouched.
        let halo = |far: f32| {
            let at = Vec3::new(0.0, far, 0.0);
            let mut mesh = FxMesh::default();
            mesh.glint(at, 13.0, eye, ink);
            a_bolt_near_the_eye(at, eye, &mut mesh.verts);
            let out = mesh.verts.iter().map(|v| (Vec3::from(v.pos) - at).length());
            out.fold(0.0, f32::max)
        };
        assert!((halo(30.0) / 30.0 - 13.0 / TRAIL_NEAR).abs() < 1e-4);
        assert!((halo(120.0) - 13.0).abs() < 1e-4 && (halo(400.0) - 13.0).abs() < 1e-4);
        assert!(
            (halo(2.0) - 13.0 * BOLT_LEAST).abs() < 1e-4,
            "never nothing"
        );
    }

    /// LOOK.md 13.14: what a bolt with its end costs. A shot has one moment of each at most.
    #[test]
    fn no_shot_is_over_the_line() {
        for key in ["bow", "volley", "crossbow", "musket", "carbine", "pistol"] {
            let (fx, of) = content(key);
            let points = vec![TIP_AT; fx.book.points().len().max(TIP + 1)];
            let most = |beat: Beat| {
                let look = fx.book.find(of, beat, Maker::Verb(PROJECTILE));
                let look = look.unwrap_or_else(|| panic!("{key}: no {}", beat.name()));
                let place = Place {
                    at: Vec3::new(200.0, 0.0, 40.0),
                    vel: Vec3::X * 1600.0,
                    flown: 400.0,
                    chest: 32.0,
                    body: beat == Beat::Release,
                    ..Place::default()
                };
                let ctx = Ctx {
                    side: Side::Foe,
                    harmful: true,
                    damage: None,
                };
                let at = |t: f32| {
                    let mut mesh = FxMesh::default();
                    for pass in [Pass::Unposed, Pass::Posed(Some(&points))] {
                        let row = Row::default();
                        let lasts = fx.book.lasts(look, &row);
                        fx.book
                            .draw(look, &place, &row, t, lasts, &ctx, EYE, pass, &mut mesh);
                    }
                    mesh.verts.len()
                };
                (0..90).map(|i| at(i as f32 * 0.02)).max().unwrap_or(0)
            };
            let beats = [Beat::Release, Beat::Travel, Beat::Hit, Beat::Impact].map(most);
            println!("{key}: release, travel, hit, impact: {beats:?} vertices at most");
            let [release, travel, hit, impact] = beats;
            assert!((1..=1500).contains(&release), "{key}");
            assert!(travel > 0 && travel + hit.max(impact) <= 1500, "{key}");
        }
    }
}
