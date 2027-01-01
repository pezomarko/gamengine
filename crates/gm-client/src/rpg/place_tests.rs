use glam::Vec3;
use gm_core::collide::BoxWorld;
use gm_core::sim::yaw_toward;
use gm_core::trace::{CollisionWorld, Hull, Trace};

use super::alone_tests::{Alone, CAMERA, KEY, laid_by_a_click, off};

const PLACED: [&str; 3] = ["quake", "sanctuary", "briar"];

struct Slope(f32);

impl Slope {
    fn up(&self) -> Vec3 {
        let (sin, cos) = self.0.to_radians().sin_cos();
        Vec3::new(-sin, 0.0, cos)
    }

    fn floor(&self, x: f32) -> Vec3 {
        Vec3::new(x, 0.0, x * self.0.to_radians().tan())
    }
}

impl CollisionWorld for Slope {
    fn trace(&self, hull: Hull, start: Vec3, end: Vec3) -> Trace {
        let up = self.up();
        let corner = Vec3::select(up.cmpge(Vec3::ZERO), hull.mins(), hull.maxs());
        let (from, to) = ((start + corner).dot(up), (end + corner).dot(up));
        let mut tr = Trace::clear(start, end);
        if from < 0.0 {
            (tr.start_solid, tr.fraction, tr.end) = (true, 0.0, start);
        } else if to < 0.0 {
            tr.fraction = ((from - 0.03) / (from - to)).max(0.0);
            tr.end = start.lerp(end, tr.fraction);
            tr.plane_normal = up;
        }
        tr
    }
}

fn click(a: &mut Alone, world: &dyn CollisionWorld, at: Vec3) {
    a.rpg.only_keys(false);
    a.rpg.key(KEY);
    let from = at + Vec3::new(-300.0, 40.0, 260.0);
    a.rpg.press_on(world, from, (at - from).normalize(), None);
}

fn lands(a: &mut Alone, secs: u32) -> Option<Vec3> {
    (0..secs * a.zone.rate.hz()).find_map(|_| {
        a.step();
        a.zone.areas().first().map(|area| area.origin)
    })
}

#[test]
fn what_is_placed_by_a_click_lands_on_it() {
    let floor = BoxWorld::floor();
    let mut up = BoxWorld::floor();
    up.push(Vec3::new(60.0, -500.0, 0.0), Vec3::new(3000.0, 500.0, 16.0));
    let mut down = BoxWorld::floor();
    down.push(Vec3::new(-500.0, -500.0, 0.0), Vec3::new(20.0, 500.0, 16.0));
    let (hill, dale) = (Slope(12.0), Slope(-12.0));
    let level = |x: f32| Vec3::new(x, 0.0, 0.0);
    type Case<'a> = (
        &'a str,
        &'a dyn CollisionWorld,
        f32,
        &'a dyn Fn(f32) -> Vec3,
    );
    let cases: [Case; 5] = [
        ("level", &floor, 24.0, &level),
        ("a step up", &up, 24.0, &|x| level(x) + Vec3::Z * 16.0),
        ("a step down", &down, 40.0, &level),
        ("uphill", &hill, 32.0, &|x| hill.floor(x)),
        ("downhill", &dale, 32.0, &|x| dale.floor(x)),
    ];
    for (what, world, high, at) in cases {
        for skill in PLACED {
            for x in [100.0, 200.0, 300.0, 400.0, 900.0] {
                let mut a = Alone::standing(world, skill, Vec3::new(0.0, 0.0, high));
                a.runs(0.3);
                click(&mut a, world, at(x));
                let there = lands(&mut a, 8).unwrap_or_else(|| panic!("{what}, {skill}, {x}"));
                let beside = (there - at(x)).length();
                assert!(beside < 16.0, "{what}, {skill}: {there} for {}", at(x));
                let walked = a.at().x > 30.0;
                assert_eq!(walked, x > 800.0, "{what}, {skill}, {x}: {}", a.at());
            }
        }
    }
}

/// The director, 2027-01-01, of Healing Spring with the training dummy picked: "instead of
/// selected cast point, it stills casts at the target". A point that was clicked is where it
/// lands, whoever is picked, and he stays picked; what is asked at the one picked, with no
/// click, goes under him as before.
#[test]
fn a_clicked_point_is_where_it_lands_whoever_is_picked() {
    let floor = BoxWorld::floor();
    let (point, aside) = (Vec3::new(300.0, 0.0, 0.0), Vec3::new(200.0, 250.0, 0.0));
    let skills = laid_by_a_click();
    for known in PLACED {
        assert!(skills.iter().any(|s| s == known), "{known}: {skills:?}");
    }
    let mut astray = Vec::new();
    for skill in &skills {
        for who in ["nobody", "a foe", "a friend"] {
            let mut a = Alone::new(&floor, skill);
            a.rpg.only_keys(false);
            let picked = match who {
                "a foe" => Some(a.foe(aside.x, aside.y)),
                "a friend" => Some(a.friend(aside.x, aside.y, 0.5)),
                _ => None,
            };
            a.rpg.wait_for_click(KEY);
            a.rpg.target = picked;
            a.step();
            let from = point + Vec3::new(-300.0, 40.0, 260.0);
            a.rpg
                .press_on(&floor, from, (point - from).normalize(), None);
            let there = lands(&mut a, 8).unwrap_or_else(|| panic!("{skill}, {who}"));
            if (there - point).length() >= 16.0 {
                astray.push(format!("{skill}, {who} picked: {there}"));
            }
            assert_eq!(a.rpg.target, picked, "{skill}, {who}");
        }
    }
    assert!(astray.is_empty(), "not at {point}: {astray:#?}");
    // As he did it: the key with a foe picked asks for the click.
    let mut a = Alone::new(&floor, "sanctuary");
    a.rpg.only_keys(false);
    a.rpg.target = Some(a.foe(aside.x, aside.y));
    a.rpg.key(KEY);
    a.step();
    assert_eq!(a.rpg.waits(), Some(KEY));
    let from = point + Vec3::new(-300.0, 40.0, 260.0);
    a.rpg
        .press_on(&floor, from, (point - from).normalize(), None);
    let there = lands(&mut a, 8).expect("the spring");
    assert!((there - point).length() < 16.0, "the spring: {there}");
    // No click: under the one who is picked.
    let mut a = Alone::new(&floor, "briar");
    a.rpg.only_keys(false);
    a.rpg.target = Some(a.foe(aside.x, aside.y));
    a.rpg.key(KEY);
    let there = lands(&mut a, 8).expect("the patch");
    assert!((there - aside).length() < 3.0, "the patch: {there}");
}

#[test]
fn what_stands_between_still_stops_it() {
    let mut fence = BoxWorld::floor();
    fence.push(Vec3::new(150.0, -500.0, 0.0), Vec3::new(158.0, 500.0, 40.0));
    let floor = BoxWorld::floor();
    let (at, start) = (Vec3::new(300.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 24.0));
    for skill in PLACED {
        let mut a = Alone::standing(&fence, skill, start);
        click(&mut a, &fence, at);
        let there = lands(&mut a, 3).expect(skill);
        assert!((130.0..150.0).contains(&there.x), "{skill}: {there}");
        let mut a = Alone::standing(&floor, skill, start);
        a.foe(150.0, 0.0);
        click(&mut a, &floor, at);
        let there = lands(&mut a, 3).expect(skill);
        assert!((there.x - 150.0).abs() < 2.0, "{skill}: {there}");
    }
}

#[test]
fn a_bolt_placed_on_the_ground_goes_over_the_click() {
    let floor = BoxWorld::floor();
    for x in [100.0, 300.0] {
        let mut a = Alone::standing(&floor, "firebolt", Vec3::new(0.0, 0.0, 24.0));
        click(&mut a, &floor, Vec3::new(x, 0.0, 0.0));
        let (from, dir) = (0..40)
            .find_map(|_| {
                a.step();
                a.zone
                    .projectiles()
                    .first()
                    .map(|bolt| (bolt.pos, bolt.vel))
            })
            .expect("a bolt");
        let over = from.z + dir.z * (x - from.x) / dir.x;
        assert!((15.0..40.0).contains(&over), "{over} over the click at {x}");
    }
}

#[test]
fn the_keys_walk_about_the_camera_while_a_placed_cast_runs() {
    let floor = BoxWorld::floor();
    for skill in PLACED {
        let mut a = Alone::standing(&floor, skill, Vec3::new(0.0, 0.0, 24.0));
        a.runs(0.2);
        click(&mut a, &floor, Vec3::new(0.0, 300.0, 0.0));
        a.step();
        let from = a.at();
        a.hands.axes = (1.0, 0.0);
        let runs = |a: &Alone| a.zone.player(a.me).unwrap().mover.script.is_some();
        while runs(&a) {
            a.step();
        }
        let to = yaw_toward(from, a.at());
        assert!((a.at() - from).length() > 5.0, "{skill}");
        assert!(off(to, CAMERA) < 3.0, "{skill}: {to}");
    }
}

#[test]
fn what_carries_the_body_goes_at_once_toward_a_far_click() {
    let floor = BoxWorld::floor();
    // The click comes with the key, or it is where the body walks to as the key is pressed.
    for (skill, walks) in ["dash", "leap", "blink"]
        .into_iter()
        .flat_map(|s| [(s, false), (s, true)])
    {
        let what = format!("{skill}, on its way there {walks}");
        let mut a = Alone::new(&floor, skill);
        a.runs(0.2);
        let from = a.at();
        let to = from + Vec3::new(500.0, 0.0, 0.0);
        if walks {
            a.rpg.only_keys(false);
            let eye = to + Vec3::new(-300.0, 40.0, 260.0);
            a.rpg.press_on(&floor, eye, (to - eye).normalize(), None);
            a.rpg.key(KEY);
        } else {
            click(&mut a, &floor, to);
        }
        let f = a.step();
        assert_eq!((f.ability, a.rpg.placed), (1, None), "{what}");
        assert_eq!(a.rpg.waits(), None, "{what}");
        a.runs(0.3);
        let gone = a.at() - from;
        assert!(gone.x > 90.0 && gone.y.abs() < 6.0, "{what}: {gone}");
    }
}

#[test]
fn a_charge_runs_at_the_one_picked_from_as_far_as_it_carries() {
    let floor = BoxWorld::floor();
    let mut a = Alone::new(&floor, "charge");
    a.runs(0.2);
    let from = a.at();
    let foe = a.foe(from.x + 150.0, from.y + 150.0);
    a.rpg.target = Some(foe);
    a.rpg.key(KEY);
    let f = a.step();
    assert_eq!(f.ability, 1, "it does not walk there first");
    a.runs(0.5);
    let to = yaw_toward(from, a.at());
    assert!(off(to, 45.0) < 6.0, "toward the foe: {to}");
    let foe = a.zone.player(foe).unwrap();
    assert!(foe.health < foe.sheet.derived.health, "and strikes them");
}
