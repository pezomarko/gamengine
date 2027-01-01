//! What a body does with itself, drawn (LOOK.md 13.14): the moves that carry it (a dash, a
//! charge, a leap) and the guards that stop a blow. Neither is a blow or an area, so no stance
//! of theirs says a beat to `Effects::fighter`: the frame tells `moves` how the body goes, and
//! the words of the zone tell what a guard took.
//!
//! The beats of a move's recipe: `release` where it sets off, `mark` on the body while it is
//! carried (its way as the facing), `pulse` at each `STRETCH` of the way it has covered, `ends`
//! where it stops or lands. Of a guard's: `caught` where it stopped a blow, `hit` where it
//! stopped a bolt, `parried` on the body that turned a blow aside. Nothing while it is only held.

use glam::Vec3;
use gm_core::vocab::{Ability, Guard, MoveKind, Verb};
use gm_model::fx::{Beat, Row};

use super::recipes::{AREA, Ctx, Maker, Of, PROJECTILE, Pass, Place};
use super::{Effects, Fighter, FxMesh, Side};

/// What the client knows of an ability's moves and guards.
#[derive(Clone, Copy, Debug, Default)]
pub struct Does {
    /// How fast it carries the body along the ground (a dash, a charge); 0 for any other.
    pub speed: f32,
    /// It throws the body into the air.
    pub leaps: bool,
    /// The share of a blow its guard takes; 0 for no block.
    pub takes: f32,
    pub parries: bool,
}

impl Does {
    pub fn of(ab: &Ability) -> Does {
        let mut does = Does::default();
        for step in &ab.steps {
            match &step.verb {
                Verb::MoveSelf(go) => match go.kind {
                    MoveKind::Dash { speed, .. } | MoveKind::Charge { speed, .. } => {
                        does.speed = speed;
                    }
                    MoveKind::Leap { .. } => does.leaps = true,
                    MoveKind::Blink { .. } => {}
                },
                Verb::Guard(Guard::Block(b)) => does.takes = b.mitigation,
                Verb::Guard(Guard::Parry(_)) => does.parries = true,
                _ => {}
            }
        }
        does
    }
}

/// How a body goes this frame, as far as its look needs it.
#[derive(Clone, Copy, Debug)]
pub struct Way {
    /// It is carried along by a dash or a charge.
    pub carried: bool,
    pub on_ground: bool,
    pub vel: Vec3,
}

/// A move of a body that is not over.
#[derive(Clone, Copy, Debug)]
pub struct Going {
    of: Of,
    age: f32,
    /// It was seen carried, or in the air, since it set off.
    under_way: bool,
    leaps: bool,
    /// Where the last stretch of its way began.
    from: Vec3,
    yaw: f32,
}

/// How much of the way each `pulse` of a move is for, in units.
pub const STRETCH: f32 = 74.0;
/// A move that never came to anything (refused, stopped at a wall on its first tick) is
/// forgotten after this; a leap that has not landed after the second.
const NOT_BEGUN: f32 = 0.35;
const LONGEST: f32 = 4.0;
/// A leap is not over before this, whatever the ground says: its first frames still stand.
const LEAP_LEAST: f32 = 0.12;
/// How long a body that came down from a leap is drawn landing.
const LANDS: f32 = 0.34;
/// How long after a parry's stance a blow of that body's is its answer.
const ANSWERS: f32 = 0.35;
/// How far before the chest a guard meets a blow, and how far over it.
const MEETS: (f32, f32) = (21.0, 9.0);

fn yaw_of(way: Vec3) -> f32 {
    way.y.atan2(way.x).to_degrees()
}

impl Effects {
    /// The body `key` begins the ability `of`, one that carries it: its `release` is made as
    /// the frame next says how it goes (`moves`). Nothing for any other ability.
    pub fn sets_off(&mut self, key: u32, of: Of) {
        let does = self.book.does(of);
        if does.speed > 0.0 || does.leaps {
            self.going.insert(
                key,
                Going {
                    of,
                    age: 0.0,
                    under_way: false,
                    leaps: does.leaps,
                    from: Vec3::NAN,
                    yaw: 0.0,
                },
            );
        }
    }

    /// The body `key` is seen to act `of`: when that is a leap and none of its is in the air
    /// already, it sets off. (A dash of another's is known by its pace: `moves`.)
    pub fn seen_to_leap(&mut self, key: u32, of: Of) {
        if self.book.does(of).leaps && !self.going.contains_key(&key) {
            self.sets_off(key, of);
        }
    }

    /// How the body `f` goes this frame, told of every body alive after `fighter`. A body seen
    /// carried whose ability nobody told (the wire names none with a dash) is taken for the
    /// one of the zone's that goes as fast.
    pub fn moves(&mut self, f: &Fighter, way: Way, mesh: &mut FxMesh) {
        let dt = self.dt;
        if let Some((_, age)) = self.landed.get_mut(&f.key) {
            *age += dt;
            if *age >= LANDS {
                self.landed.remove(&f.key);
            }
        }
        if !self.going.contains_key(&f.key) {
            let speed = way.vel.truncate().length();
            // (The own prediction says which it is, `sets_off`.)
            if !way.carried || speed < 1.0 || f.side == Side::Own {
                return;
            }
            let of = self.book.goes_at(speed);
            self.sets_off(f.key, of);
        }
        let Some(mut g) = self.going.get(&f.key).copied() else {
            return;
        };
        let place = |yaw: f32, feet: Vec3| Place {
            body: true,
            feet,
            chest: f.chest,
            yaw,
            ..Place::default()
        };
        if g.from.is_nan() {
            g.from = f.feet;
            g.yaw = f.yaw;
            if way.vel.truncate().length() > 60.0 {
                g.yaw = yaw_of(way.vel);
            }
            self.moved(Beat::Release, g.of, place(g.yaw, f.feet), f);
        }
        g.age += dt;
        let gone = f.feet - g.from;
        let far = gone.truncate().length();
        let on = if g.leaps { !way.on_ground } else { way.carried };
        g.under_way |= on;
        if !g.leaps && far >= STRETCH {
            g.yaw = yaw_of(gone);
            self.moved(Beat::Pulse, g.of, place(g.yaw, f.feet), f);
            g.from = f.feet;
        }
        if on && let Some(look) = self.book.find(g.of, Beat::Mark, Maker::First(PROJECTILE)) {
            let yaw = if far > 8.0 { yaw_of(gone) } else { g.yaw };
            let (ctx, row) = (seen_as(f.side), Row::default());
            let (at, eye, pass) = (place(yaw, f.feet), self.eye.get(), Pass::Unposed);
            self.book
                .draw(look, &at, &row, g.age, 0.0, &ctx, eye, pass, mesh);
        }
        let over = if g.leaps {
            way.on_ground && g.under_way && g.age > LEAP_LEAST
        } else {
            g.under_way && !way.carried
        };
        if over {
            self.moved(Beat::Ends, g.of, place(g.yaw, f.feet), f);
            if g.leaps {
                self.landed.insert(f.key, (g.of, 0.0));
            }
        }
        if over || g.age > LONGEST || (!g.under_way && g.age > NOT_BEGUN) {
            self.going.remove(&f.key);
        } else {
            self.going.insert(f.key, g);
        }
    }

    /// What carries the body `key` now, by the pack's id: the clip of another's charge is
    /// chosen by it.
    pub fn carried_by(&self, key: u32) -> Option<u16> {
        match self.going.get(&key)?.of {
            Of::Pack(id) => Some(id),
            _ => None,
        }
    }

    /// The stance a body that leaps is drawn in where the zone says `anim`, and the leap by the
    /// pack's id, whose clip it is: in the air from its first tick (the zone's word of that one
    /// is a cast), and for a moment after it came down a stance to recover in, for the picture
    /// alone. Nothing for a body that does anything else by then.
    pub fn leaping(&self, key: u32, anim: u8) -> Option<(u16, u8)> {
        use gm_core::sim::anim::{AIR, CAST, IDLE, RECOVER, RUN};
        let leaps = self.going.get(&key).filter(|g| g.leaps);
        let (of, drawn) = match (leaps, self.landed.get(&key)) {
            (Some(g), _) if matches!(anim, AIR | CAST | IDLE | RUN) => (g.of, AIR),
            (None, Some((of, _))) if matches!(anim, IDLE | RUN) => (*of, RECOVER),
            _ => return None,
        };
        Some((self.book.id_of(of)?, drawn))
    }

    fn moved(&mut self, beat: Beat, of: Of, place: Place, f: &Fighter) {
        let (maker, ctx) = (Maker::First(PROJECTILE), seen_as(f.side));
        self.moment(beat, of, maker, place, Row::default(), ctx, Some(f.key));
    }

    /// A guard took a blow, or part of it: `taken` of `whole`. The blow came from `from` at
    /// the body whose chest is at `chest` (the own one: `own`); a bolt where its striker last
    /// loosed one. What meets it is drawn where the guard is held, toward the striker.
    pub fn stopped(&mut self, own: bool, chest: Vec3, from: Vec3, by: u32, share: f32) {
        let of = if own { self.book.own_guard() } else { None };
        let of = of.unwrap_or_else(|| self.book.block_of(share));
        let to = (from - chest).with_z(0.0).normalize_or(Vec3::X);
        let place = Place {
            at: chest + to * MEETS.0 + Vec3::Z * MEETS.1,
            yaw: yaw_of(to),
            ..Place::default()
        };
        let bolt = self.book.verb(self.acted(by)) == Some(PROJECTILE);
        // (A guard whose recipe tells a bolt from a blow has a `hit`; Block's sparks are one.)
        let told = self.book.find(of, Beat::Hit, Maker::Verb(AREA)).is_some();
        let beat = if bolt && told {
            Beat::Hit
        } else {
            Beat::Caught
        };
        let ctx = seen_as(Side::Foe);
        self.moment(
            beat,
            of,
            Maker::Verb(AREA),
            place,
            Row::default(),
            ctx,
            None,
        );
    }

    /// The body `key` turned a blow aside: `parried` on it, toward whose blow it was.
    pub fn turned_aside(&mut self, key: u32, side: Side, chest: Vec3, from: Vec3) {
        let of = self.book.parry();
        let to = (from - chest).with_z(0.0).normalize_or(Vec3::X);
        let place = Place {
            body: true,
            feet: chest - Vec3::Z * super::chest_of(false),
            chest: super::chest_of(false),
            yaw: yaw_of(to),
            ..Place::default()
        };
        let row = Row {
            reach: ANSWER.0,
            arc_deg: ANSWER.1,
            ..Row::default()
        };
        let maker = Maker::Verb(AREA);
        self.moment(
            Beat::Parried,
            of,
            maker,
            place,
            row,
            seen_as(side),
            Some(key),
        );
    }

    /// Whether a blow of the body `key` that lands now is the answer to one it turned aside:
    /// it stood in a parry's stance a moment ago, and strikes nothing of its own.
    pub fn answers(&self, key: u32) -> bool {
        self.seen
            .get(&key)
            .is_some_and(|s| s.parried < ANSWERS && !gm_core::sim::anim::acts(s.anim))
    }
}

/// The answering cut's reach and arc (`parry`'s `swing`), for the terms of its trail.
const ANSWER: (f32, f32) = (72.0, 90.0);

fn seen_as(side: Side) -> Ctx {
    Ctx {
        side,
        harmful: true,
        damage: None,
    }
}

#[cfg(test)]
mod tests {
    use gm_core::sim::{anim, test_content};
    use gm_core::tick::TickRate;

    use super::super::FxVertex;
    use super::super::recipes::shipped_manifest;
    use super::super::recipes::tests::EYE;
    use super::*;

    const DT: f32 = 1.0 / 64.0;

    fn client() -> (Effects, gm_core::build::ContentPack) {
        let pack = test_content::pack(TickRate::COMBAT);
        let mut fx = Effects::default();
        fx.know(Some(&shipped_manifest()), Some(&pack));
        (fx, pack)
    }

    fn body(x: f32, anim: u8) -> Fighter {
        Fighter {
            key: 7,
            feet: Vec3::new(x, 50.0, 0.0),
            chest: 40.0,
            yaw: 0.0,
            anim,
            swing: None,
            side: Side::Foe,
            health: Some(90),
        }
    }

    /// Another's body carried along at `speed` for `secs`, a frame at a time: what each frame
    /// drew, and by which ability the client took it to be carried.
    fn carried(speed: f32, secs: f32) -> (Vec<Vec<FxVertex>>, Option<String>) {
        let (mut fx, pack) = client();
        let (mut by, mut x) = (None, 0.0);
        let frames = (0..96).map(|n| {
            let on = (n as f32) * DT < secs;
            let way = Way {
                carried: on,
                on_ground: true,
                vel: Vec3::X * if on { speed } else { 0.0 },
            };
            let mut mesh = FxMesh::default();
            fx.begin(DT);
            let f = body(x, if on { anim::DASH } else { anim::IDLE });
            fx.fighter(&f, &mut mesh);
            fx.moves(&f, way, &mut mesh);
            by = by.or(fx.carried_by(7));
            fx.draw(EYE, &mut mesh);
            fx.end();
            x += way.vel.x * DT;
            mesh.verts
        });
        let frames = frames.collect();
        let key = by.and_then(|id| pack.abilities.get(id as usize - 1));
        (frames, key.map(|d| d.key.clone()))
    }

    /// The wire names no ability with a dash's stance: the pace says which it is, and its look
    /// begins, trails behind the body and is over a second after.
    #[test]
    fn another_s_dash_and_charge_are_told_by_their_pace() {
        for (speed, secs, key) in [(900.0, 0.15, "dash"), (700.0, 0.4, "charge")] {
            let (frames, by) = carried(speed, secs);
            assert_eq!(by.as_deref(), Some(key));
            assert!(!frames[2].is_empty(), "{key} begins");
            let end = speed * secs;
            for v in frames.iter().flatten() {
                assert!(v.pos[0] < end + 80.0, "{key}: before the body: {:?}", v.pos);
            }
            let ((_, now), last) = (frames.split_at((secs / DT) as usize), frames.last());
            assert!(now[2].iter().any(|v| v.pos[0] < end - 40.0), "{key} trails");
            assert!(secs > 0.2 || last.is_some_and(Vec::is_empty), "{key} ends");
        }
    }

    /// A body that runs, and one that only holds its guard up, draws nothing of this.
    #[test]
    fn a_run_and_a_held_guard_draw_nothing() {
        let (mut fx, _) = client();
        for stance in [anim::RUN, anim::GUARD, anim::PARRY] {
            for _ in 0..30 {
                let mut mesh = FxMesh::default();
                fx.begin(DT);
                let way = Way {
                    carried: false,
                    on_ground: true,
                    vel: Vec3::X * 300.0,
                };
                fx.fighter(&body(0.0, stance), &mut mesh);
                fx.moves(&body(0.0, stance), way, &mut mesh);
                fx.draw(EYE, &mut mesh);
                fx.end();
                assert!(mesh.verts.is_empty(), "stance {stance}");
            }
        }
    }

    /// A stopped blow is met before the chest, toward the striker; the share it lost says
    /// whose guard it was, and a tower shield's is the bigger look.
    #[test]
    fn a_guard_s_sparks_are_where_it_is_held_and_as_big_as_it() {
        let chest = Vec3::new(0.0, 0.0, 40.0);
        let drawn = |share: f32| {
            let (mut fx, _) = client();
            fx.stopped(false, chest, Vec3::new(200.0, 0.0, 40.0), 9, share);
            let mut mesh = FxMesh::default();
            fx.begin(DT);
            fx.draw(EYE, &mut mesh);
            fx.end();
            mesh.verts
        };
        let (wall, block) = (drawn(0.8), drawn(0.5));
        assert!(wall.len() > block.len() && !block.is_empty());
        for v in wall.iter().chain(&block) {
            let off = Vec3::from(v.pos) - Vec3::new(21.0, 0.0, 49.0);
            assert!(off.length() < 40.0, "{off}");
        }
    }
}
