//! Everything a weapon does, by name: that the list has all of it, whose each is, and that what the
//! bench had no page for is made a weapon's own, saved, read again and played round without a jump.

use std::collections::BTreeSet;

use gm_content::plays::ANY;
use gm_core::sim::anim;
use gm_model::Pose;
use gm_model::keyed::{Ease, seam};
use gm_model::rig::bone;
use winit::keyboard::KeyCode;

use super::actions::{Action, Group, Pick, can_use};
use super::bodies::{Body, Does};
use super::desk::{Desk, Param, What};
use super::joints::Joint;
use super::panel;
use super::posed::{Folder, Posed, folder_of, key_of};
use super::tests::{Hands, copy, desk_on, world};
use crate::ui::tests::Recorder;
use crate::ui::{SeenKind, UiInput, UiState};

fn at(name: &str) -> (std::path::PathBuf, Desk) {
    let path = copy(&format!("names-{name}"));
    let desk = desk_on(&path);
    (path, desk)
}

/// A line of the list opened, as a press on it does.
fn open(desk: &mut Desk, name: &str) -> Action {
    let found = {
        let all = desk.every_action();
        let mut lines = all
            .iter()
            .flat_map(|w| w.actions.iter().map(move |a| (w, a)));
        let found = lines.find(|(_, a)| a.name == name);
        found.map(|(w, a)| (w.key.clone(), a.clone()))
    };
    let (weapon, action) = found.unwrap_or_else(|| panic!("{name} is in the list"));
    desk.open_action(&weapon, &action.pick);
    assert_eq!(desk.name_here(), name);
    action
}

fn chest(pose: &Pose, body: &Body) -> f32 {
    body.trunk(pose).1
}

/// What the tables' rows and the build's own acts have for a weapon is in its list, by name; and
/// nothing is there twice.
#[test]
fn every_weapon_lists_all_that_the_game_plays_with_it() {
    let (_, desk) = at("all");
    let all = desk.every_action();
    let world = world();
    assert_eq!(all.len(), world.weapons.len());
    let mut names = BTreeSet::new();
    for w in all.iter() {
        for a in &w.actions {
            assert!(names.insert(a.name.clone()), "{} is there twice", a.name);
            assert!(!a.whose.is_empty(), "{}", a.name);
        }
        let has = |name: String| w.actions.iter().any(|a| a.name == name);
        let hold = desk.hold_with(&w.key).expect("a hold");
        // Every row that can be this weapon's: a state's by its word, a stride's by its clip's.
        for row in &desk.table.rows.plays {
            if row.model.is_some() || (row.hold != ANY && row.hold != hold) {
                continue;
            }
            let word = match (&row.ability, row.state.as_str()) {
                (Some(key), _) => {
                    let a = desk.abilities.iter().find(|a| a.key == *key).expect(key);
                    if !can_use(&desk.abilities, a, &w.key) {
                        continue;
                    }
                    key.clone()
                }
                (_, "run") => row.clip.clone(),
                (_, "idle") => "stand".into(),
                // (What the left arm wears strikes no plain blow.)
                (_, "blow") if world.weapons.iter().any(|b| b.off.as_ref() == Some(&w.key)) => {
                    continue;
                }
                (_, state) => state.to_string(),
            };
            assert!(has(key_of(&w.key, &word)), "{} of {}", word, w.key);
        }
        // And everything the build acts with it when it counts.
        let acted = world
            .weapons
            .iter()
            .find(|b| b.key == w.key)
            .expect("known");
        for (key, _) in &acted.acts {
            assert!(has(key_of(&w.key, key)), "{key} of {}", w.key);
        }
        // (Every gun is loaded, the pistol of the left arm too: what `fires` is the right
        // hand's.)
        let gun = acted.acts.iter().any(|(_, a)| a.firearm.is_some());
        assert_eq!(has(key_of(&w.key, "reload")), gun, "{}", w.key);
        assert!(gun || !acted.fires, "{}", w.key);
        for word in [
            "grip", "stand", "walk", "jog", "sprint", "guard", "parry", "air",
        ] {
            assert!(has(key_of(&w.key, word)), "{word} of {}", w.key);
        }
    }
    for name in [
        "staff_jog",
        "greataxe_greataxe",
        "greataxe_kick",
        "staff_sweep",
    ] {
        assert!(names.contains(name), "{name}");
    }
    // (What empty hands and creatures strike with is no staff's.)
    for name in [
        "staff_fists",
        "staff_fists_2",
        "staff_quake",
        "staff_musket",
    ] {
        assert!(!names.contains(name), "{name}");
    }
}

#[test]
fn each_says_whose_it_is() {
    let (_, mut desk) = at("whose");
    let whose = |desk: &Desk, name: &str| {
        let all = desk.every_action();
        let mut lines = all.iter().flat_map(|w| &w.actions);
        let a = lines.find(|a| a.name == name).expect(name);
        (a.whose.clone(), a.shared)
    };
    for (name, says, shared) in [
        ("staff_stand", "every staff's", false),
        ("staff_guard", "every staff's", false),
        ("staff_jog", "everybody's", false),
        ("staff_dead", "everybody's", false),
        ("greataxe_stand", "4 weapons'", false),
        ("greataxe_kick", "every weapon's", true),
        ("spear_stand", "the Spear's own", false),
    ] {
        assert_eq!(whose(&desk, name), (says.to_string(), shared), "{name}");
    }
    // A carry of its own changes the word.
    open(&mut desk, "greataxe_stand");
    desk.take_own();
    assert_eq!(whose(&desk, "greataxe_stand").0, "the Greataxe's own");
    // One of the whole body that the game has for all says so before and after it is made.
    open(&mut desk, "greataxe_kick");
    assert!(
        desk.words_of_making()
            .contains("cannot play this per weapon yet")
    );
    desk.make_pose();
    assert!(desk.words_of_posed().contains("cannot play one per weapon"));
    open(&mut desk, "greataxe_greataxe");
    assert!(!desk.words_of_making().contains("per weapon"));
}

/// Every line of a weapon's list opened, made its own as it is, saved and read again.
#[test]
fn whatever_it_does_is_made_its_own_and_is_there_again() {
    let (path, mut desk) = at("own");
    let mut made = BTreeSet::new();
    let lines = |desk: &Desk, weapon: &str| {
        let all = desk.every_action();
        let of = all.iter().find(|w| w.key == weapon).expect(weapon);
        of.actions.clone()
    };
    for (weapon, whole) in [
        ("staff", true),
        ("musket", false),
        ("wand", false),
        ("shield", false),
    ] {
        for a in lines(&desk, weapon) {
            let state = matches!(a.pick, Pick::Stand | Pick::Guard | Pick::Does(_));
            if a.pick == Pick::Grip || !(whole || state) {
                continue;
            }
            open(&mut desk, &a.name);
            let was = desk.drawn(false)[1].pose;
            desk.make_pose();
            assert!(desk.poses(), "{}: {}", a.name, desk.said.0);
            assert_eq!(desk.name_here(), a.name);
            if matches!(a.pick, Pick::Does(_)) {
                // Untouched, it is what the game plays, from its start.
                let now = desk.drawn(false)[1].pose;
                let far = (0..21).map(|b| now.rot[b].angle_between(was.rot[b]).to_degrees());
                let far = far.fold(0.0, f32::max);
                assert!(far < 1.0, "{}: {far}", a.name);
            }
            desk.posing.joint = Some(Joint::Chest);
            desk.nudge(Param::JointBend, 5.0);
            made.insert(a.name.clone());
        }
    }
    desk.save();
    assert!(!desk.said.1, "{}", desk.said.0);
    let (_, all, odd) = Folder::open(folder_of(&path));
    assert_eq!(odd, Vec::<String>::new());
    assert_eq!(all.keys().cloned().collect::<BTreeSet<_>>(), made);
    assert_eq!(all, desk.table.rows.poses);
    // And the bench that opens on them shows each in its own place.
    let mut again = desk_on(&path);
    for name in &made {
        open(&mut again, name);
        assert!(again.poses(), "{name}");
        assert_eq!(again.own_of(name).map(|own| own.1), Some(true));
    }
}

/// The files of the bench before this one: a pose that is held, and a movement in keys.
#[test]
fn files_from_before_read_as_they_did() {
    let held = "# The Staff's own guard, set in the pose bench on the whole body. The game does not \
                read it yet.\nformat = 1\nweapon = \"staff\"\naction = \"guard\"\nbase = \
                \"game:idle\"\nmade_on = \"sorceress\"\n\n[hold]\nboth = true\nleft = 14.1   # units \
                along the weapon\nright = -0.95   # units along the weapon\n\n[[key]]\nmove = \
                [-0.0019, -0.005, -0.0084]   # beside the clip's, hips' heights\n\n[key.turn]   # \
                away from the clip's: a turn vector, degrees\nhips = [0.0, 1.47, 0.0]\nneck = [0.96, \
                -30.85, -0.41]\n";
    let read = Posed::read(held).expect("it reads");
    assert!(read.goes_round() && read.keys.len() == 1);
    assert_eq!(read.written(), held);
    let keys = "format = 1\nweapon = \"staff\"\naction = \"staff\"\nbase = \"none\"\nmade_on = \
                \"sorceress\"\nlong = 0.5333   # seconds\nstrike = 0.15\nrest = 0.2167\n\n[hold]\nboth \
                = false\n\n[[key]]\nt = 0.0\nease = \"smooth\"\nmove = [0.0, 0.0, \
                0.0]\n\n[key.turn]\n\n[[key]]\nt = 0.25\nease = \"hold\"\nmove = [0.0, 0.0, \
                0.0]\n\n[key.turn]\nchest = [0.0, 12.0, 0.0]\n";
    let read = Posed::read(keys).expect("it reads");
    assert!(!read.goes_round() && read.keys[1].ease == Ease::Hold);
    assert_eq!(Posed::read(&read.written()), Ok(read));
}

/// What goes round of the new ones: a stride, a dash that is held, a body in the air; of each kind
/// of weapon, on every body, with one key and with three.
#[test]
fn the_new_rounds_close() {
    let (_, mut desk) = at("rounds");
    for weapon in ["staff", "greataxe", "wand", "musket", "shield"] {
        for word in ["walk", "jog", "sprint", "air", "dash", "command"] {
            let name = key_of(weapon, word);
            open(&mut desk, &name);
            desk.make_pose();
            let posed = desk.posed().cloned().expect("its own");
            assert!(posed.goes_round() && posed.keys.len() == 1, "{name}");
            let bare = seam(&desk.acts(false).expect("played").clip).1;
            assert!(bare < 0.6, "{name}: {bare}");
            desk.posing.joint = Some(Joint::Chest);
            desk.nudge(Param::JointBend, -20.0);
            let end = desk.long().0;
            for share in [0.3, 0.7] {
                desk.stand_at(end * share);
                desk.add_key();
                desk.nudge(Param::JointBend, 30.0 * share);
            }
            assert_eq!(desk.own_keys().len(), 3, "{name}: {}", desk.said.0);
            let acts = desk.acts(false).expect("played");
            assert!(acts.clip.looped && seam(&acts.clip).1 < 0.6, "{name}");
            assert_eq!(desk.told_of_seam(), None, "{name}");
            // Played over its end, no frame there is a larger step than the round has itself.
            let scene = desk.scene(false);
            for body in &desk.bodies {
                let pose = |t: f32| scene.pose(body, t.rem_euclid(end), 0.0).pose;
                let step = |t: f32| {
                    let (a, b) = (pose(t), pose(t + 1.0 / 60.0));
                    let far = (0..21).map(|b_| a.rot[b_].angle_between(b.rot[b_]).to_degrees());
                    far.fold(0.0, f32::max)
                };
                let inside = (0..((end - 0.05) * 60.0) as usize).map(|i| step(i as f32 / 60.0));
                let most = inside.fold(1.0, f32::max);
                let over = step(end - 1.0 / 120.0);
                assert!(over <= most * 1.2, "{name} {}: {over} of {most}", body.key);
            }
        }
    }
}

/// The director's: the staff's jog with a straight back, and only when asked the other strides too.
#[test]
fn a_back_is_straightened_in_a_jog_and_given_to_the_other_strides() {
    let (path, mut desk) = at("jog");
    open(&mut desk, "staff_jog");
    assert_eq!(
        desk.what,
        What::Does(Does {
            state: anim::RUN,
            speed: 172
        })
    );
    let round = desk.long().0;
    let mean = |desk: &Desk| {
        let scene = desk.scene(false);
        let (body, long) = (desk.shown()[1], desk.long().0);
        let all = (0..12).map(|i| chest(&scene.pose(body, long * i as f32 / 12.0, 0.0).pose, body));
        all.sum::<f32>() / 12.0
    };
    let was = mean(&desk);
    desk.make_pose();
    assert!((desk.long().0 - round).abs() < 0.01);
    assert!((mean(&desk) - was).abs() < 0.5);
    // Wherever the cursor stands: one key is so in all of it.
    desk.stand_at(round * 0.4);
    desk.posing.joint = Some(Joint::Chest);
    let bent = desk.get(Param::JointBend).expect("its number");
    desk.set(Param::JointBend, bent - 25.0);
    assert_eq!(desk.own_keys().len(), 1);
    let now = mean(&desk);
    assert!(was - now > 15.0, "{was} {now}");
    // The legs run as they ran: the feet are where the game has them.
    let legs = |desk: &Desk| {
        desk.scene(false)
            .pose(desk.shown()[1], round * 0.3, 0.0)
            .pose
    };
    let own = legs(&desk);
    assert_eq!(desk.table.rows.poses.len(), 1);
    // Asked for, it is the walk's and the sprint's too: two more files, one step of the undo.
    desk.give_to_the_strides();
    assert_eq!(desk.table.rows.poses.len(), 3);
    for name in ["staff_walk", "staff_sprint"] {
        let (posed, saved) = desk.own_of(name).expect(name);
        assert!(posed.goes_round() && !saved);
        open(&mut desk, name);
        let straight = mean(&desk);
        let posed = desk.table.rows.poses.remove(name).expect(name);
        desk.lay_poses();
        let games = mean(&desk);
        desk.table.rows.poses.insert(name.into(), posed);
        desk.lay_poses();
        assert!(games - straight > 15.0, "{name}: {games} {straight}");
    }
    desk.undo(false);
    assert_eq!(desk.table.rows.poses.len(), 1);
    desk.undo(true);
    desk.save();
    assert!(folder_of(&path).join("staff_sprint.toml").exists());
    open(&mut desk, "staff_jog");
    desk.drop_pose();
    let games = legs(&desk);
    for b in [bone::THIGH_L, bone::SHIN_R, bone::FOOT_L] {
        let far = games.rot[b].angle_between(own.rot[b]).to_degrees();
        assert!(far < 1.0, "{b}: {far}");
    }
}

/// A parry has an end, and a death: they are played from standing and are no round.
#[test]
fn what_ends_is_a_movement() {
    let (_, mut desk) = at("ends");
    open(&mut desk, "staff_parry");
    // (150 ms of the window and 400 of what a miss costs.)
    assert!((desk.long().0 - 0.55).abs() < 0.02, "{}", desk.long().0);
    assert_eq!(desk.stood(), Some(true));
    desk.make_pose();
    assert!(desk.moves_by_hand() && desk.own_keys().len() == 2);
    desk.play();
    for _ in 0..30 {
        desk.tick(1.0 / 60.0);
    }
    assert!(desk.playing && desk.t > 0.4, "{}", desk.t);
    open(&mut desk, "staff_dead");
    assert_eq!(desk.stood(), None);
    assert!(desk.params().is_empty() && desk.long().0 > 0.3);
    desk.make_pose();
    let body = desk.shown()[1];
    let lies = desk.scene(false).pose(body, desk.long().0, 0.0).pose;
    assert!(lies.offset.z < -10.0, "{}", lies.offset.z);
}

/// The column: a weapon, then what it does; a few letters find a line of any weapon; Enter opens it.
#[test]
fn a_line_is_found_by_its_letters() {
    let (_, desk) = at("typed");
    let mut h = Hands::on(desk);
    let write = |h: &mut Hands, text: &str| {
        h.ctrl(KeyCode::KeyF);
        h.frame();
        for c in text.chars() {
            // (Letters that are keys of the bench elsewhere are letters here.)
            h.down(KeyCode::KeyN, &c.to_string());
            h.frame();
        }
    };
    assert!(h.state.shows("Pick a weapon"));
    h.click("pose.weapon.staff");
    assert_eq!(h.desk.weapon, "staff");
    assert!(h.state.shows("What the Staff does"));
    write(&mut h, "jog");
    assert!(h.state.find_id("pose.do.staff_jog").is_some());
    assert!(h.state.find_id("pose.do.greataxe_jog").is_some());
    assert!(h.state.find_id("pose.do.staff_walk").is_none());
    h.down(KeyCode::Enter, "");
    h.frame();
    h.frame();
    assert_eq!(h.desk.name_here(), "staff_jog");
    assert!(!h.panel.finds() && h.state.typing_in().is_none());
    h.click("pose.own.make");
    assert!(h.desk.poses() && h.state.shows("not saved yet"));
    // Another weapon's, by two words; and by what the game calls a skill.
    write(&mut h, "greataxe stand");
    h.click("pose.do.greataxe_stand");
    assert_eq!(
        (h.desk.weapon.as_str(), h.desk.what),
        ("greataxe", What::Carry)
    );
    write(&mut h, "bull rush");
    assert!(h.state.find_id("pose.do.greataxe_charge").is_some());
    write(&mut h, "xyz");
    assert!(h.state.shows("Nothing is called that"));
    h.down(KeyCode::Escape, "");
    h.frame();
    h.frame();
    assert!(h.state.shows("What the Greataxe does"));
    // Its grip is a line of it, and the weapons are a press away.
    write(&mut h, "greataxe greataxe");
    assert!(h.state.find_id("pose.do.greataxe_greataxe").is_some());
    assert!(h.state.find_id("pose.do.greataxe_grip").is_none());
    h.down(KeyCode::Escape, "");
    h.frame();
    h.frame();
    h.click("pose.do.greataxe_grip");
    assert_eq!(h.desk.what, What::Fist);
    h.click("pose.weapons");
    assert!(h.state.shows("Pick a weapon") && h.state.shows("1 your own"));
}

/// At the director's size and on 1920 by 1080, on every kind of page: no control lies on another or
/// goes out of its part of the window, and no button is narrower than its words.
#[test]
fn every_page_fits_the_window() {
    let (_, mut desk) = at("fits");
    desk.posing.always = true;
    let pages = [
        "practice_sword_stand",
        "tower_shield_guard",
        "greataxe_stand",
        "greataxe_kick",
        "thorn_staff_jog",
        "staff_staff",
        "wand_stand",
        "staff_dead",
        "staff_grip",
    ];
    for size in [(1920.0, 1080.0), (2560.0, 1384.0)] {
        let s = f32::from(panel::scale_of(size));
        for name in pages {
            for own in [false, true] {
                open(&mut desk, name);
                if own {
                    desk.make_pose();
                }
                let mut canvas = Recorder::with_bundle(size.0, size.1);
                let (mut state, input) = (UiState::default(), UiInput::default());
                let mut camera = super::view::Camera::new();
                let mut bench = panel::Panel::default();
                bench.names.weapons = false;
                for _ in 0..2 {
                    let mut ui = panel::begin(&mut canvas, &mut state, &input);
                    bench.frame(&mut ui, &input, &mut desk, &mut camera, false);
                    ui.end();
                }
                assert_eq!(state.clipped, Vec::<String>::new(), "{name}");
                assert_eq!(state.duplicate_ids, Vec::<String>::new(), "{name}");
                let bar = size.1 - 128.0 * s;
                let button = |k: &SeenKind| matches!(k, SeenKind::Button);
                let all: Vec<_> = state.seen.iter().filter(|w| button(&w.kind)).collect();
                assert!(all.len() > 8, "{name}: {}", all.len());
                for (i, a) in all.iter().enumerate() {
                    let r = a.rect;
                    let over = r.y + r.h <= bar + 0.5 || r.y >= bar;
                    assert!(over && r.y + r.h <= size.1, "{name} {size:?}: {a:?}");
                    for b in &all[i + 1..] {
                        let met = r.meet(b.rect).is_some_and(|m| m.w > 1.0 && m.h > 1.0);
                        assert!(!met, "{name} {size:?}: {a:?} on {b:?}");
                    }
                    let mut other = UiState::default();
                    let ui = panel::begin(&mut canvas, &mut other, &input);
                    let wide = ui.measure(crate::ui::Style::Text, &a.text);
                    assert!(wide <= r.w + 1.0, "{name} {size:?}: {a:?} {wide}");
                }
                if own && desk.poses() {
                    desk.drop_pose();
                }
            }
        }
    }
    let groups = desk
        .every_action()
        .iter()
        .flat_map(|w| &w.actions)
        .filter(|a| a.group == Group::Loose)
        .count();
    assert_eq!(groups, 0);
}
