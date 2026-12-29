//! A weapon's own guard set by the joints: on the repo's tables, without a window but with the
//! camera, so that a drag goes through the pixels a hand would move.

use std::path::Path;

use glam::Vec3;
use gm_model::reach::{Chain, Limb, second_place};
use gm_model::rig::bone;
use gm_model::{Pose, skin_matrices};

use super::bodies::{Body, CM};
use super::desk::{Desk, Param, What};
use super::joints::Joint;
use super::panel;
use super::posed::{Folder, Posed, folder_of};
use super::tests::{copy, desk_on};
use super::view::{Camera, View};
use crate::ui::tests::Recorder;
use crate::ui::{Rect, UiInput, UiState};

const SIZE: (f32, f32) = (2560.0, 1384.0);
const FREE: Rect = Rect {
    x: 240.0,
    y: 168.0,
    w: 1856.0,
    h: 896.0,
};

fn place(name: &str) -> std::path::PathBuf {
    copy(&format!("posing-{name}"))
}

fn guard_on(path: &Path, weapon: &str) -> Desk {
    let mut desk = desk_on(path);
    let hold = desk.table.of().iter();
    let hold = hold.clone().find(|(_, of)| of.iter().any(|w| w == weapon));
    let hold = hold.expect(weapon).0.clone();
    desk.take_hold(&hold);
    desk.take_weapon(weapon);
    desk.set_what(What::Guard);
    desk
}

fn camera(desk: &Desk, view: View) -> Camera {
    let mut camera = Camera::new();
    camera.take(view);
    camera.frames(desk, FREE);
    camera
}

/// A point dragged by so many pixels, a few at a time.
fn drag(desk: &mut Desk, camera: &Camera, joint: Joint, by: (f32, f32), round: bool) {
    desk.look_for_points(camera, FREE, (1000.0, 500.0), SIZE);
    let at = desk.posing.points.iter().find(|p| p.joint == joint);
    let at = at.unwrap_or_else(|| panic!("{joint:?} is seen")).at;
    assert!(desk.grab(at, 1.0));
    for _ in 0..8 {
        desk.pull((by.0 / 8.0, by.1 / 8.0), round, false);
    }
    desk.drop_point();
}

struct Seen {
    chest: f32,
    feet: [Vec3; 2],
    /// How far the left palm is from its place on the weapon, centimetres.
    off: f32,
    points: Vec3,
}

fn seen(desk: &Desk) -> Seen {
    let drawn = &desk.drawn(false)[1];
    let body = desk.shown()[1];
    seen_of(desk, body, &drawn.pose)
}

fn seen_of(desk: &Desk, body: &Body, pose: &Pose) -> Seen {
    let rig = body.rig();
    let skin = skin_matrices(&body.pivots, body.mask, pose);
    let grip = desk
        .set
        .grip_of(&desk.arms.right)
        .copied()
        .unwrap_or_default();
    let along = desk.posed().and_then(|p| p.left).map(|l| l - grip.palm);
    let off = second_place(&rig, &skin, &grip, along).map_or(0.0, |(a, b)| a.distance(b) * CM);
    let lean = |b: usize| {
        let up = skin[b].transform_vector3(Vec3::Z);
        up.x.atan2(up.z).to_degrees()
    };
    let foot = |l| Chain::of(&rig, &skin, l).at[2];
    Seen {
        chest: lean(bone::CHEST),
        feet: [foot(Limb::LegL), foot(Limb::LegR)],
        off,
        points: grip.attach(false, &rig, &skin).transform_vector3(Vec3::X),
    }
}

fn apart(a: &Seen, b: &Seen) -> f32 {
    let feet = a.feet.iter().zip(&b.feet);
    feet.map(|(a, b)| a.distance(*b) * CM).fold(0.0, f32::max)
}

/// The director's own job: the staff's guard, the chest dragged upright, saved, there again.
#[test]
fn a_hunched_guard_is_dragged_upright_and_is_there_again() {
    let path = place("upright");
    let tables = ["grips.toml", "anims.toml"].map(|f| path.with_file_name(f));
    let texts = || tables.clone().map(|p| std::fs::read_to_string(p).unwrap());
    let before = texts();
    let mut desk = guard_on(&path, "staff");
    let everybodys = desk.drawn(false)[1].pose;
    let was = seen(&desk);
    desk.make_pose();
    assert!(desk.poses() && desk.single());
    // It begins as what was seen.
    let made = seen(&desk);
    let begun = desk.drawn(false)[1].pose;
    for b in 0..21 {
        let turned = begun.rot[b].angle_between(everybodys.rot[b]).to_degrees();
        assert!(turned < 3.0, "{b}: {turned}");
    }
    assert!(apart(&was, &made) < 0.2 && made.off < 0.5);
    let camera = camera(&desk, View::Side);
    drag(&mut desk, &camera, Joint::Chest, (-95.0, -30.0), false);
    let now = seen(&desk);
    assert!(now.chest < 15.0 && made.chest > 25.0, "{}", now.chest);
    assert!(apart(&now, &made) < 0.1 && now.off < 0.5);
    assert!(now.points.angle_between(made.points).to_degrees() < 6.0);
    // Saved: a file of its own, no table changed; and there again, on every body, as it breathes.
    let row = desk.posed().cloned().expect("the row");
    desk.save();
    assert!(
        desk.said.0.contains("staff_guard.toml") && !desk.said.1,
        "{}",
        desk.said.0
    );
    assert!(desk.said.0.contains("does not play it yet"));
    assert!(!desk.table.changed() && texts() == before);
    let mut again = guard_on(&path, "staff");
    assert_eq!(again.posed(), Some(&row));
    assert!((seen(&again).chest - now.chest).abs() < 0.05);
    again.posing.large = false;
    for body in again.shown() {
        let scene = again.scene(false);
        let still = seen_of(&again, body, &scene.pose(body, 0.0, 0.0).pose);
        for t in 0..40 {
            let s = seen_of(&again, body, &scene.pose(body, t as f32 * 0.1, 0.0).pose);
            assert!(s.off < 3.0, "{}: {} cm", body.key, s.off);
            let slides = apart(&s, &still);
            assert!(slides < 1.5, "{}: the feet slide {slides} cm", body.key);
            assert!((s.chest - now.chest).abs() < 6.0);
        }
        let high = still.feet.map(|f| (f.z - body.pivots[bone::FOOT_L].z) * CM);
        assert!(high.iter().all(|h| h.abs() < 1.0), "{}: {high:?}", body.key);
    }
    // The other weapon of the hold has everybody's.
    again.take_weapon("thorn_staff");
    assert!(!again.poses());
}

#[test]
fn a_drag_is_one_step_and_goes_back_to_the_byte() {
    let mut desk = guard_on(&place("undo"), "staff");
    desk.make_pose();
    let camera = camera(&desk, View::Side);
    let first = desk.posed().cloned();
    drag(&mut desk, &camera, Joint::Chest, (-90.0, 0.0), false);
    let second = desk.posed().cloned();
    assert_ne!(first, second);
    drag(&mut desk, &camera, Joint::Head, (0.0, 0.0), false);
    assert_eq!(desk.posed().cloned(), second, "a press is no change");
    desk.undo(false);
    assert_eq!(desk.posed().cloned(), first);
    assert!(desk.said.0.contains("own guard"), "{}", desk.said.0);
    desk.undo(true);
    assert_eq!(desk.posed().cloned(), second);
    // Put back before it is let go: as it was, and what could be done again still can.
    desk.undo(false);
    let at = desk.posing.points.iter().find(|p| p.joint == Joint::Chest);
    let at = at.expect("the chest").at;
    desk.look_for_points(&camera, FREE, at, SIZE);
    let at = desk.posing.points.iter().find(|p| p.joint == Joint::Chest);
    assert!(desk.grab(at.expect("the chest").at, 1.0));
    desk.pull((-60.0, 10.0), false, false);
    assert_ne!(desk.posed().cloned(), first);
    assert!(desk.put_point_back());
    assert_eq!(desk.posed().cloned(), first);
    assert!(desk.undoes().1);
    // The numbers, and the joint put back.
    desk.posing.joint = Some(Joint::Chest);
    desk.set(Param::JointBend, 4.0);
    assert!((desk.get(Param::JointBend).expect("a number") - 4.0).abs() < 0.1);
    desk.reset_joint();
    let (now, was) = (desk.posed().cloned(), first.clone());
    let (now, was) = (now.expect("a row").as_key(), was.expect("a row").as_key());
    for b in [bone::SPINE, bone::CHEST, bone::HEAD] {
        assert!(now.turn[b].angle_between(was.turn[b]).to_degrees() < 0.2);
    }
    // And away with the whole of it.
    desk.drop_pose();
    assert!(!desk.poses());
    desk.undo(false);
    assert!(desk.poses());
    while desk.undoes().0 {
        desk.undo(false);
    }
    assert!(!desk.poses() && !desk.table.changed());
}

/// Every point of every weapon can be dragged every way: the feet that stand stay, the left hand
/// stays on, and nothing flies off.
#[test]
fn whatever_is_dragged_the_rest_holds() {
    for weapon in ["staff", "greataxe", "sword", "bow", "shield"] {
        let mut desk = guard_on(&place("drags"), weapon);
        desk.make_pose();
        for view in [View::Side, View::Front, View::Quarter] {
            let camera = camera(&desk, view);
            for joint in Joint::ALL {
                desk.look_for_points(&camera, FREE, (1000.0, 500.0), SIZE);
                if !desk.posing.points.iter().any(|p| p.joint == joint) {
                    assert_eq!(joint, Joint::Tip, "{weapon}");
                    continue;
                }
                let both = desk.posed().expect("a row").both;
                for (by, round) in [
                    ((120.0, 0.0), false),
                    ((-120.0, 0.0), false),
                    ((0.0, 160.0), false),
                    ((30.0, -160.0), false),
                    ((90.0, 0.0), true),
                ] {
                    let was = seen(&desk);
                    drag(&mut desk, &camera, joint, by, round);
                    let now = seen(&desk);
                    let what = format!("{weapon} {view:?} {joint:?} {by:?} {round}");
                    if !matches!(joint, Joint::Foot(_)) {
                        assert!(apart(&was, &now) < 0.3, "{what}: {}", apart(&was, &now));
                    }
                    let told = desk.told_of_points();
                    let says = told.iter().any(|(_, w)| w.contains("left"));
                    if both && now.off > 2.5 {
                        assert!(says, "{what}: {} cm off, {told:?}", now.off);
                    }
                    let all = desk.posed().expect("a row");
                    assert!(all.turns.values().flatten().all(|v| v.is_finite()));
                    desk.undo(false);
                }
            }
        }
    }
}

#[test]
fn a_hand_brings_the_weapon_and_a_foot_its_leg() {
    let mut desk = guard_on(&place("limbs"), "staff");
    desk.make_pose();
    desk.begin_standing();
    let camera = camera(&desk, View::Side);
    let was = seen(&desk);
    assert!(was.chest < 22.0 && was.off < 0.5);
    drag(&mut desk, &camera, Joint::Hand(false), (20.0, -60.0), false);
    let now = seen(&desk);
    assert!(now.off < 0.6 && apart(&was, &now) < 0.1);
    assert!(now.points.angle_between(was.points).to_degrees() < 1.0);
    // Far out of reach it stops where both arms end, and says so.
    drag(&mut desk, &camera, Joint::Hand(false), (900.0, 0.0), false);
    assert!(seen(&desk).off < 0.7);
    let told = desk.told_of_points();
    assert!(told[0].1.contains("Both arms end here"), "{told:?}");
    desk.undo(false);
    // The left hand slides along the weapon.
    let left = desk.posed().expect("a row").left;
    drag(&mut desk, &camera, Joint::Hand(true), (-20.0, 90.0), false);
    let slid = desk.posed().expect("a row").left;
    assert!(slid != left && seen(&desk).off < 0.7);
    // A foot goes where it is dragged, lifted and down again.
    let was = seen(&desk);
    drag(&mut desk, &camera, Joint::Foot(true), (90.0, -80.0), false);
    let now = seen(&desk);
    assert!(now.feet[0].x > was.feet[0].x + 2.0 && now.feet[0].z > was.feet[0].z + 2.0);
    assert!(now.feet[1].distance(was.feet[1]) < 0.05);
    let told = desk.told_of_points();
    assert!(
        told.iter()
            .any(|(j, w)| *j == Joint::Foot(true) && w.contains("off the floor"))
    );
    drag(&mut desk, &camera, Joint::Foot(true), (-80.0, 300.0), false);
    let now = seen(&desk);
    let floor = desk.shown()[1].pivots[bone::FOOT_L].z;
    assert!((now.feet[0].z - floor).abs() < 0.3);
}

/// Files that are not what this bench writes are left alone and said; what is taken away is put
/// aside; and what another hand wrote meanwhile is not lost.
#[test]
fn the_files_are_read_and_none_is_lost() {
    let path = place("files");
    let dir = folder_of(&path);
    let mut desk = guard_on(&path, "staff");
    desk.make_pose();
    desk.save();
    let row = desk.posed().cloned().expect("a row");
    let file = dir.join("staff_guard.toml");
    let text = std::fs::read_to_string(&file).expect("the file");
    assert_eq!(Posed::read(&text), Ok(row));
    // No key at all is the clip itself.
    let bare = "format = 1\nweapon = \"staff\"\naction = \"guard\"\nbase = \"game:idle\"\n";
    let bare = Posed::read(bare).expect("it reads");
    assert_eq!(bare.as_key(), gm_model::keyed::Key::NOTHING);
    std::fs::write(dir.join("sword_guard.toml"), format!("{text}\n[[key]]\n")).expect("a file");
    std::fs::write(dir.join("axe_guard.toml"), &text).expect("a file");
    let (_, all, odd) = Folder::open(dir.clone());
    assert_eq!((all.len(), odd.len()), (1, 2), "{odd:?}");
    // Somebody else's goes beside mine.
    std::fs::write(&file, format!("# mine\n{text}")).expect("a file");
    let camera = camera(&desk, View::Side);
    drag(&mut desk, &camera, Joint::Chest, (-60.0, 0.0), false);
    desk.save();
    assert!(!desk.said.1, "{}", desk.said.0);
    let other = std::fs::read_to_string(dir.join("staff_guard.toml.other-1"));
    assert!(other.expect("it is beside").starts_with("# mine"));
    // Taken away: the file is put aside, and the next start has everybody's.
    desk.drop_pose();
    desk.save();
    assert!(!file.exists() && dir.join("staff_guard.toml.taken-away-1").exists());
    assert!(!guard_on(&path, "staff").poses());
}

/// The screen with a pose of the weapon's own on it: its buttons are in the window, everybody's
/// numbers are gone, and the build's good word does not stand over it.
#[test]
fn the_screen_says_whose_it_is() {
    let mut desk = guard_on(&place("screen"), "staff");
    let look = |desk: &mut Desk, size: (f32, f32)| {
        let mut canvas = Recorder::with_bundle(size.0, size.1);
        let (mut state, input) = (UiState::default(), UiInput::default());
        let mut camera = Camera::new();
        let free = panel::free_of(size, f32::from(panel::scale_of(size)));
        let free = panel::bodies_of(free, f32::from(panel::scale_of(size)), None);
        camera.frames(desk, free);
        desk.look_for_points(&camera, free, (0.0, 0.0), size);
        let mut bench = panel::Panel::default();
        let mut ui = panel::begin(&mut canvas, &mut state, &input);
        bench.frame(&mut ui, &input, desk, &mut camera, false);
        ui.end();
        assert_eq!(state.duplicate_ids, Vec::<String>::new());
        assert_eq!(state.clipped, Vec::<String>::new());
        for seen in &state.seen {
            let r = seen.rect;
            let inside = r.x >= -0.5 && r.y >= -0.5 && r.x + r.w <= size.0 + 0.5;
            assert!(inside && r.y + r.h <= size.1 + 0.5, "{size:?}: {seen:?}");
        }
        state
    };
    let sizes = [(1920.0, 1080.0), SIZE];
    for size in sizes {
        let state = look(&mut desk, size);
        assert!(state.find_id("pose.own.make").is_some());
        assert!(state.find_id("pose.slider.forward").is_some());
    }
    desk.make_pose();
    for size in sizes {
        for joint in Joint::ALL.map(Some).into_iter().chain([None]) {
            desk.posing.joint = joint;
            let state = look(&mut desk, size);
            for id in [
                "pose.own.stand",
                "pose.own.give",
                "pose.joint.chest",
                "pose.save",
            ] {
                assert!(state.find_id(id).is_some(), "{id} {joint:?}");
            }
            assert!(state.find_id("pose.own.reset").is_some() == joint.is_some());
            assert!(state.find_id("pose.slider.forward").is_none());
            let words: Vec<&str> = state.seen.iter().map(|s| s.text.as_str()).collect();
            assert!(words.iter().any(|w| w.starts_with("Not in the game yet")));
            assert!(
                !words
                    .iter()
                    .any(|w| w.starts_with("The game's build would take it"))
            );
        }
        // On the run it is not seen, and that is said with the way back.
        desk.run(true);
        let state = look(&mut desk, size);
        assert!(state.find_id("pose.own.still").is_some());
        assert!(state.find_id("pose.slider.forward").is_some());
        desk.run(false);
    }
}
