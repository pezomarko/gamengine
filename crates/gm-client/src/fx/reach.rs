//! What Venom Cloud, the bolts that leave something in the air and the looks of bleed, slow and
//! haste draw (LOOK.md 13.14, 2026-12-31).

use glam::Vec3;
use gm_core::sim::anim;
use gm_core::tick::TickRate;
use gm_core::vocab::Status;

use super::recipes::shipped_manifest;
use super::{Beat, By, Effects, Fighter, FxMesh, FxVertex, Maker, Of, STATUS, Side};

const AT: Vec3 = Vec3::new(400.0, -20.0, 0.0);
const EYE: Vec3 = Vec3::new(-300.0, 0.0, 200.0);
const HZ: f32 = 64.0;
const CASTER: u32 = 4;
const BODY: u32 = 9;
/// The most vertices any effect may have in a frame (Briar Patch's own).
const HEAVIEST: usize = 5514;

fn content() -> (Effects, gm_core::build::ContentPack) {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
    let rate = TickRate::TOWN;
    let pack = gm_content::load_dir(std::path::Path::new(dir), rate).expect("the content");
    let mut fx = Effects::default();
    fx.know(Some(&shipped_manifest()), Some(&pack));
    fx.paced(rate);
    (fx, pack)
}

fn row(pack: &gm_core::build::ContentPack, key: &str) -> Of {
    Of::acting(pack.find(key).expect(key) + 1)
}

fn body(key: u32, feet: Vec3) -> Fighter {
    Fighter {
        key,
        feet,
        chest: 32.0,
        yaw: 0.0,
        anim: anim::IDLE,
        swing: None,
        side: Side::Foe,
        health: None,
    }
}

fn frame(fx: &mut Effects, more: impl FnOnce(&mut Effects, &mut FxMesh)) -> Vec<FxVertex> {
    let mut mesh = FxMesh::default();
    fx.begin(1.0 / HZ);
    more(fx, &mut mesh);
    fx.draw(EYE, &mut mesh);
    fx.end();
    mesh.verts
}

fn far(v: &FxVertex) -> f32 {
    (Vec3::from(v.pos) - AT).truncate().length()
}

/// The arrow flies from the caster to the place in the row's delay, and nothing is there until
/// it lands; then the cloud stands over the row's round as long as the area lies, swells at its
/// pulses, and is gone three quarters of a second after it.
#[test]
fn a_cloud_begins_where_and_when_its_arrow_lands() {
    let (mut fx, pack) = content();
    let of = row(&pack, "poison_cloud");
    let lies = |fx: &mut Effects, mesh: &mut FxMesh| {
        fx.fighter(&body(CASTER, Vec3::ZERO), mesh);
        fx.area(3, (AT, 0.0), 96.0, None, true, (of, Some(CASTER)), mesh);
    };
    let (mut most, mut nearest, mut pulses) = (0, Vec::new(), 0);
    for n in 0..29 + 6 * 64 {
        let verts = frame(&mut fx, lies);
        most = most.max(verts.len());
        assert!(!verts.is_empty(), "frame {n}");
        if n < 28 {
            nearest.push(verts.iter().map(far).fold(f32::MAX, f32::min));
        }
        if n > 100 {
            let wide = verts.iter().map(far).fold(0.0, f32::max);
            assert!((90.0..=150.0).contains(&wide), "frame {n}: {wide} wide");
            let top = verts.iter().map(|v| v.pos[2]).fold(0.0, f32::max);
            assert!((50.0..=125.0).contains(&top), "frame {n}: {top} high");
        }
        pulses += fx.moments[0].iter().filter(|m| m.age == 0.0).count();
    }
    assert!(nearest[0] > 300.0 && nearest[14] > 100.0, "{nearest:?}");
    assert!(nearest.is_sorted_by(|a, b| a >= b), "{nearest:?}");
    assert_eq!(pulses, 5, "one a second, the landing apart");
    assert!(most <= HEAVIEST, "{most} vertices in a frame");
    println!("poison_cloud {most}");
    let after: Vec<usize> = (0..60).map(|_| frame(&mut fx, |_, _| {}).len()).collect();
    assert!(
        after[5] > 0 && after[48..].iter().all(|n| *n == 0),
        "{after:?}"
    );
}

/// What a bolt left in the air goes on falling where it was when the bolt has ended, and is
/// gone in its own time; a plain bolt leaves nothing.
#[test]
fn drops_fall_on_where_a_bolt_flew() {
    for (key, leaves) in [("venom_bolt", true), ("the common bolt", false)] {
        let (mut fx, pack) = content();
        let by = By {
            side: Side::Foe,
            of: if leaves { row(&pack, key) } else { Of::Unknown },
            damage: None,
        };
        let vel = Vec3::X * 1800.0;
        for n in 0..12 {
            let at = Vec3::new(n as f32 * vel.x / HZ, 0.0, 40.0);
            frame(&mut fx, |fx, mesh| {
                fx.projectile(7, at, vel, 3.0, by, EYE, mesh)
            });
        }
        let left: Vec<usize> = (0..80).map(|_| frame(&mut fx, |_, _| {}).len()).collect();
        assert_eq!(left[8] > 0, leaves, "{key}: {left:?}");
        assert!(left[50..].iter().all(|n| *n == 0), "{key}: {left:?}");
    }
}

/// Bleed, slow and haste are worn as long as they are there, and lightly: eight bodies may wear
/// all three at once.
#[test]
fn the_worn_statuses_are_light() {
    for (status, least, heaviest) in [
        (Status::Bleed, 0, 60),
        (Status::Slow, 100, 320),
        (Status::Haste, 60, 340),
    ] {
        let (mut fx, _) = content();
        let bit = 1u32 << status.index();
        let mut most = 0;
        for n in 0..300 {
            let mask = if n < 200 { bit } else { 0 };
            let verts = frame(&mut fx, |fx, mesh| {
                fx.carries(&body(BODY, AT), mask, mesh);
            });
            most = most.max(verts.len());
            let worn = (80..200).contains(&n);
            assert!(!worn || verts.len() >= least, "{status:?} frame {n}");
            assert!(n < 230 || verts.is_empty(), "{status:?} frame {n}");
        }
        println!("{status:?} {most}");
        assert!((12..=heaviest).contains(&most), "{status:?}: {most}");
    }
}

/// A pulse of a harm draws the harm's own `hit` where it can only be that harm's; of two of them
/// on one body, or of a harm without one, the plain spark. Never the `hit` of what laid it: the
/// green splash of a Venom Bolt, the dark burst of a Shadow Slash.
#[test]
fn a_bleeding_wound_spurts_and_does_not_splash_again() {
    let bit = |s: Status| 1u32 << s.index();
    let (bleed, burn) = (bit(Status::Bleed), bit(Status::Burn));
    let cases = [(bleed, true), (bleed | burn, false), (burn, false)];
    let laid = ["venom_bolt", "shadow_slash"].map(|key| cases.map(|(mask, own)| (key, mask, own)));
    for (key, mask, own) in laid.into_iter().flatten() {
        let (mut fx, pack) = content();
        let bolt = row(&pack, key);
        frame(&mut fx, |fx, mesh| {
            fx.acting(CASTER, bolt, 0.0);
            fx.fighter(&body(CASTER, Vec3::ZERO), mesh);
            fx.carries(&body(BODY, AT), mask, mesh);
        });
        fx.begin(1.0 / HZ);
        fx.hit_of(CASTER);
        fx.hit_by_pulse(BODY);
        fx.seen_hit(AT, BODY, 2);
        let of = if own {
            fx.book.status(Status::Bleed.index()).unwrap()
        } else {
            Of::Unknown
        };
        let look = |of| fx.book.find(of, Beat::Hit, Maker::First(STATUS));
        assert!(
            look(of).is_some() && look(of) != look(bolt),
            "{key} {mask:b}"
        );
        assert_eq!(
            fx.moments[1].last().map(|m| m.look),
            look(of),
            "{key} {mask:b}"
        );
    }
}
