//! Pieces placed on the land (docs/WORLD.md 2.2 and 4): the test room
//! (assets/maps/src/test_room.map) on rolling land 100,032 units from the origin, the land
//! level with its floor around it and holed under it; and the land as one world of ground,
//! solids and a piece.

mod common;

use std::path::Path;

use common::{HULLS, highest_under};
use glam::Vec3;
use gm_bsp::Bsp;
use gm_core::movement::{MoveInput, MoveVars, PlayerState, player_move};
use gm_core::rng::Rng;
use gm_core::trace::{CollisionWorld, Contents, Hull, Trace};
use gm_land::noise::{ONE, ValueNoise};
use gm_land::piece::Piece;
use gm_land::{Ground, LandWorld, Solid, Tile, make};

fn room() -> Bsp {
    let map = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/maps/built/test_room.bsp"
    );
    Bsp::load(Path::new(map)).expect("the committed test room")
}

/// Where the room stands: its own origin in the land's frame (a multiple of the land's 64-unit
/// cells in x and y, so its bounds' edges are cell lines; across the edge between two rows of
/// tiles at y = 0).
const OFFSET: [i32; 3] = [100_032, -64, 2000];
/// The room's inner bounds: 64 units inside its walls and 48 under its ceiling, from the
/// bottom of its floor.
const MINS: [i32; 3] = [-192, -128, -16];
const MAXS: [i32; 3] = [192, 128, 144];

fn offset() -> Vec3 {
    Vec3::new(OFFSET[0] as f32, OFFSET[1] as f32, OFFSET[2] as f32)
}

/// Rolling land of 64-unit cells about the room's place: hills of 300 units either side of
/// the room's floor, level with the floor over a pad 256 units beyond the room's bounds, with
/// banks of 1 in 2 down and 1 in 1.5 up from the pad's edge, and holed under the bounds.
/// `sill` raises the room's floor over the pad by that much.
fn land(sill: i32) -> Ground {
    let noise = ValueNoise::new(0x5eed);
    let floor = i64::from(OFFSET[2] - sill) * 4;
    let pad = |x: i64, y: i64| {
        let (cx, cy) = (i64::from(OFFSET[0]), i64::from(OFFSET[1]));
        let dx = ((x - cx).abs() - i64::from(MAXS[0]) - 256).max(0);
        let dy = ((y - cy) - i64::from(MAXS[1]) - 256)
            .max(i64::from(MINS[1]) - 256 - (y - cy))
            .max(0);
        dx.max(dy)
    };
    let height = move |x: i64, y: i64| {
        let hill = floor + noise.fractal(x, y, 4096, 4) * 4 * 300 / ONE;
        let e = pad(x, y) * 4;
        hill.clamp(floor - e / 2, floor + e * 2 / 3) as i32
    };
    let mut tiles: Vec<Tile> = [[11, -1], [12, -1], [13, -1], [11, 0], [12, 0], [13, 0]]
        .map(|at| Tile::from_fn(at, 8192, 64, height).unwrap())
        .to_vec();
    for t in &mut tiles {
        let [cx, cy] = t.corner();
        for j in 0..t.cells() {
            for i in 0..t.cells() {
                let (x, y) = (cx + i64::from(i) * 64, cy + i64::from(j) * 64);
                let lo = [OFFSET[0] + MINS[0], OFFSET[1] + MINS[1]].map(i64::from);
                let hi = [OFFSET[0] + MAXS[0], OFFSET[1] + MAXS[1]].map(i64::from);
                if x >= lo[0] && x + 64 <= hi[0] && y >= lo[1] && y + 64 <= hi[1] {
                    t.set_hole(i, j, true);
                }
            }
        }
    }
    Ground::new(tiles).unwrap()
}

fn piece() -> Piece {
    Piece::new("test_room", room(), OFFSET, MINS, MAXS).unwrap()
}

fn world(sill: i32, solids: Vec<Solid>) -> LandWorld {
    LandWorld::with(land(sill), solids, vec![piece()]).unwrap()
}

/// Rounded to 1/128: a point that is the same point near the room's origin and 100,032
/// units out, where an f32 is a multiple of 1/128.
fn grid(v: Vec3) -> Vec3 {
    (v * 128.0).round() / 128.0
}

#[test]
fn sweeps_within_the_piece_are_the_room_s_own() {
    // Inside its bounds, where a box reaches nothing but the room (the land is holed under
    // it), the land answers each sweep as the room alone does: the same start in solid, the
    // same fraction, plane and end, moved by the offset, to the bit.
    let (bsp, w) = (room(), world(0, Vec::new()));
    let o = offset();
    let mut rng = Rng::new(60);
    let mut counts = std::collections::BTreeMap::new();
    for hull in HULLS {
        let (lo, hi) = (hull.mins(), hull.maxs());
        let inside = |rng: &mut Rng| {
            grid(Vec3::new(
                rng.range_f32(MINS[0] as f32 - lo.x + 1.0, MAXS[0] as f32 - hi.x - 1.0),
                rng.range_f32(MINS[1] as f32 - lo.y + 1.0, MAXS[1] as f32 - hi.y - 1.0),
                rng.range_f32(MINS[2] as f32 + 1.0, MAXS[2] as f32 - 1.0),
            ))
        };
        for _ in 0..12_000 {
            let start = inside(&mut rng);
            let end = if rng.below(4) == 0 {
                start
            } else {
                inside(&mut rng)
            };
            let (r, l) = (
                bsp.trace(hull, start, end),
                w.trace(hull, start + o, end + o),
            );
            assert_eq!(
                r.start_solid, l.start_solid,
                "{hull:?} {start} {end}\n{r:?}\n{l:?}"
            );
            if r.start_solid {
                *counts.entry("started in the room's solid").or_insert(0) += 1;
                assert_eq!((l.fraction, l.end), (1.0, end + o));
                continue;
            }
            *counts
                .entry(if r.hit() { "stopped" } else { "met nothing" })
                .or_insert(0) += 1;
            assert_eq!(
                (r.fraction, r.end + o, r.plane_normal),
                (l.fraction, l.end, l.plane_normal),
                "{hull:?} {start} {end}\n{r:?}\n{l:?}"
            );
            assert_eq!(r.plane_dist + r.plane_normal.dot(o), l.plane_dist);
            assert_eq!(
                bsp.point_contents(hull, end),
                w.point_contents(hull, end + o),
                "{hull:?} {end}"
            );
        }
    }
    println!("{counts:?}");
    assert!(counts["stopped"] > 5000, "{counts:?}");
}

/// Walk a body from `from` (the room's coordinates, at the floor) facing `yaw` for `secs`,
/// then back; every tick checked: in nothing, on the ground, never higher or lower than the
/// two floors and `DIST_EPSILON` allow, and after the first half second at the full speed.
fn walk_through(w: &LandWorld, from: [f32; 2], yaw: f32, secs: f32, dt: f32, sill: f32) {
    let o = offset();
    let mut st = PlayerState::new(Vec3::new(from[0], from[1], 40.0) + o);
    for _ in 0..(0.5 / dt) as usize {
        player_move(w, &MoveVars::QUAKE, &mut st, &MoveInput::default(), dt);
    }
    for (leg, facing) in [(0, yaw), (1, yaw + 180.0)] {
        let input = MoveInput {
            yaw: facing,
            forward: 1.0,
            ..Default::default()
        };
        for k in 0..(secs / dt) as usize {
            player_move(w, &MoveVars::QUAKE, &mut st, &input, dt);
            assert_eq!(
                w.point_contents(Hull::Player, st.origin),
                Contents::Empty,
                "{st:?}"
            );
            let z = st.origin.z - o.z - 24.0;
            assert!(
                (-sill - 0.04..=0.04).contains(&z),
                "{yaw} {leg} {k}: {z} over the room's floor: {st:?}"
            );
            if sill == 0.0 {
                assert!(st.on_ground, "{yaw} {leg} {k}: off the ground: {st:?}");
            }
            if k as f32 * dt > 0.5 && sill == 0.0 {
                assert!(st.ground_speed() > 319.0, "{yaw} {leg} {k}: slowed: {st:?}");
            }
        }
    }
}

#[test]
fn a_body_walks_from_the_land_through_the_hole_s_edge_onto_the_floor_and_back() {
    // gm-core's movement, at 64 and 20 ticks a second: across the room's bounds and back,
    // along y and along x, straight and at a slant, from the land (level with the floor)
    // onto the room's floor and out again: no stop, no fall, no step.
    let w = world(0, Vec::new());
    for dt in [1.0 / 64.0, 1.0 / 20.0] {
        // Each walk on the pad around the room (256 units beyond its bounds, level with its
        // floor), across the room and back.
        for (from, yaw, secs) in [
            ([-430.0f32, 8.0f32], 0.0f32, 2.6f32),
            ([430.0, 8.0], 180.0, 2.6),
            ([-160.0, -370.0], 90.0, 2.25),
            ([-160.0, 370.0], 270.0, 2.25),
        ] {
            walk_through(&w, from, yaw, secs, dt, 0.0);
        }
        // At a slant across the bounds' south-west corner, where both edges of the hole
        // are, and back before the room's low wall.
        walk_through(&w, [-400.0, -340.0], 45.0, 1.2, dt, 0.0);
    }
    // And over a sill: the room's floor 8 units over the land around it. Stepped up on the
    // way in, down on the way out, never more than the 8.
    let w = world(8, Vec::new());
    for dt in [1.0 / 64.0, 1.0 / 20.0] {
        walk_through(&w, [-430.0, 8.0], 0.0, 2.6, dt, 8.0);
    }
}

#[test]
fn outside_its_inner_bounds_the_piece_is_not_there() {
    let w = world(0, Vec::new());
    let o = offset();
    // Where the room's walls stand (x 256 to 272) and outside them, over the land: open.
    for hull in HULLS {
        for (x, y) in [
            (264.0, 0.0),
            (300.0, 0.0),
            (0.0, 200.0),
            (0.0, 300.0),
            (-264.0, -100.0),
        ] {
            let p = Vec3::new(x, y, 100.0) + o;
            assert_eq!(
                w.point_contents(hull, p),
                Contents::Empty,
                "{hull:?} {x} {y}"
            );
        }
        // A sweep through where its east wall stands meets no wall.
        let t = w.trace(
            hull,
            Vec3::new(150.0, 0.0, 100.0) + o,
            Vec3::new(400.0, 0.0, 100.0) + o,
        );
        assert!(!t.hit(), "{hull:?} {t:?}");
        // Its void under the floor, outside the bounds, is the land's ground, no more.
        let p = Vec3::new(300.0, 0.0, -30.0) + o;
        assert_eq!(
            w.point_contents(hull, p),
            if highest_under(
                w.ground(),
                f64::from(p.x + hull.mins().x),
                f64::from(p.y + hull.mins().y),
                f64::from(p.x + hull.maxs().x),
                f64::from(p.y + hull.maxs().y),
            )
            .unwrap()
                > f64::from(p.z + hull.mins().z)
            {
                Contents::Solid
            } else {
                Contents::Empty
            }
        );
    }
    // A body walking east on the room's platform (64 over its floor) to the bounds' edge
    // (x 192) walks off it there, onto the land, where the platform is not.
    let mut st = PlayerState::new(Vec3::new(120.0, -100.0, 64.0 + 40.0) + o);
    let input = MoveInput {
        forward: 1.0,
        ..Default::default()
    };
    let dt = 1.0 / 64.0;
    for _ in 0..(0.5 / dt) as usize {
        player_move(&w, &MoveVars::QUAKE, &mut st, &MoveInput::default(), dt);
    }
    assert!(
        (st.origin.z - o.z - 88.0).abs() < 0.1,
        "on the platform: {st:?}"
    );
    for _ in 0..(1.0 / dt) as usize {
        player_move(&w, &MoveVars::QUAKE, &mut st, &input, dt);
    }
    assert!(st.origin.x - o.x > 192.0 + 16.0, "{st:?}");
    assert!(
        (st.origin.z - o.z - 24.0).abs() < 0.1,
        "down on the land: {st:?}"
    );
}

#[test]
fn outside_its_bounds_a_piece_is_not_there_for_a_sweep_that_starts_on_their_face() {
    // The room at the origin with its bounds 64 units inside its walls (they stand at
    // x = +-256 and y = +-192), level land far below, so nothing but the piece can answer.
    // Review RW1, F1: a sweep that is within the bounds for no length is not the piece's.
    let piece = Piece::new("test_room", room(), [0, 0, 0], MINS, MAXS).unwrap();
    let ground = Ground::new(
        [[0, 0], [-1, 0], [0, -1], [-1, -1]]
            .map(|at| Tile::flat(at, 8192, 128, -40_000).unwrap())
            .to_vec(),
    )
    .unwrap();
    let w = LandWorld::with(ground, Vec::new(), vec![piece]).unwrap();
    let mut wrong = Vec::new();
    for hull in HULLS {
        // From inside, on and outside the bounds' east face, eastward through where the
        // room's wall and its sealing stand: outside the bounds the piece is not there.
        for x in [191.5f32, 192.0, 192.5] {
            let start = Vec3::new(x, 0.0, 60.0);
            let t = w.trace(hull, start, Vec3::new(700.0, 0.0, 60.0));
            if t.hit() || t.start_solid {
                wrong.push((hull, start, t.fraction, t.end, t.plane_normal));
            }
        }
        // Through one point of the bounds' north-east edge, at a slant, on to where the
        // north wall stands: within the bounds at that point alone.
        let start = Vec3::new(292.0, 28.0, 60.0);
        let t = w.trace(hull, start, Vec3::new(92.0, 228.0, 60.0));
        if t.hit() || t.start_solid {
            wrong.push((hull, start, t.fraction, t.end, t.plane_normal));
        }
    }
    assert!(
        wrong.is_empty(),
        "stopped outside the piece's bounds by what is not there: {wrong:?}"
    );
}

/// The three parts of the land world on their own: the ground; a solid on the same ground
/// far from here (so only the solid answers near the room); the piece likewise.
fn parts(sill: i32, solid: &Solid) -> (LandWorld, Ground, LandWorld, LandWorld) {
    let far = Ground::new(vec![Tile::flat([-40, -40], 8192, 64, 0).unwrap()]).unwrap();
    (
        world(sill, vec![solid.clone()]),
        land(sill),
        LandWorld::new(far.clone(), vec![solid.clone()]).unwrap(),
        LandWorld::with(far, Vec::new(), vec![piece()]).unwrap(),
    )
}

#[test]
fn a_sweep_meeting_the_ground_a_solid_and_the_piece_stops_at_the_nearest() {
    // A house at a yaw on the pad north-west of the room, against its bounds. Every sweep the
    // world makes is the one of its three parts that stops soonest, ties to the ground, then
    // the solid, then the piece: to the bit, but where the world backed up an end that was in
    // another part after all.
    let o = offset();
    let house = make::house(
        [f64::from(o.x) - 260.0, f64::from(o.y) + 330.0],
        [120.0, 90.0],
        33.0,
        f64::from(o.z) - 32.0,
        f64::from(o.z) + 150.0,
        true,
        90.0,
    )
    .unwrap();
    let (w, ground, solid, room) = parts(0, &house);
    let mut rng = Rng::new(61);
    let (mut by, mut backed) = ([0u32; 4], 0u32);
    for hull in HULLS {
        for _ in 0..8000 {
            let p = |rng: &mut Rng| {
                o + Vec3::new(
                    rng.range_f32(-700.0, 500.0),
                    rng.range_f32(-500.0, 700.0),
                    rng.range_f32(-40.0, 260.0),
                )
            };
            let (start, end) = (p(&mut rng), p(&mut rng));
            let t = w.trace(hull, start, end);
            let each: [Trace; 3] = [
                ground.trace(hull, start, end),
                solid.trace(hull, start, end),
                room.trace(hull, start, end),
            ];
            if each.iter().any(|e| e.start_solid) {
                assert!(t.start_solid, "{hull:?} {start} {end}: {t:?} {each:?}");
                by[3] += 1;
                continue;
            }
            assert!(!t.start_solid, "{hull:?} {start} {end}: {t:?} {each:?}");
            let first = (0..3)
                .min_by(|&a, &b| each[a].fraction.total_cmp(&each[b].fraction))
                .unwrap();
            if !each[first].hit() {
                assert_eq!(t, Trace::clear(start, end));
                continue;
            }
            let want = each[first];
            if (t.fraction, t.end) == (want.fraction, want.end) {
                assert_eq!(
                    (t.plane_normal, t.plane_dist),
                    (want.plane_normal, want.plane_dist)
                );
                by[first] += 1;
            } else {
                // Backed up: the nearest part's end was in another part after all.
                assert!(
                    t.fraction < want.fraction,
                    "{hull:?} {start} {end}: {t:?} {each:?}"
                );
                assert_eq!(w.point_contents(hull, t.end), Contents::Empty);
                backed += 1;
            }
        }
    }
    println!(
        "stopped first by the ground {}, the solid {}, the piece {}; started in one {}; backed \
         up {backed}",
        by[0], by[1], by[2], by[3]
    );
    assert!(by[0] > 500 && by[1] > 300 && by[2] > 500, "{by:?}");
}

#[test]
fn point_contents_is_the_ground_s_a_solid_s_or_the_piece_s_everywhere_a_body_can_be() {
    let o = offset();
    let house = make::block(
        [f64::from(o.x) + 300.0, f64::from(o.y) - 320.0],
        [100.0, 60.0],
        -20.0,
        f64::from(o.z) - 32.0,
        f64::from(o.z) + 200.0,
    )
    .unwrap();
    let (w, ground, solid, room) = parts(0, &house);
    let mut rng = Rng::new(62);
    let mut solid_points = 0;
    for hull in HULLS {
        for _ in 0..20_000 {
            let p = o + Vec3::new(
                rng.range_f32(-600.0, 600.0),
                rng.range_f32(-600.0, 600.0),
                rng.range_f32(-60.0, 260.0),
            );
            let any = [&ground as &dyn CollisionWorld, &solid, &room]
                .iter()
                .any(|part| part.point_contents(hull, p) == Contents::Solid);
            let c = w.point_contents(hull, p);
            assert_eq!(c == Contents::Solid, any, "{hull:?} {p}");
            solid_points += u32::from(any);
        }
    }
    assert!(solid_points > 10_000, "{solid_points}");
}

/// The land as a world that does not ask for the slide's step off, as before it could: every
/// sweep and contents forwarded, the answer left false.
struct Plain<'a>(&'a LandWorld);

impl CollisionWorld for Plain<'_> {
    fn trace(&self, hull: Hull, start: Vec3, end: Vec3) -> Trace {
        self.0.trace(hull, start, end)
    }

    fn point_contents(&self, hull: Hull, point: Vec3) -> Contents {
        self.0.point_contents(hull, point)
    }
}

/// Every tick of a walk of `walk_through`'s, through `w`.
fn ticks_of<W: CollisionWorld>(
    w: &W,
    from: [f32; 2],
    yaw: f32,
    secs: f32,
    dt: f32,
) -> Vec<PlayerState> {
    let mut st = PlayerState::new(Vec3::new(from[0], from[1], 40.0) + offset());
    let mut out = Vec::new();
    for _ in 0..(0.5 / dt) as usize {
        player_move(w, &MoveVars::QUAKE, &mut st, &MoveInput::default(), dt);
        out.push(st);
    }
    for facing in [yaw, yaw + 180.0] {
        let input = MoveInput {
            yaw: facing,
            forward: 1.0,
            ..Default::default()
        };
        for _ in 0..(secs / dt) as usize {
            player_move(w, &MoveVars::QUAKE, &mut st, &input, dt);
            out.push(st);
        }
    }
    out
}

#[test]
fn the_walks_onto_the_room_s_floor_and_back_are_as_before_the_step_off() {
    // The walks of `a_body_walks_from_the_land_through_the_hole_s_edge_onto_the_floor_and_back`
    // through the land, which asks for the slide's step off, and through it as a world that
    // does not: the same every tick, to the bit.
    let plain_walks = [
        ([-430.0f32, 8.0f32], 0.0f32, 2.6f32),
        ([430.0, 8.0], 180.0, 2.6),
        ([-160.0, -370.0], 90.0, 2.25),
        ([-160.0, 370.0], 270.0, 2.25),
        ([-400.0, -340.0], 45.0, 1.2),
    ];
    let sill_walks = [([-430.0f32, 8.0f32], 0.0f32, 2.6f32)];
    let mut same = 0;
    for (sill, list) in [(0, &plain_walks[..]), (8, &sill_walks[..])] {
        let w = world(sill, Vec::new());
        for dt in [1.0 / 64.0, 1.0 / 20.0] {
            for &(from, yaw, secs) in list {
                let (a, b) = (
                    ticks_of(&w, from, yaw, secs, dt),
                    ticks_of(&Plain(&w), from, yaw, secs, dt),
                );
                let apart = a
                    .iter()
                    .zip(&b)
                    .map(|(p, q)| (p.origin - q.origin).length())
                    .fold(0.0f32, f32::max);
                println!(
                    "sill {sill}, {dt}, from {from:?} at {yaw}: {} ticks, apart at most {apart}",
                    a.len()
                );
                assert_eq!(a, b, "sill {sill}, {dt}, from {from:?} at {yaw}");
                same += 1;
            }
        }
    }
    assert_eq!(same, 12);
}
