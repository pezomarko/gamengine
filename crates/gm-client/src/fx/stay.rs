//! What an area that lies a while draws (LOOK.md 13.14): Briar Patch and Healing Spring, from
//! the frame it is first seen in to the end of its `ends`.

use glam::Vec3;
use gm_core::sim::anim;
use gm_core::tick::TickRate;
use gm_core::vocab::Status;

use super::recipes::shipped_manifest;
use super::{Effects, Fighter, FxMesh, FxVertex, Of, Side};

const AT: Vec3 = Vec3::new(40.0, -20.0, 0.0);
const EYE: Vec3 = Vec3::new(-300.0, 0.0, 200.0);
const HZ: f32 = 64.0;
/// The caster, and another body.
const CASTER: u32 = 4;
const BODY: u32 = 9;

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

/// A frame of the area 3 of `of`, `radius` wide, lying at `AT` or not; `more` is done to the
/// frame before it is drawn.
fn frame(
    fx: &mut Effects,
    of: Of,
    radius: f32,
    lies: bool,
    more: impl FnOnce(&mut Effects, &mut FxMesh),
) -> Vec<FxVertex> {
    let mut mesh = FxMesh::default();
    fx.begin(1.0 / HZ);
    more(fx, &mut mesh);
    if lies {
        let by = (of, Some(CASTER));
        fx.area(3, (AT, 0.0), radius, None, true, by, &mut mesh);
    }
    fx.draw(EYE, &mut mesh);
    fx.end();
    mesh.verts
}

fn top(verts: &[FxVertex]) -> f32 {
    verts.iter().map(|v| v.pos[2]).fold(0.0, f32::max)
}

/// The briars are up in a third of a second, stand and sway all the time the area lies, sink
/// in 0.4 s after it and leave nothing; all of it over the row's disc, none of it a shape on
/// the floor; and the area's own `pulse` is made at each of the row's pulses but the first.
#[test]
fn what_a_patch_draws_stands_as_long_as_it_lies() {
    let (mut fx, pack) = content();
    let of = row(&pack, "briar");
    let still = |_: &mut Effects, _: &mut FxMesh| {};
    let (mut pulses, mut most) = (0, 0);
    let mut before: Vec<FxVertex> = Vec::new();
    for n in 0..640 {
        let verts = frame(&mut fx, of, 140.0, true, still);
        most = most.max(verts.len());
        let far = |v: &FxVertex| (Vec3::from(v.pos) - AT).truncate().length();
        assert!(verts.iter().all(|v| far(v) < 185.0), "frame {n}");
        let made = fx.moments[0].iter().filter(|m| m.age == 0.0).count();
        pulses += made;
        assert_eq!(made > 0, n > 0 && n % 64 == 0, "frame {n}");
        if n > 24 {
            assert!((18.0..=60.0).contains(&top(&verts)), "{n}: {}", top(&verts));
            assert!(verts.len() > 3000);
        }
        if n == 100 || n == 110 {
            let moved = before.iter().zip(&verts).take(80);
            let moved = moved.map(|(a, b)| (Vec3::from(a.pos) - Vec3::from(b.pos)).length());
            let most = moved.fold(0.0_f32, f32::max);
            assert!(n == 100 || (0.01..4.0).contains(&most), "it sways: {most}");
            before = verts;
        }
    }
    assert_eq!(pulses, 9);
    assert!(most <= 5600, "{most} vertices in a frame");
    let highs: Vec<f32> = (0..30)
        .map(|_| top(&frame(&mut fx, of, 140.0, false, still)))
        .collect();
    assert!(highs[0] > 18.0, "no frame without it: {}", highs[0]);
    assert!(highs[20] < highs[0] * 0.75 && highs[27] == 0.0, "{highs:?}");
    assert!(fx.areas.is_empty());
}

/// It is what it was when first seen, whatever its caster acts while it lies; and a blow of
/// his is the patch's at its pulses, near it, and what he acts otherwise.
#[test]
fn a_patch_keeps_its_recipe_while_its_caster_acts_on() {
    let (mut fx, pack) = content();
    let (of, bolt) = (row(&pack, "briar"), row(&pack, "thorn"));
    for n in 0..100 {
        // (The wire tells another's area by what its caster last acted.)
        let told = if n < 20 { of } else { bolt };
        let verts = frame(&mut fx, told, 140.0, true, |_, _| {});
        assert!(n < 30 || verts.len() > 3000, "frame {n}");
    }
    // Frame 100 is 0.56 s after a pulse, 128 is one.
    for (n, at, thorns) in [(100, AT, false), (128, AT, true), (128, AT * 20.0, false)] {
        let mut fx = Effects::default();
        fx.know(Some(&shipped_manifest()), Some(&pack));
        fx.paced(TickRate::TOWN);
        let act = |fx: &mut Effects, mesh: &mut FxMesh| {
            fx.acting(CASTER, bolt, 0.0);
            fx.fighter(&body(CASTER, Side::Foe), mesh);
        };
        for _ in 0..n {
            frame(&mut fx, of, 140.0, true, act);
        }
        fx.begin(1.0 / HZ);
        fx.hit_of(CASTER);
        fx.seen_hit(at, BODY, 1);
        let want = if thorns { of } else { bolt };
        let maker = super::Maker::First(super::MELEE);
        let look = fx.book.find(want, super::Beat::Hit, maker);
        assert_eq!(fx.moments[1].last().map(|m| m.look), look, "{n} {at}");
    }
}

fn body(key: u32, side: Side) -> Fighter {
    Fighter {
        key,
        feet: AT,
        chest: 32.0,
        yaw: 0.0,
        anim: anim::IDLE,
        swing: None,
        side,
        health: None,
    }
}

/// A body that loses a bane at a pulse of the spring shows the white glint once, the caster
/// too; one that loses it far from any pulse, that loses a boon, that stands in a patch that
/// washes nothing, or that is a foe of the caster's (what it had ran out), shows none.
#[test]
fn a_wash_shows_on_whom_it_cleaned() {
    let bit = |s: Status| 1u32 << s.index();
    let (burn, haste) = (bit(Status::Burn), bit(Status::Haste));
    let (ours, theirs) = (Side::Friend, Side::Foe);
    for (skill, key, side, had, at, shows) in [
        ("sanctuary", BODY, ours, burn, 65, true),
        ("sanctuary", CASTER, ours, burn, 65, true),
        ("sanctuary", BODY, theirs, burn, 65, false),
        ("sanctuary", BODY, ours, haste, 65, false),
        ("sanctuary", BODY, ours, burn, 45, false),
        ("briar", BODY, ours, burn, 65, false),
    ] {
        let (mut fx, pack) = content();
        let of = row(&pack, skill);
        let mut shown = 0;
        for n in 0..90 {
            let mask = if n < at { had } else { 0 };
            frame(&mut fx, of, 160.0, true, |fx, mesh| {
                if key != CASTER {
                    fx.carries(&body(CASTER, ours), 0, mesh);
                }
                fx.carries(&body(key, side), mask, mesh);
            });
            shown += fx.moments[1].iter().filter(|m| m.age == 0.0).count();
        }
        assert_eq!(
            shown,
            usize::from(shows),
            "{skill} {key} {side:?} {had:b} {at}"
        );
    }
}

/// Regen shows on whom it is on for as long as it is, whoever put it there, and lightly: a
/// squad of eight wears it all the while.
#[test]
fn a_mended_body_wears_its_motes() {
    let (mut fx, pack) = content();
    let of = row(&pack, "briar");
    let regen = 1u32 << Status::Regen.index();
    let mut most = 0;
    for n in 0..200 {
        let mask = if n < 150 { regen } else { 0 };
        let verts = frame(&mut fx, of, 140.0, false, |fx, mesh| {
            fx.carries(&body(BODY, Side::Friend), mask, mesh);
        });
        most = most.max(verts.len());
        assert!(n < 60 || (verts.is_empty() == (n >= 150)), "frame {n}");
    }
    assert!((60..=200).contains(&most), "{most}");
}
