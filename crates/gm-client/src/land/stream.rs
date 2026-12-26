//! The land held by the eye (WORLD.md 8, "The land held by the eye"): the tiles about the
//! body are read and meshed on threads of their own and taken in by the frame within a
//! budget of time; those it leaves behind are let go a tile's width later than they came;
//! what lies ahead of a moving body is asked for first; and the world a body walks on
//! holds the tiles within a radius of it that nothing it predicts or places can reach past.
//!
//! - **Levels.** A tile within `Reach::fine` (where the frame draws a finer step than the
//!   coarsest) is held at every step; past it, as far as the land is drawn, at its coarsest
//!   alone; past that, not at all.
//! - **Hysteresis.** A tile is asked for once it comes within a distance and a margin (a
//!   tile's side) and kept until it is twice the margin past it, so turning round at a
//!   border lets nothing go.
//! - **Ahead.** The distance that counts is the nearer of the body's and of where the body
//!   will be `Reach::ahead` seconds on at its speed and heading; the asked tiles are taken
//!   in that order.
//! - **A start and an arrival** (the first frame, a body moved further in one frame than
//!   it can run) load what the frame needs before it is shown, on every thread.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Arc, Condvar, Mutex, mpsc};

use glam::Vec3;
use gm_land::file::TileData;
use gm_land::land::Manifest;
use gm_land::{LandWorld, Parts, Tile};

use super::{Making, TileMesh};

/// How a tile is held: at its coarsest step alone, or at every step.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Coarse,
    Fine,
}

/// The world a body walks on holds every tile within this many units of the body: twice
/// the 6,144 units within which the zone sends the bodies the client predicts and places,
/// so a sight line, a camera's ray or a bolt from any of them meets land that is held, and
/// at a dash (1,600 units a second at the most) a body is seven seconds from its edge
/// when the world is made again about it, which takes milliseconds.
pub const COLLIDER: f64 = 12_288.0;
/// A body that moves further than this in one frame has arrived somewhere (a start, a
/// travel, a respawn): what its first frame needs is loaded before it is shown.
pub const ARRIVAL: f32 = 4096.0;
/// The fastest a body is taken to move when its look-ahead is reckoned, units a second.
const FASTEST: f32 = 1600.0;
/// The most tiles a frame coarsens (review RV5, finding 1: a frame coarsened 1,218).
const COARSEN_A_FRAME: u32 = 16;
/// The threads that read and mesh tiles while the frames go on.
const WORKERS: usize = 2;
/// Tiles read and kept for the next tile's neighbours and the next world, at the most.
const RAW_KEPT: usize = 256;

/// The distances by which a land is held, units (WORLD.md 8). They are the adapter's and
/// the frame's, never the land's: a larger land holds the same about the eye.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reach {
    /// Within it a tile is held at every step: where the frame draws its coarsest step
    /// from (`Shown::fine_to`, which follows the frame's height).
    pub fine: f64,
    /// Within it at its coarsest alone: how far the land is drawn.
    pub far: f64,
    /// How far past `fine` or `far` a tile comes before it is asked for; it is let go
    /// twice as far past them: a tile's side.
    pub margin: f64,
    /// How many seconds ahead of the body, by its speed and heading, the land is asked for.
    pub ahead: f32,
    /// The world holds every tile within it of the body; when it does not, it is made
    /// again of those within it and `margin`.
    pub collider: f64,
    /// A frame takes in what has come for this long at the most, milliseconds (one tile
    /// at least, so nothing waits for ever).
    pub budget_ms: f32,
}

impl Reach {
    pub fn of(fine: f64, far: f64, side: f64) -> Reach {
        Reach {
            fine: fine.min(far),
            far,
            margin: side,
            ahead: 4.0,
            collider: COLLIDER,
            budget_ms: 2.0,
        }
    }

    /// The level a tile `distance` units away is asked for at, a margin before a frame
    /// shows it.
    pub fn asked(&self, distance: f64) -> Option<Level> {
        self.level(distance, self.margin)
    }

    /// The level a frame shows a tile `distance` units away at: what a start or an arrival
    /// loads before its first frame.
    pub fn shown(&self, distance: f64) -> Option<Level> {
        self.level(distance, 0.0)
    }

    fn level(&self, distance: f64, margin: f64) -> Option<Level> {
        if distance <= self.fine + margin {
            Some(Level::Fine)
        } else if distance <= self.far + margin {
            Some(Level::Coarse)
        } else {
            None
        }
    }

    /// The level a tile held at `held`, `distance` units away, is kept at.
    pub fn kept(&self, held: Level, distance: f64) -> Option<Level> {
        if distance > self.far + 2.0 * self.margin {
            None
        } else if held == Level::Fine && distance > self.fine + 2.0 * self.margin {
            Some(Level::Coarse)
        } else {
            Some(held)
        }
    }

    /// The tiles `manifest` lists that a frame shows a body at `body`, heading for `ahead`,
    /// the nearest first.
    pub fn wanted(&self, manifest: &Manifest, body: Vec3, ahead: Vec3) -> Vec<([i32; 2], Level)> {
        let side = manifest.side as f64;
        let mut out: Vec<([i32; 2], Level, f64)> = manifest
            .tiles
            .iter()
            .filter_map(|t| {
                let d = gap(t.at, side, body).min(gap(t.at, side, ahead));
                self.shown(d).map(|level| (t.at, level, d))
            })
            .collect();
        out.sort_by(|a, b| {
            a.2.total_cmp(&b.2)
                .then((a.0[1], a.0[0]).cmp(&(b.0[1], b.0[0])))
        });
        out.into_iter().map(|(at, level, _)| (at, level)).collect()
    }
}

/// How far the square of the tile at `at` (a side of `side` units) is from `p`, level.
pub fn gap(at: [i32; 2], side: f64, p: Vec3) -> f64 {
    let along = |a: usize, v: f32| {
        let low = at[a] as f64 * side;
        (low - v as f64).max(v as f64 - (low + side)).max(0.0)
    };
    along(0, p.x).hypot(along(1, p.y))
}

/// What the frame's side of the land does with what the stream brings: the GPU's tiles
/// (`Drawn`), or a test's record.
pub trait Shown {
    /// A tile meshed: it is held from now on, in place of what was held of it.
    fn take_in(&mut self, mesh: TileMesh);
    /// A tile let go: its meshes, its kinds and its trees.
    fn let_go(&mut self, at: [i32; 2]);
    /// A tile held at every step is held at its coarsest alone from now on.
    fn coarsen(&mut self, at: [i32; 2]);
    /// Where the frame draws its coarsest step from, units, once a frame has been drawn.
    fn fine_to(&self) -> Option<f64>;
    /// The ground cover grown round the eye this frame (`cover`).
    fn grown(&mut self, _runs: Vec<super::cover::Grown>) {}
}

/// What the start took, milliseconds.
#[derive(Clone, Copy, Debug, Default)]
pub struct Took {
    pub read_ms: f32,
    pub mesh_ms: f32,
    pub world_ms: f32,
}

/// What the stream has done since the land was opened.
#[derive(Clone, Copy, Debug, Default)]
pub struct Counts {
    pub taken: u32,
    pub let_go: u32,
    pub coarsened: u32,
    pub worlds: u32,
    pub arrivals: u32,
    /// The longest a frame spent taking in, milliseconds.
    pub longest_ms: f32,
}

enum Job {
    Mesh([i32; 2], Level),
    World(Vec<[i32; 2]>),
}

enum Done {
    Mesh([i32; 2], Level, Result<TileMesh, String>),
    World(Vec<[i32; 2]>, Result<Made, String>),
}

/// The jobs not begun, the first first, and whether the threads are to end.
#[derive(Default)]
struct Queue {
    jobs: Mutex<(VecDeque<Job>, bool)>,
    ready: Condvar,
}

type RawTile = Arc<(Tile, TileData)>;

/// The tiles kept, each with when it was last asked for, and the clock that says so.
type Kept = (HashMap<[i32; 2], (RawTile, u64)>, u64);

/// The tiles read, kept for the next tile's neighbours and the next world.
#[derive(Default)]
struct Raw {
    kept: Mutex<Kept>,
}

impl Raw {
    /// The tile at `at`, read if it is not kept; none where the land does not list it.
    fn get(&self, making: &Making, at: [i32; 2]) -> Result<Option<RawTile>, String> {
        if !making.lists(at) {
            return Ok(None);
        }
        {
            let mut kept = self.kept.lock().expect("the kept tiles' lock");
            let (tiles, clock) = &mut *kept;
            *clock += 1;
            if let Some((tile, used)) = tiles.get_mut(&at) {
                *used = *clock;
                return Ok(Some(tile.clone()));
            }
        }
        let read = making
            .land
            .tile(at)
            .map_err(|e| format!("the land {}: {e}", making.name))?;
        let tile: RawTile = Arc::new((read.tile, read.data));
        let mut kept = self.kept.lock().expect("the kept tiles' lock");
        let (tiles, clock) = &mut *kept;
        tiles.insert(at, (tile.clone(), *clock));
        if tiles.len() > RAW_KEPT
            && let Some(oldest) = tiles
                .iter()
                .min_by_key(|(_, (_, used))| *used)
                .map(|(k, _)| *k)
        {
            tiles.remove(&oldest);
        }
        Ok(Some(tile))
    }

    /// The tile at `at` and those of its eight neighbours the land lists and that can be
    /// read (a neighbour that cannot is as the land's edge: review RV5, finding 3, it kept
    /// the tile from ever being meshed; its own failure is said where it is asked).
    fn around(&self, making: &Making, at: [i32; 2]) -> Result<Vec<RawTile>, String> {
        let mut out = Vec::with_capacity(9);
        for dy in -1..=1 {
            for dx in -1..=1 {
                let next = [at[0] + dx, at[1] + dy];
                match self.get(making, next) {
                    Ok(Some(t)) => out.push(t),
                    Ok(None) => {}
                    Err(e) if next == at => return Err(e),
                    Err(_) => {}
                }
            }
        }
        Ok(out)
    }
}

/// A world made, and the tiles of its window that could not be read (each left out: a
/// wall at its side, as a tile not held is).
type Made = (LandWorld, Vec<([i32; 2], String)>);

/// The world a body walks on, of the tiles `window` (each read through `get`; one that
/// cannot be read is left out, review RV5, finding 3), the land's pieces, zones, water and
/// places, told every tile the land lists.
fn world_of(
    making: &Making,
    window: &[[i32; 2]],
    get: impl Fn([i32; 2]) -> Result<Option<RawTile>, String>,
) -> Result<Made, String> {
    let mut tiles = Vec::with_capacity(window.len());
    let mut unread = Vec::new();
    for &at in window {
        let t = match get(at) {
            Ok(t) => t,
            Err(e) => {
                unread.push((at, e));
                None
            }
        };
        if let Some(t) = t {
            // The world keeps a tile's ground, its solids and its kinds.
            let data = TileData {
                solids: t.1.solids.clone(),
                kinds: t.1.kinds.clone(),
                ..TileData::default()
            };
            tiles.push((t.0.clone(), data));
        }
    }
    let manifest = &making.land.manifest;
    LandWorld::from_parts(Parts {
        tiles,
        pieces: making.pieces.clone(),
        zones: manifest.zones.clone(),
        waters: manifest.waters.clone(),
        places: making.places.clone(),
    })
    .map(|w| (w.with_listed(making.listed.iter().copied()), unread))
    .map_err(|e| format!("the land {}: {e}", making.name))
}

/// The tiles the land lists within `radius` of `p`, in the land's order.
fn within(making: &Making, p: Vec3, radius: f64) -> Vec<[i32; 2]> {
    let side = making.land.manifest.side as f64;
    let reach = (radius / side).ceil() as i32 + 1;
    let (c, r) = (
        (p.x as f64 / side).floor() as i32,
        (p.y as f64 / side).floor() as i32,
    );
    let mut out = Vec::new();
    for row in r - reach..=r + reach {
        for column in c - reach..=c + reach {
            let at = [column, row];
            if gap(at, side, p) <= radius && making.lists(at) {
                out.push(at);
            }
        }
    }
    out
}

fn work(making: Arc<Making>, raw: Arc<Raw>, queue: Arc<Queue>, done: mpsc::Sender<Done>) {
    loop {
        let job = {
            let mut jobs = queue.jobs.lock().expect("the stream's queue");
            loop {
                if jobs.1 {
                    return;
                }
                if let Some(job) = jobs.0.pop_front() {
                    break job;
                }
                jobs = queue.ready.wait(jobs).expect("the stream's queue");
            }
        };
        let out = match job {
            Job::Mesh(at, level) => {
                let meshed = raw.around(&making, at).and_then(|around| {
                    let refs: Vec<&(Tile, TileData)> = around.iter().map(|t| t.as_ref()).collect();
                    making
                        .mesh(at, level == Level::Coarse, &refs)
                        .ok_or_else(|| format!("the land {} lists no tile {at:?}", making.name))
                });
                Done::Mesh(at, level, meshed)
            }
            Job::World(window) => {
                let world = world_of(&making, &window, |at| raw.get(&making, at));
                Done::World(window, world)
            }
        };
        if done.send(out).is_err() {
            return;
        }
    }
}

/// A land's tiles coming and going about the eye.
pub struct Stream {
    making: Arc<Making>,
    pub reach: Reach,
    queue: Arc<Queue>,
    done: mpsc::Receiver<Done>,
    workers: Vec<std::thread::JoinHandle<()>>,
    /// What is held, at what level; what is asked and not come; what could not be read.
    held: HashMap<[i32; 2], Level>,
    asked: HashMap<[i32; 2], Level>,
    failed: HashSet<[i32; 2]>,
    /// The tiles the world holds, in the land's order, and whether a new one is asked.
    world_holds: Vec<[i32; 2]>,
    world_asked: bool,
    /// The body's place last frame, its speed and heading (smoothed), and where the last
    /// plan was made from.
    last: Option<Vec3>,
    velocity: Vec3,
    planned: Option<(Vec3, Vec3, f64)>,
    pub took: Took,
    pub counts: Counts,
}

impl Drop for Stream {
    fn drop(&mut self) {
        if let Ok(mut jobs) = self.queue.jobs.lock() {
            jobs.1 = true;
            jobs.0.clear();
        }
        self.queue.ready.notify_all();
        for w in self.workers.drain(..) {
            let _ = w.join();
        }
    }
}

impl Stream {
    pub(super) fn new(making: Making, reach: Reach) -> Stream {
        let making = Arc::new(making);
        let (raw, queue) = (Arc::new(Raw::default()), Arc::new(Queue::default()));
        let (send, done) = mpsc::channel();
        let workers = (0..WORKERS)
            .filter_map(|k| {
                let (m, r, q, s) = (making.clone(), raw.clone(), queue.clone(), send.clone());
                std::thread::Builder::new()
                    .name(format!("land {k}"))
                    .spawn(move || work(m, r, q, s))
                    .ok()
            })
            .collect();
        Stream {
            making,
            reach,
            queue,
            done,
            workers,
            held: HashMap::new(),
            asked: HashMap::new(),
            failed: HashSet::new(),
            world_holds: Vec::new(),
            world_asked: false,
            last: None,
            velocity: Vec3::ZERO,
            planned: None,
            took: Took::default(),
            counts: Counts::default(),
        }
    }

    pub(super) fn making(&self) -> &Making {
        &self.making
    }

    /// How many tiles are held, and how many of them at every step.
    pub fn held(&self) -> (usize, usize) {
        let fine = self.held.values().filter(|&&l| l == Level::Fine).count();
        (self.held.len(), fine)
    }

    /// The world about `body`, made now (a start, an arrival): the tiles within the
    /// collider's reach and a margin.
    pub(super) fn collider_about(&mut self, body: Vec3) -> Result<LandWorld, String> {
        let began = web_time::Instant::now();
        let window = within(&self.making, body, self.reach.collider + self.reach.margin);
        let making = &self.making;
        // Read on every thread; where one tile fails, each is read again alone, and the
        // one that cannot be is left out (review RV5, finding 3).
        let read = read_all(making, &window).unwrap_or_default();
        let (world, unread) = world_of(making, &window, |at| match read.get(&at) {
            Some(t) => Ok(Some(t.clone())),
            None if making.lists(at) => making
                .land
                .tile(at)
                .map(|r| Some(Arc::new((r.tile, r.data))))
                .map_err(|e| format!("the land {}: {e}", making.name)),
            None => Ok(None),
        })?;
        self.unread(unread);
        self.world_holds = window;
        self.world_asked = false;
        self.counts.worlds += 1;
        self.took.world_ms = began.elapsed().as_secs_f32() * 1000.0;
        Ok(world)
    }

    /// The tiles `wanted` meshed now, on every thread, and held from here on: what a start
    /// or an arrival shows in its first frame.
    pub(super) fn mesh_now(
        &mut self,
        wanted: &[([i32; 2], Level)],
    ) -> Result<Vec<TileMesh>, String> {
        let began = web_time::Instant::now();
        let mut ask: Vec<[i32; 2]> = Vec::new();
        for &(at, _) in wanted {
            for dy in -1..=1 {
                for dx in -1..=1 {
                    ask.push([at[0] + dx, at[1] + dy]);
                }
            }
        }
        ask.sort_by_key(|at| (at[1], at[0]));
        ask.dedup();
        let making = &self.making;
        let read = read_all(making, &ask)?;
        self.took.read_ms = began.elapsed().as_secs_f32() * 1000.0;
        let meshing = web_time::Instant::now();
        let threads = std::thread::available_parallelism()
            .map_or(4, |n| n.get())
            .min(16);
        let share = wanted.len().div_ceil(threads).max(1);
        let meshes: Vec<TileMesh> = std::thread::scope(|scope| {
            let jobs: Vec<_> = wanted
                .chunks(share)
                .map(|chunk| {
                    let read = &read;
                    scope.spawn(move || {
                        chunk
                            .iter()
                            .filter_map(|&(at, level)| {
                                let around: Vec<&(Tile, TileData)> = (-1..=1)
                                    .flat_map(|dy| (-1..=1).map(move |dx| [at[0] + dx, at[1] + dy]))
                                    .filter_map(|n| read.get(&n).map(|t| t.as_ref()))
                                    .collect();
                                making.mesh(at, level == Level::Coarse, &around)
                            })
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            jobs.into_iter()
                .flat_map(|j| j.join().expect("a tile's mesh does not panic"))
                .collect()
        });
        self.took.mesh_ms = meshing.elapsed().as_secs_f32() * 1000.0;
        for m in &meshes {
            let level = if m.coarse { Level::Coarse } else { Level::Fine };
            self.held.insert(m.at, level);
            self.asked.remove(&m.at);
        }
        Ok(meshes)
    }

    /// A frame's share of the work, the body at `body` and `dt` seconds after the last
    /// frame: what has come is taken in within the budget, what is behind is let go, what
    /// is ahead is asked for; a new world about the body, when one is ready, is returned
    /// to be walked on from this frame.
    pub fn tend(&mut self, shown: &mut impl Shown, body: Vec3, dt: f32) -> Option<LandWorld> {
        let began = web_time::Instant::now();
        let arrival = self
            .last
            .is_none_or(|last| (body - last).truncate().length() > ARRIVAL);
        if let Some(last) = self.last.filter(|_| !arrival && dt > 0.0) {
            let v = ((body - last) / dt).truncate().extend(0.0);
            self.velocity = self.velocity.lerp(v, (dt * 4.0).min(1.0));
        }
        if arrival {
            self.velocity = Vec3::ZERO;
        }
        self.last = Some(body);
        if let Some(fine) = shown.fine_to() {
            self.reach.fine = fine.min(self.reach.far);
        }
        let ahead = body + self.velocity.clamp_length_max(FASTEST) * self.reach.ahead;
        let mut world = None;

        // The world: it holds the tiles about the body, or a new one is asked for; where
        // even the body's own surroundings are not held it is made now.
        let inner = within(&self.making, body, self.reach.collider);
        if let Some(w) = self.world_about(body) {
            world = Some(w);
        } else if !inner.iter().all(|at| {
            self.world_holds
                .binary_search_by_key(&(at[1], at[0]), |h| (h[1], h[0]))
                .is_ok()
        }) && !self.world_asked
        {
            let window = within(&self.making, body, self.reach.collider + self.reach.margin);
            let mut jobs = self.queue.jobs.lock().expect("the stream's queue");
            jobs.0.push_front(Job::World(window));
            self.queue.ready.notify_one();
            self.world_asked = true;
        }

        // An arrival shows what its first frame needs: everything within reach, now.
        if arrival {
            let missing: Vec<([i32; 2], Level)> = self
                .reach
                .wanted(&self.making.land.manifest, body, body)
                .into_iter()
                .filter(|(at, level)| {
                    !self.failed.contains(at) && self.held.get(at).is_none_or(|h| h < level)
                })
                .collect();
            if !missing.is_empty() {
                self.counts.arrivals += 1;
                match self.mesh_now(&missing) {
                    Ok(meshes) => {
                        for m in meshes {
                            shown.take_in(m);
                            self.counts.taken += 1;
                        }
                    }
                    Err(e) => log::warn!("{e}"),
                }
                self.planned = None;
            }
        }

        // The plan: what is behind let go, what is ahead asked for, the nearest first.
        let moved =
            |p: Vec3, q: Vec3| (p - q).truncate().length() > (self.reach.margin / 32.0) as f32;
        let replan = self.planned.is_none_or(|(b, a, fine)| {
            moved(b, body) || moved(a, ahead) || (fine - self.reach.fine).abs() > 1.0
        });
        if replan {
            // A plan that left tiles to coarsen is made again next frame.
            let done = self.plan(shown, body, ahead);
            self.planned = done.then_some((body, ahead, self.reach.fine));
        }

        // What has come, within the frame's budget.
        let mut took = 0;
        while took == 0 || began.elapsed().as_secs_f32() * 1000.0 < self.reach.budget_ms {
            let Ok(done) = self.done.try_recv() else {
                break;
            };
            took += 1;
            match done {
                Done::Mesh(at, level, Ok(mesh)) => {
                    if self.asked.get(&at) == Some(&level) {
                        self.asked.remove(&at);
                    }
                    let side = self.making.land.manifest.side as f64;
                    let d = gap(at, side, body).min(gap(at, side, ahead));
                    let still = self
                        .held
                        .get(&at)
                        .map_or(self.reach.asked(d), |&h| self.reach.kept(h.max(level), d));
                    if still.is_some_and(|l| l >= level)
                        && self.held.get(&at).is_none_or(|&h| h < level)
                    {
                        shown.take_in(mesh);
                        self.held.insert(at, level);
                        self.counts.taken += 1;
                    } else if still.is_some()
                        && !self.held.contains_key(&at)
                        && !self.asked.contains_key(&at)
                    {
                        // Dropped and not held: the next frame plans it again (review RV5,
                        // finding 5: a hole a tile wide until the body moved).
                        self.planned = None;
                    }
                }
                Done::Mesh(at, _, Err(e)) => {
                    log::warn!("{e}");
                    self.asked.remove(&at);
                    self.failed.insert(at);
                }
                Done::World(window, Ok((w, unread))) => {
                    self.world_asked = false;
                    self.unread(unread);
                    let has = |at: &[i32; 2]| {
                        window
                            .binary_search_by_key(&(at[1], at[0]), |h| (h[1], h[0]))
                            .is_ok()
                    };
                    let inner = within(&self.making, body, self.reach.collider);
                    if inner.iter().all(has) {
                        self.world_holds = window;
                        self.counts.worlds += 1;
                        world = Some(w);
                    }
                }
                Done::World(_, Err(e)) => {
                    self.world_asked = false;
                    log::warn!("{e}");
                }
            }
        }
        let spent = began.elapsed().as_secs_f32() * 1000.0;
        if !arrival {
            self.counts.longest_ms = self.counts.longest_ms.max(spent);
        }
        world
    }

    /// The tiles that could not be read (left out of the world, not meshed).
    #[cfg(test)]
    pub fn failed_tiles(&self) -> &std::collections::HashSet<[i32; 2]> {
        &self.failed
    }

    /// Tiles a world was made without, said once each; not asked to be meshed again.
    fn unread(&mut self, unread: Vec<([i32; 2], String)>) {
        for (at, e) in unread {
            if self.failed.insert(at) {
                log::warn!("{e}; the tile {at:?} is left out, a wall where it lies");
            }
        }
    }

    /// The world about `body` made now, on this thread, where the world held does not hold
    /// the tiles about it (an arrival, a body the zone placed far off: review RV5, finding
    /// 2, it is called where the placement is learnt, before the frame's ticks); `None`
    /// where it does, or where it cannot be made (said).
    pub fn world_about(&mut self, body: Vec3) -> Option<LandWorld> {
        let near = within(&self.making, body, ARRIVAL as f64 / 4.0);
        let holds = |at: &[i32; 2]| {
            self.world_holds
                .binary_search_by_key(&(at[1], at[0]), |h| (h[1], h[0]))
                .is_ok()
        };
        if near.iter().all(holds) {
            return None;
        }
        match self.collider_about(body) {
            Ok(w) => Some(w),
            Err(e) => {
                log::warn!("{e}");
                None
            }
        }
    }

    /// What is held is let go or coarsened where it is past what is kept, no more than
    /// `COARSEN_A_FRAME` coarsened; what is wanted and neither held nor asked is asked
    /// for, the nearest to the body or to where it is heading first, in place of what was
    /// asked and not begun. Whether nothing was left to coarsen.
    fn plan(&mut self, shown: &mut impl Shown, body: Vec3, ahead: Vec3) -> bool {
        let side = self.making.land.manifest.side as f64;
        let mut asks: Vec<([i32; 2], Level, f64)> = Vec::new();
        let mut coarsened = 0;
        let mut done = true;
        for t in &self.making.land.manifest.tiles {
            let at = t.at;
            let d = gap(at, side, body).min(gap(at, side, ahead));
            let held = self.held.get(&at).copied();
            if let Some(h) = held {
                match self.reach.kept(h, d) {
                    None => {
                        shown.let_go(at);
                        self.held.remove(&at);
                        self.counts.let_go += 1;
                    }
                    Some(Level::Coarse) if h == Level::Fine && coarsened >= COARSEN_A_FRAME => {
                        done = false;
                    }
                    Some(Level::Coarse) if h == Level::Fine => {
                        shown.coarsen(at);
                        self.held.insert(at, Level::Coarse);
                        self.counts.coarsened += 1;
                        coarsened += 1;
                    }
                    _ => {}
                }
            }
            let held = self.held.get(&at).copied();
            if let Some(want) = self.reach.asked(d)
                && held.is_none_or(|h| h < want)
                && !self.failed.contains(&at)
            {
                asks.push((at, want, d));
            }
        }
        asks.sort_by(|a, b| a.2.total_cmp(&b.2));
        let mut jobs = self.queue.jobs.lock().expect("the stream's queue");
        // What was asked and not begun is asked again in the new order, or not at all.
        let mut kept = VecDeque::new();
        for job in jobs.0.drain(..) {
            match job {
                Job::Mesh(at, level) => {
                    if self.asked.get(&at) == Some(&level) {
                        self.asked.remove(&at);
                    }
                }
                world => kept.push_back(world),
            }
        }
        for (at, want, _) in asks {
            if self.asked.get(&at).is_some_and(|&a| a >= want) {
                continue;
            }
            self.asked.insert(at, want);
            kept.push_back(Job::Mesh(at, want));
        }
        jobs.0 = kept;
        drop(jobs);
        self.queue.ready.notify_all();
        done
    }
}

/// The tiles `ask` (those the land lists) read on every thread, by their place.
fn read_all(making: &Making, ask: &[[i32; 2]]) -> Result<HashMap<[i32; 2], RawTile>, String> {
    let ask: Vec<[i32; 2]> = ask.iter().copied().filter(|&at| making.lists(at)).collect();
    let threads = std::thread::available_parallelism()
        .map_or(4, |n| n.get())
        .min(16);
    let share = ask.len().div_ceil(threads).max(1);
    let read: Result<Vec<Vec<RawTile>>, String> = std::thread::scope(|scope| {
        let jobs: Vec<_> = ask
            .chunks(share)
            .map(|chunk| {
                scope.spawn(move || {
                    chunk
                        .iter()
                        .map(|&at| {
                            making
                                .land
                                .tile(at)
                                .map(|r| Arc::new((r.tile, r.data)))
                                .map_err(|e| format!("the land {}: {e}", making.name))
                        })
                        .collect::<Result<Vec<_>, _>>()
                })
            })
            .collect();
        jobs.into_iter()
            .map(|j| j.join().expect("a tile's reader does not panic"))
            .collect()
    });
    Ok(read?.into_iter().flatten().map(|t| (t.0.at(), t)).collect())
}
