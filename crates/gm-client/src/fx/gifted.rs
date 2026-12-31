//! What is seen of a gift and of a bolt that takes the boons off (`gift.rs`): where it came to,
//! who kept it, and a burst for every boon that went, of another body's bolt as of the own.

use glam::Vec3;
use gm_core::sim::anim;
use gm_core::tick::TickRate;
use gm_core::vocab::Status;
use gm_model::fx::Beat;

use super::recipes::shipped_manifest;
use super::{By, Effects, Fighter, FxMesh, Maker, Of, PROJECTILE, Side};

const HZ: f32 = 64.0;
const CASTER: u32 = 4;
const BODY: u32 = 9;
const AT: Vec3 = Vec3::new(300.0, 0.0, 0.0);
const EYE: Vec3 = Vec3::new(-300.0, 0.0, 200.0);

fn content(key: &str) -> (Effects, Of) {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
    let rate = TickRate::TOWN;
    let pack = gm_content::load_dir(std::path::Path::new(dir), rate).expect("the content");
    let mut fx = Effects::default();
    fx.know(Some(&shipped_manifest()), Some(&pack));
    fx.paced(rate);
    let of = Of::acting(pack.find(key).expect(key) + 1);
    (fx, of)
}

fn body(key: u32, feet: Vec3, anim: u8) -> Fighter {
    Fighter {
        key,
        feet,
        chest: 32.0,
        yaw: 0.0,
        anim,
        swing: None,
        side: Side::Friend,
        health: None,
    }
}

/// A frame of the caster, casting `of` or not, of the body at `AT` with `mask`, and of the
/// bolt 3 where it is: how many moments of each beat it made, and on whom.
fn frame(
    fx: &mut Effects,
    of: Of,
    (casts, mask): (bool, u32),
    bolt: Option<Vec3>,
) -> Vec<(Beat, u32)> {
    let mut mesh = FxMesh::default();
    fx.begin(1.0 / HZ);
    if casts {
        fx.acting(CASTER, of, 0.15);
    }
    let anim = if casts { anim::CAST } else { anim::IDLE };
    for (f, mask) in [
        (body(CASTER, Vec3::ZERO, anim), 0),
        (body(BODY, AT, anim::IDLE), mask),
    ] {
        fx.fighter(&f, &mut mesh);
        fx.carries(&f, mask, &mut mesh);
    }
    if let Some(at) = bolt {
        let by = By {
            of,
            damage: None,
            side: Side::Friend,
        };
        fx.projectile(3, at, Vec3::X * 800.0, 6.0, by, EYE, &mut mesh);
    }
    fx.draw(EYE, &mut mesh);
    fx.end();
    let mut made = Vec::new();
    for beat in [Beat::Release, Beat::Hit, Beat::ImpactBody, Beat::Caught] {
        let look = fx.book.find(of, beat, Maker::First(PROJECTILE));
        assert!(look.is_some() || beat == Beat::Release || beat == Beat::Caught);
        let of_it = |m: &&super::Moment| m.age == 0.0 && Some(m.look) == look && look.is_some();
        for m in fx.moments.iter().flatten().filter(of_it) {
            made.push((beat, m.with.expect("it goes with a body")));
        }
    }
    made
}

/// Another's gift flies to the body and is there at its end, once; and one of which no bolt
/// comes is the caster's own, once, and not when its cast was stopped.
#[test]
fn a_gift_is_seen_on_whom_it_came_to() {
    let (mut fx, of) = content("mend");
    let mut made = Vec::new();
    for n in 0..60 {
        let way = (n - 11) as f32 * 14.0;
        let bolt = (n > 10 && way < 290.0).then(|| Vec3::new(way, 0.0, 40.0));
        made.extend(frame(&mut fx, of, (n < 10, 0), bolt));
    }
    assert_eq!(made, [(Beat::ImpactBody, BODY)]);
    for (cast, kept) in [(10, 1), (4, 0)] {
        let (mut fx, of) = content("mend");
        let made: Vec<_> = (0..60)
            .flat_map(|n| frame(&mut fx, of, (n < cast, 0), None))
            .collect();
        assert_eq!(made, vec![(Beat::Release, CASTER); kept], "cast {cast}");
    }
}

/// Each boon a bolt took breaks off once, whether the zone's word of it comes before the bolt
/// is seen to end or after; a body with none, and one that keeps all it has, gets the dull
/// puff; and a boon that runs out by itself breaks nothing.
#[test]
fn a_burst_for_every_boon_that_went() {
    let bit = |s: Status| 1u32 << s.index();
    let two = bit(Status::Haste) | bit(Status::Fortify);
    let burst = (Beat::Caught, BODY);
    let (flash, dull) = ((Beat::Hit, BODY), (Beat::ImpactBody, BODY));
    for (had, left, at, flies, want) in [
        (two, 0, 24, true, vec![flash, burst, burst]),
        (two, 0, 18, true, vec![flash, burst, burst]),
        (0, 0, 0, true, vec![flash, dull]),
        (two, two, 0, true, vec![flash, dull]),
        (
            two | bit(Status::Burn),
            bit(Status::Burn),
            24,
            true,
            vec![flash, burst, burst],
        ),
        (two, 0, 24, false, vec![]),
    ] {
        let (mut fx, of) = content("dispel");
        let mut made = Vec::new();
        for n in 0..90 {
            let bolt = (flies && n < 20).then(|| Vec3::new(n as f32 * 14.0, 0.0, 40.0));
            let mask = if n < at { had } else { left };
            made.extend(frame(&mut fx, of, (false, mask), bolt));
        }
        assert_eq!(made, want, "had {had:b} left {left:b} at {at}");
    }
}

/// The fullest frame of each, in vertices: none is over Briar Patch's thicket, and eight bodies
/// that carry the silence are not either.
#[test]
fn none_of_them_is_a_heavy_frame() {
    let most = |fx: &mut Effects, of: Of, radius: f32| {
        let mut most = 0;
        for n in 0..120 {
            let mut mesh = FxMesh::default();
            fx.begin(1.0 / HZ);
            if n == 0 && radius > 0.0 {
                let by = (of, Some(CASTER));
                fx.area(3, (AT, 0.0), radius, None, true, by, &mut mesh);
            }
            fx.draw(EYE, &mut mesh);
            fx.end();
            most = most.max(mesh.verts.len());
        }
        most
    };
    for (key, radius) in [("purify", 160.0), ("seal_of_silence", 128.0)] {
        let (mut fx, of) = content(key);
        let n = most(&mut fx, of, radius);
        println!("{key}: {n}");
        assert!((500..=5514).contains(&n), "{key}: {n}");
    }
    for key in ["mend", "dispel"] {
        let (mut fx, of) = content(key);
        let bit = 1 << Status::Haste.index() | 1 << Status::Fortify.index();
        frame(&mut fx, of, (false, bit), Some(AT + Vec3::Z * 32.0));
        frame(&mut fx, of, (false, 0), None);
        let n = most(&mut fx, of, 0.0);
        println!("{key}: {n}");
        assert!((300..=5514).contains(&n), "{key}: {n}");
    }
    let (mut fx, of) = content("mend");
    fx.gift_kept(BODY, of, AT, 32.0, Side::Own);
    println!("mend, his own: {}", most(&mut fx, of, 0.0));
    let (mut fx, _) = content("mend");
    let mut worn = 0;
    for _ in 0..60 {
        let mut mesh = FxMesh::default();
        fx.begin(1.0 / HZ);
        for key in 0..8 {
            let f = body(key, AT * key as f32 * 0.3, anim::IDLE);
            fx.carries(&f, 1 << Status::Silence.index(), &mut mesh);
        }
        fx.draw(EYE, &mut mesh);
        fx.end();
        worn = mesh.verts.len();
    }
    println!("silence on eight: {worn}");
    assert!((800..=5514).contains(&worn), "{worn}");
}
