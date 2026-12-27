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
//! - **In a browser** (WORLD.md 8, "The land in a browser") there are no threads and no
//!   directory: the same jobs run on the frame's thread within the frame's budget, each
//!   once the tiles it reads have come (`fetch`), and those are asked for in the jobs'
//!   order, six at a time; a start waits for the tiles held at every step alone.

use std::collections::{HashMap, HashSet, VecDeque};
#[cfg(not(target_arch = "wasm32"))]
use std::sync::mpsc;
use std::sync::{Arc, Condvar, Mutex};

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
#[cfg(not(target_arch = "wasm32"))]
const WORKERS: usize = 2;
/// How many jobs, the first first, a browser's frame looks through for one whose tiles
/// have come, and asks the tiles of.
#[cfg(target_arch = "wasm32")]
const LOOK_AHEAD: usize = 24;
/// Tiles read and kept for the next tile's neighbours and the next world, at the most.
const RAW_KEPT: usize = 256;

/// A frame's time for what the stream brings, milliseconds (one job at least): natively
/// taking in what the threads made; in a browser making it too, in the same time
/// (`Reach::budget_ms`).
const BUDGET_MS: f32 = 2.0;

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
            budget_ms: BUDGET_MS,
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
        let mut out: Vec<(f64, [i32; 2], Level)> = manifest
            .tiles
            .iter()
            .filter_map(|t| {
                let d = gap(t.at, side, body).min(gap(t.at, side, ahead));
                self.shown(d).map(|level| (d, t.at, level))
            })
            .collect();
        nearest_first(&mut out);
        out.into_iter().map(|(_, at, level)| (at, level)).collect()
    }
}

/// Tiles by row, then column. One function the land's every such sort calls, so that a
/// browser's build carries the sort's code once (each sort with a closure of its own was
/// a copy of it: 86 sorts were 83 KB of the WebGL2 build's code, 2026-12-27).
pub fn by_rows(tiles: &mut [[i32; 2]]) {
    tiles.sort_unstable_by_key(row_major);
}

fn row_major(at: &[i32; 2]) -> (i32, i32) {
    (at[1], at[0])
}

/// Things by a distance, then by their tile's row and column (a total order: the same in
/// every build), the nearest first; one copy of the sort's code for each kind of thing.
pub fn nearest_first<T>(things: &mut [(f64, [i32; 2], T)]) {
    things.sort_unstable_by(nearer::<T>);
}

fn nearer<T>(a: &(f64, [i32; 2], T), b: &(f64, [i32; 2], T)) -> std::cmp::Ordering {
    a.0.total_cmp(&b.0)
        .then_with(|| row_major(&a.1).cmp(&row_major(&b.1)))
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
    /// In a browser, where the frame does the jobs: the longest a tile's mesh took, the
    /// meshes' time together and how many, and the longest a world took, milliseconds.
    #[cfg(target_arch = "wasm32")]
    pub mesh_ms_max: f32,
    #[cfg(target_arch = "wasm32")]
    pub mesh_ms_sum: f32,
    #[cfg(target_arch = "wasm32")]
    pub meshes: u32,
    #[cfg(target_arch = "wasm32")]
    pub world_ms_max: f32,
}

enum Job {
    Mesh([i32; 2], Level),
    World(Vec<[i32; 2]>),
}

enum Done {
    Mesh([i32; 2], Level, Result<TileMesh, String>),
    World(Vec<[i32; 2]>, Result<Made, String>),
    /// In a browser: a tile's solids prepared for the next world (`Prepared`).
    #[cfg(target_arch = "wasm32")]
    Prepared,
}

/// The jobs not begun, the first first, and whether the threads are to end.
#[derive(Default)]
struct Queue {
    jobs: Mutex<(VecDeque<Job>, bool)>,
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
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
    /// Whether the tile at `at` is kept.
    #[cfg(target_arch = "wasm32")]
    fn holds(&self, at: [i32; 2]) -> bool {
        self.kept
            .lock()
            .expect("the kept tiles' lock")
            .0
            .contains_key(&at)
    }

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
        Ok(Some(tile))
    }

    /// The kept tiles past `RAW_KEPT` let go, those read longest ago first: once a frame
    /// (`Stream::tend`), never inside a job (review RV7: in a browser a world's job read
    /// tiles that had come, each read let a kept tile of its own window go, and that tile,
    /// neither kept nor come, was left out of the world as a wall under the body).
    fn trim(&self) {
        let mut kept = self.kept.lock().expect("the kept tiles' lock");
        let tiles = &mut kept.0;
        let over = tiles.len().saturating_sub(RAW_KEPT);
        if over == 0 {
            return;
        }
        // (The land's one sort by a number: no second copy of a sort's code.)
        let mut by_age: Vec<(f64, [i32; 2], ())> = tiles
            .iter()
            .map(|(at, (_, u))| (*u as f64, *at, ()))
            .collect();
        nearest_first(&mut by_age);
        for (_, at, ()) in &by_age[..over] {
            tiles.remove(at);
        }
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

/// Tiles that could not be read, with why.
type Unread = Vec<([i32; 2], String)>;

/// A tile read, or where it is and why it could not be.
#[cfg(not(target_arch = "wasm32"))]
type Readout = Result<RawTile, ([i32; 2], String)>;

/// A world made, and the tiles of its window that could not be read (each left out: a
/// wall at its side, as a tile not held is).
type Made = (LandWorld, Unread);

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
        pieces: making.pieces.lock().expect("the pieces' lock").clone(),
        zones: manifest.zones.clone(),
        waters: manifest.waters.clone(),
        places: making.places.clone(),
    })
    .map(|w| (w.with_listed(making.listed.iter().copied()), unread))
    .map_err(|e| format!("the land {}: {e}", making.name))
}

/// The tiles a world was made without, as walls (those for which `walls` says so) and as
/// tiles that may yet come.
fn split_unread(unread: Unread, walls: impl Fn([i32; 2]) -> bool) -> (Unread, Vec<[i32; 2]>) {
    let mut coming = Vec::new();
    let walls = unread
        .into_iter()
        .filter(|(at, _)| {
            let wall = walls(*at);
            if !wall {
                coming.push(*at);
            }
            wall
        })
        .collect();
    (walls, coming)
}

/// The tiles a job reads: a tile's and its neighbours' the land lists, or a world's.
#[cfg(target_arch = "wasm32")]
fn needs(making: &Making, job: &Job) -> Vec<[i32; 2]> {
    match job {
        Job::Mesh(at, _) => (-1..=1)
            .flat_map(|dy| (-1..=1).map(move |dx| [at[0] + dx, at[1] + dy]))
            .filter(|&t| making.lists(t))
            .collect(),
        Job::World(window) => window.clone(),
    }
}

/// Whether a tile can be read now in a browser: kept, come, or failed to come.
#[cfg(target_arch = "wasm32")]
fn has(making: &Making, raw: &Raw, at: [i32; 2]) -> bool {
    raw.holds(at) || making.land.ready(at)
}

/// The world of the tiles `window` as `world_of` makes it, of their solids prepared a tile
/// at a time (a browser's: `Stream::run_ready`).
#[cfg(target_arch = "wasm32")]
fn world_prepared(
    making: &Making,
    window: &[[i32; 2]],
    raw: &Raw,
    prepared: &HashMap<[i32; 2], Arc<Vec<gm_land::Prepared>>>,
) -> Result<Made, String> {
    let mut tiles = Vec::with_capacity(window.len());
    let mut solids = Vec::new();
    let mut unread = Vec::new();
    for &at in window {
        match raw.get(making, at) {
            Ok(Some(t)) => {
                let data = TileData {
                    kinds: t.1.kinds.clone(),
                    ..TileData::default()
                };
                tiles.push((t.0.clone(), data));
                if let Some(p) = prepared.get(&at) {
                    solids.extend(p.iter().cloned());
                }
            }
            Ok(None) => {}
            Err(e) => unread.push((at, e)),
        }
    }
    let manifest = &making.land.manifest;
    LandWorld::from_prepared(
        Parts {
            tiles,
            pieces: making.pieces.lock().expect("the pieces' lock").clone(),
            zones: manifest.zones.clone(),
            waters: manifest.waters.clone(),
            places: making.places.clone(),
        },
        solids,
    )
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

/// A job done: a tile meshed, or a world made.
fn run(making: &Making, raw: &Raw, job: Job) -> Done {
    match job {
        Job::Mesh(at, level) => {
            let meshed = raw.around(making, at).and_then(|around| {
                let refs: Vec<&(Tile, TileData)> = around.iter().map(|t| t.as_ref()).collect();
                making
                    .mesh(at, level == Level::Coarse, &refs)
                    .ok_or_else(|| format!("the land {} lists no tile {at:?}", making.name))
            });
            Done::Mesh(at, level, meshed)
        }
        Job::World(window) => {
            let world = world_of(making, &window, |at| raw.get(making, at));
            Done::World(window, world)
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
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
        let out = run(&making, &raw, job);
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
    #[cfg(not(target_arch = "wasm32"))]
    done: mpsc::Receiver<Done>,
    #[cfg(not(target_arch = "wasm32"))]
    workers: Vec<std::thread::JoinHandle<()>>,
    /// The tiles read (shared with the threads natively), trimmed once a frame; in a
    /// browser the tiles asked for and not come, and when the failed were last given
    /// another chance.
    raw: Arc<Raw>,
    #[cfg(target_arch = "wasm32")]
    fetch: super::fetch::Fetch,
    #[cfg(target_arch = "wasm32")]
    retried: f64,
    /// In a browser: the solids of the tiles a world holds or is to hold, prepared a tile
    /// a frame (`gm_land::Prepared`), so that a world is made within a frame's budget.
    #[cfg(target_arch = "wasm32")]
    prepared: HashMap<[i32; 2], Arc<Vec<gm_land::Prepared>>>,
    /// In a browser: the tiles asked for again after they failed; when one has come its
    /// neighbours are meshed again.
    #[cfg(target_arch = "wasm32")]
    recovered: Vec<[i32; 2]>,
    /// In a browser: the tiles the world held was made without, as walls (they failed to
    /// come); when one has come the world is made again with it.
    #[cfg(target_arch = "wasm32")]
    lacks: Vec<[i32; 2]>,
    /// The tiles said to be left out as walls, said once each until they are taken in.
    walls_said: HashSet<[i32; 2]>,
    /// What is held, at what level; what is asked and not come; what could not be read.
    held: HashMap<[i32; 2], Level>,
    asked: HashMap<[i32; 2], Level>,
    failed: HashSet<[i32; 2]>,
    /// The tiles the world holds, in the land's order, and whether a new one is asked.
    world_holds: Vec<[i32; 2]>,
    world_asked: bool,
    /// The window of tiles a world could not be made of (its parts refused), not asked
    /// again nor said again until the body's window is another (review RV6, finding 10:
    /// tried and said twice a frame).
    world_refused: Option<Vec<[i32; 2]>>,
    /// The body's place last frame, its speed and heading (smoothed), and where the last
    /// plan was made from.
    last: Option<Vec3>,
    velocity: Vec3,
    planned: Option<(Vec3, Vec3, f64)>,
    pub took: Took,
    pub counts: Counts,
}

#[cfg(not(target_arch = "wasm32"))]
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
        #[cfg_attr(target_arch = "wasm32", allow(clippy::arc_with_non_send_sync))]
        let making = Arc::new(making);
        let (raw, queue) = (Arc::new(Raw::default()), Arc::new(Queue::default()));
        #[cfg(not(target_arch = "wasm32"))]
        let (done, workers) = {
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
            (done, workers)
        };
        Stream {
            making,
            reach,
            queue,
            #[cfg(not(target_arch = "wasm32"))]
            done,
            #[cfg(not(target_arch = "wasm32"))]
            workers,
            raw,
            #[cfg(target_arch = "wasm32")]
            fetch: Default::default(),
            #[cfg(target_arch = "wasm32")]
            retried: 0.0,
            #[cfg(target_arch = "wasm32")]
            prepared: HashMap::new(),
            #[cfg(target_arch = "wasm32")]
            recovered: Vec::new(),
            #[cfg(target_arch = "wasm32")]
            lacks: Vec::new(),
            walls_said: HashSet::new(),
            held: HashMap::new(),
            asked: HashMap::new(),
            failed: HashSet::new(),
            world_holds: Vec::new(),
            world_asked: false,
            world_refused: None,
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

    /// The land's making, shared (a browser's fetch of a piece holds it).
    #[cfg(target_arch = "wasm32")]
    pub(super) fn making_shared(&self) -> Arc<Making> {
        self.making.clone()
    }

    /// A piece that came (in a browser): held by every world made from now on, and the
    /// world about the body made again before the other jobs.
    #[cfg(target_arch = "wasm32")]
    pub(super) fn piece_came(&mut self, piece: gm_land::Piece) {
        self.making
            .pieces
            .lock()
            .expect("the pieces' lock")
            .push(piece);
        if let Some(body) = self.last {
            let window = within(&self.making, body, self.reach.collider + self.reach.margin);
            let mut jobs = self.queue.jobs.lock().expect("the stream's queue");
            jobs.0.push_front(Job::World(window));
            self.world_asked = true;
        }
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
        #[cfg(target_arch = "wasm32")]
        let read = read_kept(making, &self.raw, &window).unwrap_or_default();
        #[cfg(not(target_arch = "wasm32"))]
        let (read, _) = read_all(making, &window);
        let (world, unread) = world_of(making, &window, |at| match read.get(&at) {
            Some(t) => Ok(Some(t.clone())),
            None if making.lists(at) => making
                .land
                .tile(at)
                .map(|r| Some(Arc::new((r.tile, r.data))))
                .map_err(|e| format!("the land {}: {e}", making.name)),
            None => Ok(None),
        })?;
        self.world_holds = self.held_by(window, unread);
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
        by_rows(&mut ask);
        ask.dedup();
        #[cfg(target_arch = "wasm32")]
        let read = read_kept(&self.making, &self.raw, &ask)?;
        // What cannot be read is left out, said once, and not asked again (review RV6,
        // finding 3: one damaged tile failed a start's and an arrival's whole load); a
        // wanted tile that is itself unread is not meshed, a neighbour is as the land's edge.
        #[cfg(not(target_arch = "wasm32"))]
        let read = {
            let (read, unread) = read_all(&self.making, &ask);
            self.unread(unread);
            read
        };
        let making = &self.making;
        self.took.read_ms = began.elapsed().as_secs_f32() * 1000.0;
        let meshing = web_time::Instant::now();
        let mesh = |&(at, level): &([i32; 2], Level)| {
            let around: Vec<&(Tile, TileData)> = (-1..=1)
                .flat_map(|dy| (-1..=1).map(move |dx| [at[0] + dx, at[1] + dy]))
                .filter_map(|n| read.get(&n).map(|t| t.as_ref()))
                .collect();
            making.mesh(at, level == Level::Coarse, &around)
        };
        #[cfg(target_arch = "wasm32")]
        let meshes: Vec<TileMesh> = wanted.iter().filter_map(mesh).collect();
        #[cfg(not(target_arch = "wasm32"))]
        let meshes: Vec<TileMesh> = {
            let threads = std::thread::available_parallelism()
                .map_or(4, |n| n.get())
                .min(16);
            let share = wanted.len().div_ceil(threads).max(1);
            std::thread::scope(|scope| {
                let jobs: Vec<_> = wanted
                    .chunks(share)
                    .map(|chunk| {
                        let mesh = &mesh;
                        scope.spawn(move || chunk.iter().filter_map(mesh).collect::<Vec<_>>())
                    })
                    .collect();
                jobs.into_iter()
                    .flat_map(|j| j.join().expect("a tile's mesh does not panic"))
                    .collect()
            })
        };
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
        // In a browser what has come is handed over, and what failed is given another
        // chance every second (a tile that failed is a wall where it lies until then).
        #[cfg(target_arch = "wasm32")]
        {
            self.fetch.take(&self.making.land);
            let now = super::fetch::now();
            if now - self.retried >= 1.0 {
                self.retried = now;
                let before = self.failed.len();
                let files = &self.making.land;
                let mut retried = Vec::new();
                self.failed.retain(|&at| {
                    let again = files.retry(at);
                    if again {
                        retried.push(at);
                    }
                    !again
                });
                if self.failed.len() < before {
                    self.planned = None;
                    self.recovered.extend(retried);
                }
            }
            // A tile a world was made without as a wall has come: that world holds it no
            // longer, and one is made with it (the recheck of review RV7: dropped at every
            // retry, a world was made at every retry for as long as the tile failed).
            let files = &self.making.land;
            let raw = &self.raw;
            if let Some(k) = self
                .lacks
                .iter()
                .position(|&at| raw.holds(at) || files.came(at))
            {
                let at = self.lacks.swap_remove(k);
                self.world_holds.retain(|h| *h != at);
            }
        }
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
            if self.world_refused.as_ref() != Some(&window) {
                let mut jobs = self.queue.jobs.lock().expect("the stream's queue");
                jobs.0.push_front(Job::World(window));
                self.queue.ready.notify_one();
                self.world_asked = true;
            }
        }

        // An arrival shows what its first frame needs: everything within reach, now. (In a
        // browser nothing can be read now that has not come: the plan asks for it, the
        // nearest first.)
        if arrival && cfg!(not(target_arch = "wasm32")) {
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
            #[cfg(not(target_arch = "wasm32"))]
            let next = self.done.try_recv().ok();
            // In a browser the frame does the first job whose tiles have come.
            #[cfg(target_arch = "wasm32")]
            let next = self.run_ready();
            let Some(done) = next else {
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
                        self.walls_said.remove(&at);
                        // A tile that had failed has come: its neighbours were meshed with
                        // the land's edge on its side, and are meshed again (review RV7,
                        // finding 7: the edge stayed until they were let go).
                        #[cfg(target_arch = "wasm32")]
                        if let Some(k) = self.recovered.iter().position(|r| *r == at) {
                            self.recovered.swap_remove(k);
                            for dy in -1..=1 {
                                for dx in -1..=1 {
                                    let n = [at[0] + dx, at[1] + dy];
                                    if n != at && self.held.remove(&n).is_some() {
                                        self.planned = None;
                                    }
                                }
                            }
                        }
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
                    let window = self.held_by(window, unread);
                    let has = |at: &[i32; 2]| {
                        window
                            .binary_search_by_key(&(at[1], at[0]), |h| (h[1], h[0]))
                            .is_ok()
                    };
                    let inner = within(&self.making, body, self.reach.collider);
                    if inner.iter().all(has) {
                        #[cfg(target_arch = "wasm32")]
                        self.prepared.retain(|at, _| has(at));
                        self.world_holds = window;
                        self.counts.worlds += 1;
                        world = Some(w);
                    }
                }
                Done::World(window, Err(e)) => {
                    self.world_asked = false;
                    if self.world_refused.as_ref() != Some(&window) {
                        log::warn!("{e}");
                        self.world_refused = Some(window);
                    }
                }
                #[cfg(target_arch = "wasm32")]
                Done::Prepared => {}
            }
        }
        #[cfg(target_arch = "wasm32")]
        self.ask_tiles();
        self.raw.trim();
        let spent = began.elapsed().as_secs_f32() * 1000.0;
        if !arrival {
            self.counts.longest_ms = self.counts.longest_ms.max(spent);
        }
        world
    }

    /// The first job of the first few whose tiles have all come (or failed to), done now.
    #[cfg(target_arch = "wasm32")]
    fn run_ready(&mut self) -> Option<Done> {
        let mut jobs = self.queue.jobs.lock().expect("the stream's queue");
        let k = jobs.0.iter().take(LOOK_AHEAD).position(|j| {
            needs(&self.making, j)
                .iter()
                .all(|&t| has(&self.making, &self.raw, t))
        })?;
        // A world waits where it is until each of its tiles' solids is prepared, a tile a
        // job (a world of 29 tiles made at once took 9 to 29 ms in a browser).
        // A tile that failed to come is not prepared (it is left out of the world, a wall,
        // and prepared once it has come; prepared as a tile of no solids it stood without
        // them in every later world: review RV7, finding 3).
        if let Job::World(window) = &jobs.0[k]
            && let Some(&at) = window
                .iter()
                .find(|at| !self.prepared.contains_key(*at) && !self.making.land.failing(**at))
        {
            drop(jobs);
            let began = web_time::Instant::now();
            // One that fails its check as it is read is failing from here on, and skipped.
            let Ok(Some(t)) = self.raw.get(&self.making, at) else {
                return Some(Done::Prepared);
            };
            let solids =
                t.1.solids
                    .iter()
                    .filter_map(|s| gm_land::Prepared::of(s.clone()).ok())
                    .collect();
            self.prepared.insert(at, Arc::new(solids));
            let ms = began.elapsed().as_secs_f32() * 1000.0;
            self.counts.mesh_ms_max = self.counts.mesh_ms_max.max(ms);
            return Some(Done::Prepared);
        }
        let job = jobs.0.remove(k)?;
        drop(jobs);
        let began = web_time::Instant::now();
        let world = matches!(job, Job::World(_));
        let done = match job {
            Job::World(window) => {
                let made = world_prepared(&self.making, &window, &self.raw, &self.prepared);
                Done::World(window, made)
            }
            job => run(&self.making, &self.raw, job),
        };
        let ms = began.elapsed().as_secs_f32() * 1000.0;
        let c = &mut self.counts;
        if world {
            c.world_ms_max = c.world_ms_max.max(ms);
        } else {
            c.mesh_ms_max = c.mesh_ms_max.max(ms);
            c.mesh_ms_sum += ms;
            c.meshes += 1;
        }
        Some(done)
    }

    /// The tiles the first few jobs read and that have not come, asked for in their order
    /// while there is room.
    #[cfg(target_arch = "wasm32")]
    fn ask_tiles(&mut self) {
        let jobs = self.queue.jobs.lock().expect("the stream's queue");
        let files = &self.making.land;
        for job in jobs.0.iter().take(LOOK_AHEAD) {
            for t in needs(&self.making, job) {
                if !self.fetch.room() {
                    return;
                }
                if has(&self.making, &self.raw, t) || self.fetch.flying(t) || files.failing(t) {
                    continue;
                }
                self.fetch.ask(files, t);
            }
        }
    }

    /// Whether the world held holds the tiles about `body` (those within a quarter of an
    /// arrival's distance: what `world_about` asks).
    #[cfg(target_arch = "wasm32")]
    pub fn holds_about(&self, body: Vec3) -> bool {
        // (A tile failing within it is a wall of the client's alone, which the zone has
        // not: the body waits until it comes, review RV10, finding 4.)
        within(&self.making, body, ARRIVAL as f64 / 4.0)
            .iter()
            .all(|&at| {
                self.world_holds
                    .binary_search_by_key(&(at[1], at[0]), |h| (h[1], h[0]))
                    .is_ok()
                    && !self.making.land.failing(at)
                    && !self.lacks.contains(&at)
            })
    }

    /// Whether a tile within the world's reach of `body` failed to come and waits to be
    /// asked again (the page says the land ahead is still coming).
    #[cfg(target_arch = "wasm32")]
    pub fn failing_near(&self, body: Vec3) -> bool {
        // (Failing, or asked again and not come: a wall the world was made with.)
        within(&self.making, body, self.reach.collider)
            .iter()
            .any(|&at| self.making.land.failing(at) || self.lacks.contains(&at))
    }

    /// The jobs asked for and not done.
    #[cfg(target_arch = "wasm32")]
    pub fn waiting(&self) -> usize {
        self.queue.jobs.lock().map_or(0, |j| j.0.len())
    }

    /// The tiles that could not be read (left out of the world, not meshed).
    #[cfg(test)]
    pub fn failed_tiles(&self) -> &std::collections::HashSet<[i32; 2]> {
        &self.failed
    }

    /// What a world made of `window` without the tiles `unread` holds (review RV7): every
    /// tile of the window but those that may yet come, which are not held, so that a new
    /// world is asked and made once they have come. A tile that cannot be read (a damaged
    /// file; in a browser one that failed to come) is held as the wall it is, said once,
    /// until it is asked for again.
    fn held_by(&mut self, mut window: Vec<[i32; 2]>, unread: Unread) -> Vec<[i32; 2]> {
        #[cfg(target_arch = "wasm32")]
        let walls = |at: [i32; 2]| self.making.land.failing(at);
        #[cfg(not(target_arch = "wasm32"))]
        let walls = |_: [i32; 2]| true;
        // A tile the world was made without has no solids prepared: they are prepared
        // again, from the tile, for the world made once it has come (review RV7: the
        // nothing prepared for it while it failed stood for its solids for good).
        #[cfg(target_arch = "wasm32")]
        for (at, _) in &unread {
            self.prepared.remove(at);
        }
        let (walls, coming) = split_unread(unread, walls);
        window.retain(|at| !coming.contains(at));
        #[cfg(target_arch = "wasm32")]
        for (at, _) in &walls {
            if !self.lacks.contains(at) {
                self.lacks.push(*at);
            }
        }
        self.unread(walls);
        window
    }

    /// Tiles a world was made without, said once each; not asked to be meshed again.
    fn unread(&mut self, unread: Vec<([i32; 2], String)>) {
        for (at, e) in unread {
            self.failed.insert(at);
            if self.walls_said.insert(at) {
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
        // In a browser the world is never made whole on the frame (9 to 29 ms): it is
        // asked for before every other job and made of solids prepared a tile a job (the
        // recheck of review RV7: a tile that came beside the body made it at once).
        #[cfg(target_arch = "wasm32")]
        {
            let window = within(&self.making, body, self.reach.collider + self.reach.margin);
            if !self.world_asked && self.world_refused.as_ref() != Some(&window) {
                let mut jobs = self.queue.jobs.lock().expect("the stream's queue");
                jobs.0.push_front(Job::World(window));
                self.world_asked = true;
            }
            None
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            // A window refused once is not tried again until the body's is another.
            let window = within(&self.making, body, self.reach.collider + self.reach.margin);
            if self.world_refused.as_ref() == Some(&window) {
                return None;
            }
            match self.collider_about(body) {
                Ok(w) => Some(w),
                Err(e) => {
                    log::warn!("{e}");
                    self.world_refused = Some(window);
                    None
                }
            }
        }
    }

    /// What is held is let go or coarsened where it is past what is kept, no more than
    /// `COARSEN_A_FRAME` coarsened; what is wanted and neither held nor asked is asked
    /// for, the nearest to the body or to where it is heading first, in place of what was
    /// asked and not begun. Whether nothing was left to coarsen.
    fn plan(&mut self, shown: &mut impl Shown, body: Vec3, ahead: Vec3) -> bool {
        let side = self.making.land.manifest.side as f64;
        let mut asks: Vec<(f64, [i32; 2], Level)> = Vec::new();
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
                asks.push((d, at, want));
            }
        }
        nearest_first(&mut asks);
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
        for (_, at, want) in asks {
            if self.asked.get(&at).is_some_and(|&a| a >= want) {
                continue;
            }
            self.asked.insert(at, want);
            kept.push_back(Job::Mesh(at, want));
        }
        jobs.0 = kept;
        // In a browser the bytes of tiles no job reads any longer are let go.
        #[cfg(target_arch = "wasm32")]
        {
            let read: HashSet<[i32; 2]> =
                jobs.0.iter().flat_map(|j| needs(&self.making, j)).collect();
            self.making.land.keep_came(|at| read.contains(&at));
        }
        drop(jobs);
        self.queue.ready.notify_all();
        done
    }
}

/// The tiles `ask` (those the land lists) read on every thread, by their place.
/// The tiles `ask` read in a browser, kept for the jobs after (what failed to come is left
/// out: a wall where it lies, asked for again later).
#[cfg(target_arch = "wasm32")]
fn read_kept(
    making: &Making,
    raw: &Raw,
    ask: &[[i32; 2]],
) -> Result<HashMap<[i32; 2], RawTile>, String> {
    Ok(ask
        .iter()
        .filter_map(|&at| raw.get(making, at).ok().flatten().map(|t| (at, t)))
        .collect())
}

/// The tiles `ask` (those the land lists) read on every thread, by their place, and those
/// that could not be read with why.
#[cfg(not(target_arch = "wasm32"))]
fn read_all(making: &Making, ask: &[[i32; 2]]) -> (HashMap<[i32; 2], RawTile>, Unread) {
    let ask: Vec<[i32; 2]> = ask.iter().copied().filter(|&at| making.lists(at)).collect();
    let threads = std::thread::available_parallelism()
        .map_or(4, |n| n.get())
        .min(16);
    let share = ask.len().div_ceil(threads).max(1);
    let read: Vec<Vec<Readout>> = std::thread::scope(|scope| {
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
                                .map_err(|e| (at, format!("the land {}: {e}", making.name)))
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        jobs.into_iter()
            .map(|j| j.join().expect("a tile's reader does not panic"))
            .collect()
    });
    let (mut kept, mut unread) = (HashMap::new(), Vec::new());
    for r in read.into_iter().flatten() {
        match r {
            Ok(t) => {
                kept.insert(t.0.at(), t);
            }
            Err(e) => unread.push(e),
        }
    }
    (kept, unread)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Review RV7: a job never lets a kept tile go. Reading a tile that is not kept kept it
    /// beside the others and let the one read longest ago go, so a world's job that read
    /// the tiles that had come pushed out kept tiles of its own window, and in a browser,
    /// where a tile let go is a tile not there, walled them off. Now the kept tiles grow
    /// within a frame and are trimmed once a frame, the oldest first.
    #[test]
    fn a_job_keeps_every_tile_it_has_and_the_frame_trims_the_oldest() {
        let (dir, land, _) = super::super::tests::rv5_strip("rv7-trim", RAW_KEPT as i32 + 40);
        let (raw, making) = (&land.stream.raw, land.stream.making());
        let kept = |raw: &Raw| raw.kept.lock().unwrap().0.len();
        for c in 0..RAW_KEPT as i32 {
            raw.get(making, [c, 0]).unwrap().unwrap();
        }
        raw.trim();
        assert_eq!(kept(raw), RAW_KEPT);
        // A job reads twenty tiles that are not kept: every kept tile stays.
        for c in RAW_KEPT as i32..RAW_KEPT as i32 + 20 {
            raw.get(making, [c, 0]).unwrap().unwrap();
        }
        assert_eq!(kept(raw), RAW_KEPT + 20, "a job let kept tiles go");
        // The frame trims to the kept number: the twenty read longest ago go.
        raw.trim();
        assert_eq!(kept(raw), RAW_KEPT);
        let held = raw.kept.lock().unwrap();
        assert!((0..20).all(|c| !held.0.contains_key(&[c, 0])));
        assert!((20..RAW_KEPT as i32 + 20).all(|c| held.0.contains_key(&[c, 0])));
        drop(held);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Review RV7: a world made without a tile that may yet come does not hold it, so that
    /// a new world is asked and made once it has come; a tile that cannot be read is held
    /// as the wall it is.
    #[test]
    fn a_world_holds_no_tile_it_was_made_without_that_may_yet_come() {
        let unread: Unread = vec![
            ([1, 0], "it has not come yet".into()),
            ([2, 0], "it failed to come".into()),
        ];
        let (walls, coming) = split_unread(unread, |at| at == [2, 0]);
        assert_eq!(coming, vec![[1, 0]]);
        assert_eq!(walls.iter().map(|w| w.0).collect::<Vec<_>>(), vec![[2, 0]]);
        let (dir, mut land, _) = super::super::tests::rv5_strip("rv7-held", 8);
        let held = land.stream.held_by(
            vec![[0, 0], [1, 0], [2, 0], [3, 0]],
            vec![([1, 0], "damaged".into())],
        );
        let _ = std::fs::remove_dir_all(&dir);
        // Natively a tile that cannot be read is a damaged file: a wall, held.
        assert_eq!(held, vec![[0, 0], [1, 0], [2, 0], [3, 0]]);
        assert!(land.stream.failed.contains(&[1, 0]));
    }

    /// Review RV6, finding 10: a world that cannot be made of a window (its parts refused:
    /// here a piece given twice) is tried and said once, not at every frame, until the
    /// body's window is another.
    #[test]
    fn a_world_refused_is_tried_once_until_the_window_is_another() {
        let (dir, mut land) = super::super::tests::land_with_the_gate("rv6-refused");
        {
            let mut pieces = land.stream.making.pieces.lock().unwrap();
            let again = pieces[0].clone();
            pieces.push(again);
        }
        land.stream.world_holds.clear();
        let body = Vec3::new(4096.0, 4096.0, 1200.0);
        let worlds = land.stream.counts.worlds;
        assert!(land.stream.world_about(body).is_none());
        let refused = land.stream.world_refused.clone();
        assert!(refused.is_some(), "the refused window is remembered");
        // Asked again for the same window: not tried (nothing changes, nothing said).
        assert!(land.stream.world_about(body).is_none());
        assert_eq!(land.stream.world_refused, refused);
        assert_eq!(land.stream.counts.worlds, worlds);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
