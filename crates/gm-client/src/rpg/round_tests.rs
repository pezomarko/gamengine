use glam::Vec3;
use gm_core::collide::BoxWorld;

use super::Word;
use super::alone_tests::{Alone, CAMERA, KEY, way};

fn picked<'w>(world: &'w BoxWorld, target: Vec3, between: &[Vec3]) -> Alone<'w> {
    let mut a = Alone::new(world, "overhead");
    a.rpg.only_keys(false);
    a.runs(0.2);
    let target = a.foe(target.x, target.y);
    for at in between {
        a.foe(at.x, at.y);
    }
    a.rpg.target = Some(target);
    a
}

fn secs_until(a: &mut Alone, most: u32, done: impl Fn(&Alone) -> bool) -> Option<f32> {
    let hz = a.zone.rate.hz();
    (0..most * hz).find_map(|n| {
        a.step();
        done(a).then_some(n as f32 / hz as f32)
    })
}

#[test]
fn a_body_in_the_way_is_walked_round_wherever_the_camera_looks() {
    let floor = BoxWorld::floor();
    for turn in [0.0, 90.0, 180.0, 270.0] {
        for (beside, on_land) in [(0.0, false), (0.0, true), (24.0, false)] {
            let goes = CAMERA + turn;
            let between = way(goes) * 200.0 + way(goes + 90.0) * beside;
            let mut a = picked(&floor, way(goes) * 400.0, &[between]);
            a.rpg.on_land = on_land;
            a.rpg.key(KEY);
            let took = secs_until(&mut a, 10, |a| a.begun());
            assert!(
                took.is_some_and(|secs| secs < 2.0),
                "the camera off by {turn}, {beside} beside, on a land {on_land}: {took:?}"
            );
            assert!(a.words.is_empty());
        }
    }
}

#[test]
fn a_walk_goes_round_as_well_and_past_a_wall_on_the_open_side() {
    let mut walled = BoxWorld::floor();
    walled.push(Vec3::new(100.0, 20.0, 0.0), Vec3::new(300.0, 40.0, 200.0));
    for goal in [Vec3::new(400.0, 0.0, 24.0), Vec3::new(400.0, -8.0, 24.0)] {
        let mut a = picked(&walled, way(180.0) * 900.0, &[Vec3::new(200.0, 0.0, 24.0)]);
        a.rpg.walk = Some(goal);
        let took = secs_until(&mut a, 10, |a| a.rpg.walk.is_none());
        assert!(took.is_some_and(|secs| secs < 2.5), "{goal}: {took:?}");
        assert!((a.at() - goal).truncate().length() < 48.0, "{}", a.at());
        assert!(a.words.is_empty());
    }
}

#[test]
fn a_way_that_somebody_fills_is_given_up_with_a_word() {
    let mut door = BoxWorld::floor();
    door.push(
        Vec3::new(200.0, -600.0, 0.0),
        Vec3::new(232.0, -32.0, 200.0),
    );
    door.push(Vec3::new(200.0, 32.0, 0.0), Vec3::new(232.0, 600.0, 200.0));
    let behind = Vec3::new(500.0, 0.0, 24.0);
    let orders: [fn(&mut Alone); 2] = [
        |a| a.rpg.key(KEY),
        |a| a.rpg.walk = Some(Vec3::new(400.0, 0.0, 24.0)),
    ];
    for order in orders {
        let mut a = picked(&door, behind, &[Vec3::new(216.0, 0.0, 24.0)]);
        order(&mut a);
        let took = secs_until(&mut a, 12, |a| !a.words.is_empty());
        assert!(
            took.is_some_and(|secs| (4.0..8.0).contains(&secs)),
            "{took:?}"
        );
        assert_eq!((a.rpg.act, a.rpg.walk), (None, None));
        let at = a.at();
        a.runs(2.0);
        assert!((a.at() - at).length() < 16.0 && !a.begun(), "it stands");
        assert_eq!(a.words, [Word::InTheWay]);
    }
}

#[test]
fn a_walk_onto_somebody_ends_beside_them() {
    let floor = BoxWorld::floor();
    let there = Vec3::new(200.0, 0.0, 24.0);
    let mut a = picked(&floor, way(180.0) * 900.0, &[there]);
    a.rpg.walk = Some(there);
    a.runs(8.0);
    assert_eq!(
        (a.rpg.walk, a.words.as_slice()),
        (None, &[Word::InTheWay][..])
    );
    assert!((a.at() - there).truncate().length() < 64.0, "{}", a.at());
}

#[test]
fn ones_own_squad_is_walked_through_and_not_round() {
    let floor = BoxWorld::floor();
    let between = way(CAMERA) * 50.0;
    for (squad, keeps_on) in [(false, false), (true, false), (false, true), (true, true)] {
        let mut a = picked(&floor, way(CAMERA) * 400.0, &[between]);
        let id = a.zone.players().map(|p| p.id).max().unwrap();
        a.rpg.keep_on(keeps_on);
        a.rpg
            .know_sides(Vec::from_iter(squad.then_some(id)), Vec::new);
        a.rpg.key(KEY);
        let f = a.step();
        assert_eq!(f.side.abs() < 0.01, squad, "{} {keeps_on}", f.side);
        assert!(f.forward > 0.0);
    }
}

#[test]
fn the_squad_is_known_whatever_keep_striking_says_and_the_others_only_with_it() {
    let floor = BoxWorld::floor();
    let mut a = picked(&floor, way(CAMERA) * 400.0, &[]);
    for (keeps_on, squad, others) in [(false, 7, &[][..]), (true, 8, &[9]), (false, 6, &[])] {
        a.rpg.keep_on(keeps_on);
        a.rpg.know_sides(vec![squad], || vec![9]);
        assert_eq!(a.rpg.sides.squad, [squad], "{keeps_on}");
        assert_eq!(a.rpg.sides.others, others, "{keeps_on}");
    }
}
