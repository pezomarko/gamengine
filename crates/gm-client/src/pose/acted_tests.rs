//! His whole body, filmed (`whole.rs`, `acted.rs`, `stage.rs`): a take of the format 2 made here,
//! of a clip that turns him about and a film of three colours; read, played, cut, compared, and
//! every wrong one with its words.

use std::path::{Path, PathBuf};

use glam::{Quat, Vec3};
use gm_model::clips::{CLIP_MAGIC, Clip, DRIVEN, pack_frame};
use gm_model::rig::bone;
use gm_model::skin_matrices;

use super::acted::Mark;
use super::chooser::{Asks, Chooser};
use super::desk::Desk;
use super::filming::Makes;
use super::moves::Move;
use super::panel;
use super::plays::{Kind, Player, Who};
use super::take::{Either, either};
use super::takes_tests::{TAKE, put};
use super::tests::{Hands, copy, desk_on};
use super::whole::Whole;
use crate::ui::tests::Recorder;
use crate::ui::{UiInput, UiState};

pub(super) const WHOLE: &str = r#"
format = 2
name = "greataxe_greataxe, 28 Dec 21:04"
show = "greataxe"
weapon = "greataxe"
skill = "greataxe"
body = "clip.gmk"
fps = 3
frames = 9
start = 0.5
end = 2.5
faces = 86.4   # beside the wall
hands = [23.4, 6.2]
both = [1.0, 2.0]
hidden = "Your arms and legs were in sight nearly all the time."

[film]
clip = "a.mp4"
fps = 120
"#;

/// A clip of so many seconds at 30 a second: he turns about once in ten seconds, his hands before
/// him where he would hold something.
fn clip(secs: usize) -> Vec<u8> {
    let frames = secs * 30 + 1;
    let mut out = CLIP_MAGIC.to_vec();
    out.extend([1, 30]);
    out.extend((frames as u16).to_le_bytes());
    out.extend(0f32.to_le_bytes());
    for i in 0..frames {
        let mut rot = [Quat::IDENTITY; DRIVEN];
        rot[bone::HIPS] = Quat::from_rotation_z(i as f32 / 300.0 * std::f32::consts::TAU);
        for (arm, out) in [(bone::UPPER_ARM_L, 1.0f32), (bone::UPPER_ARM_R, -1.0)] {
            // (Out of the T-pose forward and down, and the forearms towards each other.)
            rot[arm] = Quat::from_rotation_z(-out * 1.1) * Quat::from_rotation_x(-out * 0.7);
            rot[arm + 1] = Quat::from_rotation_z(-out * 0.6);
        }
        out.extend(pack_frame(&rot, Vec3::ZERO));
    }
    out
}

/// A whole take beside a table.
fn put_whole(table: &Path, folder: &str, text: &str) -> PathBuf {
    let dir = put(table, folder, text);
    std::fs::write(dir.join("clip.gmk"), clip(3)).expect("the clip");
    dir
}

pub(super) fn whole(desk: &Desk, dir: &Path) -> Result<Whole, String> {
    either(dir, &desk.table.rows.blows).map(|take| match take {
        Either::Whole(take) => *take,
        Either::Path(_) => panic!("a take of the weapon's path"),
    })
}

fn opened(what: &str, text: &str) -> (Desk, PathBuf) {
    let path = copy(what);
    let dir = put_whole(&path, "one", text);
    let mut desk = desk_on(&path);
    let take = whole(&desk, &dir).expect("the take");
    desk.open_whole(take).expect("opened");
    (desk, dir)
}

/// The way the hips of the body face, degrees to its left.
fn faces(desk: &Desk) -> f32 {
    let ahead = desk.drawn(false)[1].pose.rot[bone::HIPS] * Vec3::X;
    ahead.y.atan2(ahead.x).to_degrees()
}

/// How far the left palm is from the weapon's haft, units, and how far up it from its butt.
fn left_palm(desk: &Desk) -> (f32, f32) {
    let (body, drawn) = (desk.shown()[1], &desk.drawn(false)[1]);
    let skin = skin_matrices(&body.pivots, body.mask, &drawn.pose);
    let palm = skin[bone::PROP_L].transform_point3(body.pivots[bone::PROP_L]);
    let at = drawn.right.inverse().transform_point3(palm);
    let butt = desk.set.grip_of(&desk.weapon).expect("a grip").outline.lo;
    (Vec3::new(0.0, at.y, at.z).length(), at.x - butt)
}

#[test]
fn his_whole_body_is_played_with_the_film_in_step() {
    let (mut desk, _) = opened("whole-played", WHOLE);
    assert_eq!((desk.weapon.as_str(), desk.alone()), ("greataxe", true));
    // (Of the three bodies the tests have, the one in the middle.)
    assert_eq!(desk.shown()[1].key, "sorceress");
    // It stands at its start; the clip turns by 36 degrees a second, whatever the skill takes.
    for (t, frame) in [(0.5, 2), (1.0, 3), (2.0, 6), (2.6, 8), (9.0, 8)] {
        desk.stand_acted(t);
        let turned = faces(&desk);
        assert!((turned - 36.0 * t.min(3.0)).abs() < 0.5, "{t}: {turned}");
        assert_eq!(
            desk.film().map(|(at, seen)| (at, seen.is_ok())),
            Some((frame, true))
        );
    }
    // Played: from the mark to the mark, a rest, and again.
    desk.play();
    assert_eq!(desk.acted().map(|a| a.t), Some(0.5));
    for _ in 0..19 {
        desk.tick(0.1);
    }
    let t = |d: &Desk| d.acted().expect("a take").t;
    assert!((t(&desk) - 2.4).abs() < 1e-3, "{}", t(&desk));
    desk.tick(0.3);
    assert_eq!(t(&desk), 2.5);
    desk.tick(0.3);
    assert_eq!((t(&desk), desk.playing), (0.5, true));
    desk.speed = 0.25;
    desk.tick(0.4);
    assert!((t(&desk) - 0.6).abs() < 1e-3);
    // Once: it is where it was begun from again.
    (desk.looped, desk.speed) = (false, 1.0);
    desk.stand_acted(1.0);
    desk.play();
    (0..30).for_each(|_| desk.tick(0.1));
    assert_eq!((t(&desk), desk.playing), (1.0, false));
    // Nothing of it is in a table, and what was on the bench before is there again.
    assert!(!desk.table.changed() && desk.undoes() == (false, false));
    desk.close_take();
    assert!(!desk.alone() && desk.film_size().is_none() && desk.strikes().is_some());
}

#[test]
fn both_hands_are_on_it_while_his_were_and_where_they_were() {
    let (mut desk, _) = opened("whole-hands", WHOLE);
    let cm = super::bodies::CM;
    for i in 0..desk.bodies.len() {
        desk.actor = Some(i);
        for t in [1.0, 1.2, 1.5, 2.0] {
            desk.stand_acted(t);
            let (off, up) = left_palm(&desk);
            let key = desk.bodies[i].key.clone();
            assert!(desk.drawn(false)[1].second, "{key} at {t}");
            // (The haft lies on the palm, so its middle is that much out of it.)
            assert!(off < 3.2, "{key} at {t}: {off} from the haft");
            // (And lies across it as a hand does, so its middle is a little up or down it.)
            assert!((up * cm - 6.2).abs() < 6.0, "{key} at {t}: {} cm", up * cm);
        }
        // Neither hand turns over: his clip's turn by half a degree in a frame, and theirs by little.
        let mut was = None;
        for k in 0..180 {
            desk.stand_acted(k as f32 / 60.0);
            let pose = desk.drawn(false)[1].pose;
            let skin = skin_matrices(&desk.bodies[i].pivots, desk.bodies[i].mask, &pose);
            let now = [bone::HAND_L, bone::HAND_R].map(|b| Quat::from_mat4(&skin[b]));
            for (a, b) in was.replace(now).unwrap_or(now).iter().zip(now) {
                let turned = a.angle_between(b).to_degrees();
                assert!(turned < 2.0, "{turned} degrees in a frame, frame {k}");
            }
        }
        for t in [0.5, 0.8, 2.2] {
            desk.stand_acted(t);
            assert!(
                !desk.drawn(false)[1].second,
                "his left hand was off it at {t}"
            );
        }
    }
    // It is said whose way of holding it that is.
    let told = desk.told_of_acted().join(" ");
    for words in [
        "the right hand before the left, 17 cm apart",
        "its left hand before the other",
    ] {
        assert!(told.contains(words), "{told}");
    }
    // Held in one hand all the while: the other is the film's, and that is said.
    let (desk, _) = opened("whole-one-hand", &WHOLE.replace("both = [1.0, 2.0]\n", ""));
    let told = desk.told_of_acted().join(" ");
    assert!(told.contains("Your left hand was not on it"), "{told}");
}

#[test]
fn the_two_marks_cut_it_and_are_kept() {
    let (mut desk, dir) = opened("whole-marks", WHOLE);
    let marks = |d: &Desk| d.acted().expect("a take").take.marks;
    desk.mark(Mark::Start, 1.0);
    desk.mark(Mark::End, 0.2);
    assert_eq!(marks(&desk), (1.0, 1.1), "a little is left between them");
    desk.mark(Mark::End, 7.0);
    desk.mark(Mark::Start, 2.99);
    assert!((marks(&desk).0 - 2.9).abs() < 1e-4 && marks(&desk).1 == 3.0);
    desk.mark(Mark::Start, 1.25);
    desk.keep_marks();
    let again = whole(&desk, &dir).expect("read again");
    assert_eq!((again.marks, again.moves), ((1.25, 3.0), (0.5, 2.5)));
    desk.jump(-1);
    assert_eq!(desk.acted().map(|a| a.t), Some(0.0));
    desk.jump(1);
    assert_eq!(desk.acted().map(|a| a.t), Some(1.25));
    // Marks that cannot be read, or lie outside, are no reason not to open it.
    std::fs::write(dir.join("marks.toml"), "start = 2\nend = ").expect("written");
    assert_eq!(whole(&desk, &dir).map(|t| t.marks), Ok((0.5, 2.5)));
    std::fs::write(dir.join("marks.toml"), "start = -4\nend = 40\n").expect("written");
    assert_eq!(whole(&desk, &dir).map(|t| t.marks), Ok((0.0, 3.0)));
    desk.unmark();
    assert_eq!(marks(&desk), (0.5, 2.5));
    assert!(!dir.join("marks.toml").exists() && desk.said.0.is_empty());
    // A folder that does not take them: said, and they hold here.
    std::fs::create_dir(dir.join("marks.toml")).expect("in the way");
    desk.mark(Mark::Start, 1.0);
    desk.keep_marks();
    assert!(
        desk.said.1 && desk.said.0.contains("could not be kept"),
        "{:?}",
        desk.said
    );
    assert_eq!(marks(&desk).0, 1.0);
}

#[test]
fn the_game_s_own_stands_in_its_place_at_a_press() {
    let (mut desk, _) = opened("whole-game", WHOLE);
    // The skill as the bench plays it by itself, on the same body.
    let mut game = desk_on(&copy("whole-game-alone"));
    game.take_weapon("greataxe");
    let own = Player {
        who: Who::Ability("greataxe".into()),
        kind: Kind::Blow,
    };
    game.look_at(own);
    game.three = [desk.actor.expect("a body"); 3];
    let hand = |d: &Desk| d.drawn(false)[1].right.w_axis;
    desk.compares(true);
    let (_, stop) = game.long();
    for i in 0..=8 {
        let t = stop * i as f32 / 8.0;
        game.stand_at(t);
        desk.stand_acted(0.5 + t);
        let apart = (hand(&desk) - hand(&game)).length();
        assert!(apart < 1e-3, "{t}: {apart} apart");
        desk.compares(false);
        assert!((hand(&desk) - hand(&game)).length() > 1.0, "{t}: it is his");
        desk.compares(true);
    }
    // Asked for where it is long over, it is seen from its start.
    desk.compares(false);
    desk.stand_acted(2.4);
    desk.compares(true);
    assert_eq!(desk.acted().map(|a| a.t), Some(0.5));
    let [whose, how] = desk.words_of_acted();
    assert!(
        whose.contains("The game's Greataxe") && how.contains("0.9"),
        "{whose} {how}"
    );
    // What the game has not is said, and his stays on the body.
    for (skill, words) in [
        (
            "skill = \"long_swing\"",
            "The game has no skill \u{201c}Long swing\u{201d} yet",
        ),
        ("", "does not say which skill"),
    ] {
        let text = WHOLE.replace("skill = \"greataxe\"", skill);
        let (mut desk, _) = opened("whole-game-none", &text);
        desk.compares(true);
        assert!(!desk.is_against() && desk.said.1, "{skill}");
        assert!(desk.said.0.contains(words), "{}", desk.said.0);
    }
}

#[test]
fn a_wrong_whole_take_says_what_is_wrong() {
    let path = copy("whole-wrong");
    let desk = desk_on(&path);
    let dir = put_whole(&path, "bad", WHOLE);
    let says = |from: &str, to: &str, words: &str| {
        std::fs::write(dir.join("take.toml"), WHOLE.replace(from, to)).expect("written");
        let why = whole(&desk, &dir).expect_err(words);
        assert!(why.starts_with("The take bad cannot be opened: "), "{why}");
        assert!(why.contains(words), "{why}");
    };
    says(
        "format = 2",
        "format = 3",
        "written in the format 3, and this bench reads 1 and 2",
    );
    says("body = \"clip.gmk\"", "", "which file has his movement");
    says(
        "\"clip.gmk\"",
        "\"gone.gmk\"",
        "his movement, gone.gmk, cannot be read",
    );
    says("\"clip.gmk\"", "\"../clip.gmk\"", "a file beside it");
    says(
        "\"clip.gmk\"",
        "\"take.toml\"",
        "not one the game can play (not a clip file)",
    );
    says(
        "frames = 9",
        "frames = 10",
        "a frame is missing, frames/0010.jpg",
    );
    says("fps = 3\n", "", "how many pictures a second");
    says("faces = 86.4", "faces = \"right\"", "which way he stood");
    says("both = [1.0, 2.0]", "both = [1.0]", "in pairs of seconds");
    says(
        "both = [1.0, 2.0]",
        "both = [2.0, 1.0]",
        "in pairs of seconds",
    );
    says("name = ", "nam = ", "it has no name");
    // A weapon there is none of is said, and the take is open with another.
    let text = WHOLE.replace("show = \"greataxe\"", "show = \"great_axe\"");
    let (desk, _) = opened("whole-no-weapon", &text);
    assert!(
        desk.said.1 && desk.said.0.contains("\u{201c}great_axe\u{201d}"),
        "{:?}",
        desk.said
    );
    assert!(desk.alone());
}

/// A take is opened from the list, the whole bodies first, cut by hand and closed; no two things
/// have one name and no words are cut at any of the window's sizes.
#[test]
fn a_whole_take_is_opened_and_cut_by_hand() {
    let path = copy("whole-by-hand");
    put(&path, "axe-20261228-230000", TAKE);
    put_whole(&path, "axe-20261228-100000-body", WHOLE);
    let last = WHOLE.replace("21:04", "22:00");
    let dir = put_whole(&path, "axe-20261228-220000-body", &last);
    let mut h = Hands::on(desk_on(&path));
    h.desk.tick(3.0);
    h.frame();
    h.click("pose.takes");
    let names: Vec<_> = h
        .desk
        .takes
        .list
        .iter()
        .map(|f| f.folder.as_str())
        .collect();
    assert_eq!(
        names,
        [
            "axe-20261228-220000-body",
            "axe-20261228-100000-body",
            "axe-20261228-230000"
        ]
    );
    assert!(h.state.shows("whole body and weapon") && h.state.shows("weapon only, of Overhead"));
    h.down(winit::keyboard::KeyCode::Enter, "");
    h.frame();
    h.frame();
    assert!(h.desk.alone() && h.state.shows("Your own movement, body and weapon"));
    assert!(h.state.shows("Frame 3 of 9") && h.state.shows("22:00"));
    assert!((h.camera.turn - 86.4).abs() < 1e-3);
    // One body, and none of what sets a row.
    assert!(h.state.shows("2 Sorceress") && !h.state.shows("1 Brute"));
    for id in [
        "pose.who",
        "pose.new",
        "pose.undo",
        "pose.add",
        "pose.legs",
        "pose.what",
    ] {
        assert!(h.state.find_id(id).is_none(), "{id}");
    }
    // A mark is dragged: the body goes with it, and it is kept as it is let go.
    let at = |h: &Hands, id: &str| h.state.find_id(id).expect("a mark").rect.centre();
    let line = h.state.find_id("pose.time").expect("the line").rect;
    h.input.cursor = at(&h, "pose.mark.at.start");
    (h.input.pressed, h.input.down) = (true, true);
    h.frame();
    h.input.down = true;
    h.input.cursor.0 = line.x + line.w / 3.0;
    h.frame();
    let a = h.desk.acted().expect("a take");
    assert!(
        (a.take.marks.0 - 1.0).abs() < 0.02 && a.t == a.take.marks.0,
        "{:?}",
        a.take.marks
    );
    assert!(!dir.join("marks.toml").exists());
    h.input.released = true;
    h.frame();
    assert!(dir.join("marks.toml").exists());
    h.click("pose.mark.back");
    assert_eq!(h.desk.acted().map(|a| a.take.marks), Some((0.5, 2.5)));
    // A press on the line stands there; that is where it ends.
    h.input.cursor = (line.x + line.w * 0.5, line.y + line.h * 0.5);
    (h.input.pressed, h.input.down) = (true, true);
    h.frame();
    h.frame();
    h.click("pose.mark.end");
    let to = h.desk.acted().map_or(0.0, |a| a.take.marks.1);
    assert!((to - 1.5).abs() < 0.02, "{to}");
    h.click("pose.film.who.game");
    assert!(h.desk.is_against() && h.state.shows("The game's own"));
    h.click("pose.weapon.maul");
    h.click("pose.film.who.film");
    let how = h.desk.words_of_acted()[1].clone();
    assert!(
        h.desk.alone() && how.contains("You filmed it for the Greataxe"),
        "{how}"
    );
    h.click("pose.take.close");
    assert!(!h.desk.alone() && h.state.find_id("pose.plays").is_some());
    drawn_at_every_size(&path, &dir);
}

fn drawn_at_every_size(path: &Path, dir: &Path) {
    let mut desk = desk_on(path);
    let mut take = whole(&desk, dir).expect("the take");
    take.hidden =
        "Hidden from the phone, so guessed there: your left arm in 413, your right arm in \
                   120 and your left leg in 525 of 613 pictures. Filmed from the front both sides \
                   are seen."
            .into();
    desk.open_whole(take).expect("opened");
    desk.takes.look(path, 9.0);
    for size in [
        (1280.0, 720.0),
        (1920.0, 1080.0),
        (2560.0, 1384.0),
        (2560.0, 1440.0),
    ] {
        for (list, game) in [(false, false), (true, false), (false, true)] {
            let mut canvas = Recorder::with_bundle(size.0, size.1);
            let mut state = UiState::default();
            let mut camera = super::view::Camera::new();
            let mut bench = panel::Panel::default();
            desk.put_against(game);
            if list {
                desk.read_takes();
                bench.list = Some(Chooser::new(Asks::Take, &desk));
            }
            let input = UiInput::default();
            let mut ui = panel::begin(&mut canvas, &mut state, &input);
            bench.frame(&mut ui, &input, &mut desk, &mut camera, false);
            ui.end();
            assert_eq!(state.duplicate_ids, Vec::<String>::new());
            assert_eq!(state.clipped, Vec::<String>::new());
        }
    }
}

/// A moment of a clip that is longer than eight seconds has its second.
#[test]
fn a_long_clip_is_searched_to_its_end() {
    let mut clip = Clip::from_source("long", &clip(15)).expect("a clip");
    (clip.strike, clip.rest) = (330, 390);
    let desk = desk_on(&copy("long-clip"));
    let like = desk.strikes().expect("a blow").clone();
    let long = Move {
        act: gm_model::anim::Act {
            windup: 11.0,
            active: 2.0,
            recover: 2.0,
        },
        ..like
    };
    for (moment, second) in [(0.5, 5.5), (1.0, 11.0), (1.5, 12.0), (2.5, 14.0)] {
        let at = long.second(&clip, moment);
        assert!((at - second).abs() < 0.02, "{moment}: {at}");
    }
}

/// An opened take made the weapon's own: between its marks it is the film to the frame, its keys
/// change nothing yet, its marks stand about its fastest moment, and one that is there is known.
#[test]
fn a_take_is_made_the_weapon_s_own() {
    let (mut desk, dir) = opened("own", WHOLE);
    let film: Vec<_> = (0..=60)
        .map(|i| desk.acting(false, 0.5 + i as f32 / 30.0).expect("his").pose)
        .collect();
    assert!(matches!(desk.makes_of_take(), Ok(Makes::New(_))));
    desk.make_of_take(false);
    assert!(!desk.alone() && desk.moves_by_hand(), "{}", desk.said.0);
    let posed = desk.posed().cloned().expect("a row");
    assert_eq!(posed.key(), "greataxe_greataxe");
    assert!((desk.long().0 - 2.0).abs() < 1e-3);
    assert!((3..=10).contains(&posed.keys.len()), "{}", posed.keys.len());
    assert!(posed.keys.iter().all(|k| k.is_bare()) && posed.places.left.is_some());
    // (Here the left hand is on it from its start: one setting for all of a movement. In the film it
    // comes to it at 1.0 s, half a second later, and is gone at 2.0.)
    for (i, was) in film.iter().enumerate().take(45).skip(15) {
        let now = &desk.drawn_at(i as f32 / 30.0).pose;
        for b in 0..gm_model::clips::DRIVEN {
            let far = now.rot[b].angle_between(was.rot[b]).to_degrees();
            assert!(far < 3.0, "{i} {b}: {far}");
        }
    }
    let [strike, rest] = posed.marks.expect("marks");
    assert!(strike > 0.0 && strike < rest && rest < 2.0);
    // Saved, and there again.
    desk.save();
    assert!(!desk.said.1, "{}", desk.said.0);
    let path = desk.table.path().to_path_buf();
    assert_eq!(
        desk_on(&path).table.rows.poses.get("greataxe_greataxe"),
        Some(&posed)
    );
    // Opened once more: there is one already.
    let take = whole(&desk, &dir).expect("it is whole");
    desk.open_whole(take).expect("it opens");
    assert_eq!(desk.makes_of_take(), Ok(Makes::There));
    // One without a skill of the game's says why it cannot be.
    let (mut desk, _) = opened("own-not", &WHOLE.replace("skill = \"greataxe\"\n", ""));
    desk.make_of_take(false);
    assert!(desk.alone() && desk.said.1 && desk.said.0.contains("does not say what it is of"));
}
