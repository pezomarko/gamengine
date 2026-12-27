//! Where a body is drawn facing, and whether it is drawn on its feet, on its way or in the
//! air (LOOK.md 13.9).

use glam::{Vec2, Vec3};
use gm_core::sim::{GuardState, Mover, anim};
use gm_core::vocab::Mode;
use gm_net::client::{ClientState, RenderEntity};
use gm_net::snapshot::flags;

/// A body turns toward its way of travel this fast when it is drawn.
const TURN_DEG_PER_SEC: f32 = 720.0;

/// A body runs facing its travel only while the travel is within this of where it
/// looks: a side-step is a run to the side; backing off is a backpedal, the eyes on
/// whom it backs off from.
const BACKPEDAL_DEG: f32 = 100.0;
/// One that is side-stepping goes on with it this much further round: whoever circles
/// somebody has its travel a little past square to its look, now under the line and now over
/// it, and was turned round and back each time.
const BACKPEDAL_MORE_DEG: f32 = 25.0;

/// Travel this near to the look is a walk straight ahead, and the body is drawn the way it
/// looks, which is told to a tenth of a degree. (The travel is read from places told to a
/// quarter of a unit: a walker's wanders by two degrees.) Further round than this, the body
/// is drawn this much short of its travel, so that nothing jumps at the line.
const AHEAD_DEG: f32 = 6.0;

/// Whoever has just struck, cast or guarded goes on facing whom it did that at for so long
/// before it turns to a side-step: in a fight one blow follows on another, and the body was
/// turned to its travel and back between any two.
const FACES_ON_SECS: f32 = 0.3;

/// Ground speed under which there is no way of travel to face.
const STILL: f32 = 10.0;

/// A turn is slower the less there is left of it: this long for the last degrees, where the
/// wander of a measured travel is, and this for what is wider than `WIDE_DEG`.
const EASE_SECS: f32 = 0.35;
const QUICK_SECS: f32 = 0.05;
const WIDE_DEG: f32 = 12.0;

/// A runner is drawn stopped once it has stood for this long, and fallen from an edge once it
/// has fallen for that long (a step of a stair, 18 units, is 0.21 s of it): a step to the left
/// after one to the right stands still for a tick, and the legs were let go and taken up again
/// each time (a clip's fade is 0.12 s).
const STOPS_SECS: f32 = 0.12;
const FALLS_SECS: f32 = 0.25;
/// But one that rises this fast has jumped.
const RISES: f32 = 60.0;

/// How a body is drawn turned and standing, kept from frame to frame.
///
/// Running or in the air, it faces its way of travel, so that a side-step is a run to the
/// side and not a slide of a body running ahead; in every other stance where it looks, which
/// is where its blow lands. The turn is quick, not a snap.
///
/// Whoever goes the way it looks is drawn by its look, which is exact; whoever goes aside of
/// it by its travel, which is measured; and the body is turned to either calmly. Until
/// 2026-12-24 it was turned to the measured travel at once, some degrees another way at
/// every snapshot (the owner: "erratic micro turning of character").
///
/// An RPG body (`free`, MODES.md 5.1) does not turn with its camera: it runs facing its
/// travel whichever way that is (no backpedal: `S` walks it toward the camera), turns to
/// where it looks only for an action (the zone fires there, or at its target while the
/// turn holds it, in which case the caller passes that yaw and `free` false), and in
/// every other stance stands as it was left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Facing {
    /// Drawn so last frame.
    yaw: f32,
    /// How far from the look its travel has it turned.
    aside: f32,
    /// How long it has done nothing but stand and go.
    at_ease: f32,
    /// Drawn running last frame, and for how long the zone has said otherwise.
    ran: bool,
    settling: f32,
    /// The way it looked as it sat down: a body on the ground does not turn with its eye.
    sat: Option<f32>,
}

fn guards(anim: u8) -> bool {
    matches!(anim, anim::GUARD | anim::PARRY)
}

pub(crate) fn own_look(m: &Mover, mode: Mode, camera: f32) -> (f32, bool) {
    let turned = m.lock_yaw.is_some();
    let look = if turned { m.yaw } else { camera };
    let free = mode == Mode::Rpg && !turned && m.guard == GuardState::None;
    (look, free)
}

pub(crate) fn other_look(c: Option<&ClientState>, e: &RenderEntity, at: f64) -> (f32, bool) {
    let classic = e.flags & flags::RPG != 0;
    if !(classic && guards(e.anim)) {
        return (e.yaw, classic);
    }
    let told = c.and_then(|c| c.pose_yaw(e.id, at));
    (told.unwrap_or(e.yaw), false)
}

/// The short way round from `from` to `to`, in degrees.
fn between(from: f32, to: f32) -> f32 {
    (to - from + 180.0).rem_euclid(360.0) - 180.0
}

/// So much of a turn of `off` degrees as is made in `dt` at the quickest.
fn quick(off: f32, dt: f32) -> f32 {
    let step = TURN_DEG_PER_SEC * dt;
    off.clamp(-step, step)
}

/// And so much of it when it is made calmly.
fn calm(off: f32, dt: f32) -> f32 {
    let wide = (off.abs() / WIDE_DEG).min(1.0);
    let secs = EASE_SECS + (QUICK_SECS - EASE_SECS) * wide;
    quick(off * (1.0 - (-dt / secs).exp()), dt)
}

impl Facing {
    /// Put there so, or seen so for the first time.
    pub(crate) fn placed(yaw: f32) -> Facing {
        Facing {
            yaw: yaw.rem_euclid(360.0),
            aside: 0.0,
            at_ease: FACES_ON_SECS,
            ran: false,
            settling: 0.0,
            sat: None,
        }
    }

    pub(crate) fn yaw(&self) -> f32 {
        self.yaw
    }

    /// The stance to draw one in that the zone has in `anim` and that goes `travel`: its
    /// own, but for a runner's that breaks off for a moment.
    pub(crate) fn stance(&mut self, anim: u8, travel: Vec3, dt: f32) -> u8 {
        let runs_on = match anim {
            anim::IDLE => STOPS_SECS,
            anim::AIR if travel.z < RISES => FALLS_SECS,
            _ => 0.0,
        };
        self.settling = if runs_on > 0.0 {
            self.settling + dt
        } else {
            0.0
        };
        self.ran = anim == anim::RUN || (self.ran && self.settling < runs_on);
        if self.ran { anim::RUN } else { anim }
    }

    /// The first frame of a body: turned already.
    pub(crate) fn first(look: f32, travel: Vec3, anim: u8, free: bool) -> Facing {
        let mut f = Facing::placed(look);
        for _ in 0..8 {
            f.turn(look, travel, anim, free, 0.25);
        }
        f
    }

    /// One frame of `dt` seconds of a body that looks along `look`, goes `travel` units a
    /// second and stands in `anim`: the yaw to draw it with.
    pub(crate) fn turn(&mut self, look: f32, travel: Vec3, anim: u8, free: bool, dt: f32) -> f32 {
        let dt = dt.max(0.0);
        // Who sits stays turned the way he sat down, whatever he looks at: the camera goes
        // round him (LOOK.md 13.15), and his heel and his hand stay where they are.
        self.sat = anim::sits(anim).then(|| self.sat.unwrap_or(look));
        let look = self.sat.unwrap_or(look);
        let running = matches!(anim, anim::RUN | anim::AIR);
        if running || anim == anim::IDLE {
            self.at_ease += dt;
        } else {
            self.at_ease = 0.0;
        }
        let flat = travel.truncate();
        let way = (running && flat.length() > STILL).then(|| flat.y.atan2(flat.x).to_degrees());
        let step = if free {
            self.aside = 0.0;
            match way {
                Some(way) => calm(between(self.yaw, way), dt),
                None if anim::acts(anim) => quick(between(self.yaw, look), dt),
                None => 0.0,
            }
        } else {
            // (A runner that is not getting on is one whose frames the zone has not got yet:
            // it goes on as it went.)
            let want = match way {
                _ if self.at_ease < FACES_ON_SECS => 0.0,
                Some(way) => self.sidestep(between(look, way)),
                None if running => self.aside,
                None => 0.0,
            };
            self.aside = want;
            let off = between(self.yaw, look + want);
            if running {
                calm(off, dt)
            } else {
                quick(off, dt)
            }
        };
        self.yaw = (self.yaw + step).rem_euclid(360.0);
        self.yaw
    }

    /// How far aside of its look a body is drawn whose travel is `off` degrees from it.
    fn sidestep(&self, off: f32) -> f32 {
        let more = if self.aside.abs() > BACKPEDAL_DEG * 0.5 {
            BACKPEDAL_MORE_DEG
        } else {
            0.0
        };
        if off.abs() > BACKPEDAL_DEG + more {
            0.0
        } else {
            off.signum() * (off.abs() - AHEAD_DEG).max(0.0)
        }
    }
}

/// The own body's velocity this far from the way its player steers it was not turned by him,
/// or not yet,
const OFF_COURSE_DEG: f32 = 20.0;
/// and is believed once it has been so for this long: a slide along a wall is; a brush with a
/// corner or a shoulder is not (0.1 to 0.3 s as measured in the town: believed after 0.25 it
/// swung the body round just as it was over), nor is the moment a runner's old way takes to
/// die down after a key was pressed.
const OFF_COURSE_SECS: f32 = 0.4;
/// A slide is believed bit by bit, the whole of it after so long, and let go of as calmly:
/// believed at once, the body was swung 20 to 30 degrees along the wall and back where the
/// slide ended half a second later, at every second touch (2026-12-25).
const SLIDES_SECS: f32 = 0.8;
const SLID_SECS: f32 = 0.4;

/// The way the own body goes, for its drawing. Everybody else's is read from where they were;
/// of the own one the client knows where it is steered, at once and whatever it runs into:
/// drawn by its velocity alone it was swung to the wall and back at every touch.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Course {
    /// For how long it has been off its course.
    off: f32,
    /// How much of its slide it is drawn by, 0 to 1.
    slid: f32,
}

impl Course {
    /// The travel to turn it by after another `dt` seconds: along `wish`, the way it is
    /// steered (nothing: it is let run out), or along `velocity` where that is the truth.
    pub(crate) fn travel(&mut self, wish: Vec3, velocity: Vec3, dt: f32) -> Vec3 {
        let (steered, goes) = (wish.truncate(), velocity.truncate());
        if steered.length() < 0.01 || goes.length() <= STILL {
            *self = Course::default();
            return velocity;
        }
        let off = steered.angle_to(goes);
        self.off = if off.to_degrees().abs() > OFF_COURSE_DEG {
            self.off + dt
        } else {
            0.0
        };
        let step = if self.off > OFF_COURSE_SECS {
            dt / SLIDES_SECS
        } else {
            -dt / SLID_SECS
        };
        self.slid = (self.slid + step).clamp(0.0, 1.0);
        let way = Vec2::from_angle(off * self.slid).rotate(steered.normalize());
        (way * goes.length()).extend(velocity.z)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `secs` of frames: the yaw drawn after them.
    fn go(f: &mut Facing, look: f32, travel: Vec3, anim: u8, free: bool, secs: f32) -> f32 {
        for _ in 0..(secs * 100.0).round() as u32 {
            f.turn(look, travel, anim, free, 0.01);
        }
        f.yaw
    }

    /// The same of a body drawn at `from` before.
    fn after(from: f32, look: f32, travel: Vec3, anim: u8, free: bool, secs: f32) -> f32 {
        go(&mut Facing::placed(from), look, travel, anim, free, secs)
    }

    fn near(a: f32, b: f32, within: f32) -> bool {
        between(a, b).abs() <= within
    }

    #[test]
    fn who_sits_stays_as_he_sat_down_and_turns_to_his_look_once_he_is_up() {
        let mut f = Facing::placed(80.0);
        // It is turned to the look it sat down with, though that turn was not done,
        assert!(near(
            go(&mut f, 90.0, Vec3::ZERO, anim::SIT, false, 0.3),
            90.0,
            0.1
        ));
        // and to no other while it sits or gets up;
        assert!(near(
            go(&mut f, 250.0, Vec3::ZERO, anim::SIT, false, 2.0),
            90.0,
            0.1
        ));
        assert!(near(
            go(&mut f, 250.0, Vec3::ZERO, anim::RISE, false, 0.5),
            90.0,
            0.1
        ));
        // up again, to where its player looks by now.
        assert!(near(
            go(&mut f, 250.0, Vec3::ZERO, anim::IDLE, false, 0.6),
            250.0,
            0.5
        ));
    }

    #[test]
    fn a_running_body_faces_its_travel_and_an_acting_one_its_aim() {
        let side = Vec3::new(0.0, 200.0, 0.0);
        // Looking along +x and stepping to the left (+y): drawn running that way, turned
        // to it over a few frames rather than at once.
        assert!(near(
            Facing::first(0.0, side, anim::RUN, false).yaw,
            90.0,
            AHEAD_DEG + 0.1
        ));
        let turned = after(0.0, 0.0, side, anim::RUN, false, 0.05);
        assert!((30.0..37.0).contains(&turned), "{turned}");
        let there = after(0.0, 0.0, side, anim::RUN, false, 1.5);
        assert!(near(there, 90.0, AHEAD_DEG + 0.5), "{there}");
        // Winding up a blow: back to the aim, where the blow lands, as quickly as a turn
        // goes. In the air, the travel.
        assert!(near(
            after(90.0, 0.0, side, anim::WINDUP, false, 0.13),
            0.0,
            0.1
        ));
        assert!(near(
            after(90.0, 0.0, side, anim::AIR, false, 1.5),
            90.0,
            AHEAD_DEG + 0.5
        ));
        // Standing still, or guarding: the aim. Backing off: a backpedal, the aim kept.
        for (travel, anim) in [(Vec3::ZERO, anim::RUN), (side, anim::GUARD)] {
            assert!(near(
                Facing::first(30.0, travel, anim, false).yaw,
                30.0,
                0.1
            ));
        }
        let back = Vec3::new(-200.0, 50.0, 0.0);
        assert!(near(
            Facing::first(0.0, back, anim::RUN, false).yaw,
            0.0,
            0.1
        ));
        // Straight ahead is the look, whatever the measure of the travel says.
        let ahead = Vec3::new(60.0, 5.0, 0.0);
        assert!(near(
            after(0.0, 0.0, ahead, anim::RUN, false, 1.0),
            0.0,
            0.1
        ));
        // The turn takes the short way round.
        let on = after(
            350.0,
            0.0,
            Vec3::new(200.0, 60.0, 0.0),
            anim::RUN,
            false,
            0.02,
        );
        assert!(!(12.0..=350.0).contains(&on), "{on}");
    }

    #[test]
    fn an_rpg_body_stands_as_it_was_left_and_turns_only_for_an_action() {
        let still = Vec3::ZERO;
        // Standing, the camera orbits (the look turns): the body stays where it was drawn.
        assert!(near(
            after(90.0, 0.0, still, anim::IDLE, true, 0.25),
            90.0,
            0.1
        ));
        assert!(near(
            after(90.0, 180.0, still, anim::GUARD, true, 0.25),
            90.0,
            0.1
        ));
        // Never drawn yet: the look, once.
        assert!(near(
            Facing::first(30.0, still, anim::IDLE, true).yaw,
            30.0,
            0.1
        ));
        // Walking toward the camera (S): a run that way, not a backpedal.
        let back = Vec3::new(-200.0, 0.0, 0.0);
        assert!(near(
            after(180.0, 0.0, back, anim::RUN, true, 0.25),
            180.0,
            0.1
        ));
        let turned = after(180.0, 0.0, back, anim::RUN, false, 1.5);
        assert!(near(turned, 0.0, 0.5), "{turned}");
        // An action without a target fires the camera's way: the body turns to it.
        assert!(near(
            after(90.0, 0.0, still, anim::CAST, true, 0.25),
            0.0,
            0.1
        ));
        // A target-action's turn: the caller passes the mover's yaw and no freedom.
        assert!(near(
            after(90.0, 45.0, still, anim::IDLE, false, 0.25),
            45.0,
            0.1
        ));
    }

    #[test]
    fn a_classic_guard_turns_the_own_body_and_letting_go_leaves_it() {
        let pack = gm_core::sim::test_content::pack(gm_core::tick::TickRate::COMBAT);
        let build = pack.build("ironclad").unwrap().clone();
        let sheet = gm_core::build::Sheet::new(build, &pack, 1);
        let still = Vec3::ZERO;
        let back = Vec3::new(-200.0, 0.0, 0.0);
        let (camera, enemy) = (180.0, 90.0);
        let parry = GuardState::Parry { until: 9 };
        for (guard, pose) in [(GuardState::Block, anim::GUARD), (parry, anim::PARRY)] {
            for late in [0.02, 0.15, 1.0] {
                for travel in [still, back] {
                    let mut m = Mover::spawn(Vec3::ZERO, camera, &sheet);
                    let mut f = Facing::placed(0.0);
                    let mut shown = |m: &Mover, travel, anim, secs| {
                        let (look, free) = own_look(m, Mode::Rpg, camera);
                        go(&mut f, look, travel, anim, free, secs)
                    };
                    m.guard = guard;
                    m.yaw = camera;
                    assert!(
                        near(shown(&m, travel, pose, 0.3), camera, 0.1),
                        "nobody near"
                    );
                    m.lock_yaw = Some((enemy, 1));
                    m.yaw = enemy;
                    assert!(near(shown(&m, travel, pose, 0.3), enemy, 0.1));
                    m.guard = GuardState::None;
                    m.lock_yaw = None;
                    m.yaw = camera;
                    let left = shown(&m, travel, pose, late);
                    assert!(near(left, enemy, 0.1), "{pose} let go {late} s ago: {left}");
                    let left = shown(&m, still, anim::IDLE, 1.0);
                    assert!(near(left, enemy, 0.1), "{pose} is over: {left}");
                    let gone = shown(&m, back, anim::RUN, 1.5);
                    assert!(near(gone, 180.0, 0.5), "{gone}");
                }
            }
            let mut m = Mover::spawn(Vec3::ZERO, camera, &sheet);
            for mode in [Mode::Action, Mode::Fps] {
                for guard in [guard, GuardState::None] {
                    m.guard = guard;
                    assert_eq!(own_look(&m, mode, camera), (camera, false));
                }
            }
        }
    }

    #[test]
    fn the_own_body_goes_where_it_is_steered_until_it_slides() {
        let ahead = Vec3::X;
        let on = Vec3::X * 300.0;
        // Held up by a corner for a few ticks of a town's, it is still on its way.
        let knocked = Vec3::Y * 200.0;
        let mut c = Course::default();
        let mut go = |wish: Vec3, velocity: Vec3, secs: f32| {
            (0..(secs * 100.0).round() as u32)
                .map(|_| c.travel(wish, velocity, 0.01))
                .last()
                .unwrap()
        };
        assert_eq!(go(ahead, on, 0.5), on);
        for _ in 0..4 {
            assert_eq!(go(ahead, knocked, 0.3), Vec3::X * 200.0);
            assert_eq!(go(ahead, on, 0.1), on);
        }
        // A slide that ends as it begins to be believed has hardly turned it.
        let way = |v: Vec3| v.y.atan2(v.x).to_degrees();
        for _ in 0..4 {
            let turned = way(go(ahead, knocked, 0.55));
            assert!((5.0..25.0).contains(&turned), "{turned}");
            assert_eq!(go(ahead, on, 0.4), on);
        }
        // Along a wall it comes to go the wall's way, and its own again once it is past it.
        let half = way(go(ahead, knocked, 0.8));
        assert!((35.0..55.0).contains(&half), "{half}");
        assert!((way(go(ahead, knocked, 0.5)) - 90.0).abs() < 0.1);
        assert_eq!(go(ahead, on, 0.5), on);
        // A side-step is one from the frame the key is down, not when the run has died down.
        assert_eq!(go(Vec3::Y, on, 0.01), Vec3::Y * 300.0);
        // Let go of, it runs out the way it went; a fall keeps its fall.
        assert_eq!(go(Vec3::ZERO, on, 0.5), on);
        assert_eq!(go(ahead, on - Vec3::Z * 90.0, 0.1), on - Vec3::Z * 90.0);
    }

    #[test]
    fn who_strikes_as_it_steps_aside_faces_whom_it_strikes_between_the_blows() {
        let side = Vec3::new(0.0, 180.0, 0.0);
        let mut f = Facing::placed(0.0);
        let mut go = |anim: u8, secs: f32| go(&mut f, 0.0, side, anim, false, secs);
        assert!(near(go(anim::RUN, 1.0), 90.0, AHEAD_DEG + 1.0));
        for _ in 0..4 {
            assert!(near(go(anim::SWING, 0.2), 0.0, 0.1));
            assert!(near(go(anim::RUN, 0.25), 0.0, 0.1));
        }
        // The fight over, it runs to the side again.
        assert!(near(go(anim::RUN, 1.0), 90.0, AHEAD_DEG + 1.0));
    }

    #[test]
    fn a_runner_that_breaks_off_for_a_tick_is_drawn_running_on() {
        let on = Vec3::new(200.0, 0.0, 0.0);
        // What the zone says, for how long, and what is drawn at the end of it.
        let mut f = Facing::placed(0.0);
        let mut after = |anim: u8, travel: Vec3, secs: f32| {
            (0..(secs * 100.0).round() as u32)
                .map(|_| f.stance(anim, travel, 0.01))
                .last()
                .unwrap()
        };
        assert_eq!(after(anim::IDLE, Vec3::ZERO, 0.01), anim::IDLE, "it stands");
        assert_eq!(after(anim::RUN, on, 0.5), anim::RUN);
        // A tick of standing, of falling off a kerb: the run goes on.
        assert_eq!(after(anim::IDLE, Vec3::ZERO, 0.05), anim::RUN);
        assert_eq!(after(anim::RUN, -on, 0.1), anim::RUN);
        assert_eq!(after(anim::AIR, on - Vec3::Z * 40.0, 0.1), anim::RUN);
        assert_eq!(after(anim::RUN, on, 0.1), anim::RUN);
        // A stop, a fall and a jump are drawn; a jump at once, and what is done with the
        // arms too.
        assert_eq!(after(anim::IDLE, Vec3::ZERO, 0.15), anim::IDLE);
        assert_eq!(after(anim::RUN, on, 0.1), anim::RUN);
        assert_eq!(after(anim::AIR, on - Vec3::Z * 90.0, 0.2), anim::RUN);
        assert_eq!(after(anim::AIR, on - Vec3::Z * 90.0, 0.1), anim::AIR);
        assert_eq!(after(anim::RUN, on, 0.1), anim::RUN);
        assert_eq!(after(anim::AIR, on + Vec3::Z * 200.0, 0.01), anim::AIR);
        assert_eq!(after(anim::RUN, on, 0.1), anim::RUN);
        assert_eq!(after(anim::WINDUP, on, 0.01), anim::WINDUP);
        assert_eq!(after(anim::IDLE, Vec3::ZERO, 0.01), anim::IDLE);
    }

    #[test]
    fn whoever_circles_somebody_is_not_turned_round_and_back() {
        // A side-step whose travel wanders about square to the look and ten degrees past it.
        let mut f = Facing::placed(0.0);
        let travel = |i: u32| {
            let off = 100.0 + 8.0 * (i as f32 * 0.4).sin();
            let (sin, cos) = off.to_radians().sin_cos();
            Vec3::new(cos, sin, 0.0) * 180.0
        };
        let start = Vec3::new(0.0, 180.0, 0.0);
        go(&mut f, 0.0, start, anim::RUN, false, 2.0);
        for i in 0..1000 {
            let yaw = f.turn(0.0, travel(i), anim::RUN, false, 0.01);
            assert!((70.0..110.0).contains(&yaw), "{yaw}");
        }
        // Along a wall it goes the wall's way, whatever its look does before it.
        let mut last = go(&mut f, 0.0, start, anim::RUN, false, 2.0);
        for i in 0..400 {
            let look = (i / 5) as f32;
            let yaw = f.turn(look, start, anim::RUN, false, 0.01);
            assert!((yaw - last).abs() < 0.5, "{last} {yaw}");
            last = yaw;
        }
        // Backing away and to the side is a backpedal still.
        let back = Vec3::new(-130.0, 130.0, 0.0);
        go(&mut f, 0.0, back, anim::RUN, false, 2.0);
        assert!(near(f.yaw, 0.0, 0.5), "{}", f.yaw);
    }
}
