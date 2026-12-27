//! `gm-tools land nav DIR`: the land's navigation grid in tiles (docs/WORLD.md 7), shown on a
//! land's directory: what a tile costs, the long way and a mind walking it.

use std::path::Path;
use std::time::Instant;

use anyhow::{Context, Result, anyhow};
use glam::{Vec2, Vec3};
use gm_core::movement::{MoveInput, MoveVars, PlayerState};
use gm_core::rng::Rng;
use gm_core::sim::keys_move;
use gm_core::trace::{CollisionWorld, Contents, Hull};
use gm_land::LandWorld;
use gm_nav::coarse::{Coarse, LongWay};
use gm_nav::tiles::{EDGE_COST, Land, NavTile, ROAD_COST, ROAD_KINDS, TiledNav, Tiles};
use gm_nav::{Nav, Navigator};

use super::check;
use super::geom::{self, P};
use super::inputs::Inputs;

/// The coarse graph's blocks: 32 cells, 1,024 units, eight by eight a tile of 8,192.
pub const BLOCK: u32 = 32;

/// A land as the grid reads it: its world, and the places that seed its tiles.
pub struct Read {
    pub world: LandWorld,
    pub places: Vec<Vec3>,
    pub side: u32,
}

/// Which of a land's palette's kinds are a road's ([`ROAD_KINDS`]), and whether its ways pay
/// less on them (the part `noroads` says no: a measure of the grid without).
pub struct Roads {
    pub kinds: Vec<bool>,
    pub on: bool,
}

impl Roads {
    /// Whether the ground at a point is of a road's kind.
    pub fn at(&self, world: &LandWorld, x: f32, y: f32) -> bool {
        world
            .ground_at(x, y)
            .and_then(|g| g.kind)
            .is_some_and(|k| self.kinds.get(usize::from(k)).copied().unwrap_or(false))
    }
}

impl Read {
    /// The land in `dir`, and its roads.
    pub fn open(dir: &Path) -> Result<(Read, Roads)> {
        let t0 = Instant::now();
        let land = gm_land::LandDir::open(dir)
            .with_context(|| format!("reading the land in {}", dir.display()))?;
        let world = land.world()?;
        let side = land.manifest.side;
        let roads = Roads {
            kinds: land
                .manifest
                .palette
                .iter()
                .map(|p| ROAD_KINDS.contains(&p.key.as_str()))
                .collect(),
            on: true,
        };
        // Where bodies are put: spawns, the start, creatures' posts (the director's seeds).
        let mut places = gm_bsp::points_in(world.places(), "gm_spawn");
        places.extend(gm_bsp::points_in(world.places(), "info_player_start"));
        places.extend(
            gm_bsp::creature_posts_in(world.places())
                .iter()
                .map(|p| p.origin),
        );
        println!(
            "land nav: the land read in {:.2} s: {} tiles of {side} units, {} solids, {} pieces, {} places to seed",
            t0.elapsed().as_secs_f64(),
            world.ground().tiles().len(),
            world.solids().len(),
            world.pieces().len(),
            places.len()
        );
        Ok((
            Read {
                world,
                places,
                side,
            },
            roads,
        ))
    }

    pub fn ground(&self) -> impl Fn(f32, f32) -> Option<f32> + '_ {
        |x, y| self.world.ground_at(x, y).map(|g| g.height)
    }

    /// The grid's land: the world, the ground, the places, and the roads where they are on.
    pub fn land<'a>(
        &'a self,
        ground: &'a dyn Fn(f32, f32) -> Option<f32>,
        roads: Option<&'a dyn Fn(f32, f32) -> bool>,
    ) -> Land<'a> {
        Land {
            world: &self.world,
            ground,
            places: &self.places,
            roads,
        }
    }
}

/// The tiles of the land that hold the most solids of a kind, by their footprint: a trunk's is
/// under 40 units across, a house's more.
fn pick_tiles(read: &Read) -> Vec<(&'static str, [i32; 2])> {
    use std::collections::BTreeMap;
    let side = i64::from(read.side) * 4;
    let mut trunks: BTreeMap<[i32; 2], usize> = BTreeMap::new();
    let mut built: BTreeMap<[i32; 2], usize> = BTreeMap::new();
    for s in read.world.solids() {
        let (lo, hi) = s.bounds_quarters();
        let mid = [(lo[0] + hi[0]) / 2, (lo[1] + hi[1]) / 2];
        let at = [
            mid[0].div_euclid(side) as i32,
            mid[1].div_euclid(side) as i32,
        ];
        let wide = (hi[0] - lo[0]).max(hi[1] - lo[1]) / 4;
        *(if wide < 40 { &mut trunks } else { &mut built })
            .entry(at)
            .or_default() += 1;
    }
    let most = |m: &BTreeMap<[i32; 2], usize>| {
        m.iter()
            .max_by_key(|(at, n)| (**n, std::cmp::Reverse(**at)))
            .map(|(at, _)| *at)
    };
    let mut out = Vec::new();
    if let Some(at) = most(&built) {
        out.push(("the City's densest street", at));
    }
    if let Some(at) = most(&trunks) {
        out.push(("the densest wood", at));
    }
    // Open ground: a tile of a zone with nothing standing on it, nearest the zones' middle.
    let s = read.side as f32;
    let open = read
        .world
        .ground()
        .tiles()
        .iter()
        .map(|t| t.at())
        .filter(|at| !trunks.contains_key(at) && !built.contains_key(at))
        .filter(|at| {
            let (x, y) = ((at[0] as f32 + 0.5) * s, (at[1] as f32 + 0.5) * s);
            read.world
                .zone_at(x, y)
                .is_some_and(|z| z.distance > f64::from(s))
        })
        .min_by_key(|at| (at[0].abs() + (at[1] - 6).abs(), *at));
    if let Some(at) = open {
        out.push(("open ground", at));
    }
    for p in read.world.pieces() {
        let (lo, hi) = p.bounds();
        let mid = Vec3::new((lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0, lo[2]);
        let at = [(mid.x / s).floor() as i32, (mid.y / s).floor() as i32];
        out.push(("the gate's piece", at));
    }
    out
}

/// What one tile costs: its nodes, its bytes, the milliseconds of its flood (built alone).
pub fn tile_numbers(read: &Read, roads: &Roads, which: &[(String, [i32; 2])]) -> Result<()> {
    let ground = read.ground();
    let road_at = |x: f32, y: f32| roads.at(&read.world, x, y);
    let road_at = roads.on.then_some(&road_at as &dyn Fn(f32, f32) -> bool);
    let land = read.land(&ground, road_at);
    let mut chosen: Vec<(String, [i32; 2])> = which.to_vec();
    if chosen.is_empty() {
        chosen = pick_tiles(read)
            .into_iter()
            .map(|(w, at)| (w.to_string(), at))
            .collect();
    }
    println!("land nav: a tile, built alone (nodes, bytes, milliseconds to flood):");
    for (what, at) in chosen {
        // The best of three builds, each from nothing.
        let mut best = f64::MAX;
        let mut tile: Option<NavTile> = None;
        for _ in 0..3 {
            let t0 = Instant::now();
            let t = NavTile::build(&land, at, read.side / 32, &[]);
            best = best.min(t0.elapsed().as_secs_f64() * 1e3);
            tile = Some(t);
        }
        let t = tile.expect("built");
        let solids = read
            .world
            .solids()
            .iter()
            .filter(|s| {
                let (lo, hi) = s.bounds_quarters();
                let side = i64::from(read.side) * 4;
                let (x0, y0) = (i64::from(at[0]) * side, i64::from(at[1]) * side);
                hi[0] > x0 && lo[0] < x0 + side && hi[1] > y0 && lo[1] < y0 + side
            })
            .count();
        let (given, made) = t.seeds();
        println!(
            "land nav:   {what} (tile {}, {}): {} nodes, {} bytes ({:.1} a node), {best:.1} ms \
             ({:.2} µs a node); {solids} solids touch it; {} exits; seeds {given} given, {made} \
             made a node{}",
            at[0],
            at[1],
            t.len(),
            t.bytes(),
            t.bytes() as f64 / t.len().max(1) as f64,
            best * 1e3 / t.len().max(1) as f64,
            t.exits().len(),
            if t.cut() { "; CUT at its cap" } else { "" }
        );
    }
    let _ = Tiles::new(read.side)?;
    Ok(())
}

/// The tiles the land's zones touch: those a point of every 16 m of which lies in a zone, as
/// the land's check finds the pair's.
pub fn zone_tiles(read: &Read) -> Vec<[i32; 2]> {
    let step = 512usize;
    read.world
        .ground()
        .tiles()
        .iter()
        .filter(|t| {
            let [cx, cy] = t.corner();
            (0..=t.side() as i64).step_by(step).any(|b| {
                (0..=t.side() as i64).step_by(step).any(|a| {
                    read.world
                        .zone_at((cx + a) as f32, (cy + b) as f32)
                        .is_some()
                })
            })
        })
        .map(|t| t.at())
        .collect()
}

/// The designer's walk (W5 9.1), in metres: the road to the West Pass from 13 m inside its gate
/// (1,700 m from the fork) down to the fork, the North Road down to the gate, North Street
/// through the gate to the square, the square to the Bell Tower's north face (7 m from its
/// middle, a body's half width and a little off it).
pub fn walk_route(inputs: &Inputs) -> Result<Vec<P>> {
    let along = |id: &str, from: f64, to: f64| -> Result<Vec<P>> {
        let pts = inputs.pts(id)?;
        let s = geom::arcs(&pts);
        let n = ((from - to).abs() / 2.0).ceil() as usize;
        Ok((0..=n)
            .map(|k| geom::point_at(&pts, &s, from + (to - from) * k as f64 / n as f64))
            .collect())
    };
    let north = inputs.pts("road.north")?;
    let ns = geom::arcs(&north);
    let fork = [-75.0, 2550.0];
    let at_fork = north
        .iter()
        .zip(&ns)
        .min_by(|a, b| geom::dist(*a.0, fork).total_cmp(&geom::dist(*b.0, fork)))
        .map(|p| *p.1)
        .ok_or_else(|| anyhow!("the North Road has no points"))?;
    let street = inputs.pts("street.north")?;
    let street_len = *geom::arcs(&street)
        .last()
        .ok_or_else(|| anyhow!("North Street has no points"))?;
    let mut route = along("road.qhE", 1700.0, 0.0)?;
    route.extend(along("road.north", at_fork, 0.0)?);
    route.extend(along("street.north", 0.0, street_len)?);
    route.push([0.0, 7.0 + 0.5 + 0.25]);
    route.dedup();
    Ok(route)
}

/// The coarse graph of the zones' tiles, made from nothing, and what it cost.
pub fn make_coarse(read: &Read, roads: &Roads, tiles: &Tiles) -> Coarse {
    let ground = read.ground();
    let road_at = |x: f32, y: f32| roads.at(&read.world, x, y);
    let road_at = roads.on.then_some(&road_at as &dyn Fn(f32, f32) -> bool);
    let nav = TiledNav {
        tiles,
        land: read.land(&ground, road_at),
        edges: EDGE_COST,
    };
    let walked = zone_tiles(read);
    let t0 = Instant::now();
    let (coarse, made) = Coarse::build(&nav, &walked, BLOCK);
    let secs = t0.elapsed().as_secs_f64();
    println!(
        "land nav: the coarse graph of the {} tiles the zones touch, blocks of {BLOCK} cells: \
         {:.1} s in {} sweeps ({:.0} ms a tile a sweep), {} areas, {} edges, {} bytes; {} tiles \
         ({} bytes) held at most while it was made; tiles whose entries came after their areas \
         were taken in the first sweep {:?}, left so after the last {:?}",
        made.tiles,
        secs,
        made.passes,
        secs * 1e3 / (made.tiles.max(1) as f64 * f64::from(made.passes.max(1))),
        made.areas,
        made.edges,
        coarse.bytes(),
        made.most_held,
        made.most_bytes,
        made.late,
        made.stale
    );
    coarse
}

/// What a mind's walk of a long way came to.
pub struct Walked {
    pub arrived: bool,
    pub secs: f32,
    /// The body's own path, in units.
    pub length: f32,
    /// Its slowest second, in units, and the seconds in which it came on less than 32 units.
    pub slowest: f32,
    pub stops: usize,
    /// Ticks the body ended in something (none, if the world and the movement hold).
    pub inside: usize,
    /// Milliseconds of the mind's steering, the tiles it built and the most bytes held.
    pub steer_ms: f64,
    pub built: usize,
    pub peak_bytes: usize,
    /// Every tick's place, when asked for.
    pub trail: Vec<Vec3>,
}

/// A mind walks a long way: gm-nav's navigator steering at the way's leg on the tile the
/// body is in, gm-core's movement at `hz` ticks a second, stepping aside when the navigator
/// says it is stuck. When `holding` says so the walker holds what it uses (the tiles within
/// 256 units of it and the tile its leg ends in), renewed every second, and the store drops
/// every other tile then.
#[allow(clippy::too_many_arguments)]
pub fn walk(
    nav: &TiledNav,
    world: &LandWorld,
    way: &mut LongWay,
    from: Vec3,
    to: Vec3,
    hz: u32,
    limit: f32,
    keep_trail: bool,
    holding: bool,
    trace: bool,
) -> Walked {
    let before = nav.tiles.stats().built;
    let dt = 1.0 / hz as f32;
    let start = nav.floor_near(from).unwrap_or(from) + Vec3::Z;
    let mut st = PlayerState::new(start);
    let mut navigator = Navigator::default();
    let (mut steer_ms, mut inside, mut length) = (0.0f64, 0usize, 0.0f32);
    let mut trail = Vec::new();
    let mut seconds: Vec<Vec3> = vec![st.origin];
    let mut arrived = false;
    let mut tick = 0u32;
    let mut hold = None;
    while (tick as f32) * dt < limit {
        tick += 1;
        let goal = way.leg(nav.tiles.tile_of(st.origin));
        let t0 = Instant::now();
        let s = navigator.steer(nav, world, st.origin, goal, 24.0, tick, hz);
        steer_ms += t0.elapsed().as_secs_f64() * 1e3;
        if s.arrived && way.on_last_leg() && (st.origin - to).truncate().length() < 64.0 {
            arrived = true;
            break;
        }
        let aim = s.toward - st.origin;
        let side = navigator.sidestep(tick);
        let input = MoveInput {
            yaw: aim.y.atan2(aim.x).to_degrees(),
            forward: if side != 0.0 { 0.3 } else { 1.0 },
            side,
            jump: false,
        };
        let was = st.origin;
        let was_on_ground = st.on_ground;
        keys_move(world, &MoveVars::QUAKE, &mut st, &input, dt);
        if trace && was_on_ground && !st.on_ground {
            println!(
                "fall {:.2} s: left the ground at {was:?} steering at {:?} (leg to {goal:?}), \
                 velocity {:?}",
                tick as f32 * dt,
                s.toward,
                st.velocity
            );
        }
        length += (st.origin - was).length();
        if world.point_contents(Hull::Player, st.origin) != Contents::Empty {
            inside += 1;
        }
        if keep_trail {
            trail.push(st.origin);
        }
        if tick.is_multiple_of(hz) {
            if trace {
                println!(
                    "trace {:.0} s: at {:?} tile {:?}, leg to {:?} (tile {:?}), toward {:?}, \
                     blocked {}, arrived {}, last leg {}",
                    tick as f32 * dt,
                    st.origin,
                    nav.tiles.tile_of(st.origin),
                    goal,
                    nav.tiles.tile_of(goal),
                    s.toward,
                    s.blocked,
                    s.arrived,
                    way.on_last_leg()
                );
            }
            seconds.push(st.origin);
            if holding {
                hold = Some((
                    nav.tiles.hold(&nav.land, st.origin, 256.0),
                    nav.tiles.hold(&nav.land, goal, 0.0),
                ));
                nav.tiles.drop_unused();
            }
        }
    }
    drop(hold);
    let gone: Vec<f32> = seconds
        .windows(2)
        .map(|w| (w[1] - w[0]).truncate().length())
        .collect();
    let stats = nav.tiles.stats();
    Walked {
        arrived,
        secs: tick as f32 * dt,
        length,
        slowest: gone.iter().copied().fold(f32::MAX, f32::min),
        stops: gone.iter().filter(|&&d| d < 32.0).count(),
        inside,
        steer_ms,
        built: stats.built - before,
        peak_bytes: stats.peak_bytes,
        trail,
    }
}

/// The distance from `p` to the polyline `line`, and how far along the line its nearest point
/// is.
fn off_line(line: &[Vec2], arcs: &[f32], p: Vec2) -> (f32, f32) {
    let mut best = (f32::MAX, 0.0);
    for k in 1..line.len() {
        let (a, b) = (line[k - 1], line[k]);
        let d = b - a;
        let t = ((p - a).dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0);
        let q = a + d * t;
        let dist = p.distance(q);
        if dist < best.0 {
            best = (dist, arcs[k - 1] + t * d.length());
        }
    }
    best
}

/// The process's peak resident memory, from the kernel (Linux), in bytes.
fn peak_rss() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find(|l| l.starts_with("VmHWM:"))?;
    let kb: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kb * 1024)
}

/// 5a: the designer's walk from the West Pass to the Bell Tower, found as a long way and walked
/// by a mind, at 64 and at 20 ticks a second, each with a store of its own.
pub fn designer_walk(
    read: &Read,
    roads: &Roads,
    inputs: &Inputs,
    coarse: &Coarse,
    trace: bool,
) -> Result<()> {
    let route: Vec<Vec2> = walk_route(inputs)?
        .iter()
        .map(|p| Vec2::new((p[0] * 32.0) as f32, (p[1] * 32.0) as f32))
        .collect();
    let mut arcs = vec![0.0f32];
    for k in 1..route.len() {
        arcs.push(arcs[k - 1] + route[k].distance(route[k - 1]));
    }
    let total = *arcs.last().expect("a route");
    // Where along the route the road to the West Pass ends: its first 1,700 m, sampled every
    // 2 m (`walk_route`).
    let qh = arcs[850.min(arcs.len() - 1)];
    let ground = read.ground();
    let road_at = |x: f32, y: f32| roads.at(&read.world, x, y);
    let road_at = roads.on.then_some(&road_at as &dyn Fn(f32, f32) -> bool);
    let on_ground = |p: Vec2| {
        read.world
            .ground_at(p.x, p.y)
            .map(|g| p.extend(g.height + 24.0))
            .ok_or_else(|| anyhow!("no ground at {p:?}"))
    };
    let (from, to) = (
        on_ground(route[0])?,
        on_ground(*route.last().expect("a route"))?,
    );
    for hz in [64u32, 20] {
        let tiles = Tiles::new(read.side)?;
        let nav = TiledNav {
            tiles: &tiles,
            land: read.land(&ground, road_at),
            edges: EDGE_COST,
        };
        let t0 = Instant::now();
        let mut way = LongWay::find(coarse, &nav, from, to)
            .ok_or_else(|| anyhow!("no long way from {from:?} to {to:?}"))?;
        let found = t0.elapsed().as_secs_f64() * 1e3;
        let found_built = tiles.stats().built;
        // Again with its ends' tiles held: the areas of its ends and the search over the graph.
        let t2 = Instant::now();
        let again = LongWay::find(coarse, &nav, from, to).map(|w| w.points().len());
        let held_ms = t2.elapsed().as_secs_f64() * 1e3;
        assert_eq!(again, Some(way.points().len()), "the same long way");
        let t1 = Instant::now();
        let w = walk(
            &nav,
            &read.world,
            &mut way,
            from,
            to,
            hz,
            1200.0,
            true,
            true,
            trace,
        );
        let wall = t1.elapsed().as_secs_f64();
        // Where the walker left the roads' lines, and by how much.
        let (mut worst, mut worst_at, mut past4, mut past20) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
        for pair in w.trail.windows(2).step_by(4) {
            let (d, s) = off_line(&route, &arcs, pair[1].truncate());
            let step = (pair[1] - pair[0]).truncate().length() * 4.0;
            if d > worst {
                (worst, worst_at) = (d, s);
            }
            if d > 4.0 * 32.0 {
                past4 += step;
            }
            if d > 20.0 * 32.0 {
                past20 += step;
            }
        }
        let road = if worst_at <= qh {
            "the road to the West Pass"
        } else {
            "the North Road or North Street"
        };
        let on_road = along_roads(read, roads, &w.trail);
        println!(
            "land nav: the walk at {hz} ticks a second: the long way found in {found:.0} ms over {} \
             areas ({found_built} tiles built for its ends; {held_ms:.1} ms with them held); {} \
             after {:.1} s of walking (the \
             designer's walk along the roads at 320 u/s: 425.4 s), {:.0} m walked (the roads {:.0} \
             m); slowest second {:.0} u, {} seconds under 32 u, {} ticks in something; the mind's \
             steering {:.0} ms in all; {} tiles built along it, {} bytes of tiles held at most, the \
             coarse graph {} bytes; {:.1} s of the machine's time",
            way.points().len() - 1,
            if w.arrived { "arrived" } else { "NOT ARRIVED" },
            w.secs,
            w.length / 32.0,
            total / 32.0,
            w.slowest,
            w.stops,
            w.inside,
            w.steer_ms,
            w.built,
            w.peak_bytes,
            coarse.bytes(),
            wall
        );
        println!(
            "land nav:   off the roads' lines: at most {:.0} m, {:.0} m along the route ({road}); \
             {:.0} m of the walk more than 4 m off them, {:.0} m more than 20 m off; {:.0} m of \
             it on a road's ground",
            worst / 32.0,
            worst_at / 32.0,
            past4 / 32.0,
            past20 / 32.0,
            on_road / 32.0
        );
        if !w.arrived || w.inside > 0 {
            anyhow::bail!("the walk at {hz} ticks a second failed");
        }
    }
    Ok(())
}

/// 5b: ways between random places of the City and of Quarry Hills, each on ground the land's
/// check reaches from the fork (so it says a way exists), found as a long way and walked to its
/// end by a mind; one store for all of them, as a process has.
pub fn random_ways(
    read: &Read,
    roads: &Roads,
    dir: &Path,
    inputs: &Inputs,
    coarse: &Coarse,
    opts: &Options,
) -> Result<()> {
    let (per_zone, seed) = (opts.ways / 2, opts.seed);
    let view = check::View::open(dir)?;
    let t0 = Instant::now();
    let reached = check::reached(&view, &read.world, inputs)?;
    println!(
        "land nav: the land's check's flood from the fork, for the ways: {:.1} s",
        t0.elapsed().as_secs_f64()
    );
    let tiles = Tiles::new(read.side)?;
    let ground = read.ground();
    let road_at = |x: f32, y: f32| roads.at(&read.world, x, y);
    let road_at = roads.on.then_some(&road_at as &dyn Fn(f32, f32) -> bool);
    let nav = TiledNav {
        tiles: &tiles,
        land: read.land(&ground, road_at),
        edges: EDGE_COST,
    };
    let mut rng = Rng::new(seed);
    let mut all = Vec::new();
    for key in ["city", "quarry_hills"] {
        let zone = read
            .world
            .zones()
            .iter()
            .position(|z| z.key == key)
            .ok_or_else(|| anyhow!("the land has no zone {key}"))?;
        let outline = &read.world.zones()[zone].outline;
        let lo = outline
            .iter()
            .fold([i32::MAX; 2], |a, p| [a[0].min(p[0]), a[1].min(p[1])]);
        let hi = outline
            .iter()
            .fold([i32::MIN; 2], |a, p| [a[0].max(p[0]), a[1].max(p[1])]);
        let place = |rng: &mut Rng| loop {
            let (x, y) = (
                rng.range_f32(lo[0] as f32, hi[0] as f32),
                rng.range_f32(lo[1] as f32, hi[1] as f32),
            );
            if read.world.zone_at(x, y).is_none_or(|z| z.zone != zone) || !reached.at(x, y) {
                continue;
            }
            let Some(g) = read.world.ground_at(x, y) else {
                continue;
            };
            let p = Vec3::new(x, y, g.height + 24.0);
            // On floor a body stands on, not in a house, a trunk or the water's wall.
            if read.world.point_contents(Hull::Player, p + Vec3::Z * 8.0) == Contents::Empty {
                return p;
            }
        };
        for _ in 0..per_zone {
            let (a, b) = (place(&mut rng), place(&mut rng));
            all.push((key, a, b));
        }
    }
    let (mut found, mut arrived, mut stopped, mut inside) = (0, 0, 0, 0);
    let (mut find_ms, mut walk_s, mut slowest) = (Vec::new(), 0.0f32, f32::MAX);
    let (mut walked, mut on_road, mut way_len) = (0.0f32, 0.0f32, 0.0f32);
    let only = &opts.only;
    for (k, (key, a, b)) in all.iter().enumerate() {
        if only.as_ref().is_some_and(|o| !o.contains(&k)) {
            continue;
        }
        let t0 = Instant::now();
        let way = LongWay::find(coarse, &nav, *a, *b);
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        let Some(mut way) = way else {
            println!("land nav:   way {k} in {key}: NOT FOUND from {a:?} to {b:?}");
            continue;
        };
        found += 1;
        find_ms.push(ms);
        way_len += way.length();
        let limit = 60.0 + 3.0 * way.length() / 320.0;
        let w = walk(
            &nav,
            &read.world,
            &mut way,
            *a,
            *b,
            64,
            limit,
            true,
            false,
            opts.trace,
        );
        walk_s += w.secs;
        walked += w.length;
        on_road += along_roads(read, roads, &w.trail);
        arrived += usize::from(w.arrived);
        stopped += usize::from(w.stops > 0);
        inside += w.inside;
        slowest = slowest.min(w.slowest);
        if !w.arrived || w.stops > 0 {
            println!(
                "land nav:   way {k} in {key}: {} after {:.1} s, {} seconds under 32 u (slowest \
                 {:.0}), from {a:?} to {b:?}",
                if w.arrived { "arrived" } else { "NOT ARRIVED" },
                w.secs,
                w.stops,
                w.slowest
            );
        }
    }
    find_ms.sort_by(f64::total_cmp);
    let stats = tiles.stats();
    let at = |q: f64| {
        find_ms
            .get(((find_ms.len() as f64 - 1.0) * q) as usize)
            .copied()
            .unwrap_or(0.0)
    };
    println!(
        "land nav: {} ways between random places the land's check reaches ({per_zone} in the City, \
         {per_zone} in Quarry Hills): {found} found, {arrived} walked to their end by a mind, {} \
         with a second under 32 u, {inside} ticks in something; finding one {:.0} ms at the median, \
         {:.0} at the 90th hundredth, {:.0} at most (with the tiles its ends needed); {:.0} s \
         walked in all; {} tiles built, {} bytes held at most; slowest second of all {:.0} u; \
         the long ways {:.0} m from area to area, {:.0} m walked, {:.0} m of it on a road's \
         ground",
        all.len(),
        stopped,
        at(0.5),
        at(0.9),
        at(1.0),
        walk_s,
        stats.built,
        stats.peak_bytes,
        slowest,
        way_len / 32.0,
        walked / 32.0,
        on_road / 32.0
    );
    Ok(())
}

/// How far of a walk's trail (a point a tick) was on a road's ground, in units.
fn along_roads(read: &Read, roads: &Roads, trail: &[Vec3]) -> f32 {
    trail
        .windows(2)
        .filter(|p| roads.at(&read.world, p[1].x, p[1].y))
        .map(|p| (p[1] - p[0]).truncate().length())
        .sum()
}

/// What `land nav` is asked to show.
pub struct Options {
    pub tiles: Vec<i32>,
    pub ways: usize,
    pub seed: u64,
    pub parts: Vec<String>,
    pub only: Option<Vec<usize>>,
    pub trace: bool,
    pub probe: Option<String>,
}

/// Two points `x,y,z;x,y,z`: the floors round each and the search between them.
fn probe(read: &Read, roads: &Roads, points: &str) -> Result<()> {
    let pts: Vec<Vec3> = points
        .split(';')
        .filter_map(|p| {
            let v: Vec<f32> = p.split(',').filter_map(|c| c.parse().ok()).collect();
            (v.len() == 3).then(|| Vec3::new(v[0], v[1], v[2]))
        })
        .collect();
    if pts.len() != 2 {
        anyhow::bail!("--probe takes two points, x,y,z;x,y,z");
    }
    let tiles = Tiles::new(read.side)?;
    let ground = read.ground();
    let road_at = |x: f32, y: f32| roads.at(&read.world, x, y);
    let road_at = roads.on.then_some(&road_at as &dyn Fn(f32, f32) -> bool);
    let nav = TiledNav {
        tiles: &tiles,
        land: read.land(&ground, road_at),
        edges: EDGE_COST,
    };
    for &p in &pts {
        let tile = nav.tiles.get(&nav.land, nav.tiles.tile_of(p));
        let c = ((p.x / 32.0).floor() as i32, (p.y / 32.0).floor() as i32);
        let mut floors = Vec::new();
        for dy in -2..=2 {
            for dx in -2..=2 {
                let cell = (c.0 + dx, c.1 + dy);
                let zs: Vec<f32> = (0..tile.len() as u32)
                    .filter(|&k| tile.cell_of(k) == cell)
                    .map(|k| tile.pos(k).z)
                    .collect();
                floors.push(format!("{dx},{dy}:{zs:?}"));
            }
        }
        let down = read.world.trace(Hull::Player, p, p - Vec3::Z * 300.0);
        println!(
            "land nav: probe {p:?}: ground {:?}; a box let down lands at {:?}, normal {:?}; the \
             floors of the cells round it {}",
            read.world.ground_at(p.x, p.y).map(|g| g.height),
            down.end,
            down.plane_normal,
            floors.join(" ")
        );
    }
    let (a, b) = (nav.nearest(pts[0]), nav.nearest(pts[1]));
    println!("land nav: probe: nearest nodes {a:?} and {b:?}");
    if let (Some(a), Some(b)) = (a, b) {
        let t0 = Instant::now();
        let what = match nav.search(a, b) {
            gm_nav::Search::Way(p) => format!("a way of {} nodes", p.len()),
            gm_nav::Search::NoWay => "no way".to_string(),
            gm_nav::Search::GaveUp => "gave up".to_string(),
        };
        println!(
            "land nav: probe: {what} in {:.0} ms, {} tiles held",
            t0.elapsed().as_secs_f64() * 1e3,
            tiles.in_use().0
        );
    }
    Ok(())
}

/// `gm-tools land nav DIR`.
pub fn run(dir: &Path, inputs: &Path, opts: &Options) -> Result<()> {
    let (read, mut roads) = Read::open(dir)?;
    let part = |p: &str| opts.parts.iter().any(|x| x == p);
    roads.on = !part("noroads");
    println!(
        "land nav: roads {} ({} of the palette's {} kinds are a road's: {ROAD_KINDS:?})",
        if roads.on {
            format!("cheaper: a step along one costs {ROAD_COST} of its length")
        } else {
            "off: every step costs its length".to_string()
        },
        roads.kinds.iter().filter(|k| **k).count(),
        roads.kinds.len()
    );
    if let Some(points) = &opts.probe {
        return probe(&read, &roads, points);
    }
    let inp = Inputs::load(inputs)?;
    let which: Vec<(String, [i32; 2])> = opts
        .tiles
        .chunks(2)
        .filter(|c| c.len() == 2)
        .map(|c| ("asked for".to_string(), [c[0], c[1]]))
        .collect();
    if part("tiles") {
        tile_numbers(&read, &roads, &which)?;
    }
    let store = Tiles::new(read.side)?;
    let coarse = make_coarse(&read, &roads, &store);
    drop(store);
    if part("walk") {
        designer_walk(&read, &roads, &inp, &coarse, opts.trace)?;
    }
    if part("ways") && opts.ways > 0 {
        random_ways(&read, &roads, dir, &inp, &coarse, opts)?;
    }
    if let Some(rss) = peak_rss() {
        println!(
            "land nav: the process's peak resident memory {rss} bytes (the land itself included)"
        );
    }
    Ok(())
}
