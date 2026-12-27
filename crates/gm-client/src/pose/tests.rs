//! The bench without its window: the table read and written, the angles, the numbers with
//! their undo, the bodies against the game's own frames, and the screen's layout.

use std::path::{Path, PathBuf};

use glam::Vec3;
use gm_content::grips::Grips;
use gm_model::Model;
use gm_model::clips::ClipSet;
use gm_model::manifest::Manifest;
use winit::keyboard::KeyCode;

use super::angles::{angles_of, edge_of, kept, roll_of, to_of};
use super::bodies::{Body, GRAZE};
use super::desk::{Desk, FRAME, Param, What};
use super::keys::{For, Keys, Press};
use super::table::{self, Saved, Table};
use super::view::Camera;
use super::{moves, panel, write};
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
    assert_eq!(table.save(), Ok((Vec::new(), Saved::Nothing)));
    // And written whole, with nothing changed: no byte is touched.
    let out = write::written(&text, &table.saved, &table.rows).expect("written");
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
    assert_eq!((now.holds, now.blows), (want.holds, want.blows));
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

/// What a saved table is to gm-content, beside what the bench shows.
fn read_as_shown(path: &Path, desk: &Desk) {
    let now = Grips::load(path.parent().expect("a directory")).expect("gm-content reads it");
    assert_eq!(now.problems(), Vec::<String>::new());
    let shown = &desk.table.rows;
    assert_eq!((&now.holds, &now.blows), (&shown.holds, &shown.blows));
    let fitless = |mut row: gm_content::grips::PropRow| {
        row.fit = None;
        row
    };
    let props: Vec<_> = now
        .props
        .into_iter()
        .map(|(k, r)| (k, fitless(r)))
        .collect();
    let shown: Vec<_> = shown.props.clone().into_iter().collect();
    assert_eq!(props, shown);
    assert!(!desk.table.changed());
    Table::open(path, &content()).expect("the bench opens it again");
}

/// The review's first finding: an edge taken, saved, undone and saved again stayed in the
/// file, and a moment put in then made a table that nothing reads.
#[test]
fn an_edge_that_was_saved_is_taken_out_of_the_file_again() {
    let path = copy("edge");
    let before = repo();
    let mut desk = desk_on(&path);
    desk.take_hold("spear");
    desk.set_what(What::Blow(0));
    desk.take_edge();
    desk.save();
    read_as_shown(&path, &desk);
    desk.undo(false);
    desk.save();
    assert!(!desk.said.1, "{}", desk.said.0);
    read_as_shown(&path, &desk);
    assert!(std::fs::read_to_string(&path).expect("the file") == before);
    desk.seek(0.5);
    desk.add();
    desk.save();
    read_as_shown(&path, &desk);
    // The same by the bench's own way back, in a blow and in a carry whose file has an edge.
    for (hold, what) in [("spear", What::Blow(0)), ("blade", What::Carry)] {
        desk.take_hold(hold);
        desk.set_what(what);
        desk.take_edge();
        desk.save();
        read_as_shown(&path, &desk);
        desk.give_edge();
        assert_eq!(desk.get(Param::Edge), None);
        desk.save();
        read_as_shown(&path, &desk);
    }
}

/// A table the bench of 2026-12-27 left with the edge at some moments only is opened, the
/// edge left to the wrist, and a save makes it whole.
#[test]
fn a_table_with_its_edge_at_some_moments_only_opens() {
    let path = copy("half");
    let mut desk = desk_on(&path);
    desk.take_hold("spear");
    desk.set_what(What::Blow(0));
    desk.take_edge();
    desk.save();
    let text = std::fs::read_to_string(&path).expect("the file");
    let at = text.find("[blow.thrust]").expect("the blow");
    let from = at + text[at..].find(", edge = [").expect("an edge");
    let to = from + text[from..].find(']').expect("its end") + 1;
    std::fs::write(&path, format!("{}{}", &text[..from], &text[to..])).expect("written");
    let mut desk = desk_on(&path);
    assert!(desk.said.1 && desk.said.0.starts_with("thrust: the edge"));
    assert!(desk.table.changed());
    desk.save();
    read_as_shown(&path, &desk);
}

/// Moments taken out and put in, whatever shape somebody gave the list.
#[test]
fn a_list_of_any_shape_keeps_being_one() {
    let k =
        |t: &str| format!("{{ t = {t}, at = [0.1, 0.4, -0.4], to = [1.0, 0.0, 0.0], turn = 1 }}");
    let [a, b, c, d] = ["0.5", "1.0", "1.5", "2.0"].map(k);
    let shapes = [
        format!("[{a}, {b}, {c}, {d}]"),
        format!("[\n    {a},\n    {b},\n    {c},\n    {d}]"),
        format!("[\n    {a},\n    {b},\n    {c}, # c\n    {d} # last ] }} \n]"),
        format!(
            "[\n    # one\n    {a}, # a, b\n    # two\n    {b},\n\n    {c},\n    {d},\n    # end\n]"
        ),
        format!("[\r\n    {a},\r\n    {b},\r\n    {c},\r\n    {d},\r\n]"),
        format!("[\n    {a} , {b},\n    {c}\n    , {d}\n]"),
        format!("[{a}\n, # x, y\n{b} # z\n, {c}, {d},]"),
    ];
    let repo = repo();
    let from = repo.find("[blow.thrust]").expect("the blow");
    let to = from + repo[from..].find("\n# ").expect("the next");
    let path = copy("shapes");
    let mut fresh = desk();
    fresh.take_hold("spear");
    for (n, shape) in shapes.iter().enumerate() {
        let row = format!("[blow.thrust]\ntwo = true\nkeys = {shape}\n");
        let text = format!("{}{row}{}", &repo[..from], &repo[to..]);
        // Every choice of the four that leaves two or more, with a moment put in or without.
        for kept in 0u32..16 {
            if kept.count_ones() < 2 {
                continue;
            }
            for new in [None, Some(0), Some(1), Some(2)] {
                std::fs::write(&path, &text).expect("written");
                let mut table = Table::open(&path, &content()).expect("the table");
                let keys = &mut table.rows.blows.get_mut("thrust").expect("thrust").keys;
                let mut i = 0;
                keys.retain(|_| {
                    i += 1;
                    kept & (1 << (i - 1)) != 0
                });
                if let Some(at) = new {
                    let t = match at {
                        0 => 0.1,
                        at if at == keys.len() => 2.5,
                        at => (keys[at - 1].t + keys[at].t) * 0.5,
                    };
                    let key = gm_content::grips::KeyRow {
                        t,
                        lean: 3.0,
                        ..keys[0].clone()
                    };
                    keys.insert(at, key);
                }
                let want = table.rows.clone();
                let saved = table.save();
                assert!(saved.is_ok(), "shape {n}, {kept:b}, {new:?}: {saved:?}");
                let now = Grips::load(path.parent().expect("a directory"));
                let now = now.unwrap_or_else(|e| panic!("shape {n}, {kept:b}, {new:?}: {e}"));
                assert_eq!(now.blows, want.blows, "shape {n}, {kept:b}, {new:?}");
            }
        }
    }
}

/// Whatever the writer does wrong, the old file stays: a text whose rows are not the
/// bench's, that is no table, or that gm-content refuses takes nothing's place.
#[test]
fn a_text_that_does_not_read_back_is_refused() {
    let path = copy("guard");
    let mut desk = desk_on(&path);
    let text = repo();
    assert_eq!(desk.table.check(&text), Ok(()));
    desk.set(Param::Forward, 30.0);
    let refused = |text: &str| desk.table.check(text).expect_err("refused");
    // The change is not in it.
    assert!(refused(&text).starts_with("blow overhead would not be in the file"));
    let broken = text.replacen("keys = [", "keys = [,", 1);
    assert!(refused(&broken).starts_with("blow overhead cannot be written"));
    let twice = text.replacen("\ntwo = true\nkeys", "\ntwo = true\ntwo = true\nkeys", 1);
    assert!(refused(&twice).contains("written twice"));
    // Rows that gm-content does not take, though the text has them as they are here.
    let blow = desk.table.rows.blows.get_mut("overhead").expect("overhead");
    blow.keys[0].turn = 80.0;
    desk.save();
    assert!(
        desk.said.1 && desk.said.0.contains("within 75"),
        "{}",
        desk.said.0
    );
    assert!(std::fs::read_to_string(&path).expect("the file") == text);
    assert!(desk.table.changed());
}

#[test]
fn a_file_somebody_else_changed_is_left_and_mine_goes_beside_it() {
    let path = copy("else");
    let mut desk = desk_on(&path);
    let dir = path.parent().expect("a directory").to_path_buf();
    let mine = dir.join("grips.mine-1.toml");
    let _ = std::fs::remove_file(&mine);
    let theirs = repo() + "# a line of theirs\n";
    std::fs::write(&path, &theirs).expect("written");
    desk.set(Param::Forward, 30.0);
    desk.save();
    assert!(desk.said.1 && desk.said.0.contains("somebody else"));
    assert!(desk.said.0.contains("grips.mine-1.toml"), "{}", desk.said.0);
    assert!(std::fs::read_to_string(&path).expect("the file") == theirs);
    // The bench goes on with its own: the next save is there, and nothing is unsaved.
    assert!(!desk.table.changed());
    desk.set(Param::Forward, 31.0);
    desk.save();
    assert!(!desk.said.1, "{}", desk.said.0);
    let table = Table::open(&mine, &content()).expect("mine");
    assert_eq!(table.rows, desk.table.rows);
}

#[test]
fn a_table_that_is_gone_is_written_anew() {
    let path = copy("gone");
    let mut desk = desk_on(&path);
    std::fs::remove_file(&path).expect("removed");
    desk.set(Param::Forward, 30.0);
    desk.save();
    assert!(
        !desk.said.1 && desk.said.0.contains("anew"),
        "{}",
        desk.said.0
    );
    let table = Table::open(&path, &content()).expect("there again");
    assert_eq!(table.rows, desk.table.rows);
    // And with its whole directory; nothing need be changed for it to be missed.
    let dir = path.parent().expect("a directory").to_path_buf();
    let aside = dir.with_extension("aside");
    std::fs::rename(&dir, &aside).expect("moved");
    desk.save();
    assert!(desk.said.0.contains("anew"), "{}", desk.said.0);
    let text = std::fs::read_to_string(&path).expect("there again");
    assert!(text == std::fs::read_to_string(aside.join("grips.toml")).expect("the old one"));
}

#[cfg(unix)]
#[test]
fn a_table_that_is_a_link_is_written_through_it() {
    let path = copy("link");
    let link = path.with_file_name("link.toml");
    let _ = std::fs::remove_file(&link);
    std::os::unix::fs::symlink("grips.toml", &link).expect("a link");
    let mut desk = desk_on(&link);
    desk.set(Param::Forward, 30.0);
    desk.save();
    assert!(!desk.said.1 && link.is_symlink(), "{}", desk.said.0);
    let table = Table::open(&path, &content()).expect("the table");
    assert_eq!(table.rows, desk.table.rows);
}

#[test]
fn the_window_asks_whenever_something_is_unsaved() {
    let path = copy("asks");
    let mut desk = desk_on(&path);
    assert!(desk.closes(), "nothing is unsaved");
    desk.nudge(Param::Up, 1.0);
    assert!(!desk.closes() && desk.said.1);
    // Saved, and three more steps: it asks again.
    desk.save();
    for _ in 0..3 {
        desk.nudge(Param::Up, 1.0);
    }
    assert!(!desk.closes(), "asked again after a save and a change");
    desk.goes_on();
    assert!(!desk.closes(), "asked again after a press");
    assert!(desk.closes(), "asked, and closed once more");
}

/// Three moments as near as they may stand: the middle one's time has nowhere to go.
#[test]
fn a_moment_between_two_near_ones_stays() {
    let path = copy("near");
    for c in 24..60 {
        let mut desk = desk_on(&path);
        let c = c as f32 / 100.0;
        for m in [c - 0.02, c, c + 0.02] {
            desk.seek(m / 3.0);
            desk.add();
        }
        for i in 0..desk.keys().len() {
            desk.pick(i);
            for steps in [1.0, -1.0, 10.0] {
                desk.nudge(Param::When, steps);
            }
            desk.set(Param::When, 0.0);
            desk.set(Param::When, 9.0);
            desk.set(Param::When, f32::NAN);
        }
        let problems = desk.table.with(&desk.table.rows).problems();
        assert_eq!(problems, Vec::<String>::new(), "{c}");
    }
}

/// The hand put elsewhere on the haft: the fist of every body holds it there, in the carry,
/// the guard and the blow, the second hand stays at its place, and the file has it in that
/// weapon's row alone.
#[test]
fn a_hand_moved_along_the_weapon_is_that_weapon_s_alone() {
    const CM: f32 = super::bodies::CM;
    let path = copy("along");
    let before = repo();
    let mut desk = desk_on(&path);
    desk.take_hold("staff");
    let places = |desk: &mut Desk| {
        let mut out = Vec::new();
        for what in [What::Carry, What::Guard, What::Blow(0)] {
            desk.set_what(what);
            let drawn = desk.drawn(false);
            out.extend(drawn.map(|d| d.right.inverse().transform_point3(d.palm).x));
        }
        out
    };
    desk.set_what(What::Fist);
    let (hand, second) = (desk.get(Param::Along), desk.get(Param::Second));
    let (hand, second) = (hand.expect("a hand"), second.expect("a second"));
    let was = places(&mut desk);
    desk.set_what(What::Fist);
    desk.set(Param::Along, hand + 60.0);
    assert!((desk.get(Param::Second).expect("a second") - second).abs() < 0.01);
    for (a, b) in was.iter().zip(places(&mut desk)) {
        assert!((b - a - 60.0 / CM).abs() < 0.05, "{a} {b}");
    }
    let want = desk.table.rows.clone();
    desk.save();
    assert!(!desk.said.1, "{}", desk.said.0);
    read_as_shown(&path, &desk);
    let after = std::fs::read_to_string(&path).expect("the file");
    let gone: Vec<&str> = before.lines().filter(|l| !after.contains(l)).collect();
    assert_eq!(gone, ["second = 15.0"]);
    let (from, to) = (after.find("[prop.staff]"), after.find("[prop.thorn_staff]"));
    let row = &after[from.expect("its row")..to.expect("the next")];
    assert!(
        row.contains("\npalm = 19.2\nradius = 1.05\nsecond = -4.2\n"),
        "{row}"
    );
    let was = Grips::load(&content()).expect("the repo's");
    for (key, row) in &want.props {
        let mut old = was.props[key].clone();
        old.fit = None;
        assert_eq!(*row == old, key != "staff", "{key}");
    }
    assert_eq!(want.holds, was.holds);
    // What is off the haft's axis stays so: a crossbow's handle under its bore.
    desk.take_hold("gun");
    desk.take_weapon("crossbow");
    desk.set_what(What::Fist);
    desk.nudge(Param::Along, 5.0);
    desk.nudge(Param::Second, 1.0);
    desk.nudge(Param::Round, 1.0);
    // And the hold's own number is every weapon's of it.
    desk.take_hold("hafted");
    desk.set_what(What::Fist);
    assert_eq!(desk.get(Param::Apart), Some(100.0));
    desk.set(Param::Apart, 60.0);
    desk.save();
    assert!(!desk.said.1, "{}", desk.said.0);
    read_as_shown(&path, &desk);
    let after = std::fs::read_to_string(&path).expect("the file");
    assert!(after.contains("second = { apart = 0.6, palm = \"under\", slide = 0.4 }"));
    for key in &desk.table.of()["hafted"] {
        let grip = desk.table.with(&desk.table.rows).grip(key).expect("a grip");
        assert!(
            (grip.second.expect("two hands").apart - 0.6).abs() < 1e-6,
            "{key}"
        );
    }
}

/// A weapon and a blow that the file has no row of yet are written behind the others.
#[test]
fn a_new_row_is_written_behind_the_others() {
    let path = copy("new");
    let mut table = Table::open(&path, &content()).expect("the table");
    let row = table.rows.blows["thrust"].clone();
    table.rows.blows.insert("jab".into(), row);
    let row = table.rows.props["staff"].clone();
    table.rows.props.insert("pole".into(), row);
    assert!(table.save().is_ok());
    let now = Grips::load(path.parent().expect("a directory")).expect("gm-content reads it");
    assert_eq!(now.blows, table.rows.blows);
    assert_eq!(now.props["pole"], table.rows.props["pole"]);
    let after = std::fs::read_to_string(&path).expect("the file");
    assert!(after.starts_with(&repo()));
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
            ("staff", What::Fist),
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
            let mut bench = panel::Panel::default();
            bench.frame(&mut ui, &input, &mut desk, &mut camera, true);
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

/// The bench's screen with hands on it, without its window: what `window::Bench` does with a
/// key and a frame.
struct Hands {
    canvas: Recorder,
    state: UiState,
    input: UiInput,
    panel: panel::Panel,
    keys: Keys,
    camera: Camera,
    desk: Desk,
}

const SIZE: (f32, f32) = (1920.0, 1080.0);

impl Hands {
    fn on(desk: Desk) -> Hands {
        let mut hands = Hands {
            canvas: Recorder::with_bundle(SIZE.0, SIZE.1),
            state: UiState::default(),
            input: UiInput::default(),
            panel: panel::Panel::default(),
            keys: Keys::default(),
            camera: Camera::new(),
            desk,
        };
        hands.frame();
        hands
    }

    fn frame(&mut self) {
        let mut input = std::mem::take(&mut self.input);
        if self.state.typing_in().is_some() {
            panel::Panel::letters(&mut input.text, &mut self.desk);
        }
        let scale = panel::scale_of(SIZE);
        let state = &mut self.state;
        let mut ui = Ui::begin_at(&mut self.canvas, state, &input, "pose", 1.0, scale);
        let compares = self.keys.compares;
        (self.panel).frame(&mut ui, &input, &mut self.desk, &mut self.camera, compares);
        ui.end();
        for press in self.keys.waited() {
            self.act(press);
        }
        self.input.cursor = input.cursor;
    }

    fn act(&mut self, press: Press) {
        match (press.code, press.ctrl) {
            (KeyCode::KeyS, true) => self.desk.save(),
            (KeyCode::KeyZ, true) => self.desk.undo(false),
            (KeyCode::ArrowUp, _) => self.desk.nudge(self.desk.param, 1.0),
            _ => {}
        }
    }

    fn click(&mut self, id: &str) {
        let r = self
            .state
            .find_id(id)
            .unwrap_or_else(|| panic!("{id}"))
            .rect;
        self.input.cursor = r.centre();
        (self.input.pressed, self.input.down) = (true, true);
        self.frame();
        self.input.released = true;
        self.frame();
        self.frame();
    }

    fn down(&mut self, code: KeyCode, text: &str) {
        let writes = self.state.typing_in().is_some();
        match (self.keys).down(code, false, writes, &mut self.panel.leaves) {
            For::Bench(press) => self.act(press),
            For::Field(key) => self.input.keys.push(key),
            For::Letters => self.input.text += text,
            For::Nobody => {}
        }
    }

    fn ctrl(&mut self, code: KeyCode) {
        self.keys.ctrl = true;
        self.down(code, "");
        self.keys.ctrl = false;
    }

    /// All of the field's text written anew, every letter in a frame of its own.
    fn write(&mut self, text: &str) {
        self.ctrl(KeyCode::KeyA);
        self.frame();
        for c in text.chars() {
            self.down(KeyCode::F35, &c.to_string());
            self.frame();
        }
    }
}

#[test]
fn a_field_that_is_written_in_loses_no_key() {
    let path = copy("keys");
    let mut h = Hands::on(desk_on(&path));
    let field = "pose.field.forward";
    // Ctrl+S takes the field, then saves; also where the last letter came in the same frame.
    h.click(field);
    h.write("4");
    h.down(KeyCode::Digit0, "0");
    h.ctrl(KeyCode::KeyS);
    h.frame();
    assert_eq!(h.desk.get(Param::Forward), Some(40.0));
    assert!(h.desk.said.0.starts_with("Saved"), "{}", h.desk.said.0);
    assert!(!h.desk.table.changed());
    // Ctrl+Z leaves it and undoes all that was written into it, as one step.
    h.click(field);
    h.write("25");
    h.desk.tick(5.0);
    h.down(KeyCode::Digit5, "5");
    h.frame();
    h.ctrl(KeyCode::KeyZ);
    h.frame();
    h.frame();
    assert_eq!(h.desk.get(Param::Forward), Some(40.0));
    assert!(h.state.typing_in().is_none());
    // Enter, and Up in the same frame: the number, then a step more.
    h.click(field);
    h.write("30");
    h.down(KeyCode::Enter, "");
    h.down(KeyCode::ArrowUp, "");
    h.frame();
    assert_eq!(h.desk.get(Param::Forward), Some(31.0));
    // X let go over a field is let go.
    h.frame();
    h.down(KeyCode::KeyX, "x");
    assert!(h.keys.compares);
    h.click(field);
    h.keys.up(KeyCode::KeyX);
    assert!(!h.keys.compares);
}

#[test]
fn a_field_takes_numbers_alone_and_says_so() {
    let mut h = Hands::on(desk());
    let field = "pose.field.forward";
    let was = h.desk.get(Param::Forward);
    for text in ["inf", "nan", "abc"] {
        h.click(field);
        h.write(text);
        assert_eq!(h.desk.get(Param::Forward), was, "{text}");
        let shown = &h.state.find_id(field).expect("the field").text;
        assert!(!shown.contains(text), "{shown}");
        assert!(h.desk.said.1 && h.desk.said.0.starts_with("Only a number"));
    }
    h.write("4-5");
    h.down(KeyCode::Enter, "");
    h.frame();
    assert!(h.desk.said.0.contains("is no number"), "{}", h.desk.said.0);
    h.click(field);
    h.write("500");
    let most = h.desk.range(Param::Forward).1;
    let now = h.desk.get(Param::Forward).expect("a number");
    assert!((now - most).abs() < 0.01, "{now} {most}");
    assert!(h.desk.said.0.starts_with("Fist forward goes from"));
    h.write("-4,5");
    assert_eq!(h.desk.get(Param::Forward), Some(-4.5));
}

/// Nothing that is pressed moves with the camera (the director, 2026-12-28: "zoom moves
/// command arrows for switching chars").
#[test]
fn every_control_stays_where_it_is_whatever_the_camera_does() {
    let mut h = Hands::on(desk());
    let places = |h: &Hands| -> Vec<(Option<String>, Rect)> {
        let seen = h.state.seen.iter();
        seen.map(|s| (s.id.as_ref().map(|i| i.as_str().to_string()), s.rect))
            .collect()
    };
    let was = places(&h);
    assert!(
        was.iter()
            .any(|(id, _)| id.as_deref() == Some("pose.body.1.plus"))
    );
    let moves: [fn(&mut Camera); 5] = [
        |c| c.wheel(6.0),
        |c| c.wheel(-9.0),
        |c| c.drag(300.0, 80.0),
        |c| c.pull(400.0, -200.0, 700.0),
        |c| c.take(super::view::View::Hand),
    ];
    for (i, moved) in moves.iter().enumerate() {
        moved(&mut h.camera);
        h.frame();
        assert_eq!(places(&h), was, "{i}");
    }
}
