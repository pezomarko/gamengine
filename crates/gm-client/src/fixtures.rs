//! The fixtures drawn (START.md 5, "Doors"; CONTENT.md 14.8): a door, a chest: a body that
//! never moves and parts that turn about their hinges.

use glam::{Affine3A, Mat3A, Quat, Vec3};
use gm_core::build::ContentPack;
use gm_core::fixture::{Axis, FixtureIs, FixtureKind, Fixtures, PartMove, Placed, door};

use crate::fx::FxMesh;

/// A part hung on a fixture that stands at `stand`: its origin at `at` in the fixture's
/// space, turned by `yaw` there, and opened by `turn` degrees about its hinge `axis`.
/// Opening is clockwise seen from the axis's positive end: a left-handed turn (CONTENT.md
/// 14.8).
pub fn hang(stand: Affine3A, at: Vec3, yaw: f32, axis: Vec3, turn: f32) -> Affine3A {
    let hung =
        Quat::from_rotation_z(yaw.to_radians()) * Quat::from_axis_angle(axis, -turn.to_radians());
    stand * Affine3A::from_rotation_translation(hung, at)
}

/// A part slid `by` units along its own `axis` in place of turned.
fn slide(stand: Affine3A, at: Vec3, yaw: f32, axis: Vec3, by: f32) -> Affine3A {
    let hung = Quat::from_rotation_z(yaw.to_radians());
    stand * Affine3A::from_rotation_translation(hung, at + hung * (axis * by))
}

fn unit(axis: Axis) -> Vec3 {
    match axis {
        Axis::X => Vec3::X,
        Axis::Y => Vec3::Y,
        Axis::Z => Vec3::Z,
    }
}

/// The models a kind is drawn with: its body, if it has one, and its parts.
pub fn models(kind: &FixtureKind) -> impl Iterator<Item = &str> {
    let body = Some(kind.body.as_str()).filter(|body| !body.is_empty());
    body.into_iter()
        .chain(kind.parts.iter().map(|part| part.model.as_str()))
}

/// Every model of a fixture and where it stands, to `draw`: the body, and each part as far
/// on its way as `moved` says (degrees or units).
pub fn stand(
    kind: &FixtureKind,
    at: &Placed,
    moved: impl Fn(usize) -> f32,
    mut draw: impl FnMut(&str, Affine3A),
) {
    let axes = [Vec3::X, Vec3::Y, Vec3::Z].map(|a| at.turned(a) * at.scale);
    let frame = Affine3A {
        matrix3: Mat3A::from_cols(axes[0].into(), axes[1].into(), axes[2].into()),
        translation: at.origin.into(),
    };
    if !kind.body.is_empty() {
        draw(&kind.body, frame);
    }
    for (i, part) in kind.parts.iter().enumerate() {
        let (hung, by) = (Vec3::from(part.at), moved(i));
        let place = match part.moves {
            PartMove::Hinge(axis) => hang(frame, hung, part.yaw, unit(axis), by),
            PartMove::Slide(axis) => slide(frame, hung, part.yaw, unit(axis), by),
        };
        draw(&part.model, place);
    }
}

/// The places of a door and a chest that a light or a scene aims at, in the fixture's own
/// frame: the `points` of their models (assets/fixtures/models.toml), hung and shut.
pub enum Point {}

impl Point {
    /// The lock on the face of the +Y leaf the party stands before.
    pub const DOOR_KEYHOLE: Vec3 = Vec3::new(0.3, 9.0, 42.0);
    pub const CHEST_KEYHOLE: Vec3 = Vec3::new(12.6, 0.0, 12.1);
    pub const CHEST_INSIDE: Vec3 = Vec3::new(0.0, 0.0, 1.6);

    pub fn named(is: FixtureIs, name: &str) -> Option<Vec3> {
        match (is, name) {
            (FixtureIs::Door, "keyhole") => Some(Point::DOOR_KEYHOLE),
            (FixtureIs::Chest, "keyhole") => Some(Point::CHEST_KEYHOLE),
            (FixtureIs::Chest, "inside") => Some(Point::CHEST_INSIDE),
            _ => None,
        }
    }
}

const GOLD: [f32; 3] = [1.0, 0.72, 0.26];
const BLOOD: [f32; 3] = [0.86, 0.16, 0.12];

/// The colour of a fixture's light: its key's, brass or blood.
pub fn ink(pack: &ContentPack, all: &Fixtures, fixture: usize) -> [f32; 3] {
    let kind = |i: usize| pack.fixtures.get(all.placed().get(i)?.kind);
    let his = match all.is(fixture) {
        // (His chest is his by its boards, whatever its key is for.)
        Some(FixtureIs::Chest) => kind(fixture).is_some_and(|k| k.body.contains("warden")),
        _ => kind(fixture).is_some_and(|k| k.key_model == "key_skull"),
    };
    if his { BLOOD } else { GOLD }
}

/// Whether the raid holds a key to a shut door.
pub fn to_unlock(all: &Fixtures, fixture: usize, tick: u32) -> bool {
    all.state(fixture) == Some(door::SHUT)
        && all.opened_by(fixture).is_some()
        && all.key_held(fixture, tick)
}

/// How high the light over a chest stands, and its two sheets: how wide, how much of the
/// height, how bright at the foot.
const BECKON: f32 = 96.0;
const SHEETS: [(f32, f32, f32); 2] = [(2.6, 1.0, 0.42), (5.0, 0.7, 0.24)];

/// A chest that may be opened: a light stands over its lid, breathing over two seconds, and
/// three slow glints rise in it (STORYBOARDS 6.1).
pub fn beckon(fx: &mut FxMesh, at: &Placed, ink: [f32; 3], (time, eye): (f32, Vec3)) {
    let foot = at.to_map(Vec3::Z * 26.0);
    // To an eye right before it the light is a veil, not a pillar over the chest.
    let near = ((eye - foot).length() / 256.0).clamp(0.2, 1.0);
    let of = |a: f32| [ink[0], ink[1], ink[2], a * near];
    let breath = 0.75 + 0.25 * (time * std::f32::consts::PI).sin();
    for (r, high, a) in SHEETS {
        fx.wall(foot, r, BECKON * high, of(a * breath), of(0.0));
    }
    fx.glint(foot + Vec3::Z * 3.0, 15.0, eye, of(0.5 * breath));
    for k in 0..3 {
        let up = (time / 3.6 + k as f32 / 3.0).fract();
        let a = (up * 6.0).min(1.0) * (1.0 - up);
        fx.glint(foot + Vec3::Z * (BECKON * 0.9 * up), 4.0, eye, of(a));
    }
}

/// The lock of a door whose key the raid holds answers it: a light on its plate once a
/// second, round and soft at its rim; to an eye right before it a shine the keyhole is seen
/// through (First Person stands a foot off it).
pub fn answer(fx: &mut FxMesh, at: &Placed, ink: [f32; 3], (time, eye): (f32, Vec3)) {
    let out = at.turned(Vec3::NEG_X);
    let lock = at.to_map(Point::DOOR_KEYHOLE) + out;
    let near = ((eye - lock).length() / 192.0).clamp(0.2, 1.0);
    let beat = 0.5 + 0.5 * (time * std::f32::consts::TAU).cos();
    let of = |a: f32| [ink[0], ink[1], ink[2], a * near * (0.4 + 0.6 * beat)];
    fx.disc(lock, out, 5.0 + 6.0 * near, of(0.5));
    fx.disc(lock + out * 0.2, out, 2.0 + 3.0 * near, of(0.9));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The points said here are the models' own (ART-3's table), hung as the kinds hang them.
    #[test]
    fn a_fixture_s_points_are_its_models() {
        let table = include_str!("../../../assets/fixtures/models.toml");
        for (key, point) in [
            ("[chest_plain]", "keyhole = { at = [12.6, 0, 12.1]"),
            ("[chest_plain]", "inside = { at = [0, 0, 1.6]"),
            ("[door_dungeon_leaf]", "keyhole = { at = [-3.7, 83, 42]"),
        ] {
            let row = &table[table.find(key).expect(key)..];
            let row = row.split("\n\n").next().unwrap();
            assert!(row.contains(point), "{key}: {row}");
        }
        // The +Y leaf is the model turned half round at y 92, 4 inside the sill; the party
        // sees its other face.
        let leaf = hang(
            Affine3A::IDENTITY,
            Vec3::new(4.0, 92.0, 0.0),
            180.0,
            Vec3::Z,
            0.0,
        );
        near(
            leaf.transform_point3(Vec3::new(3.7, 83.0, 42.0)),
            Point::DOOR_KEYHOLE,
        );
    }

    #[test]
    fn a_fixture_is_drawn_in_its_own_frame() {
        let part = |model: &str, moves| gm_core::fixture::FixturePart {
            model: model.into(),
            at: [0.0, 10.0, 0.0],
            yaw: 0.0,
            moves,
        };
        let kind = FixtureKind {
            body: "box".into(),
            parts: vec![
                part("lid", PartMove::Hinge(Axis::Y)),
                part("bar", PartMove::Slide(Axis::Z)),
            ],
            ..Default::default()
        };
        let at = Placed {
            origin: Vec3::new(100.0, 0.0, 0.0),
            yaw: 90.0,
            scale: 2.0,
            ..Default::default()
        };
        assert_eq!(models(&kind).collect::<Vec<_>>(), ["box", "lid", "bar"]);
        let mut drawn = Vec::new();
        stand(
            &kind,
            &at,
            |_| 90.0,
            |model, m| drawn.push((model.to_string(), m)),
        );
        assert_eq!(drawn.len(), 3);
        near(
            drawn[0].1.transform_point3(Vec3::X),
            Vec3::new(100.0, 2.0, 0.0),
        );
        // The lid's front edge points up, and the bar is 90 up at twice the size.
        near(
            drawn[1].1.transform_point3(Vec3::X),
            Vec3::new(80.0, 0.0, 2.0),
        );
        near(
            drawn[2].1.transform_point3(Vec3::ZERO),
            Vec3::new(80.0, 0.0, 180.0),
        );
    }

    fn near(a: Vec3, b: Vec3) {
        assert!((a - b).length() < 1e-3, "{a} is not {b}");
    }

    #[test]
    fn a_lid_goes_up_and_back_and_a_pair_of_leaves_goes_the_way_on() {
        let stand = Affine3A::IDENTITY;
        // A lid's front edge, 24 before its hinge: up at a quarter turn, back past it.
        let lid = |turn| hang(stand, Vec3::new(-11.4, 0.0, 16.0), 0.0, Vec3::Y, turn);
        let edge = Vec3::X * 24.0;
        near(lid(0.0).transform_point3(edge), Vec3::new(12.6, 0.0, 16.0));
        near(
            lid(90.0).transform_point3(edge),
            Vec3::new(-11.4, 0.0, 40.0),
        );
        assert!(lid(105.0).transform_point3(edge).x < -17.0);
        // The free edges of a pair meet in the middle, and swing to +X, the way on.
        let free = Vec3::Y * 92.0;
        let one = |turn| hang(stand, Vec3::new(4.0, -92.0, 0.0), 0.0, Vec3::Z, turn);
        let two = |turn: f32| hang(stand, Vec3::new(4.0, 92.0, 0.0), 180.0, Vec3::Z, -turn);
        near(one(0.0).transform_point3(free), Vec3::new(4.0, 0.0, 0.0));
        near(two(0.0).transform_point3(free), Vec3::new(4.0, 0.0, 0.0));
        near(
            one(90.0).transform_point3(free),
            Vec3::new(96.0, -92.0, 0.0),
        );
        near(two(90.0).transform_point3(free), Vec3::new(96.0, 92.0, 0.0));
    }
}
