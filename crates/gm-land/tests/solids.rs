//! Solids standing on the land (docs/WORLD.md 2.2 and 4): boxes at any yaw, gables, spires
//! and walls, swept by the collider's plane lists and judged by the oracle, which knows no
//! planes (it clips each solid's top, as triangles from its corners, to the box's footprint).

mod common;

use common::{HULLS, Hills, Shape, highest_under, rolling, shape, world_depth};
use glam::Vec3;
use gm_core::collide::DIST_EPSILON;
use gm_core::rng::Rng;
use gm_core::trace::{CollisionWorld, Contents, Hull, Trace};
use gm_land::{Ground, LandWorld, Solid, Tile, make};

/// How near counts as touching, and how deep as in, for the oracle (units).
const TOUCH: f64 = 2e-3;

/// Level ground `z` units high over 32,768 units a side about the origin.
fn flat(z: i32) -> Ground {
    let tiles = [[-1, -1], [0, -1], [-1, 0], [0, 0]]
        .map(|at| Tile::flat(at, 16_384, 128, z * 4).unwrap())
        .to_vec();
    Ground::new(tiles).unwrap()
}

fn world(ground: Ground, solids: Vec<Solid>) -> (LandWorld, Vec<Shape>) {
    let w = LandWorld::new(ground, solids).unwrap();
    let shapes = w.solids().iter().map(shape).collect();
    (w, shapes)
}

/// The box overlaps the ground or a solid by more than `TOUCH` on every side.
fn sunk(w: &LandWorld, s: &[Shape], hull: Hull, p: Vec3) -> bool {
    world_depth(w.ground(), s, hull, p, TOUCH) > 0.0
}

/// The box, grown by `TOUCH` on every side, meets the ground or a solid.
fn touching(w: &LandWorld, s: &[Shape], hull: Hull, p: Vec3) -> bool {
    world_depth(w.ground(), s, hull, p, -TOUCH) > 0.0
}

#[derive(Debug)]
struct Judged {
    sweeps: u32,
    hits: u32,
    backed: u32,
    /// The deepest an end got into anything, by the oracle with the box shrunk by `TOUCH`
    /// (negative: the clearance of the nearest).
    deepest: f64,
}

impl Default for Judged {
    fn default() -> Judged {
        Judged {
            sweeps: 0,
            hits: 0,
            backed: 0,
            deepest: f64::NEG_INFINITY,
        }
    }
}

/// One sweep, by the oracle: it starts open (else it is not judged); its end is open and the
/// box there is in nothing; a hit's end is `DIST_EPSILON` in front of its unit plane, along
/// the sweep (or backed up farther); on the way to where it crosses that plane the box is in
/// nothing, and there it touches something: it did not stop on nothing.
fn judge(w: &LandWorld, s: &[Shape], hull: Hull, start: Vec3, to: Vec3, out: &mut Judged) {
    if world_depth(w.ground(), s, hull, start, -TOUCH) > 0.0 {
        return;
    }
    let t = w.trace(hull, start, to);
    out.sweeps += 1;
    assert!(!t.start_solid, "{hull:?} {start} {to}: {t:?}");
    assert!((0.0..=1.0).contains(&t.fraction), "{t:?}");
    assert_eq!(
        w.point_contents(hull, t.end),
        Contents::Empty,
        "{hull:?} {start} {to}: {t:?}"
    );
    out.deepest = out
        .deepest
        .max(world_depth(w.ground(), s, hull, t.end, TOUCH));
    assert!(!sunk(w, s, hull, t.end), "{hull:?} {start} {to}: {t:?}");
    let contact = if t.hit() {
        out.hits += 1;
        assert!((t.plane_normal.length() - 1.0).abs() < 1e-5, "{t:?}");
        let on_line = start + (to - start) * t.fraction;
        assert!((t.end - on_line).length() < 2e-3, "{t:?} {on_line}");
        let over = t.plane_normal.dot(t.end) - t.plane_dist;
        let (d1, d2) = (
            t.plane_normal.dot(start) - t.plane_dist,
            t.plane_normal.dot(to) - t.plane_dist,
        );
        if (over - DIST_EPSILON).abs() < 2e-3 {
            // Where the sweep crosses the plane it was stopped by: at a slant the end is
            // pulled back farther along the sweep than DIST_EPSILON, as the hull tracer does.
            Some((d1 / (d1 - d2)).clamp(0.0, 1.0))
        } else {
            assert!(over > DIST_EPSILON, "{hull:?} {start} {to} {t:?}: {over}");
            out.backed += 1;
            None
        }
    } else {
        assert_eq!((t.end, t.plane_normal), (to, Vec3::ZERO));
        Some(1.0)
    };
    let Some(contact) = contact else { return };
    for k in 0..32 {
        let p = start + (to - start) * (contact * k as f32 / 32.0);
        assert!(
            !sunk(w, s, hull, p),
            "{hull:?} {start} {to}: in at {p}: {t:?}"
        );
    }
    if t.hit() {
        let p = start + (to - start) * contact;
        assert!(
            touching(w, s, hull, p),
            "{hull:?} {start} {to}: stopped clear at {p}: {t:?}"
        );
    }
}

/// Sweeps about a solid of the world: from open places around its bounds, `reach` units a
/// side, half of them aimed into the solid.
fn sweeps_about(
    w: &LandWorld,
    s: &[Shape],
    solid: &Solid,
    rng: &mut Rng,
    count: usize,
    out: &mut Judged,
) {
    let (lo, hi) = solid.bounds_quarters();
    let (lo, hi) = (lo.map(|v| v as f32 / 4.0), hi.map(|v| v as f32 / 4.0));
    let around = |rng: &mut Rng, margin: f32| {
        Vec3::new(
            rng.range_f32(lo[0] - margin, hi[0] + margin),
            rng.range_f32(lo[1] - margin, hi[1] + margin),
            rng.range_f32(lo[2].max(1.0), hi[2] + margin),
        )
    };
    for hull in HULLS {
        for n in 0..count {
            let start = around(rng, 300.0);
            let to = if n % 2 == 0 {
                around(rng, 0.0)
            } else {
                start
                    + Vec3::new(
                        rng.range_f32(-400.0, 400.0),
                        rng.range_f32(-400.0, 400.0),
                        rng.range_f32(-400.0, 200.0),
                    )
            };
            let to = if n % 7 == 0 {
                Vec3::new(to.x, to.y, start.z)
            } else {
                to
            };
            judge(w, s, hull, start, to, out);
        }
    }
}

#[test]
fn a_box_at_any_yaw_stops_a_sweep_where_it_first_touches_it() {
    let mut rng = Rng::new(31);
    let mut all = Judged::default();
    for yaw in [
        0.0, 1.0, 44.0, 45.0, 46.0, 89.0, 90.0, 91.0, 30.0, 135.0, 200.5, 271.0, -1.0, 359.0,
    ] {
        let solid = make::block([100.3, -40.7], [320.0, 80.0], yaw, -32.0, 256.0).unwrap();
        let (w, s) = world(flat(0), vec![solid.clone()]);
        let mut out = Judged::default();
        sweeps_about(&w, &s, &solid, &mut rng, 700, &mut out);
        assert!(out.hits > 600, "{yaw}: {out:?}");
        all.sweeps += out.sweeps;
        all.hits += out.hits;
        all.backed += out.backed;
        all.deepest = all.deepest.max(out.deepest);
    }
    println!("boxes at 14 yaws: {all:?}");
}

#[test]
fn a_hit_on_a_box_stops_dist_epsilon_in_front_of_its_face() {
    // Head on, at a slant and grazing, the end lies DIST_EPSILON in front of the face, as the
    // hull tracer puts it (not DIST_EPSILON back along the sweep).
    for yaw in [0.0f64, 1.0, 45.0, 90.0, 91.0] {
        let solid = make::block([0.0, 0.0], [256.0, 64.0], yaw, -32.0, 200.0).unwrap();
        let (w, _) = world(flat(0), vec![solid]);
        let (sin, cos) = (yaw.to_radians().sin() as f32, yaw.to_radians().cos() as f32);
        let (u, v) = (Vec3::new(cos, sin, 0.0), Vec3::new(-sin, cos, 0.0));
        for hull in HULLS {
            // How far the hull's box reaches along the face's normal.
            let reach = hull.maxs().x * v.x.abs() + hull.maxs().y * v.y.abs();
            for (from, dir) in [
                (v * 300.0, -v),
                (v * 300.0 + u * 100.0, (-v * 3.0 + u).normalize()),
                (
                    v * (64.0 + reach + 0.5) + u * -200.0,
                    (u * 50.0 - v).normalize(),
                ),
            ] {
                let start = from + Vec3::Z * 60.0;
                let t = w.trace(hull, start, start + dir * 600.0);
                assert!(t.hit(), "{yaw} {hull:?} {t:?}");
                let over = t.plane_normal.dot(t.end) - t.plane_dist;
                assert!(
                    (over - DIST_EPSILON).abs() < 1e-3,
                    "{yaw} {hull:?}: {over} {t:?}"
                );
                assert!(t.plane_normal.z.abs() < 1e-6);
            }
        }
    }
}

#[test]
fn a_gable_a_wedge_and_a_spire_stop_a_sweep_where_it_first_touches_them() {
    let mut rng = Rng::new(32);
    let mut all = Judged::default();
    let solids: Vec<Solid> = vec![
        make::house([0.0, 0.0], [400.0, 180.0], 0.0, -32.0, 288.0, true, 160.0).unwrap(),
        make::house([0.0, 0.0], [400.0, 180.0], 17.0, -32.0, 288.0, false, 160.0).unwrap(),
        make::house([0.0, 0.0], [300.0, 300.0], 45.0, -32.0, 192.0, true, 192.0).unwrap(),
        make::house(
            [0.0, 0.0],
            [567.0, 416.0],
            -146.62,
            398.0 - 640.0,
            833.0 - 640.0,
            true,
            192.0,
        )
        .unwrap(),
        // A roof's wedge on its own, eaves to ridge (the Tavern's in the landmarks).
        make::house(
            [0.0, 0.0],
            [1344.0, 960.0],
            -10.0,
            984.0 - 900.0,
            984.0 - 900.0,
            true,
            192.0,
        )
        .unwrap(),
        // The Bell Tower's spire, and a turned one.
        make::spire([0.0, 0.0], [232.0, 232.0], 0.0, 100.0, 644.0).unwrap(),
        make::spire([0.0, 0.0], [232.0, 150.0], 33.0, 0.0, 300.0).unwrap(),
        // A well's eight-sided curb.
        make::prism([0.0, 0.0], 28.0, 8, 0.0, -16.0, 24.0).unwrap(),
    ];
    for solid in solids {
        let (w, s) = world(flat(0), vec![solid.clone()]);
        let mut out = Judged::default();
        sweeps_about(&w, &s, &solid, &mut rng, 700, &mut out);
        assert!(out.hits > 500, "{solid:?}: {out:?}");
        all.sweeps += out.sweeps;
        all.hits += out.hits;
        all.backed += out.backed;
        all.deepest = all.deepest.max(out.deepest);
        // Dropped onto it, a box stops where the highest of the roof under its footprint
        // meets its bottom.
        let (lo, hi) = solid.bounds_quarters();
        for hull in HULLS {
            for _ in 0..300 {
                let x = rng.range_f32(lo[0] as f32 / 4.0, hi[0] as f32 / 4.0);
                let y = rng.range_f32(lo[1] as f32 / 4.0, hi[1] as f32 / 4.0);
                let t = w.trace(hull, Vec3::new(x, y, 3000.0), Vec3::new(x, y, -100.0));
                assert!(t.hit());
                let touch = t.end.z - DIST_EPSILON / t.plane_normal.z + hull.mins().z;
                let (blo, bhi) = (
                    Vec3::new(x, y, 0.0) + hull.mins(),
                    Vec3::new(x, y, 0.0) + hull.maxs(),
                );
                let roof = s[0]
                    .tops
                    .iter()
                    .filter_map(|&tri| {
                        common::highest_on(
                            tri,
                            blo.x.into(),
                            blo.y.into(),
                            bhi.x.into(),
                            bhi.y.into(),
                        )
                    })
                    .reduce(f64::max)
                    .unwrap_or(0.0)
                    .max(0.0);
                assert!(
                    (f64::from(touch) - roof).abs() < 2e-3,
                    "{hull:?} {x} {y}: {touch} against {roof}: {t:?}"
                );
            }
        }
    }
    println!("gables, a wedge, spires and a curb: {all:?}");
}

#[test]
fn a_start_inside_a_solid_is_start_solid_and_ends_where_asked() {
    let solid = make::block([0.0, 0.0], [100.0, 100.0], 30.0, 0.0, 200.0).unwrap();
    let (w, _) = world(flat(-10), vec![solid]);
    let p = Vec3::new(0.0, 0.0, 100.0);
    for hull in HULLS {
        let within = w.trace(hull, p, p + Vec3::X * 20.0);
        assert_eq!(
            within,
            Trace {
                start_solid: true,
                all_solid: true,
                contents: Contents::Solid,
                ..Trace::clear(p, p + Vec3::X * 20.0)
            },
            "{hull:?}"
        );
        let out = w.trace(hull, p, p + Vec3::X * 400.0);
        assert_eq!(
            out,
            Trace {
                start_solid: true,
                ..Trace::clear(p, p + Vec3::X * 400.0)
            },
            "{hull:?}"
        );
        assert_eq!(w.point_contents(hull, p), Contents::Solid);
    }
}

#[test]
fn a_zero_length_trace_is_a_point_test() {
    let solids = vec![
        make::block([0.0, 0.0], [200.0, 60.0], 12.0, -32.0, 200.0).unwrap(),
        make::house(
            [600.0, 0.0],
            [200.0, 150.0],
            100.0,
            -32.0,
            150.0,
            true,
            120.0,
        )
        .unwrap(),
        make::spire([0.0, 600.0], [120.0, 120.0], 8.0, 0.0, 300.0).unwrap(),
    ];
    let (w, s) = world(flat(0), solids);
    let mut rng = Rng::new(33);
    let (mut solid, mut open) = (0, 0);
    for hull in HULLS {
        for _ in 0..4000 {
            let p = Vec3::new(
                rng.range_f32(-300.0, 900.0),
                rng.range_f32(-300.0, 900.0),
                rng.range_f32(-40.0, 400.0),
            );
            let t = w.trace(hull, p, p);
            let inside = w.point_contents(hull, p) == Contents::Solid;
            assert_eq!((t.fraction, t.end), (1.0, p));
            assert_eq!(
                (t.start_solid, t.all_solid),
                (inside, inside),
                "{hull:?} {p}"
            );
            let d = world_depth(w.ground(), &s, hull, p, 0.0);
            if d.abs() > 1e-3 {
                // The point's own box against the oracle (a point is judged as a box of
                // 4 thousandths a side, so only clear of a face).
                if hull != Hull::Point {
                    assert_eq!(inside, d > 0.0, "{hull:?} {p}: {d}");
                }
            }
            if inside { solid += 1 } else { open += 1 }
        }
    }
    assert!(solid > 1000 && open > 1000, "{solid} {open}");
}

/// A field of solids of every kind on rolling ground of four tiles, each sunk into the ground
/// under it: boxes and houses at every yaw, spires, prisms, and low fences that bolts pass
/// (clip). The ground and the solids are in the frame of the tiles' south-west corner, at
/// `shift` tiles from the origin.
fn field(shift: i32) -> (Ground, Vec<Solid>) {
    let by = i64::from(shift) * 8192;
    let noise = gm_land::noise::ValueNoise::new(41);
    let height = move |x: i64, y: i64| {
        let n = noise.fractal(x - by, y - by, 4096, 4);
        (n * 4 * 900 / gm_land::noise::ONE) as i32 + 4 * 1500
    };
    let tiles = [[0, 0], [1, 0], [0, 1], [1, 1]]
        .map(|[x, y]| Tile::from_fn([x + shift, y + shift], 8192, 128, height).unwrap())
        .to_vec();
    let ground = Ground::new(tiles).unwrap();
    let local = rolling(
        &[[0, 0], [1, 0], [0, 1], [1, 1]],
        8192,
        128,
        Hills {
            seed: 41,
            period: 4096,
            octaves: 4,
            relief: 900,
            middle: 1500,
        },
    );
    let mut rng = Rng::new(42);
    let mut solids = Vec::new();
    for k in 0..150 {
        let (x, y) = (
            rng.range_f32(800.0, 15_600.0) as f64,
            rng.range_f32(800.0, 15_600.0) as f64,
        );
        let z = f64::from(local.height_at(x as f32, y as f32).unwrap());
        let yaw = rng.range_f32(-180.0, 180.0) as f64;
        let (a, b) = (
            rng.range_f32(30.0, 400.0) as f64,
            rng.range_f32(24.0, 220.0) as f64,
        );
        let tall = rng.range_f32(40.0, 500.0) as f64;
        let base = z - 260.0;
        let mut solid = match k % 5 {
            0 => make::block([x, y], [a, b], yaw, base, z + tall),
            1 => make::house([x, y], [a, b], yaw, base, z + tall, k % 2 == 0, b * 0.7),
            2 => make::spire([x, y], [a.min(160.0), b], yaw, base, z + tall),
            3 => make::prism([x, y], b, 5 + k % 8, yaw, base, z + tall),
            _ => make::block([x, y], [a, 6.0], yaw, base, z + 40.0),
        }
        .unwrap();
        solid.clip = k % 5 == 4;
        solid.at = [
            solid.at[0] + by as i32,
            solid.at[1] + by as i32,
            solid.at[2],
        ];
        solids.push(solid);
    }
    (ground, solids)
}

#[test]
fn no_sweep_ends_in_a_solid_or_the_ground_and_none_stops_before_them() {
    let (ground, solids) = field(0);
    let (w, s) = world(ground, solids.clone());
    let mut rng = Rng::new(43);
    let mut out = Judged::default();
    // Half the sweeps about a solid, half anywhere over the land.
    for n in 0..60 {
        sweeps_about(&w, &s, &solids[n * 2], &mut rng, 30, &mut out);
    }
    for hull in HULLS {
        for n in 0..2000 {
            let (x, y) = (rng.range_f32(64.0, 16_320.0), rng.range_f32(64.0, 16_320.0));
            let (lo, hi) = (
                Vec3::new(x, y, 0.0) + hull.mins(),
                Vec3::new(x, y, 0.0) + hull.maxs(),
            );
            let top = highest_under(
                w.ground(),
                lo.x.into(),
                lo.y.into(),
                hi.x.into(),
                hi.y.into(),
            )
            .unwrap();
            let start = Vec3::new(
                x,
                y,
                top as f32 - hull.mins().z + rng.range_f32(0.05, 300.0),
            );
            let reach = [4.0, 40.0, 400.0, 2000.0][n % 4];
            let mut to = start
                + Vec3::new(
                    rng.range_f32(-reach, reach),
                    rng.range_f32(-reach, reach),
                    rng.range_f32(-reach, reach * 0.3),
                );
            if n % 7 == 0 {
                to.z = start.z;
            }
            judge(&w, &s, hull, start, to, &mut out);
        }
    }
    println!("150 solids on rolling land: {out:?}");
    assert!(out.hits > 3000, "{out:?}");
}

#[test]
fn the_answer_does_not_depend_on_the_order_of_the_solids() {
    let (ground, solids) = field(0);
    let mut reversed = solids.clone();
    reversed.reverse();
    let mut shuffled = solids.clone();
    let mut rng = Rng::new(44);
    for k in (1..shuffled.len()).rev() {
        shuffled.swap(k, rng.below(k as u32 + 1) as usize);
    }
    // Each solid twice, as two tiles' files carry a solid that crosses their edge.
    let mut twice = solids.clone();
    twice.extend(solids.iter().cloned());
    let worlds: Vec<LandWorld> = [solids.clone(), reversed, shuffled, twice]
        .into_iter()
        .map(|list| LandWorld::new(ground.clone(), list).unwrap())
        .collect();
    assert!(worlds.iter().all(|w| w.solids() == worlds[0].solids()));
    for hull in HULLS {
        for n in 0..1500 {
            let solid = &solids[n % solids.len()];
            let (lo, hi) = solid.bounds_quarters();
            let p = |rng: &mut Rng| {
                Vec3::new(
                    rng.range_f32(lo[0] as f32 / 4.0 - 300.0, hi[0] as f32 / 4.0 + 300.0),
                    rng.range_f32(lo[1] as f32 / 4.0 - 300.0, hi[1] as f32 / 4.0 + 300.0),
                    rng.range_f32(lo[2] as f32 / 4.0 + 200.0, hi[2] as f32 / 4.0 + 300.0),
                )
            };
            let (a, b) = (p(&mut rng), p(&mut rng));
            let first = worlds[0].trace(hull, a, b);
            for w in &worlds[1..] {
                assert_eq!(w.trace(hull, a, b), first, "{hull:?} {a} {b}");
                assert_eq!(w.point_contents(hull, b), worlds[0].point_contents(hull, b));
            }
        }
    }
}

#[test]
fn the_same_sweeps_far_from_the_origin_end_within_a_128th() {
    // The field moved 18 tiles in x and in y, 147,456 units: where the sweeps' points are the
    // same points there (on a grid of 1/64), the same plane and fraction to the bit, and ends
    // within the end's own rounding there.
    let (near, solids_near) = field(0);
    let (far, solids_far) = field(18);
    let near = LandWorld::new(near, solids_near.clone()).unwrap();
    let far = LandWorld::new(far, solids_far).unwrap();
    let by = Vec3::new(147_456.0, 147_456.0, 0.0);
    let grid = |v: Vec3| (v * 64.0).round() / 64.0;
    let mut rng = Rng::new(45);
    let (mut sweeps, mut hits, mut largest) = (0, 0, 0.0f32);
    for hull in HULLS {
        for n in 0..3000 {
            let solid = &solids_near[n % solids_near.len()];
            let (lo, hi) = solid.bounds_quarters();
            let p = |rng: &mut Rng| {
                grid(Vec3::new(
                    rng.range_f32(lo[0] as f32 / 4.0 - 300.0, hi[0] as f32 / 4.0 + 300.0),
                    rng.range_f32(lo[1] as f32 / 4.0 - 300.0, hi[1] as f32 / 4.0 + 300.0),
                    rng.range_f32(lo[2] as f32 / 4.0 + 200.0, hi[2] as f32 / 4.0 + 300.0),
                ))
            };
            let (a, b) = (p(&mut rng), p(&mut rng));
            let (t, u) = (near.trace(hull, a, b), far.trace(hull, a + by, b + by));
            sweeps += 1;
            assert_eq!(t.start_solid, u.start_solid, "{hull:?} {a} {b}");
            assert_eq!(
                (t.hit(), t.plane_normal, t.fraction),
                (u.hit(), u.plane_normal, u.fraction),
                "{hull:?} {a} {b}"
            );
            let apart = (u.end - by - t.end).abs().max_element();
            largest = largest.max(apart);
            hits += u32::from(t.hit());
        }
    }
    println!("{sweeps} sweeps, {hits} hits, moved 147,456 units: ends at most {largest} apart");
    assert!(largest <= 1.0 / 128.0, "{largest}");
}

/// The test room's brushes (assets/maps/src/test_room.map) as land: its floor is level
/// ground at 0 (the room's void under the floor is ground too), its walls, ceiling, pillars,
/// low wall and platform are solids. Its ramp is left out, and so is the room where the
/// ramp stands.
fn test_room_as_solids() -> LandWorld {
    let ground = Ground::new(
        [[-1, -1], [0, -1], [-1, 0], [0, 0]]
            .map(|at| Tile::flat(at, 512, 32, 0).unwrap())
            .to_vec(),
    )
    .unwrap();
    let boxed = |x: [i32; 2], y: [i32; 2], z: [i32; 2]| Solid {
        at: [0, 0, 0],
        corners: vec![
            [x[0] * 4, y[0] * 4],
            [x[1] * 4, y[0] * 4],
            [x[1] * 4, y[1] * 4],
            [x[0] * 4, y[1] * 4],
        ],
        base: z[0] * 4,
        top: z[1] * 4,
        roof: gm_land::Roof::Flat,
        clip: false,
    };
    let solids = vec![
        boxed([-272, 272], [-208, 208], [192, 208]),
        boxed([-272, -256], [-208, 208], [0, 192]),
        boxed([256, 272], [-208, 208], [0, 192]),
        boxed([-256, 256], [-208, -192], [0, 192]),
        boxed([-256, 256], [192, 208], [0, 192]),
        boxed([96, 256], [-192, -64], [0, 64]),
        boxed([-128, -96], [32, 64], [0, 192]),
        boxed([64, 96], [96, 128], [0, 192]),
        boxed([-64, 32], [-32, -16], [0, 40]),
    ];
    LandWorld::new(ground, solids).unwrap()
}

#[test]
fn solids_trace_as_the_hull_tracer_in_the_test_room() {
    // Anywhere in the room, its walls, its ceiling and its floor included, but away from the
    // ramp: the same start_solid, hit or miss, plane and end as the hull tracer.
    let bsp = gm_bsp::Bsp::load(std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/maps/built/test_room.bsp"
    )))
    .unwrap();
    let land = test_room_as_solids();
    let shapes: Vec<Shape> = land.solids().iter().map(shape).collect();
    let mut judged = Judged::default();
    let ramp = (
        [-32.0 - 2.0, -192.0 - 2.0, 0.0],
        [96.0 + 2.0, -64.0 + 2.0, 66.0],
    );
    let mut rng = Rng::new(46);
    let mut counts = std::collections::BTreeMap::new();
    let mut count = |what: &'static str| *counts.entry(what).or_insert(0u32) += 1;
    let mut worst = 0.0f32;
    for hull in HULLS {
        let (lo, hi) = (hull.mins(), hull.maxs());
        let inside = |rng: &mut Rng| {
            Vec3::new(
                rng.range_f32(-270.0 - lo.x, 270.0 - hi.x),
                rng.range_f32(-206.0 - lo.y, 206.0 - hi.y),
                rng.range_f32(-14.0 - lo.z, 206.0 - hi.z),
            )
        };
        for _ in 0..20_000 {
            let start = inside(&mut rng);
            let end = if rng.below(4) == 0 {
                start
            } else {
                inside(&mut rng)
            };
            // Not near the ramp, all along the sweep.
            let (a, b) = (start.min(end) + lo, start.max(end) + hi);
            if (0..3).all(|k| a[k] < ramp.1[k] && b[k] > ramp.0[k]) {
                continue;
            }
            let (t, u) = (bsp.trace(hull, start, end), land.trace(hull, start, end));
            assert_eq!(
                t.start_solid, u.start_solid,
                "{hull:?} {start} {end}\n{t:?}\n{u:?}"
            );
            if u.start_solid {
                count("started in a solid");
                assert_eq!((u.fraction, u.end), (1.0, end));
                continue;
            }
            if !t.hit() && !u.hit() {
                count("met nothing");
                assert_eq!(t, u);
                continue;
            }
            // Both ends are on the sweep and open in both worlds, whatever else.
            let line = |r: &Trace| (start + (end - start) * r.fraction - r.end).length();
            assert!(line(&t) < 2e-3 && line(&u) < 2e-3, "{t:?}\n{u:?}");
            for p in [t.end, u.end] {
                assert_eq!(bsp.point_contents(hull, p), Contents::Empty, "{t:?}\n{u:?}");
                assert_eq!(
                    land.point_contents(hull, p),
                    Contents::Empty,
                    "{t:?}\n{u:?}"
                );
            }
            let over = |r: &Trace| r.plane_normal.dot(r.end) - r.plane_dist - DIST_EPSILON;
            // The end DIST_EPSILON in front of the plane, or the start where that is nearer
            // (fraction 0: a start within DIST_EPSILON of a face moving into it).
            let at_plane = |r: &Trace| over(r).abs() < 2e-3 || (r.fraction == 0.0 && over(r) < 0.0);
            let same_plane = t.hit()
                && u.hit()
                && (t.plane_normal - u.plane_normal).length() < 1e-5
                && (t.plane_dist - u.plane_dist).abs() < 1e-3;
            if same_plane && at_plane(&t) && at_plane(&u) {
                count("stopped");
                count("  of them, the same plane");
                let apart = (t.end - u.end).length();
                worst = worst.max(apart);
                assert!(apart < 2e-3, "{hull:?} {start} {end}\n{t:?}\n{u:?}");
                continue;
            }
            // Else at an edge or a corner. Land's answer is judged by the oracle on its own;
            // where the hull tracer stops sooner, it stops beside a solid the sweep passes
            // within DIST_EPSILON of (it goes on past each plane it splits a sweep at from a
            // point DIST_EPSILON back on the near side, so it stops at times at a corner a
            // sweep misses, or names another of the faces that meet there).
            if u.hit() {
                count("stopped");
            }
            judge(&land, &shapes, hull, start, end, &mut judged);
            if t.hit() && t.fraction + 1e-3 < u.fraction {
                let beside = world_depth(
                    land.ground(),
                    &shapes,
                    hull,
                    t.end,
                    -(f64::from(DIST_EPSILON) + 0.01),
                );
                assert!(beside > 0.0, "{hull:?} {start} {end}\n{t:?}\n{u:?}");
                count(
                    "  at a corner the sweep passes within DIST_EPSILON of: the hull tracer stops sooner",
                );
            } else {
                count("  at an edge or a corner: another face or another end, land judged alone");
            }
        }
        for _ in 0..10_000 {
            let p = inside(&mut rng);
            let (a, b) = (p + lo, p + hi);
            if (0..3).all(|k| a[k] < ramp.1[k] && b[k] > ramp.0[k]) {
                continue;
            }
            assert_eq!(
                bsp.point_contents(hull, p),
                land.point_contents(hull, p),
                "{hull:?} {p}"
            );
            count("points, the same contents");
        }
    }
    println!("{counts:#?}\nlargest difference of an end on the same plane: {worst:.6}");
    assert!(counts["stopped"] > 10_000, "{counts:?}");
    println!("land alone, where the two differ: {judged:?}");
    let same = counts["  of them, the same plane"];
    assert!(same * 50 > counts["stopped"] * 49, "{counts:?}");
}
