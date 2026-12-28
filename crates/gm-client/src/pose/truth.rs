//! What the bench tells is what the game and its build do: the build's own word on the rows, the
//! two tables as one save, what is seen of a movement, how near a copy comes. (The second
//! review's findings of 2026-12-28, each as it was made to happen.)

use std::path::Path;

use gm_content::grips::{Grips, KeyRow};
use gm_content::held::{Over, count, over};
use gm_content::plays::{Names, Resolved};
use gm_model::blow::PHASES;
use gm_model::clips::ClipSet;
use gm_model::grip::Grip;
use gm_model::manifest::Manifest;
use winit::keyboard::KeyCode;

use super::desk::{Desk, Param, What};
use super::pair;
use super::panel;
use super::plays::{Kind, Player, Who};
use super::table::Table;
use super::tests::{
    Hands, ability, assets, at_the_staff_s_guard, built, content, copy, desk, desk_on, repo, world,
};
use super::verdict::{Build, News, Word};
use super::view::{Camera, View};

fn plain(hold: &str, kind: Kind) -> Player {
    Player {
        who: Who::Hold(hold.into()),
        kind,
    }
}

/// What `gm-tools content build` refuses of the two tables of a directory: made of the files by
/// its own steps (`gm-tools/src/clips.rs`), with nothing of the bench.
fn build_of(dir: &Path) -> Vec<Over> {
    let manifest = Manifest::decode(&built("manifest.gmc")).expect("the manifest");
    let set = built(&manifest.clips.expect("clips").file);
    let mut set = ClipSet::decode(&set).expect("the clips");
    let grips = Grips::load(dir).expect("the grips");
    assert_eq!(grips.problems(), Vec::<String>::new());
    for ((key, _), grip) in set.holds.iter().zip(&mut set.grips) {
        *grip = Grip {
            outline: grip.outline,
            ..grips.grip(key).expect(key)
        };
    }
    let (paths, blows): (Vec<_>, Vec<_>) = grips.paths().into_iter().unzip();
    set.blows = blows;
    let text = std::fs::read_to_string(dir.join("anims.toml")).expect("anims.toml");
    let rows = gm_content::plays::read(&text).expect("the rows");
    let clips: Vec<&str> = set.clips.iter().map(|c| c.key.as_str()).collect();
    let holds: Vec<String> = grips.of.keys().cloned().collect();
    let world = world();
    let abilities = world.pack.abilities.iter().map(|a| a.key.as_str());
    let abilities: Vec<&str> = abilities.collect();
    let models: Vec<&str> = rows.iter().filter_map(|r| r.model.as_deref()).collect();
    let mut out = Resolved::default();
    for row in &rows {
        let names = Names {
            clips: &clips,
            holds: &holds,
            paths: &paths,
            abilities: &abilities,
            models: &models,
        };
        out.add(row, &names).expect("a row");
    }
    (set.plays, set.abilities, set.models) = (out.plays, out.abilities, out.models);
    over(&count::totals(&count::all(&world.with(set))))
}

/// What the bench says the build refuses, once it has heard it.
fn bench_of(desk: &mut Desk) -> Vec<Over> {
    match desk.heard() {
        Word::Takes => Vec::new(),
        Word::Refuses(all) => all.into_iter().map(|r| r.over).collect(),
        other => panic!("{other:?}"),
    }
}

struct Dice(u64);

impl Dice {
    /// From -1 to 1.
    fn roll(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f32 % 2001.0 / 1000.0 - 1.0
    }
}

fn drag(desk: &mut Desk, dice: &mut Dice, by: f32) {
    for param in [
        Param::Forward,
        Param::Outward,
        Param::Up,
        Param::PointUp,
        Param::PointOut,
    ] {
        if let Some(v) = desk.get(param) {
            desk.set(param, v + dice.roll() * by);
        }
    }
}

/// Finding 1: carries, guards and movements dragged at random, saved: the bench says of each
/// what the build says of the files, weapon for weapon and frame for frame, both ways.
#[test]
fn the_bench_says_what_the_build_does() {
    let mut dice = Dice(0x9E37_79B9_7F4A_7C15);
    let (mut refused, mut taken) = (0, 0);
    let cases = [
        ("blade", What::Carry, 45.0),
        ("staff", What::Guard, 6.0),
        ("heavy", What::Blow(0), 25.0),
        ("spear", What::Guard, 40.0),
        ("dagger", What::Carry, 8.0),
        ("blade", What::Blow(0), 60.0),
    ];
    for (i, (hold, what, by)) in cases.into_iter().enumerate() {
        let path = copy(&format!("verdict-{i}"));
        let mut desk = desk_on(&path);
        desk.take_hold(hold);
        desk.set_what(what);
        if let What::Blow(_) = what {
            desk.make("mine").expect("made");
            for key in 0..desk.keys().len() {
                desk.pick(key);
                drag(&mut desk, &mut dice, by);
            }
        } else {
            drag(&mut desk, &mut dice, by);
        }
        desk.save();
        let mine = bench_of(&mut desk);
        let theirs = build_of(path.parent().expect("a directory"));
        assert_eq!(mine, theirs, "{hold} {what:?}");
        let (said, bad) = desk.said.clone();
        assert_eq!(bad, !theirs.is_empty(), "{said}");
        match theirs.is_empty() {
            true => taken += 1,
            false => refused += 1,
        }
    }
    assert!(refused > 1 && taken > 1, "{refused} refused, {taken} taken");
}

/// Finding 1, his words for it: a carry laid through the trunk is saved and said in red, with
/// the weapon and the frames, wherever the bench looks; it is never a plain green "Saved".
#[test]
fn a_carry_the_build_refuses_is_said_in_red() {
    let path = copy("carry");
    let mut desk = desk_on(&path);
    desk.take_hold("blade");
    desk.set_what(What::Carry);
    for (param, v) in [
        (Param::Outward, -20.0),
        (Param::Forward, 10.0),
        (Param::Up, -20.0),
        (Param::PointUp, 80.0),
        (Param::PointOut, -30.0),
    ] {
        desk.set(param, v);
    }
    // (Until the answer is there it is being asked, and that is no good news.)
    assert_eq!(desk.says_the_build().1, News::Waits);
    desk.save();
    assert!(!desk.table.changed());
    assert!(desk.said_news() != News::Good, "{}", desk.said.0);
    desk.heard();
    assert_eq!(desk.said_news(), News::Bad);
    let said = desk.said.0.clone();
    let begins = "Saved, but the game's build refuses this: Sword, 4,445 frames in the trunk";
    assert!(said.starts_with(begins), "{said}");
    // It is said as long as it is so, also beside another row, and at that one's save.
    desk.take_hold("spear");
    desk.set_what(What::Carry);
    desk.nudge(Param::Up, 1.0);
    desk.save();
    desk.heard();
    assert!(desk.said.0.contains("Sword, 4,445"), "{}", desk.said.0);
    assert_eq!(desk.says_the_build().1, News::Bad);
    // Put back, it is taken again.
    desk.undo(false);
    while desk.undoes().0 {
        desk.undo(false);
    }
    desk.save();
    desk.heard();
    assert_eq!(desk.said_news(), News::Good);
    assert!(desk.said.0.ends_with("The game's build takes it"));
    assert_eq!(desk.says_the_build().1, News::Good);
}

/// Where the build cannot be asked (a content that is not whole), it is said, and a save is no
/// good news either.
#[test]
fn a_build_that_cannot_be_asked_is_no_good_news() {
    let path = copy("nobody");
    let mut desk = desk_on(&path);
    let nowhere = path.with_file_name("nowhere");
    desk.build = Build::of(&nowhere, &nowhere);
    desk.nudge(Param::Forward, 2.0);
    desk.save();
    assert!(matches!(desk.heard(), Word::Nobody(_)));
    assert!(!desk.table.changed());
    assert_ne!(desk.said_news(), News::Good, "{}", desk.said.0);
    assert!(desk.said.0.contains("cannot be asked"), "{}", desk.said.0);
    assert_eq!(desk.says_the_build().1, News::Waits);
}

/// Findings 1 and 10: his overhead of 2026-12-28, which the build refuses for the great sword
/// alone. No other weapon is named, whatever the bench shows.
#[test]
fn his_overhead_is_refused_for_the_great_sword_and_no_other() {
    let path = copy("his-overhead");
    let mut desk = desk_on(&path);
    let keys = &mut desk.table.rows.blows.get_mut("overhead").expect("it").keys;
    keys[0] = KeyRow {
        t: 0.65,
        at: [-0.13, 0.24, 0.8],
        to: [-1.0, 0.0, 0.0],
        edge: Some([0.0, 0.0, 1.0]),
        turn: -18.0,
        lean: -14.0,
        slide: 0.22,
    };
    keys[2].t = 1.48;
    desk.set(Param::Lean, -9.0);
    desk.save();
    let mine = bench_of(&mut desk);
    assert_eq!(mine, build_of(path.parent().expect("a directory")));
    assert!(!mine.is_empty());
    assert!(mine.iter().all(|o| o.weapon == "greatsword"), "{mine:?}");
    let said = desk.says_the_build().0;
    assert!(
        said.contains("Greatsword") && !said.contains("Maul"),
        "{said}"
    );
}

/// What the build takes is never red: today's table, every carry and guard of it.
#[test]
fn todays_table_is_taken_and_nothing_of_it_is_red() {
    let mut desk = desk();
    assert_eq!(desk.heard(), Word::Takes);
    for hold in desk.holds() {
        desk.take_hold(&hold);
        for weapon in desk.weapons() {
            desk.take_weapon(&weapon);
            for what in [What::Carry, What::Guard, What::Blow(0)] {
                desk.set_what(what);
                assert_eq!(desk.says_the_build().1, News::Good, "{weapon} {what:?}");
                assert!(!desk.refuses_this_weapon());
            }
        }
    }
}

fn both(path: &Path) -> [String; 2] {
    ["grips.toml", "anims.toml"].map(|f| std::fs::read_to_string(path.with_file_name(f)).expect(f))
}

/// The two saved tables fit each other and are the bench's.
fn whole(path: &Path, desk: &Desk) {
    let again = Table::open(path, None, &content()).expect("it opens");
    assert_eq!(again.mended, Vec::<String>::new());
    assert_eq!(again.rows, desk.table.rows);
}

/// Finding 2: a movement taken away or renamed, and one of the two files cannot be written: both
/// are as they were, it is said, and the next save writes both.
#[test]
fn a_save_that_fails_between_the_two_tables_leaves_both() {
    for (i, renames) in [true, false].into_iter().enumerate() {
        for stuck in ["anims.toml.part", "grips.toml.part"] {
            let (path, mut desk) = at_the_staff_s_guard(&format!("between-{i}-{stuck}"));
            desk.make("one").expect("made");
            desk.give(ability("chill_wave", Kind::Cast), Some("one"));
            desk.save();
            whole(&path, &desk);
            let was = both(&path);
            let part = path.with_file_name(stuck);
            std::fs::create_dir_all(&part).expect("a directory");
            let two = desk.table.rows.blows["one"].clone();
            match renames {
                true => {
                    // (As a key that goes: the row under another one.)
                    desk.table.rows.blows.remove("one");
                    desk.table.rows.blows.insert("two".into(), two);
                    let plays = &mut desk.table.rows.plays;
                    let rows = plays
                        .iter_mut()
                        .filter(|r| r.path.as_deref() == Some("one"));
                    rows.for_each(|r| r.path = Some("two".into()));
                }
                false => desk.take_away(),
            }
            desk.save();
            assert!(desk.said.1 && desk.said.0.starts_with("Not saved"));
            assert!(desk.said.0.contains("as they were"), "{}", desk.said.0);
            assert_eq!(both(&path), was, "{stuck}");
            assert!(desk.table.changed() && !pair::begun(&path).exists());
            std::fs::remove_dir(&part).expect("gone");
            desk.save();
            assert!(!desk.table.changed(), "{}", desk.said.0);
            whole(&path, &desk);
        }
    }
}

/// The same where the bench ends between the two, at any place of the save: the next start
/// finishes it, says so, and Frost Breath plays his movement.
#[test]
fn a_save_that_is_cut_off_is_finished_by_the_next_start() {
    let (path, mut desk) = at_the_staff_s_guard("cut");
    desk.make("one").expect("made");
    desk.give(ability("chill_wave", Kind::Cast), Some("one"));
    let new = desk.table.rows.clone();
    let was = both(&path);
    desk.save();
    let now = both(&path);
    let begun = pair::begun(&path);
    let write = |[grips, anims]: [&String; 2]| {
        std::fs::write(&path, grips).expect("grips");
        std::fs::write(path.with_file_name("anims.toml"), anims).expect("anims");
        // (What lies there while a save is under way: the file `Pair::save` begins with.)
        let was = was.clone().map(Some);
        pair::tests_begin(&path, was, now.clone());
    };
    for there in [[&was[0], &was[1]], [&now[0], &was[1]], [&was[0], &now[1]]] {
        write(there);
        let again = desk_on(&path);
        assert!(again.said.0.contains("finished now"), "{}", again.said.0);
        assert_eq!(again.table.rows, new);
        assert_eq!(both(&path), now);
        assert!(!begun.exists() && !again.table.changed());
    }
    // Where somebody changed a table since, it is left, and so is what was to be written.
    let theirs = now[0].clone() + "# another hand\n";
    write([&theirs, &was[1]]);
    let again = Table::open(&path, None, &content()).expect("it opens");
    assert!(
        again.mended[0].contains("changed since"),
        "{:?}",
        again.mended
    );
    assert_eq!(both(&path)[0], theirs);
    assert!(!begun.exists());
}

/// A pair that a bench before this one left broken by a rename: the tie is kept, and said.
#[test]
fn a_rename_that_was_cut_off_keeps_its_tie() {
    let (path, mut desk) = at_the_staff_s_guard("tie");
    desk.make("one").expect("made");
    desk.give(ability("chill_wave", Kind::Cast), Some("one"));
    desk.save();
    let text = both(&path)[0].replace("[blow.one]", "[blow.two]");
    std::fs::write(&path, text).expect("written");
    let mut again = desk_on(&path);
    assert!(again.said.0.contains("plays two"), "{}", again.said.0);
    again.look_at(ability("chill_wave", Kind::Cast));
    assert_eq!(again.movement().as_deref(), Some("two"));
    again.save();
    whole(&path, &again);
}

/// Finding 3: an ability whose cast the game draws for a tick, or as a dash, says so in the list
/// and once it is picked; its time line is bright nowhere. Of the rest nothing is said.
#[test]
fn what_the_game_never_shows_is_said() {
    let (_, mut desk) = at_the_staff_s_guard("seen");
    desk.make("mine").expect("made");
    let mut hidden = Vec::new();
    for a in desk.abilities.clone() {
        if a.retired || a.creature || a.guards {
            continue;
        }
        let player = ability(&a.key, a.kind());
        desk.give(player.clone(), Some("mine"));
        let said = desk.said.0.contains("never shows it") || desk.said.0.contains("too short");
        let line = desk.who(&a.name).into_iter().find(|l| l.pick == player);
        let listed = line.expect("a line").cells[2].clone();
        let listed = listed.starts_with("not seen");
        let bright: f32 = desk.seen().iter().map(|(a, b)| b - a).sum();
        assert_eq!((said, listed), (bright == 0.0, bright == 0.0), "{}", a.key);
        assert_eq!(desk.not_seen().is_some(), said, "{}", a.key);
        if said {
            hidden.push(a.key.clone());
        }
    }
    // (By the zone's own stances: `gm_core::sim::script_stances` and its test.)
    for key in [
        "charge",
        "dash",
        "leap",
        "blink",
        "fortify",
        "haste",
        "vanish",
        "slip",
        "primal_rage",
        "will_of_steel",
        "musket",
        "pistol",
        "carbine",
    ] {
        assert!(hidden.iter().any(|k| k == key), "{key} of {hidden:?}");
    }
    for key in [
        "chill_wave",
        "sword",
        "greatsword",
        "frost_nova",
        "shadow_dart",
    ] {
        assert!(!hidden.iter().any(|k| k == key), "{key}");
    }
}

/// Finding 8: a hold's plain guard and cast beside a shield or a book.
#[test]
fn what_the_left_arm_plays_instead_is_said() {
    let path = copy("arm");
    let mut desk = desk_on(&path);
    desk.take_hold("blade");
    desk.set_what(What::Guard);
    desk.make("mine").expect("made");
    desk.give(plain("blade", Kind::Cast), Some("mine"));
    let said = desk.said.0.clone();
    assert!(said.contains("with a shield on the left arm"), "{said}");
    desk.give(plain("blade", Kind::Guard), Some("mine"));
    let said = desk.said.0.clone();
    assert!(said.contains("focus") && said.contains("shield"), "{said}");
    let line = desk.who("blade").into_iter();
    let line = line
        .filter(|l| l.cells[2].starts_with("not with a"))
        .count();
    assert_eq!(line, 2);
    // What takes both hands has nothing beside it.
    desk.take_hold("heavy");
    desk.give(plain("heavy", Kind::Guard), Some("mine"));
    assert_eq!(desk.not_seen(), None);
}

/// Finding 4: a copy of a recorded movement stays near it between its moments as well, on the
/// middle body within 10 cm at the weapon's tip; and what the screen says of each body is so.
#[test]
fn a_copy_stays_near_what_it_is_of() {
    let mut desk = desk();
    let mut far = Vec::new();
    for hold in desk.holds() {
        desk.take_hold(&hold);
        if !desk.leads() {
            continue;
        }
        let players: Vec<Player> = desk.moves.iter().map(|m| m.player.clone()).collect();
        for player in players.into_iter().filter(|p| p.ability().is_some()) {
            desk.look_at(player.clone());
            let Some(m) = desk.strikes().cloned() else {
                continue;
            };
            if !m.name.is_empty() || m.clip.is_none() {
                continue;
            }
            let hi = desk
                .set
                .grip_of(&desk.arms.right)
                .expect("a grip")
                .outline
                .hi;
            let instants = 97;
            let tips = |desk: &Desk| -> Vec<[glam::Vec3; 3]> {
                let scene = desk.scene(false);
                let at = |i: usize| m.stop.min(desk.long().1) * i as f32 / instants as f32;
                let tip = |t: f32| {
                    desk.shown().map(|b| {
                        scene
                            .pose(b, t, 0.0)
                            .right
                            .transform_point3(glam::Vec3::X * hi)
                    })
                };
                (0..=instants).map(|i| tip(at(i))).collect()
            };
            let was = tips(&desk);
            assert_eq!(desk.make("mine"), Ok(false), "{player:?}");
            assert!(desk.keys().len() <= 32);
            let now = tips(&desk);
            let off = [0, 1, 2].map(|b| {
                let pairs = was.iter().zip(&now);
                pairs.fold(0.0f32, |most, (x, y)| most.max(x[b].distance(y[b]))) * 100.0 / 32.0
            });
            let said = desk.said.0.clone();
            assert!(said.contains("at the worst: the Brute"), "{said}");
            let middle = said
                .split("the Sorceress ")
                .nth(1)
                .expect("the middle body");
            let middle: f32 = middle.split(' ').next().unwrap().parse().expect("cm");
            // (It is measured at more instants than here, and says the worst of them.)
            if m.hidden.is_none() {
                assert!(off[1] < middle * 1.2 + 4.0, "{said} {off:?}");
                far.push((
                    off[1],
                    format!("{player:?}: {off:?}, {}", desk.keys().len()),
                ));
            }
            desk.undo(false);
        }
    }
    far.sort_by(|a, b| a.0.total_cmp(&b.0));
    let over = far.iter().filter(|(cm, _)| *cm > 10.0).count();
    let list: Vec<String> = far.iter().map(|(_, words)| words.clone()).collect();
    println!("{over} of {} over 10 cm\n{}", far.len(), list.join("\n"));
    // (Before: 5 moments, and 13 to 17 cm at the median, 91 to 165 at the sword's cuts. What is
    // over still is what the solver draws otherwise, or a cut of a few frames.)
    assert!(far[far.len() / 2].0 < 8.0, "{}", list.join("\n"));
    assert!(over <= FAR_COPIES, "{over}: {}", list.join("\n"));
    let cut = |key: &str| {
        far.iter()
            .find(|(_, words)| words.contains(&format!("\"{key}\"")))
    };
    for key in ["sword", "sword_2", "sword_3"] {
        assert!(cut(key).is_some_and(|(cm, _)| *cm < 32.0), "{key}");
    }
    assert!(cut("chill_wave").is_some_and(|(cm, _)| *cm < 10.0));
}

/// The copies that are over 10 cm somewhere, of those the game shows: lower it when one is mended.
const FAR_COPIES: usize = 15;

/// Finding 7: Ctrl+S while a name is written takes the name and saves; so does a press at Save.
#[test]
fn a_name_that_is_being_written_is_taken_and_saved() {
    for by_hand in [false, true] {
        let path = copy(&format!("naming-{by_hand}"));
        let mut desk = desk_on(&path);
        desk.take_hold("staff");
        desk.set_what(What::Guard);
        desk.make("first").expect("made");
        let mut h = Hands::on(desk);
        h.click("pose.new");
        for c in "Čudna žuta oluja".chars() {
            h.down(KeyCode::F35, &c.to_string());
            h.frame();
        }
        match by_hand {
            true => h.click("pose.save"),
            false => h.ctrl(KeyCode::KeyS),
        }
        h.frame();
        h.frame();
        assert!(!h.desk.table.changed(), "{}", h.desk.said.0);
        assert!(h.desk.said.0.starts_with("Saved"), "{}", h.desk.said.0);
        let name = "Čudna žuta oluja";
        let row = &h.desk.table.saved.blows["cudna_zuta_oluja"];
        assert_eq!(row.name.as_deref(), Some(name));
        assert_eq!(h.desk.name_of("cudna_zuta_oluja"), name);
        // gm-content reads it, and the bench opens it by its name.
        let dir = path.parent().expect("a directory");
        let read = Grips::load(dir).expect("the grips");
        assert_eq!(read.blows["cudna_zuta_oluja"].name.as_deref(), Some(name));
        assert_eq!(desk_on(&path).name_of("cudna_zuta_oluja"), name);
    }
}

/// Finding 9: any letters make a name; its own name is no change; one that is taken gets one
/// number; and a rename of what is saved moves no key, so that no tie hangs on it.
#[test]
fn a_name_holds_any_letters() {
    let (path, mut desk) = at_the_staff_s_guard("letters");
    for (name, key) in [
        ("Šećer i đon", "secer_i_don"),
        ("Удар", "movement"),
        ("Ледяной 2", "movement_2"),
        ("a \"b\" \\ c", "a_b_c"),
        ("Swing", "swing"),
        ("Swing", "swing_2"),
    ] {
        desk.set_what(What::Guard);
        desk.make(name).expect(name);
        assert_eq!(desk.movement().as_deref(), Some(key));
    }
    assert_eq!(desk.name_of("swing_2"), "Swing 2");
    assert_eq!(desk.name_of("movement"), "Удар");
    assert!(desk.make("   ").is_err());
    desk.give(ability("chill_wave", Kind::Cast), Some("swing_2"));
    desk.save();
    whole(&path, &desk);
    // To itself.
    let rows = desk.table.rows.clone();
    desk.rename("Swing 2").expect("its own");
    assert_eq!(desk.table.rows, rows);
    assert!(!desk.table.changed());
    // To one that is taken: a number, and no second one.
    desk.rename("Удар").expect("renamed");
    assert_eq!(desk.name_of("swing_2"), "Удар 2");
    assert!(
        desk.said.0.contains("another movement's name"),
        "{}",
        desk.said.0
    );
    desk.rename("Swing").expect("renamed");
    assert_eq!(desk.name_of("swing_2"), "Swing 2");
    desk.rename("Čekić").expect("renamed");
    assert_eq!(desk.movement().as_deref(), Some("swing_2"));
    desk.save();
    whole(&path, &desk);
    // And back to what its key says: the row has no name of its own any more.
    desk.rename("Swing 2").expect("renamed");
    desk.save();
    whole(&path, &desk);
    assert_eq!(desk.table.rows, rows);
    assert!(both(&path)[0].starts_with(&repo()));
}

/// Finding 6: a table that lies beside, saved later, is named at the start.
#[test]
fn a_table_put_beside_is_named_at_the_start() {
    let path = copy("beside");
    let mine = path.with_file_name("grips.mine-1.toml");
    std::fs::copy(&path, &mine).expect("copied");
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(60);
    let file = std::fs::File::options().write(true).open(&path);
    file.and_then(|f| f.set_modified(old)).expect("older");
    let said = desk_on(&path).said.0;
    assert!(said.contains("grips.mine-1.toml"), "{said}");
}

/// The whole of a movement's time line that the game shows is within it.
#[test]
fn what_is_seen_is_on_the_time_line() {
    let mut desk = desk();
    for hold in desk.holds() {
        desk.take_hold(&hold);
        for i in 0..desk.moves.len() {
            desk.set_what(What::Blow(i));
            for (from, to) in desk.seen() {
                assert!(from >= -1e-3 && from <= to && to <= 1.001, "{from} {to}");
            }
            assert!(desk.stops() * PHASES <= PHASES + 1e-3);
        }
    }
    assert!(assets().is_dir());
}

/// The lead's: a fixed view holds the three bodies with their weapons at every moment of what
/// they do, in the part of the window that has no panel and no button.
#[test]
fn a_fixed_view_holds_the_bodies_and_their_weapons() {
    let mut desk = desk();
    let size = (1920.0, 1080.0);
    let free = panel::free_of(size, 2.0);
    let picture = panel::picture_of(free, 2.0);
    let mut h = Hands::on(self::desk());
    for id in ["pose.view.front", "pose.view.hand", "pose.body.1.minus"] {
        let r = h.state.find_id(id).expect(id).rect;
        let beside = r.x + r.w <= picture.x || r.y >= picture.y + picture.h;
        assert!(beside, "{id} {r:?} {picture:?}");
    }
    h.frame();
    let mut camera = Camera::new();
    for hold in desk.holds() {
        desk.take_hold(&hold);
        for weapon in desk.weapons() {
            desk.take_weapon(&weapon);
            for what in [What::Carry, What::Blow(0)] {
                desk.set_what(what);
                for view in [View::Front, View::Side, View::Quarter, View::Top] {
                    camera.take(view);
                    camera.frames(&desk, picture);
                    let sees = camera.sees(size, picture);
                    for i in 0..=8 {
                        let t = desk.long().1 * i as f32 / 8.0;
                        let drawn = desk.shown().map(|b| desk.scene(false).pose(b, t, 0.0));
                        let grip = desk.set.grip_of(&desk.arms.right).expect("a grip");
                        for (world, d) in camera.stands(&drawn).iter().zip(&drawn) {
                            let ends = [grip.outline.lo, grip.outline.hi];
                            let ends = ends.map(|x| d.right.transform_point3(glam::Vec3::X * x));
                            for p in ends.into_iter().chain([glam::Vec3::ZERO]) {
                                let at = sees.project_point3(world.transform_point3(p));
                                let x = (at.x + 1.0) * 0.5 * size.0;
                                let y = (1.0 - at.y) * 0.5 * size.1;
                                let inside = picture.contains((x, y));
                                assert!(inside, "{weapon} {what:?} {view:?} {t}: {x} {y}");
                            }
                        }
                    }
                }
            }
        }
    }
}
