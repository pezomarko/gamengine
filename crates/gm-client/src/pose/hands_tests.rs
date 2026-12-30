//! The two hands of a weapon's own movement (LOOK.md 6.9, "The hands on the weapon"): they change
//! sides, are put on and turned over, and the weapon stays where it was; and it rolls in the fists.

use std::path::{Path, PathBuf};

use glam::{Quat, Vec2, Vec3};
use gm_model::grip::Grip;
use gm_model::reach::{PULLS, Places, brought_to};
use gm_model::rig::bone;
use gm_model::skin_matrices;

use super::bodies::CM;
use super::desk::{Desk, Param, What};
use super::joints::{Joint, left_at};
use super::plays::{Kind, Player, Who};
use super::posed::{Base, Posed, STEP, Stop};
use super::posing::Cure;
use super::tests::{Hands, copy, desk_on};
use super::view::{Camera, View};
use crate::ui::Rect;

const SIZE: (f32, f32) = (2560.0, 1384.0);
const FREE: Rect = Rect {
    x: 240.0,
    y: 168.0,
    w: 1856.0,
    h: 896.0,
};

fn place(name: &str) -> PathBuf {
    copy(&format!("hands-{name}"))
}

/// A row of the Staff's own strike: the sweep on its path, with both hands on it.
const STRIKE: &str = "[[play]]\nstate = \"blow\"\nability = \"staff\"\nclip = \"slash\"\nlegs = \"walk\"\npath = \
                   \"sweep\"\n\n[holds]\n";

/// The bench with a weapon in the hands.
fn with(path: &Path, weapon: &str) -> Desk {
    let anims = path.with_file_name("anims.toml");
    let text = std::fs::read_to_string(&anims).expect("anims.toml");
    std::fs::write(&anims, text.replacen("[holds]\n", STRIKE, 1)).expect("anims.toml");
    let mut desk = desk_on(path);
    take(&mut desk, weapon);
    desk
}

fn take(desk: &mut Desk, weapon: &str) {
    let hold = desk.table.of().iter();
    let hold = hold.clone().find(|(_, of)| of.iter().any(|w| w == weapon));
    let hold = hold.expect(weapon).0.clone();
    desk.take_hold(&hold);
    desk.take_weapon(weapon);
}

/// The weapon's own strike on the bench.
fn blow(desk: &mut Desk) {
    let who = Who::Ability(desk.weapon.clone());
    let player = Player {
        who,
        kind: Kind::Blow,
    };
    let has = desk.moves.iter().any(|m| m.player == player);
    desk.look_at(if has { player } else { desk.plain(Kind::Blow) });
}

/// Where the weapon is at each key: its foot, its end.
fn lies(desk: &Desk, at: &[f32]) -> Vec<[Vec3; 2]> {
    let o = desk.grip_in_hand().outline;
    let one = |t: &f32| {
        let d = desk.drawn_at(*t);
        [o.lo, o.hi].map(|x| d.right.transform_point3(Vec3::X * x))
    };
    at.iter().map(one).collect()
}

/// How far the weapon went between two of those, centimetres, at its foot or its end.
fn far(a: &[[Vec3; 2]], b: &[[Vec3; 2]]) -> f32 {
    let each = a
        .iter()
        .zip(b)
        .flat_map(|(a, b)| [0, 1].map(|i| a[i].distance(b[i]) * CM));
    each.fold(0.0, f32::max)
}

/// Every key of what is on the bench, and every second frame of it.
fn seconds(desk: &Desk) -> Vec<f32> {
    let last = (desk.acts(false).expect("acts").clip.seconds() / STEP) as usize;
    let mut out: Vec<f32> = desk.own_keys().iter().map(|k| k.t).collect();
    out.extend((0..=last).step_by(2).map(|i| i as f32 * STEP));
    out
}

fn cm(desk: &Desk, param: Param) -> f32 {
    desk.get(param).expect("a hand on it")
}

/// The left palm off its place on the weapon at the cursor, centimetres.
fn off(desk: &Desk) -> f32 {
    let (posed, grip) = (desk.posed().expect("a row"), desk.grip_in_hand());
    let body = desk.shown()[1];
    let tied = desk.tied_at(body, &grip, posed, desk.t);
    tied.off_it(&desk.drawn_at(desk.t).pose) * CM
}

/// The left palm is on the weapon, or it is said how far it is from it, with the cure to press.
fn on_it(desk: &Desk) {
    let told = desk.told_of_points();
    let short = told.iter().any(|(_, w)| w.contains("short of the weapon"));
    let cured = desk
        .cures()
        .iter()
        .any(|(c, _)| matches!(c, Cure::Nearer(_)));
    assert!(off(desk) < 2.0 || short && cured, "{}: {told:?}", off(desk));
}

/// The weapon farther out than the game has it, at one key or at all of them: an arm that comes to it
/// afterwards is short of it.
fn pushed_out(desk: &mut Desk, at: &[f32], by: Vec3) {
    for t in at {
        desk.stand_at(*t);
        desk.change_pose(Joint::Hand(false), |tied, was| {
            let to = tied.fist(was) + by;
            tied.pull(was, Joint::Hand(false), to, 0.0)
        });
    }
}

/// What he tried and what came of it: the left hand let go, the right one slid past, the left put on
/// again, and the weapon came 12 to 25 cm nearer to the body. It stays, at every key and between them,
/// whatever is done with the hands: put on, slid past each other, changed, turned over.
#[test]
fn the_hands_never_move_the_weapon() {
    let mut desk = with(&place("stays"), "staff");
    for who in 0..3 {
        for (standing, out) in [(false, 0.0), (false, 8.0), (true, 0.0), (true, 8.0)] {
            desk.three[1] = who;
            blow(&mut desk);
            desk.make_pose();
            if standing {
                desk.begin_standing();
            }
            let keys: Vec<f32> = desk.own_keys().iter().map(|k| k.t).collect();
            desk.stand_at(keys[keys.len() / 2]);
            desk.hold_both(true);
            let left = cm(&desk, Param::LeftAt);
            desk.hold_both(false);
            if out > 0.0 {
                let all = if standing {
                    &keys[..]
                } else {
                    &keys[keys.len() / 2..][..1]
                };
                pushed_out(&mut desk, all, Vec3::new(out, 0.0, -4.0));
            }
            let at = seconds(&desk);
            let was = lies(&desk, &at);
            let keyed = desk.own_keys().len();
            let same = |desk: &Desk, what: &str| {
                let went = far(&was, &lies(desk, &at));
                let of = format!("{what}, body {who}, standing {standing}, out {out}");
                assert!(went < 0.15, "{of}: the weapon went {went} cm");
                assert_eq!(desk.own_keys().len(), keyed, "{of}: a key was made");
            };
            desk.set(Param::RightAt, left + 14.0);
            same(&desk, "slid by the free one's place");
            desk.hold_both(true);
            same(&desk, "put on below");
            on_it(&desk);
            if !standing && out == 0.0 {
                // (Its palm was below the right hand's new place, and there it is.)
                assert!(cm(&desk, Param::LeftAt) < cm(&desk, Param::RightAt));
            }
            desk.let_go();
            let left = cm(&desk, Param::LeftAt);
            desk.set(Param::RightAt, left - 12.0);
            same(&desk, "slid past");
            desk.swap_hands();
            same(&desk, "changed");
            desk.turn_hand_over(true);
            desk.turn_hand_over(false);
            same(&desk, "turned over");
            on_it(&desk);
            desk.hold_both(false);
            same(&desk, "free");
            desk.drop_pose();
        }
    }
}

/// What each two-handed weapon of the bench is, and three bodies: the hands slide past each other
/// both ways, land no nearer than they may be, and change places by the button; each palm is on the
/// weapon, and that stays.
#[test]
fn hands_pass_and_change_places_on_every_weapon_of_two() {
    let mut desk = with(&place("passes"), "staff");
    let weapons: Vec<String> = desk.table.of().values().flatten().cloned().collect();
    let mut seen = 0;
    for weapon in weapons {
        take(&mut desk, &weapon);
        desk.set_what(What::Guard);
        if !desk.holds_two() {
            continue;
        }
        for who in 0..3 {
            desk.three[1] = who;
            desk.make_pose();
            desk.hold_both(true);
            desk.stand_at(0.0);
            let of = format!("{weapon} on body {who}");
            let at = seconds(&desk);
            let was = lies(&desk, &at);
            // (At its key to the hair. A pose that the bench made before had its weapon drawn nearer by an
            // arm that is short, more and less as the body breathes: that is a hair more between.)
            let stays = |desk: &Desk| {
                let now = lies(desk, &at);
                let went = (far(&was[..1], &now[..1]), far(&was, &now));
                assert!(went.0 < 0.15 && went.1 < 3.0, "{of}: {went:?}");
            };
            let own = (cm(&desk, Param::RightAt), cm(&desk, Param::LeftAt));
            let above = own.1 > own.0;
            let least = (own.1 - own.0).abs().min(5.6) - 0.2;
            let (_, long) = desk.whole(Param::RightAt);
            for left in [false, true] {
                let param = if left { Param::LeftAt } else { Param::RightAt };
                let other = if left { Param::RightAt } else { Param::LeftAt };
                // (By its steps, one by one: it does not stop at the other hand, but where the weapon
                // or its arm ends.)
                let up = cm(&desk, param) < cm(&desk, other);
                for _ in 0..200 {
                    let is = cm(&desk, param);
                    desk.nudge(param, if up { 2.0 } else { -2.0 });
                    let apart = (cm(&desk, param) - cm(&desk, other)).abs();
                    assert!(apart > least, "{of}: {apart} cm apart");
                    if cm(&desk, param) == is {
                        break;
                    }
                }
                let passed = (cm(&desk, param) < cm(&desk, other)) != up;
                let told = desk.told_of_points();
                let told = told.first().map_or("", |(_, w)| w.as_str());
                let ends = told.contains("weapon ends") || told.contains("arm is straight");
                assert!(passed || ends, "{of}, left {left}: {told}");
                assert!(ends || desk.said.1, "{of}: {told} {:?}", desk.said);
                stays(&desk);
                on_it(&desk);
                desk.give_place(left);
                assert!(
                    (cm(&desk, param) - if left { own.1 } else { own.0 }).abs() < 0.1 || !passed,
                    "{of}"
                );
                desk.give_place(!left);
                desk.give_place(left);
            }
            let back = (cm(&desk, Param::RightAt), cm(&desk, Param::LeftAt));
            assert!(
                (back.0 - own.0).abs() < 0.05 && (back.1 - own.1).abs() < 0.05,
                "{of}"
            );
            stays(&desk);
            desk.swap_hands();
            stays(&desk);
            let now = (cm(&desk, Param::RightAt), cm(&desk, Param::LeftAt));
            on_it(&desk);
            let changed = (now.1 > now.0) != above;
            let short = desk.posing.ran_into.is_some();
            assert!(changed || short, "{of}: {now:?}");
            if !short {
                let near = (now.0 - own.1).abs().max((now.1 - own.0).abs());
                assert!(near < 0.1 && now.0 < long, "{of}: {own:?} {now:?}");
                desk.swap_hands();
                let back = (cm(&desk, Param::RightAt), cm(&desk, Param::LeftAt));
                assert!((back.0 - own.0).abs() < 0.1 && (back.1 - own.1).abs() < 0.1);
            } else {
                // The cure is a button: the weapon comes nearer, because it was asked for.
                let cure = desk.cures().first().cloned().expect("a cure").0;
                desk.cure(cure);
                assert!(desk.posing.ran_into.is_none(), "{of}");
                desk.swap_hands();
                let back = (cm(&desk, Param::RightAt), cm(&desk, Param::LeftAt));
                assert!(
                    (back.0 - own.0).abs() < 0.3 && (back.1 - own.1).abs() < 0.3,
                    "{of}: {back:?}"
                );
            }
            desk.drop_pose();
            seen += 1;
        }
    }
    assert!(seen >= 30, "{seen}");
}

/// Where both palms are at a second, and the turn of the weapon.
fn held(desk: &Desk, t: f32) -> ([Vec3; 2], Quat) {
    let (body, d) = (desk.shown()[1], desk.drawn_at(t));
    let skin = skin_matrices(&body.pivots, body.mask, &d.pose);
    let palm = |b: usize| skin[b].transform_point3(body.pivots[b]);
    let turn = Quat::from_mat4(&d.right).normalize();
    ([palm(bone::PROP_L), palm(bone::PROP_R)], turn)
}

/// The switch of each hand: its thumb is to the other end at every key, the weapon and the other
/// hand stay, no hand turns over in between, and the switch back gives the row there was.
#[test]
fn a_hand_is_turned_over_all_through_a_movement() {
    let mut desk = with(&place("ways"), "staff");
    for who in 0..3 {
        desk.three[1] = who;
        blow(&mut desk);
        desk.make_pose();
        let keys: Vec<f32> = desk.own_keys().iter().map(|k| k.t).collect();
        desk.stand_at(keys[keys.len() / 2]);
        desk.swap_hands();
        let at = seconds(&desk);
        for left in [true, false] {
            let (was, row) = (lies(&desk, &at), desk.posed().cloned());
            let (head, _) = desk.way_of(left).expect("a way");
            let ways = |desk: &mut Desk| {
                let t = desk.t;
                let one = |t: &f32| {
                    desk.stand_at(*t);
                    desk.way_of(left).map(|w| w.0)
                };
                let all: Vec<Option<bool>> = keys.iter().map(one).collect();
                desk.stand_at(t);
                all
            };
            let before = ways(&mut desk);
            desk.turn_hand_over(left);
            let now = desk.way_of(left).expect("a way");
            assert_ne!(now.0, head, "body {who}, left {left}");
            assert!(desk.said.0.contains(now.1), "{}", desk.said.0);
            assert!(
                far(&was, &lies(&desk, &at)) < 0.15,
                "body {who}, left {left}"
            );
            on_it(&desk);
            let turned = before.iter().map(|w| w.map(|head| !head));
            let of = format!("body {who}, left {left}: {before:?}");
            assert_eq!(ways(&mut desk), turned.collect::<Vec<_>>(), "{of}");
            desk.look_for_leaps();
            assert!(desk.leaps().is_empty(), "{:?}", desk.leaps());
            desk.turn_hand_over(left);
            assert_eq!(desk.posed().cloned(), row);
            desk.turn_hand_over(left);
        }
        // Something else is dragged then: the hands lie as they did, and the elbow does not creep.
        let elbow = |desk: &Desk| {
            let d = desk.drawn_at(desk.t);
            let body = desk.shown()[1];
            let skin = skin_matrices(&body.pivots, body.mask, &d.pose);
            skin[bone::FOREARM_R].transform_point3(body.pivots[bone::FOREARM_R])
        };
        let (was, before) = (lies(&desk, &[desk.t]), elbow(&desk));
        for _ in 0..10 {
            desk.change_pose(Joint::Head, |tied, was| tied.said(*was, None));
        }
        assert!(far(&was, &lies(&desk, &[desk.t])) < 0.2);
        let crept = elbow(&desk).distance(before) * CM;
        assert!(crept < 0.5, "body {who}: the elbow crept {crept} cm");
        desk.drop_pose();
    }
}

/// A pose that was copied before the hands were changed is pasted with the weapon where it was, in the
/// hands as they are now, and rolled as it was.
#[test]
fn a_pasted_pose_has_the_weapon_where_it_was() {
    let mut desk = with(&place("pasted"), "staff");
    blow(&mut desk);
    desk.make_pose();
    let keys: Vec<f32> = desk.own_keys().iter().map(|k| k.t).collect();
    desk.stand_at(keys[3]);
    desk.set(Param::Rolled, 45.0);
    let (was, lay) = (lies(&desk, &[keys[3]]), held(&desk, keys[3]).1);
    desk.copy_pose();
    desk.swap_hands();
    desk.turn_hand_over(false);
    desk.stand_at(keys[4]);
    desk.paste_pose();
    let now = lies(&desk, &[keys[4]]);
    assert!(far(&was, &now) < 0.3, "{}", far(&was, &now));
    let turned = held(&desk, keys[4]).1.angle_between(lay).to_degrees();
    assert!(turned < 0.5, "{turned}");
    assert!((cm(&desk, Param::Rolled) - 45.0).abs() < 0.01);
    on_it(&desk);
}

/// The weapon rolls about itself in the fists, by its number at a key and by its ring: the hands and
/// every bone stay, it goes over from key to key, and two keys of 0 and 360 are one whole turn.
#[test]
fn a_weapon_rolls_in_the_fists_by_key() {
    let path = place("rolls");
    let mut desk = with(&path, "staff");
    blow(&mut desk);
    desk.make_pose();
    let keys: Vec<f32> = desk.own_keys().iter().map(|k| k.t).collect();
    let (a, b, c) = (keys[1], keys[2], keys[3]);
    let ends = |desk: &Desk, t: f32| lies(desk, &[t]);
    let (was, row) = ([a, b, c].map(|t| held(&desk, t)), desk.posed().cloned());
    let lay = ends(&desk, b);
    desk.stand_at(b);
    desk.set(Param::Rolled, 90.0);
    let now = held(&desk, b);
    assert!((cm(&desk, Param::Rolled) - 90.0).abs() < 1e-3);
    assert!(
        now.0[0]
            .distance(was[1].0[0])
            .max(now.0[1].distance(was[1].0[1]))
            < 1e-3
    );
    assert!((now.1.angle_between(was[1].1).to_degrees() - 90.0).abs() < 0.2);
    assert!(far(&lay, &ends(&desk, b)) < 0.05);
    for (t, was) in [(a, &was[0]), (c, &was[2])] {
        assert!(held(&desk, t).1.angle_between(was.1) < 1e-3, "{t}");
    }
    let (posed, before) = (desk.posed().expect("a row"), row.as_ref().expect("a row"));
    assert_eq!(posed.keys[2].turns, before.keys[2].turns);
    assert!(posed.keys[2].roll == 90.0 && !posed.places.stays);
    // On the way there it is on its way.
    desk.stand_at((a + b) * 0.5);
    let half = cm(&desk, Param::Rolled);
    assert!(half > 20.0 && half < 70.0, "{half}");
    desk.undo(false);
    assert_eq!(desk.posed().cloned(), row);
    // A whole turn over two keys, smoothly, and the weapon lies at its end as it did.
    desk.stand_at(b);
    desk.set(Param::Rolled, 360.0);
    desk.let_go();
    desk.stand_at(c);
    desk.set(Param::Rolled, 360.0);
    assert!(held(&desk, b).1.angle_between(was[1].1) < 2e-3);
    let steps = ((b - a) / STEP).round() as usize;
    let rolled = (0..=steps).map(|i| {
        let d = desk.drawn_at(a + i as f32 * STEP);
        d.roll
    });
    let rolled: Vec<f32> = rolled.collect();
    assert!(rolled.windows(2).all(|w| w[1] >= w[0] - 0.01), "{rolled:?}");
    assert!((rolled[steps] - 360.0).abs() < 0.5 && rolled[0].abs() < 0.5);
    // Written, read back, and there again.
    desk.save();
    assert!(!desk.said.1, "{}", desk.said.0);
    let posed = desk.posed().cloned().expect("a row");
    let text = posed.written();
    assert!(text.contains("\nroll = 360.0 "), "{text}");
    let base = |_: &str| match &posed.base {
        Base::File(_, clip) => Ok(clip.clone()),
        _ => Err("none".to_string()),
    };
    assert_eq!(Posed::read_with(&text, base).as_ref(), Ok(&posed));
    let wrong = text.replacen("\nroll = 360.0 ", "\nroll = 99999.0 ", 1);
    assert!(Posed::read_with(&wrong, base).is_err());
    // The ring: across the weapon it rolls, along it nothing.
    desk.stand_at(b);
    let mut camera = Camera::new();
    camera.take(View::Side);
    camera.frames(&desk, FREE);
    for (across, by) in [(true, 60.0), (false, 60.0)] {
        desk.look_for_points(&camera, FREE, (1000.0, 500.0), SIZE);
        let point = *(desk.posing.points.iter())
            .find(|p| p.joint == Joint::Roll)
            .expect("a ring");
        let way = Vec2::from(point.way.expect("a way"));
        let way = if across { way.perp() } else { way } * by;
        let (is, lay) = (cm(&desk, Param::Rolled), held(&desk, b).0);
        assert!(desk.grab(point.at, 1.0));
        desk.pull((way.x, way.y), false, false);
        desk.drop_point();
        let went = (cm(&desk, Param::Rolled) - is).abs();
        assert_eq!(went > 20.0, across, "{went}");
        assert!(held(&desk, b).0[0].distance(lay[0]) < 1e-3);
    }
}

/// What the left hand holds beside its middle takes that hand round with it, and says so.
#[test]
fn a_gun_s_fore_end_takes_the_hand_round() {
    let mut desk = with(&place("gun"), "crossbow");
    desk.set_what(What::Guard);
    desk.make_pose();
    desk.hold_both(true);
    assert!(desk.told_of_rolled_hand().is_none() && desk.way_of(true).is_none());
    let was = held(&desk, 0.0);
    desk.set(Param::Rolled, 30.0);
    let now = held(&desk, 0.0);
    assert!(off(&desk) < 1.0, "{}", off(&desk));
    assert!(now.0[0].distance(was.0[0]) * CM > 0.5 && now.0[1].distance(was.0[1]) < 0.02);
    assert!(desk.told_of_rolled_hand().is_some());
    assert!(desk.cures().iter().any(|(c, _)| *c == Cure::Free));
    // Another change of the pose leaves that hand where it is.
    for _ in 0..5 {
        desk.change_pose(Joint::Head, |tied, was| tied.said(*was, None));
    }
    let after = held(&desk, 0.0);
    assert!(after.0[0].distance(now.0[0]) * CM < 0.2);
}

/// The window drawn until all it counts is counted, as a picture of it waits for that: the row that
/// is on it is changed by nobody meanwhile.
fn settles(hands: &mut Hands, what: &str) {
    let row = hands.desk.posed().cloned();
    for i in 0..400 {
        hands.frame();
        hands.desk.tick(1.0 / 60.0);
        hands.desk.look(0.004);
        hands.desk.look_for_leaps();
        assert_eq!(
            hands.desk.posed().cloned(),
            row,
            "{what}: frame {i} changed it"
        );
        if i > 2 && hands.desk.marks.settled() && hands.desk.every.settled() {
            return;
        }
    }
    panic!("{what}: it never settles");
}

/// A blow as it lies in a file once the left hand was let go in it, the right one slid and the weapon
/// dragged away: both hands steadied, the bench's own keys over it. With the left hand put on at a key
/// where its arm reaches the weapon's line beyond the foot alone it is laid on the weapon and not on the
/// air before it, and the window comes to rest: nothing in it writes the row anew in every frame.
#[test]
fn a_saved_blow_comes_to_rest_with_the_hand_put_on() {
    let path = place("rest");
    let mut desk = with(&path, "staff");
    blow(&mut desk);
    desk.make_pose();
    // (The weapon turned away and low in the wind-up, as a hand that drags its end leaves it.)
    let key = desk.own_keys()[2].t;
    desk.stand_at(key);
    let (by, turn) = (Vec3::new(0.0, -10.0, -10.0), Vec3::new(2.0, 0.6, 0.6));
    desk.hold_both(false);
    desk.change_pose(Joint::Hand(false), |tied, was| {
        tied.said(tied.shifted(was, by, turn).1, None)
    });
    let mut row = desk.posed().cloned().expect("a row");
    row.places = Places {
        right: Some(-2.4),
        ..Places::default()
    };
    row.stays_on.clear();
    row.steadied = [vec![(0.0, 0.5)], vec![(0.1, 0.4)]];
    let end = row.keys.last().expect("keys").t;
    let mut pushed = Stop {
        t: end,
        ..Stop::default()
    };
    pushed.turns.insert("upper_arm_r".into(), [-6.0, 1.0, 4.0]);
    row.aside = vec![Stop::default(), pushed];
    desk.put_posed(row.clone());
    desk.save();
    let file = super::posed::folder_of(&path).join("staff_staff.toml");
    let text = std::fs::read_to_string(&file).expect("its file");
    for word in ["both = false", "right = -2.4 ", "base = \"file:"] {
        assert!(text.contains(word), "{word}: {text}");
    }
    assert!(text.contains("left_steadied = [[") && text.contains("right_steadied = [["));

    let mut desk = desk_on(&path);
    take(&mut desk, "staff");
    blow(&mut desk);
    assert_eq!(desk.posed(), Some(&row));
    let mut hands = Hands::on(desk);
    settles(&mut hands, "opened");
    hands.desk.stand_at(key);
    let at = seconds(&hands.desk);
    let was = lies(&hands.desk, &at);
    hands.desk.hold_both(true);
    let (left, long) = (
        cm(&hands.desk, Param::LeftAt),
        hands.desk.whole(Param::LeftAt).1,
    );
    assert!((0.0..=long).contains(&left), "off the weapon: {left}");
    settles(&mut hands, "left hand on it");
    hands.desk.swap_hands();
    settles(&mut hands, "changed");
    hands.desk.turn_hand_over(true);
    settles(&mut hands, "turned over");
    assert!(far(&was, &lies(&hands.desk, &at)) < 0.15);
    // Twice round is beyond the slider's end, and stays what it is.
    for turns in [360.0, 720.0, -720.0] {
        hands.desk.set(Param::Rolled, turns);
        settles(&mut hands, "rolled");
        assert_eq!(cm(&hands.desk, Param::Rolled), turns);
    }
    hands.desk.hold_both(false);
    settles(&mut hands, "free");
}

/// A guard as the bench of 29 December wrote it: read, written again to the byte, and drawn on every
/// body as it was drawn before a hand could be turned over and a weapon could stay.
#[test]
fn an_older_file_reads_and_draws_as_before() {
    let path = place("older");
    let file = super::posed::folder_of(&path).join("staff_guard.toml");
    std::fs::create_dir_all(file.parent().expect("a folder")).expect("a folder");
    std::fs::write(&file, OLDER).expect("the guard");
    let mut desk = with(&path, "staff");
    desk.set_what(What::Guard);
    let posed = desk.posed().cloned().expect("the guard");
    assert_eq!(posed.written(), OLDER);
    let grip = desk.grip_in_hand();
    for body in &desk.bodies {
        for i in 0..20 {
            let t = i as f32 * 0.1;
            let now = desk.scene(false).pose(body, t, 0.0);
            let mut old = desk.acts(false).expect("acts").clip.sample(t, body.hips());
            let at = left_at(&body.rig(), &grip, posed.places, None)
                .expect("a place")
                .0;
            let held = Grip {
                palm: posed.places.right.expect("a place"),
                ..grip
            };
            brought_to(&mut old, &body.rig(), &held, at, 1.0, PULLS);
            for b in 0..21 {
                assert_eq!(now.pose.rot[b], old.rot[b], "{} at {t}: bone {b}", body.key);
            }
            let skin = skin_matrices(&body.pivots, body.mask, &now.pose);
            assert_eq!(now.right, held.attach(false, &body.rig(), &skin));
        }
    }
    desk.save();
    assert_eq!(std::fs::read_to_string(&file).expect("the guard"), OLDER);
    // With the hands changed the new words are in it, and it is read back.
    desk.swap_hands();
    desk.turn_hand_over(true);
    let posed = desk.posed().cloned().expect("the guard");
    let text = posed.written();
    for word in [
        "\nstays = \"sorceress\"",
        "\ntaken = 2.25",
        "\nleft_over = ",
    ] {
        assert!(text.contains(word), "{word}: {text}");
    }
    assert_eq!(Posed::read(&text), Ok(posed));
    assert!(Posed::read(&text.replace("left_over = ", "left_over = 1")).is_err());
}

const OLDER: &str = include_str!("staff_guard.toml");
