//! What the blasts that warn first draw (Quake and Tremor), and every area whose row has no look
//! of its own (LOOK.md 13.14, 2027-01-01).

use glam::Vec3;
use gm_core::sim::anim;
use gm_core::tick::TickRate;
use gm_model::fx::{Each, Layer, Shape};

use super::moves::Way;
use super::recipes::shipped_manifest;
use super::{AREA, Beat, Effects, Fighter, FxMesh, FxVertex, Maker, Of, Side};

const AT: Vec3 = Vec3::new(300.0, 40.0, 12.0);
const EYE: Vec3 = Vec3::new(-200.0, 0.0, 240.0);
const HZ: f32 = 64.0;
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

/// What each frame draws of an area the zone shows for `shown` seconds, and for `after` more.
fn frames(fx: &mut Effects, of: Of, radius: f32, shown: f32, after: f32) -> Vec<Vec<FxVertex>> {
    let frame = |n: usize| {
        let mut mesh = FxMesh::default();
        fx.begin(1.0 / HZ);
        if n as f32 / HZ < shown {
            let by = Some(5);
            fx.area(1, (AT, 0.0), radius, None, true, (of, by), &mut mesh);
        }
        fx.draw(EYE, &mut mesh);
        fx.end();
        mesh.verts
    };
    (0..((shown + after) * HZ) as usize).map(frame).collect()
}

/// The layers an area of `of` is drawn with, whichever recipe each beat comes from.
fn layers(fx: &Effects, of: Of) -> Vec<Layer> {
    let beats = [Beat::Release, Beat::Stands, Beat::Ends, Beat::Impact];
    let looks = beats.map(|beat| fx.book.find(of, beat, Maker::Verb(AREA)));
    let all = looks.into_iter().flatten();
    all.flat_map(|look| fx.book.layers(look).map(|d| d.layer.clone()))
        .collect()
}

/// A triangle that lies on the ground: level, and no higher than a hand over it.
fn lying(mesh: &[FxVertex]) -> usize {
    let flat = |t: &&[FxVertex]| {
        let p = [0, 1, 2].map(|i| Vec3::from(t[i].pos));
        let up = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero().z.abs();
        up > 0.98 && p.iter().all(|p| (p.z - AT.z).abs() < 3.0)
    };
    mesh.chunks_exact(3).filter(flat).count()
}

/// No shape of the ground at any beat: particles alone, and next to none of their triangles
/// lies level on the floor at any time (a stone as it leaves it may).
#[test]
fn an_area_draws_nothing_on_the_floor() {
    let (mut fx, pack) = content();
    for (of, radius, shown) in [
        (row(&pack, "quake"), 150.0, 1.3),
        (row(&pack, "tremor"), 110.0, 1.5),
        (Of::Unknown, 128.0, 2.0),
    ] {
        for l in layers(&fx, of) {
            assert_eq!(l.shape, Shape::Particles, "{of:?}");
        }
        let seen = frames(&mut fx, of, radius, shown, 1.4);
        let most = seen.iter().map(Vec::len).max().unwrap();
        assert!((400..=HEAVIEST).contains(&most), "{of:?}: {most}");
        let lie = seen.iter().map(|f| lying(f)).max().unwrap();
        assert!(lie * 40 < most, "{of:?}: {lie} of {most}");
        assert!(seen.last().unwrap().is_empty(), "{of:?} is over");
        println!("{of:?}: {most} vertices at most, {lie} triangles level");
    }
}

/// Where a blast ends is seen at once: within a sixth of a second there is something in every
/// twelfth of its round at the row's radius, as thick as anywhere within it and never beyond it
/// by more than a hand; and it has climbed to a man's knee by a third of a second.
#[test]
fn a_blast_s_edge_is_told_at_once() {
    let (mut fx, pack) = content();
    for (key, radius, delay) in [("quake", 150.0, 1.3), ("tremor", 110.0, 1.5)] {
        let of = row(&pack, key);
        assert_eq!(fx.book.warns(of) as f32 / fx.hz, delay, "{key}");
        assert!(fx.book.warned(of), "{key}");
        let seen = frames(&mut fx, of, radius, delay, 2.0);
        let (soon, third) = (&seen[10], &seen[21]);
        let far = |v: &FxVertex| (Vec3::from(v.pos) - AT).truncate();
        for part in 0..12 {
            let here = |v: &&FxVertex| {
                let (d, turn) = (far(v).length(), far(v).to_angle().to_degrees());
                let turn = turn.rem_euclid(360.0);
                (turn / 30.0) as usize == part && (0.9..=1.12).contains(&(d / radius))
            };
            assert!(soon.iter().filter(here).count() >= 12, "{key}: {part}");
        }
        let within = |v: &&FxVertex| far(v).length() < 0.85 * radius;
        assert!(soon.iter().filter(within).count() * 2 < soon.len(), "{key}");
        let high = third.iter().map(|v| v.pos[2] - AT.z).fold(0.0, f32::max);
        assert!(high > 18.0, "{key}: {high}");
        let most = soon.iter().map(|v| far(v).length()).fold(0.0, f32::max);
        assert!(most < radius + 22.0, "{key}: {most}");
    }
}

/// The blow is drawn when the row says it strikes, once, though the zone's word that the area
/// is gone comes a quarter of a second behind: the warning is gone in that frame.
#[test]
fn a_blast_strikes_at_its_delay() {
    let (mut fx, pack) = content();
    let of = row(&pack, "quake");
    let ends = |fx: &Effects| {
        let end = fx.book.find(of, Beat::Ends, Maker::Verb(AREA));
        let made = fx.moments.iter().flatten();
        made.filter(|m| Some(m.look) == end).count()
    };
    let mut last = 0;
    for n in 0..120 {
        let t = n as f32 / HZ;
        let mut mesh = FxMesh::default();
        fx.begin(1.0 / HZ);
        if t < 1.55 {
            fx.area(1, (AT, 0.0), 150.0, None, true, (of, None), &mut mesh);
        }
        let standing = mesh.verts.len();
        fx.end();
        let now = ends(&fx);
        if (0.05..1.28).contains(&t) {
            assert!(standing > 0 && now == 0, "{t}: {now}");
        } else if (1.32..2.0).contains(&t) {
            assert!(standing == 0 && now == 1, "{t}: {standing} {now}");
        }
        last = now;
    }
    assert_eq!(last, 1);
    // One the zone takes away early (its caster died) ends then, and is not struck again.
    let (mut fx, _) = content();
    frames(&mut fx, of, 150.0, 0.5, 0.1);
    assert_eq!(ends(&fx), 1);
}

/// Every row that lays an area has a look of its own: the common one is drawn only for an area
/// whose maker the client has not seen act.
#[test]
fn no_row_draws_the_common_area() {
    let (fx, pack) = content();
    let common = fx.book.find(Of::Unknown, Beat::Stands, Maker::Verb(AREA));
    assert!(common.is_some());
    let mut lay = 0;
    for def in &pack.abilities {
        let of = row(&pack, &def.key);
        if fx.book.warns(of) > 0 {
            lay += 1;
            let own = fx.book.find(of, Beat::Stands, Maker::Verb(AREA));
            assert_ne!(own, common, "{}", def.key);
        }
    }
    assert!(lay >= 2, "{lay}");
}

/// A body that leaps is drawn in the leap's clip from its first tick in the air, and lands in
/// it; a run, and what it does next, are its own.
#[test]
fn a_leap_is_drawn_in_its_own_clip_until_it_has_landed() {
    let (mut fx, pack) = content();
    let id = pack.find("leap").unwrap() + 1;
    let of = Of::acting(id);
    let mut told = Vec::new();
    for n in 0..80 {
        let up = (3..45).contains(&n);
        let anim = if up { anim::AIR } else { anim::IDLE };
        let feet = AT + Vec3::new(4.0 * n as f32, 0.0, if up { 30.0 } else { 0.0 });
        let f = Fighter {
            key: 7,
            feet,
            chest: 40.0,
            yaw: 0.0,
            anim,
            swing: None,
            side: Side::Foe,
            health: None,
        };
        let way = Way {
            carried: false,
            on_ground: !up,
            vel: Vec3::X * 250.0,
        };
        let mut mesh = FxMesh::default();
        fx.begin(1.0 / HZ);
        fx.fighter(&f, &mut mesh);
        if n == 1 {
            fx.seen_to_leap(7, of);
        }
        fx.moves(&f, way, &mut mesh);
        fx.end();
        told.push(fx.leaping(7, anim));
        assert_eq!(fx.leaping(7, anim::SWING), None, "a blow is its own");
    }
    assert_eq!(told[0], None);
    assert_eq!(told[20], Some((id, anim::AIR)));
    assert_eq!(told[50], Some((id, anim::RECOVER)));
    assert_eq!(told[79], None);
}

/// A stone and a billow are drawn by the recipes, and no more of them than they say.
#[test]
fn the_rubble_is_in_the_blasts() {
    let (fx, pack) = content();
    let all = layers(&fx, row(&pack, "quake"));
    for each in [Each::Stone, Each::Billow] {
        assert!(all.iter().any(|l| l.each == each), "{each:?}");
    }
}
