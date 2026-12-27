//! The bench without its window: the table read and written, the angles, the numbers with
//! their undo, the bodies against the game's own frames, and the screen's layout.

use std::path::{Path, PathBuf};

use glam::Vec3;
use gm_content::grips::Grips;
use gm_model::Model;
use gm_model::clips::ClipSet;
use gm_model::manifest::Manifest;

use super::angles::{angles_of, edge_of, kept, roll_of, to_of};
use super::bodies::{Body, GRAZE};
use super::desk::{Desk, FRAME, Param, What};
use super::table::{self, Rows, Table};
use super::view::Camera;
use super::{moves, panel};
use crate::ui::tests::Recorder;
use crate::ui::{Rect, Ui, UiInput, UiState};

fn assets() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets")
}

fn content() -> PathBuf {
    assets().join("content")
}

fn repo() -> String {
    std::fs::read_to_string(content().join("grips.toml")).expect("grips.toml")
}

/// A directory of the test's own with the repo's table in it.
fn copy(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("gm-pose-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a directory");
    for file in ["grips.toml", "anims.toml"] {
        std::fs::copy(content().join(file), dir.join(file)).expect(file);
    }
    dir.join("grips.toml")
}

fn built(file: &str) -> Vec<u8> {
    let path = assets().join("built/content").join(file);
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn desk_on(path: &Path) -> Desk {
    let manifest = Manifest::decode(&built("manifest.gmc")).expect("the manifest");
    let set = &manifest.clips.as_ref().expect("clips").file;
    let set = ClipSet::decode(&built(set)).expect("the clips");
    let bodies = ["brute", "sorceress", "whelp"].map(|key| {
        let look = manifest
            .avatars
            .iter()
            .find(|a| a.body.as_deref() == Some(key));
        let model = Model::decode(&built(&look.expect(key).file)).expect(key);
        Body::of_model(key, &model)
    });
    let table = Table::open(path, &content()).expect("the table");
    let abilities = moves::read(&content()).expect("the abilities");
    let first = ["brute", "sorceress", "whelp"];
    Desk::new(table, set, abilities, bodies.into(), first).expect("the bench")
}

fn desk() -> Desk {
    desk_on(&content().join("grips.toml"))
}

/// The lines of two texts that differ, by their places in the first and the second.
fn lines_apart(a: &str, b: &str) -> Vec<(String, String)> {
    assert_eq!(a.lines().count(), b.lines().count(), "a line more or less");
    let pairs = a.lines().zip(b.lines()).filter(|(x, y)| x != y);
    pairs.map(|(x, y)| (x.to_string(), y.to_string())).collect()
}

#[test]
fn the_reader_reads_the_table_as_gm_content_does() {
    let anims = std::fs::read_to_string(content().join("anims.toml")).expect("anims.toml");
    let mine = table::grips(&repo(), &anims).expect("the bench's reader");
    let theirs = Grips::load(&content()).expect("gm-content's");
    assert_eq!(mine.holds, theirs.holds);
    assert_eq!(mine.blows, theirs.blows);
    assert_eq!(mine.of, theirs.of);
    assert_eq!(mine.props.len(), theirs.props.len());
    for key in theirs.props.keys() {
        assert_eq!(mine.grip(key), theirs.grip(key), "{key}");
    }
}

#[test]
fn a_table_saved_unchanged_is_the_same_file() {
    let text = repo();
    let path = copy("same");
    let mut table = Table::open(&path, &content()).expect("the table");
    assert_eq!(table.save(), Ok(Vec::new()));
    // And written whole, with nothing changed: no byte is touched.
    let out = table::written(&text, &table.saved, &table.rows).expect("written");
    assert!(out == text);
    // A change made and taken back is none.
    let mut desk = desk_on(&path);
    desk.set(Param::Forward, 11.0);
    assert!(desk.table.changed());
    desk.undo(false);
    desk.save();
    assert!(std::fs::read_to_string(&path).expect("the file") == text);
}

#[test]
fn one_number_changed_changes_its_row_alone_and_reads_back_as_set() {
    let path = copy("one");
    let before = repo();
    let mut desk = desk_on(&path);
    assert_eq!(
        (desk.weapon.as_str(), desk.what),
        ("greataxe", What::Blow(0))
    );
    assert_eq!(desk.keys()[desk.key].t, 1.0);
    desk.set(Param::Up, 61.0);
    desk.set(Param::PointUp, 75.0);
    let want = desk.keys()[desk.key].clone();
    desk.save();
    assert!(!desk.said.1, "{}", desk.said.0);
    let after = std::fs::read_to_string(&path).expect("the file");
    let apart = lines_apart(&before, &after);
    assert_eq!(apart.len(), 1, "{apart:?}");
    assert!(
        apart[0]
            .1
            .starts_with("    { t = 1.00, at = [0.52, 0.18, 0.61], to = [")
    );
    assert!(
        apart[0]
            .1
            .ends_with(", turn = 16, lean = -8, slide = 0.6 },")
    );
    // gm-content's own reader has the row as it was set, and nothing else is another.
    let dir = path.parent().expect("a directory");
    let (was, now) = (
        Grips::load(&content()).expect("the repo's"),
        Grips::load(dir).expect("the saved one"),
    );
    assert_eq!(now.problems(), Vec::<String>::new());
    assert_eq!(now.blows["overhead"].keys[2], want);
    assert_eq!(now.holds, was.holds);
    let mut blows = was.blows.clone();
    blows.get_mut("overhead").expect("overhead").keys[2] = want;
    assert_eq!(now.blows, blows);
    // And the bench goes on from there: nothing is changed, the next save writes nothing.
    assert!(!desk.table.changed());
}

#[test]
fn a_hold_s_numbers_and_new_ones_go_where_they_belong() {
    let path = copy("hold");
    let before = repo();
    let mut desk = desk_on(&path);
    // A blade's row names neither a roll nor an edge.
    desk.take_hold("blade");
    desk.set_what(What::Fist);
    desk.set(Param::FistRoll, 12.0);
    desk.set_what(What::Carry);
    desk.set(Param::Turn, 5.0);
    assert_eq!(desk.get(Param::Edge), None);
    desk.take_edge();
    desk.set(Param::Edge, 30.0);
    // A gun's names its roll.
    desk.take_hold("gun");
    desk.set_what(What::Fist);
    desk.set(Param::FistRoll, 170.0);
    let want = desk.table.rows.clone();
    desk.save();
    assert!(!desk.said.1, "{}", desk.said.0);
    let after = std::fs::read_to_string(&path).expect("the file");
    let gone: Vec<&str> = before.lines().filter(|l| !after.contains(l)).collect();
    let stance = "stance = { at = [0.36, 0.20, -0.68], to = [0.82, 0.04, 0.57] }";
    assert_eq!(gone, [stance]);
    assert!(after.contains("[hold.blade]\nroll = 12\nstance = { at = [0.36, 0.20, -0.68], "));
    assert!(after.contains("shape = \"stock\"\nturn = 90\nroll = 170\ntwo = [\"reload\""));
    let now = Grips::load(path.parent().expect("a directory")).expect("the saved one");
    let now = Rows {
        holds: now.holds,
        blows: now.blows,
    };
    assert_eq!(now, want);
}

#[test]
fn moments_put_in_and_taken_out_leave_the_others_lines() {
    let path = copy("moments");
    let before = repo();
    let mut desk = desk_on(&path);
    let n = desk.keys().len();
    desk.seek(1.25 / 3.0);
    let there = desk.drawn(false)[1].right;
    desk.add();
    assert_eq!((desk.keys().len(), desk.key), (n + 1, 3), "{}", desk.said.0);
    // (It stands on the path: the bodies hardly move for it.)
    let moved = desk.drawn(false)[1].right.w_axis - there.w_axis;
    assert!(moved.length() < 0.5, "{moved}");
    desk.pick(0);
    desk.remove();
    assert_eq!(desk.keys().len(), n);
    let want = desk.table.rows.clone();
    desk.save();
    let after = std::fs::read_to_string(&path).expect("the file");
    let gone: Vec<&str> = before.lines().filter(|l| !after.contains(l)).collect();
    let new: Vec<&str> = after.lines().filter(|l| !before.contains(l)).collect();
    assert_eq!((gone.len(), new.len()), (1, 1), "{gone:?} {new:?}");
    assert!(gone[0].starts_with("    { t = 0.40, "));
    assert!(new[0].starts_with("    { t = 1.25, "));
    assert_eq!(before.lines().count(), after.lines().count());
    let now = Grips::load(path.parent().expect("a directory")).expect("the saved one");
    assert_eq!(now.blows, want.blows);
}

#[test]
fn a_file_somebody_else_changed_is_not_written_over() {
    let path = copy("else");
    let mut desk = desk_on(&path);
    let theirs = repo() + "# a line of theirs\n";
    std::fs::write(&path, &theirs).expect("written");
    desk.set(Param::Forward, 30.0);
    desk.save();
    assert!(desk.said.1 && desk.said.0.contains("somebody else"));
    assert!(std::fs::read_to_string(&path).expect("the file") == theirs);
}

#[test]
fn angles_go_to_vectors_and_back() {
    let round = |d: f32| (d + 180.0).rem_euclid(360.0) - 180.0;
    for up in (-175..=180).step_by(5) {
        for out in (-85..=85).step_by(5) {
            let (up, out) = (up as f32, out as f32);
            // (As the table keeps it: four decimals.)
            let to = Vec3::from(kept(to_of(up, out)));
            let (u, o) = angles_of(to);
            // Near the side the plane before the body is small, and its angle less sure.
            let sure = 0.01 / out.to_radians().cos();
            assert!(
                round(u - up).abs() < sure && (o - out).abs() < 0.01,
                "{up} {out}: {u} {o}"
            );
            for roll in (-180..180).step_by(30) {
                let edge = Vec3::from(kept(edge_of(up, out, roll as f32)));
                assert!(edge.dot(to).abs() < 2e-4, "across the haft");
                let back = roll_of(up, out, edge);
                assert!(
                    round(back - roll as f32).abs() < 0.01,
                    "{up} {out} {roll}: {back}"
                );
            }
        }
    }
    assert!(to_of(0.0, 0.0).abs_diff_eq(Vec3::X, 1e-6));
    assert!(to_of(90.0, 0.0).abs_diff_eq(Vec3::Z, 1e-6));
    assert!(to_of(0.0, 90.0).abs_diff_eq(Vec3::Y, 1e-6));
}

#[test]
fn undo_returns_the_row_and_redo_brings_it_on() {
    let mut desk = desk();
    let first = desk.table.rows.clone();
    // A slider's run is one step, whatever it passed on its way.
    desk.pulled = true;
    for v in [50.0, 48.0, 41.0] {
        desk.set(Param::Forward, v);
        desk.tick(FRAME * 100.0);
    }
    desk.pulled = false;
    desk.let_go();
    let second = desk.table.rows.clone();
    desk.nudge(Param::Lean, 1.0);
    assert_eq!(desk.get(Param::Lean), Some(-7.0));
    desk.undo(false);
    assert_eq!(desk.table.rows, second);
    desk.undo(false);
    assert_eq!(desk.table.rows, first);
    assert!(!desk.table.changed());
    desk.undo(true);
    assert_eq!(desk.table.rows, second);
    assert_eq!(desk.get(Param::Forward), Some(41.0));
}

#[test]
fn every_number_stays_within_what_the_table_allows() {
    let mut desk = desk();
    for hold in desk.holds() {
        desk.take_hold(&hold);
        let blows = (0..desk.moves.len()).map(What::Blow);
        for what in [What::Fist, What::Carry, What::Guard]
            .into_iter()
            .chain(blows)
        {
            if what == What::Guard && !desk.guards() {
                continue;
            }
            desk.set_what(what);
            for end in [-1e6, 1e6] {
                for param in desk.params() {
                    desk.set(*param, end);
                }
                let problems = desk.table.with(&desk.table.rows).problems();
                assert_eq!(problems, Vec::<String>::new(), "{hold} {what:?}");
            }
        }
    }
}

#[test]
fn a_weapon_s_blows_are_those_the_game_strikes_with_it() {
    let mut desk = desk();
    let mut of = |hold: &str, weapon: &str| {
        desk.take_hold(hold);
        desk.take_weapon(weapon);
        let names: Vec<String> = desk.moves.iter().map(|m| m.name.clone()).collect();
        names.join(" ")
    };
    assert_eq!(of("hafted", "greataxe"), "overhead");
    assert_eq!(of("hafted", "warhammer"), "overhead slam");
    assert_eq!(of("hafted", "scythe"), "sweep");
    assert_eq!(of("hafted", "maul"), "overhead");
    assert_eq!(of("heavy", "claymore"), "overhead");
    assert_eq!(of("spear", "spear"), "thrust");
    assert_eq!(of("staff", "staff"), "sweep");
    assert_eq!(of("staff", "thorn_staff"), "sweep");
    assert_eq!(of("blade", "sword"), "pommel");
    assert_eq!(of("blade", "hammer"), "slam");
    assert_eq!(of("bow", "bow"), "");
    assert_eq!(of("shield", "shield"), "");
}

/// A wand hangs as the body's own pose has it where the body stands: its carry is seen on
/// the run, and the weapon after it standing again.
#[test]
fn a_carry_seen_on_the_move_alone_is_shown_so() {
    let mut desk = desk();
    desk.set_what(What::Carry);
    assert!(!desk.running);
    desk.take_hold("wand");
    assert!(desk.running && desk.what == What::Carry);
    desk.take_hold("heavy");
    assert!(!desk.running);
}

#[test]
fn the_time_line_and_the_seconds_are_one() {
    let mut desk = desk();
    for hold in desk.holds() {
        desk.take_hold(&hold);
        for i in 0..desk.moves.len() {
            desk.set_what(What::Blow(i));
            for k in 0..=30 {
                let share = k as f32 / 30.0;
                desk.seek(share);
                assert!((desk.cursor() - share).abs() < 2e-3, "{hold} {i} {share}");
            }
            for k in 0..desk.keys().len() {
                desk.pick(k);
                let (key, t) = (desk.key, desk.keys()[k].t);
                assert!(
                    key == k && (desk.moment() - t).abs() < 1e-3,
                    "{hold} {i} {k}"
                );
            }
        }
    }
    // The great axe lands after the 0.3 s its ability winds up for, in the game's ticks.
    desk.take_hold("hafted");
    desk.set_what(What::Blow(0));
    assert!((desk.t - 20.0 / 64.0).abs() < 1e-3, "{}", desk.t);
}

/// The bodies are solved anew in a few long steps for every picture: they come to where the
/// game's own frames bring them.
#[test]
fn a_picture_is_the_game_s_own_frame() {
    let mut desk = desk();
    for (hold, what) in [
        ("hafted", What::Blow(0)),
        ("spear", What::Blow(0)),
        ("blade", What::Blow(0)),
        ("hafted", What::Carry),
        ("staff", What::Guard),
    ] {
        desk.take_hold(hold);
        desk.set_what(what);
        let scene = desk.scene(false);
        let (long, stop) = desk.long();
        for body in desk.shown() {
            for k in 1..8 {
                let t = long.min(stop) * k as f32 / 7.0;
                let (few, many) = (
                    scene.pose(body, t, 0.0),
                    scene.pose_by(1.0 / 120.0, body, t, 0.0),
                );
                for x in [-10.0, 0.0, 30.0] {
                    let at = |d: &super::bodies::Drawn| d.right.transform_point3(Vec3::X * x);
                    let apart = at(&few).distance(at(&many));
                    assert!(apart < 0.6, "{hold} {} {t}: {apart} units", body.key);
                }
            }
        }
    }
}

#[test]
fn a_weapon_put_through_the_head_is_marked() {
    let mut desk = desk();
    desk.look(60.0);
    assert!(desk.marks.settled());
    let place = 20;
    let worst = |d: &Desk| d.marks.cm[place].iter().copied().fold(0.0, f32::max);
    let before = worst(&desk);
    // The great axe's fist drawn in before the breast with the head of it laid back.
    desk.set(Param::Forward, 5.0);
    desk.set(Param::Outward, 0.0);
    desk.set(Param::Up, 20.0);
    desk.set(Param::PointUp, 110.0);
    assert!(!desk.marks.settled());
    desk.look(60.0);
    assert!(
        worst(&desk) > before + 5.0 && worst(&desk) > GRAZE,
        "{before} {}",
        worst(&desk)
    );
}

/// The screen at the window's sizes: every widget with an id of its own, no words cut, the
/// panel's rows inside the panel.
#[test]
fn the_screen_holds_its_words() {
    let mut desk = desk();
    for size in [(1280.0, 720.0), (1920.0, 1080.0), (2560.0, 1440.0)] {
        for (hold, what) in [
            ("hafted", What::Blow(1)),
            ("blade", What::Carry),
            ("bow", What::Fist),
        ] {
            desk.take_hold(hold);
            desk.take_weapon(if hold == "hafted" { "warhammer" } else { hold });
            desk.set_what(what);
            let mut canvas = Recorder::with_bundle(size.0, size.1);
            let mut state = UiState::default();
            let input = UiInput::default();
            let scale = panel::scale_of(size);
            let mut ui = Ui::begin_at(&mut canvas, &mut state, &input, "pose", 1.0, scale);
            let mut camera = Camera::new();
            let feet = [(300.0, 0.0), (600.0, 0.0), (900.0, 0.0)];
            let mut bench = panel::Panel::default();
            bench.frame(&mut ui, &input, &mut desk, &mut camera, true, feet);
            ui.end();
            assert_eq!(state.duplicate_ids, Vec::<String>::new());
            assert_eq!(state.clipped, Vec::<String>::new());
            let whole = Rect::new(0.0, 0.0, size.0, size.1);
            for seen in &state.seen {
                let r = seen.rect;
                let inside = r.x >= -0.5 && r.y >= -0.5 && r.x + r.w <= whole.w + 0.5;
                assert!(inside && r.y + r.h <= whole.h + 0.5, "{size:?}: {seen:?}");
            }
            for param in desk.params() {
                let id = format!("pose.slider.{}", param.shown().key);
                let there = state.find_id(&id).is_some() || desk.get(*param).is_none();
                assert!(there, "{id}");
            }
        }
    }
}
