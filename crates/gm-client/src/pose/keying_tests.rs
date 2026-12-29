//! A weapon's own movement of several keys: on the repo's tables, without a window but with the
//! camera, so that a drag goes through the pixels a hand would move.

use std::path::{Path, PathBuf};

use gm_model::Pose;
use gm_model::clips::DRIVEN;
use gm_model::keyed::{Ease, mirrored, seam};
use gm_model::rig::bone;
use winit::keyboard::KeyCode;

use super::bodies::{CM, Doing, Scene};
use super::desk::{Desk, Param, What};
use super::joints::Joint;
use super::keying::{PAUSE, Part};
use super::panel;
use super::plays::Kind;
use super::posed::{Base, Folder, Posed, STEP, folder_of, key_of, same};
use super::posing::Asks;
use super::tests::{Hands, ability, copy, desk_on};
use super::view::{Camera, View};
use crate::ui::Rect;

const SIZE: (f32, f32) = (2560.0, 1384.0);
const FREE: Rect = Rect {
    x: 240.0,
    y: 168.0,
    w: 1856.0,
    h: 896.0,
};

/// The bench on a blow of a weapon.
fn on(path: &Path, weapon: &str, skill: &str, kind: Kind) -> Desk {
    let mut desk = desk_on(path);
    let hold = desk.table.of().iter();
    let hold = hold.clone().find(|(_, of)| of.iter().any(|w| w == weapon));
    let hold = hold.expect(weapon).0.clone();
    desk.take_hold(&hold);
    desk.take_weapon(weapon);
    desk.look_at(ability(skill, kind));
    assert!(desk.strikes().is_some(), "{skill}");
    desk
}

fn sweep(name: &str) -> (PathBuf, Desk) {
    let path = copy(&format!("keying-{name}"));
    let desk = on(&path, "staff", "staff_sweep", Kind::Blow);
    (path, desk)
}

fn drag(desk: &mut Desk, joint: Joint, by: (f32, f32)) {
    let mut camera = Camera::new();
    camera.take(View::Side);
    camera.frames(desk, FREE);
    desk.look_for_points(&camera, FREE, (1000.0, 500.0), SIZE);
    let at = desk.posing.points.iter().find(|p| p.joint == joint);
    let at = at.unwrap_or_else(|| panic!("{joint:?} is seen")).at;
    assert!(desk.grab(at, 1.0));
    for _ in 0..8 {
        desk.pull((by.0 / 8.0, by.1 / 8.0), false, false);
    }
    desk.drop_point();
}

/// The most that a bone is turned between two poses, degrees, and the body moved, centimetres.
fn off(a: &Pose, b: &Pose) -> (f32, f32) {
    let turned = (0..DRIVEN).map(|i| a.rot[i].angle_between(b.rot[i]).to_degrees());
    (turned.fold(0.0, f32::max), a.offset.distance(b.offset) * CM)
}

fn at(desk: &Desk, t: f32) -> Pose {
    desk.scene(false).pose(desk.shown()[1], t, 0.0).pose
}

/// Begun from the game's movement it is what the bench showed, and the hands too: a staff's left
/// one comes to the haft and slides on it in the blow.
#[test]
fn it_begins_as_what_the_game_plays_and_untouched_it_is_that() {
    for (weapon, skill, kind) in [
        ("staff", "staff_sweep", Kind::Blow),
        ("staff", "staff", Kind::Blow),
        ("greataxe", "greataxe", Kind::Blow),
        ("sword", "sword", Kind::Blow),
        ("staff", "chill_wave", Kind::Cast),
    ] {
        let mut desk = on(&copy("keying-begins"), weapon, skill, kind);
        let m = desk.strikes().cloned().expect("a movement");
        desk.make_pose();
        assert!(desk.moves_by_hand(), "{skill}: {}", desk.said.0);
        let keys = desk.own_keys();
        assert!((3..=12).contains(&keys.len()), "{skill}: {}", keys.len());
        assert!(keys.iter().all(|k| k.is_bare()));
        // As it is played: the game's second for the game's second.
        let scene = Scene {
            doing: Doing::Strikes(&m),
            ..desk.scene(false)
        };
        let body = desk.shown()[1];
        let [strike, _] = desk.posed().and_then(|p| p.marks).expect("marks");
        for i in 0..=(desk.long().0 / STEP).round() as usize {
            // (Where the wind-up ends the game's left hand turns over at once: that one is below.)
            let t = i as f32 * STEP;
            if same(t, strike) {
                continue;
            }
            let was = scene.pose(body, desk.game_second(t), 0.0);
            let now = desk.scene(false).pose(body, t, 0.0);
            // (And on its way the left hand chooses anew in every frame how it lies on the haft: a
            // hair's breadth of a second gives another turn of that arm, the hand in its place.)
            // (And where the bench has the weapon roll slowly in the right hand, that arm is another
            // too: the weapon goes the same way.)
            let slow = &desk.posed().expect("its own").steadied[1];
            let slow = slow.iter().any(|(from, to)| (*from..=*to).contains(&t));
            let still = |pose: &Pose| {
                let mut pose = *pose;
                pose.rot[bone::CLAVICLE_L..=bone::HAND_L].fill(glam::Quat::IDENTITY);
                if slow {
                    pose.rot[bone::CLAVICLE_R..=bone::HAND_R].fill(glam::Quat::IDENTITY);
                }
                pose
            };
            let (turned, moved) = off(&still(&was.pose), &still(&now.pose));
            // (The fist is a little off the line that the end is measured on, and rolls about itself:
            // where the weapon points is the same.)
            let way = |d: &super::bodies::Drawn| d.right.transform_vector3(glam::Vec3::X);
            let points = way(&was).angle_between(way(&now)).to_degrees();
            let tip = desk.tip(&was).distance(desk.tip(&now));
            assert!(
                turned < 0.5 && moved < 0.1 && (tip < 0.5 || slow) && points < 0.5,
                "{skill} at {t}: {turned} degrees, {moved} and {tip} cm"
            );
        }
        let (was, now) = (
            scene.pose(body, m.act.windup, 0.0),
            desk.scene(false).pose(body, strike, 0.0),
        );
        let way = |d: &super::bodies::Drawn| d.right.transform_vector3(glam::Vec3::X);
        assert!(way(&was).angle_between(way(&now)) < 0.005, "{skill}");
        assert_eq!(was.second, now.second, "{skill}");
    }
}

/// One pose corrected in the middle changes nothing before the key before it, nor after the key
/// after it.
#[test]
fn a_corrected_key_stays_between_its_neighbours() {
    let (_, mut desk) = sweep("corrects");
    desk.make_pose();
    let times: Vec<f32> = desk.own_keys().iter().map(|k| k.t).collect();
    let middle = times.len() / 2;
    let end = desk.long().0;
    let frames = (end / STEP).round() as usize;
    let was: Vec<Pose> = (0..=frames).map(|i| at(&desk, i as f32 * STEP)).collect();
    desk.go_to(middle);
    drag(&mut desk, Joint::Chest, (-900.0, 0.0));
    let refused = |desk: &Desk| {
        let told = desk.told_of_points();
        told.iter().any(|(_, w)| w.contains("no farther"))
    };
    assert!(refused(&desk));
    desk.go_to(0);
    assert!(!refused(&desk), "that was said of another key");
    desk.undo(false);
    desk.go_to(middle);
    drag(&mut desk, Joint::Chest, (-70.0, -10.0));
    assert_eq!(desk.own_keys().len(), times.len(), "no key was added");
    let (from, to) = (times[middle - 1], times[middle + 1]);
    let mut most = 0.0f32;
    for (i, was) in was.iter().enumerate() {
        let t = i as f32 * STEP;
        let (turned, moved) = off(was, &at(&desk, t));
        if t <= from + 1e-3 || t >= to - 1e-3 {
            assert!(turned < 0.1 && moved < 0.05, "{t}: {turned}, {moved}");
        }
        most = most.max(turned);
    }
    assert!(most > 8.0, "{most}");
}

/// A blow of four keys from standing: the cursor put somewhere, a point dragged, and there is a
/// key; saved, there again to the number; and undone to the first press.
#[test]
fn a_blow_of_four_keys_is_made_from_standing_and_is_there_again() {
    let (path, mut desk) = sweep("four");
    desk.make_pose();
    assert!(!desk.has_work());
    desk.begin_standing();
    assert!(desk.goes_over_nothing() && !desk.has_work());
    assert_eq!(desk.own_keys().len(), 2);
    let stands = at(&desk, 0.0);
    let end = desk.long().0;
    assert!(off(&stands, &at(&desk, end * 0.5)).0 < 0.1);
    desk.stand_at(end * 0.4);
    drag(&mut desk, Joint::Hand(false), (-60.0, -150.0));
    assert!(desk.said.0.starts_with("New key at"), "{}", desk.said.0);
    desk.stand_at(end * 0.6);
    drag(&mut desk, Joint::Hand(false), (150.0, 160.0));
    drag(&mut desk, Joint::Chest, (50.0, 20.0));
    assert_eq!(desk.own_keys().len(), 4);
    assert!(desk.has_work());
    assert!(off(&stands, &at(&desk, end)).0 < 0.1 && off(&stands, &at(&desk, 0.0)).0 < 0.1);
    // It goes through: nothing leaps from frame to frame.
    let mut was = at(&desk, 0.0);
    for i in 1..=(end / STEP) as usize {
        let now = at(&desk, i as f32 * STEP);
        assert!(off(&was, &now).0 < 60.0, "{i}: {}", off(&was, &now).0);
        was = now;
    }
    let row = desk.posed().cloned().expect("a row");
    desk.save();
    assert!(!desk.said.1, "{}", desk.said.0);
    let dir = folder_of(&path);
    let text = std::fs::read_to_string(dir.join("staff_sweep.toml")).expect("the file");
    assert_eq!(Posed::read(&text), Ok(row.clone()));
    let again = on(&path, "staff", "staff_sweep", Kind::Blow);
    assert_eq!(again.posed(), Some(&row));
    while desk.undoes().0 {
        desk.undo(false);
    }
    assert!(!desk.poses());
    while desk.undoes().1 {
        desk.undo(true);
    }
    assert_eq!(desk.posed(), Some(&row));
}

/// One over the game's movement has that beside it, as a file of its own; without it, it is not
/// shown, and says so.
#[test]
fn the_movement_under_it_lies_beside_it() {
    let (path, mut desk) = sweep("beside");
    desk.make_pose();
    desk.go_to(1);
    drag(&mut desk, Joint::Chest, (-40.0, 0.0));
    desk.save();
    let row = desk.posed().cloned().expect("a row");
    let Base::File(name, _) = &row.base else {
        panic!("{:?}", row.base);
    };
    let dir = folder_of(&path);
    let (_, all, odd) = Folder::open(dir.clone());
    assert_eq!((all.get("staff_sweep"), odd.len()), (Some(&row), 0));
    std::fs::rename(dir.join(name), dir.join("elsewhere")).expect("it is there");
    let (_, all, odd) = Folder::open(dir);
    assert!(
        all.is_empty() && odd[0].contains("is to lie beside it"),
        "{odd:?}"
    );
}

/// What a hand does to a key, each a step of the undo.
#[test]
fn keys_are_moved_copied_taken_out_and_eased() {
    let (_, mut desk) = sweep("works");
    desk.make_pose();
    let n = desk.own_keys().len();
    let first = desk.posed().cloned();
    // Moved, as far as its neighbours leave it room.
    let (before, after) = (desk.own_keys()[0].t, desk.own_keys()[2].t);
    desk.keep();
    desk.move_key(1, 100.0);
    assert!(same(desk.own_keys()[1].t, after - STEP) && same(desk.t, after - STEP));
    desk.move_key(1, -3.0);
    assert!(same(desk.own_keys()[1].t, before + STEP));
    desk.undo(false);
    assert_eq!(desk.posed().cloned(), first);
    // A pose copied from one key into another, and into a new one.
    desk.go_to(1);
    drag(&mut desk, Joint::Chest, (-60.0, 0.0));
    let pose = at(&desk, desk.t);
    desk.copy_pose();
    desk.go_to(n - 1);
    desk.paste_pose();
    assert_eq!(desk.own_keys().len(), n);
    // (The left hand is on the weapon where the movement has it there: at the one, not at the other.)
    let trunk = |pose: &Pose| {
        let mut pose = *pose;
        pose.rot[bone::CLAVICLE_L..=bone::HAND_R].fill(glam::Quat::IDENTITY);
        pose
    };
    let (turned, moved) = off(&trunk(&pose), &trunk(&at(&desk, desk.t)));
    assert!(turned < 0.3 && moved < 0.2, "{turned} {moved}");
    let between = (desk.own_keys()[1].t + desk.own_keys()[2].t) * 0.5;
    desk.stand_at(between);
    desk.paste_pose();
    assert_eq!(desk.own_keys().len(), n + 1);
    assert!(off(&trunk(&pose), &trunk(&at(&desk, desk.t))).0 < 0.3);
    // Taken out, but not the last there is.
    desk.remove();
    assert_eq!(desk.own_keys().len(), n);
    desk.remove();
    assert!(desk.said.1 && desk.said.0.starts_with("No key stands"));
    while desk.own_keys().len() > 1 {
        desk.go_to(0);
        desk.remove();
    }
    desk.go_to(0);
    desk.remove();
    assert!(desk.said.1 && desk.own_keys().len() == 1);
    while desk.posed().cloned() != first {
        assert!(desk.undoes().0);
        desk.undo(false);
    }
    // Its way on.
    desk.go_to(1);
    assert_eq!(desk.ease(), Some(Ease::Smooth));
    desk.set_ease(Ease::Hold);
    assert_eq!(desk.own_keys()[1].ease, Ease::Hold);
    desk.go_to(n - 1);
    assert_eq!(desk.ease(), None, "nothing comes after the last");
    // The keys from the keyboard's side.
    desk.stand_at(0.0);
    desk.jump(1);
    assert_eq!(desk.stop_here(), Some(1));
    desk.step(1);
    assert_eq!(desk.stop_here(), None);
    desk.add();
    assert_eq!(desk.own_keys().len(), n + 1);
}

/// The skill's own times: whatever the marks are, the game's wind-up ends on the first and its
/// active part on the second.
#[test]
fn it_is_played_in_the_skill_s_own_times() {
    let (_, mut desk) = sweep("times");
    desk.make_pose();
    let act = desk.strikes().expect("a blow").act;
    let end = desk.long().0;
    desk.set_part(Part::Rest, end * 0.8);
    desk.set_part(Part::Strike, end * 0.7);
    let [strike, rest] = desk.posed().and_then(|p| p.marks).expect("marks");
    let near = |a: f32, b: f32| assert!((a - b).abs() < 0.01, "{a} {b}");
    near(desk.second_in_game(act.windup), strike);
    near(desk.second_in_game(act.windup + act.active), rest);
    near(desk.second_in_game(act.windup * 0.5), strike * 0.5);
    // They never pass each other nor the ends.
    desk.set_part(Part::Strike, 100.0);
    desk.set_part(Part::Rest, 0.0);
    let [strike, rest] = desk.posed().and_then(|p| p.marks).expect("marks");
    assert!(strike > 0.0 && rest > strike && rest < end);
    // Played: over in the skill's time, then it rests, then it begins again.
    desk.stand_at(0.0);
    desk.play();
    let dt = 1.0 / 60.0;
    let whole = act.windup + act.active + act.recover;
    let mut secs = 0.0;
    let mut last = desk.t;
    while desk.t >= last - 1e-4 && secs < 9.0 {
        last = desk.t;
        desk.tick(dt);
        secs += dt;
    }
    assert!((secs - whole - PAUSE).abs() < 0.05, "{secs} of {whole}");
    assert!(desk.playing && desk.t < 0.05);
}

/// Every action that goes round: its end is its beginning, with one key and with several, and so
/// it is on everybody's pages too.
#[test]
fn what_goes_round_has_no_seam() {
    let path = copy("keying-round");
    for weapon in ["staff", "greataxe", "sword"] {
        for what in [What::Guard, What::Carry] {
            let mut desk = on(&path, weapon, weapon, Kind::Blow);
            desk.set_what(what);
            desk.make_pose();
            let end = desk.long().0;
            for share in [0.0, 0.3, 0.7] {
                desk.stand_at(end * share);
                drag(&mut desk, Joint::Chest, (-30.0 + 90.0 * share, 0.0));
            }
            assert_eq!(desk.own_keys().len(), 3);
            let clip = &desk.acts(false).expect("it is played").clip;
            assert!(clip.looped && seam(clip).1 < 0.6, "{:?}", seam(clip));
            assert_eq!(desk.told_of_seam(), None);
            let (turned, moved) = off(&at(&desk, end - 1e-4), &at(&desk, 0.0));
            assert!(turned < 1.5 && moved < 0.5, "{weapon}: {turned}, {moved}");
            // The first key is the end's too, and stays there.
            assert!(desk.stays(0));
            desk.keep();
            desk.move_key(0, 0.5);
            assert_eq!(desk.own_keys()[0].t, 0.0);
            // One held pose again, after it was asked.
            assert!(desk.has_work());
            desk.begin_standing();
            assert_eq!(desk.own_keys().len(), 1);
        }
    }
    let mut desk = desk_on(&path);
    for hold in desk.holds() {
        desk.take_hold(&hold);
        for (what, running) in [
            (What::Guard, false),
            (What::Guard, true),
            (What::Carry, false),
            (What::Carry, true),
        ] {
            desk.set_what(what);
            if desk.strikes().is_some() {
                continue;
            }
            desk.run(running);
            let scene = desk.scene(false);
            for body in desk.shown() {
                let Some(round) = scene.round(body) else {
                    continue;
                };
                let (a, b) = (scene.pose(body, 0.0, 0.0), scene.pose(body, round, 0.0));
                let (turned, moved) = off(&a.pose, &b.pose);
                assert!(
                    turned < 2.0 && moved < 1.0,
                    "{hold} {what:?} {running} {}: {turned}, {moved}",
                    body.key
                );
            }
        }
    }
}

/// Everybody's, played over the end of the time line: each body goes on in its own round.
#[test]
fn everybody_s_pages_go_round_as_they_are_played() {
    let mut desk = desk_on(&copy("keying-everybody"));
    desk.take_hold("staff");
    for (what, running) in [(What::Carry, false), (What::Carry, true)] {
        desk.set_what(what);
        desk.run(running);
        let round = desk.long().0;
        desk.play();
        let dt = 1.0 / 120.0;
        let mut was = desk.drawn(false).map(|d| d.pose);
        for i in 0..(round * 3.0 / dt) as usize {
            desk.tick(dt);
            let now = desk.drawn(false).map(|d| d.pose);
            for (a, b) in was.iter().zip(&now) {
                let (turned, _) = off(a, b);
                // (A runner's knee is flung straight in a frame of the clip itself.)
                let most = if running { 25.0 } else { 0.6 };
                assert!(turned < most, "{running} {i}: {turned}");
            }
            was = now;
        }
    }
}

#[test]
fn a_mirrored_pose_has_its_legs_and_back_exchanged_and_the_weapon_in_hand() {
    let (_, mut desk) = sweep("mirror");
    desk.make_pose();
    desk.go_to(4);
    let was = at(&desk, desk.t);
    desk.mirror_pose();
    let (now, other) = (at(&desk, desk.t), mirrored(&was));
    for b in [
        bone::HIPS,
        bone::CHEST,
        bone::HEAD,
        bone::THIGH_L,
        bone::SHIN_R,
        bone::FOOT_L,
    ] {
        let far = now.rot[b].angle_between(other.rot[b]).to_degrees();
        assert!(far < 0.3, "{b}: {far}");
    }
    assert!((now.offset.y + was.offset.y).abs() < 0.05);
    let told = desk.told_of_points();
    let short = told.iter().any(|(j, _)| *j == Joint::Hand(true));
    let drawn = &desk.drawn(false)[1];
    assert!(drawn.second || short || !desk.posed().expect("a row").both);
}

/// The names of the files are each its own, whatever weapon does whatever skill.
#[test]
fn no_two_actions_have_one_file() {
    let desk = desk_on(&copy("keying-names"));
    let mut all = std::collections::BTreeMap::new();
    for weapon in desk.table.of().values().flatten() {
        let skills = desk.abilities.iter().map(|a| a.key.as_str());
        for action in skills.chain(["guard", "stand", "blow", "cast"]) {
            let was = all.insert(key_of(weapon, action), (weapon.clone(), action.to_string()));
            assert_eq!(was, None, "{weapon} {action}");
        }
    }
}

/// The screen: every control is in the window and none lies on another, at both sizes; what is
/// asked is asked; and the time line is worked by the pointer.
#[test]
fn the_screen_of_a_movement() {
    let (_, desk) = sweep("screen");
    let mut h = Hands::on(desk);
    h.click("pose.own.make");
    assert!(h.desk.moves_by_hand(), "{}", h.desk.said.0);
    let ids = [
        "pose.own.game",
        "pose.own.stand",
        "pose.own.give",
        "pose.key.add",
        "pose.key.out",
        "pose.key.copy",
        "pose.key.paste",
        "pose.key.mirror",
        "pose.ghosts.on",
        "pose.ease.straight",
        "pose.part.strike",
        "pose.part.rest",
        "pose.stop.1",
        "pose.save",
    ];
    for id in ids {
        h.bring(id);
        let seen = h.state.find_id(id).unwrap_or_else(|| panic!("{id}"));
        let r = seen.rect;
        assert!(
            r.x >= 0.0 && r.y >= 0.0 && r.y + r.h <= 1080.0 && r.x + r.w <= 1920.0,
            "{id}"
        );
    }
    assert_eq!(h.state.duplicate_ids, Vec::<String>::new());
    assert_eq!(h.state.clipped, Vec::<String>::new());
    // Nothing of his is in it yet: it begins anew at a press. With work in it, it is asked.
    h.click("pose.own.stand");
    assert!(h.desk.goes_over_nothing());
    h.click("pose.own.game");
    assert!(!h.desk.goes_over_nothing());
    h.click("pose.stop.2");
    assert_eq!(h.desk.stop_here(), Some(1));
    h.click("pose.ease.hold");
    assert_eq!(h.desk.own_keys()[1].ease, Ease::Hold);
    h.desk.posing.joint = Some(Joint::Chest);
    h.desk.set(Param::JointBend, 2.0);
    h.click("pose.own.stand");
    assert_eq!(h.desk.posing.asks, Some(Asks::Stand));
    assert!(!h.desk.goes_over_nothing());
    h.click("pose.own.keep");
    assert_eq!(h.desk.posing.asks, None);
    h.click("pose.own.stand");
    h.click("pose.own.away");
    assert!(h.desk.goes_over_nothing());
    h.ctrl(KeyCode::KeyZ);
    h.frame();
    assert!(!h.desk.goes_over_nothing());
    // A diamond dragged: one step of the undo, however many frames the pull has.
    let was = h.desk.own_keys()[1].t;
    pull(&mut h, "pose.stop.2", 120.0);
    let now = h.desk.own_keys()[1].t;
    assert!(now > was, "{was} {now}");
    h.desk.undo(false);
    assert!(same(h.desk.own_keys()[1].t, was));
    let marks = h.desk.posed().and_then(|p| p.marks);
    pull(&mut h, "pose.part.strike", -60.0);
    let moved = h.desk.posed().and_then(|p| p.marks);
    assert!(moved.expect("marks")[0] < marks.expect("marks")[0]);
    h.desk.undo(false);
    assert_eq!(h.desk.posed().and_then(|p| p.marks), marks);
    // The other side of it: how fast the skill is, and its keys still under the picture.
    h.click("pose.side.speed");
    assert!(h.state.find_id("pose.slider.windup").is_some() || h.desk.sets_speed());
    assert!(h.state.find_id("pose.stop.1").is_some());
    h.click("pose.side.moments");
    // Taken away, after it was asked.
    h.click("pose.own.give");
    h.click("pose.own.away");
    assert!(!h.desk.poses());
    let _ = panel::scale_of(SIZE);
}

fn pull(h: &mut Hands, id: &str, by: f32) {
    let r = h.state.find_id(id).unwrap_or_else(|| panic!("{id}")).rect;
    h.input.cursor = r.centre();
    (h.input.pressed, h.input.down) = (true, true);
    h.frame();
    for i in 1..=6 {
        h.input.cursor = (r.centre().0 + by * i as f32 / 6.0, r.centre().1);
        h.input.down = true;
        h.frame();
    }
    h.input.released = true;
    h.frame();
    h.frame();
}
