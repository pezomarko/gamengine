use gm_core::collide::BoxWorld;
use gm_core::sim::yaw_toward;
use gm_core::vocab::Status;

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

/// The director, 2026-12-27, of Frost Breath: "say you stay 4m right of the target in classic
/// mode and face forward ... your character runs 4m left towards target ... Expected outcome
/// was, turn towards target, if in range, cast it." The camera looks 90 degrees past him.
#[test]
fn a_cone_is_breathed_from_where_one_stands_and_walked_to_only_from_beyond_it() {
    let floor = BoxWorld::floor();
    for skill in ["chill_wave", "flame_burst", "static", "gust"] {
        for alone in [false, true] {
            for (far, walks) in [(128.0, false), (185.0, false), (300.0, true)] {
                let what = format!("{skill} from {far}, alone {alone}");
                let mut a = Alone::new(&floor, skill);
                a.rpg.only_keys(alone);
                a.runs(0.2);
                let foe = way(CAMERA + 90.0) * far;
                let foe = a.foe(foe.x, foe.y);
                a.rpg.target = Some(foe);
                let (from, whole) = (a.at(), health(&a, foe));
                a.astray = 0.0;
                a.rpg.key(KEY);
                let f = a.step();
                assert_eq!(f.ability == 0, walks, "{what}: pressed at once or not");
                for _ in 0..60 {
                    if a.begun() {
                        break;
                    }
                    a.step();
                }
                assert!(a.begun(), "{what}: cast");
                let there = a.zone.player(foe).unwrap().mover.mv.origin;
                let p = a.zone.player(a.me).unwrap();
                assert!(off(p.mover.yaw, yaw_toward(a.at(), there)) < 0.5, "{what}");
                let gone = (a.at() - from).truncate().length();
                let left = (there - a.at()).truncate().length();
                if walks {
                    assert!((140.0..=210.0).contains(&left), "{what}: {left} left");
                } else {
                    assert!(gone < 0.5, "{what}: walked {gone}");
                }
                a.runs(0.8);
                assert!(health(&a, foe) < whole, "{what}: struck");
                assert!(a.astray < 0.01, "{what}: {} astray", a.astray);
            }
        }
    }
}

/// The director, 2026-12-28: "dummy number 2 is selected, from my same position, so target
/// is behind the first target, that fully disengages character facing target when using the
/// skill". The Yard's dummies stand 96 apart in a row to his left; from 224 he walks in, from
/// 186 he stands, and either way he breathes at the second.
#[test]
fn a_cone_goes_at_the_one_picked_behind_another() {
    let floor = BoxWorld::floor();
    let left = way(CAMERA + 90.0);
    for skill in ["chill_wave", "flame_burst"] {
        for (far, walks) in [(186.0, false), (224.0, true)] {
            let what = format!("{skill} from {far}");
            let mut a = Alone::new(&floor, skill);
            a.rpg.only_keys(false);
            a.runs(0.2);
            let [_, second] = [far - 96.0, far].map(|d| a.foe(left.x * d, left.y * d));
            a.rpg.target = Some(second);
            let whole = health(&a, second);
            a.rpg.key(KEY);
            assert_eq!(
                a.step().ability == 0,
                walks,
                "{what}: pressed at once or not"
            );
            for _ in 0..60 {
                if a.begun() {
                    break;
                }
                a.step();
            }
            assert!(a.begun(), "{what}: cast");
            let there = a.zone.player(second).unwrap().mover.mv.origin;
            let yaw = a.zone.player(a.me).unwrap().mover.yaw;
            assert!(off(yaw, yaw_toward(a.at(), there)) < 0.5, "{what}: {yaw}");
            a.runs(0.8);
            assert!(health(&a, second) < whole, "{what}: struck");
        }
    }
}

/// Ground Slam (2026-12-28: "make the epicenter around the point where weapon hits the
/// ground"): with nobody picked it asks for no click and goes off at once the way the body
/// faces, with the mouse and by the keys alone, on who stands before it and not on who
/// stands behind it; with somebody picked beside the body it turns to them where it stands,
/// and from four metres off it walks up first.
#[test]
fn what_is_brought_down_before_the_body_goes_at_the_one_picked_or_at_once() {
    let floor = BoxWorld::floor();
    let skill = "slam";
    for alone in [false, true] {
        let mut a = Alone::new(&floor, skill);
        a.rpg.only_keys(alone);
        a.runs(0.2);
        let (from, faces) = (a.at(), a.hands.faces);
        let ahead = way(faces);
        let foes = [48.0, -40.0].map(|d| a.foe(ahead.x * d, ahead.y * d));
        a.rpg.target = None;
        let whole = foes.map(|id| health(&a, id));
        a.rpg.key(KEY);
        assert_eq!(a.rpg.waits(), None, "alone {alone}: asks for a click");
        let f = a.step();
        assert_eq!(
            (f.ability, f.forward, f.side),
            (1, 0.0, 0.0),
            "alone {alone}"
        );
        a.runs(1.0);
        assert!((a.at() - from).length() < 0.5, "alone {alone}: walked");
        assert!(health(&a, foes[0]) < whole[0], "alone {alone}: struck");
        assert_eq!(health(&a, foes[1]), whole[1], "alone {alone}: behind it");
    }
    let left = way(CAMERA + 90.0);
    for (far, walks) in [(70.0, false), (128.0, true)] {
        let mut a = Alone::new(&floor, skill);
        a.rpg.only_keys(false);
        a.runs(0.2);
        let foe = a.foe(left.x * far, left.y * far);
        a.rpg.target = Some(foe);
        let (from, whole) = (a.at(), health(&a, foe));
        a.rpg.key(KEY);
        assert_eq!(
            a.step().ability == 0,
            walks,
            "{far}: pressed at once or not"
        );
        a.runs(1.4);
        assert!(health(&a, foe) < whole, "{far}: struck");
        assert_eq!((a.at() - from).length() > 8.0, walks, "{far}: walked");
    }
}

/// Earthshaker (2026-12-28) is the same with a wide round: nobody picked, at once and where it
/// stands, on who is near all round it; one picked within 244, turned to and struck from
/// there, and walked up to only from farther.
#[test]
fn the_earthshaker_goes_off_at_once_or_walks_until_the_picked_one_is_in_it() {
    let floor = BoxWorld::floor();
    let mut a = Alone::new(&floor, "earthshaker");
    a.runs(0.2);
    let (from, ahead) = (a.at(), way(a.hands.faces));
    let foes = [60.0, -80.0].map(|d| a.foe(ahead.x * d, ahead.y * d));
    a.rpg.target = None;
    let whole = foes.map(|id| health(&a, id));
    a.rpg.key(KEY);
    assert_eq!(a.rpg.waits(), None, "asks for a click");
    assert_eq!(a.step().ability, 1, "at once");
    a.runs(1.0);
    assert!((a.at() - from).length() < 0.5, "walked");
    assert!(foes.iter().zip(whole).all(|(id, w)| health(&a, *id) < w));
    let left = way(CAMERA + 90.0);
    for (far, walks) in [(180.0, false), (320.0, true)] {
        let mut a = Alone::new(&floor, "earthshaker");
        a.runs(0.2);
        let foe = a.foe(left.x * far, left.y * far);
        a.rpg.target = Some(foe);
        let (from, whole) = (a.at(), health(&a, foe));
        a.rpg.key(KEY);
        assert_eq!(a.step().ability == 0, walks, "{far}: at once or not");
        a.runs(2.0);
        assert!(health(&a, foe) < whole, "{far}: struck");
        assert_eq!((a.at() - from).length() > 8.0, walks, "{far}: walked");
    }
}

/// The director, 2026-12-28, of Thorn Ring and what is like it: "as this is self targeted, we
/// don't actually need target selected nor someone to be in range, just bam, around self". With
/// nobody picked, with one picked far off, with and without the mouse: at once, where he
/// stands, no step and no turn; it strikes who is near and leaves the one picked alone.
#[test]
fn what_goes_off_round_the_body_goes_off_where_it_stands_whoever_is_picked() {
    let floor = BoxWorld::floor();
    for skill in ["briar_burst", "stomp", "frost_nova"] {
        for (alone, picked) in [(false, false), (false, true), (true, false), (true, true)] {
            let what = format!("{skill}, alone {alone}, picked {picked}");
            let mut a = Alone::new(&floor, skill);
            a.rpg.only_keys(alone);
            a.runs(0.2);
            let beside = a.foe(0.0, 60.0);
            let far = a.foe(-500.0, 0.0);
            a.rpg.target = picked.then_some(far);
            let (from, faces) = (a.at(), a.hands.faces);
            let whole = [beside, far].map(|id| health(&a, id));
            a.astray = 0.0;
            a.rpg.key(KEY);
            assert_eq!(a.rpg.waits(), None, "{what}: asks for a click");
            let f = a.step();
            assert_eq!((f.ability, f.forward, f.side), (1, 0.0, 0.0), "{what}");
            assert!(a.begun(), "{what}: at once");
            assert_eq!((a.rpg.act, a.rpg.cast), (None, None), "{what}: waits");
            for _ in 0..a.zone.rate.hz() {
                a.step();
                let p = a.zone.player(a.me).unwrap();
                if p.mover.script.is_some() {
                    assert!(off(p.mover.yaw, faces) < 0.5, "{what}: turned");
                }
            }
            assert!((a.at() - from).length() < 0.5, "{what}: walked");
            assert!(health(&a, beside) < whole[0], "{what}: struck");
            assert_eq!(health(&a, far), whole[1], "{what}");
            assert_eq!(a.rpg.target, picked.then_some(far), "{what}");
            assert!(a.astray < 0.01, "{what}: {} astray", a.astray);
        }
    }
}

/// The director, 2026-12-28: "Let's also make quickening as self target", and Will of Steel. What
/// lands on the caster alone goes off at the press: no click is waited for or asked for (not for
/// one frame), no step, no turn, whoever is picked, with and without the mouse.
/// VOCABULARY.md 6.1, "at a place on the ground": Briar Patch and Healing Spring go under the
/// one who is picked, walked up to where he is out of range, and wait for a click with nobody
/// picked. The spring is for the own side: with a foe picked it waits for the click too, and
/// the foe stays picked.
#[test]
fn a_patch_goes_under_the_one_picked_and_a_spring_not_under_a_foe() {
    let floor = BoxWorld::floor();
    let lands = |a: &mut Alone| {
        (0..200).find_map(|_| {
            a.step();
            a.zone.areas().first().map(|area| area.origin)
        })
    };
    for (skill, friend, far, goes) in [
        ("briar", false, 300.0, true),
        ("briar", false, 700.0, true),
        ("sanctuary", true, 300.0, true),
        ("sanctuary", true, 700.0, true),
        ("sanctuary", false, 300.0, false),
    ] {
        let what = format!("{skill}, a friend {friend}, {far} away");
        let mut a = Alone::new(&floor, skill);
        a.rpg.only_keys(false);
        let id = match friend {
            true => a.friend(far, 0.0, 0.5),
            false => a.foe(far, 0.0),
        };
        a.rpg.target = Some(id);
        a.rpg.key(KEY);
        let there = lands(&mut a);
        assert_eq!(there.is_some(), goes, "{what}: {there:?}");
        assert_eq!(a.rpg.waits(), (!goes).then_some(KEY), "{what}");
        assert_eq!(a.rpg.target, Some(id), "{what}");
        if let Some(at) = there {
            assert!((at.x - far).abs() < 3.0, "{what}: {at}");
            assert_eq!(a.at().x > 30.0, far > 500.0, "{what}: {}", a.at());
        }
    }
    for skill in ["briar", "sanctuary"] {
        let mut a = Alone::new(&floor, skill);
        a.rpg.only_keys(false);
        a.rpg.key(KEY);
        assert_eq!(lands(&mut a), None, "{skill}");
        assert_eq!(a.rpg.waits(), Some(KEY), "{skill}");
    }
}

#[test]
fn what_lands_on_himself_alone_goes_off_at_the_press_whoever_is_picked() {
    let floor = BoxWorld::floor();
    let on_him = [
        ("haste", Status::Haste),
        ("will_of_steel", Status::Fortify),
        ("fortify", Status::Fortify),
        ("primal_rage", Status::Fury),
        ("slip", Status::Stealth),
        ("vanish", Status::Stealth),
    ];
    for (skill, status) in on_him {
        for (alone, picked) in [(false, false), (false, true), (true, false), (true, true)] {
            let what = format!("{skill}, alone {alone}, picked {picked}");
            let mut a = Alone::new(&floor, skill);
            a.rpg.only_keys(alone);
            a.runs(0.2);
            let far = a.foe(-500.0, 0.0);
            a.rpg.target = picked.then_some(far);
            let from = a.at();
            let yaw = a.zone.player(a.me).unwrap().mover.yaw;
            a.astray = 0.0;
            a.rpg.key(KEY);
            assert_eq!(a.rpg.waits(), None, "{what}: asks for a click");
            let f = a.step();
            assert_eq!((f.ability, f.forward, f.side), (1, 0.0, 0.0), "{what}");
            assert_eq!((a.rpg.act, a.rpg.cast), (None, None), "{what}: waits");
            // (Primal Rage is a stance taken: it lands 300 ms after the press.)
            for _ in 0..if skill == "primal_rage" { 24 } else { 4 } {
                a.step();
            }
            let p = a.zone.player(a.me).unwrap();
            assert!(p.mover.statuses.has(status), "{what}: is on him");
            assert!(off(p.mover.yaw, yaw) < 0.5, "{what}: turned");
            assert!((a.at() - from).length() < 0.5, "{what}: walked");
            assert_eq!(a.rpg.target, picked.then_some(far), "{what}");
            assert!(a.astray < 0.01, "{what}: {} astray", a.astray);
        }
    }
}

/// Dash, Leap and Blink (2026-12-31) go at the press, with and without the mouse, whoever is
/// picked: no wait for a click, no turn, no step before it. With no click on the ground they go
/// the way the body faces (toward one: place_tests.rs).
#[test]
fn what_takes_the_body_somewhere_goes_at_the_press_the_way_it_faces() {
    let floor = BoxWorld::floor();
    let picks = [(false, false), (false, true), (true, false), (true, true)];
    let skills = [("dash", 90.0), ("leap", 90.0), ("blink", 200.0)];
    for ((skill, least), (alone, picked)) in
        (skills.into_iter()).flat_map(|s| picks.map(|p| (s, p)))
    {
        let what = format!("{skill}, alone {alone}, picked {picked}");
        let mut a = Alone::new(&floor, skill);
        a.rpg.only_keys(alone);
        a.runs(0.2);
        let far = a.foe(-500.0, 300.0);
        a.rpg.target = picked.then_some(far);
        let (from, faces) = (a.at(), a.hands.faces);
        a.rpg.key(KEY);
        assert_eq!(a.rpg.waits(), None, "{what}: asks for a click");
        assert_eq!(a.step().ability, 1, "{what}: at once");
        a.runs(0.3);
        let gone = (a.at() - from).truncate();
        let ahead = gone.dot(way(faces).truncate());
        assert!(
            ahead > least && (gone.length() - ahead) < 2.0,
            "{what}: {gone}"
        );
        assert_eq!(a.rpg.target, picked.then_some(far), "{what}");
    }
}

#[test]
fn a_mend_goes_to_the_friend_picked_and_is_else_his_own() {
    let floor = BoxWorld::floor();
    let regen = |a: &Alone, id: u32| {
        let p = a.zone.player(id).unwrap();
        p.mover.statuses.has(Status::Regen)
    };
    // How far the friend stands who is picked, and whether he walks up to them.
    for (far, walks) in [(400.0, false), (1500.0, true)] {
        let mut a = Alone::new(&floor, "mend");
        a.rpg.only_keys(false);
        let friend = a.friend(far, 0.0, 0.5);
        // (A foe in between takes nothing of it, and does not stop it.)
        let foe = a.foe(far - 150.0, 0.0);
        a.rpg.target = Some(friend);
        a.rpg.key(KEY);
        for _ in 0..600 {
            a.step();
            if regen(&a, friend) {
                break;
            }
        }
        assert!(regen(&a, friend), "a friend at {far}");
        assert!(!regen(&a, a.me) && !regen(&a, foe), "a friend at {far}");
        assert_eq!(a.at().x > 30.0, walks, "a friend at {far}: {}", a.at());
        assert_eq!(a.rpg.target, Some(friend));
    }
    for picked in [false, true] {
        let mut a = Alone::new(&floor, "mend");
        a.rpg.only_keys(false);
        a.friend(200.0, 0.0, 0.5);
        let foe = a.foe(-200.0, 0.0);
        a.rpg.target = picked.then_some(foe);
        let yaw = a.zone.player(a.me).unwrap().mover.yaw;
        a.rpg.key(KEY);
        assert_eq!(
            a.rpg.waits(),
            None,
            "a foe picked {picked}: asks for a click"
        );
        a.runs(0.5);
        assert!(regen(&a, a.me), "a foe picked {picked}: his own");
        assert!(
            a.zone
                .players()
                .filter(|p| p.id != a.me)
                .all(|p| !regen(&a, p.id))
        );
        let p = a.zone.player(a.me).unwrap();
        assert!(off(p.mover.yaw, yaw) < 0.5, "a foe picked {picked}: turned");
        assert!(
            a.at().truncate().length() < 1.0,
            "a foe picked {picked}: walked"
        );
    }
}
