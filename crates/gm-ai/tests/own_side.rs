mod common;

use common::content;
use glam::Vec3;
use gm_ai::view::ZoneView;
use gm_ai::{Body, Companion, Engage, Fighter, KitPlan, NavGrid, Order, Squad, Use};
use gm_core::collide::BoxWorld;
use gm_core::sim::{Zone, buttons};
use gm_core::tick::TickRate;

const ME: Vec3 = Vec3::new(0.0, 0.0, 24.0);

#[derive(Clone, Copy)]
struct Friend {
    at: (f32, f32),
    goes: (f32, f32),
}

const fn stands(x: f32, y: f32) -> Friend {
    Friend {
        at: (x, y),
        goes: (0.0, 0.0),
    }
}

const fn runs(x: f32, y: f32, goes: (f32, f32)) -> Friend {
    Friend { at: (x, y), goes }
}

fn lets_go(preset: &str, foe_at: f32, friend: Friend, rush: bool, careful: bool) -> bool {
    let world = BoxWorld::floor();
    let mut zone = Zone::new(TickRate::COMBAT, 1, vec![], content());
    let build = zone.content.build(preset).unwrap().clone();
    let at = |(x, y): (f32, f32)| Vec3::new(x, y, ME.z);
    let me = zone.add_player_at(build.clone(), 1, ME, 0.0);
    let foe = zone.add_player_at(build.clone(), 0, at((foe_at, 0.0)), 0.0);
    let mate = zone.add_player_at(build, 1, at(friend.at), 0.0);
    zone.player_mut(mate).unwrap().mover.mv.velocity = Vec3::new(friend.goes.0, friend.goes.1, 0.0);
    let mut plan = KitPlan::of(&zone.player(me).unwrap().sheet.kit);
    for active in &mut plan.actives {
        *active = active.filter(|(_, u)| rush && *u == Use::Closer);
    }
    let mut fighter = Fighter::new(1, plan, 0.0);
    fighter.careful = careful;
    let nav = NavGrid::build(&world, &[ME]);
    let view = ZoneView::of(&zone, &|_| None);
    let s = view.senses(&zone, me, &world, &nav).unwrap();
    let engage = Engage {
        target: s.body(foe).unwrap(),
        tether: None,
        within: &[],
        flank: false,
        range: 0.0,
        artillery: None,
        lane: None,
        ally: &|b: &Body| b.id == mate,
        hostile: &|b: &Body| b.id == foe,
    };
    let input = fighter.fight(&s, &engage);
    match rush {
        true => input.ability != 0,
        false => input.buttons & buttons::PRIMARY != 0,
    }
}

fn holds(preset: &str, foe_at: f32, rush: bool, spared: &[Friend], out_of_it: &[Friend]) {
    let lets_go = |f: &Friend, careful| lets_go(preset, foe_at, *f, rush, careful);
    for friend in spared {
        let Friend { at, goes } = friend;
        assert!(
            !lets_go(friend, true),
            "{preset}: a friend at {at:?}, {goes:?}"
        );
        assert!(
            lets_go(friend, false),
            "{at:?}, {goes:?}: nothing was missed there"
        );
    }
    for friend in out_of_it {
        let Friend { at, goes } = friend;
        assert!(
            lets_go(friend, true),
            "{preset}: nobody is hit at {at:?}, {goes:?}"
        );
    }
}

#[test]
fn a_companion_s_blow_waits_for_a_friend_beside_it_and_for_one_who_runs_in() {
    let spared = [stands(-2.0, 22.0), runs(100.0, 150.0, (0.0, -250.0))];
    let out_of_it = [stands(-60.0, 0.0), stands(0.0, 90.0), stands(100.0, 150.0)];
    holds("ironclad", 80.0, false, &spared, &out_of_it);
}

#[test]
fn a_companion_s_rush_runs_no_friend_down_and_ends_at_none() {
    let spared = [
        stands(150.0, 10.0),
        stands(330.0, 40.0),
        runs(310.0, 250.0, (0.0, -500.0)),
    ];
    let out_of_it = [
        stands(150.0, 90.0),
        stands(-60.0, 0.0),
        stands(310.0, 250.0),
    ];
    holds("ironclad", 400.0, true, &spared, &out_of_it);
}

#[test]
fn a_companion_s_bolt_waits_for_a_friend_who_runs_into_its_way() {
    let spared = [runs(450.0, 120.0, (0.0, -300.0))];
    let out_of_it = [stands(450.0, 120.0), runs(450.0, 120.0, (0.0, 300.0))];
    holds("frostweaver", 500.0, false, &spared, &out_of_it);
}

#[test]
fn a_companion_spares_a_stranger_at_the_same_foe_until_he_is_a_foe() {
    let world = BoxWorld::floor();
    let mut zone = Zone::new(TickRate::COMBAT, 1, vec![], content());
    let mut build = zone.content.build("ironclad").unwrap().clone();
    build.actives.fill(u16::MAX);
    let mut body =
        |x: f32, y: f32| zone.add_player_at(build.clone(), 0, Vec3::new(x, y, ME.z), 0.0);
    let (me, foe, stranger) = (body(0.0, 0.0), body(80.0, 0.0), body(-2.0, 22.0));
    let sheet = zone.player(me).unwrap().sheet.clone();
    let nav = NavGrid::build(&world, &[ME]);
    let view = ZoneView::of(&zone, &|_| None);
    let s = view.senses(&zone, me, &world, &nav).unwrap();
    let strikes = |foes: &[u32]| {
        let mut mind = Companion::new(1, &sheet, 0.0);
        mind.set_order(Order::Attack(foe), ME, s.tick);
        let squad = Squad {
            commander: None,
            foes,
            held: &[],
            on_him: &[],
            taken: &[],
            may_look: true,
        };
        mind.think(&s, &squad).buttons & buttons::PRIMARY != 0
    };
    assert!(!strikes(&[foe]));
    assert!(strikes(&[foe, stranger]));
}

/// Whether a mind that has Frost Breath among its skills breathes it, looking along +x, at
/// a foe at `foe` with a friend at `friend`.
fn breathes(foe: (f32, f32), friend: (f32, f32), careful: bool) -> bool {
    let world = BoxWorld::floor();
    let mut zone = Zone::new(TickRate::COMBAT, 1, vec![], content());
    let build = zone.content.build("frostweaver").unwrap().clone();
    let at = |(x, y): (f32, f32)| Vec3::new(x, y, ME.z);
    let me = zone.add_player_at(build.clone(), 1, ME, 0.0);
    let foe = zone.add_player_at(build.clone(), 0, at(foe), 0.0);
    let mate = zone.add_player_at(build, 1, at(friend), 0.0);
    let mut plan = KitPlan::of(&zone.player(me).unwrap().sheet.kit);
    assert!(matches!(
        plan.secondary,
        Some((_, Use::Cone { length, arc, .. })) if (length, arc) == (200.0, 70.0)
    ));
    plan.actives.fill(None);
    plan.actives[0] = plan.secondary;
    let mut fighter = Fighter::new(1, plan, 0.0);
    fighter.careful = careful;
    let nav = NavGrid::build(&world, &[ME]);
    let view = ZoneView::of(&zone, &|_| None);
    let s = view.senses(&zone, me, &world, &nav).unwrap();
    let engage = Engage {
        target: s.body(foe).unwrap(),
        tether: None,
        within: &[],
        flank: false,
        range: 0.0,
        artillery: None,
        lane: None,
        ally: &|b: &Body| b.id == mate,
        hostile: &|b: &Body| b.id == foe,
    };
    fighter.fight(&s, &engage).ability == 1
}

/// A cone is no burst (2026-12-27): it is let go at whom the mind faces, from where it
/// reaches, past a friend who stands beside or behind it.
#[test]
fn a_mind_breathes_a_cone_at_whom_it_faces_and_from_where_it_reaches() {
    let away = (-600.0, 0.0);
    for careful in [false, true] {
        for foe in [(40.0, 0.0), (100.0, 0.0), (165.0, 0.0), (120.0, 20.0)] {
            assert!(breathes(foe, away, careful), "{foe:?}, {careful}");
        }
        for foe in [(195.0, 0.0), (300.0, 0.0), (0.0, 100.0), (-100.0, 0.0)] {
            assert!(!breathes(foe, away, careful), "{foe:?}, {careful}");
        }
        for friend in [(-80.0, 0.0), (0.0, 120.0), (10.0, -120.0)] {
            assert!(breathes((100.0, 0.0), friend, careful), "past {friend:?}");
        }
        for friend in [(60.0, 20.0), (150.0, -40.0)] {
            assert!(!breathes((100.0, 0.0), friend, careful), "into {friend:?}");
        }
    }
}
