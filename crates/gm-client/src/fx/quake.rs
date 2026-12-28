//! Earthshaker and Entangle as a client draws them (LOOK.md 13.14, 2026-12-28), by the
//! committed bundle's recipes and the test pack's rows.

use glam::Vec3;
use gm_core::sim::{anim, test_content};
use gm_core::tick::TickRate;

use super::recipes::tests::{EYE, at};
use super::recipes::{Of, shipped_manifest};
use super::{Effects, Fighter, FxMesh, FxVertex, Side};

const DT: f32 = 1.0 / 64.0;
const FEET: Vec3 = Vec3::new(100.0, 50.0, 0.0);

/// The effects of a client in a zone of `rate`, and the row `key` as a body acts it.
fn client(key: &str, rate: TickRate) -> (Effects, Of) {
    let pack = test_content::pack(rate);
    let of = Of::acting(pack.find(key).expect("the row") + 1);
    let mut fx = Effects::default();
    fx.know(Some(&shipped_manifest()), Some(&pack));
    fx.paced(rate);
    (fx, of)
}

fn body(feet: Vec3, health: u16) -> Fighter {
    Fighter {
        key: 7,
        feet,
        chest: 40.0,
        yaw: 0.0,
        anim: anim::IDLE,
        swing: None,
        side: Side::Foe,
        health: Some(health),
    }
}

/// The release of the row `key` where it lands, a frame at a time.
fn released(key: &str, radius: f32) -> Vec<Vec<FxVertex>> {
    let (mut fx, of) = client(key, TickRate::COMBAT);
    (0..110)
        .map(|n| {
            let mut mesh = FxMesh::default();
            fx.begin(DT);
            if n < 2 {
                fx.area(9, (FEET, 0.0), radius, None, true, (of, None), &mut mesh);
            }
            fx.draw(EYE, &mut mesh);
            fx.end();
            mesh.verts
        })
        .collect()
}

/// How far from where it landed the farthest thing drawn is, on the level.
fn far(verts: &[FxVertex]) -> f32 {
    let out = verts.iter().map(|v| (at(v) - FEET).truncate().length());
    out.fold(0.0, f32::max)
}

/// Its fronts are out at the row's radius by 0.4 s and not far past it, something of it is
/// high over the ground, and it is gone by 1.25 s.
#[test]
fn the_earthshaker_goes_out_to_its_radius_and_is_gone() {
    let frames = released("earthshaker", 200.0);
    let by = |t: f32| (t / DT) as usize;
    assert!(far(&frames[by(0.08)]) < 150.0, "it runs out");
    let most = frames[..by(0.42)].iter().map(|f| far(f));
    let most = most.fold(0.0, f32::max);
    assert!((190.0..240.0).contains(&most), "{most}");
    let high = frames[by(0.3)].iter().map(|v| v.pos[2]).fold(0.0, f32::max);
    assert!(high > 60.0, "a column: {high}");
    assert!(!frames[by(0.9)].is_empty());
    assert!(frames[by(1.25)..].iter().all(Vec::is_empty));
}

/// The vines stand all over the disc, knee to waist high, and have sunk by 1.5 s.
#[test]
fn the_vines_stand_all_over_the_disc_and_sink() {
    let frames = released("entangle", 112.0);
    let by = |t: f32| (t / DT) as usize;
    let up = &frames[by(0.8)];
    let high = up.iter().map(|v| v.pos[2]).fold(0.0, f32::max);
    assert!((20.0..60.0).contains(&high), "{high}");
    assert!((90.0..135.0).contains(&far(up)), "{}", far(up));
    // Something in each quarter of it, near the middle and near the rim.
    for (x, y) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        for (from, to) in [(0.0, 60.0), (60.0, 135.0)] {
            assert!(up.iter().any(|v| {
                let d = at(v) - FEET;
                d.x * x > 0.0 && d.y * y > 0.0 && (from..to).contains(&d.truncate().length())
            }));
        }
    }
    assert!(frames[by(1.5)..].iter().all(Vec::is_empty));
}

/// When the vines a blow of `key` put on a body of `health` were drawn, in seconds: the first
/// and the last, on a body that is moved from its place half a second in; in a zone of `rate`.
fn worn(key: &str, rate: TickRate, dies: f32) -> (f32, f32) {
    let (mut fx, of) = client(key, rate);
    let mut seen = vec![];
    for n in 0..260 {
        let t = n as f32 * DT;
        let mut mesh = FxMesh::default();
        fx.begin(DT);
        let feet = if t < 0.5 { FEET } else { FEET + Vec3::X * 40.0 };
        if n == 1 {
            fx.hit_as(of);
            fx.hit(FEET + Vec3::Z * 40.0, 7, 5, 0, None);
        }
        fx.fighter(&body(feet, if t < dies { 90 } else { 0 }), &mut mesh);
        fx.draw(EYE, &mut mesh);
        fx.end();
        // (Low round the body: the spark and the number are at the wound.)
        let round = |v: &&FxVertex| (at(v) - feet).truncate().length() < 24.0;
        if t > 0.55 && mesh.verts.iter().filter(round).any(|v| v.pos[2] < 20.0) {
            seen.push(t);
        }
    }
    (
        seen.first().copied().unwrap_or(0.0),
        seen.last().copied().unwrap_or(0.0),
    )
}

/// A body caught wears its vines, where it goes, for as long as the row's root lasts (2.5 s,
/// in a town's ticks as in a fight's) and a third of a second to wither; one that dies loses
/// them with its life; a blow that holds nobody leaves none.
#[test]
fn a_caught_body_wears_the_vines_as_long_as_it_is_held() {
    for rate in [TickRate::COMBAT, TickRate::TOWN] {
        let (first, last) = worn("entangle", rate, 9.0);
        assert!(first < 0.6 && (2.6..3.05).contains(&last), "{first} {last}");
    }
    let (_, last) = worn("entangle", TickRate::COMBAT, 1.0);
    assert!((1.0..1.6).contains(&last), "{last}");
    assert_eq!(worn("slam", TickRate::COMBAT, 9.0), (0.0, 0.0));
}
