//! A room that is shut to one body (docs/START.md 5, "In order") on land: the box of its
//! area is a wall to that body alone, whatever world it stands in. The room's box is all it
//! needs, so it holds on the land's collider as on a map's: here on level ground, on hills
//! and far from the origin, with the slide's step off a face that land asks for.

mod common;

use common::{Hills, rolling};
use glam::Vec3;
use gm_core::collide::{Aabb, Composite, EntityWorld, WARD_SKIN};
use gm_core::movement::{MoveInput, MoveVars, PlayerState, player_move};
use gm_core::trace::{CollisionWorld, Hull};
use gm_land::{Ground, LandWorld, Tile};

const RATES: [f32; 2] = [1.0 / 64.0, 1.0 / 20.0];

/// Level ground about `(x, 0)`.
fn level(x: f32) -> LandWorld {
    let column = (x / 8192.0).floor() as i32;
    let tiles = (column - 1..=column + 1)
        .flat_map(|x| (-1..=0).map(move |y| Tile::flat([x, y], 8192, 128, 0).unwrap()))
        .collect();
    LandWorld::new(Ground::new(tiles).unwrap(), Vec::new()).unwrap()
}

/// Hills as steep as a floor allows (`walk.rs`).
fn hills() -> LandWorld {
    let tiles: Vec<[i32; 2]> = (-1..=1)
        .flat_map(|y| (-1..=1).map(move |x| [x, y]))
        .collect();
    let hills = Hills {
        seed: 21,
        period: 8192,
        octaves: 4,
        relief: 2000,
        middle: 3000,
    };
    LandWorld::new(rolling(&tiles, 8192, 128, hills), Vec::new()).unwrap()
}

/// The room: its near face at `x`, wide enough that nobody walks round it here, from under
/// the ground to over it.
fn room(x: f32, y: f32) -> Aabb {
    Aabb::new(
        Vec3::new(x, y - 4096.0, -8192.0),
        Vec3::new(x + 1024.0, y + 4096.0, 8192.0),
    )
}

/// The front of a body's box, how far it is past the room's near face.
fn past(st: &PlayerState, ward: &Aabb) -> f32 {
    Aabb::around(st.origin, Hull::Player).maxs.x - ward.mins.x
}

/// A body walks at the room for `secs` at `yaw`, jumping or not, as the zone's world has it
/// and as the client's: the same to the bit. Returns where it ends, and the furthest it was in.
fn walk_at(
    w: &LandWorld,
    ward: &Aabb,
    from: Vec3,
    input: MoveInput,
    dt: f32,
) -> (PlayerState, f32) {
    let wards = [*ward];
    let client = Composite {
        world: w,
        solids: &[],
        own: None,
        wards: &wards,
    };
    let zone = EntityWorld {
        world: w,
        solids: &[],
        ignore: 1,
        passes: &[],
        own: None,
        grid: None,
        wards: &wards,
    };
    assert!(client.slide_steps_off() && zone.slide_steps_off());
    let (mut a, mut b) = (PlayerState::new(from), PlayerState::new(from));
    let mut deepest = f32::MIN;
    for _ in 0..(6.0 / dt) as usize {
        player_move(&client, &MoveVars::QUAKE, &mut a, &input, dt);
        player_move(&zone, &MoveVars::QUAKE, &mut b, &input, dt);
        assert_eq!((a.origin, a.velocity), (b.origin, b.velocity));
        deepest = deepest.max(past(&a, ward));
    }
    (a, deepest)
}

#[test]
fn a_room_shut_to_a_body_holds_it_on_land_too() {
    // (The far one: nine zones' worth from the origin, where a float's step is 1/64.)
    for (name, w, at) in [
        ("level", level(4096.0), Vec3::new(4096.0, 0.0, 200.0)),
        ("hills", hills(), Vec3::new(2048.0, 2048.0, 5200.0)),
        ("far", level(147_456.0), Vec3::new(147_456.0, 0.0, 200.0)),
    ] {
        for dt in RATES {
            // Standing on the ground first, 200 units before the room's face.
            let mut st = PlayerState::new(at);
            for _ in 0..(4.0 / dt) as usize {
                player_move(&w, &MoveVars::QUAKE, &mut st, &MoveInput::default(), dt);
            }
            assert!(st.on_ground, "{name}: {st:?}");
            let ward = room(st.origin.x + 216.0, st.origin.y);
            for yaw in [0.0f32, 20.0, -45.0, 80.0] {
                for jump in [false, true] {
                    let input = MoveInput {
                        yaw,
                        forward: 1.0,
                        jump,
                        ..Default::default()
                    };
                    let (end, deepest) = walk_at(&w, &ward, st.origin, input, dt);
                    let what = format!("{name}, {dt}, yaw {yaw}, jump {jump}: {end:?}");
                    // Never in by more than a rounding, and never held by the wall: at a
                    // slant it goes on along the face.
                    assert!(deepest <= WARD_SKIN / 8.0, "{deepest} in, {what}");
                    if yaw == 0.0 {
                        assert!(past(&end, &ward) > -1.0, "not at the face, {what}");
                    } else {
                        let along = (end.origin.y - st.origin.y) * yaw.signum();
                        assert!(along > 200.0, "held, {what}");
                    }
                }
            }
            // And away from the face again.
            let ahead = MoveInput {
                forward: 1.0,
                ..Default::default()
            };
            let (held, _) = walk_at(&w, &ward, st.origin, ahead, dt);
            let back = MoveInput {
                forward: -1.0,
                ..Default::default()
            };
            let (away, _) = walk_at(&w, &ward, held.origin, back, dt);
            assert!(past(&away, &ward) < -400.0, "{name}: {away:?}");
        }
    }
}
