//! The rite itself (START.md 3.2, LOOK.md 13.8): the three seconds between "Bind this build"
//! and the banner. The game holds still for them: the windows and the HUD are gone, the man
//! kneels before the altar, the eye stands beside the two of them and draws slowly in, the
//! altar's fires rise in his element's colour, and the Signature is named, large and alone.
//!
//! Nothing here decides anything: the hub has bound the build before the first of it. It is
//! what the client shows of it, and it lets go at once when the body is struck. The clock, the
//! eye, the light and the drawing are here; what of the game stands still is
//! `app/moments/act.rs`.

use glam::Vec3;
use gm_core::movement::yaw_vectors;
use gm_core::sim::{buttons, yaw_toward};
use gm_core::trace::{CollisionWorld, Hull};

use crate::fx::FxMesh;
use crate::ui::{Canvas, Ink, LAYER_PLATES, Rect, Style, Ui};

/// How long the game holds still.
pub(crate) const LASTS: f32 = 3.0;
/// The Signature is named from here on: the light has risen by then.
const NAMED: f32 = 1.1;
/// The name is this much larger than a card's headline.
const LARGE: f32 = 1.5;
/// The dark the act comes out of and goes into: the eye's place changes behind it.
const VEIL: f32 = 0.22;
/// He goes down on his knees within the first of these, and gets up from the second on, so
/// that he stands when the game is his again.
const KNEELS: std::ops::Range<f32> = 0.1..0.6;
const RISES: f32 = LASTS - 0.5;

/// An altar's stone is this near the map's point of it (`gm_altar`, where one stands to use
/// it), and its top this high over the floor.
pub(crate) const STONE_NEAR: f32 = 96.0;
const STONE_HIGH: f32 = 44.0;
/// The fires of the altar are those this near its stone.
const FIRES_NEAR: f32 = 160.0;
/// The candles on an altar's cloth stand this far to each side of its middle.
const CANDLES: f32 = 12.0;

/// How far the eye stands off at first, and the part of it left at the end.
const OFF: f32 = 136.0;
const DRAWN_IN: f32 = 0.74;
/// An eye nearer than this shows neither of the two.
const LEAST: f32 = 70.0;
/// The eye keeps this far from a wall behind it, and another body this far from its line.
const SKIN: f32 = 10.0;
const BODY: f32 = 26.0;

/// The eye of the act: it draws in from `from` to `to`, looking at `at` all the while.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Shot {
    from: Vec3,
    to: Vec3,
    at: Vec3,
}

/// Where the act is played.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Place {
    /// The middle of the kneeling man (the hull's origin), and the altar's top.
    pub man: Vec3,
    pub stone: Vec3,
}

impl Place {
    /// `point` is the map's altar, `stones` the props that are one: the nearest to the point
    /// is what stands there; without one the stone is thought beyond the point.
    pub(crate) fn of(man: Vec3, point: Vec3, stones: impl Iterator<Item = Vec3>) -> Place {
        let floor = man.z + Hull::Player.mins().z;
        let far = |at: &Vec3| (*at - point).truncate().length();
        let near = stones.filter(|at| far(at) <= STONE_NEAR);
        let mut stone = near.min_by(|a, b| far(a).total_cmp(&far(b))).unwrap_or({
            let ahead = (point - man).truncate().normalize_or_zero();
            point + ahead.extend(0.0) * 40.0
        });
        stone.z = floor + STONE_HIGH;
        Place { man, stone }
    }

    /// The altar's own fires out of the map's; where it has none, the two candles that stand on
    /// the cloth.
    pub(crate) fn fires(&self, all: impl Iterator<Item = Vec3>) -> Vec<Vec3> {
        let near: Vec<Vec3> = all
            .filter(|fire| (*fire - self.stone).length() <= FIRES_NEAR)
            .collect();
        if !near.is_empty() {
            return near;
        }
        let along = (self.stone - self.man)
            .truncate()
            .normalize_or(glam::Vec2::X);
        let across = along.perp().extend(0.0) * CANDLES;
        [-across, across]
            .map(|to| self.stone + to + Vec3::Z * 8.0)
            .to_vec()
    }

    /// The way he faces: the stone.
    pub(crate) fn yaw(&self) -> f32 {
        yaw_toward(self.man, self.stone)
    }
}

/// One who sits this near the way to the stone, in degrees, sits before the altar.
const BEFORE: f32 = 25.0;

/// Whether a body that sits at `man`, turned to `yaw`, kneels before the altar of `place`
/// (LOOK.md 13.14): the rite turns who performs it to the stone, so everybody who looks on
/// sees him kneel, and nothing of it is on the wire. Who sits there any other way rests.
pub(crate) fn kneels(place: &Place, yaw: f32) -> bool {
    let off = (yaw - place.yaw() + 180.0).rem_euclid(360.0) - 180.0;
    off.abs() <= BEFORE
}

/// The places the eye may stand, as turns from straight behind him and heights over the
/// floor, best first: from behind his shoulder with the stone before him, from the side, then
/// higher and further behind, where a wall is close on both.
const STANDS: [(f32, f32); 8] = [
    (58.0, 62.0),
    (-58.0, 62.0),
    (86.0, 58.0),
    (-86.0, 58.0),
    (28.0, 88.0),
    (-28.0, 88.0),
    (112.0, 64.0),
    (-112.0, 64.0),
];

/// The eye with a clear sight of the man and of the stone, and nobody of `others` before
/// them. `None`: there is no such place, and the act is seen from the own eyes.
pub(crate) fn shot(world: &dyn CollisionWorld, place: &Place, others: &[Vec3]) -> Option<Shot> {
    let floor = place.man.z + Hull::Player.mins().z;
    let across = place.stone - place.man;
    // Between the two, nearer to him; a tall altar room keeps both under the name.
    let mut at = place.man + across.truncate().extend(0.0) * 0.45;
    at.z = floor + 27.0;
    let head = place.man + Vec3::Z * 12.0;
    let clear = |from: Vec3, to: Vec3| {
        let tr = world.trace(Hull::Point, from, to);
        !tr.start_solid && tr.fraction >= 0.96
    };
    let hidden = |eye: Vec3| {
        let line = head - eye;
        others.iter().any(|b| {
            let t = ((*b - eye).dot(line) / line.length_squared().max(1.0)).clamp(0.0, 1.0);
            (eye + line * t - *b).length() < BODY && t < 0.85
        })
    };
    let stand = |(turn, high): (f32, f32)| {
        let (ahead, _) = yaw_vectors(place.yaw() + 180.0 + turn);
        let mut eye = at + ahead * OFF;
        eye.z = floor + high;
        // As far out as the walls let it, from over his head.
        let tr = world.trace(Hull::Point, head, eye);
        let whole = (eye - head).length();
        let free = (whole * tr.fraction - SKIN * f32::from(tr.fraction < 1.0)).max(0.0);
        let eye = head + (eye - head) * (free / whole);
        let sees = !tr.start_solid && clear(eye, head) && clear(eye, place.stone + Vec3::Z * 10.0);
        (eye, free, sees && free >= LEAST)
    };
    let stands: Vec<(Vec3, f32, bool)> = STANDS.into_iter().map(stand).collect();
    let good = stands.iter().filter(|(_, _, sees)| *sees);
    let eye = (good
        .clone()
        .find(|(eye, free, _)| *free >= OFF * 0.8 && !hidden(*eye)))
    .or_else(|| good.clone().find(|(eye, _, _)| !hidden(*eye)))
    .or_else(|| good.clone().next())?
    .0;
    let to = at + (eye - at) * DRAWN_IN;
    Some(Shot { from: eye, to, at })
}

impl Shot {
    /// The eye and its angles `t` seconds into the act.
    pub(crate) fn eye(&self, t: f32) -> (Vec3, f32, f32) {
        let eye = self.from.lerp(self.to, ease(t / LASTS));
        let d = (self.at - eye).normalize_or(Vec3::X);
        (eye, d.y.atan2(d.x).to_degrees(), -d.z.asin().to_degrees())
    }

    /// The lens closes a little as well.
    pub(crate) fn zoom(&self, t: f32) -> f32 {
        1.15 + 0.15 * ease(t / LASTS)
    }
}

/// From 0 to 1, slow at both ends.
fn ease(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// How high the fires stand `t` seconds into it, 0 to 1: up while he kneels, whole as the
/// name comes, and down with the act.
pub(crate) fn risen(t: f32) -> f32 {
    ease((t - 0.25) / (NAMED - 0.25)) * ease((LASTS + 0.35 - t) / 0.7)
}

/// The Signature has been named by now.
pub(crate) fn named(t: f32) -> bool {
    t >= NAMED
}

/// What the body does `t` seconds into it, whatever keys are down: it kneels, and gets up
/// again. (A press sits a standing body down and stands a sitting one up: each is pressed
/// only where it does what it is for.)
pub(crate) fn presses(t: f32, seated: bool) -> u16 {
    let sit = if seated {
        t >= RISES
    } else {
        KNEELS.contains(&t)
    };
    if sit { buttons::SIT } else { 0 }
}

/// The altar's answer: its fires rise in `ink`, a light stands on the stone, and what wakes
/// goes over from the stone to the man's hands, all of it there as the name comes.
pub(crate) fn light(
    fx: &mut FxMesh,
    place: &Place,
    fires: &[Vec3],
    ink: [f32; 3],
    (t, eye): (f32, Vec3),
) {
    let up = risen(t);
    if up <= 0.01 {
        return;
    }
    let of = |a: f32| [ink[0], ink[1], ink[2], a];
    let pale = |a: f32| {
        let c = ink.map(|c| c + (1.0 - c) * 0.4);
        [c[0], c[1], c[2], a]
    };
    for (n, fire) in fires.iter().enumerate() {
        for k in 0..9 {
            let kf = k as f32 / 8.0;
            let lick = 0.75 + 0.25 * (t * (9.0 + 2.0 * kf) + kf * 5.0 + n as f32 * 2.1).sin();
            let sway = 2.5 * kf * (t * 6.0 + kf * 4.0 + n as f32).sin();
            let at = *fire + Vec3::new(sway, sway * 0.6, 4.0 + 46.0 * kf * up);
            fx.glint(
                at,
                (13.0 - 8.5 * kf) * (0.5 + up) * lick,
                eye,
                of(0.6 * up * (1.0 - 0.6 * kf)),
            );
        }
    }
    // On the stone: a light that stands up out of it, brighter at its foot.
    for (r, high, a) in [(7.0, 120.0, 0.34), (15.0, 78.0, 0.2)] {
        let foot = place.stone - Vec3::Z * 6.0;
        fx.wall(foot, r * (0.6 + 0.4 * up), high * up, of(a * up), of(0.0));
    }
    fx.glint(place.stone + Vec3::Z * 8.0, 34.0 * up, eye, pale(0.55 * up));
    // What wakes: sparks from the stone to his hands, high in the middle of the way.
    let hands = place.man + Vec3::Z * 2.0;
    for k in 0..22 {
        let kf = k as f32;
        let on = t * 1.15 - 0.35 - kf * 0.055;
        if !(0.0..1.0).contains(&on) {
            continue;
        }
        let way = |x: f32| {
            let side = (kf * 2.4).sin() * 16.0 * (x * std::f32::consts::PI).sin();
            let over = 30.0 * (x * std::f32::consts::PI).sin() * (0.7 + 0.3 * (kf * 1.7).cos());
            let line = (hands - place.stone).normalize_or(Vec3::X);
            place.stone.lerp(hands, x)
                + Vec3::Z * over
                + line.cross(Vec3::Z).normalize_or_zero() * side
        };
        let x = ease(on);
        let a = (on * 6.0).min(1.0) * ((1.0 - on) * 5.0).min(1.0);
        let head = way(x);
        // A thread in the element's colour, and a point of light at its head.
        fx.streak(
            way((x - 0.15).max(0.0)),
            head,
            0.8,
            eye,
            of(0.0),
            of(0.8 * a),
        );
        fx.glint(head, 3.4, eye, pale(0.95 * a));
    }
    // In his hands as the name comes: a flash that goes at once.
    let since = t - NAMED;
    if (0.0..0.9).contains(&since) {
        let gone = 1.0 - since / 0.9;
        // (Round: a glint is a diamond, and as large as this one sees it.)
        let to = eye - hands;
        fx.disc(hands, to, 22.0 + 44.0 * since, pale(0.8 * gone * gone));
        let feet = place.man + Vec3::Z * (Hull::Player.mins().z + 0.5);
        fx.disc(feet, Vec3::Z, 24.0 + 90.0 * since, of(0.5 * gone * gone));
    }
}

/// How dark the whole frame is `t` seconds into it: the cut to the act's eye, and the cut
/// back, are made in the dark.
fn veil(t: f32) -> f32 {
    let from = 1.0 - t / VEIL;
    let to = 1.0 - (LASTS - t) / VEIL;
    from.max(to).clamp(0.0, 1.0)
}

/// Over the world: the bars, and the name.
pub(crate) fn draw<C: Canvas>(ui: &mut Ui<'_, C>, t: f32, name: &str) {
    let (w, h) = ui.canvas.size();
    let s = ui.scale;
    ui.canvas.layer(LAYER_PLATES);
    let bar = (h * 0.105 * ease(t / 0.35)).round();
    ui.canvas.rect(0.0, 0.0, w, bar, [0.0, 0.0, 0.0, 1.0]);
    ui.canvas.rect(0.0, h - bar, w, bar, [0.0, 0.0, 0.0, 1.0]);
    let dark = veil(t);
    if dark > 0.0 {
        ui.canvas.rect(0.0, 0.0, w, h, [0.0, 0.0, 0.0, dark]);
    }
    if !named(t) || name.is_empty() {
        return;
    }
    // The name stands on the world: a shade behind it that has no edge, so that it is read
    // over the altar's light as over a dark wall.
    let come = ease((t - NAMED) / 0.3);
    let wide = ui.measure(Style::Display, name) * LARGE;
    let line = ui.line_of(Style::Display) * LARGE;
    let (x, y) = (((w - wide) * 0.5).round(), (h * 0.73).round());
    let shade = Rect::new(x - 40.0 * s, y - 10.0 * s, wide + 80.0 * s, line + 16.0 * s);
    let steps = 12;
    for k in 0..steps {
        let part = k as f32 / steps as f32 * 0.5;
        ui.canvas.rect(
            shade.x + shade.w * part * 0.5,
            shade.y + shade.h * part,
            shade.w * (1.0 - part),
            shade.h * (1.0 - 2.0 * part),
            [0.0, 0.0, 0.0, 0.07 * come],
        );
    }
    let ink = if come < 0.5 { Ink::Bone } else { Ink::Gold };
    ui.text_by(LARGE, (Style::Display, ink), (x, y), name);
}

#[cfg(test)]
mod tests {
    use super::*;
    use gm_core::collide::BoxWorld;

    /// He stands two steps before an altar at the far wall of a room.
    fn town() -> (BoxWorld, Place) {
        let mut world = BoxWorld::floor();
        world.push(Vec3::new(-400.0, 60.0, 0.0), Vec3::new(400.0, 90.0, 300.0));
        world.push(Vec3::new(-24.0, 28.0, 0.0), Vec3::new(24.0, 60.0, 40.0));
        let man = Vec3::new(0.0, -40.0, 24.0);
        let stones = [Vec3::new(300.0, 40.0, 40.0), Vec3::new(0.0, 40.0, 40.0)];
        let place = Place::of(man, Vec3::new(0.0, 0.0, 32.0), stones.into_iter());
        (world, place)
    }

    #[test]
    fn the_stone_is_the_prop_at_the_map_s_point_and_else_beyond_it() {
        let (_, place) = town();
        assert_eq!(place.stone, Vec3::new(0.0, 40.0, STONE_HIGH));
        assert_eq!(place.yaw(), 90.0);
        let man = Vec3::new(0.0, -40.0, 24.0);
        let bare = Place::of(man, Vec3::ZERO, std::iter::empty());
        assert_eq!(bare.stone, Vec3::new(0.0, 40.0, STONE_HIGH));
        // Its fires are the map's beside it, and else the candles on it, one to each side.
        let far = Vec3::new(900.0, 0.0, 50.0);
        let beside = Vec3::new(56.0, 40.0, 56.0);
        assert_eq!(place.fires([far, beside].into_iter()), [beside]);
        let candles = place.fires([far].into_iter());
        assert_eq!(candles[0].x, -candles[1].x);
        assert!((candles[0] - place.stone).length() < 20.0);
    }

    #[test]
    fn the_eye_sees_the_man_and_the_stone_and_draws_in() {
        let (world, place) = town();
        let shot = shot(&world, &place, &[]).unwrap();
        let (first, last) = (shot.eye(0.0), shot.eye(LASTS));
        assert!((last.0 - shot.at).length() < (first.0 - shot.at).length() * 0.8);
        for t in 0..=30 {
            let (eye, yaw, pitch) = shot.eye(t as f32 * 0.1);
            assert!(world.trace(Hull::Point, eye, place.man).fraction >= 1.0);
            // Both are in the frame: within 35 degrees of its middle.
            let look = gm_core::sim::view_dir(yaw, pitch);
            for seen in [place.man, place.stone] {
                assert!((seen - eye).normalize().dot(look) > 35f32.to_radians().cos());
            }
        }
    }

    #[test]
    fn a_wall_at_his_side_or_a_mate_before_him_moves_the_eye() {
        let (world, place) = town();
        let open = shot(&world, &place, &[]).unwrap();
        let line = (open.from + place.man) * 0.5;
        let other = shot(&world, &place, &[line]).unwrap();
        assert_ne!(open.from, other.from, "a mate stands in the line");
        // The wall closes on the side the eye would stand at.
        let (mut world, place) = town();
        let side = open.from.x.signum() * 40.0;
        world.push(
            Vec3::new(side.min(side * 2.0), -400.0, 0.0),
            Vec3::new(side.max(side * 2.0), 60.0, 300.0),
        );
        let walled = shot(&world, &place, &[]).unwrap();
        assert!(walled.from.x.signum() != open.from.x.signum() || walled.from.x.abs() < 40.0);
    }

    #[test]
    fn in_a_cupboard_there_is_no_eye_for_it() {
        let mut world = BoxWorld::floor();
        for (lo, hi) in [
            (Vec3::new(-90.0, -20.0, 0.0), Vec3::new(-20.0, 20.0, 90.0)),
            (Vec3::new(20.0, -20.0, 0.0), Vec3::new(90.0, 20.0, 90.0)),
            (Vec3::new(-90.0, -90.0, 0.0), Vec3::new(90.0, -20.0, 90.0)),
            (Vec3::new(-90.0, 20.0, 0.0), Vec3::new(90.0, 90.0, 90.0)),
            (Vec3::new(-90.0, -90.0, 60.0), Vec3::new(90.0, 90.0, 90.0)),
        ] {
            world.push(lo, hi);
        }
        let man = Vec3::new(0.0, 0.0, 24.0);
        let place = Place::of(man, Vec3::new(0.0, 40.0, 0.0), std::iter::empty());
        assert_eq!(shot(&world, &place, &[]), None);
    }

    /// The rite sits him down turned to the stone: that is the kneel, whoever looks. One who
    /// rests at the same altar with his back or his side to it rests.
    #[test]
    fn who_sits_turned_to_the_stone_kneels_and_who_sits_otherwise_rests() {
        let (_, place) = town();
        assert!(kneels(&place, place.yaw()));
        assert!(kneels(&place, place.yaw() - 360.0 + 10.0));
        for off in [40.0, 90.0, 180.0, -60.0] {
            assert!(!kneels(&place, place.yaw() + off), "{off}");
        }
    }

    #[test]
    fn he_kneels_and_stands_again_before_the_game_is_his() {
        let mut seated = false;
        let mut turns = Vec::new();
        for tick in 0..90 {
            let t = tick as f32 / 30.0;
            if presses(t, seated) & buttons::SIT != 0 {
                seated = !seated;
                turns.push(t);
            }
        }
        assert_eq!(turns.len(), 2, "down once and up once: {turns:?}");
        assert!(!seated && turns[0] < 0.2 && LASTS - turns[1] > 0.4);
        // One who could not go down (in the air) is not sat down as the act ends.
        assert_eq!(presses(RISES + 0.1, false), 0);
    }

    #[test]
    fn the_light_is_whole_as_the_name_comes_and_the_cuts_are_dark() {
        assert!(risen(0.0) == 0.0 && risen(NAMED) > 0.95 && risen(LASTS) < 0.6);
        assert!(veil(0.0) == 1.0 && veil(LASTS) == 1.0);
        assert!(veil(0.5) == 0.0 && veil(NAMED) == 0.0 && veil(LASTS - 0.4) == 0.0);
        assert!(!named(NAMED - 0.1) && named(NAMED));
        // It is read for long enough: three words want a second and a half.
        const { assert!(LASTS - VEIL - NAMED > 1.5) };
    }
}
