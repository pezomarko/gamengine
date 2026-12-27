//! The ways out of Monastery Valley and the country (docs/SKILLS.md 3.1, package K18), tried
//! on a built land (`GM_TEST_LAND`: the directory `gm-tools land build country --out DIR`
//! wrote) by the zone's own mover (`gm_core::sim::Zone`, both gates' bars set as for a
//! character that has not performed the Rite). Each body is a newcomer at its floors with
//! its body skill (the Whelp's Dash, the Brute's Charge, the Huntress's Leap), and the test
//! pack's skills have the content's numbers. They print a table and judge nothing: what still
//! gets out is a land's matter. Ignored: they need the built land and take a minute.

use std::path::Path;

use glam::{Vec2, Vec3};
use gm_core::build::{Build, ContentPack};
use gm_core::collide::Aabb;
use gm_core::matrix::Attributes;
use gm_core::sim::test_content::{pack, phase2_build};
use gm_core::sim::{Input, Zone, buttons};
use gm_core::tick::TickRate;
use gm_core::trace::{CollisionWorld, Hull};
use gm_core::vocab::ArchetypeFrame;
use gm_land::{LandDir, LandWorld};

const RATE: TickRate = TickRate::COMBAT;
const VALLEY: &str = "monastery_valley";
/// How far past a zone's line a body must be to be out of it (the land check's 2 m).
const OUT_U: f64 = 64.0;

fn country() -> LandWorld {
    let dir = std::env::var("GM_TEST_LAND").expect("GM_TEST_LAND: a built country");
    LandDir::open(Path::new(&dir)).unwrap().world().unwrap()
}

/// Both gates shut, as to a character that has not performed the Rite; on a land without
/// the gates' rows, the two bars the review set (RV13).
fn bars(land: &LandWorld) -> Vec<Aabb> {
    if land.gates().is_empty() {
        return vec![
            Aabb::new(
                Vec3::new(83344.0, 48846.0, 5700.0),
                Vec3::new(83602.0, 48888.0, 6100.0),
            ),
            Aabb::new(
                Vec3::new(50448.0, 95873.0, 7600.0),
                Vec3::new(50480.0, 96133.0, 8000.0),
            ),
        ];
    }
    gm_land::gate::shut_bars(land.gates(), &[], false)
}

/// The bodies that have a skill that moves them, at their floors (assets/content/bodies.toml),
/// and a Whelp with nothing pressed.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Body {
    Walker,
    Whelp,
    Brute,
    Huntress,
}

impl Body {
    const ALL: [Body; 4] = [Body::Walker, Body::Whelp, Body::Brute, Body::Huntress];

    fn skill(self) -> &'static str {
        match self {
            Body::Walker => "a run and a jump",
            Body::Whelp => "Dash",
            Body::Brute => "Charge",
            Body::Huntress => "Leap",
        }
    }

    fn build(self, content: &ContentPack) -> Build {
        let at = |str_, agi, con, int, spr| Attributes {
            str_,
            agi,
            con,
            int,
            spr,
        };
        let (frame, attributes, skill) = match self {
            Body::Walker | Body::Whelp => (ArchetypeFrame::Infiltrator, at(3, 9, 5, 4, 4), "dash"),
            Body::Brute => (ArchetypeFrame::Colossus, at(7, 3, 9, 3, 3), "charge"),
            Body::Huntress => (ArchetypeFrame::Striker, at(5, 8, 5, 3, 4), "leap"),
        };
        Build {
            frame,
            attributes,
            actives: vec![content.find(skill).unwrap()],
            ..phase2_build(content)
        }
    }
}

fn input(yaw: f32, forward: f32, jump: bool, skill: bool) -> Input {
    Input {
        buttons: if jump { buttons::JUMP } else { 0 },
        yaw,
        pitch: 0.0,
        forward,
        side: 0.0,
        ability: u8::from(skill),
        held: 0,
        target: 0,
        use_slot: 0,
    }
}

struct Body1<'a> {
    zone: Zone,
    id: u32,
    world: &'a dyn CollisionWorld,
}

impl<'a> Body1<'a> {
    fn new(world: &'a dyn CollisionWorld, body: Body, at: Vec3, yaw: f32, bars: &[Aabb]) -> Self {
        let content = pack(RATE);
        let build = body.build(&content);
        let mut zone = Zone::new(RATE, 7, Vec::new(), content);
        let id = zone.add_player_at(build, 1, at, yaw);
        zone.set_gates(id, bars.to_vec());
        Body1 { zone, id, world }
    }

    fn at(&self) -> Vec3 {
        self.zone.player(self.id).unwrap().mover.mv.origin
    }

    fn step(&mut self, f: Input) {
        let p = self.zone.player(self.id).unwrap();
        let t = p.last_input_tick + p.queued_frames() as u32 + 1;
        self.zone.queue_input(self.id, t, f, 0);
        self.zone.step(self.world);
    }
}

fn ground_under(world: &dyn CollisionWorld, p: Vec2, top: f32) -> Option<Vec3> {
    let high = Vec3::new(p.x, p.y, top);
    let down = world.trace(Hull::Player, high, high - Vec3::Z * 8000.0);
    (!down.start_solid && down.fraction < 1.0).then_some(down.end + Vec3::Z * 0.03125)
}

/// The review's ways (RV13) at the Narrows' wall's two ends: from 560 units off on the
/// valley's side, walking at the wall's line, a jump, the skill 60 or 150 units before it,
/// a jump and the skill in the next frame. A way is out when it ends 40 units beyond the line.
#[test]
#[ignore = "K18: needs a built country in GM_TEST_LAND"]
fn the_narrows_walls_ends_hold_a_dash() {
    let land = country();
    let bars = bars(&land);
    println!("{} gates, {} bars shut", land.gates().len(), bars.len());
    let boxes = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/land/valley/boxes.csv"
    ))
    .unwrap();
    #[derive(Clone, Copy, Debug)]
    enum Way {
        Walk,
        Jump(f32),
        Skill(f32),
        JumpSkill(f32),
        /// The same, crouched from the jump on (the tuck).
        TuckSkill(f32),
    }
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
        Way::TuckSkill(120.0),
        Way::TuckSkill(220.0),
    ];
    let (mut tried, mut out) = (0, 0);
    // The most a body rose over the floor it last left, a dash and a run alike.
    let (mut most_dash, mut most_run) = (0.0f32, 0.0f32);
    for line in boxes.lines() {
        let f: Vec<&str> = line.split(',').collect();
        if f[0] != "Narrows watch post" || f[1] != "wall stretch" {
            continue;
        }
        let num = |i: usize| f[i].parse::<f32>().unwrap();
        let (c, yaw, z1) = (Vec2::new(num(3), num(4)), num(7), num(9));
        // The two ends the review found (x 78,820 to 79,546 and 88,776 to 88,902).
        if !((78_700.0..79_600.0).contains(&c.x) || (88_700.0..89_000.0).contains(&c.x)) {
            continue;
        }
        let mut n = Vec2::from_angle(yaw.to_radians()).perp();
        if n.y < 0.0 {
            n = -n;
        }
        for body in [Body::Whelp, Body::Walker] {
            for way in ways {
                let Some(start) = ground_under(&land, c + n * 560.0, z1 + 900.0) else {
                    continue;
                };
                let look = (-n.y).atan2(-n.x).to_degrees();
                let mut b = Body1::new(&land, body, start, look, &bars);
                let (mut jumped, mut pressed, mut top) = (None::<usize>, false, f32::MIN);
                let (mut left, mut over) = (start.z, 0.0f32);
                for i in 0..(4.0 / RATE.dt()) as usize {
                    let at = b.at();
                    top = top.max(at.z - start.z);
                    if b.zone.player(b.id).unwrap().mover.mv.on_ground {
                        left = at.z;
                    }
                    over = over.max(at.z - left);
                    let gap = (at.truncate() - c).dot(n) - 19.0 - 16.0;
                    let mut fr = input(look, 1.0, false, false);
                    if matches!(way, Way::TuckSkill(_)) && jumped.is_some() {
                        fr.buttons |= buttons::CROUCH;
                    }
                    match way {
                        Way::Walk => {}
                        Way::Jump(d) | Way::JumpSkill(d) | Way::TuckSkill(d)
                            if jumped.is_none() && gap <= d =>
                        {
                            fr.buttons |= buttons::JUMP;
                            jumped = Some(i);
                        }
                        Way::JumpSkill(_) | Way::TuckSkill(_)
                            if !pressed && jumped.is_some_and(|j| i > j) =>
                        {
                            fr.ability = 1;
                            pressed = true;
                        }
                        Way::Skill(d) if !pressed && gap <= d => {
                            fr.ability = 1;
                            pressed = true;
                        }
                        _ => {}
                    }
                    if body == Body::Walker {
                        fr.ability = 0;
                    }
                    b.step(fr);
                }
                let s = (b.at().truncate() - c).dot(n);
                tried += 1;
                if s < -40.0 {
                    out += 1;
                }
                if body == Body::Whelp && !matches!(way, Way::Walk | Way::Jump(_)) {
                    most_dash = most_dash.max(over);
                } else {
                    most_run = most_run.max(over);
                }
                println!(
                    "the wall at {:.0},{:.0}, {}, {way:?}: {}; ends {s:.0} u from its line, rose {top:.0} over the start, {over:.1} over the floor it left",
                    c.x,
                    c.y,
                    body.skill(),
                    if s < -40.0 { "OUT" } else { "held" }
                );
            }
        }
    }
    println!(
        "{tried} ways tried at the two ends, {out} out; the most over the floor left: with the Dash pressed {most_dash:.1}, without {most_run:.1}"
    );
}

/// A place to run at a face from: where the walked ground ends below it, and which way the
/// face is.
#[derive(Clone, Copy, Debug)]
struct Approach {
    zone: usize,
    at: Vec2,
    /// Outward, toward the face and the zone's line.
    out: Vec2,
    /// The mean slope of the last 256 units walked up to it.
    steep: f32,
    /// How high the ground rises between it and the zone's line.
    face: f32,
}

/// The approaches along a zone's line: at every 64 units of the line, marching inward from
/// it, the first point from which 1,024 units of ground lead inward that a body walks (no 32
/// units of it steeper than a floor, 45 degrees), out of the water.
fn approaches(land: &LandWorld, zone: usize, only_edge: bool) -> Vec<Approach> {
    let outline = &land.zones()[zone].outline;
    let h = |p: Vec2| land.ground().height_at(p.x, p.y);
    let mut found = Vec::new();
    for k in 0..outline.len() {
        let a = Vec2::new(outline[k][0] as f32, outline[k][1] as f32);
        let b = outline[(k + 1) % outline.len()];
        let b = Vec2::new(b[0] as f32, b[1] as f32);
        let len = a.distance(b);
        if len < 1.0 {
            continue;
        }
        let along = (b - a) / len;
        for s in 0..(len / 64.0) as usize {
            let o = a + along * (s as f32 * 64.0 + 32.0);
            let mut inward = along.perp();
            if !land.zones()[zone].holds(o.x + inward.x * 64.0, o.y + inward.y * 64.0) {
                inward = -inward;
            }
            // The world's edge: no zone just outside.
            let outside = o - inward * 64.0;
            if only_edge && land.zone_at(outside.x, outside.y).is_some() {
                continue;
            }
            let heights: Vec<Option<f32>> = (0..=120)
                .map(|d| h(o + inward * (d as f32 * 32.0)))
                .collect();
            let walkable = |d: usize| match (heights.get(d), heights.get(d + 1)) {
                (Some(Some(p)), Some(Some(q))) => (p - q).abs() <= 32.0,
                _ => false,
            };
            let Some(d0) = (1..88).find(|&d| (d..d + 32).all(walkable)) else {
                continue;
            };
            let p = o + inward * (d0 as f32 * 32.0);
            if land
                .water_at(p.x, p.y)
                .is_some_and(|w| w.level > h(p).unwrap_or(f32::MAX))
            {
                continue;
            }
            let (Some(Some(top)), Some(Some(z))) = (heights.get(d0), heights.get(d0 + 8)) else {
                continue;
            };
            let face = (0..d0).filter_map(|d| heights[d]).fold(f32::MIN, f32::max) - top;
            found.push(Approach {
                zone,
                at: p,
                out: -inward,
                steep: (top - z) / 256.0,
                face,
            });
        }
    }
    found
}

/// The steepest approach of each of `n` equal stretches of a list along a line, under a
/// face of more than 64 units, where a body stands (`stands`).
fn spread(
    list: &[Approach],
    n: usize,
    stands: impl Fn(&Approach) -> Option<Vec3>,
) -> Vec<(Approach, Vec3)> {
    (0..n)
        .filter_map(|i| {
            let (a, b) = (list.len() * i / n, list.len() * (i + 1) / n);
            let mut part: Vec<&Approach> = list[a..b].iter().filter(|p| p.face > 64.0).collect();
            part.sort_by(|p, q| q.steep.total_cmp(&p.steep));
            part.into_iter().find_map(|p| stands(p).map(|at| (*p, at)))
        })
        .collect()
}

/// Where a body set on the ground at `p` stands after half a second with nothing pressed:
/// on the ground and within 8 units of where it was set (not sliding down a face).
fn stands(land: &LandWorld, bars: &[Aabb], p: &Approach) -> Option<Vec3> {
    let h = land.ground().height_at(p.at.x, p.at.y)?;
    let start = ground_under(land, p.at, h + 200.0)?;
    let mut b = Body1::new(land, Body::Walker, start, 0.0, bars);
    for _ in 0..32 {
        b.step(input(0.0, 0.0, false, false));
    }
    let m = b.zone.player(b.id).unwrap().mover.mv;
    (m.on_ground && m.origin.distance(start) < 8.0 && land.zones()[p.zone].holds(start.x, start.y))
        .then_some(m.origin)
}

/// The ring: twelve places round Monastery Valley's mountains and two along the world's edge
/// in each other zone that has one, the steepest walked approaches. From each, every body
/// runs at the face again and again for 60 s: back 1 s, then at it, a jump and its skill
/// (in turn: the skill alone, a jump and the skill the next frame, the skill and a jump at
/// its end), and a jump whenever it stands still. The table: the place, the skill, the
/// highest point over the start, the face's height, whether it left its zone, every zone.
#[test]
#[ignore = "K18: needs a built country in GM_TEST_LAND"]
fn the_ring_round_the_valley_and_the_worlds_edge() {
    let land = country();
    let bars = bars(&land);
    let valley = land
        .zones()
        .iter()
        .position(|z| z.key == VALLEY)
        .expect("the country has Monastery Valley");
    let ok = |p: &Approach| stands(&land, &bars, p);
    let mut places = spread(&approaches(&land, valley, false), 12, ok);
    for (k, z) in land.zones().iter().enumerate() {
        if k == valley {
            continue;
        }
        let edge = approaches(&land, k, true);
        let found = spread(&edge, 2, ok);
        if found.is_empty() {
            println!("{}: no approach at the world's edge", z.key);
        }
        places.extend(found);
    }
    // And the places an earlier choice of this test found a way out at (a walked run of 512
    // units instead of 1,024, no check that a body stands): High Moor's edge.
    for (x, y) in [(-135_913.0f32, 46_992.0f32)] {
        let Some(z) = land.zone_at(x, y) else {
            continue;
        };
        let near = approaches(&land, z.zone, true)
            .into_iter()
            .filter(|p| p.at.distance(Vec2::new(x, y)) < 256.0)
            .find_map(|p| ok(&p).map(|at| (p, at)));
        match near {
            Some(p) => places.push(p),
            None => println!("{x},{y}: no approach where a body stands within 256 units"),
        }
    }
    println!(
        "| place | zone | approach (slope) | face (u) | skill | highest over the start (u) | left its zone | left every zone |"
    );
    println!("|---|---|---|---|---|---|---|---|");
    for (p, start) in &places {
        let start = *start;
        let face_yaw = p.out.y.atan2(p.out.x).to_degrees();
        let back_yaw = face_yaw + 180.0;
        for body in Body::ALL {
            let mut b = Body1::new(&land, body, start, face_yaw, &bars);
            let (mut top, mut left_zone, mut left_all) = (f32::MIN, false, false);
            let mut first_out: Option<Vec3> = None;
            let (mut last, mut still) = (start, 0u32);
            let cycle = (4.0 / RATE.dt()) as usize;
            for i in 0..(60.0 / RATE.dt()) as usize {
                let (k, c) = (i % cycle, i / cycle);
                let at = b.at();
                top = top.max(at.z - start.z);
                // Out: more than `OUT_U` past its zone's line (a body pressed at a barrier on
                // the line stands half its width past it), and out of the world when that
                // far from every zone too.
                let zones = land.zones();
                if !zones[p.zone].holds(at.x, at.y) && zones[p.zone].distance(at.x, at.y) > OUT_U {
                    left_zone = true;
                    first_out.get_or_insert(at);
                    if zones
                        .iter()
                        .all(|z| !z.holds(at.x, at.y) && z.distance(at.x, at.y) > OUT_U)
                    {
                        left_all = true;
                    }
                }
                still = if at.distance(last) < 0.5 {
                    still + 1
                } else {
                    0
                };
                last = at;
                let run_at = 64 + 6 * (c % 6);
                let fr = if k < 64 {
                    input(back_yaw, 1.0, false, false)
                } else {
                    let skill = body != Body::Walker;
                    let (jump, press) = match c % 3 {
                        0 => (false, skill && k == run_at),
                        1 => (k == run_at, skill && k == run_at + 1),
                        _ => (k == run_at + 12, skill && k == run_at),
                    };
                    input(face_yaw, 1.0, jump || (still > 16 && k % 32 == 0), press)
                };
                b.step(fr);
            }
            let out = first_out.map_or(String::new(), |o| {
                format!(" (first at {:.0},{:.0},{:.0})", o.x, o.y, o.z - start.z)
            });
            println!(
                "| {:.0},{:.0} | {} | {:.2} | {:.0} | {} | {:.0} | {}{out} | {} |",
                p.at.x,
                p.at.y,
                land.zones()[p.zone].key,
                p.steep,
                p.face,
                body.skill(),
                top,
                if left_zone { "LEFT" } else { "no" },
                if left_all { "OUT OF THE WORLD" } else { "no" }
            );
        }
    }
}
