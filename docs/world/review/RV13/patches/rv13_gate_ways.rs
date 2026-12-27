
/// Review RV13 (not for the repository): the ways round and over a gate that opens by the
/// journey, on a built land that holds the two `gm_gate` rows (`GM_TEST_LAND`: the land's
/// directory). One body of the zone's own mover (`Zone::step`, the bars set with
/// `Zone::set_gates` as the zone sets them for an unbound character) is sent from the
/// valley's side at the bar, and at every stretch of the two watch posts' walls: walking, with
/// a jump, with one active of the `musketeer` preset (`RV13_SLOT`: 2 its Dash, the default; 3
/// its Leap; 1 is its body's Overhead) and with a jump and that active in the next frame. (Until
/// 11:45 the ways were named "Leap" though the active pressed was the Dash: logs 04 to 08.)
/// Prints one line a
/// way that ends beyond the wall's line; judges nothing but that the harness itself can pass
/// an open gate.
#[cfg(test)]
mod rv13_gate_ways {
    use super::*;
    use crate::{ZoneConfig, ZoneWorld};
    use gm_core::build::ContentPack;
    use gm_core::sim::{Input, buttons};
    use gm_net::transport::{Identity, server_config};
    use std::path::Path;
    use std::sync::Arc;

    fn a_run(world: ZoneWorld) -> Run {
        let identity = Identity::generate(&["localhost"]).unwrap();
        let endpoint = quinn::Endpoint::server(
            server_config(&identity).unwrap(),
            "127.0.0.1:0".parse().unwrap(),
        )
        .unwrap();
        let cfg = ZoneConfig {
            wild: true,
            ..ZoneConfig::default()
        };
        Run::start(cfg, Arc::new(world), endpoint, None)
    }

    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Way {
        Walk,
        Jump(f32),
        Skill(f32),
        JumpSkill(f32),
    }

    /// The active pressed as "the skill" (`RV13_SLOT`, 1-based; 2 when unsaid).
    fn slot() -> u8 {
        std::env::var("RV13_SLOT")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(2)
    }

    struct Went {
        end_s: f32,
        least_s: f32,
        end: Vec3,
        ground: f32,
    }

    /// One body from 560 units off `centre` on the valley's side (`n` points to it), walking
    /// at the line through `centre` across `n` for five seconds. `s` is how far the body's
    /// middle is on the valley's side of that line.
    fn go(
        world: &dyn CollisionWorld,
        pack: &ContentPack,
        rate: gm_core::tick::TickRate,
        bars: &[Aabb],
        centre: Vec2,
        n: Vec2,
        top: f32,
        way: Way,
        path: bool,
    ) -> Option<Went> {
        let from = centre + n * 560.0;
        let high = Vec3::new(from.x, from.y, top + 900.0);
        let down = world.trace(Hull::Player, high, high - Vec3::Z * 4000.0);
        if down.start_solid || down.fraction >= 1.0 {
            return None;
        }
        let yaw = (-n.y).atan2(-n.x).to_degrees();
        let mut zone = Zone::new(rate, 7, Vec::new(), pack.clone());
        let build = pack.build("musketeer").unwrap().clone();
        let id = zone.add_player_at(build, 1, down.end + Vec3::Z, yaw);
        zone.set_gates(id, bars.to_vec());
        let (mut jumped, mut leapt) = (None::<usize>, false);
        let mut least = f32::INFINITY;
        let ticks = (4.0 / rate.dt()) as usize;
        for i in 0..ticks {
            let p = zone.player(id).unwrap();
            let at = p.mover.mv.origin;
            let s = (at.truncate() - centre).dot(n);
            least = least.min(s);
            let gap = s - 19.0 - 16.0;
            let mut input = Input {
                buttons: 0,
                yaw,
                pitch: 0.0,
                forward: 1.0,
                side: 0.0,
                ability: 0,
                held: 0,
                target: 0,
                use_slot: 0,
            };
            match way {
                Way::Walk => {}
                Way::Jump(d) | Way::JumpSkill(d) if jumped.is_none() && gap <= d => {
                    input.buttons = buttons::JUMP;
                    jumped = Some(i);
                }
                Way::JumpSkill(_) if !leapt && jumped.is_some_and(|j| i > j) => {
                    input.ability = slot();
                    leapt = true;
                }
                Way::Skill(d) if !leapt && gap <= d => {
                    input.ability = slot();
                    leapt = true;
                }
                _ => {}
            }
            let t = p.last_input_tick + p.queued_frames() as u32 + 1;
            if path && (i % 8 == 0 || input.buttons != 0 || input.ability != 0) {
                let under = world.trace(Hull::Player, at, at - Vec3::Z * 2000.0);
                println!(
                    "    tick {i:3}: {:.0},{:.0},{:.0} s {s:.0}, {:.0} over what is under it, on the ground: {}{}{}",
                    at.x,
                    at.y,
                    at.z,
                    at.z - under.end.z,
                    p.mover.mv.on_ground,
                    if input.buttons != 0 { " JUMP" } else { "" },
                    if input.ability != 0 { " THE SKILL" } else { "" }
                );
            }
            zone.queue_input(id, t, input, 0);
            zone.step(world);
        }
        let end = zone.player(id).unwrap().mover.mv.origin;
        Some(Went {
            end_s: (end.truncate() - centre).dot(n),
            least_s: least,
            end,
            ground: down.end.z,
        })
    }

    #[tokio::test]
    #[ignore = "review RV13: needs a built land with the gates' rows in GM_TEST_LAND"]
    async fn the_ways_round_and_over_a_gate_shut_by_the_journey() {
        let dir = std::env::var("GM_TEST_LAND").expect("GM_TEST_LAND: the land's directory");
        let (world, _) = ZoneWorld::load_land(Path::new(&dir)).unwrap();
        let run = a_run(world);
        let land = run.world.land().unwrap();
        let gates = land.gates().to_vec();
        println!("{} gates: {gates:?}", gates.len());
        {
            let mut zone = Zone::new(run.zone.rate, 7, Vec::new(), run.zone.content.clone());
            let build = run.zone.content.build("musketeer").unwrap().clone();
            let id = zone.add_player_at(build, 1, Vec3::ZERO, 0.0);
            let kit = &zone.player(id).unwrap().sheet.kit;
            let a = kit.actives[slot() as usize - 1].expect("the preset has that active");
            println!(
                "the skill of these ways: active {} of the preset musketeer, {}",
                slot(),
                kit.abilities[a as usize].name
            );
        }
        // (A land with no `gm_gate` yet: the two bars as the package's own test land had them,
        // so that the ways are tried on a land whose gateways hold no leaf of the places.)
        let bars = if gates.is_empty() {
            vec![
                Aabb::new(
                    Vec3::new(83344.0, 48846.0, 5700.0),
                    Vec3::new(83602.0, 48888.0, 6100.0),
                ),
                Aabb::new(
                    Vec3::new(50448.0, 95873.0, 7600.0),
                    Vec3::new(50480.0, 96133.0, 8000.0),
                ),
            ]
        } else {
            gm_land::gate::shut_bars(&gates, &[], false)
        };
        let world = run.world.collision();
        let (pack, rate) = (&run.zone.content, run.zone.rate);
        let ways = [
            Way::Walk,
            Way::Jump(40.0),
            Way::Jump(90.0),
            Way::Skill(60.0),
            Way::Skill(150.0),
            Way::JumpSkill(120.0),
            Way::JumpSkill(220.0),
            Way::JumpSkill(320.0),
            Way::JumpSkill(420.0),
        ];
        // The two gates: across the opening, with the bars (an unbound character) and, for
        // the harness, without (a bound one that has the trial).
        let posts = [
            ("Narrows watch post", Vec2::new(83473.0, 48867.0), -5.53f32, Vec2::Y, 5771.0f32),
            ("West Pass watch post", Vec2::new(50448.0, 96003.0), -87.05, Vec2::X, 7743.0),
        ];
        for (post, mid, wall_yaw, valley, sill) in posts {
            let along = Vec2::from_angle(wall_yaw.to_radians());
            let mut n = along.perp();
            if n.dot(valley) < 0.0 {
                n = -n;
            }
            let open = go(world, pack, rate, &[], mid, n, sill + 400.0, Way::Walk, false).unwrap();
            println!("{post}: open, walking: ends {:.0} beyond the line", -open.end_s);
            assert!(open.end_s < -200.0, "the harness cannot pass an open gate");
            for off in [-120.0f32, -96.0, -48.0, 0.0, 48.0, 96.0, 120.0] {
                for way in ways {
                    let c = mid + along * off;
                    let Some(w) = go(world, pack, rate, &bars, c, n, sill + 400.0, way, false) else {
                        println!("{post}: the bar at {off}: no ground to start from");
                        continue;
                    };
                    let word = if w.end_s < -40.0 { "BEYOND" } else { "held" };
                    println!(
                        "{post}: the bar, {off:+.0} along it, {way:?}: {word}; ends s {:.1} (least {:.1}), z {:.0} over the start's ground",
                        w.end_s,
                        w.least_s,
                        w.end.z - w.ground
                    );
                }
            }
        }
        // The walls: every stretch's middle, not nearer than 96 units to the last one tried.
        let boxes = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/land/valley/boxes.csv"
        ))
        .unwrap();
        let paths: Vec<Vec2> = std::env::var("RV13_PATHS")
            .unwrap_or_default()
            .split(';')
            .filter_map(|p| {
                let (x, y) = p.split_once(',')?;
                Some(Vec2::new(x.trim().parse().ok()?, y.trim().parse().ok()?))
            })
            .collect();
        let only_paths = !paths.is_empty();
        let (mut tried, mut beyond, mut no_start) = (0, 0, 0);
        let mut last: Option<Vec2> = None;
        for line in boxes.lines() {
            let f: Vec<&str> = line.split(',').collect();
            let Some((post, _, _, valley, _)) = posts.iter().find(|p| p.0 == f[0]) else {
                continue;
            };
            if f[1] != "wall stretch" {
                continue;
            }
            let num = |i: usize| f[i].parse::<f32>().unwrap();
            let (c, yaw, z0, z1) = (Vec2::new(num(3), num(4)), num(7), num(8), num(9));
            if last.is_some_and(|l| l.distance(c) < 96.0) {
                continue;
            }
            last = Some(c);
            if only_paths && !paths.iter().any(|p| p.distance(c) < 8.0) {
                continue;
            }
            let mut n = Vec2::from_angle(yaw.to_radians()).perp();
            if n.dot(*valley) < 0.0 {
                n = -n;
            }
            let path = paths.iter().any(|p| p.distance(c) < 8.0);
            for way in ways {
                if path {
                    println!("  the path at {:.0},{:.0}, {way:?}:", c.x, c.y);
                }
                let Some(w) = go(world, pack, rate, &bars, c, n, z1, way, path) else {
                    no_start += 1;
                    continue;
                };
                tried += 1;
                if w.least_s < 34.0 {
                    beyond += 1;
                    println!(
                        "{post}: the wall at {:.0},{:.0} (z {z0:.0} to {z1:.0}; the start's ground {:.0}), {way:?}: {}; ends s {:.1} (least {:.1}) at {:.0},{:.0},{:.0}",
                        c.x,
                        c.y,
                        w.ground,
                        if w.end_s < -40.0 { "BEYOND" } else { "on it or back" },
                        w.end_s,
                        w.least_s,
                        w.end.x,
                        w.end.y,
                        w.end.z
                    );
                }
            }
        }
        println!("the walls: {tried} ways tried, {beyond} reached the wall's line or beyond, {no_start} had no ground to start from");
    }
}

/// Review RV13 (not for the repository): whether a body gets on foot from the Narrows' rest
/// place to the foot of the wall's west end, where the Dash carries it over: it walks at
/// points 150 units on the valley's side of the wall's stretches, one after the other going
/// west, jumping when it has stood still for a quarter of a second. Prints where it is every
/// two seconds and where it ends; judges nothing.
#[cfg(test)]
mod rv13_gate_route {
    use super::*;
    use crate::{ZoneConfig, ZoneWorld};
    use gm_core::sim::{Input, buttons};
    use gm_net::transport::{Identity, server_config};
    use std::path::Path;
    use std::sync::Arc;

    #[tokio::test]
    #[ignore = "review RV13: needs a built land in GM_TEST_LAND"]
    async fn on_foot_from_the_narrows_rest_place_to_the_walls_west_end() {
        let dir = std::env::var("GM_TEST_LAND").expect("GM_TEST_LAND: the land's directory");
        let (world, _) = ZoneWorld::load_land(Path::new(&dir)).unwrap();
        let identity = Identity::generate(&["localhost"]).unwrap();
        let endpoint = quinn::Endpoint::server(
            server_config(&identity).unwrap(),
            "127.0.0.1:0".parse().unwrap(),
        )
        .unwrap();
        let cfg = ZoneConfig {
            wild: true,
            ..ZoneConfig::default()
        };
        let run = Run::start(cfg, Arc::new(world), endpoint, None);
        let world = run.world.collision();
        let (pack, rate) = (&run.zone.content, run.zone.rate);
        // The way: 150 units north of each stretch of the Narrows' wall west of the gate,
        // from the gate westwards, down to the stretch at 79546.
        let boxes = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/land/valley/boxes.csv"
        ))
        .unwrap();
        let mut way: Vec<Vec2> = boxes
            .lines()
            .map(|l| l.split(',').collect::<Vec<_>>())
            .filter(|f| f[0] == "Narrows watch post" && f[1] == "wall stretch")
            .map(|f| Vec2::new(f[3].parse().unwrap(), f[4].parse().unwrap()))
            .filter(|c| c.x < 83200.0 && c.x > 79500.0)
            .map(|c| c + Vec2::Y * 150.0)
            .collect();
        way.sort_by(|a, b| b.x.total_cmp(&a.x));
        let start = Vec3::new(83185.0, 49058.0, 5773.0 + 30.0);
        let down = world.trace(Hull::Player, start, start - Vec3::Z * 400.0);
        let mut zone = Zone::new(rate, 7, Vec::new(), pack.clone());
        let build = pack.build("musketeer").unwrap().clone();
        let id = zone.add_player_at(build, 1, down.end + Vec3::Z, 180.0);
        let (mut next, mut still, mut last) = (0usize, 0u32, down.end);
        let ticks = (120.0 / rate.dt()) as usize;
        for i in 0..ticks {
            let p = zone.player(id).unwrap();
            let at = p.mover.mv.origin;
            while next < way.len() && at.truncate().distance(way[next]) < 96.0 {
                next += 1;
            }
            if next == way.len() {
                println!("reached the last point of the way at tick {i}: {:.0},{:.0},{:.0}", at.x, at.y, at.z);
                break;
            }
            let to = way[next] - at.truncate();
            let yaw = to.y.atan2(to.x).to_degrees();
            still = if at.distance(last) < 0.5 { still + 1 } else { 0 };
            last = at;
            let jump = still > 16 && i % 32 < 2;
            let input = Input {
                buttons: if jump { buttons::JUMP } else { 0 },
                yaw,
                pitch: 0.0,
                forward: 1.0,
                side: 0.0,
                ability: 0,
                held: 0,
                target: 0,
                use_slot: 0,
            };
            if i % 128 == 0 {
                println!(
                    "tick {i:4}: {:.0},{:.0},{:.0}, point {next} of {} ({:.0},{:.0}), on the ground: {}",
                    at.x, at.y, at.z, way.len(), way[next].x, way[next].y, p.mover.mv.on_ground
                );
            }
            let t = p.last_input_tick + p.queued_frames() as u32 + 1;
            zone.queue_input(id, t, input, 0);
            zone.step(world);
        }
        let end = zone.player(id).unwrap().mover.mv.origin;
        println!("ends at {:.0},{:.0},{:.0}, point {next} of {}", end.x, end.y, end.z, way.len());
    }
}

/// Review RV13 (not for the repository): the whole way out for a body to which both gates
/// are shut: on foot from the Narrows' rest place along the wall to its west end, a run at the
/// wall there with one active pressed 60 units before its face, and on foot from where it comes
/// down to the road beyond the gate. The body: `RV13_BODY` (a body's key: that body at its
/// floors, a newcomer that has spent nothing, its body skill the active 1) or, unsaid, the
/// preset `musketeer`; the active: `RV13_SLOT` (1 with a body, 2 with the preset when unsaid).
/// Prints where it is every two seconds; judges nothing.
#[cfg(test)]
mod rv13_gate_out {
    use super::*;
    use crate::{ZoneConfig, ZoneWorld};
    use gm_core::sim::{Input, buttons};
    use gm_net::transport::{Identity, server_config};
    use std::path::Path;
    use std::sync::Arc;

    #[tokio::test]
    #[ignore = "review RV13: needs a built land in GM_TEST_LAND"]
    async fn out_of_the_valley_over_the_walls_west_end_with_both_gates_shut() {
        let dir = std::env::var("GM_TEST_LAND").expect("GM_TEST_LAND: the land's directory");
        let (world, _) = ZoneWorld::load_land(Path::new(&dir)).unwrap();
        let identity = Identity::generate(&["localhost"]).unwrap();
        let endpoint = quinn::Endpoint::server(
            server_config(&identity).unwrap(),
            "127.0.0.1:0".parse().unwrap(),
        )
        .unwrap();
        let cfg = ZoneConfig {
            wild: true,
            ..ZoneConfig::default()
        };
        let run = Run::start(cfg, Arc::new(world), endpoint, None);
        let world = run.world.collision();
        let (pack, rate) = (&run.zone.content, run.zone.rate);
        let bars = vec![
            Aabb::new(
                Vec3::new(83344.0, 48846.0, 5700.0),
                Vec3::new(83602.0, 48888.0, 6100.0),
            ),
            Aabb::new(
                Vec3::new(50448.0, 95873.0, 7600.0),
                Vec3::new(50480.0, 96133.0, 8000.0),
            ),
        ];
        let boxes = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/land/valley/boxes.csv"
        ))
        .unwrap();
        // 1: along the wall, 150 units on the valley's side, west to the stretch at 79546;
        // 2: a point 500 units north of that stretch, for the run at the wall;
        // 3: the wall's line there (the skill 60 units before its face), and 400 units on;
        // 4: the road 370 units beyond the Narrows' gate.
        let mut way: Vec<(Vec2, &str)> = boxes
            .lines()
            .map(|l| l.split(',').collect::<Vec<_>>())
            .filter(|f| f[0] == "Narrows watch post" && f[1] == "wall stretch")
            .map(|f| Vec2::new(f[3].parse().unwrap(), f[4].parse().unwrap()))
            .filter(|c| c.x < 83200.0 && c.x > 79500.0)
            .map(|c| (c + Vec2::Y * 150.0, "along the wall"))
            .collect();
        way.sort_by(|a, b| b.0.x.total_cmp(&a.0.x));
        let wall = Vec2::new(79546.0, 49102.0);
        way.push((wall + Vec2::new(18.0, 500.0), "the run's start"));
        way.push((wall - Vec2::new(14.0, 400.0), "over the wall"));
        way.push((Vec2::new(83473.0, 48500.0), "the road beyond the gate"));
        let start = Vec3::new(83185.0, 49058.0, 5773.0 + 30.0);
        let down = world.trace(Hull::Player, start, start - Vec3::Z * 400.0);
        let mut zone = Zone::new(rate, 7, Vec::new(), pack.clone());
        let body = std::env::var("RV13_BODY").ok();
        let build = match &body {
            Some(key) => {
                let i = pack.body(key).expect("RV13_BODY: a body's key");
                gm_core::build::Build::of_body(
                    pack,
                    i,
                    gm_core::vocab::Mode::Action,
                    pack.bodies[i as usize].floors,
                    Default::default(),
                    Vec::new(),
                )
                .unwrap()
            }
            None => pack.build("musketeer").unwrap().clone(),
        };
        let slot: u8 = std::env::var("RV13_SLOT")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(if body.is_some() { 1 } else { 2 });
        let id = zone.add_player_at(build, 1, down.end + Vec3::Z, 180.0);
        zone.set_gates(id, bars);
        {
            let p = zone.player(id).unwrap();
            let a = p.sheet.kit.actives[slot as usize - 1].expect("the kit has that active");
            println!(
                "the body: {}; the skill pressed: its active {slot}, {}; run speed {:.0} u/s",
                body.as_deref().map_or("the preset musketeer".to_string(), |b| format!("{b} at its floors")),
                p.sheet.kit.abilities[a as usize].name,
                p.sheet.derived.max_speed
            );
        }
        let (mut next, mut still, mut last, mut leapt) = (0usize, 0u32, down.end, false);
        let ticks = (180.0 / rate.dt()) as usize;
        for i in 0..ticks {
            let p = zone.player(id).unwrap();
            let at = p.mover.mv.origin;
            let near = |k: usize| at.truncate().distance(way[k].0) < 96.0;
            // (The point beyond the wall counts once the body is south of the wall's line.)
            while next < way.len()
                && (near(next) || (way[next].1 == "over the wall" && at.y < wall.y - 60.0))
            {
                println!(
                    "tick {i:5} ({:.1} s): {} reached at {:.0},{:.0},{:.0}",
                    i as f32 * rate.dt(),
                    way[next].1,
                    at.x,
                    at.y,
                    at.z
                );
                next += 1;
            }
            if next == way.len() {
                break;
            }
            let to = way[next].0 - at.truncate();
            let yaw = to.y.atan2(to.x).to_degrees();
            still = if at.distance(last) < 0.5 { still + 1 } else { 0 };
            last = at;
            let over = way[next].1 == "over the wall";
            let leap = over && !leapt && at.y - wall.y - 35.0 <= 60.0;
            leapt |= leap;
            let jump = !over && still > 16 && i % 32 < 2;
            let input = Input {
                buttons: if jump { buttons::JUMP } else { 0 },
                yaw,
                pitch: 0.0,
                forward: 1.0,
                side: 0.0,
                ability: if leap { slot } else { 0 },
                held: 0,
                target: 0,
                use_slot: 0,
            };
            if i % 128 == 0 || leap {
                println!(
                    "tick {i:5}: {:.0},{:.0},{:.0}, towards {} ({:.0},{:.0}), on the ground: {}{}",
                    at.x,
                    at.y,
                    at.z,
                    way[next].1,
                    way[next].0.x,
                    way[next].0.y,
                    p.mover.mv.on_ground,
                    if leap { " THE SKILL" } else { "" }
                );
            }
            let t = p.last_input_tick + p.queued_frames() as u32 + 1;
            zone.queue_input(id, t, input, 0);
            zone.step(world);
        }
        let p = zone.player(id).unwrap();
        let end = p.mover.mv.origin;
        println!(
            "ends at {:.0},{:.0},{:.0}, {} of {} points reached, health {} of {}",
            end.x,
            end.y,
            end.z,
            next,
            way.len(),
            p.health,
            p.max_health()
        );
    }
}

/// Review RV13 (not for the repository): which body's own skill carries it over the Narrows'
/// wall at its west end (the stretch at 79546,49102): each body of the pack at its floors
/// (a newcomer that has spent nothing), its body skill (the first active) pressed 60 units
/// before the wall's face after a run from 560 units off, with a jump the frame before and
/// without; and the `musketeer` preset's actives one by one. Prints; judges nothing.
#[cfg(test)]
mod rv13_gate_who {
    use super::*;
    use crate::{ZoneConfig, ZoneWorld};
    use gm_core::build::Build;
    use gm_core::sim::{Input, buttons};
    use gm_net::transport::{Identity, server_config};
    use std::path::Path;
    use std::sync::Arc;

    #[tokio::test]
    #[ignore = "review RV13: needs a built land in GM_TEST_LAND"]
    async fn whose_own_skill_carries_it_over_the_narrows_wall() {
        let dir = std::env::var("GM_TEST_LAND").expect("GM_TEST_LAND: the land's directory");
        let (world, _) = ZoneWorld::load_land(Path::new(&dir)).unwrap();
        let identity = Identity::generate(&["localhost"]).unwrap();
        let endpoint = quinn::Endpoint::server(
            server_config(&identity).unwrap(),
            "127.0.0.1:0".parse().unwrap(),
        )
        .unwrap();
        let cfg = ZoneConfig {
            wild: true,
            ..ZoneConfig::default()
        };
        let run = Run::start(cfg, Arc::new(world), endpoint, None);
        let world = run.world.collision();
        let (pack, rate) = (&run.zone.content, run.zone.rate);
        let mut builds: Vec<(String, Build)> = pack
            .bodies
            .iter()
            .enumerate()
            .map(|(i, b)| {
                let build = Build::of_body(
                    pack,
                    i as u16,
                    gm_core::vocab::Mode::Action,
                    b.floors,
                    Default::default(),
                    Vec::new(),
                )
                .unwrap();
                (format!("the body {}", b.key), build)
            })
            .collect();
        builds.push((
            "the preset musketeer".into(),
            pack.build("musketeer").unwrap().clone(),
        ));
        let centre = Vec2::new(79546.0, 49102.0);
        let n = Vec2::from_angle((-2.0f32).to_radians()).perp();
        let n = if n.y < 0.0 { -n } else { n };
        let from = centre + n * 560.0;
        let high = Vec3::new(from.x, from.y, 7699.0 + 900.0);
        let down = world.trace(Hull::Player, high, high - Vec3::Z * 4000.0);
        let yaw = (-n.y).atan2(-n.x).to_degrees();
        for (name, build) in builds {
            for slot in 1..=3u8 {
                for jump in [false, true] {
                    let mut zone = Zone::new(rate, 7, Vec::new(), pack.clone());
                    let id = zone.add_player_at(build.clone(), 1, down.end + Vec3::Z, yaw);
                    let p = zone.player(id).unwrap();
                    let kit = &p.sheet.kit;
                    let Some(Some(a)) = kit.actives.get(slot as usize - 1).copied() else {
                        continue;
                    };
                    let skill = kit.abilities[a as usize].name.clone();
                    let (mut jumped, mut pressed, mut top) = (None::<usize>, false, f32::MIN);
                    for i in 0..(4.0 / rate.dt()) as usize {
                        let p = zone.player(id).unwrap();
                        let at = p.mover.mv.origin;
                        top = top.max(at.z);
                        let gap = (at.truncate() - centre).dot(n) - 35.0;
                        let mut input = Input {
                            buttons: 0,
                            yaw,
                            pitch: 0.0,
                            forward: 1.0,
                            side: 0.0,
                            ability: 0,
                            held: 0,
                            target: 0,
                            use_slot: 0,
                        };
                        if jump && jumped.is_none() && gap <= 100.0 {
                            input.buttons = buttons::JUMP;
                            jumped = Some(i);
                        } else if !pressed
                            && match jump {
                                true => jumped.is_some_and(|j| i > j),
                                false => gap <= 60.0,
                            }
                        {
                            input.ability = slot;
                            pressed = true;
                        }
                        let t = p.last_input_tick + p.queued_frames() as u32 + 1;
                        zone.queue_input(id, t, input, 0);
                        zone.step(world);
                    }
                    let p = zone.player(id).unwrap();
                    let s = (p.mover.mv.origin.truncate() - centre).dot(n);
                    println!(
                        "{name}, active {slot} ({skill}){}: {}; ends {s:.0} u on the valley's side of the wall's line, rose to {:.0} u over the start's ground; run speed {:.0} u/s",
                        if jump { ", a jump the frame before" } else { "" },
                        if s < -40.0 { "BEYOND" } else { "held" },
                        top - 24.0 - down.end.z + 24.0,
                        p.sheet.derived.max_speed
                    );
                }
            }
        }
    }
}

/// Review RV13 (not for the repository): one body of the pack at its floors (a newcomer that
/// has spent nothing; `RV13_BODY`, its body skill the active 1), both bars set, from a rest
/// place inside the valley: on foot to 500 units before a stretch of a post's wall
/// (`RV13_AT`: "narrows,x,y" or "pass,x,y", the stretch's middle), a run at it with a jump 120
/// units before its face and the body skill in the next frame, and on foot from where it
/// comes down to the road beyond that post's gate. Prints; judges nothing.
#[cfg(test)]
mod rv13_gate_newcomer {
    use super::*;
    use crate::{ZoneConfig, ZoneWorld};
    use gm_core::sim::{Input, buttons};
    use gm_net::transport::{Identity, server_config};
    use std::path::Path;
    use std::sync::Arc;

    #[tokio::test]
    #[ignore = "review RV13: needs a built land in GM_TEST_LAND"]
    async fn a_newcomer_s_jump_and_body_skill_at_a_wall_beside_a_gate() {
        let dir = std::env::var("GM_TEST_LAND").expect("GM_TEST_LAND: the land's directory");
        let (world, _) = ZoneWorld::load_land(Path::new(&dir)).unwrap();
        let identity = Identity::generate(&["localhost"]).unwrap();
        let endpoint = quinn::Endpoint::server(
            server_config(&identity).unwrap(),
            "127.0.0.1:0".parse().unwrap(),
        )
        .unwrap();
        let cfg = ZoneConfig {
            wild: true,
            ..ZoneConfig::default()
        };
        let run = Run::start(cfg, Arc::new(world), endpoint, None);
        let world = run.world.collision();
        let (pack, rate) = (&run.zone.content, run.zone.rate);
        let bars = vec![
            Aabb::new(
                Vec3::new(83344.0, 48846.0, 5700.0),
                Vec3::new(83602.0, 48888.0, 6100.0),
            ),
            Aabb::new(
                Vec3::new(50448.0, 95873.0, 7600.0),
                Vec3::new(50480.0, 96133.0, 8000.0),
            ),
        ];
        let at = std::env::var("RV13_AT").expect("RV13_AT: narrows,x,y or pass,x,y");
        let f: Vec<&str> = at.split(',').collect();
        let wall = Vec2::new(f[1].parse().unwrap(), f[2].parse().unwrap());
        // (the valley's side of the wall, a rest place's spawn inside, the road beyond)
        let (n, rest, beyond) = match f[0] {
            "narrows" => (
                Vec2::Y,
                Vec3::new(83185.0, 49058.0, 5773.0),
                Vec2::new(83473.0, 48500.0),
            ),
            _ => (
                Vec2::X,
                Vec3::new(50860.0, 95725.0, 7718.0),
                Vec2::new(50000.0, 96003.0),
            ),
        };
        let key = std::env::var("RV13_BODY").expect("RV13_BODY: a body's key");
        let i = pack.body(&key).expect("a body's key");
        let build = gm_core::build::Build::of_body(
            pack,
            i,
            gm_core::vocab::Mode::Action,
            pack.bodies[i as usize].floors,
            Default::default(),
            Vec::new(),
        )
        .unwrap();
        let way = [
            (wall + n * 500.0, "the run's start"),
            (wall - n * 400.0, "over the wall"),
            (beyond, "the road beyond the gate"),
        ];
        let start = rest + Vec3::Z * 60.0;
        let down = world.trace(Hull::Player, start, start - Vec3::Z * 600.0);
        let mut zone = Zone::new(rate, 7, Vec::new(), pack.clone());
        let id = zone.add_player_at(build, 1, down.end + Vec3::Z, 0.0);
        zone.set_gates(id, bars);
        {
            let p = zone.player(id).unwrap();
            let a = p.sheet.kit.actives[0].expect("a body skill");
            println!(
                "the body {key} at its floors, its skill {}, run speed {:.0} u/s; from {:.0},{:.0},{:.0} at the wall at {:.0},{:.0}",
                p.sheet.kit.abilities[a as usize].name,
                p.sheet.derived.max_speed,
                down.end.x,
                down.end.y,
                down.end.z,
                wall.x,
                wall.y
            );
        }
        let (mut next, mut still, mut last) = (0usize, 0u32, down.end);
        let (mut jumped, mut pressed) = (None::<usize>, false);
        for i in 0..(120.0 / rate.dt()) as usize {
            let p = zone.player(id).unwrap();
            let at = p.mover.mv.origin;
            let s = (at.truncate() - wall).dot(n);
            while next < way.len()
                && (at.truncate().distance(way[next].0) < 96.0
                    || (way[next].1 == "over the wall" && s < -60.0))
            {
                println!(
                    "tick {i:5} ({:.1} s): {} reached at {:.0},{:.0},{:.0}",
                    i as f32 * rate.dt(),
                    way[next].1,
                    at.x,
                    at.y,
                    at.z
                );
                next += 1;
            }
            if next == way.len() {
                break;
            }
            let to = way[next].0 - at.truncate();
            let yaw = to.y.atan2(to.x).to_degrees();
            still = if at.distance(last) < 0.5 { still + 1 } else { 0 };
            last = at;
            let over = way[next].1 == "over the wall";
            let gap = s - 35.0;
            let mut input = Input {
                buttons: 0,
                yaw,
                pitch: 0.0,
                forward: 1.0,
                side: 0.0,
                ability: 0,
                held: 0,
                target: 0,
                use_slot: 0,
            };
            if over && jumped.is_none() && gap <= 120.0 {
                input.buttons = buttons::JUMP;
                jumped = Some(i);
            } else if over && !pressed && jumped.is_some_and(|j| i > j) {
                input.ability = 1;
                pressed = true;
            } else if !over && still > 16 && i % 32 < 2 {
                input.buttons = buttons::JUMP;
            }
            if input.buttons != 0 || input.ability != 0 || (over && i % 8 == 0) {
                println!(
                    "tick {i:5}: {:.0},{:.0},{:.0}, {s:.0} u before the wall's line, on the ground: {}{}{}",
                    at.x,
                    at.y,
                    at.z,
                    p.mover.mv.on_ground,
                    if input.buttons != 0 { " JUMP" } else { "" },
                    if input.ability != 0 { " THE BODY SKILL" } else { "" }
                );
            }
            let t = p.last_input_tick + p.queued_frames() as u32 + 1;
            zone.queue_input(id, t, input, 0);
            zone.step(world);
        }
        let p = zone.player(id).unwrap();
        let end = p.mover.mv.origin;
        println!(
            "ends at {:.0},{:.0},{:.0}, {next} of {} points reached",
            end.x,
            end.y,
            end.z,
            way.len()
        );
    }
}
