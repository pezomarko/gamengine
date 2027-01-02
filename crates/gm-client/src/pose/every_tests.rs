//! Every body there is with every weapon's own guard, blow and stride: no hand turns over, the left
//! palm stays on the weapon, and what takes the weapon out of the bodies does (`gm_model::steady`,
//! `clear.rs`, `every.rs`).

use super::bodies::{CM, Drawn};
use super::clear::IN;
use super::desk::{Desk, Param, What};
use super::every::Worst;
use super::joints::Joint;
use super::plays::Kind;
use super::posed::{Base, Posed, STEP};
use super::tests::{Hands, built, copy, desk_of};
use glam::Vec3;
use gm_model::manifest::{AvatarEntry, Manifest};
use gm_model::reach::{Chain, Limb};
use gm_model::skin_matrices;
use gm_model::steady::turns;

/// The bench with every body of the bundle on it.
fn everybody(name: &str) -> Desk {
    let manifest = Manifest::decode(&built("manifest.gmc")).expect("the manifest");
    // (As the window has them: a body's look, and what stands in for a frame.)
    let stands_in = |a: &AvatarEntry| manifest.stand_in(a.frame).is_some_and(|s| s.key == a.key);
    let looks = manifest.avatars.iter();
    let looks = looks.filter(|a| a.body.is_some() || stands_in(a));
    let mut keys: Vec<String> = looks
        .map(|a| a.body.clone().unwrap_or(a.key.clone()))
        .collect();
    keys.sort();
    keys.dedup();
    assert_eq!(keys.len(), 12);
    let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
    desk_of(&copy(name), &keys)
}

/// Each weapon with each of its own: `each` is asked with the bench on it.
fn with_each(desk: &mut Desk, mut each: impl FnMut(&mut Desk, &str, &str)) {
    let holds: Vec<(String, Vec<String>)> = desk
        .table
        .of()
        .iter()
        .map(|(a, b)| (a.clone(), b.clone()))
        .collect();
    for (hold, weapon) in holds
        .iter()
        .flat_map(|(h, of)| of.iter().map(move |w| (h, w)))
    {
        desk.take_hold(hold);
        desk.take_weapon(weapon);
        for what in ["guard", "blow", "jog"] {
            match what {
                "guard" => desk.set_what(What::Guard),
                "blow" => desk.look_at(desk.plain(Kind::Blow)),
                word => {
                    let does = desk.does_of(word).expect("a stride");
                    desk.set_what(What::Does(does));
                }
            }
            desk.make_pose();
            if desk.poses() {
                each(desk, weapon, what);
                desk.drop_pose();
            }
        }
    }
}

/// What is on the bench, frame by frame on every body: no hand turns over in it and the left palm is
/// on the weapon. How many frames were looked at, and in how many an elbow opens quickly; and the
/// farthest that a palm was off, centimetres.
fn is_steady(desk: &Desk, weapon: &str, what: &str) -> (u32, u32, f32) {
    let (mut looked, mut quick, mut off) = (0u32, 0u32, 0.0f32);
    {
        let (posed, grip) = (desk.posed().expect("its own"), desk.grip_in_hand());
        let last = (desk.acts(false).expect("acts").clip.seconds() / STEP).round() as usize;
        for body in &desk.bodies {
            let mut was: Option<Drawn> = None;
            for i in 0..=last {
                let t = i as f32 * STEP;
                let now = desk.scene(false).pose(body, t, 0.0);
                let palm = desk.tied_at(body, &grip, posed, t).off_it(&now.pose) * CM;
                let at = format!("{weapon} {what} on the {} at {t:.2}", body.key);
                off = off.max(palm);
                // (On the body where the weapon stays whatever its arms reach, it is said.)
                let stays = posed.stays_on == body.key;
                assert!(palm < 3.0 || stays, "{at}: the left palm is {palm} cm off");
                let Some(before) = was.replace(now.clone()) else {
                    continue;
                };
                let on = before.second && now.second;
                let hands = turns(&body.rig(), &grip, &before.pose, &now.pose, on);
                assert!(
                    hands.iter().all(|h| *h < 30.0),
                    "{at}: a hand turns {hands:?}"
                );
                // (A bone goes along with the weapon's swing, with the arm's own way to where the hand
                // goes, and with an elbow that opens: one that is nearly straight opens by forty
                // degrees for a tenth of the arm's length. What is left is a bone that turns over.)
                let way = |d: &Drawn| d.right.transform_vector3(Vec3::X);
                let swing = way(&before).angle_between(way(&now)).to_degrees();
                for limb in [Limb::ArmL, Limb::ArmR] {
                    let arm = |d: &Drawn| {
                        let skin = skin_matrices(&body.pivots, body.mask, &d.pose);
                        let [a, b, c] = Chain::of(&body.rig(), &skin, limb).at;
                        ((b - a).angle_between(c - b).to_degrees(), c - a)
                    };
                    let (was, is) = (arm(&before), arm(&now));
                    let goes = swing.max(was.1.angle_between(is.1).to_degrees());
                    let opens = (was.0 - is.0).abs();
                    for b in limb.bones().1 {
                        let by = before.pose.rot[b]
                            .angle_between(now.pose.rot[b])
                            .to_degrees();
                        let name = gm_model::rig::NAMES[b];
                        assert!(
                            by < 25.0 + goes * 1.2 + opens,
                            "{at}: {name} turns {by}, the arm goes {goes}, the elbow {opens}"
                        );
                        quick += u32::from(by > 25.0 + swing);
                    }
                }
                looked += 1;
            }
        }
    }
    (looked, quick, off)
}

#[test]
fn no_hand_turns_over_on_any_body() {
    let mut desk = everybody("every-turns");
    let (mut looked, mut quick) = (0u32, 0u32);
    with_each(&mut desk, |desk, weapon, what| {
        let (frames, elbows, _) = is_steady(desk, weapon, what);
        (looked, quick) = (looked + frames, quick + elbows);
    });
    // (Those elbows are few.)
    assert!(
        looked > 10_000 && quick * 100 < looked,
        "{quick} of {looked}"
    );
}

/// The same with the hands crossed over, by the button, and then each of them turned over: on every
/// weapon that two hands hold, and every body.
#[test]
fn hands_crossed_over_are_as_steady_on_every_body() {
    let mut desk = everybody("every-crossed");
    let (mut looked, mut crossed) = (0u32, 0u32);
    with_each(&mut desk, |desk, weapon, what| {
        let keys: Vec<f32> = desk.own_keys().iter().map(|k| k.t).collect();
        let on = keys.into_iter().find(|t| {
            desk.stand_at(*t);
            desk.can_swap()
        });
        if on.is_none() {
            return;
        }
        desk.swap_hands();
        let short = desk.posing.ran_into.clone();
        let first = is_steady(desk, weapon, what);
        for left in [true, false] {
            if desk.way_of(left).is_some() {
                desk.turn_hand_over(left);
            }
        }
        let over = is_steady(desk, weapon, what);
        println!("{weapon} {what}: {:.1} {:.1} {short:?}", first.2, over.2);
        looked += first.0 + over.0;
        crossed += 1;
    });
    assert!(looked > 10_000 && crossed > 20, "{looked} {crossed}");
}

/// After the push the weapon is out of every body, or the bench names the body and by how much; no
/// body has it deeper than before, the left palm stays on it, his keys are what they were, the file
/// says whose is whose, and one Undo takes it back whole.
#[test]
fn what_is_moved_out_is_out_or_named() {
    let mut desk = everybody("every-out");
    let mut pushed = 0;
    with_each(&mut desk, |desk, weapon, what| {
        let at = format!("{weapon} {what}");
        let was = desk.posed().cloned().expect("its own");
        let before = worst(desk);
        desk.move_out();
        let now = desk.posed().cloned().expect("its own");
        if before.iter().all(|w| w[0].cm <= IN) {
            assert!(
                now == was && desk.said.0.contains("in none of the bodies"),
                "{at}"
            );
            return;
        }
        assert_eq!(now.keys, was.keys, "{at}");
        let said = desk.said.0.clone();
        println!("{at}: {said}");
        if now == was {
            assert!(said.contains("No push was found"), "{at}: {said}");
            return;
        }
        pushed += 1;
        let after = worst(desk);
        for ((before, after), body) in before.iter().zip(&after).zip(&desk.bodies) {
            let deep = (before[0].cm, after[0].cm);
            assert!(
                deep.1 <= deep.0.max(IN) + 1.0,
                "{at} on the {}: {deep:?}",
                body.key
            );
            assert!(
                after[1].cm < 3.0,
                "{at} on the {}: palm {:?}",
                body.key,
                after[1]
            );
        }
        let left = after.iter().any(|a| a[0].cm > IN + 0.3);
        assert!(
            !left || said.contains("still in the"),
            "{at}: {said}: {after:?}"
        );
        // In the file they are the bench's, and it reads back.
        let text = now.written();
        assert!(text.contains("the bench's, and not yours") && text.contains("[[aside]]"));
        if matches!(now.base, Base::Game(_)) {
            assert_eq!(Posed::read(&text).as_ref(), Ok(&now), "{at}");
        }
        desk.undo(false);
        assert_eq!(desk.posed(), Some(&was), "{at}");
        desk.undo(true);
        desk.take_aside_out();
        assert_eq!(desk.posed(), Some(&was), "{at}");
    });
    assert!(pushed > 5, "{pushed}");
}

/// Every body's worst in the movement on the screen.
fn worst(desk: &mut Desk) -> Vec<[Worst; 3]> {
    desk.look(60.0);
    assert!(desk.every.settled());
    (0..desk.bodies.len())
        .map(|b| desk.every.worst(b))
        .collect()
}

/// The hammer's own blow with the weapon moved out of the bodies.
fn moved_out(name: &str) -> Desk {
    let mut desk = everybody(name);
    let of = desk.table.of().iter();
    let of = of.clone().find(|(_, of)| of.iter().any(|w| w == "hammer"));
    let hold = of.expect("the hammer").0.clone();
    desk.take_hold(&hold);
    desk.take_weapon("hammer");
    desk.look_at(desk.plain(Kind::Blow));
    desk.make_pose();
    desk.move_out();
    assert!(
        desk.posed().is_some_and(|p| p.aside.len() > 2),
        "{}",
        desk.said.0
    );
    desk
}

/// A drag goes into his key and the bench's stay over it as they are; on a green one it changes that
/// one. What is dragged is what is seen, and Del takes one out.
#[test]
fn a_green_key_is_the_bench_s_until_it_is_dragged() {
    let mut desk = moved_out("every-green");
    let was = desk.posed().cloned().expect("its own");
    let lift = |desk: &mut Desk| {
        desk.change_pose(Joint::Chest, |tied, was| {
            tied.turned(was, Joint::Chest, [12.0, 0.0, 0.0])
        });
        let bent = desk.get_of_joint(Param::JointBend).expect("an angle");
        assert!((bent - 12.0).abs() < 0.2, "{bent}");
    };
    desk.posing.joint = Some(Joint::Chest);
    // Where one of his stands.
    let his = was.keys[was.keys.len() / 2].t;
    desk.stand_at(his);
    lift(&mut desk);
    let now = desk.posed().cloned().expect("its own");
    assert!(now.aside == was.aside && now.keys != was.keys && now.keys.len() == was.keys.len());
    desk.undo(false);
    desk.put_posed(was.clone());
    // On a green one that stands alone.
    let alone = was.aside.iter().position(|k| was.at(k.t).is_err());
    let alone = alone.expect("one between his");
    desk.go_to_bench_key(alone);
    assert_eq!(desk.bench_key_here(), Some(alone));
    lift(&mut desk);
    let now = desk.posed().cloned().expect("its own");
    assert!(now.keys == was.keys && now.aside[alone] != was.aside[alone]);
    assert_eq!(now.aside.len(), was.aside.len());
    desk.take_key_out();
    let now = desk.posed().cloned().expect("its own");
    assert!(now.keys == was.keys && now.aside.len() + 1 == was.aside.len());
}

/// Every body stands in the sheet with its words; a press makes it the large one. A press on the lane
/// goes to that moment, on the body that has the worst of it.
#[test]
fn the_sheet_and_the_lane_go_to_a_body() {
    let mut desk = moved_out("every-sheet");
    desk.take_aside_out();
    let keys: Vec<String> = desk.bodies.iter().map(|b| b.key.clone()).collect();
    let mut h = Hands::on(desk);
    h.click("pose.own.many.all");
    assert!(h.desk.sheet());
    worst(&mut h.desk);
    h.frame();
    for key in &keys {
        assert!(
            h.state.find_id(&format!("pose.sheet.{key}")).is_some(),
            "{key}"
        );
    }
    assert_eq!(h.state.clipped, Vec::<String>::new());
    assert!(h.desk.posing.points.is_empty());
    h.click("pose.sheet.veteran");
    assert!(!h.desk.sheet() && h.desk.shown()[1].key == "veteran");
    worst(&mut h.desk);
    let counts = &h.desk.every.counts;
    let place = (0..counts.len()).find(|i| h.desk.told_of_place(*i).is_some());
    let place = place.expect("it is in a body somewhere");
    let (words, body) = h.desk.told_of_place(place).expect("words");
    assert!(
        words.contains("the weapon goes") && words.contains("Press"),
        "{words}"
    );
    h.desk.move_out();
    h.frame();
    let second = h.desk.posed().expect("its own").aside[1].t;
    h.click("pose.bench.2");
    assert_eq!(h.desk.t, second);
    h.desk.go_to_place(place);
    assert_eq!(h.desk.three[1], body);
    assert!((h.desk.t - h.desk.every.times[place]).abs() < STEP);
}

/// The game's own page keeps the turn, marks it and says what cures it; the weapon's own has it not.
#[test]
fn the_game_s_own_is_marked_and_says_what_cures_it() {
    let mut desk = everybody("every-game");
    desk.take_hold("staff");
    desk.take_weapon("staff");
    desk.look_at(desk.plain(Kind::Blow));
    desk.tick(0.0);
    assert!(!desk.leaps().is_empty());
    let words = desk.words_of_making();
    assert!(
        words.contains("The game does this") && words.contains("the left hand turns"),
        "{words}"
    );
    desk.make_pose();
    desk.tick(0.0);
    assert!(desk.leaps().is_empty(), "{:?}", desk.leaps());
    let told = desk.words_of_steadied().expect("it is said");
    assert!(
        told.contains("by the bench") && told.contains("The game has it"),
        "{told}"
    );
    let text = desk.posed().expect("its own").written();
    assert!(text.contains("left_steadied = [["), "{text}");
}
