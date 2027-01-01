//! What is asked of a plain bolt's look (LOOK.md 13.14), held for the nine rows of air, lightning,
//! grass and no element: it is a thing in the air and nothing on the floor, it is light, and it
//! is over soon.

use glam::Vec3;
use gm_core::tick::TickRate;
use gm_core::vocab::DamageType;

use super::recipes::shipped_manifest;
use super::{By, Effects, FxMesh, Of, Shot, Side};

const ROWS: [&str; 9] = [
    "shadow_dart",
    "spark",
    "thorn",
    "wand",
    "force_blow",
    "air_blow",
    "electric_blow",
    "grass_blow",
    "venom_thorn",
];
const EYE: Vec3 = Vec3::new(-250.0, 0.0, 160.0);
const DT: f32 = 1.0 / 120.0;

/// An own bolt of each row flown at a wall 300 units off, and the word of a hit there as it
/// ends (heavier than either alone): nothing of it lies on the floor, no frame has more than
/// 1,500 vertices, and half a second after it ended the air is clear.
#[test]
fn a_plain_bolt_is_a_light_thing_in_the_air_and_soon_over() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
    let rate = TickRate::TOWN;
    let pack = gm_content::load_dir(std::path::Path::new(dir), rate).expect("the content");
    let mut world = gm_core::collide::BoxWorld::floor();
    world.push(Vec3::new(300.0, -99.0, 0.0), Vec3::new(320.0, 99.0, 199.0));
    for key in ROWS {
        let mut fx = Effects::default();
        fx.know(Some(&shipped_manifest()), Some(&pack));
        fx.paced(rate);
        let of = Of::acting(pack.find(key).expect(key) + 1);
        assert!(
            fx.whole(of, Vec3::X * 1800.0),
            "{key}: no core is put in it"
        );
        fx.launch(Shot {
            tick: 7,
            from: Vec3::new(0.0, 0.0, 60.0),
            vel: Vec3::X * 1800.0,
            fall: 0.0,
            radius: 3.0,
            life: 3.0,
            pierce: 0,
            ink: By {
                of,
                damage: Some(DamageType::Blunt),
                side: Side::Own,
            },
        });
        let line = ["spark", "electric_blow"].contains(&key);
        assert_eq!(
            fx.posing() == [crate::avatars::OWN],
            line,
            "{key}: its foot"
        );
        let (mut ended, mut most, mut last, mut flew) = (None, 0, 0.0_f32, 0);
        for n in 0..180 {
            let now = n as f32 * DT;
            fx.begin(DT);
            for (at, _) in fx.fly(&world, &[]) {
                ended = Some(now);
                fx.hit_as(of);
                fx.seen_hit(at, 9, 0);
            }
            let mut mesh = FxMesh::default();
            fx.draw(EYE, &mut mesh);
            fx.end();
            let low = mesh.verts.iter().map(|v| v.pos[2]).fold(f32::MAX, f32::min);
            assert!(low > 4.0, "{key}: on the floor at {now}: {low}");
            most = most.max(mesh.verts.len());
            flew += usize::from(ended.is_none() && !mesh.verts.is_empty());
            if !mesh.verts.is_empty() {
                last = now;
            }
        }
        let ended = ended.expect("it met the wall");
        println!("{key}: {most} vertices, over {:.2} s after", last - ended);
        assert!(flew > 10, "{key}: seen in flight");
        assert!(most <= 1500, "{key}: {most} vertices");
        assert!(last - ended < 0.5, "{key}: hangs {} s", last - ended);
    }
}
