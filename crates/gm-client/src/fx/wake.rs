//! What a bolt leaves in the air behind it (LOOK.md 13.14): the particles of its `travel` that
//! are `behind` stay where it was as each was born and live on when it has ended (drops, smoke),
//! and a trail that `stays` fades where it was drawn last. For that the way each such bolt flew
//! is remembered for as long as anything of it is seen.
//!
//! And what carries an area to its place: an area laid where its caster aims, whose row has a
//! `delay_ms` and whose recipe a `travel`, is thrown or shot there (Venom Cloud's arrow). It
//! flies from the caster's hands to the place in that time, drawn as a bolt is, and what the
//! area does begins as it lands.

use glam::Vec3;
use gm_model::fx::{Beat, Row, Shape};

use super::recipes::{Book, Ctx, Maker, Of, PROJECTILE, Pass, Place};
use super::{By, Effects, FxMesh, Rgba, Side};

/// How long the way a bolt flew is remembered: longer than anything left on it lives.
const KEPT_SECS: f32 = 2.0;
/// How high the way of what is carried is bowed, as a share of how far it flies.
const BOW: f32 = 0.13;
/// How much later than the own prediction the zone's area of it is seen, about: what the own
/// flight allows for until that area comes and says when it lands.
const LATE_SECS: f32 = 0.1;

/// Where a bolt was at each of its frames, oldest first, by its age.
#[derive(Clone, Debug, Default)]
pub struct Path(Vec<(f32, Vec3)>);

impl Path {
    pub fn goes(&mut self, age: f32, at: Vec3) {
        if self.0.last().is_none_or(|(last, _)| *last < age) {
            self.0.push((age, at));
        }
        if self.0.first().is_some_and(|(t, _)| *t < age - KEPT_SECS) {
            self.0.remove(0);
        }
    }

    /// Where it was at that age: nowhere before it flew and after it ended.
    pub fn at(&self, age: f32) -> Option<Vec3> {
        let i = self.0.partition_point(|(t, _)| *t < age);
        let (t1, b) = *self.0.get(i)?;
        let Some((t0, a)) = i.checked_sub(1).map(|i| self.0[i]) else {
            return (t1 - age < 1e-3).then_some(b);
        };
        Some(a.lerp(b, (age - t0) / (t1 - t0).max(1e-6)))
    }

    /// Where it was let go (or was first seen) and where it was last.
    fn ends(&self) -> Option<(Vec3, Vec3)> {
        Some((self.0.first()?.1, self.0.last()?.1))
    }

    /// How long after its end the bolt is at that age (0 while it flies).
    fn over(&self, age: f32) -> f32 {
        self.0.last().map_or(0.0, |(t, _)| (age - t).max(0.0))
    }

    /// The way it flew in its last frame.
    fn way(&self) -> Vec3 {
        match self.0[..] {
            [.., (t0, a), (t1, b)] => (b - a) / (t1 - t0).max(1e-4),
            _ => Vec3::ZERO,
        }
    }
}

/// Another's bolt that leaves something behind: drawn on when the frame has it no longer.
#[derive(Clone, Debug)]
pub(super) struct Wake {
    by: By,
    row: Row,
    path: Path,
    age: f32,
}

/// What is on its way to the place of an area.
#[derive(Clone, Debug)]
pub(super) struct Flight {
    by: Option<u32>,
    of: Of,
    side: Side,
    from: Vec3,
    /// Where it lands, and where it is drawn to land: the second closes on the first when the
    /// zone's word of the place is not what the own prediction took for it.
    to: Vec3,
    shown: Vec3,
    /// How much of the way it has flown, and how many seconds it still flies.
    gone: f32,
    left: f32,
    age: f32,
    /// The zone's area of it, once seen.
    area: Option<u32>,
    path: Path,
}

impl Flight {
    fn place(&self) -> Vec3 {
        let bow = (self.shown - self.from).length() * BOW;
        let u = self.gone;
        self.from.lerp(self.shown, u) + Vec3::Z * (bow * 4.0 * u * (1.0 - u))
    }

    fn flies_on(&mut self, dt: f32) {
        self.age += dt;
        if self.gone >= 1.0 {
            return;
        }
        self.gone += (1.0 - self.gone) * (dt / self.left.max(dt)).min(1.0);
        self.left -= dt;
        self.shown += (self.to - self.shown) * (dt * 14.0).min(1.0);
        if self.left <= 1e-4 {
            (self.gone, self.shown) = (1.0, self.to);
        }
        self.path.goes(self.age, self.place());
    }
}

impl Effects {
    /// A frame begins: what is carried flies on, and what bolts left behind is older.
    pub(super) fn wakes_on(&mut self, dt: f32) {
        for w in self.wakes.values_mut() {
            w.age += dt;
        }
        self.wakes.retain(|_, w| w.path.over(w.age) < KEPT_SECS);
        for f in &mut self.flights {
            f.flies_on(dt);
        }
        self.flights.retain(|f| f.path.over(f.age) < KEPT_SECS);
    }

    /// Another's bolt `id` is at `pos`: remembered, when its recipe leaves anything behind.
    pub(super) fn wakes(&mut self, id: u32, (pos, vel): (Vec3, Vec3), radius: f32, by: By) {
        let look = self.book.find(by.of, Beat::Travel, Maker::Verb(PROJECTILE));
        if !look.is_some_and(|look| self.book.leaves(look)) {
            return;
        }
        let row = Row {
            radius,
            speed: vel.length(),
            ..Row::default()
        };
        let wake = self.wakes.entry(id).or_insert(Wake {
            by,
            row,
            path: Path::default(),
            age: 0.0,
        });
        wake.path.goes(wake.age, pos);
    }

    /// The bolt `id`, seen for the first time this frame, was let go at `from`: its way began
    /// there.
    pub(super) fn wakes_from(&mut self, id: u32, from: Vec3) {
        if let Some(w) = self.wakes.get_mut(&id)
            && w.path.0.len() == 1
        {
            w.path.0.insert(0, (w.age - 0.02, from));
        }
    }

    /// The bolt `id` ended so long ago.
    pub(super) fn wakes_age(&mut self, id: u32, over: f32) {
        if let Some(w) = self.wakes.get_mut(&id) {
            w.age += over;
        }
    }

    /// For how long what carries an area of `of` to its place flies: 0 for an area that
    /// nothing carries.
    pub(super) fn carried_secs(&self, of: Of) -> f32 {
        self.book.carried(of) as f32 / self.hz.max(1.0)
    }

    /// The own prediction lets an area go that is carried to where it aims: it leaves the hands
    /// now, toward `to`; the zone's area of it, when it comes, says where and when it lands.
    pub fn carry(&mut self, by: u32, of: Of, to: Vec3, side: Side) {
        let secs = self.carried_secs(of);
        if secs > 0.0 {
            self.flights
                .push(self.flight(Some(by), of, to, side, secs + LATE_SECS));
        }
    }

    /// The zone's area `id` is seen for the first time: it lands in `secs`.
    pub(super) fn carried_to(&mut self, id: u32, by: Option<u32>, of: Of, to: Vec3, secs: f32) {
        let flies = |f: &&mut Flight| f.by == by && f.of == of && f.area.is_none() && f.gone < 1.0;
        if let Some(f) = self.flights.iter_mut().find(flies) {
            (f.area, f.to, f.left) = (Some(id), to, secs);
            return;
        }
        let mut f = self.flight(by, of, to, Side::Foe, secs);
        f.area = Some(id);
        self.flights.push(f);
    }

    fn flight(&self, by: Option<u32>, of: Of, to: Vec3, side: Side, left: f32) -> Flight {
        let hands = by.and_then(|by| self.seen.get(&by)).map(|s| s.hands);
        // (Out of the sky, of a caster the frame does not know.)
        let from = hands.unwrap_or(to + Vec3::new(-120.0, 0.0, 240.0));
        let mut f = Flight {
            by,
            of,
            side,
            from,
            to,
            shown: to,
            gone: 0.0,
            left,
            age: 0.0,
            area: None,
            path: Path::default(),
        };
        f.path.goes(0.0, from);
        f
    }

    /// What is carried through the air, and what the bolts left behind them.
    pub(super) fn wakes_drawn(&self, eye: Vec3, mesh: &mut FxMesh) {
        let ctx = |by: &By| Ctx {
            side: by.side,
            harmful: true,
            damage: by.damage,
        };
        let travels = |of| self.book.find(of, Beat::Travel, Maker::Verb(PROJECTILE));
        for w in self.wakes.values() {
            if let Some(look) = travels(w.by.of) {
                let ctx = ctx(&w.by);
                let (way, age) = ((&w.path, None), w.age);
                self.book
                    .left_behind(look, way, age, &w.row, &ctx, eye, mesh);
            }
        }
        for t in &self.tracers {
            let Some(look) = travels(t.shot.ink.of) else {
                continue;
            };
            let row = Row {
                radius: t.shot.radius,
                speed: t.shot.vel.length(),
                ..Row::default()
            };
            let ctx = ctx(&t.shot.ink);
            let root = self.root().filter(|_| t.hand.is_none());
            let way = (&t.path, root);
            self.book
                .left_behind(look, way, t.age, &row, &ctx, eye, mesh);
        }
        for f in &self.flights {
            let Some(look) = travels(f.of) else { continue };
            let vel = f.path.way();
            let row = Row {
                radius: 2.0,
                speed: vel.length(),
                ..Row::default()
            };
            let ctx = Ctx {
                side: f.side,
                harmful: true,
                damage: None,
            };
            if f.gone < 1.0 {
                let at = f.place();
                let place = Place {
                    at,
                    vel,
                    flown: (at - f.from).length(),
                    yaw: vel.y.atan2(vel.x).to_degrees(),
                    ..Place::default()
                };
                self.book.draw(
                    look,
                    &place,
                    &row,
                    f.age,
                    0.0,
                    &ctx,
                    eye,
                    Pass::Unposed,
                    mesh,
                );
            }
            let way = (&f.path, None);
            self.book
                .left_behind(look, way, f.age, &row, &ctx, eye, mesh);
        }
    }
}

impl Book {
    /// Whether the look leaves anything in the air behind its bolt.
    pub fn leaves(&self, look: u16) -> bool {
        self.layers(look)
            .any(|d| d.layer.behind || d.layer.stays > 0.0 || d.layer.shape == Shape::Link)
    }

    /// What a `travel` leaves behind the bolt that flew `path` and is `age` old: its `behind`
    /// particles, and, once it has ended, its trails that stay. Drawn apart from the rest of
    /// the beat (`draw`), as a swath is: it needs more than where the bolt is now. And its
    /// links: from `root`, or from where the bolt was let go, to where it is.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn left_behind(
        &self,
        look: u16,
        (path, root): (&Path, Option<Vec3>),
        age: f32,
        row: &Row,
        ctx: &Ctx,
        eye: Vec3,
        mesh: &mut FxMesh,
    ) {
        let over = path.over(age);
        for d in self.layers(look) {
            let l = &d.layer;
            if l.sides & ctx.side.bit() == 0 {
                continue;
            }
            let rgb = [self.rgb(d, 0, ctx), self.rgb(d, 1, ctx)];
            if l.shape == Shape::Particles && l.behind {
                let fwd = path.way().truncate().extend(0.0).normalize_or(Vec3::X);
                let from = super::particles::From {
                    at: Vec3::Z * l.lift[0],
                    fwd,
                    left: Vec3::Z.cross(fwd),
                    eye,
                    gone: 0.0,
                    path: Some(path),
                    flies: Vec3::ZERO,
                };
                super::particles::draw(mesh, l, row, age, &from, rgb);
            }
            if l.shape == Shape::Link && over < l.stays.max(1e-3) {
                let Some((from, to)) = path.ends() else {
                    continue;
                };
                let from = root.unwrap_or(from);
                let whole = l.fade.map_or(1.0, |f| f.at(row, age, 0.0));
                let faded = whole * (1.0 - over / l.stays.max(1e-3));
                let ink = |i: usize| -> Rgba {
                    let [r, g, b] = rgb[i];
                    [r, g, b, l.alpha[i] * faded]
                };
                let bent = (age / super::arc::ARC_LAG) as u32;
                for k in 0..l.n {
                    let lots = |i: u8| gm_model::fx::lot(l.seed, k, bent, i);
                    let half = l.half.at(row, age, 0.0);
                    mesh.arc_line((from, to), half, eye, [ink(0), ink(1)], lots);
                }
            }
            if l.shape == Shape::Trail && over > 0.0 && over < l.stays {
                let faded = 1.0 - over / l.stays;
                let ink = |u: f32| -> Rgba {
                    let c: [f32; 3] =
                        std::array::from_fn(|i| rgb[0][i] + (rgb[1][i] - rgb[0][i]) * u);
                    let a = l.alpha[0] + (l.alpha[1] - l.alpha[0]) * u;
                    [c[0], c[1], c[2], a * faded]
                };
                let (length, half) = (l.length.at(row, age, 0.0), l.half.at(row, age, 0.0));
                let mut back = 0.0;
                for pair in path.0.windows(2).rev() {
                    let (tail, head) = (pair[0].1, pair[1].1);
                    let long = (head - tail).length();
                    if back >= length || long < 1e-3 {
                        break;
                    }
                    let part = ((length - back) / long).min(1.0);
                    let tail = head.lerp(tail, part);
                    let (u1, u0) = (1.0 - back / length, 1.0 - (back + long * part) / length);
                    match row.speed >= super::BULLET {
                        true => mesh.bullet_line((tail, head), half, eye, (ink(u0), ink(u1))),
                        false => mesh.trail_line((tail, head), half, eye, (ink(u0), ink(u1))),
                    }
                    back += long;
                }
            }
        }
    }
}
