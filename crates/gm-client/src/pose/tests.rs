//! The bench without its window: the table read and written, the angles, the numbers with
//! their undo, the bodies against the game's own frames, and the screen's layout.

use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use glam::Vec3;
use gm_content::grips::Grips;
use gm_content::held::World;
use gm_content::plays::PlayRow;
use gm_model::Model;
use gm_model::clips::ClipSet;
use gm_model::manifest::Manifest;
use winit::keyboard::KeyCode;

use super::angles::{angles_of, edge_of, kept, roll_of, to_of};
use super::bodies::{Body, GRAZE};
use super::desk::{Begun, Desk, FRAME, Param, What};
use super::joints::Joint;
use super::keying::Part;
use super::keys::{For, Keys, Press};
use super::plays::{Kind, Player, Who};
use super::posed::EASES;
use super::table::{Saved, Table};
use super::verdict::{Build, world_of};
use super::view::Camera;
use super::{moves, panel, write};
use crate::ui::tests::Recorder;
use crate::ui::{Rect, UiInput, UiState};

pub(super) fn assets() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets")
}

pub(super) fn content() -> PathBuf {
    assets().join("content")
}

pub(super) fn repo() -> String {
    std::fs::read_to_string(content().join("grips.toml")).expect("grips.toml")
}

/// A directory of the test's own with the repo's table in it.
pub(super) fn copy(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("gm-pose-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a directory");
    for file in ["grips.toml", "anims.toml"] {
        std::fs::copy(content().join(file), dir.join(file)).expect(file);
    }
    dir.join("grips.toml")
}

pub(super) fn built(file: &str) -> Vec<u8> {
    let path = assets().join("built/content").join(file);
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// What the build counts by, read once for all the tests.
pub(super) fn world() -> Arc<World> {
    static READ: OnceLock<Arc<World>> = OnceLock::new();
    let read =
        || Arc::new(world_of(&content(), &assets().join("built/content")).expect("the world"));
    READ.get_or_init(read).clone()
}

pub(super) fn desk_on(path: &Path) -> Desk {
    desk_of(path, &["brute", "sorceress", "whelp"])
}

/// The same with so many bodies on it.
pub(super) fn desk_of(path: &Path, keys: &[&str]) -> Desk {
    let manifest = Manifest::decode(&built("manifest.gmc")).expect("the manifest");
    let set = &manifest.clips.as_ref().expect("clips").file;
    let set = ClipSet::decode(&built(set)).expect("the clips");
    let bodies = keys.iter().map(|key| {
        let look = manifest
            .avatars
            .iter()
            .find(|a| a.body.as_deref().unwrap_or(&a.key) == *key);
        let model = Model::decode(&built(&look.expect(key).file)).expect(key);
        Body::of_model(key, &model)
    });
    let table = Table::open(path, None, &content()).expect("the table");
    let abilities = moves::read(&content()).expect("the abilities");
    let props = table.of().values().flatten();
    let mesh = |key: &String| {
        let bytes = built(&format!("props/{key}.gmm"));
        (key.clone(), Model::decode(&bytes).expect(key))
    };
    let begun = Begun {
        meshes: props.map(mesh).collect(),
        game_s: table.is_the_game_s(&content()),
        hands: moves::hands(&content()),
        build: Build::with(world()),
        table,
        set,
        abilities,
        bodies: bodies.collect(),
    };
    Desk::new(begun, ["brute", "sorceress", "whelp"]).expect("the bench")
}

pub(super) fn desk() -> Desk {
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
    let path = content().join("grips.toml");
    let table = Table::open(&path, None, &content()).expect("the bench's reader");
    let mine = table.with(&table.rows);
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
    let mut table = Table::open(&path, None, &content()).expect("the table");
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
    Table::open(path, None, &content()).expect("the bench opens it again");
}

/// The owner, 2026-12-28, of the scythe's edge turned over in its carry: "I get error the game
/// refuses greataxe frame 44.... like wtf?" A hold's carry is every weapon's of the hold; a
/// weapon that is carried otherwise has its own, which is its row's and nobody else's.
#[test]
fn a_weapon_has_a_carry_of_its_own() {
    let path = copy("own-carry");
    let before = repo();
    let read = || std::fs::read_to_string(&path).expect("the file");
    let mut desk = desk_on(&path);
    desk.take_hold("hafted");
    desk.take_weapon("scythe");
    desk.set_what(What::Carry);
    assert_eq!(desk.own(), Some(false));
    assert_eq!(desk.sharers(), ["greataxe", "warhammer", "scythe", "maul"]);
    let said = "One carry for the Greataxe, Warhammer, Scythe and Maul: set here, it is set for \
                all of them.";
    assert_eq!(desk.words_of_whose(), said);
    let held = desk.table.rows.holds["hafted"].stance.clone();
    let axe = desk.set.grip_of("greataxe").expect("its grip").stance;
    // Turned over, the edge is every hafted weapon's: the hold's row.
    desk.set(Param::Edge, 180.0);
    assert_ne!(desk.table.rows.holds["hafted"].stance, held);
    assert_ne!(desk.set.grip_of("greataxe").unwrap().stance, axe);
    // Taken for the scythe alone it is the scythe's, as it is seen, and what was changed of
    // the hold's goes with it: the others have what the file has.
    desk.take_own();
    assert_eq!(desk.own(), Some(true));
    assert_eq!(desk.table.rows.holds["hafted"].stance, held);
    assert_eq!(desk.set.grip_of("greataxe").unwrap().stance, axe);
    assert_ne!(desk.set.grip_of("scythe").unwrap().stance, axe);
    let turned = desk.get(Param::Edge).expect("an edge");
    assert!((turned.abs() - 180.0).abs() < 0.5, "{turned}");
    assert_eq!(desk.sharers(), ["greataxe", "warhammer", "maul"]);
    let said = "The Scythe's own carry. The Greataxe, Warhammer and Maul keep theirs.";
    assert_eq!(desk.words_of_whose(), said);
    assert!(
        desk.said
            .0
            .starts_with("The Scythe has a carry of its own now")
    );
    // What is set from here on is its own; its guard is the hold's still.
    desk.set(Param::Up, -40.0);
    assert_eq!(desk.table.rows.holds["hafted"].stance, held);
    desk.set_what(What::Guard);
    assert_eq!(desk.own(), Some(false));
    desk.set_what(What::Carry);
    // Saved: one line more in its row, behind the others, and nothing else.
    desk.save();
    assert!(!desk.said.1, "{}", desk.said.0);
    let after = read();
    assert_eq!(after.lines().count(), before.lines().count() + 1);
    assert!(before.lines().all(|l| after.contains(l)));
    let new: Vec<&str> = after.lines().filter(|l| !before.contains(l)).collect();
    assert_eq!(new.len(), 1, "{new:?}");
    assert!(new[0].starts_with("stance = { at = [0.34, 0.22, -0.4], to = ["));
    assert!(new[0].ends_with(", two = true }"), "{}", new[0]);
    let row = "back = { way = \"up\" }   # its blade over the shoulder\nstance = { at";
    assert!(after.contains(row));
    read_as_shown(&path, &desk);
    // Changed and saved again: its numbers in their places.
    desk.set(Param::Turn, 10.0);
    desk.save();
    assert!(read().contains(", two = true, turn = 10 }"));
    read_as_shown(&path, &desk);
    // Undo and redo know it by its name.
    desk.undo(false);
    assert_eq!(desk.said.0, "Undone: the scythe's own carry");
    desk.undo(true);
    // Given back, the line is gone again and the file is the repo's.
    desk.give_own();
    assert_eq!(desk.own(), Some(false));
    assert!(
        desk.said
            .0
            .starts_with("The Scythe has the carry of its hold again")
    );
    desk.save();
    assert_eq!(read(), before);
    read_as_shown(&path, &desk);
    desk.undo(false);
    assert_eq!(desk.own(), Some(true));
    // A row the file has not yet takes its own carry with it.
    let mut row = desk.table.rows.props["scythe"].clone();
    row.guard = desk.table.rows.holds["hafted"].guard.clone();
    desk.table.rows.props.insert("sickle".into(), row);
    let text = write::written(&before, &desk.table.saved, &desk.table.rows).expect("a text");
    let tail = &text[text.find("[prop.sickle]").expect("its row")..];
    assert!(tail.contains("\nstance = { at = [") && tail.contains("\nguard = { at = ["));
}

/// The same on the screen: whose a carry is stands over its numbers, and where what is seen is
/// fine and another weapon of the hold is not, the two ways out stand under them.
#[test]
fn whose_a_carry_is_is_chosen_on_the_screen() {
    let mut desk = desk();
    desk.take_hold("hafted");
    desk.take_weapon("scythe");
    desk.set_what(What::Carry);
    desk.set(Param::Edge, 180.0);
    desk.heard();
    // The build's word: the scythe is taken, and the great axe is named as what it is.
    let (said, news) = desk.says_the_build();
    assert_eq!(news, super::verdict::News::Bad);
    let begins = "The game's build would take the Scythe like this, but not the Greataxe, which has \
                  the same carry: Greataxe, 44 frames in the trunk and 28 in the head";
    assert!(said.starts_with(begins), "{said}");
    assert_eq!(desk.refused_with_it(), ["greataxe"]);
    let mut h = Hands::on(desk);
    let seen = |h: &Hands, id: &str| h.state.find_id(id).is_some();
    for id in [
        "pose.whose.hold",
        "pose.whose.own",
        "pose.alone",
        "pose.other",
    ] {
        assert!(seen(&h, id), "{id}");
    }
    // The great axe looked at: it is the one that is refused, and nothing is offered of it.
    h.click("pose.other");
    assert_eq!(
        (h.desk.weapon.as_str(), h.desk.what),
        ("greataxe", What::Carry)
    );
    assert!(h.desk.refused_with_it().is_empty());
    let (said, _) = h.desk.says_the_build();
    assert!(
        said.starts_with("The game's build refuses this: Greataxe, 44 frames"),
        "{said}"
    );
    h.frame();
    assert!(!seen(&h, "pose.alone") && seen(&h, "pose.whose.own"));
    // Kept for the scythe alone, the build takes all of it.
    h.desk.turn_to("scythe");
    h.frame();
    h.click("pose.alone");
    assert_eq!(h.desk.own(), Some(true));
    assert_eq!(h.desk.heard(), super::verdict::Word::Takes);
    assert_eq!(h.desk.says_the_build().0, "The game's build would take it");
    h.frame();
    assert!(!seen(&h, "pose.alone"));
    // And handed back by the switch.
    h.click("pose.whose.hold");
    assert_eq!(h.desk.own(), Some(false));
    h.click("pose.whose.own");
    assert_eq!(h.desk.own(), Some(true));
    // A hold of one weapon has nothing to choose.
    h.desk.take_hold("spear");
    h.desk.set_what(What::Carry);
    h.frame();
    assert!(!seen(&h, "pose.whose.own") && !h.desk.shares());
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
                let mut table = Table::open(&path, None, &content()).expect("the table");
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
    assert!(refused(&text).starts_with("movement overhead would not be in the file"));
    let broken = text.replacen("keys = [", "keys = [,", 1);
    assert!(refused(&broken).starts_with("movement overhead cannot be written"));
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
    let table = Table::open(&mine, None, &content()).expect("mine");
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
    let table = Table::open(&path, None, &content()).expect("there again");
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
    let table = Table::open(&path, None, &content()).expect("the table");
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
    // (So far along that the staff goes through a small body: that is said, and it is saved.)
    assert!(desk.said.0.starts_with("Saved"), "{}", desk.said.0);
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
    let mut table = Table::open(&path, None, &content()).expect("the table");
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
        let mut names: Vec<String> = Vec::new();
        for m in &desk.moves {
            // (A movement that nobody plays is on every weapon's list.)
            let played = !matches!(m.player.who, Who::Nobody(_));
            if played && !m.name.is_empty() && !names.contains(&m.name) {
                names.push(m.name.clone());
            }
        }
        names.join(" ")
    };
    assert_eq!(of("hafted", "greataxe"), "overhead");
    assert_eq!(of("hafted", "warhammer"), "overhead slam");
    // (Its Whirlwind goes by the hold's own blow, as the game plays it.)
    assert_eq!(of("hafted", "scythe"), "sweep overhead");
    assert_eq!(of("hafted", "maul"), "overhead");
    assert_eq!(of("heavy", "claymore"), "overhead");
    assert_eq!(of("spear", "spear"), "thrust");
    assert_eq!(of("staff", "staff"), "sweep");
    assert_eq!(of("staff", "thorn_staff"), "sweep");
    // (The pommel's blow is a recorded one since 2026-12-31, no movement of grips.toml.)
    assert_eq!(of("blade", "sword"), "");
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
    // (It stands by the body's own pose: the numbers are seen on the quickest stride.)
    let sprint = desk.quickest();
    assert!(!desk.running && desk.what == What::Does(sprint));
    assert_eq!(desk.name_here(), "wand_sprint");
    assert!(desk.params().contains(&Param::Forward));
    desk.take_hold("heavy");
    desk.set_what(What::Carry);
    assert!(!desk.running);
}

#[test]
fn the_time_line_and_the_seconds_are_one() {
    let mut desk = desk();
    for hold in desk.holds() {
        desk.take_hold(&hold);
        for i in 0..desk.moves.len() {
            desk.set_what(What::Blow(i));
            // (A recorded movement without both its marks has no moments between them, and a
            // guard comes to the moment 2 and turns back.)
            let Some((_, clip)) = desk.clip() else {
                // (The body's own guard, that no row has.)
                assert_eq!(desk.moves[i].player, desk.plain(Kind::Guard));
                continue;
            };
            let marked = clip.mark(clip.strike).is_some() && clip.mark(clip.rest).is_some();
            let guards = desk.moves[i].player.kind == Kind::Guard;
            for k in 0..=30 {
                let share = k as f32 / 30.0;
                // (What has no wind-up begins at its moment 1.)
                let at_once = desk.moves[i].act.windup <= 0.0 && share < 0.34;
                if !marked || at_once || (guards && share > 0.66) {
                    continue;
                }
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
    // (The fourth: a window as large as a screen of 2560 by 1440 has room for.)
    for size in [
        (1280.0, 720.0),
        (1920.0, 1080.0),
        (2560.0, 1440.0),
        (2560.0, 1384.0),
    ] {
        for (hold, what) in [
            ("hafted", What::Blow(1)),
            ("blade", What::Carry),
            ("bow", What::Fist),
            ("staff", What::Fist),
            ("staff", What::Guard),
            ("shield", What::Blow(0)),
            ("bow", What::Blow(0)),
        ] {
            desk.take_hold(hold);
            desk.take_weapon(if hold == "hafted" { "warhammer" } else { hold });
            desk.set_what(what);
            let mut canvas = Recorder::with_bundle(size.0, size.1);
            let mut state = UiState::default();
            let input = UiInput::default();
            let mut ui = panel::begin(&mut canvas, &mut state, &input);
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

/// A window too low for a moment's ten numbers: they are scrolled, by the wheel over them, by
/// the bar and by the key that lights another one. What puts a moment in stays in sight, and
/// a press where a number lies out of sight is not that number's.
#[test]
fn the_numbers_scroll_in_a_low_window() {
    let mut desk = desk();
    desk.take_hold("hafted");
    desk.take_weapon("warhammer");
    desk.set_what(What::Blow(1));
    assert_eq!(desk.params().len(), 10);
    let mut h = Hands::on(desk);
    let seen = |h: &Hands, id: &str| h.state.find_id(id).is_some();
    // (As it is laid out for, all of them are there and nothing is scrolled.)
    assert!(seen(&h, "pose.slider.slide") && !seen(&h, "pose.more"));
    h.canvas = Recorder::with_bundle(1280.0, 480.0);
    for _ in 0..2 {
        h.frame();
    }
    for id in ["pose.more", "pose.add", "pose.remove", "pose.slider.when"] {
        assert!(seen(&h, id), "{id}");
    }
    assert!(!seen(&h, "pose.slider.slide"));
    let rail = h.state.find_id("pose.more").unwrap().rect;
    // A press under them, where the last numbers would lie, lights none of them.
    let lit = h.desk.param;
    for under in 0..30 {
        h.input.cursor = (rail.x - 150.0, rail.y + rail.h + under as f32);
        (h.input.pressed, h.input.down) = (true, true);
        h.frame();
        h.input.released = true;
        h.frame();
        assert_eq!(h.desk.param, lit, "{under}");
    }
    // The wheel.
    h.input.cursor = (rail.x - 150.0, rail.y + 20.0);
    h.input.wheel = -100.0;
    h.frame();
    h.frame();
    assert!(seen(&h, "pose.slider.slide") && !seen(&h, "pose.slider.when"));
    assert!(seen(&h, "pose.add") && seen(&h, "pose.remove"));
    // The key that lights another number brings it into sight.
    while h.desk.param != Param::When {
        h.desk.next_param(1);
    }
    h.frame();
    assert!(seen(&h, "pose.slider.when") && !seen(&h, "pose.slider.slide"));
    // The bar, taken at its foot and let go.
    h.input.cursor = (rail.x + rail.w * 0.5, rail.y + rail.h - 1.0);
    (h.input.pressed, h.input.down) = (true, true);
    h.frame();
    h.input.down = true;
    h.frame();
    h.input.released = true;
    h.frame();
    assert!(seen(&h, "pose.slider.slide") && !seen(&h, "pose.slider.when"));
    assert_eq!(h.desk.param, Param::When);
}

/// The bench's screen with hands on it, without its window: what `window::Bench` does with a
/// key and a frame.
pub(super) struct Hands {
    pub(super) canvas: Recorder,
    pub(super) state: UiState,
    pub(super) input: UiInput,
    pub(super) panel: panel::Panel,
    pub(super) keys: Keys,
    pub(super) camera: Camera,
    pub(super) desk: Desk,
}

const SIZE: (f32, f32) = (1920.0, 1080.0);

impl Hands {
    pub(super) fn on(desk: Desk) -> Hands {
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

    pub(super) fn frame(&mut self) {
        let mut input = std::mem::take(&mut self.input);
        if self.state.typing_in().is_some() && self.panel.list.is_none() && !self.panel.finds() {
            panel::Panel::letters(&mut input.text, &mut self.desk);
        }
        let mut ui = panel::begin(&mut self.canvas, &mut self.state, &input);
        let compares = self.keys.compares;
        (self.panel).frame(&mut ui, &input, &mut self.desk, &mut self.camera, compares);
        ui.end();
        for press in self.keys.waited() {
            self.act(press);
        }
        self.input.cursor = input.cursor;
    }

    pub(super) fn act(&mut self, press: Press) {
        match (press.code, press.ctrl) {
            (KeyCode::KeyS, true) => self.desk.save(),
            (KeyCode::KeyZ, true) => self.desk.undo(false),
            (KeyCode::ArrowUp, _) => self.desk.nudge(self.desk.param, 1.0),
            _ => {}
        }
    }

    /// A widget of the side brought into sight, by the wheel over it.
    pub(super) fn bring(&mut self, id: &str) {
        // (What the last press made higher or lower has its place from the next frame on.)
        self.frame();
        for wheel in [100.0, -8.0, -8.0, -8.0, -8.0] {
            // (All of it: what is cut takes no press.)
            let low = SIZE.1 - 300.0;
            let there = self.state.find_id(id).map(|s| s.rect);
            if there.is_some_and(|r| r.x < SIZE.0 - 470.0 || r.y + r.h < low || r.y > low + 40.0) {
                return;
            }
            self.input.cursor = (SIZE.0 - 200.0, 500.0);
            self.input.wheel = wheel;
            self.frame();
            self.frame();
        }
    }

    pub(super) fn click(&mut self, id: &str) {
        self.bring(id);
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

    pub(super) fn down(&mut self, code: KeyCode, text: &str) {
        let (shift, ctrl) = (self.keys.shift, self.keys.ctrl);
        if (self.panel).listens(code, shift, ctrl, text, &mut self.input) {
            return;
        }
        let writes = self.state.typing_in().is_some();
        match (self.keys).down(code, false, writes, &mut self.panel.leaves) {
            For::Bench(press) => self.act(press),
            For::Field(key) => self.input.keys.push(key),
            For::Letters => self.input.text += text,
            For::Nobody => {}
        }
    }

    pub(super) fn ctrl(&mut self, code: KeyCode) {
        self.keys.ctrl = true;
        self.down(code, "");
        self.keys.ctrl = false;
    }

    /// All of the field's text written anew, every letter in a frame of its own.
    pub(super) fn write(&mut self, text: &str) {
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
        // (A view that is on has its key among its words, and no cap of its own.)
        let seen = h.state.seen.iter().filter(|s| s.id.is_some());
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

pub(super) fn ability(key: &str, kind: Kind) -> Player {
    Player {
        who: Who::Ability(key.into()),
        kind,
    }
}

/// The bench on the staff's guard, in a directory of its own.
pub(super) fn at_the_staff_s_guard(name: &str) -> (PathBuf, Desk) {
    let path = copy(name);
    let mut desk = desk_on(&path);
    desk.take_hold("staff");
    desk.set_what(What::Guard);
    (path, desk)
}

/// The owner's own case, start to finish: a staff's guard copied, moved, given to Frost Breath,
/// its legs planted, saved; both tables read by gm-content, and nothing else of either is other.
#[test]
fn a_movement_of_his_own_is_made_given_planted_and_saved() {
    let (path, mut desk) = at_the_staff_s_guard("own");
    let guard = desk.table.rows.holds["staff"]
        .guard
        .clone()
        .expect("a guard");
    assert_eq!(desk.make("Ledeni dah!"), Ok(true));
    let key = "ledeni_dah";
    assert_eq!(desk.movement().as_deref(), Some(key));
    let row = desk.table.rows.blows[key].clone();
    assert_eq!(
        (row.two, row.keys.len(), row.keys[0].t),
        (guard.two, 1, 1.0)
    );
    assert_eq!((row.keys[0].at, row.keys[0].to), (guard.at, guard.to));
    desk.set(Param::Up, 20.0);
    let breath = ability("chill_wave", Kind::Cast);
    desk.give(breath.clone(), Some(key));
    assert_eq!(desk.player(), Some(breath.clone()));
    desk.set_legs(Some("idle"));
    assert_eq!(desk.movement().as_deref(), Some(key), "{}", desk.said.0);
    desk.save();
    assert!(!desk.said.1, "{}", desk.said.0);
    assert!(!desk.table.changed());

    // gm-content reads both: the grips with the one row more, the plays with the one row other.
    let dir = path.parent().expect("a directory");
    let now = Grips::load(dir).expect("the grips");
    assert_eq!(now.problems(), Vec::<String>::new());
    assert_eq!(now.blows[key], desk.table.rows.blows[key]);
    let before = Grips::load(&content()).expect("the repo's");
    assert_eq!(now.holds, before.holds);
    let mut others = now.blows.clone();
    others.remove(key);
    assert_eq!(others, before.blows);
    let read = |dir: &Path| {
        let text = std::fs::read_to_string(dir.join("anims.toml")).expect("anims.toml");
        (gm_content::plays::read(&text).expect("the rows"), text)
    };
    let ((was, old), (is, new)) = (read(&content()), read(dir));
    assert_eq!(was.len(), is.len());
    let sorted = |mut rows: Vec<PlayRow>| {
        super::plays::in_order(&mut rows);
        rows
    };
    for (a, b) in sorted(was).iter().zip(&sorted(is)) {
        match a.ability.as_deref() {
            Some("chill_wave") => {
                // (Its recorded movement has no mark where the cast is through: the plain cast
                // gives the movement its times.)
                assert_eq!((b.clip.as_str(), b.legs.as_deref()), ("cast", Some("idle")));
                assert_eq!(b.path.as_deref(), Some(key));
            }
            _ => assert_eq!(a, b),
        }
    }
    let row = "ability = \"chill_wave\"\nclip = \"staff_breath\"\ntwo = \"over\"\n";
    let put = "ability = \"chill_wave\"\nclip = \"cast\"\ntwo = \"over\"\nlegs = \"idle\"\n\
               path = \"ledeni_dah\"\n";
    assert_eq!(new, old.replace(row, put));
    let grips = std::fs::read_to_string(&path).expect("the grips");
    assert!(grips.starts_with(&repo()));

    // Opened again it is all there, and one press gives the spell back what it had.
    let mut again = desk_on(&path);
    again.take_hold("staff");
    again.look_at(breath);
    assert_eq!(again.movement().as_deref(), Some(key));
    assert_eq!(again.keys().len(), 1);
    assert!(!again.is_the_game_s());
    again.give_back();
    assert_eq!(again.movement(), None);
    assert!(again.is_the_game_s());
    again.save();
    assert_eq!(read(dir).1, old);
}

/// The bench resolves the rows as the build does: today's table is the built set's own.
#[test]
fn the_rows_are_the_built_set_s_own() {
    let desk = desk();
    let manifest = Manifest::decode(&built("manifest.gmc")).expect("the manifest");
    let set = ClipSet::decode(&built(&manifest.clips.expect("clips").file)).expect("the clips");
    let named = |set: &ClipSet| {
        let of = |list: &[String], i: u16| list.get(usize::from(i)).cloned();
        let row = |p: &gm_model::clips::Play| {
            let who = (of(&set.abilities, p.ability), of(&set.models, p.model));
            let plays = (p.clip, p.legs, p.path, p.speed, p.flags);
            (p.state, p.hold, who, plays)
        };
        // (What nobody plays is the bench's own to show: no key of an ability has a space.)
        let loose = |p: &&gm_model::clips::Play| {
            !of(&set.abilities, p.ability).is_some_and(|key| key.contains(' '))
        };
        let mut all: Vec<_> = set.plays.iter().filter(loose).map(row).collect();
        all.sort();
        all
    };
    assert_eq!(named(&desk.set), named(&set));
    assert_eq!(desk.set.holds, set.holds);
}

/// A player without a row of its own gets one, and loses it when it says nothing more; a hold's
/// plain cast is both its rows; a guard is the parry too.
#[test]
fn a_player_without_a_row_gets_one_of_its_own() {
    let path = copy("rows");
    let mut desk = desk_on(&path);
    desk.take_hold("staff");
    let was = desk.table.rows.plays.clone();
    // The Seal goes by the staff's casts: its row is the one the game picks for its time.
    let seal = ability("seal_of_silence", Kind::Cast);
    desk.look_at(seal.clone());
    let recorded = desk.words_of_play(desk.strikes().expect("a player"));
    desk.set_legs(Some("idle"));
    let own = seal.rows(&desk.table.rows.plays);
    assert_eq!(own.len(), 1);
    assert!(own[0].hold == "any" && own[0].legs.as_deref() == Some("idle"));
    assert_eq!(desk.words_of_play(desk.strikes().expect("it")), recorded);
    desk.set_legs(None);
    assert_eq!(desk.table.rows.plays, was);
    // The hold's own.
    for (kind, rows) in [(Kind::Cast, 2), (Kind::Guard, 2), (Kind::Blow, 1)] {
        let plain = desk.plain(kind);
        desk.give(plain.clone(), Some("overhead"));
        let own = plain.rows(&desk.table.rows.plays);
        assert_eq!(own.len(), rows, "{kind:?}");
        assert!(own.iter().all(|r| r.path.as_deref() == Some("overhead")));
        assert_eq!(desk.movement().as_deref(), Some("overhead"));
        desk.give_back();
        assert_eq!(desk.table.rows.plays, was, "{kind:?}");
    }
    // A bow has no guard in the table: a movement gives it one, with the block's times.
    desk.take_hold("bow");
    let guard = desk.plain(Kind::Guard);
    desk.give(guard.clone(), Some("overhead"));
    let own = guard.rows(&desk.table.rows.plays);
    assert_eq!(own.len(), 2);
    assert!(own.iter().all(|r| r.legs.as_deref() == Some("idle")));
    desk.save();
    assert!(!desk.said.1, "{}", desk.said.0);
    desk.plays(None);
    desk.give_back();
    desk.save();
    let text = |dir: &Path| std::fs::read_to_string(dir.join("anims.toml")).expect("anims");
    let dir = path.parent().expect("a directory");
    assert_eq!(text(dir), text(&content()));
}

/// He can call it something else and take it away again; whoever played it goes along.
#[test]
fn a_movement_is_renamed_and_taken_away() {
    let (path, mut desk) = at_the_staff_s_guard("name");
    let breath = ability("chill_wave", Kind::Cast);
    desk.make("one").expect("made");
    desk.give(breath.clone(), Some("one"));
    let before = desk.table.rows.clone();
    desk.rename("Two words").expect("renamed");
    assert!(!desk.table.rows.blows.contains_key("one"));
    let row = &breath.rows(&desk.table.rows.plays)[0];
    assert_eq!(row.path.as_deref(), Some("two_words"));
    // A name that is taken gets a number; one of nothing is refused.
    assert!(desk.rename("  ").is_err());
    desk.rename("overhead").expect("renamed");
    assert_eq!(desk.movement().as_deref(), Some("overhead_2"));
    desk.save();
    assert!(!desk.said.1, "{}", desk.said.0);
    desk.take_away();
    assert_eq!(
        (desk.player(), desk.movement()),
        (Some(breath.clone()), None)
    );
    let committed = repo();
    desk.save();
    assert!(!desk.said.1, "{}", desk.said.0);
    assert_eq!(
        std::fs::read_to_string(&path).expect("the grips"),
        committed
    );
    // Undone step by step, each says what it was.
    desk.undo(false);
    assert!(
        desk.said.0.starts_with("Undone: the movement"),
        "{}",
        desk.said.0
    );
    assert_eq!(desk.movement().as_deref(), Some("overhead_2"));
    desk.undo(false);
    desk.undo(false);
    assert_eq!(desk.table.rows, before);
    // What the game came with stays, where the table is a copy.
    desk.look_at(desk.plain(Kind::Blow));
    assert_eq!(desk.movement().as_deref(), Some("sweep"));
    assert!(desk.kept("sweep").is_some());
    desk.take_away();
    assert!(desk.table.rows.blows.contains_key("sweep"));
}

/// The legs of another recorded movement: the hips and the legs alone, on all three bodies.
#[test]
fn legs_are_another_s_and_nothing_else_is() {
    use gm_model::rig::bone;
    let mut desk = desk();
    desk.take_hold("staff");
    desk.look_at(ability("staff", Kind::Blow));
    for path in [None, Some("sweep")] {
        desk.plays(path);
        desk.set_legs(None);
        // (Where every fade between two parts is over.)
        desk.seek(2.4 / 3.0);
        let own = desk.drawn(false);
        let m = desk.strikes().expect("a blow").clone();
        for legs in ["idle", "kick", "walk"] {
            desk.set_legs(Some(legs));
            assert!((desk.moment() - 2.4).abs() < 2e-3, "{legs}");
            let now = desk.drawn(false);
            let other = desk.strikes().expect("a blow");
            assert_eq!((other.act, other.end, other.stop), (m.act, m.end, m.stop));
            for (a, b) in own.iter().zip(&now) {
                let legs_moved = a.pose.rot[bone::THIGH_R].angle_between(b.pose.rot[bone::THIGH_R]);
                assert!(legs_moved > 0.01, "{path:?} {legs}: {legs_moved}");
                // (The trunk faces where it did, whichever way the hips under it stand.)
                let facing = |d: &super::bodies::Drawn| {
                    d.pose.rot[bone::HIPS] * d.pose.rot[bone::SPINE] * d.pose.rot[bone::CHEST]
                };
                let turned = facing(a).angle_between(facing(b)).to_degrees();
                assert!(turned < 3.0, "{path:?} {legs}: {turned}");
            }
        }
    }
}

/// A recorded movement copied: the weapon of the middle body is where it was, at the moments.
#[test]
fn a_recorded_movement_is_copied_by_eye() {
    let mut desk = desk();
    for (hold, key, kind) in [
        ("staff", "chill_wave", Kind::Cast),
        ("blade", "sword", Kind::Blow),
        ("dagger", "dagger", Kind::Blow),
    ] {
        desk.take_hold(hold);
        desk.look_at(ability(key, kind));
        assert_eq!(desk.movement(), None);
        let places = [0.5, 1.0, 1.5, 2.0];
        let at = |desk: &mut Desk, saved: bool| {
            places.map(|t| {
                desk.seek(t / 3.0);
                desk.drawn(saved)[1].right
            })
        };
        let was = at(&mut desk, false);
        assert_eq!(desk.make("mine"), Ok(false), "{}", desk.said.0);
        assert!(desk.movement().is_some_and(|m| m.starts_with("mine")));
        let now = at(&mut desk, false);
        // (What the game does not show of it is not measured.)
        let shown = 3.0 * desk.stops() + 1e-3;
        let pairs = places.iter().zip(was.iter().zip(&now));
        for (t, (a, b)) in pairs.filter(|(t, _)| **t <= shown) {
            for x in [0.0, 20.0] {
                let of = |m: &glam::Mat4| m.transform_point3(Vec3::X * x);
                let apart = of(a).distance(of(b));
                // (Before the cut the way into it is a fade still, from another arm's bend.)
                let most = if *t < 1.0 { 9.0 } else { 4.0 };
                assert!(apart < most, "{key} {t} {x}: {apart} units");
            }
        }
    }
}

/// A held pose does not move while it is held, on the way of a cast and of a guard.
#[test]
fn a_pose_of_one_moment_is_held() {
    let (_, mut desk) = at_the_staff_s_guard("held");
    desk.make("held").expect("made");
    desk.give(desk.plain(Kind::Guard), Some("held"));
    let at = |desk: &mut Desk, t: f32| {
        desk.seek(t / 3.0);
        desk.drawn(false)[1].right.w_axis
    };
    let first = at(&mut desk, 1.0);
    for t in [1.2, 1.5, 1.9] {
        let off = at(&mut desk, t) - first;
        assert!(off.length() < 0.3, "{t}: {off}");
    }
    // Put another moment in: it is a movement, and what was held is still held.
    let held = at(&mut desk, 1.5);
    desk.seek(0.5 / 3.0);
    desk.add();
    let times: Vec<f32> = desk.keys().iter().map(|k| k.t).collect();
    assert_eq!(times, [0.5, 1.0, 2.0]);
    let off = at(&mut desk, 1.5) - held;
    assert!(off.length() < 0.3, "{off}");
}

/// A hand where the weapon is not, or is not as thick as its number says, is told at once, and
/// again by Save; the thickness can be taken from the weapon itself. (`gm-tools content build`
/// refuses the same row: `gm_model::grip::off_convention`.)
#[test]
fn what_the_build_would_refuse_is_said_when_it_is_set() {
    let path = copy("thick");
    let mut desk = desk_on(&path);
    let refuses = |desk: &Desk| {
        let grips = desk.table.with(&desk.table.rows);
        let grip = grips.grip("greataxe").expect("its row");
        let shape = grips.shape("greataxe");
        gm_model::grip::off_convention("greataxe", &desk.meshes["greataxe"], &grip, shape).len()
    };
    desk.set_what(What::Fist);
    assert_eq!((desk.refused_here().len(), refuses(&desk)), (0, 0));
    desk.set(Param::Round, 3.0);
    assert_eq!(desk.refused_here().len(), refuses(&desk));
    assert!(
        desk.said.1 && desk.said.0.contains("cannot be built"),
        "{}",
        desk.said.0
    );
    desk.save();
    assert!(
        desk.said.1 && desk.said.0.contains("what the game would refuse"),
        "{}",
        desk.said.0
    );
    assert!(desk.thinks_wrong());
    desk.take_thickness();
    assert_eq!(
        (desk.refused_here().len(), refuses(&desk)),
        (0, 0),
        "{}",
        desk.said.0
    );
    // Past the head of the axe there is nothing to hold.
    let end = desk.whole(Param::Along).1;
    for share in 0..=10 {
        desk.set(Param::Along, end * share as f32 / 10.0);
        assert_eq!(desk.refused_here().len(), refuses(&desk), "{share}");
        assert_eq!(desk.said.1, refuses(&desk) > 0, "{share}: {}", desk.said.0);
    }
}

/// The way out of a wrong thickness stands inside the panel, and is pressed there.
#[test]
fn the_thickness_is_taken_by_hand() {
    let mut desk = desk();
    desk.set_what(What::Fist);
    desk.set(Param::Round, 3.0);
    let mut h = Hands::on(desk);
    let button = h.state.find_id("pose.thickness").expect("the button").rect;
    assert!(
        button.y + button.h < SIZE.1 - 122.0 * 2.0 - 8.0,
        "{button:?}"
    );
    h.click("pose.thickness");
    assert!(h.desk.refused_here().is_empty() && !h.desk.said.1);
    assert!(h.state.find_id("pose.thickness").is_none());
}

/// A number put back to what the file has, by its field or its slider, is the file's row again.
#[test]
fn a_number_put_back_is_the_saved_row_again() {
    let mut desk = desk();
    desk.take_hold("hafted");
    desk.set_what(What::Blow(0));
    for param in desk.params().iter().copied() {
        for key in 0..desk.keys().len() {
            desk.pick(key);
            let Some(was) = desk.get(param) else { continue };
            let shown = (was * 10.0).round() / 10.0;
            let shown = if param == Param::When { was } else { shown };
            let (lo, hi) = desk.range(param);
            desk.set(
                param,
                if hi - was > was - lo {
                    was + 5.0
                } else {
                    was - 5.0
                },
            );
            desk.set(param, shown);
            assert!(
                !desk.table.changed(),
                "{param:?} {key}: {:?}",
                desk.table.changes()
            );
        }
    }
    desk.set_what(What::Fist);
    for param in desk.params().iter().copied() {
        let was = desk.get(param).expect("a number");
        desk.set(param, was + 4.0);
        desk.set(param, (was * 10.0).round() / 10.0);
        assert!(!desk.table.changed(), "{param:?}");
    }
}

/// Undo turns the bench to the row it changed, and says which.
#[test]
fn undo_shows_the_row_it_changed() {
    let mut desk = desk();
    desk.take_hold("heavy");
    desk.set_what(What::Carry);
    desk.set(Param::Up, -10.0);
    desk.take_hold("blade");
    desk.undo(false);
    assert_eq!((desk.hold.as_str(), desk.what), ("heavy", What::Carry));
    assert_eq!(desk.said.0, "Undone: the carry of heavy");
    assert!(!desk.table.changed());
}

/// Tables that do not fit each other or the content open all the same: a movement that is gone,
/// a weapon's row that is not there yet; and with grips alone, who plays what is the game's.
#[test]
fn tables_that_do_not_fit_open_and_say_so() {
    let path = copy("fit");
    let anims = path.with_file_name("anims.toml");
    let edit = |path: &Path, from: &str, to: &str| {
        let text = std::fs::read_to_string(path).expect("a table");
        assert!(text.contains(from), "{from}");
        std::fs::write(path, text.replacen(from, to, 1)).expect("written");
    };
    edit(&anims, "path = \"thrust\"", "path = \"gone\"");
    edit(&path, "[prop.spear]\n", "[prop.pike]\n");
    let mut desk = desk_on(&path);
    assert!(desk.said.1);
    let said = desk.said.0.clone();
    assert!(
        said.contains("gone") && said.contains("weapon spear"),
        "{said}"
    );
    assert!(desk.weapons_of("spear").contains(&"spear".to_string()));
    desk.save();
    let now = Grips::load(path.parent().expect("a directory")).expect("the grips");
    assert_eq!(now.problems(), Vec::<String>::new());
    let theirs = Grips::load(&content()).expect("the repo's");
    assert_eq!(now.props["spear"], theirs.props["spear"], "its fit with it");
    // His own names, and no table of who plays what yet.
    let mine = path.with_file_name("my-grips.toml");
    std::fs::write(&mine, repo()).expect("written");
    let mut desk = desk_on(&mine);
    assert_eq!(
        desk.table.anims_path(),
        path.with_file_name("my-anims.toml")
    );
    desk.set(Param::Up, 50.0);
    desk.save();
    assert!(!desk.table.anims_path().exists());
    desk.take_hold("staff");
    desk.look_at(ability("chill_wave", Kind::Cast));
    desk.set_legs(Some("idle"));
    desk.save();
    assert!(desk.table.anims_path().is_file(), "{}", desk.said.0);
}

/// Where either table was changed by somebody else, both go beside, as a pair.
#[test]
fn both_tables_go_beside_together() {
    let (path, mut desk) = at_the_staff_s_guard("pair");
    desk.make("mine").expect("made");
    desk.give(ability("chill_wave", Kind::Cast), Some("mine"));
    let anims = path.with_file_name("anims.toml");
    let theirs = std::fs::read_to_string(&anims).expect("anims") + "# another hand\n";
    std::fs::write(&anims, &theirs).expect("written");
    desk.save();
    assert!(
        desk.said.0.starts_with("Saved beside it"),
        "{}",
        desk.said.0
    );
    assert_eq!(std::fs::read_to_string(&anims).expect("anims"), theirs);
    assert_eq!(std::fs::read_to_string(&path).expect("grips"), repo());
    let mine = desk_on(desk.table.path());
    assert_eq!(mine.table.anims_path(), desk.table.anims_path());
    assert_eq!(mine.table.rows, desk.table.rows);
}

/// The rows' text whatever its shape: rows changed, taken out and put in, one after another.
#[test]
fn a_text_of_who_plays_what_reads_back_whatever_is_changed() {
    let text = "a = 1\n[[clip]]\nkey = \"x\"\n\n[[play]]\nstate = \"cast\"\nclip = \"x\"\n\n\n\
                [[play]] # a word\nstate = \"blow\"\nability = \"y\"\nclip = \"x\"\nlegs = \"idle\" # why\n\
                two = \"over\"\npath = \"p\"\nspin = true\n\n# the holds\n[holds]\nstaff = [\"staff\"]";
    let read = |t: &str| super::plays::rows(&super::toml::read(t).expect("a table")).expect("rows");
    let rows = read(text);
    let new = PlayRow {
        state: "guard".into(),
        hold: "staff".into(),
        path: Some("q".into()),
        ..rows[0].clone()
    };
    for bits in 0..32u32 {
        let mut now = rows.clone();
        let on = |b: u32| bits & (1 << b) != 0;
        if on(0) {
            now[0].legs = None;
        }
        if on(1) {
            now[1].path = Some("q".into());
            now[1].legs = Some("walk".into());
        }
        if on(2) {
            now.remove(1);
        }
        if on(3) {
            now.remove(0);
        }
        if on(4) {
            now.push(new.clone());
        }
        super::plays::in_order(&mut now);
        let out = super::plays::written(text, &now).expect("written");
        assert_eq!(read(&out), now, "{bits}:\n{out}");
        assert!(
            out.contains("# the holds\n[holds]\nstaff"),
            "{bits}:\n{out}"
        );
    }
}

/// The same with his hands: what is pressed and written, and what stands on the screen.
#[test]
fn a_movement_is_made_and_given_by_hand() {
    let path = copy("hands");
    let mut desk = desk_on(&path);
    desk.take_hold("staff");
    desk.set_what(What::Guard);
    let mut h = Hands::on(desk);
    let words = |h: &mut Hands, text: &str| {
        for c in text.chars() {
            h.down(KeyCode::F35, &c.to_string());
            h.frame();
        }
    };
    let shows = |h: &Hands, text: &str| h.state.shows(text);
    h.click("pose.new");
    // (The letters that are keys of the bench elsewhere are letters of the name.)
    words(&mut h, "Snow x");
    h.down(KeyCode::KeyN, "n");
    h.frame();
    h.down(KeyCode::Enter, "");
    h.frame();
    h.frame();
    assert!(
        h.desk.table.rows.blows.contains_key("snow_xn"),
        "{}",
        h.desk.said.0
    );
    assert!(!h.keys.compares);
    // Who plays it is asked at once; Down and Enter pick.
    assert!(shows(&h, "Who plays Snow xn?"));
    words(&mut h, "cast staff nova");
    assert!(shows(&h, "Frost Nova"));
    assert!(!shows(&h, "Firebolt"));
    h.down(KeyCode::Enter, "");
    h.frame();
    h.frame();
    assert_eq!(h.desk.player(), Some(ability("frost_nova", Kind::Cast)));
    assert_eq!(h.desk.movement().as_deref(), Some("snow_xn"));
    assert!(h.panel.list.is_none() && h.state.typing_in().is_none());
    // The legs one after another, and from the list by a click.
    h.click("pose.stands.plus");
    h.click("pose.stands.plus");
    let after = h.desk.strikes().and_then(|m| m.legs);
    h.click("pose.stands");
    words(&mut h, "planted");
    h.down(KeyCode::Enter, "");
    h.frame();
    h.frame();
    let legs = h.desk.strikes().and_then(|m| m.legs).expect("legs");
    assert!(h.desk.is_clip(legs, "idle") && after.is_some() && Some(legs) != after);
    // Escape closes a list and changes nothing; Ctrl+S closes it and saves.
    let rows = h.desk.table.rows.clone();
    h.click("pose.plays");
    h.down(KeyCode::Escape, "");
    h.frame();
    assert!(h.panel.list.is_none() && h.desk.table.rows == rows);
    h.click("pose.stands");
    h.ctrl(KeyCode::KeyS);
    h.frame();
    h.frame();
    assert!(h.desk.said.0.starts_with("Saved"), "{}", h.desk.said.0);
    assert!(h.panel.list.is_none() && !h.desk.table.changed());
    // One press gives the spell back what the game has it play; the movement stays, for others.
    h.click("pose.give_back");
    assert_eq!(h.desk.movement(), None);
    assert!(h.desk.table.rows.blows.contains_key("snow_xn"));
}

/// Every list stands on the screen with its words, at the window's sizes.
#[test]
fn the_lists_hold_their_words() {
    use super::chooser::{Asks, Chooser};
    let mut desk = desk();
    desk.take_hold("staff");
    desk.look_at(ability("chill_wave", Kind::Cast));
    for size in [(1280.0, 720.0), (1920.0, 1080.0), (2560.0, 1440.0)] {
        for asks in [
            Asks::Plays,
            Asks::Legs,
            Asks::New,
            Asks::Give("sweep".into()),
        ] {
            let mut canvas = Recorder::with_bundle(size.0, size.1);
            let mut state = UiState::default();
            let mut camera = Camera::new();
            let mut bench = panel::Panel::default();
            bench.list = Some(Chooser::new(asks.clone(), &desk));
            let input = UiInput::default();
            let mut ui = panel::begin(&mut canvas, &mut state, &input);
            bench.frame(&mut ui, &input, &mut desk, &mut camera, false);
            ui.end();
            assert!(bench.list.is_some(), "{asks:?}");
            assert_eq!(state.duplicate_ids, Vec::<String>::new());
            assert_eq!(state.clipped, Vec::<String>::new());
            let free = panel::free_of(size, f32::from(panel::scale_of(size)), true);
            let lines = state.seen.iter().filter(|s| {
                s.id.as_ref()
                    .is_some_and(|i| i.as_str().starts_with("pose.list"))
            });
            let mut n = 0;
            for seen in lines {
                n += 1;
                let r = seen.rect;
                let inside = r.x >= free.x && r.x + r.w <= free.x + free.w;
                let within = r.y >= free.y && r.y + r.h <= free.y + free.h + 0.5;
                assert!(inside && within, "{size:?} {asks:?}: {seen:?}");
            }
            assert!(n > 2, "{asks:?}");
        }
    }
}

/// Whatever is pressed in whatever order: nothing ends the bench, every table it saves opens
/// again as it is on the screen, and all of it can be undone.
#[test]
fn any_walk_over_the_bench_saves_what_it_shows() {
    let path = copy("walk");
    let dir = path.parent().expect("a directory").to_path_buf();
    let mut seed = 7u32;
    let mut roll = |n: usize| {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
        (seed >> 16) as usize % n
    };
    for walk in 0..12 {
        for file in ["grips.toml", "anims.toml"] {
            std::fs::copy(content().join(file), dir.join(file)).expect(file);
        }
        let mut desk = desk_on(&path);
        let first = desk.table.rows.clone();
        for step in 0..40 {
            let done = roll(19);
            match done {
                0 => {
                    let all = desk.every_action().clone();
                    let weapon = &all[roll(all.len())];
                    let action = &weapon.actions[roll(weapon.actions.len())];
                    desk.open_action(&weapon.key, &action.pick);
                    assert_eq!(desk.name_here(), action.name);
                }
                1 => desk.next_weapon(1),
                2 => desk.set_what([What::Fist, What::Carry, What::Guard][roll(3)]),
                3 => {
                    let all = desk.who("");
                    let pick = all[roll(all.len())].pick.clone();
                    desk.look_at(pick);
                }
                4 | 5 => {
                    let _ = desk.make(["one", "two", "a b"][roll(3)]);
                }
                6 | 7 => {
                    if let Some(key) = desk.movement() {
                        let all = desk.who("");
                        let pick = all[roll(all.len())].pick.clone();
                        if !matches!(pick.who, Who::Nobody(_)) {
                            desk.give(pick, Some(&key));
                        }
                    }
                }
                8 => desk.next_legs(1 + roll(9) as i32),
                9 => desk.give_back(),
                10 => desk.take_away(),
                11 => {
                    let _ = desk.rename(["three", "one"][roll(2)]);
                }
                12 => {
                    desk.seek(roll(30) as f32 / 30.0);
                    desk.add();
                }
                13 => desk.remove(),
                14 => {
                    let all = desk.params();
                    if !all.is_empty() {
                        let steps = roll(21) as f32 - 10.0;
                        desk.nudge(all[roll(all.len())], steps);
                    }
                }
                15 => desk.undo(roll(3) == 0),
                16 => desk.make_pose(),
                17 if desk.poses() => {
                    desk.posing.joint = Some(Joint::ALL[roll(Joint::ALL.len())]);
                    desk.seek(roll(30) as f32 / 30.0);
                    match roll(14) {
                        0 => desk.begin_standing(),
                        1 => desk.drop_pose(),
                        2 => desk.reset_joint(),
                        3 => desk.add_key(),
                        4 => desk.copy_pose(),
                        5 => desk.paste_pose(),
                        6 => desk.mirror_pose(),
                        7 => desk.set_ease(EASES[roll(3)].0),
                        8 => {
                            let at = roll(desk.own_keys().len());
                            desk.keep();
                            desk.move_key(at, roll(30) as f32 / 30.0);
                        }
                        9 => {
                            desk.keep();
                            desk.set_part(
                                [Part::Strike, Part::Rest][roll(2)],
                                roll(30) as f32 / 30.0,
                            );
                        }
                        10 => desk.hold_both(roll(2) == 0),
                        11 if desk.moves_by_hand() => {
                            desk.begin_from_the_game();
                        }
                        12 => desk.give_to_the_strides(),
                        _ => desk.nudge(Param::JointBend, roll(21) as f32 - 10.0),
                    }
                }
                _ => {
                    desk.save();
                    let said = &desk.said.0;
                    let good = said.starts_with("Saved") || said.starts_with("Nothing");
                    assert!(good, "{walk} {step}: {said}");
                    let again = Table::open(&path, None, &content()).expect("it opens");
                    assert_eq!(again.rows, desk.table.rows, "{walk} {step}");
                    assert_eq!(again.mended, Vec::<String>::new());
                }
            }
            let _ = desk.drawn(false);
        }
        let problems = desk.table.with(&desk.table.rows).problems();
        assert_eq!(problems, Vec::<String>::new());
        while desk.undoes().0 {
            desk.undo(false);
        }
        assert_eq!(desk.table.rows, first, "{walk}");
        desk.save();
        let now = Table::open(&path, None, &content()).expect("it opens");
        assert_eq!(now.rows, first, "{walk}");
    }
}
