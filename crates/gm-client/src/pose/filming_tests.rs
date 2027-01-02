//! A made-up take on its line, given to another, made the weapon's own and corrected
//! (`shelf.rs`, `filming.rs`, `extremes.rs`): a body that lifts its arms slowly, strikes in four
//! frames and lets them sink. No film of anybody is in it.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use glam::{Quat, Vec3};
use gm_model::Pose;
use gm_model::clips::{CLIP_MAGIC, Clip, DRIVEN, pack_frame};
use gm_model::rig::bone;

use super::acted::Mark;
use super::acted_tests::{WHOLE, whole};
use super::bodies::{CM, Drawn};
use super::desk::Desk;
use super::extremes::cut_of;
use super::filming::{Makes, With};
use super::joints::Joint;
use super::keying::{Part, as_file};
use super::panel::{self, Panel};
use super::posed::{Folder, STEP, folder_of, same};
use super::posing::Asks;
use super::shelf::day_of;
use super::takes_tests::{TAKE, put};
use super::tests::{Hands, copy, desk_on};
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
/// The frames, of 30 a second, in which the made-up blow comes down.
const DOWN: (usize, usize) = (45, 49);

/// Three seconds of it, `later` frames later than [`DOWN`]; `twirl`: in that frame the left hand
/// turns over at once.
fn blow(later: usize, twirl: Option<usize>) -> Vec<u8> {
    let frames = 91;
    let mut out = CLIP_MAGIC.to_vec();
    out.extend([1, 30]);
    out.extend((frames as u16).to_le_bytes());
    out.extend(0f32.to_le_bytes());
    let (from, to) = (DOWN.0 + later, DOWN.1 + later);
    for i in 0..frames {
        let up = match i {
            i if i < from => i as f32 / from as f32,
            i if i < to => 1.0 - 1.6 * (i - from) as f32 / (to - from) as f32,
            i => -0.6 + 0.6 * (i - to) as f32 / (frames - to) as f32,
        };
        let mut rot = [Quat::IDENTITY; DRIVEN];
        rot[bone::HIPS] = Quat::from_rotation_z(0.3 * (i as f32 * 0.05).sin());
        for (arm, out) in [(bone::UPPER_ARM_L, 1.0f32), (bone::UPPER_ARM_R, -1.0)] {
            rot[arm] = Quat::from_rotation_y(-0.9 * up)
                * Quat::from_rotation_z(-out * 1.1)
                * Quat::from_rotation_x(-out * 0.7);
            rot[arm + 1] = Quat::from_rotation_z(-out * 0.6);
        }
        if twirl.is_some_and(|f| i >= f) {
            rot[bone::HAND_L] = Quat::from_rotation_x(1.6);
        }
        out.extend(pack_frame(&rot, Vec3::ZERO));
    }
    out
}

fn put_blow(table: &Path, folder: &str, text: &str, clip: Vec<u8>) -> PathBuf {
    let dir = put(table, folder, text);
    std::fs::write(dir.join("clip.gmk"), clip).expect("the clip");
    dir
}

const FIRST: &str = "greataxe_greataxe-20261228-210407-body";

fn with_a_take(name: &str) -> (PathBuf, Desk) {
    let path = copy(&format!("filming-{name}"));
    put_blow(&path, FIRST, WHOLE, blow(0, None));
    let desk = desk_on(&path);
    (path, desk)
}

/// The take opened and made the Greataxe's own.
fn made(name: &str) -> (PathBuf, Desk) {
    let (path, mut desk) = with_a_take(name);
    desk.open_film(FIRST).expect("opened");
    desk.make_of_take(false);
    assert!(desk.moves_by_hand(), "{}", desk.said.0);
    desk.tick(0.0);
    (path, desk)
}

/// The most that a bone is turned between two poses, degrees, and a hand's weapon moved, cm.
fn off(a: &Drawn, b: &Drawn) -> (f32, f32) {
    let turned = |i: usize| a.pose.rot[i].angle_between(b.pose.rot[i]).to_degrees();
    let end = |d: &Drawn| d.right.transform_point3(Vec3::X * 20.0);
    let moved = end(a).distance(end(b)) * CM;
    ((0..DRIVEN).map(turned).fold(0.0, f32::max), moved)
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

fn all_of(desk: &Desk) -> Vec<Drawn> {
    let last = (desk.long().0 / STEP).round() as usize;
    (0..=last).map(|i| desk.drawn_at(i as f32 * STEP)).collect()
}

/// Every file under a folder with its bytes.
fn files(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut out = BTreeMap::new();
    for entry in std::fs::read_dir(dir).expect("a folder").flatten() {
        let path = entry.path();
        match path.is_dir() {
            true => out.extend(files(&path)),
            false => {
                out.insert(path.clone(), std::fs::read(&path).expect("a file"));
            }
        }
    }
    out
}

/// Without a key of his it is the take between its marks: every bone, the weapon, and the left hand
/// from when to when his was on it, on each body, at the film's frames and between them.
#[test]
fn an_own_one_without_keys_is_the_take_between_its_marks() {
    let (path, mut desk) = with_a_take("exact");
    desk.open_film(FIRST).expect("opened");
    let bodies = desk.bodies.len();
    let from = 0.5;
    let mut was = Vec::new();
    for body in 0..bodies {
        desk.actor = Some(body);
        let all = (0..=120).map(|i| desk.acting(false, from + i as f32 * STEP).expect("his"));
        was.push(all.collect::<Vec<_>>());
    }
    desk.make_of_take(false);
    assert!(desk.own_keys().iter().all(|k| k.is_bare()));
    assert!((desk.long().0 - 2.0).abs() < 1e-3, "{}", desk.long().0);
    let row = desk.posed().cloned().expect("a row");
    assert_eq!(
        row.when,
        [(0.5, 1.5)],
        "his left hand, from 1.0 to 2.0 of the film"
    );
    let mut held = 0;
    for (body, was) in was.iter().enumerate() {
        desk.three[1] = body;
        for (i, was) in was.iter().enumerate() {
            let now = desk.drawn_at(i as f32 * STEP);
            let (turned, moved) = off(was, &now);
            assert!(
                turned < 0.15 && moved < 0.1,
                "{body} {i}: {turned} degrees, {moved} cm"
            );
            assert_eq!(was.second, now.second, "{body} {i}");
            held += usize::from(now.second);
        }
    }
    assert!((bodies * 60..bodies * 80).contains(&held), "{held}");
    // Saved, it is there again to the number, and knows its film.
    desk.save();
    assert!(!desk.said.1, "{}", desk.said.0);
    let (_, all, odd) = Folder::open(folder_of(&path));
    assert_eq!((all.get("greataxe_greataxe"), odd.len()), (Some(&row), 0));
    let mut again = desk_on(&path);
    again.open_line("greataxe_greataxe");
    again.tick(0.0);
    assert!(again.has_film() && again.film_size() == Some((9, 16)));
    // The film is in step: the second of the movement is that of the clip less where it was cut.
    again.stand_at(1.0);
    let frame = again.film().expect("a film").0;
    assert_eq!(frame, 5, "1.5 s at 3 pictures a second");
    // Its film gone, the movement is whole, and that is said.
    let gone = path.with_file_name("takes").join(FIRST);
    std::fs::rename(&gone, path.with_file_name("elsewhere")).expect("moved");
    let mut again = desk_on(&path);
    again.open_line("greataxe_greataxe");
    again.tick(0.0);
    assert!(!again.has_film() && again.film_is_gone().is_some());
    assert_eq!(again.posed(), Some(&row));
}

/// One pose corrected changes nothing before the key before it, nor after the key after it; what
/// is the film's and what is his is said; and it is given back to the film.
#[test]
fn a_corrected_pose_of_a_film_stays_between_its_neighbours() {
    let (_, mut desk) = made("corrected");
    let was = all_of(&desk);
    let times: Vec<f32> = desk.own_keys().iter().map(|k| k.t).collect();
    assert!((4..=10).contains(&times.len()), "{times:?}");
    let middle = times.len() / 2;
    desk.go_to(middle);
    let says = |d: &Desk| d.words_of_here().expect("words");
    assert!(
        says(&desk).contains("changes nothing yet"),
        "{}",
        says(&desk)
    );
    drag(&mut desk, Joint::Chest, (-80.0, -10.0));
    assert_eq!(desk.own_keys().len(), times.len(), "no key was added");
    assert!(
        says(&desk).contains("is your correction"),
        "{}",
        says(&desk)
    );
    let mut most = 0.0f32;
    for (i, (was, now)) in was.iter().zip(all_of(&desk)).enumerate() {
        let t = i as f32 * STEP;
        let (turned, moved) = off(was, &now);
        if t <= times[middle - 1] + 1e-3 || t >= times[middle + 1] - 1e-3 {
            assert!(turned < 0.15 && moved < 0.1, "{t}: {turned}, {moved}");
        }
        most = most.max(turned);
    }
    assert!(most > 5.0, "{most}");
    // As he was filmed it is seen with it, there and nowhere else.
    desk.go_to(middle);
    let ghost = desk.companion().expect("the filmed body");
    let (turned, moved) = off(&was[(desk.t / STEP).round() as usize], &ghost);
    assert!(turned < 0.15 && moved < 0.1, "{turned} {moved}");
    desk.go_to(0);
    assert!(desk.companion().is_none(), "there the two are one");
    desk.see_with(With::Beside);
    assert!(desk.companion().is_some() && desk.stands_beside());
    desk.sees_the_game();
    assert!(desk.posing.with == With::Game && desk.companion().is_some());
    desk.go_to(middle);
    desk.clear_key();
    let last = all_of(&desk);
    assert!(was.iter().zip(&last).all(|(a, b)| off(a, b).0 < 0.15));
}

/// The gold marks begin about the blow, and wherever they are the game's wind-up ends on the first
/// and its cut on the second: filmed at whatever pace, it is played at the skill's.
#[test]
fn play_puts_the_marks_on_the_skill_s_times() {
    let (_, mut desk) = made("times");
    let [strike, rest] = desk.posed().and_then(|p| p.marks).expect("marks");
    // (The blow comes down from 1.5 to 1.63 of the clip, and that is cut at 0.5.)
    assert!((0.9..=1.05).contains(&strike), "{strike}");
    assert!((1.1..=1.25).contains(&rest), "{rest}");
    let act = desk.strikes().expect("a blow").act;
    for marks in [None, Some((0.7, 1.4))] {
        if let Some((strike, rest)) = marks {
            desk.set_part(Part::Strike, strike);
            desk.set_part(Part::Rest, rest);
        }
        let [strike, rest] = desk.posed().and_then(|p| p.marks).expect("marks");
        let near = |a: f32, b: f32| assert!((a - b).abs() < 0.01, "{a} {b}");
        near(desk.second_in_game(act.windup), strike);
        near(desk.second_in_game(act.windup + act.active), rest);
        near(desk.second_in_game(act.windup * 0.5), strike * 0.5);
        let words = desk.words_of_times();
        let said = format!("wind-up filmed {strike:.2} s, played {:.2}", act.windup);
        assert!(words.contains(&said), "{words}");
    }
    // Played, the last moment comes with the skill's own.
    desk.stand_at(0.0);
    desk.play();
    let whole = act.windup + act.active + act.recover;
    (0..(whole * 0.98 * 120.0) as usize).for_each(|_| desk.tick(1.0 / 120.0));
    assert!(desk.t > rest, "{}", desk.t);
    desk.play();
    // What is over before it is shown is said, and can be cut off; so is a pose too short to see.
    let shown = desk.second_in_game(whole);
    if desk.long().0 - shown > 0.1 {
        assert!(desk.told_of_haste().expect("words").contains("never seen"));
        desk.end_where_it_is_left();
        assert!((desk.long().0 - shown).abs() < 0.05);
        let told = desk.told_of_haste().unwrap_or_default();
        assert!(!told.contains("never seen"), "{told}");
        desk.undo(false);
    }
    let t = desk.posed().and_then(|p| p.marks).expect("marks")[0];
    for i in 1..4 {
        desk.stand_at(t * 0.5 + i as f32 * STEP * 2.0);
        desk.add_key();
    }
    let told = desk.told_of_haste().expect("words");
    assert!(told.contains("Too fast to be seen"), "{told}");
}

/// Proposed keys change nothing, whatever he set before; his own and those beside them stay.
#[test]
fn proposed_keys_change_nothing() {
    let (_, mut desk) = made("proposed");
    let middle = desk.own_keys().len() / 2;
    desk.go_to(middle);
    drag(&mut desk, Joint::Chest, (-80.0, -10.0));
    let his = desk.own_keys()[middle].clone();
    let beside = [middle - 1, middle + 1].map(|i| desk.own_keys()[i].t);
    for t in [0.05, 0.1, 1.9] {
        desk.stand_at(t);
        desk.add_key();
    }
    let was = all_of(&desk);
    desk.propose_keys();
    let now = desk.own_keys().to_vec();
    assert!(now.contains(&his) && beside.iter().all(|t| now.iter().any(|k| same(k.t, *t))));
    for (i, (was, now)) in was.iter().zip(all_of(&desk)).enumerate() {
        let (turned, moved) = off(was, &now);
        assert!(turned < 0.1 && moved < 0.1, "{i}: {turned}, {moved}");
    }
    // One stands where the arms are highest, before they come down.
    let top = 1.5 - 0.5;
    assert!(now.iter().any(|k| (k.t - top).abs() < 0.11), "{now:?}");
    // Asked again it is the same, and no step of the undo.
    let undone = desk.undoes();
    desk.propose_keys();
    assert_eq!(desk.own_keys(), now);
    assert_eq!(desk.undoes(), undone);
}

/// A hand that turns over within a frame of the film turns slowly in the movement that is made of
/// it, and that is said. One that was made before the bench did so has a mark at that frame, with
/// the hand's name, and a button that cures it and leaves his keys.
#[test]
fn a_hand_that_turns_over_turns_slowly_or_is_marked() {
    let (path, mut desk) = with_a_take("twirls");
    desk.open_film(FIRST).expect("opened");
    desk.make_of_take(false);
    desk.tick(0.0);
    assert!(desk.leaps().is_empty(), "{:?}", desk.leaps());
    // (At 2.4 s his left hand is off the weapon: it turns by itself.)
    let dir = path.with_file_name("takes").join(FIRST);
    std::fs::write(dir.join("clip.gmk"), blow(0, Some(72))).expect("written");
    desk.open_film(FIRST).expect("opened");
    desk.make_of_take(false);
    desk.tick(0.0);
    assert!(desk.leaps().is_empty(), "{:?}", desk.leaps());
    let told = desk.words_of_steadied().expect("it is said");
    assert!(
        told.contains("The left hand turns slowly") && told.contains("The film"),
        "{told}"
    );
    // As an older file has it: the film to the byte.
    let clip = Clip::from_source("twirl", &blow(0, Some(72))).expect("a clip");
    let (from, _) = desk
        .posed()
        .and_then(|p| Some((p.cut.as_ref()?.from, ())))
        .expect("cut");
    let first = (from * 30.0).round() as usize;
    let frames = (desk.long().0 * 30.0).round() as usize;
    let mut old = desk.posed().cloned().expect("a movement");
    old.base = as_file("twirl", &clip.cut(first, first + frames));
    old.steadied = Default::default();
    old.keys[1].turns.insert("chest".into(), [0.0, 9.0, 0.0]);
    desk.put_posed(old.clone());
    desk.tick(0.0);
    let leaps = desk.leaps().to_vec();
    assert_eq!(leaps.len(), 1, "{leaps:?}");
    // (Within a frame of 30 a second there are two of 60: it is one or the other.)
    assert!((leaps[0].t - 1.9).abs() < 0.04, "{leaps:?}");
    let (what, by) = leaps[0].what[0];
    assert!(
        what == "left hand" && by > 30.0 && leaps[0].what.len() == 1,
        "{leaps:?}"
    );
    desk.stand_at(leaps[0].t);
    let words = desk.told_of_leaps().expect("words");
    assert!(words.contains("the left hand turns"), "{words}");
    desk.stand_at(0.0);
    assert!(desk.told_of_leaps().expect("words").contains("orange mark"));
    assert!(desk.can_steady());
    let was: Vec<_> = old.keys.iter().map(|k| desk.drawn_at(k.t)).collect();
    desk.steady_it();
    desk.tick(0.0);
    assert!(
        desk.leaps().is_empty() && !desk.can_steady(),
        "{:?}",
        desk.leaps()
    );
    let now = desk.posed().cloned().expect("a movement");
    assert_eq!(now.keys[1].turns["chest"], [0.0, 9.0, 0.0]);
    let there = off(&was[1], &desk.drawn_at(old.keys[1].t));
    assert!(there.0 < 0.5 && there.1 < 0.1, "{there:?}");
    desk.undo(false);
    assert_eq!(desk.posed(), Some(&old));
}

/// Another take of the same action under his keys: each at its share of the wind-up, the cut and
/// the rest, with how far it is from the new film; and one Undo brings the old film back.
#[test]
fn another_take_keeps_his_keys() {
    let (path, mut desk) = made("instead");
    let [strike, _] = desk.posed().and_then(|p| p.marks).expect("marks");
    desk.stand_at(strike);
    drag(&mut desk, Joint::Chest, (-80.0, -10.0));
    let at = desk.stop_here().expect("a key");
    let turns = desk.own_keys()[at].turns.clone();
    let was = desk.posed().cloned();
    let second = "greataxe_greataxe-20261229-101500-body";
    put_blow(&path, second, WHOLE, blow(12, None));
    desk.tick(5.0);
    let words = desk.words_of_films("greataxe_greataxe");
    assert_eq!(
        words.as_deref(),
        Some("2 takes, last 29 Dec 10:15: whole body")
    );
    desk.open_newest("greataxe_greataxe");
    assert_eq!(desk.makes_of_take(), Ok(Makes::Instead(1)));
    desk.make_of_take(true);
    let [now, _] = desk.posed().and_then(|p| p.marks).expect("marks");
    assert!((now - strike - 0.4).abs() < 0.07, "{strike} {now}");
    let key = desk.own_keys().iter().find(|k| !k.is_bare()).cloned();
    let key = key.expect("his key");
    assert!(same(key.t, now) && key.turns == turns, "{} {now}", key.t);
    let said = &desk.said.0;
    assert!(
        said.contains("from the new film: key") && said.contains(" cm ("),
        "{said}"
    );
    desk.undo(false);
    assert_eq!(desk.posed().cloned(), was);
    // The same film cut elsewhere: a key stays at its picture, one outside is gone, and that is said.
    desk.open_film(FIRST).expect("opened");
    assert_eq!(desk.makes_of_take(), Ok(Makes::There));
    desk.mark(Mark::Start, 1.0);
    desk.make_of_take(true);
    let key = desk.own_keys().iter().find(|k| !k.is_bare()).cloned();
    assert!(same(key.expect("his key").t, strike - 0.5));
    desk.undo(false);
    desk.open_film(FIRST).expect("opened");
    desk.mark(Mark::Start, 2.0);
    desk.make_of_take(true);
    assert!(
        desk.said.0.contains("1 key") || desk.said.0.contains("One key"),
        "{}",
        desk.said.0
    );
    assert!(desk.own_keys().iter().all(|k| k.is_bare()));
}

/// One that is his own but came of no film: its keys fit no film, and are asked for.
#[test]
fn what_is_thrown_away_is_asked_first() {
    let (_, mut desk) = with_a_take("asked");
    desk.open_line("greataxe_greataxe");
    desk.make_pose();
    desk.go_to(1);
    drag(&mut desk, Joint::Chest, (-60.0, 0.0));
    desk.open_film(FIRST).expect("opened");
    assert_eq!(desk.makes_of_take(), Ok(Makes::Anew(1)));
    let mut h = Hands::on(desk);
    h.click("pose.take.own");
    assert_eq!(h.desk.posing.asks, Some(Asks::Film));
    assert!(h.state.shows("Begin anew from this take?"));
    h.click("pose.take.own.no");
    assert!(h.desk.alone() && h.desk.posing.asks.is_none());
    h.click("pose.take.own");
    h.click("pose.take.own.yes");
    assert!(!h.desk.alone() && h.desk.posed().is_some_and(|p| p.cut.is_some()));
    h.desk.undo(false);
    assert!(h.desk.posed().is_some_and(|p| p.cut.is_none()));
}

/// To the end of the list at the left, by the wheel over it.
fn down_the_list(h: &mut Hands) {
    h.input.cursor = (100.0, 500.0);
    h.input.wheel = -100.0;
    h.frame();
    h.frame();
}

/// A take is on the line that its words name; one whose name fits none is given to one. That is
/// written beside `my-moves/`, read again, and no file of any take is another.
#[test]
fn a_take_is_given_to_a_line() {
    let path = copy("filming-given");
    let loose = "overhead-20261228-184815";
    put(&path, loose, TAKE);
    put(&path, "greataxe_greataxe-20261228-210407", TAKE);
    put_blow(&path, FIRST, WHOLE, blow(0, None));
    let all = path.with_file_name("takes");
    let before = files(&all);
    let mut h = Hands::on(desk_on(&path));
    // (One film with the weapon's path and with the whole body is one take.)
    let words = |h: &Hands, line: &str| h.desk.words_of_films(line);
    let axe = words(&h, "greataxe_greataxe");
    assert_eq!(axe.as_deref(), Some("1 take, 28 Dec 21:04: whole body"));
    assert!(h.state.shows("Filmed takes (1 not given)"));
    down_the_list(&mut h);
    assert!(h.state.shows("Filmed, not given to an action yet"));
    h.click(&format!("pose.give.{}", loose.replace('-', "_")));
    assert!(h.state.shows("Give it to: pick a weapon"));
    down_the_list(&mut h);
    h.click("pose.weapon.warhammer");
    assert!(h.state.shows("Give it to: press a line"));
    // How the fist holds it is no movement: said, and it is still to be given.
    h.click("pose.do.warhammer_grip");
    assert!(h.desk.said.1 && h.desk.gives.is_some(), "{}", h.desk.said.0);
    h.click("pose.do.warhammer_warhammer");
    assert!(
        h.desk.gives.is_none() && !h.desk.said.1,
        "{}",
        h.desk.said.0
    );
    assert_eq!(h.desk.name_here(), "warhammer_warhammer");
    let axe = words(&h, "warhammer_warhammer");
    assert_eq!(axe.as_deref(), Some("1 take, 28 Dec 18:48: weapon only"));
    assert_eq!(files(&all), before);
    // Read again: there still.
    let file = path.with_file_name("my-takes.toml");
    assert!(
        std::fs::read_to_string(&file)
            .expect("the file")
            .contains(loose)
    );
    let mut again = desk_on(&path);
    assert_eq!(again.films_of("warhammer_warhammer").len(), 1);
    assert!(again.shelves.loose.is_empty());
    // Opened from its line, with the weapon it was given to; that it has no body is said.
    again.open_newest("warhammer_warhammer");
    assert_eq!(again.weapon, "warhammer");
    assert!(again.said.0.contains("no body"), "{}", again.said.0);
    // And taken back.
    again.take_film_back(loose);
    assert_eq!(again.shelves.loose.len(), 1);
    assert_eq!(desk_on(&path).shelves.loose.len(), 1);
    // A file that cannot be read is left as it is, and says so.
    std::fs::write(&file, "format = 7\n").expect("written");
    let mut odd = desk_on(&path);
    assert!(
        odd.said.1 && odd.said.0.contains("my-takes.toml"),
        "{}",
        odd.said.0
    );
    let to = odd
        .action_named("warhammer", "warhammer_warhammer")
        .expect("a line");
    assert!(odd.give_film(loose, "warhammer", &to).is_err());
    assert_eq!(
        std::fs::read_to_string(&file).expect("the file"),
        "format = 7\n"
    );
    assert_eq!(files(&all), before);
}

/// A whole body given to something else: a parry can have it, and has no gold marks; what goes
/// round cannot, and it is said why.
#[test]
fn a_take_given_to_what_is_no_blow() {
    let (_, mut desk) = with_a_take("states");
    let film = "greataxe_greataxe-20261228-210407";
    for (line, can) in [
        ("staff_parry", true),
        ("staff_jog", false),
        ("staff_guard", false),
    ] {
        let a = desk.action_named("staff", line).expect(line);
        desk.give_film(film, "staff", &a).expect("given");
        desk.open_newest(line);
        assert!(desk.alone() && desk.weapon == "staff", "{}", desk.said.0);
        match (desk.makes_of_take(), can) {
            (Ok(Makes::New(words)), true) => assert!(words.contains("own parry"), "{words}"),
            (Err(why), false) => assert!(why.contains("goes round"), "{why}"),
            (other, _) => panic!("{line}: {other:?}"),
        }
    }
    desk.open_newest("staff_guard");
    let a = desk.action_named("staff", "staff_parry").expect("a parry");
    desk.give_film(film, "staff", &a).expect("given");
    desk.open_newest("staff_parry");
    desk.make_of_take(false);
    let row = desk.posed().expect("a row");
    assert_eq!((row.key().as_str(), row.marks), ("staff_parry", None));
    assert!((desk.long().0 - 2.0).abs() < 1e-3);
}

/// The screen of it at each of the window's sizes: nothing is cut, and no two things have one name.
#[test]
fn the_screen_of_a_filmed_movement() {
    let (path, desk) = with_a_take("screen");
    put(&path, "overhead-20261228-184815", TAKE);
    put_blow(
        &path,
        "greataxe_greataxe-20261229-101500-body",
        WHOLE,
        blow(12, Some(72)),
    );
    let mut h = Hands::on(desk);
    h.desk.tick(5.0);
    h.click("pose.weapon.greataxe");
    h.click("pose.filmed.greataxe_greataxe");
    assert!(h.desk.alone() && h.state.shows("Filmed for greataxe_greataxe"));
    h.click("pose.take.own");
    h.desk.tick(0.1);
    h.frame();
    assert!(h.desk.moves_by_hand() && h.state.shows("Seen as filmed"));
    // (The hand that turns over in this take turns slowly, and no mark is left of it.)
    assert!(h.state.shows("Propose keys") && h.state.find_id("pose.leap.1").is_none());
    assert!(h.desk.words_of_steadied().is_some());
    h.click("pose.with.beside");
    assert!(h.desk.stands_beside() && h.state.shows("As you were filmed"));
    h.click("pose.with.game");
    assert!(h.state.shows("The game's, today"));
    h.click("pose.film.turn");
    assert!((h.camera.turn - 86.4).abs() < 1e-3);
    h.click("pose.own.film");
    assert!(h.desk.alone() && h.state.shows("This very cut is under the keys"));
    h.click("pose.take.own");
    assert!(!h.desk.alone() && h.desk.poses());
    for size in [
        (1280.0, 720.0),
        (1920.0, 1080.0),
        (2560.0, 1384.0),
        (2560.0, 1440.0),
    ] {
        for (with, weapons, take) in [
            (With::Ghost, false, false),
            (With::Beside, true, false),
            (With::Game, false, false),
            (With::Nothing, false, true),
        ] {
            h.desk.see_with(with);
            if take {
                h.desk.open_newest("greataxe_greataxe");
            }
            let mut canvas = Recorder::with_bundle(size.0, size.1);
            let mut state = UiState::default();
            let (mut camera, mut bench) = (Camera::new(), Panel::default());
            bench.names.weapons = weapons;
            for _ in 0..2 {
                let input = UiInput::default();
                let mut ui = panel::begin(&mut canvas, &mut state, &input);
                bench.frame(&mut ui, &input, &mut h.desk, &mut camera, false);
                ui.end();
                assert_eq!(state.duplicate_ids, Vec::<String>::new(), "{size:?}");
                assert_eq!(state.clipped, Vec::<String>::new(), "{size:?}");
            }
            if take {
                h.desk.close_take();
                h.desk.open_line("greataxe_greataxe");
                h.desk.tick(0.0);
            }
        }
    }
}

#[test]
fn a_cut_is_found_by_the_weapon_s_pace() {
    // Slowly up, still, four frames down, slowly on.
    let mut y = 0.0;
    let mut tips = vec![Vec3::ZERO];
    for step in [1.0; 20]
        .into_iter()
        .chain([0.0; 5])
        .chain([-12.0; 4])
        .chain([1.0; 20])
    {
        y += step;
        tips.push(Vec3::Z * y);
    }
    let (from, to, fastest) = cut_of(&tips);
    assert!(
        (24..=26).contains(&from) && (28..=30).contains(&to),
        "{from} {to}"
    );
    assert!((from..to).contains(&fastest));
    assert_eq!(cut_of(&[]), (0, 0, 0));
    assert_eq!(cut_of(&[Vec3::ZERO; 5]).2, 3);
}

#[test]
fn a_day_is_read_out_of_a_folder_s_name() {
    let words = |folder: &str| day_of(folder).map(|d| d.1);
    assert_eq!(
        words("overhead-20261228-184815-2").as_deref(),
        Some("28 Dec 18:48")
    );
    assert_eq!(
        words("sword_illusion_slash-20270105-090000").as_deref(),
        Some("5 Jan 09:00")
    );
    for odd in [
        "one",
        "axe-2026",
        "axe-20261328-184815",
        "axe-2026122x-184815",
    ] {
        assert_eq!(words(odd), None, "{odd}");
    }
}

/// Of the made-up take itself: the bench reads it, and its blow comes down when it is said to.
#[test]
fn the_made_up_take_is_whole() {
    let (_, desk) = with_a_take("itself");
    let dir = desk.table.path().with_file_name("takes").join(FIRST);
    let take = whole(&desk, &dir).expect("the take");
    let up = |i: usize| -> Pose { take.clip.sample(i as f32 / 30.0, 1.0) };
    let far = up(DOWN.0).rot[bone::UPPER_ARM_R].angle_between(up(DOWN.1).rot[bone::UPPER_ARM_R]);
    assert!(far.to_degrees() > 60.0);
}

/// Of the line on the bench every take is a press away, and one of the weapon alone can be given
/// to another line there: its page has no button for that.
#[test]
fn every_take_of_the_line_is_there() {
    let path = copy("filming-every");
    let text = TAKE.replace(
        "show = ",
        "weapon = \"warhammer\"\nskill = \"warhammer\"\nshow = ",
    );
    put(&path, "warhammer_warhammer-20261228-184815", &text);
    put(&path, "warhammer_warhammer-20261228-190000", &text);
    let mut h = Hands::on(desk_on(&path));
    down_the_list(&mut h);
    h.click("pose.weapon.warhammer");
    h.click("pose.do.warhammer_warhammer");
    let words = h.desk.words_of_films("warhammer_warhammer");
    assert_eq!(
        words.as_deref(),
        Some("2 takes, last 28 Dec 19:00: weapon only")
    );
    h.click("pose.film.of.warhammer_warhammer_20261228_184815");
    assert!(h.desk.film_size().is_some(), "{}", h.desk.said.0);
    h.click("pose.give.warhammer_warhammer_20261228_184815");
    assert!(h.desk.gives.is_some());
    h.click("pose.give.keep");
    assert!(h.desk.gives.is_none());
}
