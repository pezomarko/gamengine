//! The faults that two reviewers found on 2026-12-29 (LOOK.md 6.9, "What two reviewers found"):
//! a test for each that a test can hold.

use winit::keyboard::KeyCode;

use super::desk::{Desk, FRAME, Param, What};
use super::plays::{Kind, Player, Who};
use super::tests::{Hands, ability, copy, desk, desk_on};
use super::verdict::{News, Word};
use super::view::{Camera, View};
use crate::ui::UiInput;

/// The greataxe's overhead, the cursor stepped on from a moment until it stands between two.
fn past(desk: &mut Desk) -> f32 {
    desk.pick(2);
    while !desk.between() {
        desk.step(1);
    }
    desk.moment()
}

/// Between two moments the numbers are those of the path at the cursor, and a change makes a
/// moment there: every other moment stays what it was. One undo takes it all back.
#[test]
fn a_change_between_two_moments_makes_one_and_leaves_the_others() {
    let mut desk = desk();
    let was = desk.keys().to_vec();
    let at = past(&mut desk);
    assert!(desk.between(), "{at} {was:?}");
    // (What the panel shows is on the way between the two, not the one's before.)
    let up = desk.get(Param::Up).expect("a number");
    let next = was.iter().position(|k| k.t > at).expect("one after it");
    let sides = [&was[next - 1], &was[next]].map(|k| k.at[2] * 100.0);
    assert!(sides.iter().all(|v| (up - v).abs() > 0.5), "{up} {sides:?}");
    let there = desk.drawn(false)[1].right.w_axis;
    desk.nudge(Param::Up, 1.0);
    assert!(!desk.said.1, "{}", desk.said.0);
    let (key, now) = (desk.on_key().expect("on it"), desk.keys().to_vec());
    assert_eq!((now.len(), key), (was.len() + 1, next));
    let mut others = now.clone();
    let made = others.remove(key);
    assert_eq!(others, was);
    assert!((made.t - at).abs() < 0.006, "{} {at}", made.t);
    assert!((made.at[2] * 100.0 - up).abs() <= 1.06 && made.at[2] * 100.0 > up);
    // (And the bodies stay where they were, but for that step.)
    let moved = desk.drawn(false)[1].right.w_axis - there;
    assert!(moved.length() < 1.5, "{moved}");
    assert!(desk.said.0.starts_with("A moment is made at"));
    // The pull goes on in the moment that it made.
    desk.nudge(Param::Up, 1.0);
    assert_eq!(desk.keys().len(), was.len() + 1);
    assert!(desk.said.0.starts_with("A moment is made at"));
    desk.undo(false);
    assert_eq!(desk.keys(), was);
    assert!(desk.between() && (desk.moment() - at).abs() < 0.02);
}

/// *Add here* is there wherever no moment stands, *Take out* only where one does; and at the
/// two ends, where it is carried, a change is refused and nothing is changed.
#[test]
fn add_and_take_out_go_by_the_cursor() {
    let mut desk = desk();
    let was = desk.keys().to_vec();
    past(&mut desk);
    desk.remove();
    assert!(desk.said.1 && desk.keys() == was, "{}", desk.said.0);
    desk.add();
    assert!(
        !desk.said.1 && desk.keys().len() == was.len() + 1,
        "{}",
        desk.said.0
    );
    desk.add();
    assert!(desk.said.0.contains("stands here already"));
    desk.remove();
    assert_eq!(desk.keys(), was);
    let first = was[0].t;
    assert!(first > 0.05);
    desk.stand_at(0.0);
    let up = desk.get(Param::Up);
    desk.set(Param::Up, 12.0);
    assert!(desk.said.0.contains("carry"), "{}", desk.said.0);
    assert_eq!((desk.keys(), desk.get(Param::Up)), (&was[..], up));
    // A frame of every movement: on a moment or with room for one, never neither.
    let long = desk.long().1;
    for i in 1..(long / FRAME) as i32 {
        desk.stand_at(i as f32 * FRAME);
        let (t, n) = (desk.moment(), desk.keys().len());
        if !desk.between() || !(0.03..2.97).contains(&t) {
            continue;
        }
        desk.add();
        assert_eq!(desk.keys().len(), n + 1, "{t}: {}", desk.said.0);
        desk.undo(false);
    }
}

/// One held pose is one moment wherever the cursor is in it.
#[test]
fn a_held_pose_is_changed_and_not_split() {
    let path = copy("held-pose");
    let mut desk = desk_on(&path);
    desk.set_what(What::Guard);
    desk.make("Port").expect("made");
    assert_eq!(desk.keys().len(), 1);
    desk.seek(1.5 / 3.0);
    assert_eq!(desk.on_key(), Some(0));
    desk.nudge(Param::Up, 1.0);
    assert_eq!(desk.keys().len(), 1);
}

/// A click into a number's field picks the number: what is typed stands in its place. A second
/// click puts the caret between its digits.
#[test]
fn a_number_typed_after_a_click_takes_the_old_one_s_place() {
    let mut h = Hands::on(desk());
    let was = h.desk.get(Param::Forward).expect("a number");
    assert!(was.abs() > 9.0, "two digits: {was}");
    let types = |h: &mut Hands, text: &str| {
        for c in text.chars() {
            let input = UiInput {
                text: c.to_string(),
                ..std::mem::take(&mut h.input)
            };
            h.input = input;
            h.frame();
        }
    };
    h.click("pose.field.forward");
    types(&mut h, "5");
    assert_eq!(h.desk.get(Param::Forward), Some(5.0));
    h.desk.undo(false);
    h.panel.leaves = true;
    h.frame();
    h.click("pose.field.up");
    types(&mut h, "-30");
    let now = h.desk.get(Param::Up).expect("a number");
    assert!((now + 30.0).abs() < 0.01, "{now}");
    h.click("pose.field.up");
    types(&mut h, "1");
    let now = h.desk.get(Param::Up);
    assert!(now != Some(1.0), "the caret, and not all of it: {now:?}");
}

/// Before *Make it* the bench says whose the movement will be. A plain blow's copy is this
/// weapon's alone; a skill's is every weapon's that has the skill, and it says why.
#[test]
fn whose_a_copy_will_be_is_said_before_it_is_made() {
    let plain = |hold: &str| Player {
        who: Who::Hold(hold.into()),
        kind: Kind::Blow,
    };
    let path = copy("whose-copy");
    let mut h = Hands::on(desk_on(&path));
    assert_eq!(h.desk.weapon, "greataxe");
    // The kick: one skill, whatever is held.
    h.desk.look_at(ability("kick", Kind::Blow));
    h.click("pose.new");
    assert!(
        h.state
            .shows("EVERY weapon will play it, not the Greataxe alone")
    );
    assert!(h.state.find_id("pose.new.whose.alone").is_none());
    h.down(KeyCode::Escape, "");
    h.frame();
    // Its own strike: nobody else's.
    h.desk.look_at(ability("greataxe", Kind::Blow));
    h.click("pose.new");
    assert!(h.state.shows("It will be the Greataxe's alone"));
    h.down(KeyCode::Escape, "");
    h.frame();
    // The hold's plain blow: this weapon's alone, unless he says otherwise.
    let maul = |desk: &mut Desk| {
        desk.look_at(plain("hafted"));
        let was = (desk.weapon.clone(), desk.player());
        desk.take_weapon("warhammer");
        let name = desk.movement();
        desk.take_weapon(&was.0);
        desk.look_at(was.1.expect("a player"));
        name
    };
    let before = maul(&mut h.desk);
    h.click("pose.new");
    assert!(h.state.shows("It will be the Greataxe's alone"));
    for c in "Mine".chars() {
        h.down(KeyCode::F35, &c.to_string());
        h.frame();
    }
    h.click("pose.list.make");
    assert_eq!(h.desk.player(), Some(ability("greataxe", Kind::Blow)));
    assert_eq!(h.desk.movement().as_deref(), Some("mine"));
    assert!(
        h.desk.said.0.contains("with the Greataxe alone"),
        "{}",
        h.desk.said.0
    );
    assert_eq!(maul(&mut h.desk), before);
    // And all of the hold where he says so.
    h.desk.undo(false);
    h.desk.look_at(plain("hafted"));
    h.click("pose.new");
    h.click("pose.new.whose.all");
    assert!(h.state.shows("Shared by the Greataxe"));
    for c in "Ours".chars() {
        h.down(KeyCode::F35, &c.to_string());
        h.frame();
    }
    h.click("pose.list.make");
    assert_eq!(h.desk.player(), Some(plain("hafted")));
    assert_eq!(h.desk.movement().as_deref(), Some("ours"));
}

/// A save answers beside its button: that it is saved, that the game has it not, and what has to
/// happen; a refusal of the build's does not take the first back. No word that nothing is
/// changed stands under the pointer that pressed it.
#[test]
fn a_save_is_answered_at_its_button() {
    let path = copy("answer");
    let mut desk = desk_on(&path);
    desk.take_hold("spear");
    desk.set_what(What::Carry);
    let mut h = Hands::on(desk);
    assert_eq!(h.desk.answers_the_save(), None);
    h.click("pose.more.up");
    h.click("pose.save");
    let button = h.state.find_id("pose.save").expect("the button");
    assert!(!button.text.contains("Nothing"), "{}", button.text);
    assert!(h.state.shows("Saved here. Not in the game yet"));
    assert!(h.state.shows("pose-back"));
    let near = (h.state.seen.iter())
        .find(|s| s.text.starts_with("Saved here"))
        .map(|s| s.rect);
    // (Beside the undo, which stands beside it.)
    let button = h.state.find_id("pose.undo").expect("the button");
    if let Some(at) = near {
        assert!((button.rect.x - at.x - at.w).abs() < 30.0);
    }
    // It goes with the next change.
    h.click("pose.more.up");
    assert_eq!(h.desk.answers_the_save(), None);
    // Speed and damage go another way into the game.
    h.desk.take_hold("hafted");
    h.desk.look_at(ability("greataxe", Kind::Blow));
    h.desk.show_speed(true);
    h.desk.nudge(Param::Damage, 1.0);
    h.desk.save();
    let [_, (words, _)] = h.desk.answers_the_save().expect("an answer");
    assert!(words.contains("abilities.toml"), "{words}");
    // Refused by the build, it is saved all the same.
    h.desk.take_hold("blade");
    refused_carry(&mut h.desk);
    h.desk.save();
    assert!(matches!(h.desk.heard(), Word::Refuses(_)));
    let [(first, good), (then, bad)] = h.desk.answers_the_save().expect("an answer");
    assert!(first.starts_with("Saved here") && good == News::Good);
    assert!(then.contains("would refuse") && bad == News::Bad);
}

/// A sword carried through the trunk.
fn refused_carry(desk: &mut Desk) {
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
}

/// *Show me* brings the weapon, the body and the stance of the first refusal: from another
/// weapon's page, and also where the bench has no page of that stance.
#[test]
fn what_is_refused_is_put_on_the_bench() {
    let path = copy("show-me");
    let mut desk = desk_on(&path);
    desk.take_hold("blade");
    refused_carry(&mut desk);
    desk.heard();
    desk.take_hold("staff");
    desk.set_what(What::Guard);
    let (words, news) = desk.says_the_build();
    assert!(
        words.starts_with("This is not about the Staff.") && news == News::Bad,
        "{words}"
    );
    let first = desk.first_refused().expect("a refusal");
    let mut h = Hands::on(desk);
    h.click("pose.show");
    assert_eq!(h.desk.weapon, first.over.weapon);
    assert!(h.desk.said.0.starts_with("This is what is refused"));
    // Every stance the count has, of one weapon: each comes to the bench, with its body.
    let world = super::tests::world();
    let weapon = world.weapons.iter().find(|w| w.key == "greataxe");
    let weapon = weapon.expect("the greataxe");
    for stance in world.stances(&world.bodies[0], weapon) {
        let mut refused = first.clone();
        refused.over.weapon = "greataxe".into();
        (refused.stance, refused.body) = (stance.name.clone(), "whelp".into());
        h.desk.take_hold("staff");
        h.desk.show_this(&refused);
        assert_eq!(h.desk.weapon, "greataxe", "{}", stance.name);
        let acted = h.desk.acts_out_for().is_some();
        let has = ["idle", "run", "guard"].contains(&stance.name.as_str());
        assert_eq!(acted, !has && stance.act.is_none(), "{}", stance.name);
        h.frame();
        h.desk.look(9.0);
        assert!(h.desk.long().0 > 0.2);
    }
}

/// A stance that is acted moves with the numbers, and is left by a press.
#[test]
fn a_stance_that_is_acted_goes_by_the_numbers() {
    let path = copy("witness");
    let mut desk = desk_on(&path);
    desk.take_hold("blade");
    refused_carry(&mut desk);
    desk.heard();
    let mut refused = desk.first_refused().expect("a refusal");
    refused.stance = "rest".into();
    let mut h = Hands::on(desk);
    h.desk.show_this(&refused);
    h.desk.look(9.0);
    h.frame();
    assert!(h.state.shows("to the ground, as the game's check acts it"));
    h.desk.stand_at(0.2);
    let was = h.desk.drawn(false)[1].right.w_axis;
    h.desk.set(Param::Up, 0.0);
    h.desk.look(9.0);
    let now = h.desk.drawn(false)[1].right.w_axis;
    assert!((was - now).length() > 2.0, "{was} {now}");
    h.frame();
    h.click("pose.show.back");
    assert!(h.desk.acts_out_for().is_none() && h.desk.what == What::Carry);
}

/// No green over a weapon that is drawn too near a body, nor over a refusal.
#[test]
fn green_stands_over_nothing_that_is_wrong() {
    let mut desk = desk();
    assert_eq!(desk.heard(), Word::Takes);
    let mut seen = [0; 2];
    for hold in desk.holds() {
        desk.take_hold(&hold);
        for what in [What::Carry, What::Guard] {
            desk.set_what(what);
            desk.look(9.0);
            let near = desk.too_near().is_some();
            let (words, news) = desk.says_the_build();
            assert_eq!(near, news != News::Good, "{words}");
            assert_eq!(near, words.contains("too near"), "{words}");
            seen[usize::from(near)] += 1;
        }
    }
    // (Both are there in the game's own table.)
    assert!(seen[0] > 0 && seen[1] > 0, "{seen:?}");
}

/// Every view but the one near the hand holds the whole, whatever was on before; the one that is
/// on says so.
#[test]
fn a_view_holds_the_whole_and_is_lit() {
    let mut camera = Camera::new();
    assert!(camera.is_on(View::Quarter));
    camera.take(View::Hand);
    assert!(camera.hands && camera.is_on(View::Hand) && !camera.is_on(View::Quarter));
    camera.take(View::Quarter);
    assert!(!camera.hands && camera.is_on(View::Quarter) && !camera.is_on(View::Hand));
    camera.drag(30.0, 0.0);
    assert!(View::ALL.iter().all(|v| !camera.is_on(*v)));
    camera.take(View::Hand);
    camera.drag(30.0, 0.0);
    assert!(camera.is_on(View::Hand));
    let mut h = Hands::on(desk());
    h.click("pose.view.hand");
    assert!(h.camera.hands);
    h.click("pose.view.quarter");
    assert!(!h.camera.hands);
}

/// The running page says that its numbers are the standing one's too.
#[test]
fn running_says_whose_its_numbers_are() {
    let mut h = Hands::on(desk());
    h.desk.set_what(What::Carry);
    h.frame();
    // A stand and a stride have pages of their own, and no switch.
    assert!(h.state.find_id("pose.legs.runs").is_none());
    let sprint = h.desk.quickest();
    for what in [What::Carry, What::Does(sprint)] {
        h.desk.set_what(what);
        h.frame();
        assert!(h.state.shows("Or only how the arms carry it"), "{what:?}");
        assert!(h.state.shows("ONE setting"), "{what:?}");
    }
}
