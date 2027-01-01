//! What the plain bolts of fire, water and ground draw (LOOK.md 13.14, 2027-01-01): light enough
//! for a squad of casters, and gone soon after they land.

use glam::Vec3;
use gm_core::geom::Capsule;
use gm_core::tick::TickRate;

use super::recipes::shipped_manifest;
use super::{By, Effects, FxMesh, FxVertex, Of, Shot, Side};
use crate::avatars::OWN;

const ROWS: [&str; 7] = [
    "firebolt",
    "ice_shard",
    "stone_throw",
    "fire_blow",
    "water_blow",
    "ground_blow",
    "hurled_stone",
];
const EYE: Vec3 = Vec3::new(-200.0, -300.0, 120.0);
const DT: f32 = 1.0 / 60.0;
/// The most a bolt and what it does where it lands may have in the air at once.
const HEAVIEST: usize = 1500;

/// The frames of one shot of the row `key` along the level at a wall 300 units off, with a body
/// before it or none, as `eye` sees it.
fn shot(key: &str, body: bool, eye: Vec3) -> Vec<Vec<FxVertex>> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
    let rate = TickRate::TOWN;
    let pack = gm_content::load_dir(std::path::Path::new(dir), rate).expect("the content");
    let mut fx = Effects::default();
    fx.know(Some(&shipped_manifest()), Some(&pack));
    fx.paced(rate);
    let mut world = gm_core::collide::BoxWorld::floor();
    world.push(Vec3::new(300.0, -99.0, 0.0), Vec3::new(320.0, 99.0, 99.0));
    let man = Capsule::upright(Vec3::new(280.0, 0.0, 0.0), 14.0, 56.0);
    let bodies: &[(u32, Capsule)] = if body { &[(9, man)] } else { &[] };
    fx.launch(Shot {
        tick: 7,
        from: Vec3::new(0.0, 0.0, 44.0),
        vel: Vec3::X * 900.0,
        fall: 0.0,
        radius: 4.0,
        life: 3.0,
        pierce: 0,
        ink: By {
            of: Of::acting(pack.find(key).expect(key) + 1),
            damage: None,
            side: Side::Own,
        },
    });
    let mut frames = Vec::new();
    for n in 0..70 {
        let mut mesh = FxMesh::default();
        fx.begin(DT);
        fx.fly(&world, bodies);
        if body && n == 18 {
            fx.hit_of(OWN);
            fx.hit(Vec3::new(270.0, 0.0, 44.0), 9, 5, 0, Default::default());
        }
        fx.draw(eye, &mut mesh);
        fx.end();
        frames.push(mesh.verts);
    }
    frames
}

#[test]
fn the_bolts_of_fire_water_and_ground_are_light_and_soon_gone() {
    for key in ROWS {
        for body in [false, true] {
            let frames = shot(key, body, EYE);
            let most = frames.iter().map(Vec::len).max().unwrap();
            println!("{key} {} {most}", if body { "body" } else { "wall" });
            assert!(most <= HEAVIEST, "{key}: {most} vertices");
            assert!(frames[10].len() > 60, "{key} flies");
            assert!(frames[24].len() > 60, "{key} lands");
            // (It lands by the 20th frame: half a second later nothing is left.)
            assert!(frames[52].is_empty(), "{key}: {} left", frames[52].len());
        }
    }
}

/// Seen from where a First Person caster's eye is, nothing the bolt leaves in the air hangs
/// large before it (`clear`).
#[test]
fn nothing_of_a_bolt_hangs_before_the_eye_that_sent_it() {
    let eye = Vec3::new(-16.0, 4.0, 46.0);
    for key in ROWS {
        for (n, frame) in shot(key, false, eye).iter().enumerate().skip(8) {
            let near = frame.iter().map(|v| Vec3::from(v.pos).distance(eye));
            let near = near.fold(f32::MAX, f32::min);
            assert!(near > 35.0, "{key}: {near} from the eye in frame {n}");
        }
    }
}
