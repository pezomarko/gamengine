use gm_core::collide::BoxWorld;
use gm_core::sim::yaw_toward;

use super::Act;
use super::alone_tests::{Alone, CAMERA, KEY, off, way};

const TOWARD: ((f32, f32), f32) = ((1.0, 0.0), CAMERA);
const AWAY: ((f32, f32), f32) = ((-1.0, 0.0), CAMERA + 180.0);
const ACROSS: ((f32, f32), f32) = ((0.0, 1.0), CAMERA - 90.0);

fn health(a: &Alone, id: u32) -> i32 {
    a.zone.player(id).unwrap().health
}

#[test]
fn a_key_pressed_on_the_run_strikes_whom_it_reaches() {
    let floor = BoxWorld::floor();
    for (skill, near, far) in [("overhead", 60.0, 200.0), ("firebolt", 400.0, 900.0)] {
        for ((axes, goes), alone) in [TOWARD, AWAY, ACROSS]
            .into_iter()
            .flat_map(|run| [(run, false), (run, true)])
        {
            for picked in [true, false] {
                if !picked && !alone {
                    continue;
                }
                let what = format!("{skill} {axes:?}, alone {alone}, picked {picked}");
                let mut a = Alone::new(&floor, skill);
                a.rpg.only_keys(alone);
                a.runs(0.2);
                let foe = way(CAMERA) * near;
                let foe = a.foe(foe.x, foe.y);
                a.rpg.target = picked.then_some(foe);
                (a.hands.axes, a.astray) = (axes, 0.0);
                let (from, whole) = (a.at(), health(&a, foe));
                a.rpg.key(KEY);
                let f = a.step();
                assert_eq!((f.ability, f.target), (1, foe), "{what}");
                assert!(a.begun(), "{what}");
                let p = a.zone.player(a.me).unwrap();
                let at_foe = yaw_toward(a.at(), a.zone.player(foe).unwrap().mover.mv.origin);
                assert!(off(p.mover.yaw, at_foe) < 3.0, "{what}: turned to them");
                a.runs(0.3);
                let to = yaw_toward(from, a.at());
                let gone = (a.at() - from).length();
                if axes != TOWARD.0 {
                    assert!(gone > 10.0 && off(to, goes) < 3.0, "{what}: {to}, {gone}");
                }
                a.runs(0.7);
                if skill == "firebolt" || axes == TOWARD.0 {
                    assert!(health(&a, foe) < whole, "{what}: struck");
                }
                assert!(
                    a.astray < 0.01,
                    "{what}: {} beside the prediction",
                    a.astray
                );
                assert_eq!(a.rpg.act, None, "{what}: once");

                let mut a = Alone::new(&floor, skill);
                a.rpg.only_keys(alone);
                let foe = way(CAMERA) * far;
                let foe = a.foe(foe.x, foe.y);
                a.rpg.target = picked.then_some(foe);
                a.hands.axes = axes;
                a.rpg.key(KEY);
                let f = a.step();
                assert_eq!((f.ability, a.rpg.act), (0, None), "{what}: too far");
                let walks = (f.forward - axes.0).abs() + (f.side - axes.1).abs();
                assert!(walks < 0.01, "{what}: goes on walking");
                assert!(!a.begun());
            }
        }
    }
}

#[test]
fn a_press_on_the_run_waits_for_the_blow_and_a_fight_is_one_blow() {
    let floor = BoxWorld::floor();
    for keeps_on in [false, true] {
        let mut a = Alone::new(&floor, "overhead");
        a.rpg.only_keys(false);
        a.rpg.keep_on(keeps_on);
        a.runs(0.2);
        let foe = a.foe(40.0, 0.0);
        a.rpg.target = Some(foe);
        a.rpg.key(KEY);
        a.step();
        assert!(a.begun());
        a.hands.axes = (1.0, 0.0);
        a.rpg.key(Act::Primary);
        a.step();
        assert_eq!(a.rpg.act, Some((Act::Primary, foe)), "it waits");
        assert!(!a.rpg.fights());
        let slot = |a: &Alone| a.zone.player(a.me).unwrap().mover.script.map(|s| s.started);
        let mut begun = vec![slot(&a)];
        for _ in 0..80 {
            a.step();
            if a.begun() && !begun.contains(&slot(&a)) {
                begun.push(slot(&a));
            }
        }
        assert_eq!(
            begun.len(),
            2,
            "keeps on {keeps_on}: the skill and one blow"
        );
        assert_eq!(a.rpg.act, None);
    }
}
