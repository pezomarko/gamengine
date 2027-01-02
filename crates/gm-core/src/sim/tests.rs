use glam::{Vec2, Vec3};

use super::*;
use crate::build::{Build, ContentPack, Sheet};
use crate::collide::{Aabb, BoxWorld, Composite};
use crate::geom::Capsule;
use crate::matrix::{Aspects, Attributes, Element};
use crate::sim::test_content::{self, phase2_build};
use crate::tick::TickRate;
use crate::trace::Hull;
use crate::vocab::{ArchetypeFrame, DamageType, EntityId, Hurts, Mode, Status, Verb};

pub(super) const REST_Z: f32 = 24.0;
const RATE: TickRate = TickRate::COMBAT;

pub(super) fn zone_with(spawns: Vec<(Vec3, f32)>) -> Zone {
    let spawns = spawns
        .into_iter()
        .map(|(origin, yaw)| Spawn {
            origin,
            yaw,
            team: 0,
        })
        .collect();
    Zone::new(RATE, 7, spawns, test_content::pack(RATE))
}

/// Phase 2 characters placed exactly at the listed `(origin, yaw)` pairs, in order.
fn arena(placements: &[(Vec3, f32)]) -> (BoxWorld, Zone, Vec<EntityId>) {
    let world = BoxWorld::floor();
    let mut zone = zone_with(placements.to_vec());
    let build = phase2_build(&zone.content);
    let ids = placements
        .iter()
        .map(|&(o, y)| zone.add_player_at(build.clone(), 0, o, y))
        .collect();
    (world, zone, ids)
}

/// Builds placed at the listed `(build, origin, yaw)` triples.
pub(super) fn arena_with(placements: Vec<(Build, Vec3, f32)>) -> (BoxWorld, Zone, Vec<EntityId>) {
    let world = BoxWorld::floor();
    let mut zone = zone_with(placements.iter().map(|p| (p.1, p.2)).collect());
    let ids = placements
        .into_iter()
        .map(|(build, o, y)| zone.add_player_at(build, 0, o, y))
        .collect();
    (world, zone, ids)
}

/// The Phase 2 character with a bolt as its primary (the ranged primaries of 2026-10-06)
/// and a kick beside it.
fn bolt_build(pack: &ContentPack, key: &str) -> Build {
    Build {
        primary: pack.find(key).expect(key),
        secondary: pack.find("kick").expect("kick"),
        ..phase2_build(pack)
    }
}

/// Preset builds placed at the listed `(name, origin, yaw)` triples.
fn arena_builds(placements: &[(&str, Vec3, f32)]) -> (BoxWorld, Zone, Vec<EntityId>) {
    let world = BoxWorld::floor();
    let mut zone = zone_with(placements.iter().map(|p| (p.1, p.2)).collect());
    let ids = placements
        .iter()
        .map(|&(name, o, y)| {
            // The ironclad as it was until MATRIX.md 16, for the tests of the hammer's
            // blow and the fortify it ignores: the same body with the hammer and fortify.
            let build = if name == "ironclad_hammer" {
                let mut b = zone.content.build("ironclad").expect(name).clone();
                b.primary = zone.content.find("hammer").unwrap();
                b.actives[1] = zone.content.find("fortify").unwrap();
                b
            } else {
                zone.content.build(name).expect(name).clone()
            };
            zone.add_player_at(build, 0, o, y)
        })
        .collect();
    (world, zone, ids)
}

pub(super) fn input(yaw: f32, forward: f32, buttons: u16) -> Input {
    Input {
        buttons,
        yaw,
        pitch: 0.0,
        forward,
        side: 0.0,
        ability: 0,
        held: 0,
        target: 0,
        use_slot: 0,
    }
}

pub(super) fn active(yaw: f32, forward: f32, slot: u8) -> Input {
    Input {
        ability: slot,
        ..input(yaw, forward, 0)
    }
}

/// Feed every player one new frame per tick and step. The frame tick continues after the
/// frames still queued (the server keeps one in reserve, so execution runs a tick behind).
pub(super) fn tick(zone: &mut Zone, world: &BoxWorld, inputs: &[(EntityId, Input)], view: Tick) {
    for (id, inp) in inputs {
        let t = zone
            .player(*id)
            .map_or(0, |p| p.last_input_tick + p.queued_frames() as u32)
            + 1;
        zone.queue_input(*id, t, *inp, view);
    }
    zone.step(world);
}

pub(super) fn run(zone: &mut Zone, world: &BoxWorld, inputs: &[(EntityId, Input)], ticks: usize) {
    for _ in 0..ticks {
        tick(zone, world, inputs, 0);
    }
}

pub(super) fn hits(zone: &Zone, kind: HitKind) -> usize {
    zone.events
        .iter()
        .filter(|e| matches!(e, ZoneEvent::Hit { kind: k, .. } if *k == kind))
        .count()
}

#[test]
fn phase2_kit_validates_and_has_durations() {
    let sheet = test_content::phase2_sheet(RATE);
    let kit = &sheet.kit;
    // The sword's two further stages come with it (MODES.md 4.3).
    assert_eq!(kit.abilities.len(), 5);
    let (sword, crossbow, dash) = (
        kit.primary.unwrap() as usize,
        kit.secondary.unwrap() as usize,
        kit.actives[0].unwrap() as usize,
    );
    assert_eq!(kit.durations[sword], 10 + 4 + 20);
    assert_eq!(kit.durations[dash], 10);
    assert_eq!(kit.durations[crossbow], 8);
    assert_eq!(sheet.derived.health, 90);
    assert_eq!(sheet.derived.stamina, 12.0);
}

#[test]
fn sword_hits_in_front_and_not_behind() {
    for (attacker_yaw, expect_hit) in [(0.0f32, true), (180.0f32, false)] {
        let (world, mut zone, ids) = arena(&[
            (Vec3::new(0.0, 0.0, REST_Z), 0.0),
            (Vec3::new(48.0, 0.0, REST_Z), 180.0),
        ]);
        let (a, b) = (ids[0], ids[1]);
        run(
            &mut zone,
            &world,
            &[
                (a, input(attacker_yaw, 0.0, buttons::PRIMARY)),
                (b, input(180.0, 0.0, 0)),
            ],
            13,
        );
        let hp = zone.player(b).unwrap().health;
        if expect_hit {
            // 6 slash x 1.0 (STR 10) x 0.80 (armour) = 4.8 -> 5 (no armour class since
            // GEAR.md 12, 2026-10-17).
            assert_eq!(hp, 90 - 5, "yaw {attacker_yaw}");
            assert!(zone.events.iter().any(|e| matches!(
                e,
                ZoneEvent::Hit { attacker, target, amount: 5, kind: HitKind::Melee, .. } if *attacker == a && *target == b
            )));
        } else {
            assert_eq!(hp, 90, "yaw {attacker_yaw}");
        }
        // Holding the button does not re-trigger; one swing per press.
        assert_eq!(hits(&zone, HitKind::Melee), expect_hit as usize);
    }
}

/// A hit says which ability it is of: a bolt's the one that let it go, though its shooter has
/// begun a blow since; the blow's its own.
#[test]
fn a_hit_says_which_ability_struck() {
    let (world, mut zone, ids) = arena(&[
        (Vec3::new(0.0, 0.0, REST_Z), 0.0),
        (Vec3::new(600.0, 0.0, REST_Z), 180.0),
        (Vec3::new(40.0, 30.0, REST_Z), 180.0),
    ]);
    let kit = zone.player(ids[0]).unwrap().sheet.kit.clone();
    let id = |slot: Option<u8>| kit.abilities[slot.unwrap() as usize].id.0;
    let (sword, crossbow) = (id(kit.primary), id(kit.secondary));
    let (mut said, mut doing) = (Vec::new(), 0);
    for n in 0..60 {
        let pressed = match n {
            0 => buttons::SECONDARY,
            12 => buttons::PRIMARY,
            _ => 0,
        };
        run(&mut zone, &world, &[(ids[0], input(0.0, 0.0, pressed))], 1);
        let flying = zone.projectiles().iter().all(|p| p.source == crossbow);
        assert!(flying, "the bolt itself says so all its way");
        for e in &zone.events {
            if let ZoneEvent::Hit { kind, ability, .. } = *e {
                said.push((kind, ability));
                if kind == HitKind::Projectile {
                    doing = zone.player(ids[0]).unwrap().acting;
                }
            }
        }
        zone.events.clear();
    }
    assert_eq!(doing, sword, "the shooter strikes as its bolt lands");
    said.sort_by_key(|s| s.0 as u8);
    assert_eq!(
        said,
        [(HitKind::Melee, sword), (HitKind::Projectile, crossbow)]
    );
}

#[test]
fn crossbow_bolt_hits_the_first_body_in_line_even_an_ally() {
    let pack = test_content::pack(RATE);
    let (world, mut zone, ids) = arena_with(vec![
        (
            bolt_build(&pack, "crossbow"),
            Vec3::new(0.0, 0.0, REST_Z),
            0.0,
        ),
        (phase2_build(&pack), Vec3::new(120.0, 0.0, REST_Z), 0.0),
        (phase2_build(&pack), Vec3::new(240.0, 0.0, REST_Z), 0.0),
    ]);
    let (a, b, c) = (ids[0], ids[1], ids[2]);
    let idle = input(0.0, 0.0, 0);
    tick(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, buttons::PRIMARY)), (b, idle), (c, idle)],
        0,
    );
    run(&mut zone, &world, &[(a, idle), (b, idle), (c, idle)], 40);
    // 8 pierce x 1.0 x 1.0 (cloth) x 0.80 = 6.4 -> 6.
    assert_eq!(
        zone.player(b).unwrap().health,
        90 - 6,
        "the body in between takes the bolt"
    );
    assert_eq!(zone.player(c).unwrap().health, 90);
    assert!(
        zone.events
            .iter()
            .any(|e| matches!(e, ZoneEvent::ProjectileSpawned { owner, .. } if *owner == a))
    );
    assert!(
        zone.events
            .iter()
            .any(|e| matches!(e, ZoneEvent::ProjectileRemoved(_)))
    );
    assert!(zone.projectiles().is_empty());
}

/// MODES.md 17: a homing bolt's turn is 240 degrees a second at the most, the short way
/// round, its pace kept; within that it is on its way at once; straight back it turns too.
#[test]
fn a_homing_bolt_turns_by_its_pace_and_keeps_its_speed() {
    let dt = 1.0 / 64.0;
    let vel = Vec3::new(900.0, 0.0, 0.0);
    let a_little = crate::sim::home(vel, Vec3::new(100.0, 3.0, 0.0), dt);
    assert!((a_little.normalize() - Vec3::new(100.0, 3.0, 0.0).normalize()).length() < 1e-4);
    let mut v = vel;
    let to = Vec3::new(0.0, 1.0, 0.0);
    for _ in 0..12 {
        let next = crate::sim::home(v, to, dt);
        let turned = v.angle_between(next).to_degrees();
        assert!((turned - 3.75).abs() < 0.01, "{turned}");
        assert!((next.length() - 900.0).abs() < 0.01);
        v = next;
    }
    assert!((v.angle_between(to).to_degrees() - 45.0).abs() < 0.1);
    let back = crate::sim::home(vel, Vec3::new(-1.0, 0.0, 0.0), dt);
    assert!((vel.angle_between(back).to_degrees() - 3.75).abs() < 0.01);
    assert_eq!(crate::sim::home(vel, Vec3::ZERO, dt), vel);
}

/// MODES.md 17: with the upgrade the first move's bolt follows the enemy the sight was on as
/// it was let go, round its sidestep, at the pace it left with; without it the runner is
/// missed; and an ally under the sight is not followed.
#[test]
fn a_homing_bolt_follows_the_enemy_the_sight_was_on() {
    let pack = test_content::pack(RATE);
    let (here, far) = (Vec3::new(0.0, 0.0, REST_Z), Vec3::new(1500.0, 0.0, REST_Z));
    let shoot = |homing: bool, foe: bool| {
        let world = BoxWorld::floor();
        let mut zone = zone_with(vec![(here, 0.0), (far, 180.0)]);
        let a = zone.add_player_at(bolt_build(&pack, "crossbow"), 1, here, 0.0);
        let team = if foe { 2 } else { 1 };
        let b = zone.add_player_at(phase2_build(&pack), team, far, 180.0);
        zone.set_homing(a, homing);
        let idle = input(0.0, 0.0, 0);
        let press = input(0.0, 0.0, buttons::PRIMARY);
        tick(&mut zone, &world, &[(a, press), (b, idle)], 0);
        // Until the bolt is let go the other stands under the sight; then it runs aside.
        for _ in 0..64 {
            if !zone.projectiles().is_empty() {
                break;
            }
            tick(&mut zone, &world, &[(a, idle), (b, idle)], 0);
        }
        let speed = zone
            .projectiles()
            .first()
            .expect("a bolt in the air")
            .vel
            .length();
        let aside = Input {
            side: 1.0,
            ..input(180.0, 0.0, 0)
        };
        let full = zone.player(b).unwrap().health;
        let mut kept = true;
        for _ in 0..90 {
            tick(&mut zone, &world, &[(a, idle), (b, aside)], 0);
            if let Some(bolt) = zone.projectiles().first() {
                kept &= !homing || !foe || (bolt.vel.length() - speed).abs() < 1.0;
            }
        }
        (zone.player(b).unwrap().health < full, kept)
    };
    assert_eq!(shoot(false, true), (false, true), "a runner is missed");
    assert_eq!(
        shoot(true, true),
        (true, true),
        "and followed with the upgrade"
    );
    assert_eq!(shoot(true, false), (false, true), "an ally is not followed");
}

#[test]
fn a_homing_bolt_does_not_follow_one_that_nothing_hurts() {
    let pack = test_content::pack(RATE);
    let (here, far) = (Vec3::new(0.0, 0.0, REST_Z), Vec3::new(1500.0, 0.0, REST_Z));
    for (unhurt, named) in [(true, false), (true, true), (false, false), (false, true)] {
        let world = BoxWorld::floor();
        let mut zone = zone_with(vec![(here, 0.0), (far, 180.0)]);
        let me = zone.add_player_at(bolt_build(&pack, "crossbow"), 1, here, 0.0);
        let smith = Sheet::creature(pack.creature("smith").unwrap().1, &pack, TEAM_WILD);
        let smith = zone.add_body(smith, far, 180.0, Driver::Mind);
        zone.set_unhurt(smith, unhurt);
        zone.set_homing(me, true);
        let mut press = Input {
            target: if named { smith } else { 0 },
            ..input(0.0, 0.0, buttons::PRIMARY)
        };
        for _ in 0..64 {
            tick(&mut zone, &world, &[(me, press)], 0);
            press.buttons = 0;
            if !zone.projectiles().is_empty() {
                break;
            }
        }
        let bolt = zone.projectiles().first().expect("a bolt in the air");
        let follows = (!unhurt).then_some(smith);
        assert_eq!(bolt.homing, follows, "unhurt {unhurt}, named {named}");
    }
}

#[test]
fn dash_moves_fast_and_costs_st() {
    let (world, mut zone, ids) = arena(&[(Vec3::new(0.0, 0.0, REST_Z), 0.0)]);
    let a = ids[0];
    tick(
        &mut zone,
        &world,
        &[(a, input(0.0, 1.0, buttons::ABILITY1))],
        0,
    );
    // The press runs one tick late (reserve); ten dash frames follow.
    run(&mut zone, &world, &[(a, input(0.0, 1.0, 0))], 10);
    let p = zone.player(a).unwrap();
    // 900 u/s for 10 ticks = 140.6 u, minus the epsilon pull-backs.
    assert!(
        p.mover.mv.origin.x > 130.0 && p.mover.mv.origin.x < 142.0,
        "{:?}",
        p.mover.mv.origin
    );
    // A dash is the body's: 2 ST, no MP (SKILLS.md 3).
    let spent = p.sheet.derived.stamina - p.mover.stamina;
    assert!(spent > 1.9 && spent <= 2.0, "spent {spent} ST");
    assert_eq!(p.mover.focus, p.sheet.derived.focus);
    assert_eq!(p.anim, anim::DASH);
    assert!(p.mover.evading(p.last_input_tick));
    run(&mut zone, &world, &[(a, input(0.0, 1.0, 0))], 2);
    let p = zone.player(a).unwrap();
    assert!(p.mover.dash.is_none());
    let focus = p.mover.focus;
    run(&mut zone, &world, &[(a, input(0.0, 1.0, 0))], 64);
    let p = zone.player(a).unwrap();
    assert_eq!(
        p.mover.focus, focus,
        "MP comes back only at rest (SKILLS.md 2)"
    );
    assert!(!p.mover.evading(p.last_input_tick));
}

#[test]
fn lag_compensation_rewinds_the_target() {
    for (rewind, expect_hit) in [(true, true), (false, false)] {
        let (world, mut zone, ids) = arena(&[
            (Vec3::new(0.0, 0.0, REST_Z), 0.0),
            (Vec3::new(40.0, 0.0, REST_Z), 0.0),
        ]);
        let (a, b) = (ids[0], ids[1]);
        run(
            &mut zone,
            &world,
            &[(a, input(0.0, 0.0, 0)), (b, input(0.0, 1.0, 0))],
            10,
        );
        let then = zone.tick;
        let old_x = zone.player(b).unwrap().mover.mv.origin.x;
        for _ in 0..MAX_REWIND_TICKS {
            tick(
                &mut zone,
                &world,
                &[(a, input(0.0, 0.0, 0)), (b, input(0.0, 1.0, 0))],
                0,
            );
        }
        let now_x = zone.player(b).unwrap().mover.mv.origin.x;
        assert!(old_x - 14.0 <= 72.0, "old position in reach: {old_x}");
        assert!(
            now_x - 14.0 > 72.0 + 20.0,
            "new position out of reach: {now_x}"
        );
        let view = if rewind { then } else { 0 };
        for _ in 0..12 {
            tick(
                &mut zone,
                &world,
                &[
                    (a, input(0.0, 0.0, buttons::PRIMARY)),
                    (b, input(0.0, 1.0, 0)),
                ],
                view,
            );
        }
        let hit = zone.player(b).unwrap().health < 90;
        assert_eq!(hit, expect_hit, "rewind {rewind}: old {old_x} now {now_x}");
    }
}

/// LOOK.md 13: while a body's stance is its script's, the zone says which ability it is
/// (so a client can draw the swing where it lands), and the stance is the one
/// `script_anim` gives for the ticks gone, which is how a client says its own.
#[test]
fn a_stance_names_the_ability_it_belongs_to_and_only_while_it_is_the_scripts() {
    let (world, mut zone, ids) = arena(&[(Vec3::new(0.0, 0.0, REST_Z), 0.0)]);
    let a = ids[0];
    assert_eq!(zone.player(a).unwrap().acting, 0);
    let mut stances = Vec::new();
    for t in 0..40 {
        let press = if t < 2 { buttons::PRIMARY } else { 0 };
        tick(&mut zone, &world, &[(a, input(0.0, 0.0, press))], 0);
        let p = zone.player(a).unwrap();
        match p.mover.script {
            Some(s) if anim::acts(p.anim) => {
                let ability = &p.sheet.kit.abilities[s.ability as usize];
                assert_eq!(p.acting, ability.id.0, "tick {t}");
                assert_ne!(p.acting, 0);
                let elapsed = crate::sim::tick_delta(p.last_input_tick, s.started).max(0) as u32;
                assert_eq!(
                    p.anim,
                    crate::sim::script_anim(ability, elapsed),
                    "tick {t}"
                );
            }
            _ => assert_eq!(p.acting, 0, "tick {t}: stance {}", p.anim),
        }
        if stances.last() != Some(&p.anim) {
            stances.push(p.anim);
        }
    }
    // (It lands on the floor in its first tick.)
    assert!(
        stances.ends_with(&[anim::WINDUP, anim::SWING, anim::RECOVER, anim::IDLE]),
        "a swing is wound up, lands, and is recovered from: {stances:?}"
    );
}

/// LOOK.md 6.9: `script_stances` is what the zone gives, tick by tick, for every ability of the
/// pack: a dash's own stance over its script's, and nothing of the script a tick after it.
#[test]
fn a_script_s_stances_are_the_zone_s() {
    let pack = test_content::pack(RATE);
    let mut dashed = 0;
    for def in &pack.abilities {
        let (world, mut zone, ids) = arena(&[(Vec3::new(0.0, 0.0, REST_Z), 0.0)]);
        let a = ids[0];
        for _ in 0..5 {
            tick(&mut zone, &world, &[(a, input(0.0, 0.0, 0))], 0);
        }
        let ability = def.ability.clone();
        if ability.steps.is_empty() {
            continue;
        }
        let stances = crate::sim::script_stances(&ability);
        let player = zone.player_mut(a).unwrap();
        let started = player.last_input_tick.wrapping_add(1);
        player.sheet.kit.abilities[0] = ability;
        player.mover.script = Some(crate::sim::mover::Script {
            ability: 0,
            started,
            next_step: 0,
            ends: started.wrapping_add(stances.len() as u32),
            shot: 0,
            target: 0,
        });
        dashed += usize::from(stances.contains(&anim::DASH));
        for (at, stance) in stances.iter().enumerate() {
            tick(&mut zone, &world, &[(a, input(0.0, 0.0, 0))], 0);
            assert_eq!(zone.player(a).unwrap().anim, *stance, "{}, {at}", def.key);
        }
        tick(&mut zone, &world, &[(a, input(0.0, 0.0, 0))], 0);
        let after = zone.player(a).unwrap().anim;
        assert!(!anim::acts(after), "{}: {after}", def.key);
    }
    assert!(dashed >= 2, "{dashed}");
}

#[test]
fn frames_run_exactly_once_and_are_rate_limited() {
    let (world, mut zone, ids) = arena(&[(Vec3::new(0.0, 0.0, REST_Z), 0.0)]);
    let a = ids[0];
    for t in 1..=20 {
        zone.queue_input(a, t, input(0.0, 1.0, 0), 0);
    }
    zone.queue_input(a, 20, input(0.0, 1.0, 0), 0);
    zone.queue_input(a, 3, input(0.0, 1.0, 0), 0);
    assert_eq!(zone.player(a).unwrap().queued_frames(), 20);
    let mut per_tick = Vec::new();
    for _ in 0..8 {
        let before = zone.player(a).unwrap().executed_frames;
        zone.step(&world);
        per_tick.push(zone.player(a).unwrap().executed_frames - before);
    }
    assert_eq!(per_tick, [2, 2, 2, 2, 2, 2, 2, 1]);
    assert_eq!(zone.player(a).unwrap().last_input_tick, 15);
    for _ in 0..8 {
        zone.step(&world);
    }
    let p = zone.player(a).unwrap();
    assert_eq!(p.executed_frames, 19);
    assert_eq!(p.queued_frames(), 1);
    assert_eq!(p.starved_ticks, 4, "reserve held for the last ticks");
    zone.queue_input(a, 21, input(0.0, 1.0, 0), 0);
    zone.step(&world);
    let p = zone.player(a).unwrap();
    assert_eq!(p.executed_frames, 20);
    assert_eq!(p.last_input_tick, 20);
    zone.step(&world);
    assert_eq!(
        zone.player(a).unwrap().executed_frames,
        20,
        "nothing invented"
    );
}

#[test]
fn reordered_datagrams_keep_every_frame() {
    let (world, mut zone, ids) = arena(&[(Vec3::new(0.0, 0.0, REST_Z), 0.0)]);
    let a = ids[0];
    for t in 4..=7 {
        zone.queue_input(a, t, input(0.0, 1.0, 0), 0);
    }
    for t in 1..=4 {
        zone.queue_input(a, t, input(0.0, 1.0, 0), 0);
    }
    assert_eq!(zone.player(a).unwrap().queued_frames(), 7);
    for _ in 0..8 {
        zone.step(&world);
    }
    let p = zone.player(a).unwrap();
    assert_eq!(p.executed_frames, 6, "one in reserve");
    assert_eq!(p.last_input_tick, 6);
    zone.queue_input(a, 3, input(0.0, 1.0, 0), 0);
    assert_eq!(zone.player(a).unwrap().queued_frames(), 1);
}

#[test]
fn players_block_each_other() {
    let (world, mut zone, ids) = arena(&[
        (Vec3::new(-100.0, 0.0, REST_Z), 0.0),
        (Vec3::new(100.0, 0.0, REST_Z), 180.0),
    ]);
    let (a, b) = (ids[0], ids[1]);
    run(
        &mut zone,
        &world,
        &[(a, input(0.0, 1.0, 0)), (b, input(180.0, 1.0, 0))],
        128,
    );
    let ax = zone.player(a).unwrap().mover.mv.origin.x;
    let bx = zone.player(b).unwrap().mover.mv.origin.x;
    assert!(ax < bx, "players passed through each other: {ax} {bx}");
    assert!(bx - ax >= 32.0 - 0.1, "hulls overlap: {ax} {bx}");
    assert!(bx - ax < 34.0, "players did not meet: {ax} {bx}");
}

#[test]
fn death_and_respawn() {
    let (world, mut zone, ids) = arena(&[
        (Vec3::new(0.0, 0.0, REST_Z), 0.0),
        (Vec3::new(48.0, 0.0, REST_Z), 180.0),
    ]);
    let (a, b) = (ids[0], ids[1]);
    let mut swings = 0;
    let mut killed_at = None;
    // 900 health at 48 a blow is nineteen blows; the sword's cooldown is 39 ticks.
    for t in 0..1200 {
        let press = t % 48 == 0;
        if press {
            swings += 1;
        }
        let btn = if press { buttons::PRIMARY } else { 0 };
        tick(
            &mut zone,
            &world,
            &[(a, input(0.0, 1.0, btn)), (b, input(180.0, 0.0, 0))],
            0,
        );
        if killed_at.is_none()
            && zone.events.iter().any(|e| matches!(e, ZoneEvent::Killed { victim, killer, .. } if *victim == b && *killer == a))
        {
            killed_at = Some(zone.tick);
            assert!(!zone.player(b).unwrap().alive);
            assert_eq!(zone.player(b).unwrap().anim, anim::DEAD);
            assert_eq!(zone.player(a).unwrap().kills, 1);
            break;
        }
    }
    let killed_at = killed_at.expect("fifteen swings kill");
    assert!(swings >= 15);
    for _ in 0..zone.rate.ms_to_ticks(RESPAWN_MS) {
        tick(
            &mut zone,
            &world,
            &[(a, input(0.0, 0.0, 0)), (b, input(180.0, 0.0, 0))],
            0,
        );
    }
    let p = zone.player(b).unwrap();
    assert!(
        p.alive,
        "respawned {} ticks after {killed_at}",
        zone.tick - killed_at
    );
    assert_eq!(p.health, 90);
    assert!(
        zone.events
            .iter()
            .any(|e| matches!(e, ZoneEvent::Respawned(id) if *id == b))
    );
}

#[test]
fn history_rewinds_to_the_nearest_recorded_tick() {
    let mut h = History::default();
    for t in 1..=40u32 {
        h.record(t, vec![(1, Vec3::new(t as f32, 0.0, 0.0), t > 30)]);
    }
    assert_eq!(h.origin_at(10, 1), Some(Vec3::new(10.0, 0.0, 0.0)));
    assert_eq!(h.body_at(35, 1), Some((Vec3::new(35.0, 0.0, 0.0), true)));
    assert_eq!(h.origin_at(2, 1), Some(Vec3::new(9.0, 0.0, 0.0)));
    assert_eq!(h.origin_at(41, 1), None);
    assert_eq!(h.origin_at(10, 2), None);
}

#[test]
fn add_player_refuses_invalid_builds_and_spawns_by_team() {
    let world = BoxWorld::floor();
    let spawns = vec![
        Spawn {
            origin: Vec3::new(-500.0, 0.0, REST_Z),
            yaw: 0.0,
            team: 1,
        },
        Spawn {
            origin: Vec3::new(500.0, 0.0, REST_Z),
            yaw: 180.0,
            team: 2,
        },
    ];
    let mut zone = Zone::new(RATE, 1, spawns, test_content::pack(RATE));
    let blade = zone.content.build("blade").unwrap().clone();
    assert!(
        zone.add_player(&world, phase2_build(&zone.content), 1)
            .is_err()
    );
    let a = zone.add_player(&world, blade.clone(), 1).unwrap();
    let b = zone.add_player(&world, blade.clone(), 2).unwrap();
    let c = zone.add_player(&world, blade, 2).unwrap();
    assert!(zone.player(a).unwrap().mover.mv.origin.x < 0.0);
    assert!(zone.player(b).unwrap().mover.mv.origin.x > 0.0);
    assert!(zone.player(c).unwrap().mover.mv.origin.x > 0.0);
    assert_ne!(
        zone.player(b).unwrap().mover.mv.origin,
        zone.player(c).unwrap().mover.mv.origin,
        "second spawn is offset"
    );
    assert_eq!(zone.smallest_team(), 1);
    assert_eq!(zone.player(a).unwrap().team(), 1);
}

#[test]
fn shield_wall_blocks_from_the_front_costs_stamina_and_breaks() {
    // An ironclad facing a blade: sword from the front is blocked, from behind it is not.
    for (facing, expect_block) in [(180.0f32, true), (0.0f32, false)] {
        let (world, mut zone, ids) = arena_builds(&[
            ("blade", Vec3::new(0.0, 0.0, REST_Z), 0.0),
            ("ironclad", Vec3::new(50.0, 0.0, REST_Z), facing),
        ]);
        let (a, b) = (ids[0], ids[1]);
        let hold = input(facing, 0.0, buttons::GUARD);
        run(&mut zone, &world, &[(a, input(0.0, 0.0, 0)), (b, hold)], 3);
        assert_eq!(zone.player(b).unwrap().anim, anim::GUARD);
        let stamina_before = zone.player(b).unwrap().mover.stamina;
        run(
            &mut zone,
            &world,
            &[(a, input(0.0, 0.0, buttons::PRIMARY)), (b, hold)],
            13,
        );
        let p = zone.player(b).unwrap();
        let taken = p.max_health() - p.health;
        // Sword 6 x 1.28 (STR 17) x 1.25 (the Soldier's melee blow, BODIES.md 7.3) x
        // 0.6 (armour 0.40) = 5.76 -> 6 unblocked, x 0.2 blocked = 1.15 -> 1.
        if expect_block {
            assert_eq!(taken, 1, "facing {facing}");
            assert_eq!(stamina_before - p.mover.stamina, 1.0);
        } else {
            assert_eq!(taken, 6, "facing {facing}");
        }
    }
    // Guard break: with less stamina than the block costs, the hit lands in full and staggers.
    let (world, mut zone, ids) = arena_builds(&[
        ("blade", Vec3::new(0.0, 0.0, REST_Z), 0.0),
        ("ironclad", Vec3::new(50.0, 0.0, REST_Z), 180.0),
    ]);
    let (a, b) = (ids[0], ids[1]);
    zone.player_mut(b).unwrap().mover.stamina = 0.5;
    let hold = input(180.0, 0.0, buttons::GUARD);
    run(&mut zone, &world, &[(a, input(0.0, 0.0, 0)), (b, hold)], 3);
    run(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, buttons::PRIMARY)), (b, hold)],
        13,
    );
    let p = zone.player(b).unwrap();
    assert_eq!(p.max_health() - p.health, 6);
    assert_eq!(p.mover.stamina, 0.0);
    assert!(p.mover.statuses.has(Status::Stagger));
    assert!(
        zone.events
            .iter()
            .any(|e| matches!(e, ZoneEvent::GuardBroken { defender, attacker } if *defender == b && *attacker == a))
    );
}

#[test]
fn parry_negates_staggers_and_ripostes() {
    // Two blades: b parries a's sword inside the window.
    let (world, mut zone, ids) = arena_builds(&[
        ("blade", Vec3::new(0.0, 0.0, REST_Z), 0.0),
        ("blade", Vec3::new(50.0, 0.0, REST_Z), 180.0),
    ]);
    let (a, b) = (ids[0], ids[1]);
    // a presses attack; b presses parry three ticks later so the 150 ms window covers the
    // 90 ms windup.
    tick(
        &mut zone,
        &world,
        &[
            (a, input(0.0, 0.0, buttons::PRIMARY)),
            (b, input(180.0, 0.0, 0)),
        ],
        0,
    );
    run(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, 0)), (b, input(180.0, 0.0, 0))],
        2,
    );
    tick(
        &mut zone,
        &world,
        &[
            (a, input(0.0, 0.0, 0)),
            (b, input(180.0, 0.0, buttons::GUARD)),
        ],
        0,
    );
    run(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, 0)), (b, input(180.0, 0.0, 0))],
        12,
    );
    assert_eq!(
        zone.player(b).unwrap().health,
        zone.player(b).unwrap().max_health()
    );
    assert!(
        zone.events
            .iter()
            .any(|e| matches!(e, ZoneEvent::Parried { defender, attacker, .. } if *defender == b && *attacker == a))
    );
    let pa = zone.player(a).unwrap();
    assert!(pa.health < pa.max_health(), "riposte landed");
    assert!(
        zone.events
            .iter()
            .any(|e| matches!(e, ZoneEvent::StatusApplied { target, status: Status::Stagger, .. } if *target == a))
    );
    // A parry pressed with nobody attacking whiffs into recovery.
    let (world, mut zone, ids) = arena_builds(&[("blade", Vec3::new(0.0, 0.0, REST_Z), 0.0)]);
    let a = ids[0];
    tick(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, buttons::GUARD))],
        0,
    );
    run(&mut zone, &world, &[(a, input(0.0, 0.0, 0))], 2);
    assert!(matches!(
        zone.player(a).unwrap().mover.guard,
        GuardState::Parry { .. }
    ));
    run(&mut zone, &world, &[(a, input(0.0, 0.0, 0))], 12);
    assert!(matches!(
        zone.player(a).unwrap().mover.guard,
        GuardState::Whiff { .. }
    ));
    run(&mut zone, &world, &[(a, input(0.0, 0.0, 0))], 30);
    assert_eq!(zone.player(a).unwrap().mover.guard, GuardState::None);
}

fn in_mode(pack: &ContentPack, name: &str, mode: Mode) -> Build {
    Build {
        mode,
        ..pack.build(name).unwrap().clone()
    }
}

fn struck_from_behind(guard: Build, picked: bool, driver: Driver) -> (i32, f32) {
    let pack = test_content::pack(RATE);
    let world = BoxWorld::floor();
    let (from, at) = (Vec3::new(0.0, 0.0, REST_Z), Vec3::new(50.0, 0.0, REST_Z));
    let mut zone = zone_with(vec![(from, 0.0), (at, 0.0)]);
    let a = zone.add_player_at(pack.build("blade").unwrap().clone(), 1, from, 0.0);
    let b = zone.add_body(Sheet::new(guard, &pack, 2), at, 0.0, driver);
    let hold = Input {
        target: if picked { a } else { 0 },
        ..input(0.0, 0.0, buttons::GUARD)
    };
    let mut step = |strike: u16| {
        let swings = (a, input(0.0, 0.0, strike));
        if driver == Driver::Mind {
            zone.drive(b, hold);
            tick(&mut zone, &world, &[swings], 0);
        } else {
            tick(&mut zone, &world, &[swings, (b, hold)], 0);
        }
    };
    (0..3).for_each(|_| step(0));
    (0..13).for_each(|_| step(buttons::PRIMARY));
    let p = zone.player(b).unwrap();
    assert_eq!(p.mover.guard, GuardState::Block);
    (p.max_health() - p.health, p.mover.yaw.rem_euclid(360.0))
}

#[test]
fn a_classic_guard_turns_to_the_enemy_and_not_to_the_camera() {
    let pack = test_content::pack(RATE);
    let ironclad = |mode| in_mode(&pack, "ironclad", mode);
    let (by_client, by_mind) = (Driver::Client, Driver::Mind);
    for picked in [true, false] {
        let (taken, yaw) = struck_from_behind(ironclad(Mode::Rpg), picked, by_client);
        assert_eq!(taken, 1, "picked {picked}");
        assert!((yaw - 180.0).abs() < 0.1, "picked {picked}: {yaw}");
        let (taken, yaw) = struck_from_behind(ironclad(Mode::Action), picked, by_client);
        assert_eq!((taken, yaw), (6, 0.0), "Action, picked {picked}");
        let (taken, yaw) = struck_from_behind(ironclad(Mode::Rpg), picked, by_mind);
        assert_eq!((taken, yaw), (6, 0.0), "a mind, picked {picked}");
    }
}

#[test]
fn a_classic_parry_turns_to_the_enemy_and_an_action_one_does_not() {
    for (mode, parries) in [(Mode::Rpg, true), (Mode::Action, false)] {
        let pack = test_content::pack(RATE);
        let world = BoxWorld::floor();
        let (from, stands) = (Vec3::new(0.0, 0.0, REST_Z), Vec3::new(50.0, 0.0, REST_Z));
        let mut zone = zone_with(vec![(from, 0.0), (stands, 0.0)]);
        let a = zone.add_player_at(pack.build("blade").unwrap().clone(), 1, from, 0.0);
        let b = zone.add_player_at(in_mode(&pack, "blade", mode), 2, stands, 0.0);
        let still = input(0.0, 0.0, 0);
        let strike = input(0.0, 0.0, buttons::PRIMARY);
        let parry = at(a, input(0.0, 0.0, buttons::GUARD));
        tick(&mut zone, &world, &[(a, strike), (b, at(a, still))], 0);
        run(&mut zone, &world, &[(a, still), (b, at(a, still))], 2);
        tick(&mut zone, &world, &[(a, still), (b, parry)], 0);
        run(&mut zone, &world, &[(a, still), (b, at(a, still))], 12);
        let parried = zone
            .events
            .iter()
            .any(|e| matches!(e, ZoneEvent::Parried { defender, .. } if *defender == b));
        assert_eq!(parried, parries, "{mode:?}");
        run(&mut zone, &world, &[(a, still), (b, at(a, still))], 60);
        let p = zone.player(b).unwrap();
        assert_eq!(p.mover.guard, GuardState::None);
        assert_eq!((p.mover.yaw, p.mover.lock_yaw), (0.0, None), "{mode:?}");
    }
}

#[test]
fn whom_a_classic_guard_turns_to() {
    let pack = test_content::pack(RATE);
    let floor = BoxWorld::floor();
    let mut walled = BoxWorld::floor();
    walled.push(
        Vec3::new(-60.0, -200.0, 0.0),
        Vec3::new(-50.0, 200.0, 200.0),
    );
    let (me_at, behind) = (Vec3::new(0.0, 0.0, REST_Z), Vec3::new(-200.0, 0.0, REST_Z));
    let (aside, mate_at) = (Vec3::new(0.0, 300.0, REST_Z), Vec3::new(0.0, -36.0, REST_Z));
    let guards = |world: &BoxWorld, foes: &[Vec3], pick: Option<usize>| {
        let mut zone = zone_with(vec![(me_at, 45.0); 4]);
        let mut add = |team, at| {
            let build = in_mode(&pack, "ironclad", Mode::Rpg);
            zone.add_player_at(build, team, at, 45.0)
        };
        let me = add(1, me_at);
        let mut others = vec![add(1, mate_at)];
        others.extend(foes.iter().map(|&at| add(2, at)));
        let picked = pick.map_or(0, |i| others[i]);
        let hold = at(picked, input(45.0, 0.0, buttons::GUARD));
        run(&mut zone, world, &[(me, hold)], 5);
        assert_eq!(zone.player(me).unwrap().mover.guard, GuardState::Block);
        zone.player(me).unwrap().mover.yaw.rem_euclid(360.0).round()
    };
    let foes = [behind, aside];
    assert_eq!(guards(&floor, &foes, Some(2)), 90.0, "the one picked");
    assert_eq!(guards(&floor, &foes, Some(1)), 180.0, "the one picked");
    assert_eq!(guards(&floor, &foes, None), 180.0, "the nearest");
    assert_eq!(guards(&floor, &foes, Some(0)), 180.0, "no friend");
    assert_eq!(guards(&walled, &foes, Some(1)), 90.0, "one it sees");
    assert_eq!(guards(&walled, &[behind], None), 45.0, "nobody: the view");
    for deg in 0..360 {
        let way = (deg as f32).to_radians();
        let foe = me_at + Vec3::new(way.cos(), way.sin(), 0.0) * 70.0;
        let faces = guards(&floor, &[foe], Some(1)) % 360.0;
        assert_eq!(faces, deg as f32, "a foe at {deg} degrees");
    }
}

fn round_about(deg: i32) -> Vec3 {
    let way = (deg as f32).to_radians();
    Vec3::new(way.cos(), way.sin(), 0.0)
}

fn beside(deg: i32) -> f32 {
    let way = round_about(deg);
    33.0 / way.x.abs().max(way.y.abs())
}

fn faces_with(me: Build, press: u16, target: Vec3, view: f32, picked: bool) -> f32 {
    let pack = test_content::pack(RATE);
    let me_at = Vec3::new(0.0, 0.0, REST_Z);
    let mut zone = zone_with(vec![(me_at, view), (target, 0.0)]);
    let me = zone.add_player_at(me, 1, me_at, view);
    let foe = zone.add_player_at(pack.build("blade").unwrap().clone(), 2, target, 0.0);
    let pressed = at(if picked { foe } else { 0 }, input(view, 0.0, press));
    run(&mut zone, &BoxWorld::floor(), &[(me, pressed)], 2);
    let m = &zone.player(me).unwrap().mover;
    assert!(m.script.is_some() || m.guard == GuardState::Block);
    m.yaw
}

#[test]
fn a_blow_and_a_guard_turn_to_the_enemy_in_every_direction() {
    let pack = test_content::pack(RATE);
    let me_at = Vec3::new(0.0, 0.0, REST_Z);
    let mut missed = Vec::new();
    for deg in 0..360 {
        for far in [beside(deg), 60.0, 90.0, 600.0] {
            let foe = me_at + round_about(deg) * far;
            for (name, mode, press, off_by, picked, reach) in [
                ("blade", Mode::Rpg, buttons::PRIMARY, 150.0, true, 600.0),
                ("blade", Mode::Action, buttons::PRIMARY, 20.0, false, 90.0),
                ("ironclad", Mode::Rpg, buttons::GUARD, 150.0, false, 600.0),
            ] {
                if far > reach {
                    continue;
                }
                let me = in_mode(&pack, name, mode);
                let yaw = faces_with(me, press, foe, deg as f32 + off_by, picked);
                let off = (yaw - deg as f32 + 180.0).rem_euclid(360.0) - 180.0;
                if off.abs() > 0.5 {
                    missed.push((name, mode, deg, far.round()));
                }
            }
        }
    }
    assert!(
        missed.is_empty(),
        "{} missed: {:?}",
        missed.len(),
        &missed[..missed.len().min(40)]
    );
}

#[test]
fn a_body_is_not_in_its_own_way_but_walls_and_other_bodies_are() {
    let from = Vec3::new(0.0, 0.0, REST_Z);
    let eye = from + Vec3::Z * Hull::Player.eye_height();
    let seen = |walls: &[Aabb], bodies: &[Aabb], body: Aabb, centre: Vec3| {
        let world = Composite {
            world: &BoxWorld {
                solids: walls.to_vec(),
            },
            solids: bodies,
            own: Some(Aabb::around(from, Hull::Player)),
            wards: &[],
        };
        sees(&world, eye, centre, &body)
    };
    for deg in 0..360 {
        for far in [beside(deg), 60.0, 300.0, 1500.0] {
            for lift in [-250.0, -60.0, -18.0, 0.0, 18.0, 60.0, 250.0] {
                for hull in [Hull::Player, Hull::Crouch] {
                    let at = from + round_about(deg) * far + Vec3::Z * lift;
                    let body = Aabb::around(at, hull);
                    let what = format!("{hull:?} at {deg}, {far} off, {lift} up");
                    for centre in [body.center(), body.center() + Vec3::Z * 8.0] {
                        assert!(seen(&[], &[body], body, centre), "{what}");
                    }
                    if far < 300.0 {
                        continue;
                    }
                    let half = eye + (body.center() - eye) * 0.5;
                    let mate = Aabb::around(half, Hull::Player);
                    assert!(!seen(&[], &[body, mate], body, body.center()), "{what}");
                    let wall = Aabb::new(half - Vec3::splat(8.0), half + Vec3::splat(8.0));
                    assert!(!seen(&[wall], &[body], body, body.center()), "{what}");
                }
            }
        }
    }
    let body = Aabb::around(from + Vec3::X * 200.0, Hull::Player);
    let flush = Aabb::new(
        Vec3::new(body.mins.x - 8.0, -200.0, 0.0),
        Vec3::new(body.mins.x, 200.0, 200.0),
    );
    assert!(!seen(&[flush], &[body], body, body.center()));
    let behind = Aabb::new(
        Vec3::new(body.maxs.x, -200.0, 0.0),
        Vec3::new(body.maxs.x + 8.0, 200.0, 200.0),
    );
    assert!(seen(&[behind], &[body], body, body.center()));
}

/// The ironclad with the stomp as its second move (BODIES.md 3.6: the staff's, and a
/// build may store it as what plays in nothing).
pub(super) fn stomping_ironclad(pack: &ContentPack) -> Build {
    let mut b = pack.build("ironclad").unwrap().clone();
    b.secondary = pack.find("stomp").unwrap();
    b.validate(pack).unwrap();
    b
}

/// `Origin::Ahead` (VOCABULARY.md 4): the slam strikes round the point on the floor before
/// the body the way it faces, and nobody behind it; a wall that is nearer stops the point
/// short, a step down is followed, and past a ledge's edge it is level with the feet.
#[test]
fn a_slam_strikes_round_where_the_head_lands_and_nobody_behind() {
    let pack = test_content::pack(RATE);
    let mut slams = pack.build("shaman").unwrap().clone();
    slams.secondary = pack.find("slam").unwrap();
    let blade = || pack.build("blade").unwrap().clone();
    let (world, mut zone, ids) = arena_with(vec![
        (slams, Vec3::new(0.0, 0.0, REST_Z), 0.0),
        (blade(), Vec3::new(48.0, 0.0, REST_Z), 180.0),
        (blade(), Vec3::new(-32.0, 0.0, REST_Z), 0.0),
    ]);
    let quiet: Vec<_> = ids[1..]
        .iter()
        .map(|id| (*id, input(180.0, 0.0, 0)))
        .collect();
    let frames = |b| {
        let mut all = vec![(ids[0], input(0.0, 0.0, b))];
        all.extend(quiet.iter().cloned());
        all
    };
    tick(&mut zone, &world, &frames(buttons::SECONDARY), 0);
    run(&mut zone, &world, &frames(0), 24);
    let lost = |zone: &Zone, id: u32| {
        let p = zone.player(id).unwrap();
        p.max_health() - p.health
    };
    assert_eq!(lost(&zone, ids[1]), 0, "before the 400 ms");
    run(&mut zone, &world, &frames(0), 4);
    assert!(lost(&zone, ids[1]) > 0);
    assert_eq!(lost(&zone, ids[2]), 0, "a metre behind");

    let floor = BoxWorld::floor();
    let feet = Vec3::ZERO;
    let at = floor_ahead(&floor, feet, 90.0, 44.0);
    assert!((at - Vec3::new(0.0, 44.0, 0.0)).length() < 0.1, "{at}");
    let mut walled = BoxWorld::floor();
    walled.solids.push(Aabb::new(
        Vec3::new(30.0, -100.0, 0.0),
        Vec3::new(40.0, 100.0, 200.0),
    ));
    let at = floor_ahead(&walled, feet, 0.0, 44.0);
    assert!((28.0..30.0).contains(&at.x) && at.z.abs() < 0.1, "{at}");
    // From a platform's edge: down a stair of 16, level over a drop of 200.
    for (down, z) in [(16.0, -16.0), (200.0, 0.0)] {
        let mut ledge = BoxWorld::floor();
        ledge.solids.clear();
        ledge.solids.push(Aabb::new(
            Vec3::new(-100.0, -100.0, -300.0),
            Vec3::new(20.0, 100.0, 0.0),
        ));
        ledge.solids.push(Aabb::new(
            Vec3::new(20.0, -100.0, -400.0),
            Vec3::new(200.0, 100.0, -down),
        ));
        let at = floor_ahead(&ledge, feet, 0.0, 44.0);
        assert!((at.z - z).abs() < 0.1, "{down}: {at}");
    }
}

#[test]
fn stomp_pulses_once_damages_and_slows_everyone_in_range() {
    let pack = test_content::pack(RATE);
    let (world, mut zone, ids) = arena_with(vec![
        (stomping_ironclad(&pack), Vec3::new(0.0, 0.0, REST_Z), 0.0),
        (
            pack.build("blade").unwrap().clone(),
            Vec3::new(100.0, 0.0, REST_Z),
            180.0,
        ),
        (
            pack.build("blade").unwrap().clone(),
            Vec3::new(300.0, 0.0, REST_Z),
            180.0,
        ),
    ]);
    let (a, b, c) = (ids[0], ids[1], ids[2]);
    let idle = input(180.0, 0.0, 0);
    // The stomp is the ironclad's second move here.
    tick(
        &mut zone,
        &world,
        &[
            (a, input(0.0, 0.0, buttons::SECONDARY)),
            (b, idle),
            (c, idle),
        ],
        0,
    );
    run(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, 0)), (b, idle), (c, idle)],
        28,
    );
    let pb = zone.player(b).unwrap();
    // 10 ground x 0.8 (INT 5), Ground into Water is 1x, ward 0.02 * 5 = 0.10:
    // 10 * 0.8 * 1 * 0.9 = 7.2; the Brute's Ground affinity x1.25 and the melee
    // group's x0.75 on a spell (BODIES.md 7.3): 6.75 -> 7.
    assert_eq!(pb.max_health() - pb.health, 7);
    assert!(pb.mover.statuses.has(Status::Slow));
    assert!(
        (pb.mover.statuses.speed_scale() - 0.7).abs() < 1e-6,
        "{}",
        pb.mover.statuses.speed_scale()
    );
    assert_eq!(
        zone.player(c).unwrap().health,
        zone.player(c).unwrap().max_health()
    );
    assert_eq!(hits(&zone, HitKind::Area), 1);
    // An instant pulse stays on the wire for its echo (INSTANT_AREA_ECHO_MS), spent: it
    // is seen, and it never pulses again.
    assert!(
        !zone.areas().is_empty(),
        "an instant pulse lingers for its echo after it struck"
    );
    let echo = zone.rate.ms_to_ticks(INSTANT_AREA_ECHO_MS) as usize + 1;
    run(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, 0)), (b, idle), (c, idle)],
        echo,
    );
    assert!(zone.areas().is_empty(), "the echo ended");
    assert_eq!(hits(&zone, HitKind::Area), 1, "spent: no second pulse");
    assert!(
        zone.events
            .iter()
            .any(|e| matches!(e, ZoneEvent::AreaRemoved(_)))
    );
}

#[test]
fn frost_nova_chills_twice_and_a_shard_freezes() {
    let world = BoxWorld::floor();
    let mut zone = Zone::new(RATE, 1, Vec::new(), test_content::pack(RATE));
    // (Of two sides: the nova is for foes alone, VOCABULARY.md 5.3.)
    let mut stand = |name: &str, team: u8, x: f32, yaw: f32| {
        let build = zone.content.build(name).unwrap().clone();
        zone.add_player_at(build, team, Vec3::new(x, 0.0, REST_Z), yaw)
    };
    let a = stand("frostweaver", 1, 0.0, 0.0);
    let b = stand("ironclad", 2, 100.0, 180.0);
    let idle = input(180.0, 0.0, 0);
    // The nova is the staff's spell (BODIES.md 7.2); the preset in nothing holds it as
    // its first bought active, after the Sorceress's haste (BODIES.md 7.5).
    tick(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, buttons::ABILITY2)), (b, idle)],
        0,
    );
    run(&mut zone, &world, &[(a, input(0.0, 0.0, 0)), (b, idle)], 25);
    let pb = zone.player(b).unwrap();
    assert_eq!(pb.mover.statuses.stacks(Status::Chill), 2);
    assert!((pb.mover.statuses.speed_scale() - 0.7).abs() < 1e-6);
    // Water into Ground is 1.25x (MATRIX.md 19) and ignores plate: 6 * 1.4 (INT 20) *
    // 1.25 * (1 - 0.2 ward) = 8.4; the Sorceress's Water affinity x1.25 and the magic
    // group's x1.25 (BODIES.md 7.3): 13.1 -> 13.
    assert_eq!(pb.max_health() - pb.health, 13);
    // (The nova is held 400 ms after it leaves, and a shard does not cut that.)
    run(&mut zone, &world, &[(a, input(0.0, 0.0, 0)), (b, idle)], 25);
    // The ice shard (the frostweaver's primary) adds the third stack: frozen (rooted),
    // chill cleared, immune after.
    tick(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, buttons::PRIMARY)), (b, idle)],
        0,
    );
    run(&mut zone, &world, &[(a, input(0.0, 0.0, 0)), (b, idle)], 20);
    let pb = zone.player(b).unwrap();
    assert!(pb.mover.statuses.has(Status::Root), "frozen");
    assert_eq!(pb.mover.statuses.stacks(Status::Chill), 0);
    assert_eq!(pb.mover.statuses.speed_scale(), 0.0);
    // Rooted: walking does nothing.
    let x = pb.mover.mv.origin.x;
    run(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, 0)), (b, input(180.0, 1.0, 0))],
        10,
    );
    assert!((zone.player(b).unwrap().mover.mv.origin.x - x).abs() < 1.0);
}

#[test]
fn burn_ticks_once_a_second_and_kills_are_attributed() {
    // A firebolt (a primary) into a shade.
    let pack = test_content::pack(RATE);
    let shade = pack.build("shade").unwrap().clone();
    let (world, mut zone, ids) = arena_with(vec![
        (
            bolt_build(&pack, "firebolt"),
            Vec3::new(0.0, 0.0, REST_Z),
            0.0,
        ),
        (shade, Vec3::new(200.0, 0.0, REST_Z), 180.0),
    ]);
    let (a, b) = (ids[0], ids[1]);
    let idle = input(180.0, 0.0, 0);
    tick(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, buttons::PRIMARY)), (b, idle)],
        0,
    );
    run(&mut zone, &world, &[(a, input(0.0, 0.0, 0)), (b, idle)], 30);
    let pb = zone.player(b).unwrap();
    assert!(pb.mover.statuses.has(Status::Burn));
    let after_hit = pb.health;
    assert_eq!(hits(&zone, HitKind::Projectile), 1);
    run(&mut zone, &world, &[(a, input(0.0, 0.0, 0)), (b, idle)], 64);
    let dots = hits(&zone, HitKind::Dot);
    assert!((1..=2).contains(&dots), "{dots} burn pulses in a second");
    assert!(zone.player(b).unwrap().health < after_hit);
    // Burn to death: attribution goes to the source.
    zone.player_mut(b).unwrap().health = 2;
    run(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, 0)), (b, idle)],
        150,
    );
    assert!(zone.events.iter().any(
        |e| matches!(e, ZoneEvent::Killed { victim, killer, .. } if *victim == b && *killer == a)
    ));
    assert_eq!(zone.player(a).unwrap().kills, 1);
}

/// What a death says of itself (START.md 5): the last blow's kind, type and weight, and
/// how long the victim had been hurt; full health in between starts that count again.
#[test]
fn a_death_says_how_it_came_and_how_long_it_took() {
    let duel = |heavy: bool, healed: bool| {
        let (world, mut zone, ids) = arena_builds(&[
            ("ironclad_hammer", Vec3::new(0.0, 0.0, REST_Z), 0.0),
            ("blade", Vec3::new(50.0, 0.0, REST_Z), 180.0),
        ]);
        let (a, b) = (ids[0], ids[1]);
        let hammer = zone.player(a).unwrap().sheet.kit.primary.unwrap() as usize;
        zone.player_mut(a).unwrap().sheet.kit.abilities[hammer].heavy = heavy;
        let idle = input(180.0, 0.0, 0);
        // A first blow, four seconds, and the blow that kills.
        let blow = |zone: &mut Zone| {
            let press = input(0.0, 0.0, buttons::PRIMARY);
            tick(zone, &world, &[(a, press), (b, idle)], 0);
            run(zone, &world, &[(a, input(0.0, 0.0, 0)), (b, idle)], 40);
            // Back where it stood: the blow pushed it.
            zone.player_mut(b).unwrap().mover.mv.origin = Vec3::new(50.0, 0.0, REST_Z);
        };
        blow(&mut zone);
        assert_eq!(hits(&zone, HitKind::Melee), 1);
        run(
            &mut zone,
            &world,
            &[(a, input(0.0, 0.0, 0)), (b, idle)],
            256,
        );
        if healed {
            zone.make_whole(b);
        } else {
            zone.player_mut(b).unwrap().health = 1;
        }
        blow(&mut zone);
        if healed {
            assert!(zone.player(b).unwrap().alive);
            zone.player_mut(b).unwrap().health = 1;
            run(
                &mut zone,
                &world,
                &[(a, input(0.0, 0.0, 0)), (b, idle)],
                100,
            );
            blow(&mut zone);
        }
        let killed = zone.events.iter().find_map(|e| match e {
            ZoneEvent::Killed {
                victim,
                killer,
                kind,
                dtype,
                heavy,
                hurt_for,
            } => Some((*victim, *killer, *kind, *dtype, *heavy, *hurt_for)),
            _ => None,
        });
        let (victim, killer, kind, dtype, was_heavy, hurt_for) = killed.expect("it died");
        assert_eq!((victim, killer), (b, a));
        assert_eq!((kind, dtype), (HitKind::Melee, DamageType::Blunt));
        assert_eq!(was_heavy, heavy);
        hurt_for
    };
    // The two blows are one blow's length and the wait apart: 41 + 256 ticks.
    assert_eq!(duel(false, false), 297);
    assert_eq!(duel(true, false), 297);
    // Made whole in between, only what came after counts: 41 + 100.
    assert_eq!(duel(false, true), 141);
}

#[test]
fn blink_teleports_along_the_facing_and_stops_at_walls() {
    let mut world = BoxWorld::floor();
    world.push(
        Vec3::new(150.0, -256.0, 0.0),
        Vec3::new(200.0, 256.0, 200.0),
    );
    let mut zone = zone_with(vec![(Vec3::new(0.0, 0.0, REST_Z), 0.0)]);
    let shade = zone.content.build("shade").unwrap().clone();
    let a = zone.add_player_at(shade, 0, Vec3::new(0.0, 0.0, REST_Z), 0.0);
    // Blink is active slot 2 of the shade (the Thief's slip is the first, BODIES.md
    // 7.5): 256 u, blocked by the wall at x = 150.
    tick(&mut zone, &world, &[(a, active(0.0, 0.0, 2))], 0);
    run(&mut zone, &world, &[(a, input(0.0, 0.0, 0))], 2);
    let x = zone.player(a).unwrap().mover.mv.origin.x;
    assert!(x > 130.0 && x <= 134.0 + 1e-3, "x = {x}");
    let focus = zone.player(a).unwrap().mover.focus;
    assert!(focus < zone.player(a).unwrap().sheet.derived.focus - 2.9);
    // Facing away from the wall, the full distance.
    let mut zone = zone_with(vec![(Vec3::new(0.0, 0.0, REST_Z), 180.0)]);
    let shade = zone.content.build("shade").unwrap().clone();
    let a = zone.add_player_at(shade, 0, Vec3::new(0.0, 0.0, REST_Z), 180.0);
    tick(&mut zone, &world, &[(a, active(180.0, 0.0, 2))], 0);
    run(&mut zone, &world, &[(a, input(180.0, 0.0, 0))], 2);
    let x = zone.player(a).unwrap().mover.mv.origin.x;
    assert!((x + 256.0).abs() < 1.0, "x = {x}");
}

#[test]
fn hammer_staggers_at_the_threshold_then_immunity_holds() {
    // Ironclad hammer (35 stagger, a 64-tick cooldown) into a blade (threshold
    // 40 + 3 * 15 = 85): a blow every 66 ticks, the meter losing 20.6 between blows
    // (STAGGER_DECAY_PER_S 20), is 35, 49.4, 63.8, 78.1, 92.5: five hits.
    let (world, mut zone, ids) = arena_builds(&[
        ("ironclad_hammer", Vec3::new(0.0, 0.0, REST_Z), 0.0),
        ("blade", Vec3::new(55.0, 0.0, REST_Z), 180.0),
    ]);
    let (a, b) = (ids[0], ids[1]);
    let idle = input(180.0, 0.0, 0);
    let mut staggered_at = None;
    for t in 0..400 {
        let btn = if t % 66 == 0 { buttons::PRIMARY } else { 0 };
        // The attacker keeps walking into the target so knockback cannot carry it away.
        tick(
            &mut zone,
            &world,
            &[(a, input(0.0, 1.0, btn)), (b, idle)],
            0,
        );
        if staggered_at.is_none() && zone.player(b).unwrap().mover.statuses.staggered() {
            staggered_at = Some(t);
        }
    }
    let t = staggered_at.expect("staggered");
    assert!(t >= 4 * 66, "needs five hits, staggered at tick {t}");
    let staggers = zone
        .events
        .iter()
        .filter(|e| matches!(e, ZoneEvent::Staggered(id) if *id == b))
        .count();
    assert_eq!(staggers, 1, "immunity after the first stagger");
    assert!(
        hits(&zone, HitKind::Melee) >= 6,
        "{}",
        hits(&zone, HitKind::Melee)
    );
}

#[test]
fn fortify_cuts_frost_but_not_the_hammer() {
    let (world, mut zone, ids) = arena_builds(&[
        ("ironclad_hammer", Vec3::new(0.0, 0.0, REST_Z), 0.0),
        ("ironclad_hammer", Vec3::new(55.0, 0.0, REST_Z), 180.0),
        ("frostweaver", Vec3::new(0.0, 200.0, REST_Z), 270.0),
    ]);
    let (a, b, c) = (ids[0], ids[1], ids[2]);
    let idle = input(180.0, 0.0, 0);
    // b fortifies (active slot 2), then a hammers b and c throws an ice shard at b.
    tick(
        &mut zone,
        &world,
        &[
            (a, input(0.0, 0.0, 0)),
            // The fortify: the ironclad's third active, after the Brute's charge and
            // the bellow (BODIES.md 7.5).
            (b, active(180.0, 0.0, 3)),
            (c, idle),
        ],
        0,
    );
    run(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, 0)), (b, idle), (c, idle)],
        3,
    );
    assert!(zone.player(b).unwrap().mover.statuses.has(Status::Fortify));
    tick(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, buttons::PRIMARY)), (b, idle), (c, idle)],
        0,
    );
    // (The hammer's 300 ms windup, then its knockback carrying b: long enough for b to
    // settle, fortify holding for 5 s.)
    run(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, 0)), (b, idle), (c, idle)],
        60,
    );
    let pb = zone.player(b).unwrap();
    // Hammer 9 x 1.2 (STR 15) x 1.25 (the Brute's melee blow, BODIES.md 7.3) x 0.6
    // (armour 0.40) = 8.1 -> 8, fortify ignored.
    assert_eq!(pb.max_health() - pb.health, 8);
    let before = pb.health;
    // c aims at b where the hammer's knockback left it.
    let to = pb.mover.mv.origin - zone.player(c).unwrap().mover.mv.origin;
    let yaw = to.y.atan2(to.x).to_degrees().rem_euclid(360.0);
    tick(
        &mut zone,
        &world,
        &[
            (a, input(0.0, 0.0, 0)),
            (b, idle),
            (c, input(yaw, 0.0, buttons::PRIMARY)),
        ],
        0,
    );
    run(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, 0)), (b, idle), (c, input(yaw, 0.0, 0))],
        40,
    );
    let pb = zone.player(b).unwrap();
    // Ice shard 5 x 1.4 (INT 20) x 1.25 (water into ground) x 0.8 (ward 0.20) x 0.7
    // (Harden 0.3) = 4.9; x1.25 affinity x1.25 magic (BODIES.md 7.3) = 7.66 -> 8.
    assert_eq!(
        before - pb.health,
        8,
        "{}",
        hits(&zone, HitKind::Projectile)
    );
}

#[test]
fn respec_applies_at_the_next_respawn() {
    let (world, mut zone, ids) = arena_builds(&[
        ("blade", Vec3::new(0.0, 0.0, REST_Z), 0.0),
        ("blade", Vec3::new(50.0, 0.0, REST_Z), 180.0),
    ]);
    let (a, b) = (ids[0], ids[1]);
    let frost = zone.content.build("frostweaver").unwrap().clone();
    // A hundred attribute points where thirty are free.
    let bad = Build {
        attributes: Attributes::flat(25),
        ..frost.clone()
    };
    assert!(zone.request_respec(b, bad).is_err());
    zone.request_respec(b, frost).unwrap();
    assert_eq!(
        zone.player(b).unwrap().sheet.build.frame,
        ArchetypeFrame::Striker
    );
    zone.player_mut(b).unwrap().health = 1;
    run(
        &mut zone,
        &world,
        &[
            (a, input(0.0, 0.0, buttons::PRIMARY)),
            (b, input(180.0, 0.0, 0)),
        ],
        13,
    );
    assert!(!zone.player(b).unwrap().alive);
    for _ in 0..zone.rate.ms_to_ticks(RESPAWN_MS) {
        tick(
            &mut zone,
            &world,
            &[(a, input(0.0, 0.0, 0)), (b, input(180.0, 0.0, 0))],
            0,
        );
    }
    let pb = zone.player(b).unwrap();
    assert!(pb.alive);
    assert_eq!(pb.sheet.build.frame, ArchetypeFrame::Caster);
    assert!(pb.sheet.build.aspects.contains(Element::Water));
    assert_eq!(pb.health, pb.sheet.derived.health);
    assert_eq!(pb.health, 50 + 4 * 5);
    assert_eq!(
        pb.sheet.build.aspects,
        Aspects::two(Element::Water, Element::Air)
    );
}

// ---------- Phase 7: minds, the command stance, aimed areas, zero packets, held respawns ----------

/// A mind-driven body with a preset build at an exact place.
fn add_mind(zone: &mut Zone, name: &str, origin: Vec3, yaw: f32) -> EntityId {
    let build = zone.content.build(name).expect(name).clone();
    let sheet = crate::build::Sheet::new(build, &zone.content, 0);
    zone.add_body(sheet, origin, yaw, Driver::Mind)
}

#[test]
fn a_mind_runs_exactly_one_frame_a_tick_and_never_starves() {
    let (world, mut zone, ids) = arena_builds(&[("blade", Vec3::new(48.0, 0.0, REST_Z), 180.0)]);
    let target = ids[0];
    let mind = add_mind(&mut zone, "blade", Vec3::new(0.0, 0.0, REST_Z), 0.0);
    assert_eq!(zone.player(mind).unwrap().party, mind, "its own party");
    // No frame handed over: the body is not simulated, and that is not starvation.
    zone.step(&world);
    let p = zone.player(mind).unwrap();
    assert_eq!((p.executed_frames, p.starved_ticks), (0, 0));
    // One frame per tick from the first tick, no reserve: the swing lands on time.
    for t in 0..20 {
        let buttons = if t == 0 { buttons::PRIMARY } else { 0 };
        zone.drive(mind, input(0.0, 0.0, buttons));
        tick(&mut zone, &world, &[(target, input(180.0, 0.0, 0))], 0);
    }
    let p = zone.player(mind).unwrap();
    assert_eq!(p.executed_frames, 20);
    assert_eq!(p.last_input_tick, 20);
    assert_eq!(p.starved_ticks, 0);
    assert_eq!(hits(&zone, HitKind::Melee), 1);
    // A client cannot drive a mind's body, and `drive` does nothing for a client's.
    zone.queue_input(mind, 500, input(0.0, 1.0, 0), 0);
    zone.drive(target, input(0.0, 1.0, 0));
    let x = zone.player(mind).unwrap().mover.mv.origin.x;
    zone.step(&world);
    assert_eq!(zone.player(mind).unwrap().mover.mv.origin.x, x);
}

#[test]
fn the_command_stance_roots_the_body_and_standing_up_takes_400_ms() {
    let (world, mut zone, ids) = arena_builds(&[("blade", Vec3::new(0.0, 0.0, REST_Z), 0.0)]);
    let a = ids[0];
    let exit = command_exit_ticks(RATE.dt());
    assert_eq!(exit, 26, "400 ms at 64 Hz");
    // Held with the stick forward and the sword pressed: nothing happens but the stance.
    let held = input(
        0.0,
        1.0,
        buttons::COMMAND | buttons::PRIMARY | buttons::GUARD,
    );
    run(&mut zone, &world, &[(a, held)], 30);
    let p = zone.player(a).unwrap();
    assert!(p.mover.commanding(p.last_input_tick));
    assert!(p.mover.mv.origin.x.abs() < 0.5, "{:?}", p.mover.mv.origin);
    assert!(p.mover.script.is_none());
    assert_eq!(p.mover.guard, GuardState::None);
    assert_eq!(p.anim, anim::COMMAND);
    assert_eq!(hits(&zone, HitKind::Melee), 0);
    // Released: still rooted while standing up...
    let walk = input(0.0, 1.0, 0);
    run(&mut zone, &world, &[(a, walk)], 20);
    let p = zone.player(a).unwrap();
    assert!(p.mover.mv.origin.x.abs() < 0.5, "{:?}", p.mover.mv.origin);
    assert_eq!(p.anim, anim::COMMAND);
    // ...and free a little later.
    run(&mut zone, &world, &[(a, walk)], 40);
    let p = zone.player(a).unwrap();
    assert!(!p.mover.commanding(p.last_input_tick));
    assert!(p.mover.mv.origin.x > 60.0, "{:?}", p.mover.mv.origin);
}

#[test]
fn the_stance_waits_for_a_running_script() {
    let (world, mut zone, ids) = arena_builds(&[("blade", Vec3::new(0.0, 0.0, REST_Z), 0.0)]);
    let a = ids[0];
    // Swing first (the sword's script is 19 ticks), then hold the button: the swing is not
    // cancelled and the body keeps moving until the script is over.
    tick(
        &mut zone,
        &world,
        &[(a, input(0.0, 1.0, buttons::PRIMARY))],
        0,
    );
    run(
        &mut zone,
        &world,
        &[(a, input(0.0, 1.0, buttons::COMMAND))],
        12,
    );
    let p = zone.player(a).unwrap();
    assert!(p.mover.script.is_some());
    assert!(!p.mover.commanding(p.last_input_tick));
    let moving = p.mover.mv.origin.x;
    assert!(moving > 5.0, "{moving}");
    // The stance begins when the script ends; friction then brings the body to rest.
    run(
        &mut zone,
        &world,
        &[(a, input(0.0, 1.0, buttons::COMMAND))],
        70,
    );
    let p = zone.player(a).unwrap();
    assert!(p.mover.commanding(p.last_input_tick));
    let stopped = p.mover.mv.origin.x;
    run(
        &mut zone,
        &world,
        &[(a, input(0.0, 1.0, buttons::COMMAND))],
        30,
    );
    assert!((zone.player(a).unwrap().mover.mv.origin.x - stopped).abs() < 0.5);
}

/// A gift is never a foe's (VOCABULARY.md 5.2): one who is picked, and stands right before the
/// healer, gets nothing of it, and the healer has it at once.
#[test]
fn a_mend_with_a_foe_picked_is_the_healer_s_own() {
    let world = BoxWorld::floor();
    let mut zone = zone_with(Vec::new());
    let mut stands = |name: &str, team, x, yaw| {
        let build = zone.content.build(name).expect(name).clone();
        zone.add_player_at(build, team, Vec3::new(x, 0.0, REST_Z), yaw)
    };
    let healer = stands("mender", 1, 0.0, 0.0);
    let foe = stands("ironclad", 2, 200.0, 180.0);
    let sent = Input {
        target: foe,
        ..input(0.0, 0.0, buttons::SECONDARY)
    };
    tick(&mut zone, &world, &[(healer, sent)], 0);
    run(&mut zone, &world, &[(healer, input(0.0, 0.0, 0))], 40);
    let has = |id| zone.player(id).unwrap().mover.statuses.has(Status::Regen);
    assert!(has(healer) && !has(foe));
    assert_eq!(hits(&zone, HitKind::Projectile), 0);
}

#[test]
fn a_mend_heals_the_mate_it_goes_to_and_is_not_an_attack() {
    let (world, mut zone, ids) = arena_builds(&[
        ("mender", Vec3::new(0.0, 0.0, REST_Z), 0.0),
        ("ironclad", Vec3::new(200.0, 0.0, REST_Z), 180.0),
    ]);
    let (healer, tank) = (ids[0], ids[1]);
    zone.player_mut(tank).unwrap().health -= 60;
    let hurt = zone.player(tank).unwrap().health;
    let full_stamina = zone.player(tank).unwrap().mover.stamina;
    let sent_to = |target| Input {
        target,
        ..input(0.0, 0.0, buttons::SECONDARY)
    };
    // The tank holds its shield wall towards the healer: a zero packet is not blocked.
    let guard = input(180.0, 0.0, buttons::GUARD);
    tick(
        &mut zone,
        &world,
        &[(healer, sent_to(tank)), (tank, guard)],
        0,
    );
    run(
        &mut zone,
        &world,
        &[(healer, input(0.0, 0.0, 0)), (tank, guard)],
        40,
    );
    let p = zone.player(tank).unwrap();
    assert!(p.mover.statuses.has(Status::Regen), "the dart landed");
    assert_eq!(hits(&zone, HitKind::Projectile), 0, "no damage event");
    assert_eq!(p.mover.stamina, full_stamina, "nothing was blocked");
    assert_eq!(p.mover.guard, GuardState::Block, "and nothing interrupted");
    // 5/s in a pulse a second for 8 s, neither shortened nor lengthened by the ironclad's SPR 10
    // (x 1.0): eight or nine pulses depending on where the dart landed in the pulse
    // cycle, all credited to the healer.
    run(
        &mut zone,
        &world,
        &[(healer, input(0.0, 0.0, 0)), (tank, guard)],
        600,
    );
    let healed = zone.player(tank).unwrap().health - hurt;
    assert!(healed == 40 || healed == 45, "healed {healed}");
    let credited: i32 = zone
        .events
        .iter()
        .filter_map(|e| match e {
            ZoneEvent::Healed {
                target,
                source,
                amount,
            } if *target == tank && *source == healer => Some(*amount),
            _ => None,
        })
        .sum();
    assert_eq!(credited, healed);
}

/// Sanctuary as active 1: an area where the body aims (the Elder's skill is Purify since
/// SKILLS.md 3).
fn with_sanctuary(zone: &mut Zone, id: EntityId) {
    let i = zone.content.find("sanctuary").unwrap() as usize;
    let ability = zone.content.abilities[i].ability.clone();
    let kit = &mut zone.player_mut(id).unwrap().sheet.kit;
    let slot = kit.push(ability, false);
    kit.actives[0] = Some(slot);
}

#[test]
fn an_aimed_area_lands_under_the_first_body_or_surface_on_the_view_ray() {
    // At a body: its feet.
    let (world, mut zone, ids) = arena_builds(&[
        ("mender", Vec3::new(0.0, 0.0, REST_Z), 0.0),
        ("blade", Vec3::new(300.0, 0.0, REST_Z), 180.0),
    ]);
    let (healer, ally) = (ids[0], ids[1]);
    with_sanctuary(&mut zone, healer);
    zone.player_mut(ally).unwrap().health -= 25;
    let idle = input(180.0, 0.0, 0);
    tick(
        &mut zone,
        &world,
        &[(healer, active(0.0, 0.0, 1)), (ally, idle)],
        0,
    );
    run(
        &mut zone,
        &world,
        &[(healer, input(0.0, 0.0, 0)), (ally, idle)],
        24,
    );
    assert_eq!(zone.areas().len(), 1);
    let (area, kit) = (&zone.areas()[0], &zone.player(healer).unwrap().sheet.kit);
    assert_eq!(
        (area.source, area.source != 0),
        (kit.abilities[area.ability as usize].id.0, true)
    );
    let o = area.origin;
    assert!(
        (o - Vec3::new(300.0, 0.0, 0.0)).length() < 1.0,
        "under the ally: {o:?}"
    );
    // It heals who stands in it, 4/s while they stay (Healing Spring, SKILLS.md 4).
    run(
        &mut zone,
        &world,
        &[(healer, input(0.0, 0.0, 0)), (ally, idle)],
        130,
    );
    let healed = zone.player(ally).unwrap().health - (zone.player(ally).unwrap().max_health() - 25);
    assert!((8..=12).contains(&healed), "healed {healed} in two seconds");

    // At the floor: where the ray meets it. Into the sky: the point at the range, dropped.
    for (pitch, expect_x) in [
        (30.0f32, 46.0 / 30.0f32.to_radians().tan()),
        (-45.0, 353.55),
    ] {
        let (world, mut zone, ids) = arena_builds(&[("mender", Vec3::new(0.0, 0.0, REST_Z), 0.0)]);
        let a = ids[0];
        with_sanctuary(&mut zone, a);
        let aim = |ability: u8| Input {
            pitch,
            ability,
            ..input(0.0, 0.0, 0)
        };
        tick(&mut zone, &world, &[(a, aim(1))], 0);
        run(&mut zone, &world, &[(a, aim(0))], 24);
        assert_eq!(zone.areas().len(), 1, "pitch {pitch}");
        let o = zone.areas()[0].origin;
        assert!(
            (o.x - expect_x).abs() < 6.0 && o.y.abs() < 0.1 && o.z.abs() < 0.5,
            "pitch {pitch}: {o:?}, expected x {expect_x}"
        );
    }
}

/// A boss drawn larger is hit as large (CONTENT.md 3.2): its capsule and the rewind's are
/// its frame's times its `scale` about its feet; nobody else's changes, and no creature
/// that is no boss may have one.
#[test]
fn a_boss_is_hit_as_large_as_it_is_drawn() {
    let (_world, mut zone, ids) = arena_builds(&[("blade", Vec3::new(260.0, 0.0, REST_Z), 180.0)]);
    let (_, def) = zone
        .content
        .creature("warden")
        .expect("the fixture's Warden");
    let mut def = def.clone();
    def.scale = 1.0;
    let plain = crate::build::Sheet::creature(&def, &zone.content, crate::sim::TEAM_WILD);
    def.scale = 1.3;
    let large = crate::build::Sheet::creature(&def, &zone.content, crate::sim::TEAM_WILD);
    assert_eq!((plain.derived.scale, large.derived.scale), (1.0, 1.3));
    let a = zone.add_body(plain, Vec3::new(0.0, 0.0, REST_Z), 0.0, Driver::Mind);
    let b = zone.add_body(large, Vec3::new(0.0, 200.0, REST_Z), 0.0, Driver::Mind);
    let (a, b) = (
        zone.player(a).unwrap().capsule(),
        zone.player(b).unwrap().capsule(),
    );
    let (radius, height) = crate::vocab::ArchetypeFrame::Colossus.capsule();
    assert!((a.radius - radius).abs() < 1e-4 && (b.radius - radius * 1.3).abs() < 1e-4);
    let top = |c: &crate::geom::Capsule| c.b.z + c.radius - (c.a.z - c.radius);
    assert!((top(&a) - height).abs() < 1e-3 && (top(&b) - height * 1.3).abs() < 1e-3);
    // The feet are where they were: on the floor.
    assert!(((a.a.z - a.radius) - (b.a.z - b.radius)).abs() < 1e-3);
    // A player's is its frame's.
    assert_eq!(zone.player(ids[0]).unwrap().sheet.derived.scale, 1.0);
    // Only a boss.
    let mut pack = zone.content.clone();
    let i = pack
        .creatures
        .iter()
        .position(|c| !c.boss)
        .expect("a creature that is no boss");
    pack.creatures[i].scale = 1.3;
    let refused = pack
        .validate(RATE)
        .expect_err("a larger creature that is no boss");
    assert!(
        refused.to_string().contains("only a boss is larger"),
        "{refused}"
    );
}

#[test]
fn a_quake_is_a_telegraph_you_can_walk_out_of() {
    for stays in [true, false] {
        let (world, mut zone, ids) =
            arena_builds(&[("blade", Vec3::new(260.0, 0.0, REST_Z), 180.0)]);
        let victim = ids[0];
        let (_, def) = zone
            .content
            .creature("warden")
            .expect("the fixture's Warden");
        let sheet = crate::build::Sheet::creature(def, &zone.content, crate::sim::TEAM_WILD);
        assert_eq!(sheet.derived.health, 1500);
        let warden = zone.add_body(sheet, Vec3::new(0.0, 0.0, REST_Z), 0.0, Driver::Mind);
        zone.set_party(warden, 0);
        zone.set_hold(warden, true);
        // Quake is the Warden's first active: a 300 ms cast, then a circle under what it
        // looks at, breaking 1,300 ms later.
        let away = if stays { 0.0 } else { -1.0 };
        for t in 0..130 {
            zone.drive(
                warden,
                if t == 0 {
                    active(0.0, 0.0, 1)
                } else {
                    input(0.0, 0.0, 0)
                },
            );
            // The victim faces the Warden; walking backwards takes it out of the circle.
            tick(&mut zone, &world, &[(victim, input(180.0, away, 0))], 0);
            if t == 40 {
                assert_eq!(
                    zone.areas().len(),
                    1,
                    "the circle is an entity before it breaks"
                );
                // Under the victim as it stood when the cast finished (it has walked about
                // 85 u by then if it is leaving); the circle does not follow it afterwards.
                let o = zone.areas()[0].origin;
                let expect = if stays { 260.0 } else { 345.0 };
                assert!((o.x - expect).abs() < 12.0 && o.z.abs() < 0.5, "{o:?}");
                assert_eq!(hits(&zone, HitKind::Area), 0);
            }
        }
        let p = zone.player(victim).unwrap();
        if stays {
            // 7 ground x 1.16 (INT 14) x 2 (the Warden's might) x 1 (Ground into Water)
            // x 0.9 (ward 0.10) = 14.6 -> 15.
            assert_eq!(p.max_health() - p.health, 15);
        } else {
            assert_eq!(p.health, p.max_health(), "at {:?}", p.mover.mv.origin);
        }
        assert!(zone.areas().is_empty());
        // The Warden's own quake never touches it.
        let w = zone.player(warden).unwrap();
        assert_eq!(w.health, w.max_health());
    }
}

#[test]
fn a_held_body_stays_down_until_it_is_revived_or_released() {
    let (world, mut zone, ids) = arena_builds(&[
        ("blade", Vec3::new(0.0, 0.0, REST_Z), 0.0),
        ("blade", Vec3::new(50.0, 0.0, REST_Z), 180.0),
    ]);
    let (a, b) = (ids[0], ids[1]);
    zone.set_hold(b, true);
    zone.player_mut(b).unwrap().health = 1;
    let idle = input(180.0, 0.0, 0);
    run(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, buttons::PRIMARY)), (b, idle)],
        13,
    );
    assert!(!zone.player(b).unwrap().alive);
    let wait = zone.rate.ms_to_ticks(RESPAWN_MS) as usize + 20;
    run(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, 0)), (b, idle)],
        wait,
    );
    assert!(!zone.player(b).unwrap().alive, "held: no timed respawn");
    // Revived where its holder says, with full pools, and the event says so.
    zone.events.clear();
    zone.revive(b, Vec3::new(400.0, 0.0, REST_Z), 90.0, false);
    let p = zone.player(b).unwrap();
    assert!(p.alive && p.health == p.max_health());
    assert_eq!(p.mover.mv.origin, Vec3::new(400.0, 0.0, REST_Z));
    assert!(zone.events.contains(&ZoneEvent::Respawned(b)));
    // Released while dead: the timed respawn runs from the release.
    zone.player_mut(b).unwrap().health = 0;
    zone.player_mut(b).unwrap().alive = false;
    zone.set_hold(b, false);
    run(&mut zone, &world, &[(a, input(0.0, 0.0, 0)), (b, idle)], 20);
    assert!(!zone.player(b).unwrap().alive);
    run(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, 0)), (b, idle)],
        wait,
    );
    assert!(zone.player(b).unwrap().alive);
}

#[test]
fn a_spot_near_somebody_is_free_and_on_the_ground() {
    let (mut world, zone, ids) = arena_builds(&[("blade", Vec3::new(0.0, 0.0, REST_Z), 0.0)]);
    let a = ids[0];
    let at = zone.player(a).unwrap().mover.mv.origin;
    let spot = zone.spot_near(&world, at, Hull::Player);
    let me = zone.player(a).unwrap().aabb();
    assert!(!Aabb::around(spot, Hull::Player).overlaps(&me), "{spot:?}");
    assert!((spot - at).truncate().length() <= 160.5);
    assert!((spot.z - REST_Z).abs() < 0.1, "on the floor: {spot:?}");
    // A wall right beside: the spot is never behind it.
    world.push(Vec3::new(30.0, -400.0, 0.0), Vec3::new(40.0, 400.0, 200.0));
    for _ in 0..4 {
        let spot = zone.spot_near(&world, at, Hull::Player);
        assert!(spot.x < 30.0 - 16.0 + 0.1, "{spot:?}");
    }
}

/// ITEMS.md 3: what a body wears moves the damage it deals and takes, type by type, from
/// the moment the zone is told; a bolt keeps the edge it was loosed with; the pulses of a
/// status take none; a body in nothing is hit as before.
#[test]
fn a_heavy_blow_costs_a_blocker_twice_and_stands_through_a_stagger() {
    use crate::vocab::{ApplyStatus, Guard, StackRule, StatusTarget, Verb};
    // The attacker swings a hammer, heavy or not; the blocker holds a shield wall.
    let fight = |heavy: bool| {
        let pack = test_content::pack(RATE);
        let hammer = pack.find("hammer").unwrap();
        let wall = pack.find("shield_wall").unwrap();
        let attacker = Build {
            primary: hammer,
            ..phase2_build(&pack)
        };
        let blocker = Build {
            guard: Some(wall),
            ..phase2_build(&pack)
        };
        let (world, mut zone, ids) = arena_with(vec![
            (attacker, Vec3::new(0.0, 0.0, REST_Z), 0.0),
            (blocker, Vec3::new(48.0, 0.0, REST_Z), 180.0),
        ]);
        let mut pack = zone.content.clone();
        pack.abilities[hammer as usize].ability.heavy = heavy;
        zone.retune(pack);
        (world, zone, ids[0], ids[1])
    };
    let per_hit = |zone: &Zone, b: EntityId| {
        let p = zone.player(b).unwrap();
        let g = p.sheet.kit.guard.unwrap();
        p.sheet.kit.abilities[g as usize]
            .steps
            .iter()
            .find_map(|s| match &s.verb {
                Verb::Guard(Guard::Block(blk)) => Some(blk.stamina_per_hit as f32),
                _ => None,
            })
            .unwrap()
    };
    // Blocked: a plain blow costs the guard's stamina, a heavy one twice that.
    let blocked = |heavy: bool| {
        let (world, mut zone, a, b) = fight(heavy);
        let full = zone.player(b).unwrap().mover.stamina;
        run(
            &mut zone,
            &world,
            &[
                (a, input(0.0, 0.0, buttons::PRIMARY)),
                (b, input(180.0, 0.0, buttons::GUARD)),
            ],
            2,
        );
        let raised = zone.player(b).unwrap().mover.stamina;
        run(
            &mut zone,
            &world,
            &[
                (a, input(0.0, 0.0, 0)),
                (b, input(180.0, 0.0, buttons::GUARD)),
            ],
            40,
        );
        let after = zone.player(b).unwrap().mover.stamina;
        let p = zone.player(b).unwrap();
        assert!(
            p.health < 90,
            "the blow landed through the wall for something"
        );
        (full, raised, raised - after, per_hit(&zone, b))
    };
    let (_, _, plain, per) = blocked(false);
    let (_, _, heavy, _) = blocked(true);
    assert!((plain - per).abs() < 0.01, "plain: {plain} of {per}");
    assert!((heavy - 2.0 * per).abs() < 0.01, "heavy: {heavy} of {per}");

    // Staggered in the windup: a plain swing stops, a heavy one lands all the same.
    let staggered = |heavy: bool| {
        let (world, mut zone, a, b) = fight(heavy);
        run(
            &mut zone,
            &world,
            &[
                (a, input(0.0, 0.0, buttons::PRIMARY)),
                (b, input(180.0, 0.0, 0)),
            ],
            1,
        );
        run(
            &mut zone,
            &world,
            &[(a, input(0.0, 0.0, 0)), (b, input(180.0, 0.0, 0))],
            4,
        );
        assert!(zone.player(a).unwrap().mover.script.is_some(), "swinging");
        zone.apply_status(
            a,
            b,
            &ApplyStatus {
                status: Status::Stagger,
                duration: 40,
                magnitude: 1.0,
                max_stacks: 1,
                stacking: StackRule::Refresh,
                target: StatusTarget::Hit,
                dispellable: false,
            },
        );
        let kept = zone.player(a).unwrap().mover.script.is_some();
        run(
            &mut zone,
            &world,
            &[(a, input(0.0, 0.0, 0)), (b, input(180.0, 0.0, 0))],
            40,
        );
        (kept, 90 - zone.player(b).unwrap().health)
    };
    assert_eq!(staggered(false), (false, 0), "a plain swing is stopped");
    let (kept, dealt) = staggered(true);
    assert!(
        kept && dealt > 0,
        "a heavy swing lands: kept {kept}, dealt {dealt}"
    );
}

#[test]
fn an_arrow_is_spent_a_shot_and_none_means_no_shot() {
    let pack = test_content::pack(RATE);
    let bow = pack.find("crossbow").unwrap();
    let (world, mut zone, ids) = arena_with(vec![(
        bolt_build(&pack, "crossbow"),
        Vec3::new(0.0, 0.0, REST_Z),
        0.0,
    )]);
    let a = ids[0];
    let mut pack = zone.content.clone();
    pack.abilities[bow as usize].ability.ammo = "arrow".into();
    zone.retune(pack);
    // Two arrows carried: the reserve is two, as a firearm's would be.
    zone.set_stacks(a, &[("arrow".to_string(), 2, None)], &[]);
    assert_eq!(zone.player(a).unwrap().mover.guns[0].reserve, 2);
    let shoot = |zone: &mut Zone| {
        run(zone, &world, &[(a, input(0.0, 0.0, buttons::PRIMARY))], 2);
        let started = zone.player(a).unwrap().mover.script.is_some();
        // Past the shot and the cooldown.
        run(zone, &world, &[(a, input(0.0, 0.0, 0))], 130);
        started
    };
    assert!(shoot(&mut zone));
    assert_eq!(zone.player(a).unwrap().mover.guns[0].reserve, 1);
    assert!(shoot(&mut zone));
    assert_eq!(zone.player(a).unwrap().mover.guns[0].reserve, 0);
    assert_eq!(zone.projectiles().len() + 2, 2 + zone.projectiles().len());
    // The quiver empty: the bow does not loose, and nothing is spent.
    assert!(!shoot(&mut zone), "no arrow, no shot");
    assert_eq!(zone.player(a).unwrap().mover.guns[0].reserve, 0);
}

#[test]
fn a_catalyst_burns_a_landing_blow_and_the_wards_move_the_burn_s_length() {
    use crate::matrix::{Element, Gear, OnHit};
    use crate::vocab::{ApplyStatus, StackRule, StatusTarget};
    let fire = Element::Fire.slot();
    let ember = |chance: u8| Gear {
        on_hit: Some(OnHit {
            status: Status::Burn,
            chance,
            duration_ms: 2000,
            magnitude_pm: 3000,
        }),
        ..Gear::NONE
    };
    // A sword with an ember catalyst at a chance of 100: the blow burns; at 0 it never
    // does. (The zone's die decides between; the content says one in five.)
    let swing = |attacker: Gear| {
        let (world, mut zone, ids) = arena(&[
            (Vec3::new(0.0, 0.0, REST_Z), 0.0),
            (Vec3::new(48.0, 0.0, REST_Z), 180.0),
        ]);
        let (a, b) = (ids[0], ids[1]);
        zone.set_gear(a, attacker);
        run(
            &mut zone,
            &world,
            &[
                (a, input(0.0, 0.0, buttons::PRIMARY)),
                (b, input(180.0, 0.0, 0)),
            ],
            13,
        );
        let p = zone.player(b).unwrap();
        (
            90 - p.health,
            p.mover.statuses.has(Status::Burn),
            p.mover.statuses.magnitude(Status::Burn),
        )
    };
    assert_eq!(swing(Gear::NONE), (5, false, 0.0));
    assert_eq!(swing(ember(0)), (5, false, 0.0));
    let (dealt, burning, magnitude) = swing(ember(100));
    assert!(dealt >= 5 && burning, "{dealt} dealt, burning {burning}");
    assert!((magnitude - 3.0).abs() < 1e-6, "{magnitude}");

    // The wards (GEAR.md 6): the source's gems lengthen its element's status, the target's
    // catalysts and gems shorten it; a status of no element is moved by neither.
    let (_, mut zone, ids) = arena(&[
        (Vec3::new(0.0, 0.0, REST_Z), 0.0),
        (Vec3::new(48.0, 0.0, REST_Z), 180.0),
    ]);
    let (a, b) = (ids[0], ids[1]);
    let verb = |status: Status| ApplyStatus {
        status,
        duration: 400,
        magnitude: 1.0,
        max_stacks: 1,
        stacking: StackRule::Refresh,
        target: StatusTarget::Hit,
        dispellable: true,
    };
    let left = |zone: &Zone, status: Status| {
        let p = zone.player(b).unwrap();
        let slot = p.mover.statuses.get(status).expect("applied");
        crate::sim::tick_delta(slot.until, p.last_input_tick)
    };
    zone.apply_status(b, a, &verb(Status::Burn));
    let plain = left(&zone, Status::Burn);
    assert!(plain > 0);
    let mut gems = Gear::NONE;
    gems.status_dealt[fire] = 200;
    zone.set_gear(a, gems);
    zone.apply_status(b, a, &verb(Status::Burn));
    assert_eq!(
        left(&zone, Status::Burn),
        plain * 2,
        "the sword's gems: twice as long"
    );
    let mut warded = Gear::NONE;
    warded.status_taken[fire] = 50;
    zone.set_gear(b, warded);
    zone.apply_status(b, a, &verb(Status::Burn));
    assert_eq!(
        left(&zone, Status::Burn),
        plain,
        "the robe's ward: half of that"
    );
    zone.set_gear(a, Gear::NONE);
    zone.apply_status(b, a, &verb(Status::Burn));
    assert_eq!(left(&zone, Status::Burn), plain / 2, "the ward alone: half");
    // A slow is Ground's, not Fire's: the fire ward leaves it alone.
    zone.apply_status(b, a, &verb(Status::Slow));
    assert_eq!(left(&zone, Status::Slow), plain);
}

#[test]
fn worn_gear_moves_damage_by_its_own_type_and_at_once() {
    use crate::matrix::Gear;
    let swing = |attacker: Gear, defender: Gear| {
        let (world, mut zone, ids) = arena(&[
            (Vec3::new(0.0, 0.0, REST_Z), 0.0),
            (Vec3::new(48.0, 0.0, REST_Z), 180.0),
        ]);
        let (a, b) = (ids[0], ids[1]);
        zone.set_gear(a, attacker);
        zone.set_gear(b, defender);
        assert!(!zone.player(a).unwrap().fought_within(zone.tick, 640));
        run(
            &mut zone,
            &world,
            &[
                (a, input(0.0, 0.0, buttons::PRIMARY)),
                (b, input(180.0, 0.0, 0)),
            ],
            13,
        );
        // Both are in a fight now, and not for ever.
        for id in [a, b] {
            let p = zone.player(id).unwrap();
            assert!(p.fought_within(zone.tick, 640));
            assert!(!p.fought_within(zone.tick.wrapping_add(641), 640));
        }
        90 - zone.player(b).unwrap().health
    };
    let slash = DamageType::Slash as usize;
    let mut sword = Gear::NONE;
    sword.dealt[slash] = 220;
    let mut cuirass = Gear::NONE;
    cuirass.taken[slash] = 220;
    // 6 slash x 0.80 (armour) = 5 in nothing (the test above); 220 per mille against
    // `Gear::SCALE` 1100 (MATRIX.md 19) is a factor of 1.2.
    assert_eq!(swing(Gear::NONE, Gear::NONE), 5);
    assert_eq!(swing(sword, Gear::NONE), 6, "5 x 1.2");
    assert_eq!(swing(Gear::NONE, cuirass), 4, "5 / 1.2");
    assert_eq!(swing(sword, cuirass), 5, "a wash");
    // An edge on another type is no edge on this one.
    let mut frost = Gear::NONE;
    frost.dealt[DamageType::Water as usize] = 250;
    frost.taken[DamageType::Water as usize] = 250;
    assert_eq!(swing(frost, frost), 5);
    // What a zone is told is kept within the cap.
    let mut wild = Gear::NONE;
    wild.dealt[slash] = 60_000;
    assert_eq!(swing(wild, Gear::NONE), 6, "5 x 1.227 (the cap), not x 55");

    // A bolt in flight keeps the edge it was loosed with: the weapon is taken off while it
    // flies, and it lands as it left.
    let bolt = |edge: u16, take_off: bool| {
        let pack = test_content::pack(RATE);
        let (world, mut zone, ids) = arena_with(vec![
            (
                bolt_build(&pack, "crossbow"),
                Vec3::new(0.0, 0.0, REST_Z),
                0.0,
            ),
            (phase2_build(&pack), Vec3::new(600.0, 0.0, REST_Z), 180.0),
        ]);
        let (a, b) = (ids[0], ids[1]);
        let mut crossbow = Gear::NONE;
        crossbow.dealt[DamageType::Pierce as usize] = edge;
        zone.set_gear(a, crossbow);
        let idle = input(180.0, 0.0, 0);
        for _ in 0..40 {
            tick(
                &mut zone,
                &world,
                &[(a, input(0.0, 0.0, buttons::PRIMARY)), (b, idle)],
                0,
            );
            if !zone.projectiles().is_empty() {
                break;
            }
        }
        assert!(!zone.projectiles().is_empty(), "the bolt is in the air");
        if take_off {
            zone.set_gear(a, Gear::NONE);
        }
        run(&mut zone, &world, &[(a, input(0.0, 0.0, 0)), (b, idle)], 40);
        assert_eq!(hits(&zone, HitKind::Projectile), 1);
        90 - zone.player(b).unwrap().health
    };
    assert_eq!(bolt(250, true), bolt(250, false));
    assert!(bolt(250, false) > bolt(0, false));

    // The pulses of a status take no gear on either side: a pulse is a point or two, and
    // a factor on that would be a step of a third, not an edge of an eighth. The bolt of
    // flame that set the burn is moved; the burn is the same, with the best of everything
    // or with nothing. (At the content's burn a pulse is 3 points whatever is done to it;
    // the test below this one burns hard enough to tell.)
    let burn = |attacker: Gear, defender: Gear| {
        let pack = test_content::pack(RATE);
        let shade = pack.build("shade").unwrap().clone();
        let (world, mut zone, ids) = arena_with(vec![
            (
                bolt_build(&pack, "firebolt"),
                Vec3::new(0.0, 0.0, REST_Z),
                0.0,
            ),
            (shade, Vec3::new(200.0, 0.0, REST_Z), 180.0),
        ]);
        let (a, b) = (ids[0], ids[1]);
        zone.set_gear(a, attacker);
        zone.set_gear(b, defender);
        let idle = input(180.0, 0.0, 0);
        tick(
            &mut zone,
            &world,
            &[(a, input(0.0, 0.0, buttons::PRIMARY)), (b, idle)],
            0,
        );
        run(
            &mut zone,
            &world,
            &[(a, input(0.0, 0.0, 0)), (b, idle)],
            160,
        );
        let sum = |kind: HitKind| -> i32 {
            zone.events
                .iter()
                .filter_map(|e| match e {
                    ZoneEvent::Hit {
                        kind: k, amount, ..
                    } if *k == kind => Some(*amount),
                    _ => None,
                })
                .sum()
        };
        (sum(HitKind::Projectile), sum(HitKind::Dot))
    };
    let mut flame = Gear::NONE;
    flame.dealt[DamageType::Fire as usize] = 250;
    let mut ward = Gear::NONE;
    ward.taken[DamageType::Fire as usize] = 250;
    let (bolt_plain, burn_plain) = burn(Gear::NONE, Gear::NONE);
    let (bolt_armed, burn_armed) = burn(flame, Gear::NONE);
    let (bolt_warded, burn_warded) = burn(Gear::NONE, ward);
    assert!(burn_plain > 0 && bolt_plain > 0);
    assert!(bolt_armed > bolt_plain && bolt_warded < bolt_plain);
    assert_eq!((burn_armed, burn_warded), (burn_plain, burn_plain));

    // What is worn stays through a death, a respawn and a change of build.
    let (world, mut zone, ids) = arena(&[
        (Vec3::new(0.0, 0.0, REST_Z), 0.0),
        (Vec3::new(48.0, 0.0, REST_Z), 180.0),
    ]);
    let (a, b) = (ids[0], ids[1]);
    zone.set_gear(b, cuirass);
    zone.request_respec(b, zone.content.build("blade").unwrap().clone())
        .unwrap();
    zone.player_mut(b).unwrap().health = 1;
    let wait = zone.rate.ms_to_ticks(RESPAWN_MS) as usize + 40;
    run(
        &mut zone,
        &world,
        &[
            (a, input(0.0, 0.0, buttons::PRIMARY)),
            (b, input(180.0, 0.0, 0)),
        ],
        13,
    );
    assert!(!zone.player(b).unwrap().alive);
    run(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, 0)), (b, input(180.0, 0.0, 0))],
        wait,
    );
    let p = zone.player(b).unwrap();
    assert!(p.alive && p.gear == cuirass, "{:?}", p.gear);
}

/// ITEMS.md 3.1 and 5, where a blow is made of several moments: the edge is taken when the
/// blow is made, by the body that makes it; a status burns the same whatever is worn; and
/// a fight is dealing or taking damage, nothing else.
#[test]
fn gear_is_taken_when_a_blow_is_made_and_a_fight_is_damage() {
    use crate::matrix::Gear;
    use crate::vocab::{ApplyStatus, StackRule, StatusTarget};
    let slash = DamageType::Slash as usize;
    let mut sword = Gear::NONE;
    sword.dealt[slash] = 220;

    // A swing: the sword that was on when the arm went back is the sword that lands,
    // whatever happens to it in the windup; and one put on in the windup lands as nothing.
    let swing = |before: Gear, during: Gear| {
        let (world, mut zone, ids) = arena(&[
            (Vec3::new(0.0, 0.0, REST_Z), 0.0),
            (Vec3::new(48.0, 0.0, REST_Z), 180.0),
        ]);
        let (a, b) = (ids[0], ids[1]);
        zone.set_gear(a, before);
        let idle = input(180.0, 0.0, 0);
        tick(
            &mut zone,
            &world,
            &[(a, input(0.0, 0.0, buttons::PRIMARY)), (b, idle)],
            0,
        );
        tick(
            &mut zone,
            &world,
            &[(a, input(0.0, 0.0, buttons::PRIMARY)), (b, idle)],
            0,
        );
        assert_eq!(hits(&zone, HitKind::Melee), 0, "still in the windup");
        zone.set_gear(a, during);
        run(&mut zone, &world, &[(a, input(0.0, 0.0, 0)), (b, idle)], 12);
        90 - zone.player(b).unwrap().health
    };
    assert_eq!(swing(sword, Gear::NONE), 6, "taken off in the windup");
    assert_eq!(swing(Gear::NONE, sword), 5, "put on in the windup");

    // An area: the caster's edge on the area's kind, the edge of whoever stands in it.
    let stomp = |caster: Gear, target: Gear| {
        let pack = test_content::pack(RATE);
        let (world, mut zone, ids) = arena_with(vec![
            (stomping_ironclad(&pack), Vec3::new(0.0, 0.0, REST_Z), 0.0),
            (
                pack.build("blade").unwrap().clone(),
                Vec3::new(100.0, 0.0, REST_Z),
                180.0,
            ),
        ]);
        let (a, b) = (ids[0], ids[1]);
        zone.set_gear(a, caster);
        zone.set_gear(b, target);
        let idle = input(180.0, 0.0, 0);
        tick(
            &mut zone,
            &world,
            &[(a, input(0.0, 0.0, buttons::SECONDARY)), (b, idle)],
            0,
        );
        run(&mut zone, &world, &[(a, input(0.0, 0.0, 0)), (b, idle)], 28);
        let pb = zone.player(b).unwrap();
        pb.max_health() - pb.health
    };
    let stone = DamageType::Ground as usize;
    let (mut hammer, mut robe) = (Gear::NONE, Gear::NONE);
    hammer.dealt[stone] = 250;
    robe.taken[stone] = 250;
    // 7.2 x 0.9375 unrounded (the stomp test above): the Brute's Ground affinity x1.25
    // and the melee group's x0.75 on a spell (BODIES.md 7.3): 6.75.
    assert_eq!(stomp(Gear::NONE, Gear::NONE), 7);
    assert_eq!(stomp(hammer, Gear::NONE), 8, "6.75 x 1.227 = 8.3");
    assert_eq!(stomp(Gear::NONE, robe), 6, "6.75 / 1.227 = 5.5");
    assert_eq!(
        stomp(sword, Gear::NONE),
        7,
        "a sword's edge is not a stomp's"
    );

    // A riposte is the parrier's blow: the parrier's sword counts, the attacker's does not.
    let riposte = |attacker: Gear, parrier: Gear| {
        let (world, mut zone, ids) = arena_builds(&[
            ("blade", Vec3::new(0.0, 0.0, REST_Z), 0.0),
            ("blade", Vec3::new(50.0, 0.0, REST_Z), 180.0),
        ]);
        let (a, b) = (ids[0], ids[1]);
        zone.set_gear(a, attacker);
        zone.set_gear(b, parrier);
        let (rest_a, rest_b) = (input(0.0, 0.0, 0), input(180.0, 0.0, 0));
        tick(
            &mut zone,
            &world,
            &[(a, input(0.0, 0.0, buttons::PRIMARY)), (b, rest_b)],
            0,
        );
        run(&mut zone, &world, &[(a, rest_a), (b, rest_b)], 2);
        tick(
            &mut zone,
            &world,
            &[(a, rest_a), (b, input(180.0, 0.0, buttons::GUARD))],
            0,
        );
        // The blow was parried: nobody was hurt, and nobody is in a fight for it.
        run(&mut zone, &world, &[(a, rest_a), (b, rest_b)], 3);
        if zone
            .events
            .iter()
            .any(|e| matches!(e, ZoneEvent::Parried { .. }))
            && hits(&zone, HitKind::Melee) == 0
        {
            for id in [a, b] {
                assert!(!zone.player(id).unwrap().fought_within(zone.tick, 640));
            }
        }
        run(&mut zone, &world, &[(a, rest_a), (b, rest_b)], 12);
        assert!(
            zone.events
                .iter()
                .any(|e| matches!(e, ZoneEvent::Parried { .. }))
        );
        let pa = zone.player(a).unwrap();
        pa.max_health() - pa.health
    };
    let plain = riposte(Gear::NONE, Gear::NONE);
    assert!(plain > 1, "{plain}");
    assert_eq!(
        riposte(sword, Gear::NONE),
        plain,
        "the attacker's own sword"
    );
    let armed = riposte(Gear::NONE, sword);
    assert!(
        armed > plain && armed as f32 <= plain as f32 * 1.2 + 1.0,
        "{plain} then {armed}"
    );

    // A status burns the same with the best of everything and with nothing: a burn hard
    // enough that an eighth more or less would show in its first pulse.
    let burn = |attacker: Gear, defender: Gear| {
        let (world, mut zone, ids) = arena_builds(&[
            ("blade", Vec3::new(0.0, 0.0, REST_Z), 0.0),
            ("shade", Vec3::new(200.0, 0.0, REST_Z), 180.0),
        ]);
        let (a, b) = (ids[0], ids[1]);
        zone.set_gear(a, attacker);
        zone.set_gear(b, defender);
        let hard = ApplyStatus {
            status: Status::Burn,
            duration: zone.rate.ms_to_ticks(3000),
            magnitude: 16.0,
            max_stacks: 1,
            stacking: StackRule::Refresh,
            target: StatusTarget::Hit,
            dispellable: false,
        };
        zone.apply_status(b, a, &hard);
        let idle = input(180.0, 0.0, 0);
        run(&mut zone, &world, &[(a, input(0.0, 0.0, 0)), (b, idle)], 70);
        // The burn's pulses are the fight: both are in it, though no blow was struck.
        for id in [a, b] {
            assert!(zone.player(id).unwrap().fought_within(zone.tick, 640));
        }
        zone.events
            .iter()
            .find_map(|e| match e {
                ZoneEvent::Hit {
                    kind: HitKind::Dot,
                    amount,
                    ..
                } => Some(*amount),
                _ => None,
            })
            .expect("a pulse")
    };
    let flame = DamageType::Fire as usize;
    let (mut staff, mut ward) = (Gear::NONE, Gear::NONE);
    staff.dealt[flame] = 250;
    ward.taken[flame] = 250;
    let pulse = burn(Gear::NONE, Gear::NONE);
    assert!(pulse >= 12, "a pulse an eighth would move: {pulse}");
    assert_eq!(burn(staff, Gear::NONE), pulse);
    assert_eq!(burn(Gear::NONE, ward), pulse);
    assert_eq!(burn(staff, ward), pulse);

    // The fight lock's edges: in a fight for exactly as many ticks as it is long, across
    // the counter's wrap, and never before the first blow.
    let (_, mut zone, ids) = arena(&[(Vec3::new(0.0, 0.0, REST_Z), 0.0)]);
    let a = ids[0];
    assert!(!zone.player(a).unwrap().fought_within(0, u32::MAX));
    zone.player_mut(a).unwrap().fought_at = Some(1000);
    let p = zone.player(a).unwrap();
    assert!(p.fought_within(1000, 640) && p.fought_within(1639, 640));
    assert!(!p.fought_within(1640, 640));
    zone.player_mut(a).unwrap().fought_at = Some(u32::MAX - 2);
    let p = zone.player(a).unwrap();
    assert!(p.fought_within(5, 640) && !p.fought_within(640, 640));

    // Healing is not a fight: a mend dart marks neither the mender nor the mended.
    let (world, mut zone, ids) = arena_builds(&[
        ("mender", Vec3::new(0.0, 0.0, REST_Z), 0.0),
        ("ironclad", Vec3::new(200.0, 0.0, REST_Z), 180.0),
    ]);
    let (healer, tank) = (ids[0], ids[1]);
    zone.player_mut(tank).unwrap().health -= 60;
    let hurt = zone.player(tank).unwrap().health;
    let idle = input(180.0, 0.0, 0);
    let sent = Input {
        target: tank,
        ..input(0.0, 0.0, buttons::SECONDARY)
    };
    tick(&mut zone, &world, &[(healer, sent), (tank, idle)], 0);
    run(
        &mut zone,
        &world,
        &[(healer, input(0.0, 0.0, 0)), (tank, idle)],
        80,
    );
    assert!(zone.player(tank).unwrap().health > hurt, "it healed");
    for id in [healer, tank] {
        assert!(!zone.player(id).unwrap().fought_within(zone.tick, 640));
    }
}

/// A status pulses four times a second at any tick rate: a burn of 20 a second does 20 in
/// a second at 64 Hz and at 20 Hz alike (it did 6 at 20 Hz while the interval was a count
/// of 64 Hz ticks).
#[test]
fn a_status_pulses_once_a_second_at_any_rate() {
    use crate::vocab::{ApplyStatus, StackRule, StatusTarget};
    for hz in [64u32, 20] {
        let rate = TickRate::new(hz);
        let world = BoxWorld::floor();
        let spawns = [(0.0f32, 0.0f32), (200.0, 180.0)]
            .iter()
            .map(|&(x, yaw)| Spawn {
                origin: Vec3::new(x, 0.0, REST_Z),
                yaw,
                team: 0,
            })
            .collect();
        let mut zone = Zone::new(rate, 7, spawns, test_content::pack(rate));
        let build = zone.content.build("blade").unwrap().clone();
        let a = zone.add_player_at(build.clone(), 0, Vec3::new(0.0, 0.0, REST_Z), 0.0);
        let b = zone.add_player_at(build, 0, Vec3::new(200.0, 0.0, REST_Z), 180.0);
        let burn = ApplyStatus {
            status: Status::Burn,
            duration: rate.ms_to_ticks(10_000),
            magnitude: 4.0,
            max_stacks: 1,
            stacking: StackRule::Refresh,
            target: StatusTarget::Hit,
            dispellable: false,
        };
        zone.apply_status(b, a, &burn);
        let before = zone.player(b).unwrap().health;
        let idle = [(a, input(0.0, 0.0, 0)), (b, input(180.0, 0.0, 0))];
        run(&mut zone, &world, &idle, 2 * hz as usize);
        let pulses = hits(&zone, HitKind::Dot);
        assert!(
            (2..=3).contains(&pulses),
            "{hz} Hz: {pulses} pulses in two seconds"
        );
        let lost = before - zone.player(b).unwrap().health;
        // The same burn does the same in two seconds at either rate, to a pulse.
        let per_pulse = lost as f32 / pulses as f32;
        assert!(
            (lost as f32 - 2.0 * per_pulse).abs() <= per_pulse + 0.5,
            "{hz} Hz: {lost} in {pulses} pulses"
        );
        assert!(lost >= 4, "{hz} Hz: {lost}");
    }
}

// ---------- MODES.md: the action mode (15a) ----------

/// Two bodies on different teams, `apart` units apart on the x axis, the first facing
/// `yaw`, the second facing it.
pub(super) fn duel(yaw: f32, apart: f32) -> (BoxWorld, Zone, EntityId, EntityId) {
    let world = BoxWorld::floor();
    let mut zone = zone_with(vec![
        (Vec3::new(0.0, 0.0, REST_Z), yaw),
        (Vec3::new(apart, 0.0, REST_Z), 180.0),
    ]);
    let build = phase2_build(&zone.content);
    let a = zone.add_player_at(build.clone(), 1, Vec3::new(0.0, 0.0, REST_Z), yaw);
    let b = zone.add_player_at(build, 2, Vec3::new(apart, 0.0, REST_Z), 180.0);
    (world, zone, a, b)
}

pub(super) fn kit_index(zone: &Zone, id: EntityId, key: &str) -> u8 {
    let p = zone.player(id).unwrap();
    let pack_index = zone.content.find(key).expect(key);
    let ability_id = zone.content.abilities[pack_index as usize].ability.id;
    p.sheet
        .kit
        .abilities
        .iter()
        .position(|a| a.id == ability_id)
        .map(|i| i as u8)
        .unwrap_or_else(|| panic!("{key} is not in the kit"))
}

fn running(zone: &Zone, id: EntityId) -> Option<u8> {
    zone.player(id).unwrap().mover.script.map(|s| s.ability)
}

#[test]
fn a_chain_plays_its_stages_in_the_window_and_the_third_knocks_down() {
    let (world, mut zone, a, b) = duel(0.0, 48.0);
    let (s1, s2, s3) = (
        kit_index(&zone, a, "sword"),
        kit_index(&zone, a, "sword_2"),
        kit_index(&zone, a, "sword_3"),
    );
    // The target presses toward the attacker, as a fighter does: the knockback of the
    // first blows would otherwise carry it out of the third's reach.
    let idle = |zone: &mut Zone, world: &BoxWorld, n: usize| {
        run(
            zone,
            world,
            &[(a, input(0.0, 0.0, 0)), (b, input(180.0, 1.0, 0))],
            n,
        )
    };
    let press = |zone: &mut Zone, world: &BoxWorld| {
        tick(
            zone,
            world,
            &[
                (a, input(0.0, 0.0, buttons::PRIMARY)),
                (b, input(180.0, 1.0, 0)),
            ],
            0,
        )
    };
    press(&mut zone, &world);
    idle(&mut zone, &world, 1);
    assert_eq!(running(&zone, a), Some(s1));
    // Pressed again in the recovery (the sword commits at windup + active = 14 ticks):
    // the recovery is cut and the second stage plays.
    idle(&mut zone, &world, 16);
    assert_eq!(running(&zone, a), Some(s1), "still in its recovery");
    press(&mut zone, &world);
    idle(&mut zone, &world, 1);
    assert_eq!(running(&zone, a), Some(s2), "the second stage");
    // Let the second stage end; within its window the slot still plays the third.
    idle(&mut zone, &world, 40);
    assert_eq!(running(&zone, a), None);
    assert!(
        zone.player(a).unwrap().mover.chain.is_some(),
        "the window is open"
    );
    press(&mut zone, &world);
    idle(&mut zone, &world, 1);
    assert_eq!(running(&zone, a), Some(s3), "the third stage");
    // The third lands and puts the target on the ground.
    idle(&mut zone, &world, 30);
    let t = zone.player(b).unwrap();
    assert!(
        t.mover.statuses.has(Status::Knockdown),
        "{:?}",
        t.mover.statuses
    );
    assert_eq!(t.anim, anim::DOWN);
    assert_eq!(hits(&zone, HitKind::Melee), 3);
    // Down, the body goes nowhere of its own (the knockback's last push aside) and
    // swings nothing.
    idle(&mut zone, &world, 12);
    let before = zone.player(b).unwrap().mover.mv.origin;
    run(
        &mut zone,
        &world,
        &[
            (a, input(0.0, 0.0, 0)),
            (b, input(180.0, 1.0, buttons::PRIMARY)),
        ],
        8,
    );
    let t = zone.player(b).unwrap();
    assert!(
        (t.mover.mv.origin - before).length() < 4.0,
        "{:?} from {before:?}",
        t.mover.mv.origin
    );
    assert_eq!(t.mover.script, None);
    // After the chain the window closes by itself: the slot is the first stage again.
    idle(&mut zone, &world, 80);
    assert!(zone.player(a).unwrap().mover.chain.is_none());
    press(&mut zone, &world);
    idle(&mut zone, &world, 1);
    assert_eq!(running(&zone, a), Some(s1));
}

#[test]
fn the_chains_window_closes_and_a_press_too_late_is_the_first_stage() {
    let (world, mut zone, a, b) = duel(0.0, 400.0);
    let s1 = kit_index(&zone, a, "sword");
    let press = |zone: &mut Zone, world: &BoxWorld| {
        tick(
            zone,
            world,
            &[
                (a, input(0.0, 0.0, buttons::PRIMARY)),
                (b, input(180.0, 0.0, 0)),
            ],
            0,
        )
    };
    press(&mut zone, &world);
    // The script (34 ticks) and the window (400 ms = 26 ticks) both over.
    run(&mut zone, &world, &[(a, input(0.0, 0.0, 0))], 70);
    assert!(zone.player(a).unwrap().mover.chain.is_none());
    press(&mut zone, &world);
    run(&mut zone, &world, &[(a, input(0.0, 0.0, 0))], 1);
    assert_eq!(running(&zone, a), Some(s1));
}

#[test]
fn a_dash_cuts_a_recovery_and_cannot_be_hit_in_its_first_150_ms() {
    let (world, mut zone, a, b) = duel(0.0, 48.0);
    let dash = kit_index(&zone, a, "dash");
    tick(
        &mut zone,
        &world,
        &[
            (a, input(0.0, 0.0, buttons::PRIMARY)),
            (b, input(180.0, 0.0, 0)),
        ],
        0,
    );
    run(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, 0)), (b, input(180.0, 0.0, 0))],
        13,
    );
    // The other starts a swing (it lands ten ticks on)...
    tick(
        &mut zone,
        &world,
        &[
            (a, input(0.0, 0.0, 0)),
            (b, input(180.0, 0.0, buttons::PRIMARY)),
        ],
        0,
    );
    run(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, 0)), (b, input(180.0, 0.0, 0))],
        3,
    );
    assert!(
        running(&zone, a).is_some_and(|s| s != dash),
        "the sword in its recovery"
    );
    // ...and Space (active 1) in the recovery: the dash starts at once, untouchable.
    tick(
        &mut zone,
        &world,
        &[(a, active(0.0, 0.0, 1)), (b, input(180.0, 0.0, 0))],
        0,
    );
    run(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, 0)), (b, input(180.0, 0.0, 0))],
        1,
    );
    assert_eq!(running(&zone, a), Some(dash));
    let p = zone.player(a).unwrap();
    assert!(p.mover.invulnerable(p.last_input_tick));
    run(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, 0)), (b, input(180.0, 0.0, 0))],
        12,
    );
    let on_a = zone
        .events
        .iter()
        .filter(|e| matches!(e, ZoneEvent::Hit { target, .. } if *target == a))
        .count();
    assert_eq!(on_a, 0, "the blow passed through the dodge");
    assert_eq!(zone.player(a).unwrap().health, 90);
    assert_eq!(
        hits(&zone, HitKind::Melee),
        1,
        "the one blow that landed is the first sword's, on the other"
    );
}

#[test]
fn the_magnet_turns_a_swing_toward_the_nearest_enemy_but_not_an_ally() {
    // Facing 70 degrees off a body 48 units away: a 90-degree arc misses it; the
    // magnet's 30 degrees bring it within the arc.
    for (team, expect) in [(2u8, true), (1u8, false)] {
        let world = BoxWorld::floor();
        let mut zone = zone_with(vec![
            (Vec3::new(0.0, 0.0, REST_Z), 70.0),
            (Vec3::new(48.0, 0.0, REST_Z), 180.0),
        ]);
        let build = phase2_build(&zone.content);
        let a = zone.add_player_at(build.clone(), 1, Vec3::new(0.0, 0.0, REST_Z), 70.0);
        let b = zone.add_player_at(build, team, Vec3::new(48.0, 0.0, REST_Z), 180.0);
        run(
            &mut zone,
            &world,
            &[
                (a, input(70.0, 0.0, buttons::PRIMARY)),
                (b, input(180.0, 0.0, 0)),
            ],
            13,
        );
        assert_eq!(hits(&zone, HitKind::Melee), expect as usize, "team {team}");
        let yaw = zone.player(a).unwrap().mover.yaw;
        if expect {
            assert!((yaw - 40.0).abs() < 1.0, "turned 30 toward it: {yaw}");
        } else {
            assert!((yaw - 70.0).abs() < 1e-3, "left alone: {yaw}");
        }
    }
}

#[test]
fn one_that_nothing_hurts_is_nobody_s_enemy() {
    let pack = test_content::pack(RATE);
    let (me_at, smith_at) = (Vec3::new(0.0, 0.0, REST_Z), Vec3::new(48.0, 0.0, REST_Z));
    for unhurt in [true, false] {
        let met = |build: Build, press: Input| {
            let mut zone = zone_with(vec![(me_at, 70.0), (smith_at, 180.0)]);
            let me = zone.add_player_at(build, 1, me_at, 70.0);
            let smith = Sheet::creature(pack.creature("smith").unwrap().1, &pack, TEAM_WILD);
            let smith = zone.add_body(smith, smith_at, 180.0, Driver::Mind);
            zone.set_unhurt(smith, unhurt);
            run(&mut zone, &BoxWorld::floor(), &[(me, press)], 13);
            (zone, me, smith)
        };
        let faces = |build: Build, press: Input| {
            let (zone, me, _) = met(build, press);
            zone.player(me).unwrap().mover.yaw.round()
        };
        let guard = input(70.0, 0.0, buttons::GUARD);
        let strike = input(70.0, 0.0, buttons::PRIMARY);
        let held = in_mode(&pack, "ironclad", Mode::Rpg);
        let (turned, pulled) = if unhurt { (70.0, 70.0) } else { (0.0, 40.0) };
        assert_eq!(faces(held, guard), turned, "the guard, unhurt {unhurt}");
        assert_eq!(
            faces(phase2_build(&pack), strike),
            pulled,
            "unhurt {unhurt}"
        );
        let (mut zone, me, smith) = met(phase2_build(&pack), input(70.0, 0.0, 0));
        let taunt = crate::vocab::ApplyStatus {
            status: Status::Taunt,
            duration: 64,
            magnitude: 1.0,
            max_stacks: 1,
            stacking: crate::vocab::StackRule::Refresh,
            target: crate::vocab::StatusTarget::Hit,
            dispellable: true,
        };
        zone.apply_status(smith, me, &taunt);
        let mover = &zone.player(smith).unwrap().mover;
        assert_eq!(mover.statuses.has(Status::Taunt), !unhurt);
    }
}

#[test]
fn controls_diminish_the_second_lasts_half_the_third_does_nothing() {
    let (world, mut zone, a, b) = duel(0.0, 400.0);
    let down = crate::vocab::ApplyStatus {
        status: Status::Knockdown,
        duration: 64,
        magnitude: 1.0,
        max_stacks: 1,
        stacking: crate::vocab::StackRule::Refresh,
        target: crate::vocab::StatusTarget::Hit,
        dispellable: true,
    };
    let left = |zone: &Zone| {
        let p = zone.player(b).unwrap();
        p.mover
            .statuses
            .get(Status::Knockdown)
            .map(|s| tick_delta(s.until, p.last_input_tick))
    };
    run(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, 0)), (b, input(180.0, 0.0, 0))],
        2,
    );
    zone.apply_status(b, a, &down);
    assert_eq!(left(&zone), Some(64));
    run(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, 0)), (b, input(180.0, 0.0, 0))],
        70,
    );
    assert_eq!(left(&zone), None, "it ran out");
    zone.apply_status(b, a, &down);
    assert_eq!(left(&zone), Some(32), "the second lasts half");
    run(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, 0)), (b, input(180.0, 0.0, 0))],
        40,
    );
    zone.apply_status(b, a, &down);
    assert_eq!(left(&zone), None, "the third does nothing");
    // Ten seconds later the count is forgotten.
    run(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, 0)), (b, input(180.0, 0.0, 0))],
        64 * 11,
    );
    zone.apply_status(b, a, &down);
    assert_eq!(left(&zone), Some(64));
}

#[test]
fn launched_lifts_the_body_and_it_is_down_until_it_lands() {
    let (world, mut zone, a, b) = duel(0.0, 400.0);
    let up = crate::vocab::ApplyStatus {
        status: Status::Launched,
        duration: 40,
        magnitude: 300.0,
        max_stacks: 1,
        stacking: crate::vocab::StackRule::Refresh,
        target: crate::vocab::StatusTarget::Hit,
        dispellable: true,
    };
    run(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, 0)), (b, input(180.0, 0.0, 0))],
        2,
    );
    zone.apply_status(b, a, &up);
    let t = zone.player(b).unwrap();
    assert!(t.mover.mv.velocity.z >= 300.0 && !t.mover.mv.on_ground);
    run(
        &mut zone,
        &world,
        &[
            (a, input(0.0, 0.0, 0)),
            (b, input(180.0, 1.0, buttons::PRIMARY)),
        ],
        6,
    );
    let t = zone.player(b).unwrap();
    assert!(
        t.mover.mv.origin.z > REST_Z + 10.0,
        "in the air: {:?}",
        t.mover.mv.origin
    );
    assert_eq!(t.anim, anim::DOWN);
    assert_eq!(t.mover.script, None, "nothing is swung from the air");
}

// ---------- MODES.md: the gun mode (15b) ----------

/// The musketeer (a musket of one round, a pistol of eight, the knife) facing `yaw`,
/// and a blade `apart` units along x facing it, on different teams.
fn gun_duel(yaw: f32, apart: f32) -> (BoxWorld, Zone, EntityId, EntityId) {
    gun_duel_at(RATE, yaw, apart)
}

/// The same at a zone's `rate` (a town runs at 20 Hz).
fn gun_duel_at(rate: TickRate, yaw: f32, apart: f32) -> (BoxWorld, Zone, EntityId, EntityId) {
    let world = BoxWorld::floor();
    let spawns = [
        (Vec3::new(0.0, 0.0, REST_Z), yaw),
        (Vec3::new(apart, 0.0, REST_Z), 180.0),
    ]
    .into_iter()
    .map(|(origin, yaw)| Spawn {
        origin,
        yaw,
        team: 0,
    })
    .collect();
    let mut zone = Zone::new(rate, 7, spawns, test_content::pack(rate));
    let gunner = zone.content.build("musketeer").expect("musketeer").clone();
    let blade = zone.content.build("blade").expect("blade").clone();
    let a = zone.add_player_at(gunner, 1, Vec3::new(0.0, 0.0, REST_Z), yaw);
    let b = zone.add_player_at(blade, 2, Vec3::new(apart, 0.0, REST_Z), 180.0);
    // What the hub would read from its inventory (MODES.md 11): the stacks the two
    // firearms name, and two kits.
    zone.set_stacks(
        a,
        &[
            ("ball".to_string(), 24, None),
            ("pistol_round".to_string(), 32, None),
            ("kit".to_string(), 2, Some(50)),
        ],
        &[Some("kit".to_string()), None, None, None],
    );
    (world, zone, a, b)
}

fn held(yaw: f32, forward: f32, buttons: u16, held: u8) -> Input {
    Input {
        held,
        ..input(yaw, forward, buttons)
    }
}

fn gun(zone: &Zone, id: EntityId, i: usize) -> GunState {
    zone.player(id).unwrap().mover.guns[i]
}

fn bolts(zone: &Zone) -> usize {
    zone.events
        .iter()
        .filter(|e| matches!(e, ZoneEvent::ProjectileSpawned { .. }))
        .count()
}

#[test]
fn a_gun_build_carries_its_knife_and_loads_at_a_spawn() {
    let (_, zone, a, _) = gun_duel(0.0, 400.0);
    let p = zone.player(a).unwrap();
    let kit = &p.sheet.kit;
    assert_eq!(kit.mode, crate::vocab::Mode::Fps);
    assert!(kit.knife.is_some(), "the knife comes with the mode");
    assert!(kit.guard.is_none());
    assert_eq!(
        (gun(&zone, a, 0).magazine, gun(&zone, a, 0).reserve),
        (1, 24)
    );
    assert_eq!(
        (gun(&zone, a, 1).magazine, gun(&zone, a, 1).reserve),
        (8, 32)
    );
}

#[test]
fn the_musket_fires_one_round_then_reloads_by_itself_and_r_reloads_a_pistol() {
    let (world, mut zone, a, b) = gun_duel(0.0, 400.0);
    let quiet = |zone: &mut Zone, world: &BoxWorld, n: usize, h: u8| {
        run(
            zone,
            world,
            &[(a, held(0.0, 0.0, 0, h)), (b, input(180.0, 0.0, 0))],
            n,
        )
    };
    // One shot: the magazine is empty and the bolt flies.
    tick(
        &mut zone,
        &world,
        &[
            (a, held(0.0, 0.0, buttons::PRIMARY, 0)),
            (b, input(180.0, 0.0, 0)),
        ],
        0,
    );
    quiet(&mut zone, &world, 2, 0);
    assert_eq!(bolts(&zone), 1);
    assert_eq!(gun(&zone, a, 0).magazine, 0);
    // The empty magazine reloads by itself (2.8 s), no trigger needed; a pull flies nothing.
    quiet(&mut zone, &world, 80, 0);
    let p = zone.player(a).unwrap();
    assert!(
        p.mover.reloading(p.last_input_tick),
        "reloads with no key pressed"
    );
    tick(
        &mut zone,
        &world,
        &[
            (a, held(0.0, 0.0, buttons::PRIMARY, 0)),
            (b, input(180.0, 0.0, 0)),
        ],
        0,
    );
    quiet(&mut zone, &world, 2, 0);
    assert_eq!(bolts(&zone), 1);
    let p = zone.player(a).unwrap();
    assert!(p.mover.reloading(p.last_input_tick));
    assert_eq!(p.anim, anim::RELOAD);
    // While it reloads the trigger does nothing; when it is done the round is in.
    tick(
        &mut zone,
        &world,
        &[
            (a, held(0.0, 0.0, buttons::PRIMARY, 0)),
            (b, input(180.0, 0.0, 0)),
        ],
        0,
    );
    quiet(&mut zone, &world, 190, 0);
    assert_eq!(bolts(&zone), 1);
    assert_eq!(
        (gun(&zone, a, 0).magazine, gun(&zone, a, 0).reserve),
        (1, 23)
    );
    // The pistol in hand: three shots, then R puts the rounds back from the reserve.
    quiet(&mut zone, &world, 1, 1);
    for _ in 0..3 {
        tick(
            &mut zone,
            &world,
            &[
                (a, held(0.0, 0.0, buttons::PRIMARY, 1)),
                (b, input(180.0, 0.0, 0)),
            ],
            0,
        );
        quiet(&mut zone, &world, 14, 1);
    }
    assert_eq!(bolts(&zone), 4);
    assert_eq!(gun(&zone, a, 1).magazine, 5);
    tick(
        &mut zone,
        &world,
        &[
            (a, held(0.0, 0.0, buttons::RELOAD, 1)),
            (b, input(180.0, 0.0, 0)),
        ],
        0,
    );
    quiet(&mut zone, &world, 110, 1);
    assert_eq!(
        (gun(&zone, a, 1).magazine, gun(&zone, a, 1).reserve),
        (8, 29)
    );
}

#[test]
fn the_cycle_bounds_the_rate_and_a_stagger_drops_the_reload_keeping_the_rounds() {
    let (world, mut zone, a, b) = gun_duel(0.0, 400.0);
    // The pistol's cycle is 180 ms (12 ticks): a click a tick fires every twelfth.
    run(
        &mut zone,
        &world,
        &[(a, held(0.0, 0.0, 0, 1)), (b, input(180.0, 0.0, 0))],
        2,
    );
    for i in 0..24 {
        let b_ = if i % 2 == 0 { buttons::PRIMARY } else { 0 };
        tick(
            &mut zone,
            &world,
            &[(a, held(0.0, 0.0, b_, 1)), (b, input(180.0, 0.0, 0))],
            0,
        );
    }
    run(
        &mut zone,
        &world,
        &[(a, held(0.0, 0.0, 0, 1)), (b, input(180.0, 0.0, 0))],
        2,
    );
    assert_eq!(bolts(&zone), 2, "two shots in 24 ticks at a 12-tick cycle");
    // A reload begun, then a stagger: the reload is dropped, the rounds are where they were.
    tick(
        &mut zone,
        &world,
        &[
            (a, held(0.0, 0.0, buttons::RELOAD, 1)),
            (b, input(180.0, 0.0, 0)),
        ],
        0,
    );
    run(
        &mut zone,
        &world,
        &[(a, held(0.0, 0.0, 0, 1)), (b, input(180.0, 0.0, 0))],
        3,
    );
    let p = zone.player(a).unwrap();
    assert!(p.mover.reloading(p.last_input_tick));
    let stagger = crate::vocab::ApplyStatus {
        status: Status::Stagger,
        duration: 20,
        magnitude: 1.0,
        max_stacks: 1,
        stacking: crate::vocab::StackRule::Refresh,
        target: crate::vocab::StatusTarget::Hit,
        dispellable: true,
    };
    zone.apply_status(a, b, &stagger);
    run(
        &mut zone,
        &world,
        &[(a, held(0.0, 0.0, 0, 1)), (b, input(180.0, 0.0, 0))],
        2,
    );
    let p = zone.player(a).unwrap();
    assert!(!p.mover.reloading(p.last_input_tick));
    assert_eq!(
        (gun(&zone, a, 1).magazine, gun(&zone, a, 1).reserve),
        (6, 32)
    );
}

#[test]
fn the_pattern_kicks_each_shot_of_a_spray_and_the_cone_opens_on_the_move() {
    // Standing still, the pistol's first shot flies within its cone (0.8 degrees) of the
    // aim, turned by nothing (MODES.md 3.3); the second, 12 ticks on, is turned by the
    // pattern's first pair (0.0, 0.8), the kick after the first shot.
    let (world, mut zone, a, b) = gun_duel(0.0, 2000.0);
    run(
        &mut zone,
        &world,
        &[(a, held(0.0, 0.0, 0, 1)), (b, input(180.0, 0.0, 0))],
        2,
    );
    let dir_of = |zone: &Zone| -> Vec3 {
        let pr = zone.projectiles().last().expect("a bolt");
        pr.vel.normalize()
    };
    tick(
        &mut zone,
        &world,
        &[
            (a, held(0.0, 0.0, buttons::PRIMARY, 1)),
            (b, input(180.0, 0.0, 0)),
        ],
        0,
    );
    run(
        &mut zone,
        &world,
        &[(a, held(0.0, 0.0, 0, 1)), (b, input(180.0, 0.0, 0))],
        1,
    );
    let first = dir_of(&zone);
    let off = first.dot(Vec3::X).clamp(-1.0, 1.0).acos().to_degrees();
    assert!(
        off <= 0.8 + 0.1,
        "the first shot: {off} degrees off the aim"
    );
    run(
        &mut zone,
        &world,
        &[(a, held(0.0, 0.0, 0, 1)), (b, input(180.0, 0.0, 0))],
        11,
    );
    tick(
        &mut zone,
        &world,
        &[
            (a, held(0.0, 0.0, buttons::PRIMARY, 1)),
            (b, input(180.0, 0.0, 0)),
        ],
        0,
    );
    run(
        &mut zone,
        &world,
        &[(a, held(0.0, 0.0, 0, 1)), (b, input(180.0, 0.0, 0))],
        1,
    );
    let second = dir_of(&zone);
    let lift2 = second.z.asin().to_degrees();
    // The second shot's cone: the stance's 0.8 and the spray's 0.8 × (1/4)².
    assert!(
        lift2 > 0.8 - 0.85 - 0.1 && lift2 < 0.8 + 0.85 + 0.1,
        "the second: {lift2}"
    );
    assert!(
        second.z > first.z - 0.5f32.to_radians(),
        "the spray climbs: {} then {}",
        first.z,
        second.z
    );
    // On the run the cone opens to the move's share: many shots scatter wider than standing.
    let mut spread_still = 0.0f32;
    let mut spread_moving = 0.0f32;
    for (moving, spread) in [(0.0, &mut spread_still), (1.0, &mut spread_moving)] {
        // (The other stands far off: a runner covers two thousand units in the time.)
        let (world, mut zone, a, b) = gun_duel(0.0, 6000.0);
        run(
            &mut zone,
            &world,
            &[(a, held(0.0, moving, 0, 1)), (b, input(180.0, 0.0, 0))],
            40,
        );
        for _ in 0..8 {
            tick(
                &mut zone,
                &world,
                &[
                    (a, held(0.0, moving, buttons::PRIMARY, 1)),
                    (b, input(180.0, 0.0, 0)),
                ],
                0,
            );
            run(
                &mut zone,
                &world,
                &[(a, held(0.0, moving, 0, 1)), (b, input(180.0, 0.0, 0))],
                1,
            );
            let d = dir_of(&zone);
            let yaw_off = d.y.atan2(d.x).to_degrees().abs();
            *spread = spread.max(yaw_off);
            // A long pause between shots: no spray, so only the stance and the movement.
            run(
                &mut zone,
                &world,
                &[(a, held(0.0, moving, 0, 1)), (b, input(180.0, 0.0, 0))],
                50,
            );
        }
    }
    assert!(spread_still <= 0.8 + 0.1, "standing: {spread_still}");
    assert!(
        spread_moving > spread_still,
        "moving {spread_moving} vs still {spread_still}"
    );
}

/// Where the last bolt let go left from, and the way it flew.
fn last_bolt(zone: &Zone) -> (Vec3, Vec3) {
    let origin = zone
        .events
        .iter()
        .rev()
        .find_map(|e| match e {
            ZoneEvent::ProjectileSpawned { origin, .. } => Some(*origin),
            _ => None,
        })
        .expect("a bolt");
    let bolt = zone.projectiles().last().expect("a bolt in the air");
    (origin, bolt.vel.normalize())
}

#[test]
fn a_first_person_shot_flies_from_the_eye_along_the_look() {
    // The owner (2026-10-07): under the scope the mark was always up and right of the
    // crosshair, for the bolt flew parallel to the look from a muzzle beside the eye. From
    // then until 2026-12-25 it left the muzzle for the point the eye's ray meets; now it
    // leaves the eye (MODES.md 3.3), so the mark is under the crosshair at any distance.
    // The musket's first shot, scoped and still, has a cone of 0.05 degrees.
    let (world, mut zone, a, b) = gun_duel(0.0, 2000.0);
    let still = held(0.0, 0.0, buttons::SCOPE, 0);
    let there = (b, input(180.0, 0.0, 0));
    run(&mut zone, &world, &[(a, still), there], 4);
    let eye = zone.player(a).unwrap().mover.eye();
    let shot = held(0.0, 0.0, buttons::SCOPE | buttons::PRIMARY, 0);
    tick(&mut zone, &world, &[(a, shot), there], 0);
    run(&mut zone, &world, &[(a, still), there], 1);
    let (origin, dir) = last_bolt(&zone);
    assert!(
        (origin - eye).length() < 0.01,
        "from {origin:?}, the eye at {eye:?}"
    );
    let off = dir.angle_between(Vec3::X).to_degrees();
    assert!(off < 0.07, "{off} degrees off the look");
}

#[test]
fn an_action_shot_leaves_the_weapon_for_the_point_the_eye_looks_at() {
    // The other two styles are as they were (MODES.md 3.3, 4.1): the bow's arrow leaves 16
    // ahead, 4 right and 2 below the eye and flies to the point the eye's ray meets.
    let (world, mut zone, ids) = shooters("bow", crate::vocab::Mode::Action, &[(2000.0, 0.0)]);
    let (a, still) = (ids[0], input(0.0, 0.0, 0));
    run(&mut zone, &world, &[(a, still)], 4);
    let eye = zone.player(a).unwrap().mover.eye();
    tick(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, buttons::PRIMARY))],
        0,
    );
    let mut ticks = 0;
    while zone.projectiles().is_empty() {
        ticks += 1;
        assert!(ticks < 64, "no arrow");
        run(&mut zone, &world, &[(a, still)], 1);
    }
    let (origin, dir) = last_bolt(&zone);
    assert!(
        (origin - (eye + Vec3::new(16.0, -4.0, -2.0))).length() < 0.01,
        "from {origin:?}, the eye at {eye:?}"
    );
    // (The arrow's spread is 0.3 degrees; the way to the point is 0.12 to the left.)
    assert!(dir.y > -0.0053 && dir.y < 0.0074, "{dir:?}");
}

/// A body of the style `mode` with the weapon `weapon` at the origin, looking along x, and a
/// colossus standing still at each of `bodies` (ahead, to the right), everybody on a team of
/// their own.
fn shooters(
    weapon: &str,
    mode: crate::vocab::Mode,
    bodies: &[(f32, f32)],
) -> (BoxWorld, Zone, Vec<EntityId>) {
    let world = BoxWorld::floor();
    let mut zone = zone_with(vec![(Vec3::new(0.0, 0.0, REST_Z), 0.0)]);
    let of = match mode {
        crate::vocab::Mode::Fps => "musketeer",
        _ => "blade",
    };
    let build = Build {
        mode,
        primary: zone.content.find(weapon).expect(weapon),
        ..zone.content.build(of).expect(of).clone()
    };
    build.validate(&zone.content).expect("the build is one");
    let mut ids = vec![zone.add_player_at(build, 1, Vec3::new(0.0, 0.0, REST_Z), 0.0)];
    zone.set_stacks(ids[0], &[("ball".to_string(), 24, None)], &[]);
    let still = zone.content.build("ironclad").expect("ironclad").clone();
    for (i, &(ahead, right)) in bodies.iter().enumerate() {
        let at = Vec3::new(ahead, -right, REST_Z);
        ids.push(zone.add_player_at(still.clone(), 2 + i as u8, at, 180.0));
    }
    (world, zone, ids)
}

/// `shots` presses of the primary by the first body, looking along x at `pitch` (the scope
/// up for a gun that has one): whom each hit.
fn whom_it_hits(
    world: &BoxWorld,
    zone: &mut Zone,
    shooter: EntityId,
    pitch: f32,
    shots: usize,
) -> Vec<EntityId> {
    let look = |b: u16| Input {
        pitch,
        ..input(0.0, 0.0, b | buttons::SCOPE)
    };
    run(zone, world, &[(shooter, look(0))], 4);
    let mut hit = Vec::new();
    for _ in 0..shots {
        zone.events.clear();
        tick(zone, world, &[(shooter, look(buttons::PRIMARY))], 0);
        // (Long enough for the slowest to load again.)
        run(zone, world, &[(shooter, look(0))], 320);
        hit.extend(zone.events.iter().filter_map(|e| match e {
            ZoneEvent::Hit { target, .. } => Some(*target),
            _ => None,
        }));
        // Nobody is worn down or pushed off their spot between two shots.
        let others: Vec<EntityId> = zone.players().map(|p| p.id).collect();
        for id in others.into_iter().filter(|id| *id != shooter) {
            zone.make_whole(id);
        }
    }
    hit
}

#[test]
fn a_shot_past_a_near_body_hits_the_one_under_the_sight() {
    // What a playtester met (2026-12-25): a dummy a metre and a half off, beside the line
    // of his sight, took eight arrows of eight aimed at a man ten metres behind it. The
    // colossus's hull is 18 to a side: the line passes it by 1.8, and by 0.8 (the bolt is 0.3
    // thick there, and may stray by 0.25).
    use crate::vocab::Mode;
    for weapon in ["bow", "crossbow", "musket"] {
        for beside in [19.8, 18.8] {
            let (world, mut zone, ids) =
                shooters(weapon, Mode::Fps, &[(48.0, beside), (474.0, 0.0)]);
            let hit = whom_it_hits(&world, &mut zone, ids[0], 0.0, 8);
            assert_eq!(hit, vec![ids[2]; 8], "{weapon}, {beside} beside the line");
        }
    }
    // Far off a shot is as thick as it was: a musket's ball, 2 units, takes a man whose hull
    // the line passes by 1.2.
    let (world, mut zone, ids) = shooters("musket", Mode::Fps, &[(474.0, 19.2)]);
    let hit = whom_it_hits(&world, &mut zone, ids[0], 0.0, 8);
    assert_eq!(hit, vec![ids[1]; 8]);
}

#[test]
fn a_shot_whose_sight_is_blocked_hits_what_blocks_it() {
    use crate::vocab::Mode;
    for weapon in ["bow", "crossbow", "musket"] {
        // The line enters the near one's hull by a unit, from either side: the weapon at
        // the right hand reaches round nobody.
        for beside in [17.0, -17.0] {
            let (world, mut zone, ids) =
                shooters(weapon, Mode::Fps, &[(48.0, beside), (474.0, 0.0)]);
            let hit = whom_it_hits(&world, &mut zone, ids[0], 0.0, 8);
            assert_eq!(hit, vec![ids[1]; 8], "{weapon}, {beside} beside the line");
        }
        // A wall whose edge the line meets stops it; one that ends short of it does not.
        for (edge, through) in [(0.5, false), (-0.5, true)] {
            let (mut world, mut zone, ids) = shooters(weapon, Mode::Fps, &[(474.0, 0.0)]);
            world.push(Vec3::new(40.0, -200.0, 0.0), Vec3::new(48.0, edge, 200.0));
            let hit = whom_it_hits(&world, &mut zone, ids[0], 0.0, 8);
            assert_eq!(hit.len(), if through { 8 } else { 0 }, "{weapon}: {hit:?}");
        }
    }
}

/// The dummy's hull is its picture's; what a blow does to it is what it did when it had a
/// colossus's (players count their damage on it, and it is no lighter to push).
#[test]
fn a_dummy_is_as_narrow_as_it_is_drawn_and_takes_a_blow_as_before() {
    use crate::matrix::Derived;
    let pack = test_content::pack(TickRate::TOWN);
    let (_, def) = pack.creature("dummy").expect("a dummy");
    let sheet = crate::build::Sheet::creature(def, &pack, crate::sim::TEAM_WILD);
    assert_eq!(def.build.frame.capsule().0, 13.0);
    let was = Derived::compute(def.build.attributes, ArchetypeFrame::Colossus);
    let blow = |d: &Derived| (d.armour, d.ward, d.evasion, d.knockback_taken);
    assert_eq!(blow(&sheet.derived), blow(&was));
}

#[test]
fn a_first_person_shot_hits_nothing_beyond_a_line_that_is_shut() {
    // START.md 5: the sight is clear, and between the two stands the line of a room shut to
    // the shooter.
    for shut in [false, true] {
        let fps = crate::vocab::Mode::Fps;
        let (world, mut zone, ids) = shooters("bow", fps, &[(300.0, 0.0)]);
        if shut {
            let room = Aabb::new(Vec3::new(200.0, -99.0, 0.0), Vec3::new(400.0, 99.0, 99.0));
            zone.set_shut(ids[0], 0, vec![room]);
        }
        let hit = whom_it_hits(&world, &mut zone, ids[0], 0.0, 2);
        assert_eq!(hit, vec![ids[1]; if shut { 0 } else { 2 }], "shut: {shut}");
    }
}

#[test]
fn a_gate_shut_to_a_body_holds_it_in_the_zone() {
    // docs/WORLD.md, "A gate that opens by the journey": the bar of a gate shut to a body is
    // a wall to it alone; another walks through, and so does it once the gate opens.
    let (world, mut zone, ids) = shooters("bow", crate::vocab::Mode::Action, &[(0.0, 200.0)]);
    let bar = Aabb::new(
        Vec3::new(300.0, -400.0, 0.0),
        Vec3::new(316.0, 400.0, 200.0),
    );
    zone.set_gates(ids[0], vec![bar]);
    let east = |id| (id, input(0.0, 1.0, 0));
    run(&mut zone, &world, &[east(ids[0]), east(ids[1])], 192);
    let x = |zone: &Zone, id| zone.player(id).unwrap().mover.mv.origin.x;
    assert!(x(&zone, ids[0]) < bar.mins.x, "held: {}", x(&zone, ids[0]));
    assert!(
        x(&zone, ids[1]) > bar.maxs.x + 200.0,
        "the other: {}",
        x(&zone, ids[1])
    );
    zone.set_gates(ids[0], Vec::new());
    run(&mut zone, &world, &[east(ids[0])], 64);
    assert!(x(&zone, ids[0]) > bar.maxs.x, "open: {}", x(&zone, ids[0]));
}

#[test]
fn a_first_person_shot_meets_the_world_its_shooter_saw() {
    // PROTOCOL.md 7.4: the shooter's picture is `BEHIND` ticks old. One body crosses close
    // before the shooter, another stands far behind, under the sight. What counts is where
    // the crossing one was in that picture: beside the line there, the shot goes past,
    // though it stands in the line by now; in the line there, it takes the shot, though
    // it has left the line since.
    const BEHIND: u32 = 8;
    for (weapon, in_the_line_then) in [
        ("musket", false),
        ("musket", true),
        ("bow", false),
        ("bow", true),
    ] {
        let fps = crate::vocab::Mode::Fps;
        let (world, mut zone, ids) = shooters(weapon, fps, &[(48.0, 250.0), (474.0, 0.0)]);
        let (a, near) = (ids[0], ids[1]);
        zone.set_half_rtt_ticks(a, 4);
        // It walks across from the right to the left, and keeps on.
        let look = |b: u16| (a, input(0.0, 0.0, b | buttons::SCOPE));
        let walk = (near, input(90.0, 1.0, 0));
        let beside = |zone: &Zone, at: Tick| -zone.history().origin_at(at, near).unwrap().y;
        // The shot leaves the bow 10 ticks after the press, the musket at once (and a frame
        // waits a tick or two in the queue).
        let release = if weapon == "bow" { 12.0 } else { 2.0 };
        let mut ticks = 0;
        loop {
            tick(&mut zone, &world, &[look(0), walk], 0);
            ticks += 1;
            assert!(ticks < 400, "it never crossed");
            if ticks < 20 {
                continue;
            }
            // Where it will stand when the shot goes, and where its shooter will see it.
            let now = beside(&zone, zone.tick);
            let pace = now - beside(&zone, zone.tick - 1);
            let stands = now + pace * release;
            let seen = stands - pace * BEHIND as f32;
            if in_the_line_then && seen < 8.0 {
                assert!(stands < -20.0, "it has left the line: {stands}");
                break;
            }
            if !in_the_line_then && stands < 8.0 {
                assert!(seen > 35.0, "it was well beside the line: {seen}");
                break;
            }
        }
        zone.events.clear();
        for i in 0..64 {
            let press = if i == 0 { buttons::PRIMARY } else { 0 };
            let view = zone.tick.wrapping_add(1).wrapping_sub(BEHIND);
            tick(&mut zone, &world, &[look(press), walk], view);
        }
        let hit: Vec<EntityId> = zone
            .events
            .iter()
            .filter_map(|e| match e {
                ZoneEvent::Hit { target, .. } => Some(*target),
                _ => None,
            })
            .collect();
        let whom = if in_the_line_then { near } else { ids[2] };
        assert_eq!(
            hit,
            vec![whom],
            "{weapon}, in the line then: {in_the_line_then}"
        );
    }
}

#[test]
fn a_crouch_lowers_the_eye_and_halves_the_pace() {
    let (world, mut zone, a, b) = gun_duel(0.0, 6000.0);
    let standing = zone.player(a).unwrap().mover.eye();
    run(
        &mut zone,
        &world,
        &[(a, held(0.0, 1.0, 0, 0)), (b, input(180.0, 0.0, 0))],
        40,
    );
    let run_speed = zone.player(a).unwrap().mover.mv.ground_speed();
    run(
        &mut zone,
        &world,
        &[
            (a, held(0.0, 1.0, buttons::CROUCH, 0)),
            (b, input(180.0, 0.0, 0)),
        ],
        40,
    );
    let m = &zone.player(a).unwrap().mover;
    assert!(m.crouched);
    assert!(
        (m.mv.ground_speed() - run_speed * 0.5).abs() < run_speed * 0.1,
        "crouched {} of a run's {run_speed}",
        m.mv.ground_speed()
    );
    assert!(
        ((standing.z - m.eye().z) - CROUCH_DROP).abs() < 0.01,
        "the eye: {} standing, {} crouched",
        standing.z,
        m.eye().z
    );
    // Let go: the eye is back where it was.
    run(
        &mut zone,
        &world,
        &[(a, held(0.0, 0.0, 0, 0)), (b, input(180.0, 0.0, 0))],
        3,
    );
    let m = &zone.player(a).unwrap().mover;
    assert!(!m.crouched && (m.eye().z - standing.z).abs() < 0.01);
}

#[test]
fn a_crouched_body_is_shorter_and_a_shot_at_its_standing_head_passes_over() {
    // MODES.md 3.5: the hitbox loses CROUCH_DROP off its top while crouched, on the live
    // body and in the rewind, so the head band comes down with the body.
    let (world, mut zone, a, b) = gun_duel(0.0, 300.0);
    let standing = zone.player(b).unwrap().capsule();
    run(
        &mut zone,
        &world,
        &[
            (a, held(0.0, 0.0, 0, 0)),
            (b, input(180.0, 0.0, buttons::CROUCH)),
        ],
        DOWN_TICKS,
    );
    let crouched = zone.player(b).unwrap().capsule();
    let top = |c: &Capsule| c.a.z.max(c.b.z) + c.radius;
    assert!(
        ((top(&standing) - top(&crouched)) - CROUCH_DROP).abs() < 0.01,
        "the top: {} standing, {} crouched",
        top(&standing),
        top(&crouched)
    );
    assert_eq!(
        standing.a.z.min(standing.b.z),
        crouched.a.z.min(crouched.b.z)
    );
    assert_eq!(
        zone.history().body_at(zone.tick, b).map(|(_, c)| c),
        Some(true),
        "the history remembers the posture"
    );
    // A's eye is 46 u over the feet, B's standing band from 44 up and B's crouched top at
    // 34: the level shot that was a headshot flies over the crouched body (the eye is
    // level, so the bolt is at 46 u at 300 u, over a top of 34).
    let aim = Input {
        pitch: 0.0,
        ..held(0.0, 0.0, buttons::PRIMARY | buttons::SCOPE, 0)
    };
    tick(
        &mut zone,
        &world,
        &[(a, aim), (b, input(180.0, 0.0, buttons::CROUCH))],
        0,
    );
    run(
        &mut zone,
        &world,
        &[
            (a, held(0.0, 0.0, buttons::SCOPE, 0)),
            (b, input(180.0, 0.0, buttons::CROUCH)),
        ],
        6,
    );
    assert_eq!(bolts(&zone), 1, "the shot was fired");
    assert!(
        !zone
            .events
            .iter()
            .any(|e| matches!(e, ZoneEvent::Hit { target, .. } if *target == b)),
        "a level shot passes over a crouched body"
    );
    // Aimed a little down it enters the crouched hull near its top: the head band.
    let (world, mut zone, a, b) = gun_duel(0.0, 300.0);
    run(
        &mut zone,
        &world,
        &[
            (a, held(0.0, 0.0, 0, 0)),
            (b, input(180.0, 0.0, buttons::CROUCH)),
        ],
        DOWN_TICKS,
    );
    // 46 - 291 tan(3°) = 31 where it meets the round top: inside the top 12 of a 34 u
    // hull.
    let aim = Input {
        pitch: 3.0,
        ..held(0.0, 0.0, buttons::PRIMARY | buttons::SCOPE, 0)
    };
    tick(
        &mut zone,
        &world,
        &[(a, aim), (b, input(180.0, 0.0, buttons::CROUCH))],
        0,
    );
    run(
        &mut zone,
        &world,
        &[
            (
                a,
                Input {
                    pitch: 3.0,
                    ..held(0.0, 0.0, buttons::SCOPE, 0)
                },
            ),
            (b, input(180.0, 0.0, buttons::CROUCH)),
        ],
        6,
    );
    let hit = zone
        .events
        .iter()
        .find_map(|e| match e {
            ZoneEvent::Hit { target, amount, .. } if *target == b => Some(*amount),
            _ => None,
        })
        .unwrap_or(0);
    let body = {
        // The same shot into a standing body enters at 31 u: under its band of 44.
        let (world, mut zone, a, b) = gun_duel(0.0, 300.0);
        run(
            &mut zone,
            &world,
            &[(a, held(0.0, 0.0, 0, 0)), (b, input(180.0, 0.0, 0))],
            4,
        );
        tick(
            &mut zone,
            &world,
            &[
                (
                    a,
                    Input {
                        pitch: 3.0,
                        ..held(0.0, 0.0, buttons::PRIMARY | buttons::SCOPE, 0)
                    },
                ),
                (b, input(180.0, 0.0, 0)),
            ],
            0,
        );
        run(
            &mut zone,
            &world,
            &[
                (
                    a,
                    Input {
                        pitch: 3.0,
                        ..held(0.0, 0.0, buttons::SCOPE, 0)
                    },
                ),
                (b, input(180.0, 0.0, 0)),
            ],
            6,
        );
        zone.events
            .iter()
            .find_map(|e| match e {
                ZoneEvent::Hit { target, amount, .. } if *target == b => Some(*amount),
                _ => None,
            })
            .unwrap_or(0)
    };
    assert!(body > 0, "the shot lands on a standing body: {body}");
    assert!(
        hit >= body * 3,
        "the crouched band is where the crouched head is: {hit} against {body}"
    );
}

/// Frames of holding the crouch on the ground that see it done (`DUCK_SECS` at `RATE`).
const DOWN_TICKS: usize = 27;

/// One body of `build` at the origin's rest height facing +x, in `world`.
fn alone_in(world: BoxWorld, build: &str) -> (BoxWorld, Zone, EntityId) {
    let (_, zone, ids) = arena_builds(&[(build, Vec3::new(0.0, 0.0, REST_Z), 0.0)]);
    (world, zone, ids[0])
}

fn mover(zone: &Zone, id: EntityId) -> Mover {
    zone.player(id).unwrap().mover
}

#[test]
fn a_crouch_on_the_ground_takes_the_duck_time_and_the_eye_sinks_over_it() {
    // MODES.md 3.5: the root's 0.4 s. The body stands (its hull, its hitbox, its pace)
    // until the time is up; the eye goes down the whole way meanwhile.
    let (world, mut zone, a) = alone_in(BoxWorld::floor(), "blade");
    // Settled on the floor first (the zone runs a frame a tick after it is queued).
    run(&mut zone, &world, &[(a, input(0.0, 0.0, 0))], 3);
    let standing = (mover(&zone, a).eye(), zone.player(a).unwrap().capsule());
    let mut eyes = Vec::new();
    for _ in 0..DOWN_TICKS + 2 {
        tick(
            &mut zone,
            &world,
            &[(a, input(0.0, 0.0, buttons::CROUCH))],
            0,
        );
        let m = mover(&zone, a);
        eyes.push(m.eye().z);
        if !m.crouched {
            assert_eq!(m.mv.hull, Hull::Player);
            assert_eq!(zone.player(a).unwrap().capsule(), standing.1);
        }
    }
    let first = eyes
        .iter()
        .position(|z| *z < standing.0.z - 0.001)
        .expect("the eye began to sink");
    let done = eyes
        .iter()
        .position(|z| (standing.0.z - z - CROUCH_DROP).abs() < 0.01)
        .expect("the eye got down");
    // Frames 1 to n of the crouch sink the eye; frame n is the one that reaches 0.4 s.
    let secs = (done - first + 1) as f32 * RATE.dt();
    assert!(
        (secs - DUCK_SECS).abs() <= RATE.dt() * 1.01,
        "down after {secs} s"
    );
    assert!(
        eyes.windows(2).all(|w| w[1] <= w[0]),
        "the eye only sinks: {eyes:?}"
    );
    let half = eyes[(first + done) / 2];
    assert!(
        half < standing.0.z - 5.0 && half > standing.0.z - CROUCH_DROP + 5.0,
        "half way it is half way: {eyes:?}"
    );
    let m = mover(&zone, a);
    assert!(m.crouched && m.mv.hull == Hull::Crouch);
    assert_eq!(m.mv.origin.z, REST_Z, "the feet stayed where they were");
    // Up at once (the release runs the tick after it is queued).
    run(&mut zone, &world, &[(a, input(0.0, 0.0, 0))], 2);
    let m = mover(&zone, a);
    assert!(!m.crouched && (m.eye().z - standing.0.z).abs() < 0.01);
    // A press let go before the time is up never crouches.
    run(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, buttons::CROUCH))],
        10,
    );
    run(&mut zone, &world, &[(a, input(0.0, 0.0, 0))], 1);
    run(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, buttons::CROUCH))],
        10,
    );
    assert!(
        !mover(&zone, a).crouched,
        "the time starts again with every press"
    );
}

#[test]
fn a_crouch_goes_under_what_a_stand_cannot_and_stays_down_under_it() {
    // A slab whose underside is 36 u over the floor, from x = 100 on: the standing hull's
    // 56 does not go under it, the crouched 28 does.
    let mut world = BoxWorld::floor();
    world.push(
        Vec3::new(100.0, -400.0, 36.0),
        Vec3::new(400.0, 400.0, 120.0),
    );
    let (world, mut zone, a) = alone_in(world, "blade");
    run(&mut zone, &world, &[(a, input(0.0, 1.0, 0))], 120);
    let x = mover(&zone, a).mv.origin.x;
    assert!(
        (x - 84.0).abs() < 1.0,
        "standing it stops at the slab's face: {x}"
    );
    run(
        &mut zone,
        &world,
        &[(a, input(0.0, 1.0, buttons::CROUCH))],
        64,
    );
    let m = mover(&zone, a);
    assert!(
        m.crouched && m.mv.origin.x > 150.0,
        "crouched it went under: {:?}",
        m.mv.origin
    );
    // Let go under the slab: there is no room to stand, so it stays down, and walks on.
    run(&mut zone, &world, &[(a, input(0.0, 1.0, 0))], 20);
    let m = mover(&zone, a);
    assert!(m.crouched, "no room to stand under the slab");
    // On the floor: a step against the face left it a hair over it.
    assert!((m.mv.origin.z - REST_Z).abs() < 0.1, "{:?}", m.mv.origin);
    // Out the far side it stands by itself.
    run(&mut zone, &world, &[(a, input(0.0, 1.0, 0))], 200);
    let m = mover(&zone, a);
    assert!(m.mv.origin.x > 420.0, "{:?}", m.mv.origin);
    assert!(!m.crouched && m.mv.hull == Hull::Player);
}

/// Run at a 52 u ledge from x = 60 on and jump when the body is `before` units short of
/// its face, crouching `crouch_lead` frames before the jump (`None`: never); the height the
/// body ends at.
fn jump_at_the_ledge(crouch_lead: Option<i32>) -> f32 {
    let mut world = BoxWorld::floor();
    world.push(Vec3::new(60.0, -400.0, 0.0), Vec3::new(600.0, 400.0, 52.0));
    let (_, mut zone, ids) = arena_builds(&[("blade", Vec3::new(-400.0, 0.0, REST_Z), 0.0)]);
    let a = ids[0];
    // The run up: full speed before the jump.
    run(&mut zone, &world, &[(a, input(0.0, 1.0, 0))], 40);
    let speed = mover(&zone, a).mv.velocity.x;
    // Jump where the face is reached 0.34 s into the jump: high on the arc.
    let take_off = 60.0 - 16.0 - speed * 0.34;
    let mut jumped = false;
    for _ in 0..200 {
        let m = mover(&zone, a);
        let at = m.mv.origin.x;
        let jump_now = !jumped && at + speed * RATE.dt() >= take_off;
        jumped |= jump_now;
        let ticks_to_jump = ((take_off - at) / (speed * RATE.dt())).ceil() as i32;
        let crouch = match crouch_lead {
            Some(_) if jumped => true,
            Some(lead) => ticks_to_jump <= lead,
            None => false,
        };
        let mut b = if crouch { buttons::CROUCH } else { 0 };
        if jump_now {
            b |= buttons::JUMP;
        }
        tick(&mut zone, &world, &[(a, input(0.0, 1.0, b))], 0);
    }
    mover(&zone, a).mv.origin.z
}

#[test]
fn a_crouch_jump_lands_on_a_ledge_a_jump_cannot_reach() {
    // The root's crouch-jump (MODES.md 3.5): crouched in the air the hull keeps its centre,
    // the feet come up CROUCH_TUCK, and a jump that peaks at 45.6 u clears 52.
    let on_top = 52.0 + REST_Z;
    let plain = jump_at_the_ledge(None);
    assert!(
        (plain - REST_Z).abs() < 0.5,
        "a plain jump falls back off the face: {plain}"
    );
    let with = jump_at_the_ledge(Some(0));
    assert!(
        (with - on_top).abs() < 0.5,
        "the crouch pressed with the jump tucks and lands on top: {with}"
    );
    // Pressed a few frames before the jump the crouch is still under way when the body
    // leaves the ground, and is done in the air: a crouch-jump too, as in the root.
    let early = jump_at_the_ledge(Some(12));
    assert!(
        (early - on_top).abs() < 0.5,
        "a crouch begun just before the jump tucks in the air: {early}"
    );
    assert_eq!(CROUCH_TUCK, 14.0);
}

#[test]
fn in_the_air_a_crouch_keeps_the_centre_and_getting_up_waits_for_room() {
    let (world, mut zone, a) = alone_in(BoxWorld::floor(), "blade");
    run(&mut zone, &world, &[(a, input(0.0, 0.0, 0))], 3);
    tick(&mut zone, &world, &[(a, input(0.0, 0.0, buttons::JUMP))], 0);
    // The jump runs the tick after it is queued, the crouch the tick after that.
    tick(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, buttons::CROUCH))],
        0,
    );
    let before = mover(&zone, a);
    assert!(!before.mv.on_ground && !before.crouched, "{before:?}");
    tick(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, buttons::CROUCH))],
        0,
    );
    let m = mover(&zone, a);
    assert!(m.crouched && m.stance_lift == CROUCH_TUCK, "{m:?}");
    let centre = |m: &Mover| m.aabb().center().z;
    // The frame's flight, under gravity's pull over it.
    let rise = (before.mv.velocity.z + m.mv.velocity.z) * 0.5 * RATE.dt();
    assert!(
        (centre(&m) - centre(&before) - rise).abs() < 0.5,
        "the box kept its centre: {} then {} (the flight {rise})",
        centre(&before),
        centre(&m)
    );
    // Up near the top of the jump: room enough, the feet go back down the tuck.
    run(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, buttons::CROUCH))],
        12,
    );
    tick(&mut zone, &world, &[(a, input(0.0, 0.0, 0))], 0);
    let up_from = mover(&zone, a);
    assert!(up_from.crouched && !up_from.mv.on_ground, "{up_from:?}");
    tick(&mut zone, &world, &[(a, input(0.0, 0.0, 0))], 0);
    let m = mover(&zone, a);
    assert!(!m.crouched && m.stance_lift == -CROUCH_TUCK, "{m:?}");
    let flight = (up_from.mv.velocity.z + m.mv.velocity.z) * 0.5 * RATE.dt();
    assert!(
        (m.mv.origin.z - (up_from.mv.origin.z - CROUCH_TUCK + flight)).abs() < 0.5,
        "the feet went down the tuck: {} then {} (the flight {flight})",
        up_from.mv.origin.z,
        m.mv.origin.z
    );
    // Down again, and let go when the tucked feet are nearer the floor than the tuck: no
    // room to stand round the centre, so it lands crouched and stands on its feet there.
    run(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, buttons::CROUCH))],
        2,
    );
    assert!(mover(&zone, a).crouched);
    let mut stayed = false;
    for _ in 0..120 {
        let m = mover(&zone, a);
        let feet = m.mv.origin.z - 24.0;
        // Hold it until the feet are nearer the floor than the tuck (the release runs a
        // tick later, a few units lower still), then let go.
        let hold = !m.mv.on_ground && feet > 12.0;
        let b = if hold { buttons::CROUCH } else { 0 };
        tick(&mut zone, &world, &[(a, input(0.0, 0.0, b))], 0);
        let n = mover(&zone, a);
        if !hold && !n.mv.on_ground && n.crouched {
            stayed = true;
        }
        if n.mv.on_ground && !n.crouched {
            break;
        }
    }
    assert!(
        stayed,
        "the ground too near under the tucked feet kept it down"
    );
    let m = mover(&zone, a);
    assert!(m.mv.on_ground && !m.crouched, "{m:?}");
    assert!((m.mv.origin.z - REST_Z).abs() < 0.1, "{m:?}");
}

#[test]
fn a_helpless_body_keeps_the_posture_it_was_struck_in() {
    // A stagger or a knockdown (MATRIX.md 8, MODES.md 4.5): no crouching down to shrink the
    // hitbox, no getting up either, until it is over.
    let (world, mut zone, a) = alone_in(BoxWorld::floor(), "blade");
    run(&mut zone, &world, &[(a, input(0.0, 0.0, 0))], 3);
    let down = crate::vocab::ApplyStatus {
        status: Status::Knockdown,
        duration: 40,
        magnitude: 0.0,
        max_stacks: 1,
        stacking: crate::vocab::StackRule::Refresh,
        target: crate::vocab::StatusTarget::Hit,
        dispellable: true,
    };
    zone.apply_status(a, a, &down);
    run(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, buttons::CROUCH))],
        DOWN_TICKS,
    );
    let m = mover(&zone, a);
    assert!(m.statuses.downed() && !m.crouched && m.duck == 0.0, "{m:?}");
    // Up again, the crouch held all along is a crouch.
    run(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, buttons::CROUCH))],
        40 + DOWN_TICKS,
    );
    assert!(mover(&zone, a).crouched);
    // And struck down crouched it stays crouched, the button let go.
    zone.apply_status(a, a, &down);
    run(&mut zone, &world, &[(a, input(0.0, 0.0, 0))], 10);
    let m = mover(&zone, a);
    assert!(m.statuses.downed() && m.crouched, "{m:?}");
}

#[test]
fn every_mode_crouches() {
    // Ctrl crouches in every mode since 2026-10-22 (MODES.md 3.5): the zone never asked
    // which mode a body plays; the hull, the hitbox and the eye are the same in each.
    for build in ["musketeer", "blade", "frostweaver"] {
        let (world, mut zone, a) = alone_in(BoxWorld::floor(), build);
        let standing = zone.player(a).unwrap().capsule();
        run(
            &mut zone,
            &world,
            &[(a, input(0.0, 0.0, buttons::CROUCH))],
            DOWN_TICKS,
        );
        let p = zone.player(a).unwrap();
        assert!(
            p.mover.crouched && p.mover.mv.hull == Hull::Crouch,
            "{build}"
        );
        let top = |c: &Capsule| c.a.z.max(c.b.z) + c.radius;
        assert!(top(&p.capsule()) < top(&standing) - 10.0, "{build}");
    }
}

#[test]
fn the_spray_forgets_itself_after_recover() {
    // The pistol's recover is 350 ms: a second shot inside it is the spray's second, a
    // shot after a pause longer than that is a first again (click, pause, click).
    let (world, mut zone, a, b) = gun_duel(0.0, 2000.0);
    let shoot = |zone: &mut Zone| {
        tick(
            zone,
            &world,
            &[
                (a, held(0.0, 0.0, buttons::PRIMARY, 1)),
                (b, input(180.0, 0.0, 0)),
            ],
            0,
        );
    };
    let rest = |zone: &mut Zone, ticks: usize| {
        run(
            zone,
            &world,
            &[(a, held(0.0, 0.0, 0, 1)), (b, input(180.0, 0.0, 0))],
            ticks,
        );
    };
    rest(&mut zone, 2);
    shoot(&mut zone);
    rest(&mut zone, 1);
    assert_eq!(gun(&zone, a, 1).spray, 1);
    rest(&mut zone, 11);
    shoot(&mut zone);
    rest(&mut zone, 1);
    assert_eq!(gun(&zone, a, 1).spray, 2, "the second within recover");
    rest(&mut zone, RATE.ms_to_ticks(350) as usize + 2);
    shoot(&mut zone);
    rest(&mut zone, 1);
    assert_eq!(gun(&zone, a, 1).spray, 1, "a first again after the pause");
}

#[test]
fn the_cone_is_the_roots_shape() {
    // Nothing from the move up to a creep of half speed, all of it from four fifths; the
    // spray's share grows with the square of the shots to four times `shot` by the eighth.
    assert_eq!(move_share(0.0), 0.0);
    assert_eq!(move_share(0.5), 0.0);
    assert!(move_share(0.65) > 0.4 && move_share(0.65) < 0.6);
    assert_eq!(move_share(0.8), 1.0);
    assert_eq!(move_share(1.2), 1.0);
}

#[test]
fn a_bolt_in_the_head_band_is_a_headshot_and_a_bolt_action_needs_a_stand() {
    // The blade at 300 u: the musket's bullet (110 pierce) into mail. Aimed at the body it
    // lands once; aimed at the top of the hull, four times over.
    let hit_for = |pitch_deg: f32| -> i32 {
        let (world, mut zone, a, b) = gun_duel(0.0, 300.0);
        run(
            &mut zone,
            &world,
            &[(a, held(0.0, 0.0, 0, 0)), (b, input(180.0, 0.0, 0))],
            2,
        );
        // Under the scope: the cone is 0.05 degrees, nothing of the shot is luck.
        let aim = Input {
            pitch: pitch_deg,
            ..held(0.0, 0.0, buttons::PRIMARY | buttons::SCOPE, 0)
        };
        tick(&mut zone, &world, &[(a, aim), (b, input(180.0, 0.0, 0))], 0);
        run(
            &mut zone,
            &world,
            &[
                (
                    a,
                    Input {
                        pitch: pitch_deg,
                        ..held(0.0, 0.0, buttons::SCOPE, 0)
                    },
                ),
                (b, input(180.0, 0.0, 0)),
            ],
            6,
        );
        zone.events
            .iter()
            .find_map(|e| match e {
                ZoneEvent::Hit { target, amount, .. } if *target == b => Some(*amount),
                _ => None,
            })
            .unwrap_or(0)
    };
    // The eye is 46 u over the feet, the hull's top at 56 (a striker) and the band from
    // 44 up; the first shot flies where the crosshair is (3.3). Aimed 6 degrees down the
    // bolt enters the body low; aimed level it enters at the eye's height, in the band.
    let body = hit_for(6.0);
    let head = hit_for(0.0);
    assert!(body > 0, "the level shot lands: {body}");
    assert!(head >= body * 3, "the head band: {head} against {body}");
    // Running, a bolt action does not fire; walking, it does.
    let (world, mut zone, a, b) = gun_duel(0.0, 2000.0);
    run(
        &mut zone,
        &world,
        &[(a, held(0.0, 1.0, 0, 0)), (b, input(180.0, 0.0, 0))],
        30,
    );
    tick(
        &mut zone,
        &world,
        &[
            (a, held(0.0, 1.0, buttons::PRIMARY, 0)),
            (b, input(180.0, 0.0, 0)),
        ],
        0,
    );
    run(
        &mut zone,
        &world,
        &[(a, held(0.0, 1.0, 0, 0)), (b, input(180.0, 0.0, 0))],
        2,
    );
    assert_eq!(bolts(&zone), 0, "no shot at a run");
    run(
        &mut zone,
        &world,
        &[(a, held(0.0, 0.0, 0, 0)), (b, input(180.0, 0.0, 0))],
        20,
    );
    tick(
        &mut zone,
        &world,
        &[
            (a, held(0.0, 0.0, buttons::PRIMARY, 0)),
            (b, input(180.0, 0.0, 0)),
        ],
        0,
    );
    run(
        &mut zone,
        &world,
        &[(a, held(0.0, 0.0, 0, 0)), (b, input(180.0, 0.0, 0))],
        2,
    );
    assert_eq!(bolts(&zone), 1, "a shot standing");
}

#[test]
fn the_knife_in_hand_swings_and_a_switch_drops_a_reload() {
    let (world, mut zone, a, b) = gun_duel(0.0, 48.0);
    let knife = zone.player(a).unwrap().sheet.kit.knife.unwrap();
    run(
        &mut zone,
        &world,
        &[(a, held(0.0, 0.0, 0, 2)), (b, input(180.0, 0.0, 0))],
        2,
    );
    tick(
        &mut zone,
        &world,
        &[
            (a, held(0.0, 0.0, buttons::PRIMARY, 2)),
            (b, input(180.0, 0.0, 0)),
        ],
        0,
    );
    run(
        &mut zone,
        &world,
        &[(a, held(0.0, 0.0, 0, 2)), (b, input(180.0, 0.0, 0))],
        1,
    );
    assert_eq!(running(&zone, a), Some(knife));
    run(
        &mut zone,
        &world,
        &[(a, held(0.0, 0.0, 0, 2)), (b, input(180.0, 0.0, 0))],
        14,
    );
    assert_eq!(hits(&zone, HitKind::Melee), 1);
    assert_eq!(bolts(&zone), 0);
    // The pistol, a reload begun, then the knife: the reload is dropped.
    run(
        &mut zone,
        &world,
        &[(a, held(0.0, 0.0, 0, 1)), (b, input(180.0, 0.0, 0))],
        30,
    );
    tick(
        &mut zone,
        &world,
        &[
            (a, held(0.0, 0.0, buttons::PRIMARY, 1)),
            (b, input(180.0, 0.0, 0)),
        ],
        0,
    );
    run(
        &mut zone,
        &world,
        &[(a, held(0.0, 0.0, 0, 1)), (b, input(180.0, 0.0, 0))],
        14,
    );
    tick(
        &mut zone,
        &world,
        &[
            (a, held(0.0, 0.0, buttons::RELOAD, 1)),
            (b, input(180.0, 0.0, 0)),
        ],
        0,
    );
    run(
        &mut zone,
        &world,
        &[(a, held(0.0, 0.0, 0, 1)), (b, input(180.0, 0.0, 0))],
        2,
    );
    let p = zone.player(a).unwrap();
    assert!(p.mover.reloading(p.last_input_tick));
    run(
        &mut zone,
        &world,
        &[(a, held(0.0, 0.0, 0, 2)), (b, input(180.0, 0.0, 0))],
        2,
    );
    let p = zone.player(a).unwrap();
    assert!(!p.mover.guns[1].reload_until.is_some());
    assert_eq!(gun(&zone, a, 1).magazine, 7);
}

// ---------- MODES.md: the RPG mode (15c) ----------

fn at(target: u32, input: Input) -> Input {
    Input { target, ..input }
}

/// A crossbow build (range 600 by content) for the aimed-bolt tests: the frostweaver's
/// kit with the bow for the shard, since no preset ships a crossbow (MATRIX.md 15).
fn crossbow_build(pack: &ContentPack) -> Build {
    let mut b = pack.build("frostweaver").unwrap().clone();
    b.primary = pack.find("crossbow").unwrap();
    b.validate(pack).unwrap();
    b
}

#[test]
fn a_target_action_turns_the_body_and_leads_the_bolt_within_range_and_sight() {
    // The crossbow (range 600 by content) faces away from a blade 400 u off
    // that walks across its line; with the blade as the target the bolt is aimed by the
    // zone, led to where the blade will be, and lands.
    let pack = test_content::pack(RATE);
    let world = BoxWorld::floor();
    let mut zone = zone_with(vec![
        (Vec3::new(0.0, 0.0, REST_Z), 180.0),
        (Vec3::new(400.0, -60.0, REST_Z), 90.0),
    ]);
    let shooter = zone.add_player_at(crossbow_build(&pack), 1, Vec3::new(0.0, 0.0, REST_Z), 180.0);
    let runner = zone.add_player_at(
        pack.build("blade").unwrap().clone(),
        2,
        Vec3::new(400.0, -60.0, REST_Z),
        90.0,
    );
    // The runner gets going (90 degrees: along +y, across the line of fire).
    run(
        &mut zone,
        &world,
        &[
            (shooter, input(180.0, 0.0, 0)),
            (runner, input(90.0, 1.0, 0)),
        ],
        20,
    );
    tick(
        &mut zone,
        &world,
        &[
            (shooter, at(runner, input(180.0, 0.0, buttons::PRIMARY))),
            (runner, input(90.0, 1.0, 0)),
        ],
        0,
    );
    run(
        &mut zone,
        &world,
        &[
            (shooter, input(180.0, 0.0, 0)),
            (runner, input(90.0, 1.0, 0)),
        ],
        2,
    );
    let p = zone.player(shooter).unwrap();
    assert!(p.mover.lock_yaw.is_some(), "the body turned to its target");
    assert!(
        p.mover.yaw.abs() < 20.0,
        "faces the runner, not 180: {}",
        p.mover.yaw
    );
    // (The crossbow lets go 150 ms into its script.)
    run(
        &mut zone,
        &world,
        &[
            (shooter, input(180.0, 0.0, 0)),
            (runner, input(90.0, 1.0, 0)),
        ],
        10,
    );
    assert_eq!(bolts(&zone), 1);
    let pr = zone.projectiles().last().expect("the bolt");
    let dir = pr.vel.normalize();
    assert!(
        dir.x > 0.9,
        "flies toward the runner, not where the view looked: {dir:?}"
    );
    assert!(dir.y > 0.0, "led ahead of it: {dir:?}");
    run(
        &mut zone,
        &world,
        &[
            (shooter, input(180.0, 0.0, 0)),
            (runner, input(90.0, 1.0, 0)),
        ],
        40,
    );
    assert_eq!(hits(&zone, HitKind::Projectile), 1, "the led bolt lands");
}

#[test]
fn a_target_out_of_range_is_still_aimed_at_and_one_out_of_sight_is_not() {
    let pack = test_content::pack(RATE);
    // Out of range: 900 u for a crossbow of 600. The client judges the range before it
    // presses, and its picture lags the zone's by a stride: a press let go at the edge
    // still turns the body and flies at the target, never the camera's way (the
    // director 2026-10-19).
    let mut world = BoxWorld::floor();
    let mut zone = zone_with(vec![
        (Vec3::new(0.0, 0.0, REST_Z), 180.0),
        (Vec3::new(900.0, 0.0, REST_Z), 180.0),
    ]);
    let shooter = zone.add_player_at(crossbow_build(&pack), 1, Vec3::new(0.0, 0.0, REST_Z), 180.0);
    let far = zone.add_player_at(
        pack.build("blade").unwrap().clone(),
        2,
        Vec3::new(900.0, 0.0, REST_Z),
        180.0,
    );
    run(
        &mut zone,
        &world,
        &[(shooter, input(180.0, 0.0, 0)), (far, input(180.0, 0.0, 0))],
        2,
    );
    tick(
        &mut zone,
        &world,
        &[
            (shooter, at(far, input(180.0, 0.0, buttons::PRIMARY))),
            (far, input(180.0, 0.0, 0)),
        ],
        0,
    );
    run(
        &mut zone,
        &world,
        &[(shooter, input(180.0, 0.0, 0)), (far, input(180.0, 0.0, 0))],
        2,
    );
    let p = zone.player(shooter).unwrap();
    assert!(
        p.mover.yaw.abs() < 1.0,
        "turned to the far target: {}",
        p.mover.yaw
    );
    run(
        &mut zone,
        &world,
        &[(shooter, input(180.0, 0.0, 0)), (far, input(180.0, 0.0, 0))],
        10,
    );
    let dir = zone.projectiles().last().expect("a bolt").vel.normalize();
    assert!(
        dir.x > 0.9,
        "flies at the far target, not where the view looked: {dir:?}"
    );
    // Out of sight: a wall between, at 300 u.
    world.push(
        Vec3::new(140.0, -256.0, 0.0),
        Vec3::new(160.0, 256.0, 200.0),
    );
    let mut zone = zone_with(vec![
        (Vec3::new(0.0, 0.0, REST_Z), 180.0),
        (Vec3::new(300.0, 0.0, REST_Z), 180.0),
    ]);
    let shooter = zone.add_player_at(crossbow_build(&pack), 1, Vec3::new(0.0, 0.0, REST_Z), 180.0);
    let hidden = zone.add_player_at(
        pack.build("blade").unwrap().clone(),
        2,
        Vec3::new(300.0, 0.0, REST_Z),
        180.0,
    );
    run(
        &mut zone,
        &world,
        &[
            (shooter, input(180.0, 0.0, 0)),
            (hidden, input(180.0, 0.0, 0)),
        ],
        2,
    );
    tick(
        &mut zone,
        &world,
        &[
            (shooter, at(hidden, input(180.0, 0.0, buttons::PRIMARY))),
            (hidden, input(180.0, 0.0, 0)),
        ],
        0,
    );
    run(
        &mut zone,
        &world,
        &[
            (shooter, input(180.0, 0.0, 0)),
            (hidden, input(180.0, 0.0, 0)),
        ],
        2,
    );
    assert!(
        zone.player(shooter).unwrap().mover.lock_yaw.is_none(),
        "unseen: not turned to"
    );
}

#[test]
fn a_target_action_with_a_melee_arc_swings_at_a_body_behind() {
    let (world, mut zone, a, b) = duel(180.0, 48.0);
    // Facing away, the sword pressed with the other as the target: the body turns and
    // the blow lands.
    run(
        &mut zone,
        &world,
        &[(a, input(180.0, 0.0, 0)), (b, input(180.0, 0.0, 0))],
        2,
    );
    tick(
        &mut zone,
        &world,
        &[
            (a, at(b, input(180.0, 0.0, buttons::PRIMARY))),
            (b, input(180.0, 0.0, 0)),
        ],
        0,
    );
    run(
        &mut zone,
        &world,
        &[(a, input(180.0, 0.0, 0)), (b, input(180.0, 0.0, 0))],
        16,
    );
    assert_eq!(hits(&zone, HitKind::Melee), 1);
    let p = zone.player(a).unwrap();
    assert!(
        p.mover.yaw.abs() < 1.0 || p.mover.lock_yaw.is_none(),
        "{}",
        p.mover.yaw
    );
}

#[test]
fn an_aimed_area_goes_under_its_target() {
    // The frostweaver's nova is aimed (`Origin::Aim`); with the dummy as the target it is
    // put at the dummy's feet, 400 u off, though the caster looks the other way.
    let pack = test_content::pack(RATE);
    let world = BoxWorld::floor();
    let mut zone = zone_with(vec![
        (Vec3::new(0.0, 0.0, REST_Z), 180.0),
        (Vec3::new(400.0, 0.0, REST_Z), 180.0),
    ]);
    let caster = zone.add_player_at(
        pack.build("frostweaver").unwrap().clone(),
        1,
        Vec3::new(0.0, 0.0, REST_Z),
        180.0,
    );
    let mark = zone.add_player_at(
        pack.build("blade").unwrap().clone(),
        2,
        Vec3::new(400.0, 0.0, REST_Z),
        180.0,
    );
    let kit = &zone.player(caster).unwrap().sheet.kit;
    let nova_slot = kit
        .actives
        .iter()
        .flatten()
        .position(|&k| {
            kit.abilities[k as usize]
                .steps
                .iter()
                .any(|s| matches!(&s.verb, crate::vocab::Verb::AreaEffect(ae) if matches!(ae.origin, crate::vocab::Origin::Aim { .. })))
        })
        .map(|i| i as u8 + 1);
    let Some(slot) = nova_slot else {
        // The fixture's nova is not aimed: nothing to test here.
        return;
    };
    let range = kit.abilities[kit.actives[slot as usize - 1].unwrap() as usize].range;
    assert!(range >= 400.0, "the nova reaches: {range}");
    run(
        &mut zone,
        &world,
        &[(caster, input(180.0, 0.0, 0)), (mark, input(180.0, 0.0, 0))],
        2,
    );
    tick(
        &mut zone,
        &world,
        &[
            (caster, at(mark, active(180.0, 0.0, slot))),
            (mark, input(180.0, 0.0, 0)),
        ],
        0,
    );
    run(
        &mut zone,
        &world,
        &[(caster, input(180.0, 0.0, 0)), (mark, input(180.0, 0.0, 0))],
        30,
    );
    let area = zone.areas().iter().chain(zone.areas().iter()).next();
    let placed = zone
        .events
        .iter()
        .any(|e| matches!(e, ZoneEvent::AreaSpawned { .. }));
    assert!(placed, "the nova was cast");
    if let Some(a) = area {
        assert!(
            (a.origin.truncate() - Vec2::new(400.0, 0.0)).length() < 40.0,
            "under the mark: {:?}",
            a.origin
        );
    }
    assert!(hits(&zone, HitKind::Area) >= 1, "it struck the mark");
}

#[test]
fn a_frostweavers_shard_with_a_standing_target_flies_at_it() {
    // The frostweaver faces away (180) from a blade standing 300 u along +x; the shard
    // pressed with the blade as the target leaves toward the blade. (The director saw
    // it fly the camera's way on 2026-10-08: that was the client's tracer, the zone's
    // bolt was led as this says.)
    let pack = test_content::pack(RATE);
    let world = BoxWorld::floor();
    let mut zone = zone_with(vec![
        (Vec3::new(0.0, 0.0, REST_Z), 180.0),
        (Vec3::new(300.0, 0.0, REST_Z), 180.0),
    ]);
    let caster = zone.add_player_at(
        pack.build("frostweaver").unwrap().clone(),
        1,
        Vec3::new(0.0, 0.0, REST_Z),
        180.0,
    );
    let dummy = zone.add_player_at(
        pack.build("blade").unwrap().clone(),
        2,
        Vec3::new(300.0, 0.0, REST_Z),
        180.0,
    );
    let idle = |_: u32| input(180.0, 0.0, 0);
    run(&mut zone, &world, &[(caster, idle(0)), (dummy, idle(0))], 2);
    tick(
        &mut zone,
        &world,
        &[
            (caster, at(dummy, input(180.0, 0.0, buttons::PRIMARY))),
            (dummy, idle(0)),
        ],
        0,
    );
    // The body turns to the dummy for the script; the shard leaves 150 ms into it.
    run(&mut zone, &world, &[(caster, idle(0)), (dummy, idle(0))], 2);
    let p = zone.player(caster).unwrap();
    assert!(p.mover.yaw.abs() < 5.0, "faces the dummy: {}", p.mover.yaw);
    run(
        &mut zone,
        &world,
        &[(caster, idle(0)), (dummy, idle(0))],
        12,
    );
    let dir = zone
        .projectiles()
        .last()
        .expect("the shard")
        .vel
        .normalize();
    assert!(dir.x > 0.95, "flies at the dummy: {dir:?}");
    run(
        &mut zone,
        &world,
        &[(caster, idle(0)), (dummy, idle(0))],
        20,
    );
    assert_eq!(hits(&zone, HitKind::Projectile), 1, "the shard lands");
}

#[test]
fn a_frostweavers_shard_lands_on_a_walking_target_seen_a_round_trip_ago() {
    // The blade walks across the frostweaver's front, 300 u out, at its full pace. The
    // caster's inputs claim a view 8 ticks old, as a client's do (a 6-tick interpolation
    // delay and the half round trip), so the zone spawns the shard at that tick and steps
    // it forward. Until 2026-10-08 the lead was taken from where the target stood *now*
    // while the bolt left from 8 ticks ago: it arrived 8 ticks before the target did, a
    // body's width short of a walker, and the director saw his shards miss anyone who
    // moved (while the client's tracer, led from the same old view, flew true).
    let pack = test_content::pack(RATE);
    let world = BoxWorld::floor();
    let mut zone = zone_with(vec![
        (Vec3::new(0.0, 0.0, REST_Z), 0.0),
        (Vec3::new(300.0, 0.0, REST_Z), 90.0),
    ]);
    let caster = zone.add_player_at(
        pack.build("frostweaver").unwrap().clone(),
        1,
        Vec3::new(0.0, 0.0, REST_Z),
        0.0,
    );
    let walker = zone.add_player_at(
        pack.build("blade").unwrap().clone(),
        2,
        Vec3::new(300.0, 0.0, REST_Z),
        90.0,
    );
    let walk = input(90.0, 1.0, 0);
    let idle = input(0.0, 0.0, 0);
    // The walker gets up to pace.
    run(&mut zone, &world, &[(caster, idle), (walker, walk)], 30);
    let pace = zone.player(walker).unwrap().mover.mv.velocity.length();
    assert!(pace > 200.0, "the blade walks at {pace}");
    let viewed = |zone: &Zone| zone.tick.wrapping_sub(8);
    let v = viewed(&zone);
    tick(
        &mut zone,
        &world,
        &[
            (caster, at(walker, input(0.0, 0.0, buttons::PRIMARY))),
            (walker, walk),
        ],
        v,
    );
    for _ in 0..60 {
        let v = viewed(&zone);
        tick(&mut zone, &world, &[(caster, idle), (walker, walk)], v);
    }
    assert_eq!(
        hits(&zone, HitKind::Projectile),
        1,
        "the shard lands on the walker"
    );
}

/// What a body's health lost or won over a patch of the briar whose damage hits `hurts`, laid
/// over the caster, one of its side and a foe, each hurt to begin with: (how many ticks of a
/// blow of an area it took, whether it had Regen, by how much its health moved).
fn in_a_briar(hurts: Hurts) -> [(usize, bool, i32); 3] {
    let world = BoxWorld::floor();
    let mut pack = test_content::pack(RATE);
    let row = pack.find("briar").unwrap() as usize;
    for step in &mut pack.abilities[row].ability.steps {
        if let Verb::AreaEffect(area) = &mut step.verb {
            area.hurts = hurts;
        }
    }
    let mut zone = Zone::new(RATE, 1, Vec::new(), pack);
    let shaman = zone.content.build("shaman").unwrap().clone();
    let blade = zone.content.build("blade").unwrap().clone();
    let caster = zone.add_player_at(shaman, 1, Vec3::new(0.0, 0.0, REST_Z), 0.0);
    // The patch lands where the caster looks: pitch 30 down puts it 80 u ahead (the
    // sanctuary's test above); a circle of 140 u holds all three.
    let ally = zone.add_player_at(blade.clone(), 1, Vec3::new(80.0, 60.0, REST_Z), 0.0);
    let enemy = zone.add_player_at(blade, 2, Vec3::new(80.0, -60.0, REST_Z), 0.0);
    let all = [caster, ally, enemy];
    let begins = all.map(|id| {
        let p = zone.player_mut(id).unwrap();
        p.health -= 30;
        p.health
    });
    let still = input(0.0, 0.0, 0);
    // The patch is placed when the cast's step fires (300 ms in), where the caster looks
    // then: the caster keeps looking down.
    let down = Input {
        pitch: 30.0,
        ..still
    };
    // The briar is the shaman's second active, after the Sorceress's haste.
    let cast = Input { ability: 2, ..down };
    let mut was = all.map(|_| (0, false));
    for t in 0..RATE.ms_to_ticks(3_800) {
        let mine = if t == 0 { cast } else { down };
        zone.events.clear();
        tick(
            &mut zone,
            &world,
            &[(caster, mine), (ally, still), (enemy, still)],
            t,
        );
        for (id, was) in all.into_iter().zip(&mut was) {
            let blow = |e: &&ZoneEvent| matches!(e, ZoneEvent::Hit { target, kind: HitKind::Area, .. } if *target == id);
            was.0 += zone.events.iter().filter(blow).count();
            was.1 |= zone.player(id).unwrap().mover.statuses.has(Status::Regen);
        }
    }
    let now = all.map(|id| zone.player(id).unwrap().health);
    std::array::from_fn(|i| (was[i].0, was[i].1, now[i] - begins[i]))
}

/// MATRIX.md 17, VOCABULARY.md 5.3, 5.4 (the director, 2026-12-29: "fix briar patch self
/// inflicting damage and ally damage"): the briar's thorns are for the foes, its Regen for the
/// caster and the caster's side. An area that does not say whom it hurts hurts everyone.
#[test]
fn a_briar_hurts_the_foes_and_feeds_its_own_side() {
    let pack = test_content::pack(RATE);
    let says = |key: &str| {
        let row = &pack.abilities[pack.find(key).unwrap() as usize].ability;
        row.steps.iter().find_map(|s| match &s.verb {
            Verb::AreaEffect(area) => Some(area.hurts),
            _ => None,
        })
    };
    assert_eq!(says("briar"), Some(Hurts::Foes));
    assert_eq!(says("slam"), Some(Hurts::default()));
    let [caster, ally, enemy] = in_a_briar(Hurts::Foes);
    for (who, own) in [("the caster", caster), ("its mate", ally)] {
        assert_eq!((own.0, own.1), (0, true), "{who} is fed and not torn");
        assert!(own.2 >= 6, "{who}: {} healed in three seconds", own.2);
    }
    assert_eq!((enemy.0, enemy.1), (4, false), "a foe is torn and not fed");
    assert!(enemy.2 < 0, "{}", enemy.2);
    // As every area was before the word, and is without it.
    let everyone = in_a_briar(Hurts::Everyone);
    assert_eq!(
        everyone.map(|b| b.0),
        [4, 4, 4],
        "the thorns tear all three"
    );
    assert_eq!(everyone.map(|b| b.1), [true, true, false]);
    assert!(everyone[0].2 < caster.2 && everyone[1].2 < ally.2);
    assert_eq!(everyone[2], enemy);
    // In the wild everybody is of one team and the parties are the sides: a person's own is
    // his id, a creature's, a dummy's too, is 0; so a dummy is a foe, and a lent squad is not.
    let (person, dummy) = ((TEAM_WILD, 7), (TEAM_WILD, 0));
    assert!(other_side(person, dummy) && !other_side(person, (TEAM_WILD, 7)));
}

/// VOCABULARY.md 5.3 (2026-12-31): an area that is for the foes lays its harms on them alone,
/// as it does its damage: Venom Cloud, shot to where its caster looks, bleeds the foe that
/// stands in it and neither the caster nor its side; and it begins when its arrow has landed.
#[test]
fn a_venom_cloud_bleeds_the_foes_alone_once_it_has_landed() {
    let world = BoxWorld::floor();
    let mut zone = Zone::new(RATE, 1, Vec::new(), test_content::pack(RATE));
    let shade = zone.content.build("shade").unwrap().clone();
    let blade = zone.content.build("blade").unwrap().clone();
    let caster = zone.add_player_at(shade, 1, Vec3::new(0.0, 0.0, REST_Z), 0.0);
    // (It lands some 80 u ahead of one that looks 30 down; its round is 96 u.)
    let ally = zone.add_player_at(blade.clone(), 1, Vec3::new(80.0, 50.0, REST_Z), 0.0);
    let enemy = zone.add_player_at(blade, 2, Vec3::new(80.0, -50.0, REST_Z), 0.0);
    let all = [caster, ally, enemy];
    let still = input(0.0, 0.0, 0);
    let down = Input {
        pitch: 30.0,
        ..still
    };
    // The cloud is the shade's fourth active, after its body's own skill.
    let cast = Input { ability: 4, ..down };
    let mut first = [None; 3];
    for t in 0..RATE.ms_to_ticks(3_000) {
        let mine = if t == 0 { cast } else { down };
        let frames = [(caster, mine), (ally, still), (enemy, still)];
        tick(&mut zone, &world, &frames, t);
        for (id, first) in all.into_iter().zip(&mut first) {
            let bleeds = zone.player(id).unwrap().mover.statuses.has(Status::Bleed);
            if bleeds && first.is_none() {
                *first = Some(t);
            }
        }
    }
    assert_eq!((first[0], first[1]), (None, None), "its own side is spared");
    let landed = first[2].expect("the foe in it bleeds");
    // Let go at 200 ms, 450 ms in the air.
    assert!(landed >= RATE.ms_to_ticks(640), "at {landed}");
    assert!(landed <= RATE.ms_to_ticks(1_700), "at {landed}");
}

/// MATRIX.md 8, 16: a bellow taunts every enemy in earshot and no ally. A taunted body
/// is turned to the roarer and held there whatever its frames say, until the taunt is
/// out; the second within ten seconds lasts half (MODES.md 4.5).
#[test]
fn a_bellow_turns_enemies_to_the_roarer_and_not_allies() {
    let world = BoxWorld::floor();
    let spawns = vec![
        Spawn {
            origin: Vec3::new(0.0, 0.0, REST_Z),
            yaw: 0.0,
            team: 1,
        },
        Spawn {
            origin: Vec3::new(0.0, 0.0, REST_Z),
            yaw: 0.0,
            team: 2,
        },
    ];
    let mut zone = Zone::new(RATE, 1, spawns, test_content::pack(RATE));
    let mut ironclad = zone.content.build("ironclad").unwrap().clone();
    ironclad.actives[1] = zone.content.find("bellow").unwrap();
    let blade = zone.content.build("blade").unwrap().clone();
    let roarer = zone.add_player_at(ironclad, 1, Vec3::new(0.0, 0.0, REST_Z), 0.0);
    let ally = zone.add_player_at(blade.clone(), 1, Vec3::new(0.0, 120.0, REST_Z), 0.0);
    let enemy = zone.add_player_at(blade.clone(), 2, Vec3::new(200.0, 0.0, REST_Z), 0.0);
    let far = zone.add_player_at(blade, 2, Vec3::new(400.0, 0.0, REST_Z), 0.0);
    // Everybody looks east (yaw 0); the roarer bellows (active slot 2).
    let east = input(0.0, 0.0, 0);
    tick(
        &mut zone,
        &world,
        &[
            (roarer, active(0.0, 0.0, 2)),
            (ally, east),
            (enemy, east),
            (far, east),
        ],
        0,
    );
    run(
        &mut zone,
        &world,
        &[(roarer, east), (ally, east), (enemy, east), (far, east)],
        30,
    );
    let e = zone.player(enemy).unwrap();
    assert!(
        e.mover.statuses.has(Status::Taunt),
        "the enemy in earshot is taunted: roarer {:?} {:?} areas {}",
        zone.player(roarer).unwrap().mover.script,
        zone.player(roarer)
            .unwrap()
            .mover
            .statuses
            .active()
            .collect::<Vec<_>>(),
        zone.areas().len()
    );
    assert_eq!(e.mover.statuses.taunted_by(), Some(roarer));
    // Its frames say east; its body faces west, to the roarer.
    assert!(
        (e.mover.yaw - 180.0).abs() < 1.0,
        "turned to the roarer: yaw {}",
        e.mover.yaw
    );
    assert!(e.mover.lock_yaw.is_some());
    assert!(
        !zone.player(ally).unwrap().mover.statuses.has(Status::Taunt),
        "an ally is not"
    );
    assert!(
        !zone.player(far).unwrap().mover.statuses.has(Status::Taunt),
        "nor a body out of earshot"
    );
    assert!(
        zone.player(roarer)
            .unwrap()
            .mover
            .statuses
            .has(Status::Fortify),
        "the roarer braces"
    );
    // When the taunt is out (2.5 s by the blade's duration factor), the frames' yaw
    // holds again.
    let left = tick_delta(
        e.mover.statuses.get(Status::Taunt).unwrap().until,
        e.last_input_tick,
    )
    .max(0) as usize;
    run(
        &mut zone,
        &world,
        &[(roarer, east), (ally, east), (enemy, east), (far, east)],
        left + 3,
    );
    let e = zone.player(enemy).unwrap();
    assert!(!e.mover.statuses.has(Status::Taunt));
    assert!(e.mover.yaw.abs() < 1.0, "free again: yaw {}", e.mover.yaw);
    // The second taunt within ten seconds lasts half (MODES.md 4.5).
    let s = zone.content.abilities[zone.content.find("bellow").unwrap() as usize]
        .ability
        .steps[0]
        .clone();
    let crate::vocab::Verb::AreaEffect(a) = &s.verb else {
        panic!("the roar is an area")
    };
    let full = a.effects[0].duration;
    zone.apply_status(enemy, roarer, &a.effects[0]);
    let e = zone.player(enemy).unwrap();
    let left = tick_delta(
        e.mover.statuses.get(Status::Taunt).unwrap().until,
        e.last_input_tick,
    );
    let scaled = (full as f32 * e.sheet.derived.status_duration).round() as i32;
    assert!(
        (left - scaled / 2).abs() <= 1,
        "half: {left} of {scaled} ({full} by the verb)"
    );
}

/// SPR's floor on a status (MATRIX.md 24, 2026-12-23): Break Armor's twelve seconds of
/// Expose stay at least six tenths of that on every body with all thirty points in SPR,
/// the Elder at 39 the highest there is.
#[test]
fn break_armor_lasts_at_least_six_tenths_on_any_body() {
    use crate::vocab::Verb;
    let pack = test_content::pack(RATE);
    let form = &pack.abilities[pack.find("break_armor").unwrap() as usize];
    let expose = form
        .ability
        .steps
        .iter()
        .find_map(|s| match &s.verb {
            Verb::ApplyStatus(a) if a.status == Status::Expose => Some(*a),
            _ => None,
        })
        .expect("Break Armor exposes");
    assert_eq!(expose.duration, RATE.ms_to_ticks(12_000));
    let mut highest = 0;
    for (i, body) in pack.bodies.iter().enumerate() {
        let mut attributes = body.floors;
        attributes.spr += Attributes::FREE_POINTS as u8;
        highest = highest.max(attributes.spr);
        let build = Build::of_body(
            &pack,
            i as u16,
            crate::vocab::Mode::Action,
            attributes,
            Aspects::NONE,
            Vec::new(),
        )
        .unwrap();
        build.validate(&pack).expect("a player can be this");
        let (_, mut zone, ids) = arena_with(vec![
            (phase2_build(&pack), Vec3::new(0.0, 0.0, REST_Z), 0.0),
            (build, Vec3::new(100.0, 0.0, REST_Z), 180.0),
        ]);
        zone.apply_status(ids[1], ids[0], &expose);
        let p = zone.player(ids[1]).unwrap();
        let slot = p.mover.statuses.get(Status::Expose).expect("exposed");
        let lasts = tick_delta(slot.until, p.last_input_tick);
        let least = (expose.duration as f32 * 0.6).round() as i32;
        assert!(
            lasts >= least,
            "{} at SPR {}: {lasts} ticks of {}",
            body.key,
            attributes.spr,
            expose.duration
        );
    }
    assert_eq!(highest, 39, "the Elder's");
}

/// The kit on the item bar (MODES.md 11.3, LOOK.md 3.2): a press of `USE` naming its cell,
/// on the ground with a kit carried and the hands free, begins a use of 1,500 ms that ends
/// with one kit fewer, 50 healed and `ItemUsed` said; at full health the zone clears it the
/// same tick; in the air, with the hands busy or with an empty cell it begins nothing, and
/// `item_refusal` says which; a refused press is not kept; a cell is used by its own key.
#[test]
fn a_kit_heals_when_pressed_with_free_hands_and_a_refused_press_says_why() {
    let (world, mut zone, a, b) = gun_duel(0.0, 400.0);
    let quiet = [(a, held(0.0, 0.0, 0, 0)), (b, input(180.0, 0.0, 0))];
    // The kit sits on the first cell (`F`): a `USE` names it, or names no cell at all.
    let use_cell = |slot: u8, h: u8| Input {
        use_slot: slot,
        ..held(0.0, 0.0, buttons::USE, h)
    };
    let press = [(a, use_cell(1, 0)), (b, input(180.0, 0.0, 0))];
    let press_b = [(a, held(0.0, 0.0, 0, 0)), (b, use_cell(0, 0))];
    run(&mut zone, &world, &quiet, 5);
    let a_mover = |zone: &Zone| zone.player(a).unwrap().mover;
    let refusal = |zone: &Zone, id: EntityId, cell: usize| {
        let p = zone.player(id).unwrap();
        item_refusal(
            &p.mover,
            cell,
            p.last_input_tick,
            p.mover.statuses.staggered(),
        )
    };
    assert_eq!(a_mover(&zone).bar, [2, 0, 0, 0]);
    assert_eq!(refusal(&zone, a, 0), None, "two kits, on the ground, idle");
    assert_eq!(
        refusal(&zone, a, 1),
        Some(ItemRefusal::Empty),
        "nothing on the second cell"
    );
    assert_eq!(refusal(&zone, b, 0), Some(ItemRefusal::Empty));
    assert_eq!(ItemRefusal::Empty.word(), "nothing to use");
    assert_eq!(
        (bar_cell(0), bar_cell(1), bar_cell(4), bar_cell(5)),
        (Some(0), Some(0), Some(3), None)
    );

    // At full health: the mover begins it and the zone clears it the same tick.
    tick(&mut zone, &world, &press, 0);
    run(&mut zone, &world, &quiet, 1);
    let p = zone.player(a).unwrap();
    assert!(
        p.mover.use_until.is_none() && p.mover.bar[0] == 2,
        "at full health nothing is begun"
    );
    run(&mut zone, &world, &quiet, 2);
    // An empty cell: nothing, whatever the health.
    zone.player_mut(b).unwrap().health -= 300;
    tick(&mut zone, &world, &press_b, 0);
    run(&mut zone, &world, &quiet, 1);
    assert!(zone.player(b).unwrap().mover.use_until.is_none());
    run(&mut zone, &world, &quiet, 2);

    // Hurt: the press begins a use; 1,500 ms later one kit is gone, 50 is healed, and
    // the zone said so.
    zone.player_mut(a).unwrap().health -= 300;
    let before = zone.player(a).unwrap().health;
    tick(&mut zone, &world, &press, 0);
    run(&mut zone, &world, &quiet, 1);
    let p = zone.player(a).unwrap();
    assert_eq!(
        p.mover.using_item(p.last_input_tick),
        Some(0),
        "the use began"
    );
    assert_eq!(p.anim, anim::USE);
    let ticks = kit_use_ticks(RATE.dt()) as usize;
    assert_eq!(ticks, RATE.ms_to_ticks(KIT_USE_MS) as usize);
    run(&mut zone, &world, &quiet, ticks - 3);
    let p = zone.player(a).unwrap();
    assert!(
        p.mover.using_item(p.last_input_tick).is_some(),
        "still at it"
    );
    assert_eq!(
        refusal(&zone, a, 0),
        Some(ItemRefusal::Using),
        "a second press during the use"
    );
    assert_eq!(p.health, before, "the heal comes at the end");
    run(&mut zone, &world, &quiet, 4);
    let p = zone.player(a).unwrap();
    assert!(p.mover.using_item(p.last_input_tick).is_none());
    assert_eq!((p.mover.bar[0], p.health), (1, before + 50));
    assert_eq!(
        zone.events
            .iter()
            .filter(|e| matches!(e, ZoneEvent::ItemUsed { id, cell: 0 } if *id == a))
            .count(),
        1
    );
    assert!(zone.events.iter().any(|e| matches!(
        e,
        ZoneEvent::Healed { target, source, amount: 50 } if *target == a && *source == a
    )));

    // Hands busy: the pistol fires one and reloads on `R`; a press during the reload
    // begins nothing and is not kept for when the hands are free.
    let pistol = |b_: u16| [(a, held(0.0, 0.0, b_, 1)), (b, input(180.0, 0.0, 0))];
    tick(&mut zone, &world, &pistol(0), 0);
    tick(&mut zone, &world, &pistol(buttons::PRIMARY), 0);
    tick(&mut zone, &world, &pistol(0), 0);
    tick(&mut zone, &world, &pistol(buttons::RELOAD), 0);
    tick(
        &mut zone,
        &world,
        &[(a, use_cell(1, 1)), (b, input(180.0, 0.0, 0))],
        0,
    );
    run(&mut zone, &world, &pistol(0), 1);
    let p = zone.player(a).unwrap();
    assert!(p.mover.reloading(p.last_input_tick), "the pistol reloads");
    assert_eq!(refusal(&zone, a, 0), Some(ItemRefusal::Reloading));
    assert_eq!(ItemRefusal::Reloading.word(), "reloading");
    assert!(
        p.mover.use_until.is_none(),
        "nothing begun with the hands busy"
    );
    run(&mut zone, &world, &pistol(0), 200);
    let p = zone.player(a).unwrap();
    assert!(
        !p.mover.reloading(p.last_input_tick) && p.mover.script.is_none(),
        "the hands are free again"
    );
    assert!(
        p.mover.use_until.is_none(),
        "the refused press was not kept"
    );
    assert_eq!(p.mover.bar[0], 1);
    // In a move of the body's (the command stance is the shortest to stand in).
    let mut m = p.mover;
    m.command_until = p.last_input_tick.wrapping_add(3);
    assert_eq!(
        item_refusal(&m, 0, p.last_input_tick, false),
        Some(ItemRefusal::Moving)
    );
    run(&mut zone, &world, &quiet, 2);

    // In the air: a jump, then the press.
    tick(
        &mut zone,
        &world,
        &[
            (a, held(0.0, 0.0, buttons::JUMP, 0)),
            (b, input(180.0, 0.0, 0)),
        ],
        0,
    );
    tick(&mut zone, &world, &press, 0);
    run(&mut zone, &world, &quiet, 1);
    let p = zone.player(a).unwrap();
    assert!(!p.mover.mv.on_ground, "in the air");
    assert_eq!(refusal(&zone, a, 0), Some(ItemRefusal::InTheAir));
    assert_eq!(ItemRefusal::InTheAir.word(), "not in the air");
    assert!(p.mover.use_until.is_none());
    run(&mut zone, &world, &quiet, 40);
    assert!(zone.player(a).unwrap().mover.mv.on_ground);
    assert_eq!(a_mover(&zone).bar[0], 1, "nothing was used in the air");

    // In a town at 20 Hz the use is the same second and a half, not 96 of its ticks.
    let (world, mut zone, a, b) = gun_duel_at(TickRate::TOWN, 0.0, 400.0);
    assert_eq!(kit_use_ticks(TickRate::TOWN.dt()), 30);
    run(&mut zone, &world, &quiet, 5);
    zone.player_mut(a).unwrap().health -= 300;
    let before = zone.player(a).unwrap().health;
    tick(&mut zone, &world, &press, 0);
    run(&mut zone, &world, &quiet, 1);
    let p = zone.player(a).unwrap();
    assert!(
        p.mover.using_item(p.last_input_tick).is_some(),
        "the use began at 20 Hz"
    );
    run(&mut zone, &world, &quiet, 27);
    let p = zone.player(a).unwrap();
    assert!(
        p.mover.using_item(p.last_input_tick).is_some(),
        "still at it after 1.35 s"
    );
    run(&mut zone, &world, &quiet, 4);
    let p = zone.player(a).unwrap();
    assert!(
        p.mover.using_item(p.last_input_tick).is_none(),
        "done after 1.5 s"
    );
    assert_eq!((p.mover.bar[0], p.health), (1, before + 50));

    // The kit moved to the third cell (the bar is the player's, LOOK.md 3.2): `F` finds
    // nothing, the cell's key uses it; the use ends with `used` for the zone, which heals
    // by the cell.
    zone.set_stacks(
        a,
        &[("kit".to_string(), 1, Some(50))],
        &[None, None, Some("kit".to_string()), None],
    );
    assert_eq!(a_mover(&zone).bar, [0, 0, 1, 0]);
    zone.player_mut(a).unwrap().health -= 300;
    let before = zone.player(a).unwrap().health;
    tick(&mut zone, &world, &press, 0);
    run(&mut zone, &world, &quiet, 1);
    assert!(
        zone.player(a).unwrap().mover.use_until.is_none(),
        "F: nothing to use"
    );
    tick(
        &mut zone,
        &world,
        &[(a, use_cell(3, 0)), (b, input(180.0, 0.0, 0))],
        0,
    );
    run(&mut zone, &world, &quiet, 1);
    let p = zone.player(a).unwrap();
    assert_eq!(p.mover.using_item(p.last_input_tick), Some(2));
    assert!(
        p.mover
            .use_progress(p.last_input_tick, TickRate::TOWN.dt())
            .is_some_and(|f| f < 0.2)
    );
    run(&mut zone, &world, &quiet, 32);
    let p = zone.player(a).unwrap();
    assert_eq!((p.mover.bar, p.health), ([0, 0, 0, 0], before + 50));
    assert!(
        zone.events
            .iter()
            .any(|e| matches!(e, ZoneEvent::ItemUsed { id, cell: 2 } if *id == a))
    );
}

#[test]
fn a_spend_pauses_stamina_for_a_second_at_any_rate() {
    for hz in [64u32, 20] {
        let rate = TickRate::new(hz);
        let world = BoxWorld::floor();
        let spawns = vec![Spawn {
            origin: Vec3::new(0.0, 0.0, REST_Z),
            yaw: 0.0,
            team: 0,
        }];
        let mut zone = Zone::new(rate, 7, spawns, test_content::pack(rate));
        let build = zone.content.build("blade").unwrap().clone();
        let a = zone.add_player_at(build, 0, Vec3::new(0.0, 0.0, REST_Z), 0.0);
        let idle = [(a, input(0.0, 0.0, 0))];
        run(&mut zone, &world, &idle, hz as usize);
        zone.player_mut(a).unwrap().mover.stamina = 5.0;
        run(
            &mut zone,
            &world,
            &[(a, input(0.0, 0.0, buttons::GUARD))],
            1,
        );
        let mut low = f32::MAX;
        let mut back_ms = None;
        for t in 1..=(3 * hz) {
            run(&mut zone, &world, &idle, 1);
            let s = zone.player(a).unwrap().mover.stamina;
            if s < low {
                low = s;
            } else if back_ms.is_none() && s > low {
                back_ms = Some(t * 1000 / hz);
            }
        }
        let back = back_ms.expect("stamina came back");
        assert!(
            (1000..=1150).contains(&back),
            "{hz} Hz: back after {back} ms"
        );
    }
}

/// A blade alone, a second in, its pools empty and 10 HP left.
fn tired_zone() -> (BoxWorld, Zone, EntityId) {
    let world = BoxWorld::floor();
    let mut zone = zone_with(vec![(Vec3::new(0.0, 0.0, REST_Z), 0.0)]);
    let build = zone.content.build("blade").unwrap().clone();
    let a = zone.add_player_at(build, 0, Vec3::new(0.0, 0.0, REST_Z), 0.0);
    run(&mut zone, &world, &[(a, input(0.0, 0.0, 0))], 64);
    let p = zone.player_mut(a).unwrap();
    p.mover.stamina = 0.0;
    p.mover.focus = 0.0;
    p.health = 10;
    (world, zone, a)
}

/// `tired_zone`, and the body sat down.
fn seated_zone() -> (BoxWorld, Zone, EntityId) {
    let (world, mut zone, a) = tired_zone();
    run(&mut zone, &world, &[(a, input(0.0, 0.0, buttons::SIT))], 1);
    (world, zone, a)
}

#[test]
fn a_seated_body_rests_after_three_seconds() {
    let (world, mut zone, a) = seated_zone();
    let idle = [(a, input(0.0, 0.0, 0))];
    run(&mut zone, &world, &idle, 2 * 64);
    let p = zone.player(a).unwrap();
    assert!(p.mover.seated());
    assert_eq!(p.anim, anim::SIT);
    assert_eq!((p.mover.focus, p.health), (0.0, 10), "no rest before 3 s");
    let st = p.mover.stamina;
    let d = p.sheet.derived;
    assert!(
        (st - 2.0 * d.stamina_regen).abs() < 0.2,
        "{st}: standing rate before the rest"
    );
    run(&mut zone, &world, &idle, 3 * 64);
    let p = zone.player(a).unwrap();
    let rested = 2.0 - 2.0 / 64.0;
    assert!(
        (p.mover.focus - rested * d.rest_focus).abs() < 0.1,
        "{}",
        p.mover.focus
    );
    let hp = 10 + (rested * d.rest_health) as i32;
    assert!((p.health - hp).abs() <= 1, "{} vs {hp}", p.health);
    assert!(p.mover.stamina - st > rested * d.rest_stamina);
}

/// SKILLS.md 2.1: a rest shared for five seconds deepens: twice its own every five seconds
/// more, sixteen times at the most.
#[test]
fn a_shared_rest_doubles_every_five_seconds_up_to_sixteen_times() {
    assert_eq!(deep_rest(0.0), 1.0);
    assert_eq!(deep_rest(5.0), 1.0);
    assert!((deep_rest(10.0) - 2.0).abs() < 1e-4);
    assert!((deep_rest(15.0) - 4.0).abs() < 1e-4);
    assert_eq!(deep_rest(25.0), 16.0);
    assert_eq!(deep_rest(600.0), 16.0);
}

/// What a rest that deepened from its fifth second gives in `secs` seconds, in seconds of
/// the rest's own rate.
fn deep_seconds(secs: f32) -> f32 {
    let over = (secs - 5.0).max(0.0);
    secs.min(5.0) + 5.0 / std::f32::consts::LN_2 * ((over / 5.0).exp2() - 1.0)
}

/// SKILLS.md 2.1: somebody alone is all of its party. Its rest is the rest's own for five
/// seconds and deepens then: HP, ST and MP alike.
#[test]
fn a_rest_alone_deepens_after_five_seconds() {
    let (world, mut zone, a) = seated_zone();
    let idle = [(a, input(0.0, 0.0, 0))];
    // Three seconds until it rests, and five of the rest's own.
    run(&mut zone, &world, &idle, 8 * 64);
    let p = zone.player(a).unwrap();
    let d = p.sheet.derived;
    let own = 5.0 - 1.0 / 64.0;
    assert!((p.rest_shared - own).abs() < 0.1, "{}", p.rest_shared);
    let hp = 10 + (own * d.rest_health) as i32;
    assert!((p.health - hp).abs() <= 1, "{} vs {hp}", p.health);
    assert!((p.mover.focus - own * d.rest_focus).abs() < 0.1);
    // Ten seconds more: four times as deep at their end.
    let (focus, health) = (p.mover.focus, p.health);
    run(&mut zone, &world, &idle, 10 * 64);
    let p = zone.player(a).unwrap();
    let gave = deep_seconds(15.0) - deep_seconds(5.0);
    assert!(gave > 21.0, "{gave}");
    let hp = (health as f32 + gave * d.rest_health).min(d.health as f32);
    assert!((p.health as f32 - hp).abs() <= 2.0, "{} vs {hp}", p.health);
    let mp = (focus + gave * d.rest_focus).min(d.focus);
    assert!(
        (p.mover.focus - mp).abs() < 0.3,
        "{} vs {mp}",
        p.mover.focus
    );
}

/// SKILLS.md 2.1: with somebody of the party on its feet the rest is the rest's own, however
/// long; it deepens once the last one rests too, for both. A companion is not asked.
#[test]
fn a_rest_deepens_only_when_the_whole_party_rests() {
    let (world, mut zone, a) = seated_zone();
    let build = zone.content.build("blade").unwrap().clone();
    let b = zone.add_player_at(build.clone(), 0, Vec3::new(200.0, 0.0, REST_Z), 0.0);
    zone.set_party(b, a);
    let sits = input(0.0, 0.0, buttons::SIT);
    let idle = input(0.0, 0.0, 0);
    run(&mut zone, &world, &[(a, idle), (b, idle)], 20 * 64);
    let p = zone.player(a).unwrap();
    let d = p.sheet.derived;
    assert_eq!(p.rest_shared, 0.0, "one of the two stands");
    let own = 17.0 * d.rest_health;
    assert!((p.health as f32 - 10.0 - own).abs() <= 2.0, "{}", p.health);
    // The other sits down: three seconds on it rests, and from then the rest is shared.
    run(&mut zone, &world, &[(a, idle), (b, sits)], 1);
    run(&mut zone, &world, &[(a, idle), (b, idle)], 9 * 64);
    for id in [a, b] {
        let shared = zone.player(id).unwrap().rest_shared;
        assert!((shared - 6.0).abs() < 0.2, "{id}: {shared}");
    }
    // A companion of the one who rests stands by: the rest stays shared.
    let c = zone.add_player_at(build, 0, Vec3::new(-200.0, 0.0, REST_Z), 0.0);
    zone.set_party(c, a);
    zone.set_commander(c, a);
    run(&mut zone, &world, &[(a, idle), (b, idle), (c, idle)], 64);
    assert!(zone.player(a).unwrap().rest_shared > 6.5);
    // Somebody of another party beside them is not asked either.
    zone.set_commander(c, 0);
    zone.set_party(c, c);
    run(&mut zone, &world, &[(a, idle), (b, idle), (c, idle)], 64);
    assert!(zone.player(a).unwrap().rest_shared > 7.5);
    // One of the party gets up: the depth is gone for the one who sits on.
    run(&mut zone, &world, &[(a, idle), (b, sits)], 2);
    run(&mut zone, &world, &[(a, idle), (b, idle)], 64);
    assert_eq!(zone.player(a).unwrap().rest_shared, 0.0);
}

/// SKILLS.md 2.1: damage keeps the rest (2) and takes its depth: a bleed's pulses hold the
/// rest at its own rate until three seconds after the last.
#[test]
fn damage_takes_the_depth_of_a_rest() {
    use crate::vocab::{ApplyStatus, StackRule, StatusTarget};
    let (world, mut zone, a) = seated_zone();
    let idle = [(a, input(0.0, 0.0, 0))];
    run(&mut zone, &world, &idle, 12 * 64);
    assert!(zone.player(a).unwrap().rest_shared > 8.0);
    let bleed = ApplyStatus {
        status: Status::Bleed,
        duration: RATE.ms_to_ticks(2000),
        magnitude: 1.0,
        max_stacks: 1,
        stacking: StackRule::Refresh,
        target: StatusTarget::Hit,
        dispellable: true,
    };
    zone.apply_status(a, a, &bleed);
    run(&mut zone, &world, &idle, 2 * 64);
    let p = zone.player(a).unwrap();
    assert!(p.mover.resting(p.last_input_tick, RATE.dt()), "it rests on");
    assert_eq!(p.rest_shared, 0.0, "a bleed's pulse is a fight");
    run(&mut zone, &world, &idle, 5 * 64);
    let shared = zone.player(a).unwrap().rest_shared;
    assert!((1.0..3.5).contains(&shared), "{shared}");
}

#[test]
fn a_move_stands_a_sitter_up_over_half_a_second() {
    let (world, mut zone, a) = seated_zone();
    zone.player_mut(a).unwrap().mover.stamina = 10.0;
    run(&mut zone, &world, &[(a, input(0.0, 1.0, 0))], 2);
    assert!(matches!(
        zone.player(a).unwrap().mover.seat,
        Seat::Rising(_)
    ));
    // Everybody sees it get up, for as long as that takes (v50): seated by the rules still.
    let shown = zone.player(a).unwrap().anim;
    assert_eq!(shown, anim::RISE);
    assert!(anim::sits(shown));
    run(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, buttons::PRIMARY))],
        2,
    );
    assert!(
        zone.player(a).unwrap().mover.script.is_none(),
        "no blow while rising"
    );
    run(&mut zone, &world, &[(a, input(0.0, 0.0, 0))], 32);
    assert_eq!(zone.player(a).unwrap().mover.seat, Seat::Up);
    let at = zone.player(a).unwrap().mover.mv.origin;
    assert!(at.x.abs() < 1.0, "a sitter does not walk: {at}");
}

#[test]
fn damage_keeps_the_rest_and_a_stagger_ends_it() {
    use crate::vocab::{ApplyStatus, StackRule, StatusTarget};
    let (world, mut zone, a) = seated_zone();
    let status = |status, ms| ApplyStatus {
        status,
        duration: RATE.ms_to_ticks(ms),
        magnitude: 1.0,
        max_stacks: 1,
        stacking: StackRule::Refresh,
        target: StatusTarget::Hit,
        dispellable: true,
    };
    zone.apply_status(a, a, &status(Status::Bleed, 5000));
    run(&mut zone, &world, &[(a, input(0.0, 0.0, 0))], 4 * 64);
    let p = zone.player(a).unwrap();
    assert!(
        p.mover.resting(p.last_input_tick, RATE.dt()),
        "a bleed does not stand it up"
    );
    zone.apply_status(a, a, &status(Status::Stagger, 400));
    run(&mut zone, &world, &[(a, input(0.0, 0.0, 0))], 2);
    assert_eq!(zone.player(a).unwrap().mover.seat, Seat::Up);
}

#[test]
fn standing_brings_back_stamina_alone() {
    let (world, mut zone, a) = tired_zone();
    run(&mut zone, &world, &[(a, input(0.0, 0.0, 0))], 4 * 64);
    let p = zone.player(a).unwrap();
    assert_eq!((p.mover.focus, p.health), (0.0, 10));
    assert!((p.mover.stamina - 4.0 * p.sheet.derived.stamina_regen).abs() < 0.2);
}

/// MATRIX.md 26: who spares its own side hurts nobody of it, by a blow or by a harmful
/// status, and still hurts an enemy; who does not, hurts whom the blow meets, as always.
#[test]
fn who_spares_its_own_side_hurts_nobody_of_it() {
    use crate::vocab::{ApplyStatus, StackRule, StatusTarget};
    let strike = |spares: bool, foe: bool| {
        let world = BoxWorld::floor();
        let (here, there) = (Vec3::new(0.0, 0.0, REST_Z), Vec3::new(56.0, 0.0, REST_Z));
        let mut zone = zone_with(vec![(here, 0.0), (there, 180.0)]);
        let build = phase2_build(&zone.content);
        let a = zone.add_player_at(build.clone(), 1, here, 0.0);
        let b = zone.add_player_at(build, if foe { 2 } else { 1 }, there, 180.0);
        zone.set_spares(a, spares);
        let (idle, turned) = (input(0.0, 0.0, 0), input(180.0, 0.0, 0));
        let press = input(0.0, 0.0, buttons::PRIMARY);
        tick(&mut zone, &world, &[(a, press), (b, turned)], 0);
        run(&mut zone, &world, &[(a, idle), (b, turned)], 64);
        let struck = zone.player(b).unwrap().health < zone.player(b).unwrap().max_health();
        let slow = ApplyStatus {
            status: Status::Slow,
            duration: RATE.ms_to_ticks(2000),
            magnitude: 0.5,
            max_stacks: 1,
            stacking: StackRule::Refresh,
            target: StatusTarget::Hit,
            dispellable: true,
        };
        zone.apply_status(b, a, &slow);
        let slowed = zone.player(b).unwrap().mover.statuses.has(Status::Slow);
        let haste = ApplyStatus {
            status: Status::Haste,
            ..slow
        };
        zone.apply_status(b, a, &haste);
        let hasted = zone.player(b).unwrap().mover.statuses.has(Status::Haste);
        (struck, slowed, hasted)
    };
    assert_eq!(
        strike(false, false),
        (true, true, true),
        "a friend, as always"
    );
    assert_eq!(
        strike(true, false),
        (false, false, true),
        "a friend spared; a boon is one"
    );
    assert_eq!(
        strike(true, true),
        (true, true, true),
        "an enemy is not spared"
    );
}

/// SKILLS.md 2.3: a blow between two bodies that clients drive is a fight between people:
/// for five minutes after it neither's rest deepens, however long they sit, and it is the
/// rest's own all that time; then it deepens as any rest. A mind's blow is no such fight.
#[test]
fn a_fight_between_people_keeps_a_rest_from_deepening_for_five_minutes() {
    let world = BoxWorld::floor();
    let (here, there) = (Vec3::new(0.0, 0.0, REST_Z), Vec3::new(56.0, 0.0, REST_Z));
    let mut zone = zone_with(vec![(here, 0.0), (there, 180.0)]);
    let build = phase2_build(&zone.content);
    let a = zone.add_player_at(build.clone(), 1, here, 0.0);
    let b = zone.add_player_at(build.clone(), 2, there, 180.0);
    let (idle, turned) = (input(0.0, 0.0, 0), input(180.0, 0.0, 0));
    let strike = input(0.0, 0.0, buttons::PRIMARY);
    tick(&mut zone, &world, &[(a, strike), (b, turned)], 0);
    run(&mut zone, &world, &[(a, idle), (b, turned)], 64);
    let full = zone.player(b).unwrap().max_health();
    assert!(zone.player(b).unwrap().health < full, "the blow landed");
    let fought = zone
        .player(a)
        .unwrap()
        .pvp_at
        .expect("the striker fought a person");
    assert_eq!(zone.player(b).unwrap().pvp_at, Some(fought));
    // Both sit down. Four minutes on, neither's rest has any depth.
    let sits = buttons::SIT;
    tick(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, sits)), (b, input(180.0, 0.0, sits))],
        0,
    );
    run(&mut zone, &world, &[(a, idle), (b, turned)], 4 * 60 * 64);
    for id in [a, b] {
        let p = zone.player(id).unwrap();
        assert!(p.mover.resting(p.last_input_tick, RATE.dt()), "{id} rests");
        assert_eq!(p.rest_shared, 0.0, "{id}: no depth within five minutes");
    }
    // Past the fifth minute it deepens as any rest.
    run(&mut zone, &world, &[(a, idle), (b, turned)], 70 * 64);
    for id in [a, b] {
        let shared = zone.player(id).unwrap().rest_shared;
        assert!((5.0..12.0).contains(&shared), "{id}: {shared}");
    }
    // A mind's blow is a fight, and no fight between people.
    let c = zone.add_player_at(build, 2, Vec3::new(0.0, 56.0, REST_Z), 270.0);
    zone.player_mut(c).unwrap().driver = Driver::Mind;
    zone.player_mut(a).unwrap().pvp_at = None;
    let bleed = crate::vocab::ApplyStatus {
        status: Status::Bleed,
        duration: RATE.ms_to_ticks(2000),
        magnitude: 3.0,
        max_stacks: 1,
        stacking: crate::vocab::StackRule::Refresh,
        target: crate::vocab::StatusTarget::Hit,
        dispellable: true,
    };
    let before = zone.player(a).unwrap().health;
    zone.apply_status(a, c, &bleed);
    run(&mut zone, &world, &[(a, idle), (b, turned)], 3 * 64);
    assert!(
        zone.player(a).unwrap().health < before,
        "the mind's bleed bit"
    );
    assert_eq!(zone.player(a).unwrap().pvp_at, None);
}

/// SKILLS.md 2.2: on friendly ground a body on its feet has the rest's own rate, HP, ST and
/// MP, walking too, and never deeper; not within three seconds of damage; and off that
/// ground standing brings back stamina alone, as it did.
#[test]
fn friendly_ground_rests_a_body_on_its_feet_at_the_rest_s_own_rate() {
    use crate::vocab::{ApplyStatus, StackRule, StatusTarget};
    let (world, mut zone, a) = tired_zone();
    zone.set_friendly(a, true);
    let idle = [(a, input(0.0, 0.0, 0))];
    run(&mut zone, &world, &idle, 10 * 64);
    run(&mut zone, &world, &[(a, input(0.0, 1.0, 0))], 10 * 64);
    let p = zone.player(a).unwrap();
    let d = p.sheet.derived;
    assert!(!p.mover.seated());
    assert_eq!(p.rest_shared, 0.0, "no rest, no depth");
    let hp = (10.0 + 20.0 * d.rest_health).min(d.health as f32);
    assert!((p.health as f32 - hp).abs() <= 2.0, "{} vs {hp}", p.health);
    let mp = (20.0 * d.rest_focus).min(d.focus);
    assert!(
        (p.mover.focus - mp).abs() < 0.3,
        "{} vs {mp}",
        p.mover.focus
    );
    let st = (20.0 * d.rest_stamina).min(d.stamina);
    assert!(
        (p.mover.stamina - st).abs() < 0.5,
        "{} vs {st}",
        p.mover.stamina
    );
    // A bleed's pulses are a fight: nothing comes back until three seconds after the last.
    let bleed = ApplyStatus {
        status: Status::Bleed,
        duration: RATE.ms_to_ticks(2000),
        magnitude: 1.0,
        max_stacks: 1,
        stacking: StackRule::Refresh,
        target: StatusTarget::Hit,
        dispellable: true,
    };
    zone.player_mut(a).unwrap().mover.focus = 0.0;
    zone.apply_status(a, a, &bleed);
    // (The second before its first pulse is still quiet.)
    run(&mut zone, &world, &idle, 3 * 64);
    let held = zone.player(a).unwrap().mover.focus;
    assert!(held < 1.3 * d.rest_focus, "{held}");
    run(&mut zone, &world, &idle, 64 + 32);
    assert_eq!(zone.player(a).unwrap().mover.focus, held);
    run(&mut zone, &world, &idle, 4 * 64 + 32);
    assert!(zone.player(a).unwrap().mover.focus > held + 3.0 * d.rest_focus);
    // Off friendly ground a body on its feet gets its stamina and nothing else.
    zone.set_friendly(a, false);
    let (focus, health) = {
        let p = zone.player(a).unwrap();
        (p.mover.focus, p.health)
    };
    run(&mut zone, &world, &idle, 5 * 64);
    let p = zone.player(a).unwrap();
    assert_eq!((p.mover.focus, p.health), (focus, health));
}

#[test]
fn a_share_cost_takes_its_part_of_the_pool() {
    let world = BoxWorld::floor();
    let mut zone = zone_with(vec![(Vec3::new(0.0, 0.0, REST_Z), 0.0)]);
    let build = zone.content.build("blade").unwrap().clone();
    let a = zone.add_player_at(build, 0, Vec3::new(0.0, 0.0, REST_Z), 0.0);
    run(&mut zone, &world, &[(a, input(0.0, 0.0, 0))], 64);
    let p = zone.player_mut(a).unwrap();
    let slot = p.sheet.kit.actives[0].unwrap() as usize;
    p.sheet.kit.abilities[slot].cost = crate::vocab::Cost {
        stamina_share: 600,
        ..Default::default()
    };
    let max = p.sheet.derived.stamina;
    p.mover.stamina = max * 0.5;
    run(&mut zone, &world, &[(a, active(0.0, 0.0, 1))], 2);
    assert!(
        zone.player(a).unwrap().mover.script.is_none(),
        "half a pool is short"
    );
    zone.player_mut(a).unwrap().mover.stamina = max * 0.7;
    run(&mut zone, &world, &[(a, active(0.0, 0.0, 1))], 2);
    let p = zone.player(a).unwrap();
    assert!(p.mover.script.is_some());
    assert!(
        (p.mover.stamina - max * 0.1).abs() < 0.2,
        "{} of {max}",
        p.mover.stamina
    );
}

#[test]
fn a_rearm_keeps_the_cooldowns_of_what_stays_in_the_kit() {
    let world = BoxWorld::floor();
    let mut zone = zone_with(vec![(Vec3::new(0.0, 0.0, REST_Z), 0.0)]);
    let build = zone.content.build("blade").unwrap().clone();
    let a = zone.add_player_at(build, 0, Vec3::new(0.0, 0.0, REST_Z), 0.0);
    run(&mut zone, &world, &[(a, input(0.0, 0.0, 0))], 8);
    let p = zone.player_mut(a).unwrap();
    let skill = p.sheet.kit.actives[0].unwrap() as usize;
    let id = p.sheet.kit.abilities[skill].id;
    p.mover.cooldowns[skill] = 9999;
    let was = p.sheet.kit.clone();
    let mut kit = was.clone();
    kit.abilities.rotate_left(1);
    let sheet = crate::build::Sheet {
        kit,
        ..p.sheet.clone()
    };
    let tick = p.last_input_tick;
    p.mover.rearm(&was, &sheet, tick);
    let now = sheet
        .kit
        .abilities
        .iter()
        .position(|ab| ab.id == id)
        .unwrap();
    assert_eq!(p.mover.cooldowns[now], 9999);
    assert_eq!(p.mover.cooldowns.iter().filter(|&&c| c == 9999).count(), 1);
    // Out of the kit and back: it waits aside meanwhile.
    let mut without = sheet.clone();
    without.kit.abilities.remove(now);
    p.mover.rearm(&sheet.kit, &without, tick);
    assert!(!p.mover.cooldowns.contains(&9999));
    p.mover.rearm(&without.kit, &sheet, tick);
    assert_eq!(p.mover.cooldowns[now], 9999);
}

/// A build set where the body stands (MATRIX.md 25) is no heal, no rest, no reload and
/// no reset of a cooldown: the pools stand, and the guns, the reserve and the item bar
/// with no reading to put them back; a cooldown runs on with its ability wherever that
/// sits, and waits aside while the kit lacks it. The build the body has does nothing at
/// all, and a body that is down takes none here.
#[test]
fn a_build_set_where_the_body_stands_keeps_pools_rounds_and_cooldowns() {
    let (world, mut zone, a, _) = gun_duel(0.0, 2000.0);
    run(&mut zone, &world, &[(a, input(0.0, 0.0, 0))], 8);
    let was = zone.player(a).unwrap().sheet.build.clone();
    let pack_leap = zone.content.find("leap").unwrap();
    let p = zone.player_mut(a).unwrap();
    let whole = p.max_health();
    // (The leap is the preset's own active: the body's skill stays whatever the build.)
    let leap = crate::vocab::AbilityId(pack_leap + 1);
    let slot = p.sheet.kit.abilities.iter().position(|x| x.id == leap);
    let ready_at = p.last_input_tick.wrapping_add(9000);
    p.mover.cooldowns[slot.expect("the leap is in the kit")] = ready_at;
    p.health = 31;
    p.mover.stamina = 12.0;
    p.mover.focus = 3.0;
    p.mover.guns[0].magazine = 0;
    p.mover.guns[1].magazine = 5;
    let (guns, bar) = (p.mover.guns, p.mover.bar);
    assert_eq!((guns[0].reserve, guns[1].reserve, bar[0]), (24, 32, 2));
    let cooling = |zone: &Zone| {
        let p = zone.player(a).unwrap();
        let at = p.sheet.kit.abilities.iter().position(|x| x.id == leap);
        at.map(|slot| p.mover.cooldowns[slot])
    };
    zone.events.clear();

    // The build it has: nothing happens, and nobody is told anything.
    assert!(!zone.set_build(a, was.clone()).unwrap());
    assert!(zone.events.is_empty());
    assert_eq!(cooling(&zone), Some(ready_at));

    // Two points from agility to constitution: eight more health to have, none given.
    let mut wanted = was.clone();
    wanted.attributes.agi -= 2;
    wanted.attributes.con += 2;
    assert!(zone.set_build(a, wanted.clone()).unwrap());
    let p = zone.player(a).unwrap();
    assert_eq!(p.sheet.build, wanted);
    assert_eq!(p.max_health(), whole + 8);
    assert_eq!((p.health, p.mover.stamina, p.mover.focus), (31, 12.0, 3.0));
    assert_eq!((p.mover.guns, p.mover.bar), (guns, bar), "no reload");
    assert_eq!(cooling(&zone), Some(ready_at), "no reset");
    assert!(
        zone.events
            .iter()
            .any(|e| matches!(e, ZoneEvent::Respawned(id) if *id == a)),
        "the change is told as a respawn is"
    );

    // The leap in another place of the kit: its cooldown goes with it; out of the kit:
    // nothing cools in its place; and back: it is still cooling.
    let mut swapped = wanted.clone();
    swapped.actives.reverse();
    assert!(zone.set_build(a, swapped.clone()).unwrap());
    assert_eq!(cooling(&zone), Some(ready_at));
    let p = zone.player(a).unwrap();
    assert_eq!(
        p.mover.cooldowns.iter().filter(|&&c| c == ready_at).count(),
        1
    );
    let mut without = swapped.clone();
    without.actives.retain(|x| *x != pack_leap);
    assert!(zone.set_build(a, without).unwrap());
    assert_eq!(cooling(&zone), None);
    assert!(!zone.player(a).unwrap().mover.cooldowns.contains(&ready_at));
    assert!(zone.set_build(a, swapped.clone()).unwrap());
    assert_eq!(cooling(&zone), Some(ready_at));
    let p = zone.player(a).unwrap();
    assert_eq!((p.mover.guns, p.mover.bar), (guns, bar));

    // Down: nothing is done to it here (it takes a build at its respawn).
    zone.player_mut(a).unwrap().alive = false;
    assert!(!zone.set_build(a, was).unwrap());
    assert_eq!(zone.player(a).unwrap().sheet.build, swapped);
}

/// PROTOCOL.md 7.5: a commander and its companions walk through each other; nobody else
/// walks through either, and two companions do not walk through each other.
#[test]
fn a_commander_walks_through_its_own_companion_and_a_stranger_does_not() {
    use crate::collide::BoxWorld;
    // A doorway one body wide along x, the companion standing in it.
    let mut world = BoxWorld::floor();
    world.push(Vec3::new(-32.0, -600.0, 0.0), Vec3::new(32.0, -20.0, 200.0));
    world.push(Vec3::new(-32.0, 20.0, 0.0), Vec3::new(32.0, 600.0, 200.0));
    // How far along x a walker gets in two seconds of holding forward.
    let walk = |walker_leads: bool, walker_follows: bool, both_follow: bool| {
        let rate = TickRate::COMBAT;
        let mut zone = Zone::new(rate, 1, vec![], test_content::pack(rate));
        let build = zone.content.build("blade").unwrap().clone();
        let mut body = |x: f32| zone.add_player_at(build.clone(), 0, Vec3::new(x, 0.0, 24.0), 0.0);
        let (walker, stander, other) = (body(-150.0), body(0.0), body(-900.0));
        if walker_leads {
            zone.set_commander(stander, walker);
        }
        if walker_follows {
            zone.set_commander(walker, stander);
        }
        if both_follow {
            zone.set_commander(walker, other);
            zone.set_commander(stander, other);
        }
        for t in 1..=128 {
            let input = Input {
                forward: 1.0,
                ..Input::default()
            };
            zone.queue_input(walker, t, input, 0);
            zone.queue_input(stander, t, Input::default(), 0);
            zone.step(&world);
        }
        let stood = zone.player(stander).unwrap().mover.mv.origin;
        assert!(stood.truncate().length() < 1.0, "it was pushed: {stood}");
        zone.player(walker).unwrap().mover.mv.origin.x
    };
    assert!(walk(true, false, false) > 100.0, "the commander");
    assert!(walk(false, true, false) > 100.0, "the companion");
    assert!(walk(false, false, false) < -31.0, "a stranger");
    assert!(walk(false, false, true) < -31.0, "two of one squad");
}

/// Review RA3 (K10): when the zone tells the blows of a Fireball. Its bolt meets a body,
/// its area is made there (`Trigger::Area`, `spawn_area`, delay 0) and pulses in the same
/// step (`pulse_areas`): the bolt's own hit, the area's first tick on the wire and the
/// area's blows on every body it harms are all one tick. A body at the sphere's edge took
/// nothing from it (linear falloff, rounded) and was told no blow while the burst was 3; at 9
/// (2026-12-31) it is struck like the others, and burns as it did.
/// The Burn it lays pulses on the zone's clock, once a second, whenever the area landed:
/// that pulse is the first word told of a body at the edge. (AP6a's report took those
/// pulses for the area's blows: "an area's blows come about 0.35 s after the area's first
/// sample"; the client's `caught_by` plays nothing for a word within two ticks of a
/// bursting bolt's area, and `caught` for one within 0.4 s.)
#[test]
fn ra3_a_fireball_s_area_strikes_on_the_tick_its_bolt_lands() {
    for rate in [TickRate::COMBAT, TickRate::TOWN] {
        let pack = test_content::pack(rate);
        let caster = Build {
            actives: vec![pack.find("fireball").expect("fireball")],
            ..phase2_build(&pack)
        };
        let dummy = phase2_build(&pack);
        let world = BoxWorld::floor();
        // The bolt's body, one 32 units from it, one 72 units from it (as the town's
        // dummies stand: 60 to 100 apart).
        let spots = [
            (Vec3::new(0.0, 0.0, REST_Z), 0.0),
            (Vec3::new(300.0, 0.0, REST_Z), 180.0),
            (Vec3::new(320.0, 25.0, REST_Z), 180.0),
            (Vec3::new(340.0, -60.0, REST_Z), 180.0),
        ];
        let spawns = spots
            .iter()
            .map(|&(origin, yaw)| Spawn {
                origin,
                yaw,
                team: 0,
            })
            .collect();
        let mut zone = Zone::new(rate, 7, spawns, pack);
        let me = zone.add_player_at(caster, 1, spots[0].0, spots[0].1);
        let others: Vec<EntityId> = spots[1..]
            .iter()
            .map(|&(o, y)| zone.add_player_at(dummy.clone(), 2, o, y))
            .collect();
        let hz = rate.hz() as usize;
        run(&mut zone, &world, &[(me, input(0.0, 0.0, 0))], 4);
        let mut seen = 0;
        let (mut landed, mut area_at) = (None, None);
        let mut blows: Vec<(Tick, EntityId, i32, HitKind)> = Vec::new();
        for k in 0..2 * hz {
            let inp = if k == 0 {
                active(0.0, 0.0, 1)
            } else {
                input(0.0, 0.0, 0)
            };
            tick(&mut zone, &world, &[(me, inp)], 0);
            for e in &zone.events[seen..] {
                match e {
                    ZoneEvent::Hit {
                        target,
                        amount,
                        kind,
                        ..
                    } => {
                        if *kind == HitKind::Projectile {
                            landed.get_or_insert(zone.tick);
                        }
                        blows.push((zone.tick, *target, *amount, *kind));
                    }
                    ZoneEvent::AreaSpawned { .. } => area_at = Some(zone.tick),
                    _ => {}
                }
            }
            seen = zone.events.len();
        }
        let (landed, area_at) = (landed.expect("the bolt hit"), area_at.expect("an area"));
        println!(
            "{} Hz: the bolt's hit on tick {landed}, its area made on tick {area_at}; every \
             blow told (ticks after the area's, on whom, amount, kind):",
            rate.hz()
        );
        for (t, on, amount, kind) in &blows {
            println!(
                "  {:+} on {on}: {amount} {kind:?}",
                *t as i64 - area_at as i64
            );
        }
        assert_eq!(
            landed, area_at,
            "the area is made on the tick its bolt lands"
        );
        let of = |kind: HitKind| -> Vec<(i64, EntityId)> {
            blows
                .iter()
                .filter(|b| b.3 == kind)
                .map(|b| (b.0 as i64 - area_at as i64, b.1))
                .collect()
        };
        assert_eq!(
            of(HitKind::Area),
            [(0, others[0]), (0, others[1]), (0, others[2])],
            "the area's blows are told on the tick it is made, on the body at its edge too"
        );
        let burning: Vec<EntityId> = of(HitKind::Dot).iter().map(|b| b.1).collect();
        assert!(
            others.iter().all(|o| burning.contains(o)),
            "all three burn, the one at the edge too"
        );
        let first_pulse = of(HitKind::Dot)[0].0;
        assert!(
            of(HitKind::Dot)
                .iter()
                .all(|b| (b.0 - first_pulse) % hz as i64 == 0),
            "a pulse a second from the zone's own clock"
        );
        // (On which tick of its second the pulse falls is the zone's clock's, not the
        // area's: here the landing happened to be a quarter of a second before it.)
        println!(
            "{} Hz: the first pulse {first_pulse} ticks ({:.2} s) after the area",
            rate.hz(),
            first_pulse as f32 / hz as f32
        );
    }
}

/// A body a scene holds (docs/SCENES.md 4.3): its frames are consumed and not run (it does
/// not walk, its yaw is the zone's), its frame clock runs, a blow lands for nothing and is
/// told; let go, it walks and is hurt as before.
#[test]
fn a_body_a_scene_holds_stands_unhurt_and_its_clock_runs() {
    let (world, mut zone, ids) = arena(&[
        (Vec3::new(0.0, 0.0, REST_Z), 0.0),
        (Vec3::new(48.0, 0.0, REST_Z), 180.0),
    ]);
    let (a, b) = (ids[0], ids[1]);
    zone.stage(&world, b, anim::KNEEL);
    let before = zone.player(b).unwrap().clone();
    let swing = [
        (a, input(0.0, 0.0, buttons::PRIMARY)),
        (b, input(90.0, 1.0, buttons::PRIMARY)),
    ];
    run(&mut zone, &world, &swing, 20);
    let held = zone.player(b).unwrap();
    assert_eq!(
        held.mover.mv.origin, before.mover.mv.origin,
        "it did not walk"
    );
    assert_eq!(held.mover.yaw, before.mover.yaw, "its yaw is the zone's");
    assert_eq!(held.health, before.health, "nothing hurt it");
    assert!(
        held.last_input_tick >= before.last_input_tick + 15,
        "its clock ran"
    );
    assert_eq!(held.staged, Some(anim::KNEEL));
    assert_eq!(hits(&zone, HitKind::Melee), 0, "and it struck nobody");
    let spared = |zone: &Zone| {
        let told = |e: &&ZoneEvent| matches!(e, ZoneEvent::Spared { target, attacker } if *target == b && *attacker == a);
        zone.events.iter().filter(told).count()
    };
    assert_eq!(spared(&zone), 1, "the blow that would have landed is told");
    assert!(
        !held.struck_within(zone.tick, 1000),
        "and was no blow to it"
    );
    // The stance it shows is the scene's to change; a body nobody holds has none.
    zone.pose(b, anim::IDLE);
    zone.pose(a, anim::KNEEL);
    assert_eq!(zone.player(b).unwrap().staged, Some(anim::IDLE));
    assert_eq!(zone.player(a).unwrap().staged, None);
    zone.unstage(b);
    zone.events.clear();
    let walk = [(a, input(0.0, 0.0, 0)), (b, input(90.0, 1.0, 0))];
    run(&mut zone, &world, &walk, 2);
    let strike = [
        (a, input(0.0, 0.0, buttons::PRIMARY)),
        (b, input(90.0, 1.0, 0)),
    ];
    run(&mut zone, &world, &strike, 6);
    let free = zone.player(b).unwrap();
    assert!(
        (free.mover.mv.origin - before.mover.mv.origin).length() > 8.0,
        "it walks again"
    );
    assert_eq!(free.mover.yaw, 90.0);
    assert_eq!(spared(&zone), 0);
}

/// Being held ends whatever the body was in the middle of: a blow on its way does not
/// land in the scene or after it, one that sat stands. And a put is exact and is marked.
#[test]
fn a_hold_ends_what_the_body_was_at_and_a_put_is_marked() {
    let (world, mut zone, ids) = arena(&[
        (Vec3::new(0.0, 0.0, REST_Z), 0.0),
        (Vec3::new(48.0, 0.0, REST_Z), 180.0),
    ]);
    let (a, b) = (ids[0], ids[1]);
    // He begins a swing at the other, and is held three ticks into it.
    let begun = [
        (a, input(0.0, 0.0, buttons::PRIMARY)),
        (b, input(180.0, 0.0, 0)),
    ];
    run(&mut zone, &world, &begun, 4);
    assert!(
        zone.player(a).unwrap().mover.script.is_some(),
        "a swing is under way"
    );
    zone.stage(&world, a, anim::IDLE);
    assert!(zone.player(a).unwrap().mover.script.is_none());
    let still = [(a, input(0.0, 0.0, 0)), (b, input(180.0, 0.0, 0))];
    run(&mut zone, &world, &still, 30);
    zone.unstage(a);
    run(&mut zone, &world, &still, 30);
    assert_eq!(hits(&zone, HitKind::Melee), 0, "the blow never lands");
    assert_eq!(zone.player(b).unwrap().health, 90);
    // One who sat is stood up, and does not sit down again when he is let go.
    let sit = [
        (a, input(0.0, 0.0, 0)),
        (b, input(180.0, 0.0, buttons::SIT)),
    ];
    run(&mut zone, &world, &sit[..], 3);
    run(&mut zone, &world, &still, 3);
    assert_ne!(
        zone.player(b).unwrap().mover.seat,
        crate::sim::Seat::Up,
        "he sits"
    );
    zone.stage(&world, b, anim::IDLE);
    assert_eq!(zone.player(b).unwrap().mover.seat, crate::sim::Seat::Up);
    zone.unstage(b);
    run(&mut zone, &world, &still, 3);
    assert_eq!(zone.player(b).unwrap().mover.seat, crate::sim::Seat::Up);
    // A put: exactly there, facing so, a level view, and the bit flips each time.
    let to = Vec3::new(300.0, 100.0, REST_Z);
    zone.put_at(b, to, 45.0);
    let p = zone.player(b).unwrap();
    assert_eq!(
        (p.mover.mv.origin, p.mover.yaw, p.mover.pitch, p.placed),
        (to, 45.0, 0.0, true)
    );
    zone.put_at(b, to, 45.0);
    assert!(!zone.player(b).unwrap().placed);
    // A turn is for a held body alone.
    zone.turn(b, 10.0);
    assert_eq!(zone.player(b).unwrap().mover.yaw, 45.0);
    zone.stage(&world, b, anim::IDLE);
    zone.turn(b, 10.0);
    assert_eq!(zone.player(b).unwrap().mover.yaw, 10.0);
}

/// A status's pulse is no blow (docs/SCENES.md 4.1): it is a fight for the gear's lock
/// and none for a scene's calm; on a held body it does no harm and is not told. A bane is
/// not laid on a held body, and that is told; a boon is laid.
#[test]
fn a_pulse_is_no_blow_and_a_held_body_takes_no_bane() {
    let pack = test_content::pack(RATE);
    let shade = pack.build("shade").unwrap().clone();
    let (world, mut zone, ids) = arena_with(vec![
        (
            bolt_build(&pack, "firebolt"),
            Vec3::new(0.0, 0.0, REST_Z),
            0.0,
        ),
        (shade, Vec3::new(200.0, 0.0, REST_Z), 180.0),
    ]);
    let (a, b) = (ids[0], ids[1]);
    let idle = [(a, input(0.0, 0.0, 0)), (b, input(180.0, 0.0, 0))];
    let shoot = [
        (a, input(0.0, 0.0, buttons::PRIMARY)),
        (b, input(180.0, 0.0, 0)),
    ];
    tick(&mut zone, &world, &shoot, 0);
    run(&mut zone, &world, &idle, 30);
    assert!(zone.player(b).unwrap().mover.statuses.has(Status::Burn));
    let struck = zone
        .player(b)
        .unwrap()
        .struck_at
        .expect("the bolt was a blow");
    // A second and a half of burning: pulses, each a fight and none of them a blow.
    run(&mut zone, &world, &idle, 96);
    assert!(hits(&zone, HitKind::Dot) >= 1);
    let (pa, pb) = (zone.player(a).unwrap(), zone.player(b).unwrap());
    assert_eq!(pb.struck_at, Some(struck));
    assert!(pb.fought_at.unwrap() > struck && pa.fought_at.unwrap() > struck);
    assert!(pb.fought_within(zone.tick, 64) && !pb.struck_within(zone.tick, 64));
    assert!(!pa.struck_within(zone.tick, 64));
    // Held, the burn goes on running out and does him no harm; nothing is told.
    zone.player_mut(b).unwrap().mover.statuses.clear();
    let burn = |status, duration| crate::vocab::ApplyStatus {
        status,
        duration,
        magnitude: 2.0,
        max_stacks: 1,
        stacking: crate::vocab::StackRule::Refresh,
        target: crate::vocab::StatusTarget::Hit,
        dispellable: true,
    };
    zone.apply_status(b, a, &burn(Status::Burn, 640));
    assert!(zone.player(b).unwrap().mover.statuses.has(Status::Burn));
    zone.stage(&world, b, anim::IDLE);
    zone.events.clear();
    let health = zone.player(b).unwrap().health;
    run(&mut zone, &world, &idle, 200);
    assert_eq!(zone.player(b).unwrap().health, health);
    let spared = |zone: &Zone| {
        zone.events
            .iter()
            .filter(|e| matches!(e, ZoneEvent::Spared { .. }))
            .count()
    };
    assert_eq!(spared(&zone), 0);
    // A chill is not laid on him, and is told; haste is laid.
    zone.apply_status(b, a, &burn(Status::Chill, 640));
    assert!(!zone.player(b).unwrap().mover.statuses.has(Status::Chill));
    assert_eq!(spared(&zone), 1);
    zone.apply_status(b, b, &burn(Status::Haste, 640));
    assert!(zone.player(b).unwrap().mover.statuses.has(Status::Haste));
    assert_eq!(spared(&zone), 1);
}

/// A mind's body that is held: no frame is taken for it, and its clock runs all the same.
#[test]
fn a_held_mind_s_clock_runs_and_it_is_not_driven() {
    let (world, mut zone, ids) = arena_builds(&[("blade", Vec3::new(48.0, 0.0, REST_Z), 180.0)]);
    let target = ids[0];
    let mind = add_mind(&mut zone, "blade", Vec3::new(0.0, 0.0, REST_Z), 0.0);
    zone.drive(mind, input(0.0, 1.0, 0));
    zone.stage(&world, mind, anim::IDLE);
    let at = zone.player(mind).unwrap().mover.mv.origin;
    for _ in 0..20 {
        zone.drive(mind, input(0.0, 1.0, buttons::PRIMARY));
        tick(&mut zone, &world, &[(target, input(180.0, 0.0, 0))], 0);
    }
    let p = zone.player(mind).unwrap();
    assert_eq!(p.last_input_tick, 20, "a frame's worth of clock a tick");
    assert_eq!(p.mover.mv.origin, at);
    assert_eq!(hits(&zone, HitKind::Melee), 0);
    zone.unstage(mind);
    zone.drive(mind, input(0.0, 1.0, 0));
    zone.step(&world);
    assert_ne!(
        zone.player(mind).unwrap().mover.mv.origin,
        at,
        "it is driven again"
    );
}

/// A cone from the body (MODES.md 5.3, 2026-12-27): Frost Breath pressed by a frostweaver
/// of `mode` who stands at the origin and whose frames look along +x, `pitch` degrees down,
/// with `bodies` round it, the first of them the target if `named`. Who was hit, in their
/// order, and the zone a second and a quarter later.
fn breath(
    (mode, driver): (Mode, Driver),
    pitch: f32,
    named: bool,
    bodies: &[(f32, f32)],
) -> (Vec<bool>, Zone, EntityId, Vec<EntityId>) {
    let pack = test_content::pack(RATE);
    let world = BoxWorld::floor();
    let mut zone = zone_with(vec![(Vec3::new(0.0, 0.0, REST_Z), 0.0)]);
    let sheet = Sheet::new(in_mode(&pack, "frostweaver", mode), &pack, 1);
    let me = zone.add_body(sheet, Vec3::new(0.0, 0.0, REST_Z), 0.0, driver);
    let others: Vec<EntityId> = bodies
        .iter()
        .map(|(x, y)| {
            let sheet = Sheet::new(in_mode(&pack, "blade", mode), &pack, 2);
            zone.add_body(sheet, Vec3::new(*x, *y, REST_Z), 180.0, Driver::Mind)
        })
        .collect();
    let frame = |buttons| Input {
        pitch,
        target: if named { others[0] } else { 0 },
        ..input(0.0, 0.0, buttons)
    };
    let mut struck = vec![false; others.len()];
    // (The press, 400 ms of winding up, 500 ms held after it, and the turn let go.)
    for t in 0..80 {
        let now = frame(if t == 4 { buttons::SECONDARY } else { 0 });
        match driver {
            Driver::Client => tick(&mut zone, &world, &[(me, now)], 0),
            Driver::Mind => {
                zone.drive(me, now);
                zone.step(&world);
            }
        }
        for e in zone.events.drain(..) {
            if let ZoneEvent::Hit { target, .. } = e
                && let Some(i) = others.iter().position(|o| *o == target)
            {
                struck[i] = true;
            }
        }
    }
    (struck, zone, me, others)
}

/// So many units off, so many degrees to the left of +x.
fn off_by(deg: f32, far: f32) -> (f32, f32) {
    let (y, x) = deg.to_radians().sin_cos();
    (x * far, y * far)
}

const CLASSIC: (Mode, Driver) = (Mode::Rpg, Driver::Client);

/// The director, 2026-12-27: "say you stay 4m right of the target in classic mode and face
/// forward ... turn towards target, if in range, cast it". The camera looks along +x and
/// down at the ground all the while.
#[test]
fn a_cone_is_breathed_where_one_stands_at_a_target_to_the_side() {
    // (A body counts by its edge, as in every shape: 14 units wide, 6.3 degrees at 128.)
    let bodies = [
        off_by(90.0, 128.0),
        off_by(90.0 + 39.0, 128.0),
        off_by(90.0 - 39.0, 128.0),
        off_by(90.0 + 44.0, 128.0),
        off_by(90.0 - 44.0, 128.0),
        off_by(-90.0, 128.0),
        off_by(0.0, 100.0),
        off_by(90.0, 230.0),
    ];
    for pitch in [0.0, 35.0, 60.0] {
        let (struck, zone, me, others) = breath(CLASSIC, pitch, true, &bodies);
        assert_eq!(
            struck,
            [true, true, true, false, false, false, false, false],
            "the frame looks {pitch} down"
        );
        let p = zone.player(me).unwrap();
        assert!(p.mover.mv.origin.truncate().length() < 0.5, "no step taken");
        assert_eq!(p.mover.yaw, 0.0, "and the turn is let go after it");
        let mark = zone.player(others[0]).unwrap();
        assert!(mark.mover.statuses.has(Status::Chill));
    }
}

#[test]
fn a_cone_s_turn_is_held_from_the_press_to_the_breath() {
    let pack = test_content::pack(RATE);
    let world = BoxWorld::floor();
    let mut zone = zone_with(vec![(Vec3::new(0.0, 0.0, REST_Z), 0.0)]);
    let at = Vec3::new(0.0, 0.0, REST_Z);
    let me = zone.add_player_at(pack.build("frostweaver").unwrap().clone(), 1, at, 0.0);
    let foe = Sheet::new(pack.build("blade").unwrap().clone(), &pack, 2);
    let foe = zone.add_body(foe, Vec3::new(0.0, 128.0, REST_Z), 0.0, Driver::Mind);
    run(&mut zone, &world, &[(me, input(0.0, 0.0, 0))], 2);
    let press = Input {
        target: foe,
        ..input(0.0, 0.0, buttons::SECONDARY)
    };
    tick(&mut zone, &world, &[(me, press)], 0);
    let mut held = 0;
    for _ in 0..40 {
        tick(&mut zone, &world, &[(me, input(0.0, 0.0, 0))], 0);
        let m = &zone.player(me).unwrap().mover;
        assert!(m.yaw == 90.0 || m.script.is_none(), "turned away in it");
        held += (m.yaw == 90.0) as u32;
        if hits(&zone, HitKind::Area) > 0 {
            break;
        }
    }
    assert_eq!(hits(&zone, HitKind::Area), 1);
    // 400 ms of winding up, and the tick it leaves in.
    assert!((25..=28).contains(&held), "{held} ticks");
}

/// With a movement key held the body walks through its wind-up (`move_scale`), and the
/// breath still goes to the one it was pressed at: the turn follows the target until the
/// cone is let go. Seen on the stage, 2026-12-27: turned once at the press, a body that
/// walked past its target breathed beside it.
#[test]
fn a_cone_follows_its_target_while_the_body_walks() {
    let pack = test_content::pack(RATE);
    let world = BoxWorld::floor();
    let mut zone = zone_with(vec![(Vec3::new(0.0, 0.0, REST_Z), 0.0)]);
    let at = Vec3::new(0.0, 0.0, REST_Z);
    let me = zone.add_player_at(pack.build("frostweaver").unwrap().clone(), 1, at, 0.0);
    let foe = Sheet::new(pack.build("blade").unwrap().clone(), &pack, 2);
    // Ahead and to the left: 45 degrees off at the press, behind the shoulder once the
    // body has walked on along +x.
    let foe = zone.add_body(foe, Vec3::new(40.0, 40.0, REST_Z), 0.0, Driver::Mind);
    let walk = |buttons| Input {
        target: foe,
        ..input(0.0, 1.0, buttons)
    };
    run(&mut zone, &world, &[(me, walk(0))], 2);
    tick(&mut zone, &world, &[(me, walk(buttons::SECONDARY))], 0);
    let pressed = zone.player(me).unwrap().mover.yaw;
    for _ in 0..40 {
        tick(&mut zone, &world, &[(me, walk(0))], 0);
        if hits(&zone, HitKind::Area) > 0 {
            break;
        }
    }
    let m = &zone.player(me).unwrap().mover;
    assert!(m.mv.origin.x > 60.0, "it walked on: {}", m.mv.origin.x);
    let to = zone.player(foe).unwrap().mover.mv.origin - m.mv.origin;
    let want = to.y.atan2(to.x).to_degrees();
    // (Turned at the tick's start, before its stride: a few degrees so close.)
    assert!((m.yaw - want).abs() < 4.0, "turned {} of {want}", m.yaw);
    assert!(
        (m.yaw - pressed).abs() > 36.0,
        "past the cone it was pressed in"
    );
    assert_eq!(hits(&zone, HitKind::Area), 1, "and the breath met it");
}

/// A breath pressed at a target on the left, the camera looking along +x: every yaw the body
/// had from the press to the breath, and whether the target was met. `others` stand about
/// (the caster is on team 1), `walls` are the map's.
fn breathed_at(mark: Vec3, others: &[(u8, Vec3)], walls: &[(Vec3, Vec3)]) -> (Vec<f32>, bool) {
    let pack = test_content::pack(RATE);
    let mut world = BoxWorld::floor();
    for (mins, maxs) in walls {
        world.push(*mins, *maxs);
    }
    let mut zone = zone_with(vec![(Vec3::new(0.0, 0.0, REST_Z), 0.0)]);
    let at = Vec3::new(0.0, 0.0, REST_Z);
    let me = zone.add_player_at(in_mode(&pack, "frostweaver", Mode::Rpg), 1, at, 0.0);
    let mut stands = |team, at: Vec3| {
        let sheet = Sheet::new(pack.build("blade").unwrap().clone(), &pack, team);
        zone.add_body(sheet, at + Vec3::Z * REST_Z, 0.0, Driver::Mind)
    };
    for (team, at) in others {
        stands(*team, *at);
    }
    let mark = stands(2, mark);
    let frame = |buttons| Input {
        target: mark,
        ..input(0.0, 0.0, buttons)
    };
    run(&mut zone, &world, &[(me, frame(0))], 2);
    tick(&mut zone, &world, &[(me, frame(buttons::SECONDARY))], 0);
    let mut yaws = Vec::new();
    for _ in 0..40 {
        let m = &zone.player(me).unwrap().mover;
        if m.script.is_some() {
            yaws.push(m.yaw);
        }
        if hits(&zone, HitKind::Area) > 0 {
            break;
        }
        tick(&mut zone, &world, &[(me, frame(0))], 0);
    }
    let met = zone.player(mark).unwrap().mover.statuses.has(Status::Chill);
    (yaws, met)
}

/// The director, 2026-12-28: "dummy number 2 is selected, from my same position, so target is
/// behind the first target, that fully disengages character facing target when using the
/// skill". A body in the line is no wall: whoever stands between, at any distance the client
/// presses from (95% of 200), the body turns to the one picked and the breath meets them.
#[test]
fn a_cone_goes_at_the_one_picked_whoever_stands_between() {
    let left = |far: f32| Vec3::new(0.0, far, 0.0);
    let mut wrong = Vec::new();
    for far in [128.0, 160.0, 186.0, 189.0] {
        for between in [
            vec![],
            vec![(2, left(far * 0.5))],
            vec![(1, left(far * 0.5))],
            vec![(2, left(48.0)), (2, left(90.0) + Vec3::X * 10.0)],
        ] {
            let (yaws, met) = breathed_at(left(far), &between, &[]);
            assert!(yaws.len() > 20, "wound up: {yaws:?}");
            let astray = yaws.iter().find(|y| (*y - 90.0).abs() > 1.0);
            if astray.is_some() || !met {
                wrong.push(format!("{far} off, {between:?}: {astray:?}, met {met}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The same for a blow and a bolt, and in the action mode for a target that is locked.
#[test]
fn a_blow_and_a_bolt_go_at_the_one_picked_past_a_body_too() {
    let pack = test_content::pack(RATE);
    let world = BoxWorld::floor();
    for mode in [Mode::Rpg, Mode::Action] {
        for (name, far) in [("blade", 70.0), ("frostweaver", 300.0)] {
            let at = Vec3::new(0.0, 0.0, REST_Z);
            let mut zone = zone_with(vec![(at, 0.0)]);
            let me = zone.add_player_at(in_mode(&pack, name, mode), 1, at, 0.0);
            let [_, mark] = [35.0, far].map(|y| {
                let foe = Sheet::new(pack.build("blade").unwrap().clone(), &pack, 2);
                zone.add_body(foe, Vec3::new(0.0, y, REST_Z), 0.0, Driver::Mind)
            });
            run(&mut zone, &world, &[(me, input(0.0, 0.0, 0))], 2);
            let press = Input {
                target: mark,
                ..input(0.0, 0.0, buttons::PRIMARY)
            };
            tick(&mut zone, &world, &[(me, press)], 0);
            run(&mut zone, &world, &[(me, input(0.0, 0.0, 0))], 2);
            let m = &zone.player(me).unwrap().mover;
            assert!(m.script.is_some(), "{mode:?} {name}: begun");
            assert!((m.yaw - 90.0).abs() < 1.0, "{mode:?} {name}: {}", m.yaw);
        }
    }
}

/// A wall is another matter: in Classic a press at a target it hides, or at one who is gone,
/// does not begin and costs nothing, and never goes the camera's way.
#[test]
fn a_press_at_a_target_behind_a_wall_does_not_begin_in_classic() {
    let pack = test_content::pack(RATE);
    let mut world = BoxWorld::floor();
    world.push(Vec3::new(-99.0, 60.0, 0.0), Vec3::new(99.0, 70.0, 200.0));
    for (mode, begins) in [(Mode::Rpg, false), (Mode::Action, true)] {
        for gone in [false, true] {
            let at = Vec3::new(0.0, 0.0, REST_Z);
            let mut zone = zone_with(vec![(at, 0.0)]);
            let me = zone.add_player_at(in_mode(&pack, "frostweaver", mode), 1, at, 0.0);
            let foe = Sheet::new(pack.build("blade").unwrap().clone(), &pack, 2);
            let foe = zone.add_body(foe, Vec3::new(0.0, 150.0, REST_Z), 0.0, Driver::Mind);
            let press = |buttons| Input {
                target: if gone { 9999 } else { foe },
                ..input(0.0, 0.0, buttons)
            };
            run(&mut zone, &world, &[(me, press(0))], 2);
            let focus = zone.player(me).unwrap().mover.focus;
            tick(&mut zone, &world, &[(me, press(buttons::SECONDARY))], 0);
            run(&mut zone, &world, &[(me, press(0))], 2);
            let m = &zone.player(me).unwrap().mover;
            assert_eq!(m.script.is_some(), begins, "{mode:?}, gone {gone}");
            assert_eq!(m.focus < focus, begins, "{mode:?}, gone {gone}");
        }
    }
}

/// VOCABULARY.md 6, 2026-12-27: an ability's own `recovery_ms`. The breath leaves 400 ms
/// after the press and the script goes on 500 ms more: the body stays turned to its
/// target, nothing else begins, a stagger ends it, and a dash that cuts recoveries cuts
/// it. `stop`: nothing, a stagger, or the dash (put among the build's actives), 10 ticks after
/// the breath. How many ticks after the breath the script ran, and what ran after it.
fn held_after_the_breath(stop: u8) -> (u32, Option<u8>, Option<u8>) {
    let pack = test_content::pack(RATE);
    let world = BoxWorld::floor();
    let mut zone = zone_with(vec![(Vec3::new(0.0, 0.0, REST_Z), 0.0)]);
    let at = Vec3::new(0.0, 0.0, REST_Z);
    let mut build = pack.build("frostweaver").unwrap().clone();
    build.actives[0] = pack.find("dash").unwrap();
    let me = zone.add_player_at(build, 1, at, 0.0);
    let foe = Sheet::new(pack.build("blade").unwrap().clone(), &pack, 2);
    let foe = zone.add_body(foe, Vec3::new(0.0, 128.0, REST_Z), 0.0, Driver::Mind);
    let (breath, dash) = (
        kit_index(&zone, me, "chill_wave"),
        kit_index(&zone, me, "dash"),
    );
    let frame = |buttons| Input {
        target: foe,
        ..input(0.0, 0.0, buttons)
    };
    let actives = &zone.player(me).unwrap().sheet.kit.actives;
    let key = actives.iter().position(|a| *a == Some(dash)).unwrap() as u8 + 1;
    run(&mut zone, &world, &[(me, frame(0))], 2);
    tick(&mut zone, &world, &[(me, frame(buttons::SECONDARY))], 0);
    let (mut after, mut then) = (0, None);
    for _ in 0..90 {
        let let_go = hits(&zone, HitKind::Area) > 0;
        let now = match (stop, after) {
            // (The first move, pressed in the hold: nothing of it begins.)
            (_, 4) => frame(buttons::PRIMARY),
            (1, 10) => {
                let stagger = crate::vocab::ApplyStatus {
                    status: Status::Stagger,
                    duration: 6,
                    magnitude: 1.0,
                    max_stacks: 1,
                    stacking: crate::vocab::StackRule::Refresh,
                    target: crate::vocab::StatusTarget::Hit,
                    dispellable: true,
                };
                // (The zone's own word: a mind at peace staggers nobody.)
                zone.apply_status(me, 0, &stagger);
                frame(0)
            }
            (2, 10) => Input {
                target: foe,
                ..active(0.0, 0.0, key)
            },
            _ => frame(0),
        };
        tick(&mut zone, &world, &[(me, now)], 0);
        match running(&zone, me) {
            Some(s) if s == breath && let_go => {
                after += 1;
                let m = &zone.player(me).unwrap().mover;
                assert_eq!(m.yaw, 90.0, "turned to its target while it is held");
            }
            Some(s) if s == breath => {}
            other => {
                then = other;
                break;
            }
        }
    }
    (after, then, Some(dash))
}

#[test]
fn a_breath_is_held_for_its_recovery_and_no_longer() {
    let pack = test_content::pack(RATE);
    let ab = &pack.abilities[pack.find("chill_wave").unwrap() as usize].ability;
    let (wound, held) = (RATE.ms_to_ticks(400), RATE.ms_to_ticks(500));
    assert_eq!(crate::build::script_release(ab), wound);
    assert_eq!(crate::build::script_commit(ab), wound);
    assert_eq!(crate::build::script_duration(ab), wound + held);
    // Left alone: the whole of it, the first move pressed in it refused.
    let (after, then, _) = held_after_the_breath(0);
    assert!(
        (held - 2..=held).contains(&after),
        "{after} ticks of {held}"
    );
    assert_eq!(then, None);
    // A stagger ends it where it comes.
    let (after, then, _) = held_after_the_breath(1);
    assert!((9..=11).contains(&after), "{after} ticks");
    assert_eq!(then, None);
    // And a dash that cuts recoveries begins at once.
    let (after, then, dash) = held_after_the_breath(2);
    assert!((9..=11).contains(&after), "{after} ticks");
    assert_eq!(then, dash);
}

#[test]
fn a_cone_is_level_but_for_who_aims_by_the_sight() {
    let near = [(40.0, 0.0), (128.0, 0.0)];
    // Nobody picked: the way of the frame (the camera's, or the click's), level. A mind
    // looks from its eyes at a middle: down, at who stands close.
    for who in [
        CLASSIC,
        (Mode::Rpg, Driver::Mind),
        (Mode::Action, Driver::Mind),
    ] {
        for pitch in [0.0, 30.0, 60.0] {
            let (struck, ..) = breath(who, pitch, false, &near);
            assert_eq!(struck, [true, true], "{who:?}, {pitch} down");
        }
    }
    let sight = (Mode::Action, Driver::Client);
    assert_eq!(breath(sight, 0.0, false, &near).0, [true, true]);
    assert_eq!(breath(sight, 60.0, false, &near).0, [false, false]);
}

/// MATRIX.md 8: the breath's chill and the shard's are one, and the third freezes.
#[test]
fn a_breath_after_two_shards_freezes() {
    use crate::vocab::{Trigger, Verb};
    let (_, mut zone, _, others) = breath(CLASSIC, 0.0, true, &[(100.0, 0.0)]);
    let pack = test_content::pack(RATE);
    let steps = |key: &str| {
        let at = pack.find(key).unwrap() as usize;
        pack.abilities[at].ability.steps[0].verb.clone()
    };
    let (Verb::Projectile(shard), Verb::AreaEffect(cone)) =
        (steps("ice_shard"), steps("chill_wave"))
    else {
        panic!("a shard and a cone");
    };
    let Trigger::Status(chill) = shard.on_hit[0] else {
        panic!("the shard chills");
    };
    let breathed = crate::vocab::ApplyStatus {
        target: chill.target,
        ..cone.effects[0]
    };
    assert_eq!(breathed, chill);
    let foe = others[0];
    let frozen = |zone: &Zone| zone.player(foe).unwrap().mover.statuses.has(Status::Root);
    zone.apply_status(foe, 0, &chill);
    assert!(!frozen(&zone));
    zone.apply_status(foe, 0, &chill);
    assert!(frozen(&zone));
}

/// The ability's id of a key of the pack (`ZoneEvent::Hit::ability`, `ZoneEvent::Done`).
fn ability_id(pack: &ContentPack, key: &str) -> u16 {
    pack.abilities[pack.find(key).expect(key) as usize]
        .ability
        .id
        .0
}

/// What `by` landed with, blow by blow, of one kind.
fn landed_with(zone: &Zone, by: EntityId, kind: HitKind) -> Vec<u16> {
    zone.events
        .iter()
        .filter_map(|e| match e {
            ZoneEvent::Hit {
                attacker,
                kind: k,
                ability,
                ..
            } if *attacker == by && *k == kind => Some(*ability),
            _ => None,
        })
        .collect()
}

/// A blow names the ability that landed it, fixed when its swing, bolt or area was made
/// (START.md 5, "Toma's questions": a cell's own use is judged by it): the sword's swing,
/// the crossbow's bolt, the fireball's bolt and the area it bursts into, the stomp's area.
/// A riposte and a status's pulse name none (0).
#[test]
fn a_blow_names_the_ability_that_landed_it() {
    let pack = test_content::pack(RATE);
    // The sword's swing.
    let (world, mut zone, ids) = arena(&[
        (Vec3::new(0.0, 0.0, REST_Z), 0.0),
        (Vec3::new(48.0, 0.0, REST_Z), 180.0),
    ]);
    let (a, b) = (ids[0], ids[1]);
    let idle = input(180.0, 0.0, 0);
    run(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, buttons::PRIMARY)), (b, idle)],
        13,
    );
    assert_eq!(
        landed_with(&zone, a, HitKind::Melee),
        [ability_id(&pack, "sword")]
    );
    // The crossbow's bolt.
    let (world, mut zone, ids) = arena_with(vec![
        (
            bolt_build(&pack, "crossbow"),
            Vec3::new(0.0, 0.0, REST_Z),
            0.0,
        ),
        (phase2_build(&pack), Vec3::new(120.0, 0.0, REST_Z), 180.0),
    ]);
    let (a, b) = (ids[0], ids[1]);
    tick(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, buttons::PRIMARY)), (b, idle)],
        0,
    );
    run(&mut zone, &world, &[(a, input(0.0, 0.0, 0)), (b, idle)], 40);
    assert_eq!(
        landed_with(&zone, a, HitKind::Projectile),
        [ability_id(&pack, "crossbow")]
    );
    // The fireball's bolt, and the area it bursts into on the body beside.
    let caster = Build {
        actives: vec![pack.find("fireball").expect("fireball")],
        ..phase2_build(&pack)
    };
    // (Its burst is for the foes since the skills pass, VOCABULARY.md 5.3 `hurts`: the two it
    // is thrown at are of another side.)
    let (world, mut zone, ids) = arena_with(vec![(caster, Vec3::new(0.0, 0.0, REST_Z), 0.0)]);
    let me = ids[0];
    for at in [
        Vec3::new(300.0, 0.0, REST_Z),
        Vec3::new(320.0, 25.0, REST_Z),
    ] {
        zone.add_player_at(phase2_build(&pack), 1, at, 180.0);
    }
    run(&mut zone, &world, &[(me, input(0.0, 0.0, 0))], 4);
    tick(&mut zone, &world, &[(me, active(0.0, 0.0, 1))], 0);
    run(
        &mut zone,
        &world,
        &[(me, input(0.0, 0.0, 0))],
        2 * RATE.hz() as usize,
    );
    let fireball = ability_id(&pack, "fireball");
    assert_eq!(landed_with(&zone, me, HitKind::Projectile), [fireball]);
    let burst = landed_with(&zone, me, HitKind::Area);
    assert!(
        !burst.is_empty() && burst.iter().all(|&a| a == fireball),
        "{burst:?}"
    );
    // The stomp's area.
    let (world, mut zone, ids) = arena_with(vec![
        (stomping_ironclad(&pack), Vec3::new(0.0, 0.0, REST_Z), 0.0),
        (
            pack.build("blade").unwrap().clone(),
            Vec3::new(100.0, 0.0, REST_Z),
            180.0,
        ),
    ]);
    let (a, b) = (ids[0], ids[1]);
    tick(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, buttons::SECONDARY)), (b, idle)],
        0,
    );
    run(&mut zone, &world, &[(a, input(0.0, 0.0, 0)), (b, idle)], 28);
    assert_eq!(
        landed_with(&zone, a, HitKind::Area),
        [ability_id(&pack, "stomp")]
    );
    // A riposte is no ability's: b parries a's sword and its counter lands on a.
    let (world, mut zone, ids) = arena_builds(&[
        ("blade", Vec3::new(0.0, 0.0, REST_Z), 0.0),
        ("blade", Vec3::new(50.0, 0.0, REST_Z), 180.0),
    ]);
    let (a, b) = (ids[0], ids[1]);
    tick(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, buttons::PRIMARY)), (b, idle)],
        0,
    );
    run(&mut zone, &world, &[(a, input(0.0, 0.0, 0)), (b, idle)], 2);
    tick(
        &mut zone,
        &world,
        &[
            (a, input(0.0, 0.0, 0)),
            (b, input(180.0, 0.0, buttons::GUARD)),
        ],
        0,
    );
    run(&mut zone, &world, &[(a, input(0.0, 0.0, 0)), (b, idle)], 12);
    assert!(
        zone.events
            .iter()
            .any(|e| matches!(e, ZoneEvent::Parried { .. }))
    );
    assert_eq!(landed_with(&zone, b, HitKind::Melee), [0]);
    // A burn's pulses name none; the firebolt that lit it names itself.
    let (world, mut zone, ids) = arena_with(vec![
        (
            bolt_build(&pack, "firebolt"),
            Vec3::new(0.0, 0.0, REST_Z),
            0.0,
        ),
        (phase2_build(&pack), Vec3::new(200.0, 0.0, REST_Z), 180.0),
    ]);
    let (a, b) = (ids[0], ids[1]);
    tick(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, buttons::PRIMARY)), (b, idle)],
        0,
    );
    run(&mut zone, &world, &[(a, input(0.0, 0.0, 0)), (b, idle)], 94);
    assert_eq!(
        landed_with(&zone, a, HitKind::Projectile),
        [ability_id(&pack, "firebolt")]
    );
    let pulses = landed_with(&zone, a, HitKind::Dot);
    assert!(
        !pulses.is_empty() && pulses.iter().all(|&a| a == 0),
        "{pulses:?}"
    );
}

/// What `by`'s scripts were told carried through with.
fn carried_with(zone: &Zone, by: EntityId) -> Vec<u16> {
    zone.events
        .iter()
        .filter_map(|e| match e {
            ZoneEvent::Carried { actor, ability } if *actor == by => Some(*ability),
            _ => None,
        })
        .collect()
}

/// A script is told carried through once (`ZoneEvent::Carried`, from `Mover::carried`), with its
/// ability, when its last step has resolved: a recovery cut short afterwards (by a dash) takes
/// nothing back. One cut before its last step is not told: by a stagger, by a blow that breaks
/// a casting, by letting go (START.md 5, "Toma's questions": an ability that deals no damage of
/// its own answers when it has been carried through).
#[test]
fn a_script_is_told_carried_through_when_its_last_step_resolves() {
    use crate::vocab::{ApplyStatus, StackRule, StatusTarget};
    let pack = test_content::pack(RATE);
    let (sword, dash) = (ability_id(&pack, "sword"), ability_id(&pack, "dash"));
    let firebolt = ability_id(&pack, "firebolt");
    let still = input(0.0, 0.0, 0);
    let swing = input(0.0, 0.0, buttons::PRIMARY);
    // The firebolt cast to its end: its one step (at 200 ms) resolved, it is told once. (A
    // sword's one step is at its press, its windup the swing's own: it is told at once.)
    let casting = || {
        arena_with(vec![
            (
                bolt_build(&pack, "firebolt"),
                Vec3::new(0.0, 0.0, REST_Z),
                0.0,
            ),
            (phase2_build(&pack), Vec3::new(600.0, 600.0, REST_Z), 180.0),
        ])
    };
    let (world, mut zone, ids) = casting();
    let (a, b) = (ids[0], ids[1]);
    tick(&mut zone, &world, &[(a, swing), (b, still)], 0);
    run(&mut zone, &world, &[(a, still), (b, still)], 60);
    assert_eq!(carried_with(&zone, a), [firebolt]);
    // A stagger in its cast cuts it before its step: nothing is told.
    let (world, mut zone, ids) = casting();
    let (a, b) = (ids[0], ids[1]);
    tick(&mut zone, &world, &[(a, swing), (b, still)], 0);
    run(&mut zone, &world, &[(a, still), (b, still)], 2);
    assert!(
        zone.player(a).unwrap().mover.script.is_some(),
        "in its cast"
    );
    let stagger = ApplyStatus {
        status: Status::Stagger,
        duration: 30,
        magnitude: 1.0,
        max_stacks: 1,
        stacking: StackRule::Refresh,
        target: StatusTarget::Hit,
        dispellable: false,
    };
    zone.apply_status(a, b, &stagger);
    assert!(zone.player(a).unwrap().mover.statuses.staggered());
    run(&mut zone, &world, &[(a, still), (b, still)], 60);
    assert_eq!(carried_with(&zone, a), []);
    // A blow that breaks a casting: the firebolt (a blow breaks it) loses its cast to a sword
    // that lands first; the sword is told, the firebolt is not.
    let (world, mut zone, ids) = arena_with(vec![
        (
            bolt_build(&pack, "firebolt"),
            Vec3::new(0.0, 0.0, REST_Z),
            0.0,
        ),
        (phase2_build(&pack), Vec3::new(48.0, 0.0, REST_Z), 180.0),
    ]);
    let (caster, swordsman) = (ids[0], ids[1]);
    tick(
        &mut zone,
        &world,
        &[
            (caster, still),
            (swordsman, input(180.0, 0.0, buttons::PRIMARY)),
        ],
        0,
    );
    tick(
        &mut zone,
        &world,
        &[(caster, swing), (swordsman, input(180.0, 0.0, 0))],
        0,
    );
    run(
        &mut zone,
        &world,
        &[(caster, still), (swordsman, input(180.0, 0.0, 0))],
        60,
    );
    assert!(
        zone.events
            .iter()
            .any(|e| matches!(e, ZoneEvent::Hit { target, .. } if *target == caster)),
        "the sword landed on the caster"
    );
    assert_eq!(carried_with(&zone, swordsman), [sword]);
    assert_eq!(carried_with(&zone, caster), []);
    // Let go of in its cast (a scene's hold, a death): nothing is told.
    let (world, mut zone, ids) = casting();
    let (a, b) = (ids[0], ids[1]);
    tick(&mut zone, &world, &[(a, swing), (b, still)], 0);
    run(&mut zone, &world, &[(a, still), (b, still)], 2);
    zone.player_mut(a).unwrap().mover.let_go();
    run(&mut zone, &world, &[(a, still), (b, still)], 60);
    assert_eq!(carried_with(&zone, a), []);
    // A dash cuts the swing's recovery: the swing's blow had resolved, so both are told.
    let (world, mut zone, ids) = arena(&[(Vec3::new(0.0, 0.0, REST_Z), 0.0)]);
    let a = ids[0];
    tick(&mut zone, &world, &[(a, swing)], 0);
    let mut cut = false;
    for _ in 0..40 {
        let p = zone.player(a).unwrap();
        let in_recovery = p.mover.script.is_some_and(|s| {
            let ab = &p.sheet.kit.abilities[s.ability as usize];
            let elapsed = p.last_input_tick.wrapping_sub(s.started);
            ab.id.0 == sword && elapsed > crate::build::script_commit(ab)
        });
        if in_recovery && !cut {
            tick(&mut zone, &world, &[(a, active(0.0, 0.0, 1))], 0);
            cut = true;
        } else {
            tick(&mut zone, &world, &[(a, still)], 0);
        }
    }
    run(&mut zone, &world, &[(a, still)], 30);
    assert!(cut, "the swing came to its recovery");
    assert_eq!(carried_with(&zone, a), [sword, dash]);
}

/// The staff's spells (2026-12-31), VOCABULARY.md 5.3: what an area whose `hurts` is `Foes` does
/// to its caster, one of the caster's side and a foe, all three in it: how much health each
/// lost and whether each got the bane it lays.
fn in_a_burst(key: &str, hurts: Hurts, bane: Status) -> ([(i32, bool); 3], bool) {
    let world = BoxWorld::floor();
    let mut pack = test_content::pack(RATE);
    let row = pack.find(key).unwrap();
    for step in &mut pack.abilities[row as usize].ability.steps {
        let area = match &mut step.verb {
            Verb::AreaEffect(area) => Some(area),
            Verb::Projectile(p) => p.on_hit.iter_mut().find_map(|t| match t {
                crate::vocab::Trigger::Area(area) => Some(area),
                _ => None,
            }),
            _ => None,
        };
        let area = area.expect("an area");
        (area.hurts, area.exclude_actor) = (hurts, false);
    }
    // (It stands where the Sorceress's haste does, her first active: not the kit's first slot.)
    let haste = pack.find("haste").unwrap() as usize;
    pack.abilities[haste].ability = pack.abilities[row as usize].ability.clone();
    let mut zone = Zone::new(RATE, 1, Vec::new(), pack);
    let mage = zone.content.build("frostweaver").unwrap().clone();
    let other = zone.content.build("ironclad").unwrap().clone();
    let caster = zone.add_player_at(mage, 1, Vec3::new(0.0, 0.0, REST_Z), 0.0);
    let ally = zone.add_player_at(other.clone(), 1, Vec3::new(30.0, 45.0, REST_Z), 0.0);
    let foe = zone.add_player_at(other, 2, Vec3::new(50.0, 0.0, REST_Z), 0.0);
    let slot = zone.player(caster).unwrap().sheet.kit.actives[0].unwrap();
    assert_ne!(slot, 0);
    let all = [caster, ally, foe];
    let begins = all.map(|id| zone.player(id).unwrap().health);
    let still = input(0.0, 0.0, 0);
    let (mut got, mut own) = ([false; 3], true);
    for t in 0..RATE.ms_to_ticks(900) {
        let cast = Input {
            ability: if t == 0 { 1 } else { 0 },
            ..still
        };
        let frames = [(caster, cast), (ally, still), (foe, still)];
        tick(&mut zone, &world, &frames, 0);
        own &= zone.areas().iter().all(|a| a.ability == slot);
        for (id, got) in all.into_iter().zip(&mut got) {
            *got |= zone.player(id).unwrap().mover.statuses.has(bane);
        }
    }
    let lost = all.map(|id| zone.player(id).unwrap().health);
    let each = std::array::from_fn(|i| (begins[i] - lost[i], got[i]));
    (each, own)
}

/// An area for the foes alone neither hurts its caster and the caster's side nor lays its bane
/// on them; one that does not say so does both. A bolt's burst is of the bolt's own ability.
#[test]
fn an_area_for_the_foes_lays_its_bane_on_them_alone() {
    for (key, bane) in [("frost_nova", Status::Chill), ("fireball", Status::Burn)] {
        let ([caster, ally, foe], own) = in_a_burst(key, Hurts::Foes, bane);
        assert_eq!((caster, ally), ((0, false), (0, false)), "{key}");
        assert!(foe.0 > 0 && foe.1, "{key}: {foe:?}");
        assert!(own, "{key}: another ability's area");
        let ([caster, ally, foe], _) = in_a_burst(key, Hurts::Everyone, bane);
        for (who, one) in [("caster", caster), ("ally", ally), ("foe", foe)] {
            assert!(one.0 > 0 && one.1, "{key}, everyone's, the {who}: {one:?}");
        }
    }
}

/// War Standard's Fortify is for the caster's side alone (`target = "allies"`, 2026-12-31): the
/// caster and an ally beside the banner have it, a foe as near has not.
#[test]
fn a_banner_hardens_its_own_side_alone() {
    let world = BoxWorld::floor();
    let pack = test_content::pack(RATE);
    let banner = pack.find("war_standard").unwrap() as usize;
    let banner = pack.abilities[banner].ability.clone();
    let mut zone = Zone::new(RATE, 1, Vec::new(), pack);
    let build = zone.content.build("ironclad").unwrap().clone();
    let mut put = |team, y| zone.add_player_at(build.clone(), team, Vec3::new(0.0, y, REST_Z), 0.0);
    let all = [put(1, 0.0), put(1, 100.0), put(2, -100.0)];
    let kit = &mut zone.player_mut(all[0]).unwrap().sheet.kit;
    let slot = kit.push(banner, false);
    kit.actives[0] = Some(slot);
    let still = input(0.0, 0.0, 0);
    let press = Input {
        ability: 1,
        ..still
    };
    let frames = |first| [(all[0], first), (all[1], still), (all[2], still)];
    tick(&mut zone, &world, &frames(press), 0);
    run(&mut zone, &world, &frames(still), 20);
    let has = all.map(|id| {
        let p = zone.player(id).unwrap();
        p.mover.statuses.has(Status::Fortify)
    });
    assert_eq!(has, [true, true, false]);
}

/// A charge that meets somebody strikes them there and then: the blow and the knockdown at the
/// end of its script come on the tick after the body is stopped, not when the whole run would
/// have been over.
#[test]
fn a_charge_strikes_where_it_stops() {
    // (Along an axis, and along the diagonal, where a box is met at its corner.)
    for yaw in [0.0, 45.0, 30.0] {
        let (world, mut zone, a, b) = duel(yaw, 90.0);
        let way = crate::movement::yaw_vectors(yaw).0;
        zone.player_mut(b).unwrap().mover.mv.origin = way * 100.0 + Vec3::Z * REST_Z;
        let pack = crate::sim::test_content::pack(zone.rate);
        let charge = &pack.abilities[pack.find("charge").unwrap() as usize].ability;
        let p = zone.player_mut(a).unwrap();
        let slot = p.sheet.kit.actives[0].unwrap() as usize;
        p.sheet.kit.durations[slot] = crate::build::script_duration(charge);
        p.sheet.kit.abilities[slot] = charge.clone();
        let whole = zone.player(b).unwrap().health;
        let still = |buttons| [(a, input(yaw, 0.0, buttons)), (b, input(180.0, 0.0, 0))];
        tick(&mut zone, &world, &still(buttons::ABILITY1), 0);
        // Some 70 units to run at 700 a second: there in seven ticks, where the run is of 26.
        run(&mut zone, &world, &still(0), 15);
        let struck = zone.player(b).unwrap();
        assert!(struck.health < whole, "{yaw}: struck on contact");
        assert!(struck.mover.statuses.downed(), "{yaw}: and put down");
        let over = zone.player(a).unwrap().mover.script.is_none();
        assert!(over, "{yaw}: and over");
    }
}
