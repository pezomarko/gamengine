//! A skill's numbers (`skills.rs`): they reach what is played and what is counted, they go in the
//! server's steps, the film gives them, the fight is what the zone's own mover does, and the
//! third table keeps them.

use std::path::Path;

use glam::Vec3;
use gm_core::build::{Sheet, Worn};
use gm_core::collide::BoxWorld;
use gm_core::sim::{Company, Input, Mover, buttons, step_mover};
use gm_core::tick::TickRate;

use super::chooser::{Asks, Chooser};
use super::desk::{Desk, Param, What};
use super::own::Row;
use super::panel;
use super::plays::Kind;
use super::skills::{Fight, TICK, read, written};
use super::table::{Table, skills_of};
use super::take::Take;
use super::takes_tests::{TAKE, put};
use super::tests::{Hands, ability, content, copy, desk, desk_on, world};
use super::{moves, pair, take};
use crate::ui::tests::Recorder;
use crate::ui::{UiInput, UiState};

fn at_the(desk: &mut Desk, weapon: &str) {
    desk.show(&Row::Plays(ability(weapon, Kind::Blow)));
    assert_eq!(desk.weapon, weapon);
    desk.show_speed(true);
}

/// The first take's own frames: 116, 52 and 151 at 120 a second.
fn first_take(desk: &Desk, path: &Path) -> Take {
    let dir = put(path, "one", TAKE);
    let take = take::read(&dir, &desk.table.rows.blows).expect("the take");
    Take {
        moments: [0, 116, 168, 319],
        frames: 320,
        show: Some("greataxe".into()),
        ..take
    }
}

fn numbers(desk: &Desk) -> [u32; 5] {
    desk.skill().and_then(|a| a.numbers()).expect("a skill")
}

#[test]
fn the_times_reach_what_is_played() {
    let mut desk = desk();
    at_the(&mut desk, "greataxe");
    assert_eq!(numbers(&desk), [20, 6, 32, 71, 9]);
    let act = |d: &Desk| d.strikes().expect("a blow").act;
    assert_eq!(act(&desk).windup, 20.0 / 64.0);
    // Where it lands is looked at, and stays looked at: a second later.
    let there = desk.drawn(false).map(|b| b.right.w_axis);
    assert!((desk.moment() - 1.0).abs() < 1e-3);
    desk.set(Param::Windup, 1.0);
    assert_eq!(desk.get(Param::Windup), Some(1.0));
    assert_eq!(act(&desk).windup, 1.0);
    assert!((desk.moment() - 1.0).abs() < 1e-3 && (desk.t - 1.0).abs() < 1e-3);
    for (a, b) in desk.drawn(false).iter().zip(there) {
        assert!((a.right.w_axis - b).length() < 1.5, "the same pose");
    }
    desk.set(Param::Cut, 0.25);
    desk.set(Param::After, 0.75);
    assert_eq!(desk.long().1, 2.0);
    // It is played that long, and the cut takes that long.
    desk.seek(0.0);
    desk.looped = false;
    desk.play();
    let (mut whole, mut cut) = (0i32, 0i32);
    while desk.playing && desk.t < 2.0 {
        desk.tick(1.0 / 256.0);
        whole += 1;
        cut += i32::from((1.0..2.0).contains(&desk.moment()));
    }
    assert!(
        (whole - 512).abs() <= 2 && (cut - 64).abs() <= 2,
        "{whole} {cut}"
    );
    // No other skill of the same movement has it.
    at_the(&mut desk, "warhammer");
    assert_eq!(numbers(&desk), [21, 6, 34, 77, 10]);
    assert_eq!(desk.table.rows.skills.len(), 1);
    // Undo turns the bench to it, one number at a time.
    desk.undo(false);
    assert_eq!((desk.weapon.as_str(), numbers(&desk)[2]), ("greataxe", 32));
    assert!(desk.said.0.contains("the speed and damage of Greataxe"));
    desk.undo(false);
    desk.undo(false);
    assert!(!desk.table.changed());
    assert_eq!(numbers(&desk), [20, 6, 32, 71, 9]);
}

#[test]
fn a_number_goes_in_the_server_s_steps() {
    let mut desk = desk();
    at_the(&mut desk, "greataxe");
    assert_eq!(TICK, TickRate::COMBAT.dt());
    for asked in [0.97f32, 0.5, 0.111, 1.499] {
        desk.set(Param::Windup, asked);
        let got = desk.get(Param::Windup).expect("a number");
        assert_eq!((got / TICK).fract(), 0.0);
        assert!((got - asked).abs() <= TICK * 0.5 + 1e-6, "{asked} {got}");
    }
    let before = desk.get(Param::Windup).expect("a number");
    desk.nudge(Param::Windup, 1.0);
    assert_eq!(desk.get(Param::Windup), Some(before + TICK));
    // A hair beside where it stands is no change, and no step of the undo.
    let rows = desk.table.rows.clone();
    desk.let_go();
    desk.set(Param::Windup, before + TICK + 0.003);
    assert!(desk.table.rows == rows);
    // None is ever nothing; put back to the game's it is the game's.
    desk.set(Param::Cut, 0.0);
    assert_eq!(numbers(&desk)[1], 1);
    desk.as_in_the_game();
    assert!(!desk.table.changed() && !desk.is_set());
    // What is written comes to the same steps through the server's own rounding.
    for ticks in 1..=640u32 {
        let rows = [(
            "a".to_string(),
            [Some(ticks.min(128)), None, None, Some(ticks), None],
        )];
        let rows = rows.into();
        assert_eq!(read(&written(&rows)), Ok((rows, Vec::new())));
    }
}

#[test]
fn as_filmed_and_a_share_of_it() {
    let path = copy("skill-film");
    let mut desk = desk_on(&path);
    at_the(&mut desk, "greataxe");
    assert!(desk.filmed_times().is_none() && desk.get(Param::Share).is_none());
    let take = first_take(&desk, &path);
    desk.open_take(take).expect("opened");
    assert!(desk.sets_speed() && desk.params().contains(&Param::Share));
    let film = desk.filmed_times().expect("a film");
    for (a, b) in film.into_iter().zip([0.967, 0.433, 1.258]) {
        assert!((a - b).abs() < 1e-3);
    }
    assert_eq!(desk.get(Param::Share), Some(0.0));
    desk.as_filmed();
    // (116, 52 and 151 frames of 120 a second in steps of 64: 61.9, 27.7, 80.5.)
    assert_eq!(numbers(&desk), [62, 28, 81, 71, 9]);
    assert_eq!(desk.get(Param::Share), Some(100.0));
    assert!(desk.beside_number(Param::Cut).ends_with("filmed 0.43 s"));
    // The film and the bodies go at one speed, through the wind-up and the cut.
    let take = desk.filmed().expect("open").take.clone();
    for i in 0..=90 {
        let t = i as f32 / 64.0;
        desk.stand_at(t);
        let film = take.frame_of(desk.moment()) as f32 / take.fps;
        assert!((film - t).abs() < 0.012, "{t}: {film}");
    }
    // Half of the way, and none of it.
    desk.set(Param::Share, 50.0);
    assert_eq!(numbers(&desk)[..3], [41, 17, 57]);
    assert_eq!(desk.get(Param::Share), Some(50.0));
    desk.nudge(Param::Share, 1.0);
    assert_eq!(desk.get(Param::Share), Some(55.0));
    desk.set(Param::Share, 0.0);
    assert!(!desk.is_set());
}

/// By hand: the greataxe is 20 + 6 + 32 steps and cools down for 71, so 71 of 64 a second:
/// 54.1 blows a minute, 9 / 1.109 s = 8.11. The warhammer 77: 49.9 and 8.31; the maul 128: 30 and
/// 3; the great sword 71: 54.1 and 9.01. As filmed the greataxe is 171 steps and one: 22.3 and 3.35.
#[test]
fn the_fight_is_worked_out_as_by_hand() {
    let path = copy("skill-fight");
    let mut desk = desk_on(&path);
    for (key, steps, blows, second) in [
        ("greataxe", 71, 54.08, 8.113),
        ("warhammer", 77, 49.87, 8.312),
        ("maul", 128, 30.0, 3.0),
        ("greatsword", 71, 54.08, 9.014),
        // (Cuts through after 14 and 12 steps, then 51 and one: 78 for 6 + 6 + 8.)
        ("sword_2", 78, 147.7, 16.41),
    ] {
        let fight = Fight::of(&desk.abilities, key).expect(key);
        assert_eq!(fight.steps, steps, "{key}");
        assert!((fight.blows_a_minute() - blows).abs() < 0.05, "{key}");
        assert!((fight.damage_a_second() - second).abs() < 0.005, "{key}");
    }
    at_the(&mut desk, "greataxe");
    assert_eq!(
        desk.says_the_fight(),
        "Greataxe: 54 blows a minute, 8.1 damage a second, as in the game"
    );
    assert_eq!(desk.says_it_waits(), None);
    let take = first_take(&desk, &path);
    desk.open_take(take).expect("opened");
    desk.as_filmed();
    assert_eq!(
        desk.says_the_fight(),
        "Greataxe: 54 blows a minute, 8.1 damage a second -> 22 blows a minute, 3.3 damage a second"
    );
    let waits = desk.says_it_waits().expect("it waits");
    assert!(
        waits.contains("(1.11 s) is shorter than the blow (2.67 s)"),
        "{waits}"
    );
    // The damage that keeps it: 8.113 a second for 172 steps are 21.8.
    let drawn = desk.drawn(false).map(|b| b.right);
    desk.keep_the_second();
    assert_eq!(numbers(&desk), [62, 28, 81, 71, 22]);
    assert!(desk.said.0.contains("21.8"), "{}", desk.said.0);
    let his = Fight::of(&desk.abilities, "greataxe").expect("a fight");
    assert!((his.damage_a_second() - 8.186).abs() < 0.005);
    // Damage and cooldown move nothing on the bodies; a long cooldown is waited for.
    desk.set(Param::Cooldown, 3.0);
    assert_eq!(desk.drawn(false).map(|b| b.right), drawn);
    let his = Fight::of(&desk.abilities, "greataxe").expect("a fight");
    assert_eq!((his.steps, desk.says_it_waits()), (192, None));
    // Of a chain it is the whole that is kept.
    at_the(&mut desk, "warhammer");
    desk.look_at(ability("sword_3", Kind::Blow));
    let game = Fight::of(&desk.game_abilities, "sword").expect("a fight");
    desk.set(Param::Windup, 1.0);
    desk.keep_the_second();
    let his = Fight::of(&desk.abilities, "sword").expect("a fight");
    assert!((his.damage_a_second() - game.damage_a_second()).abs() < 0.2);
}

/// The rule itself: every blow that a hand strikes with, struck by the zone's own mover, a press
/// in every step, is struck again after as many steps as the bench says.
#[test]
fn the_time_between_two_blows_is_the_server_s() {
    let world = world();
    let pack = &world.pack;
    let all = moves::read(&content()).expect("the abilities");
    let floor = BoxWorld::floor();
    let mut seen = 0;
    for skill in all.iter().filter(|a| a.primary && a.melee && !a.retired) {
        let place = pack.abilities.iter().position(|d| d.key == skill.key);
        // (Once with a cooldown so short that the blow's own length says it.)
        for quick in [false, true] {
            let worn = Worn {
                primary: Some(place.expect("known") as u16),
                ..Worn::NONE
            };
            let mut sheet = Sheet::wearing(pack.builds[0].build.clone(), worn, pack, 1);
            let mut all = all.clone();
            if quick {
                let scripts = all.iter_mut().filter_map(|a| a.script.as_mut());
                for script in scripts.chain(&mut sheet.kit.abilities) {
                    script.cooldown.ticks = 1;
                }
            }
            let fight = Fight::of(&all, &skill.key).expect("a fight");
            let mut m = Mover::spawn(Vec3::new(0.0, 0.0, 40.0), 0.0, &sheet);
            let press = Input {
                buttons: buttons::PRIMARY,
                ..Input::default()
            };
            let (mut began, mut last) = (Vec::new(), None);
            for now in 1..=1200 {
                m.buttons_prev = 0;
                m.stamina = 100.0;
                let mut actions = Vec::new();
                let dt = TickRate::COMBAT.dt();
                step_mover(
                    &floor,
                    &sheet,
                    &mut m,
                    &press,
                    now,
                    dt,
                    Company::NONE,
                    &mut actions,
                );
                let script = m.script.map(|s| (s.ability, s.started));
                if let Some(s) = script.filter(|s| Some(*s) != last) {
                    if Some(s.0) == sheet.kit.primary {
                        began.push(s.1);
                    }
                    last = script;
                }
            }
            assert!(began.len() > 5, "{}", skill.key);
            for two in began.windows(2) {
                assert_eq!(two[1] - two[0], fight.steps, "{} {quick}", skill.key);
            }
            seen += 1;
        }
    }
    assert!(seen > 30, "{seen}");
}

#[test]
fn every_weapon_s_strike_is_listed() {
    let mut desk = desk();
    at_the(&mut desk, "greataxe");
    desk.set(Param::Damage, 20.0);
    let rows = desk.strikes_listed("");
    let row = |name: &str| {
        let mut all = rows.iter();
        all.find(|l| l.cells[0] == name)
            .unwrap_or_else(|| panic!("{name}"))
            .cells
            .clone()
    };
    assert_eq!(
        row("Greataxe"),
        ["Greataxe", "Greataxe", "54", "9", "8.1", "54", "20", "18.0"]
    );
    assert_eq!(
        row("Warhammer"),
        ["Warhammer", "Warhammer", "50", "10", "8.3", "", "", ""]
    );
    let sword = row("Sword, 3 blows in a row");
    assert_eq!(sword[1..5], ["Sword", "148", "6.7", "16.4"]);
    // Every weapon that has a strike of its own, and the most damage a second first.
    for weapon in [
        "bow", "crossbow", "dagger", "scythe", "maul", "wand", "spear",
    ] {
        assert!(
            desk.every_strike().iter().any(|s| s.weapon == weapon),
            "{weapon}"
        );
    }
    let second = desk
        .every_strike()
        .into_iter()
        .map(|s| s.his.unwrap_or(s.game));
    let second: Vec<f32> = second.map(|f| f.damage_a_second()).collect();
    assert!(second.windows(2).all(|w| w[0] >= w[1]));
}

fn files(path: &Path) -> [Option<String>; 3] {
    let at = [
        path.to_path_buf(),
        path.with_file_name("anims.toml"),
        skills_of(path),
    ];
    at.map(|p| std::fs::read_to_string(p).ok())
}

#[test]
fn the_third_table_is_written_and_read_back() {
    let path = copy("skill-table");
    let was = files(&path);
    assert_eq!(was[2], None);
    let mut desk = desk_on(&path);
    at_the(&mut desk, "greataxe");
    desk.set(Param::Windup, 62.0 * TICK);
    desk.set(Param::Damage, 22.0);
    assert!(desk.changes().contains("speed and damage of Greataxe"));
    desk.save();
    assert!(desk.said.0.contains("my-skills.toml"), "{}", desk.said.0);
    // Only what was changed, and neither of the others.
    let now = files(&path);
    assert_eq!(now[..2], was[..2]);
    let text = now[2].clone().expect("the third table");
    let row = "\n[greataxe]\nwindup_ms = 968\ndamage = 22\n";
    assert!(text.ends_with(row) && text.starts_with('#'), "{text}");
    let again = desk_on(&path);
    assert_eq!(again.table.rows, desk.table.rows);
    assert!(
        !again.table.changed() && again.said.0.is_empty(),
        "{}",
        again.said.0
    );
    let act = again
        .abilities
        .iter()
        .find(|a| a.key == "greataxe")
        .expect("known")
        .act;
    assert_eq!(act.windup, 62.0 * TICK);
    // With a movement of his: one save of all three; one that fails leaves all three.
    desk.make("one").expect("made");
    desk.give(ability("greataxe", Kind::Blow), Some("one"));
    desk.set(Param::Cut, 0.5);
    for stuck in ["grips", "anims", "my-skills"] {
        let part = path.with_file_name(format!("{stuck}.toml.part"));
        std::fs::create_dir_all(&part).expect("a directory");
        desk.save();
        assert!(desk.said.0.contains("as they were"), "{}", desk.said.0);
        assert_eq!(files(&path), now, "{stuck}");
        std::fs::remove_dir(&part).expect("gone");
    }
    desk.save();
    let all = files(&path);
    assert!(!desk.table.changed() && all.iter().zip(&now).all(|(a, b)| a != b));
    // Cut off after any of them, the next start finishes it.
    for n in 0..3 {
        for (i, old) in now.iter().enumerate() {
            let text = if i < n { &all[i] } else { old };
            let at = [&path, &path.with_file_name("anims.toml"), &skills_of(&path)][i].clone();
            std::fs::write(at, text.as_ref().expect("there")).expect("written");
        }
        pair::tests_begin(&path, now.clone(), all.clone());
        let table = Table::open(&path, None, &content()).expect("it opens");
        assert!(table.mended[0].contains("finished now"));
        assert_eq!((files(&path), &table.rows), (all.clone(), &desk.table.rows));
    }
    // Somebody else's numbers there are not written over: mine go beside.
    let theirs = "[maul]\ndamage = 7\n";
    std::fs::write(skills_of(&path), theirs).expect("written");
    desk.set(Param::Damage, 23.0);
    desk.save();
    assert!(desk.said.0.starts_with("Saved beside"), "{}", desk.said.0);
    assert_eq!(files(&path)[2].as_deref(), Some(theirs));
    let mine = path.with_file_name("grips.mine-1.toml");
    assert!(files(&path)[2].is_some() && skills_of(&mine).ends_with("skills.mine-1.toml"));
    let table = Table::open(
        &mine,
        Some(&path.with_file_name("anims.mine-1.toml")),
        &content(),
    );
    assert_eq!(table.expect("it opens").rows, desk.table.rows);
}

#[test]
fn a_third_table_that_does_not_fit_says_so() {
    let path = copy("skill-odd");
    let put = |text: &str| std::fs::write(skills_of(&path), text).expect("written");
    put("[greataxe]\nwindup_ms = 90000\n[gone_blow]\ndamage = 5\n");
    let desk = desk_on(&path);
    assert!(desk.said.0.contains("windup_ms = 90000"), "{}", desk.said.0);
    assert!(
        desk.said.0.contains("no blow here for gone_blow"),
        "{}",
        desk.said.0
    );
    assert!(!desk.table.changed());
    put("[greataxe]\nspeed = 2\n");
    let why = Table::open(&path, None, &content())
        .err()
        .expect("no table");
    assert!(
        why.contains("my-skills.toml") && why.contains("speed"),
        "{why}"
    );
}

/// Slower, a blow has more frames in a body: the bench counts at the times that are set, and
/// says that they are his.
#[test]
fn the_count_goes_by_the_times() {
    let path = copy("skill-count");
    let mut desk = desk_on(&path);
    let take = first_take(&desk, &path);
    desk.open_take(take).expect("opened");
    desk.show_speed(true);
    let frames = |desk: &mut Desk| {
        desk.heard();
        desk.says_the_build().0
    };
    let fast = frames(&mut desk);
    desk.as_filmed();
    let slow = frames(&mut desk);
    assert!(fast != slow && slow.contains("at your times") && !fast.contains("at your times"));
}

#[test]
fn the_speed_is_set_by_hand() {
    let path = copy("skill-hands");
    let mut desk = desk_on(&path);
    let take = first_take(&desk, &path);
    desk.open_take(take).expect("opened");
    let mut h = Hands::on(desk);
    h.click("pose.side.speed");
    assert!(h.state.shows("0.91 s in all"));
    assert!(h.state.shows("Greataxe's own strike"));
    assert!(h.state.shows("The Warhammer, Scythe and Maul have theirs."));
    h.click("pose.skill.filmed");
    assert_eq!(numbers(&h.desk)[..3], [62, 28, 81]);
    assert!(h.state.shows("2.67 s in all") && h.state.shows("filmed 0.97 s"));
    h.click("pose.more.windup");
    assert_eq!(numbers(&h.desk)[0], 63);
    h.click("pose.skill.keep");
    assert_eq!(numbers(&h.desk)[4], 22);
    h.click("pose.skill.all");
    assert!(h.state.shows("In the game") && h.state.shows("Warhammer"));
    h.click("pose.list.close");
    h.click("pose.skill.game");
    assert!(!h.desk.is_set());
    h.click("pose.side.moments");
    assert!(!h.desk.sets_speed() && h.state.find_id("pose.add").is_some());
}

/// At the window's sizes nothing of it is cut, of a skill with a film, without, of a recorded
/// movement and of a plain blow.
#[test]
fn the_speed_has_room() {
    let path = copy("skill-room");
    let mut desk = desk_on(&path);
    let take = first_take(&desk, &path);
    for case in 0..5 {
        match case {
            0 => at_the(&mut desk, "warhammer"),
            1 => {
                desk.look_at(desk.plain(Kind::Blow));
                assert!(desk.sets_speed() && desk.params().is_empty());
            }
            2 => {
                at_the(&mut desk, "sword");
                desk.set(Param::Windup, 1.2);
            }
            3 => {
                desk.open_take(take.clone()).expect("opened");
                desk.as_filmed();
            }
            _ => {}
        }
        for size in [(1280.0, 720.0), (1920.0, 1080.0), (2560.0, 1384.0)] {
            let mut canvas = Recorder::with_bundle(size.0, size.1);
            let mut state = UiState::default();
            let mut camera = super::view::Camera::new();
            let mut bench = panel::Panel::default();
            if case == 4 {
                bench.list = Some(Chooser::new(Asks::Strikes, &desk));
            }
            let input = UiInput::default();
            let mut ui = panel::begin(&mut canvas, &mut state, &input);
            bench.frame(&mut ui, &input, &mut desk, &mut camera, false);
            ui.end();
            assert_eq!(state.duplicate_ids, Vec::<String>::new());
            assert_eq!(state.clipped, Vec::<String>::new(), "{case} {size:?}");
        }
    }
    // A guard and a cast have no speed here.
    desk.set_what(What::Guard);
    assert!(!desk.sets_speed());
}
