//! The land's grid in tiles (docs/WORLD.md 7).
//!
//! A tile of the grid is a tile of the land: `cells` by `cells` cells of [`CELL`] units (at
//! most 256 a side, 65,536 cells), its south-west corner at its column and row times its side.
//! Its nodes are found by the whole map's flood with the whole map's rules (the lift, the
//! sweep, the settle, the drops, two floors a cell: the same functions), bounded by the tile:
//! a link that leaves the tile is kept as an **exit**, with the height of the floor it lands
//! on beyond the edge, and a way crosses it where the neighbouring tile has a node on that
//! floor (the flood on each side says the edge can be crossed).
//!
//! A tile's flood is seeded, in this order, at the places that stand in it, at the ground of
//! every one of its cells, and at its **entries**: the floors of it that its neighbours'
//! floods lead onto and its own did not find (the part of a platform whose stairs are in the
//! next tile). The first two are the world's and the tile's alone, so every node found from
//! them is the same, to the bit, whichever tiles were built before; an entry adds only what
//! nothing in the tile leads to. The store remembers every entry it has seen and rebuilds a
//! held tile that a new one reaches, so once the tiles around a floor have been built, every
//! build of its tile has it, and a tile built before its neighbour and one built after it make
//! the same joins.
//!
//! One store a process ([`Tiles`]) builds a tile when it is first asked for, shares it with
//! every mind (an `Arc`), and drops it when nothing but the store holds it
//! ([`Tiles::drop_unused`]); a [`Hold`] keeps the tiles around a post or a body.
//!
//! A build can also be a job ([`Tiles::job`], [`TileJob::run`], [`Tiles::take`]): a copy of
//! what it reads, built anywhere, taken into the store later; what is taken in is what
//! [`Tiles::get`] would have built when the job was made (docs/WORLD.md 7, "As built: tiles
//! built off the tick's thread"). The thread that runs it is its user's: this crate is in the
//! browser's build, which has none.

use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, Weak};

use glam::{Vec2, Vec3};
use gm_core::trace::{CollisionWorld, Hull};

use crate::{
    CELL, DIRS, LAYER, MAX_EXPANSIONS, NONE, Search, cell_of, centre, estimate, lift, seed_node,
    step_to,
};

/// A link's target among the floors of the neighbouring cell (in rising order), or none, or
/// out of the tile ([`NavTile::exits`]).
const NO_LINK: u8 = u8::MAX;
const EXIT: u8 = u8::MAX - 1;
/// The most cells a tile has a side: a cell's index in its tile is a `u16`.
pub const MAX_TILE_CELLS: u32 = 256;
/// The most nodes a tile's flood makes, as floors a cell on average: four floors over every
/// cell of a tile is more than any land stacks.
const FLOORS_A_CELL: usize = 4;
/// How high a body's origin stands over its feet: a cell's ground is sought at this over it.
const STAND: f32 = -Hull::Player.mins().z;

/// A node of the tiles: which tile, and which of its nodes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Node {
    pub tile: [i32; 2],
    pub index: u32,
}

/// A link that leaves its tile: from which node, in which direction ([`DIRS`]), onto the
/// floor of what height beyond the edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Exit {
    pub node: u32,
    pub dir: u8,
    pub z: f32,
}

/// One tile of the grid, as its flood found it.
#[derive(Clone, Debug)]
pub struct NavTile {
    at: [i32; 2],
    cells: u32,
    /// Each cell's first node, row by row from the south-west, and one past the last: a
    /// cell's floors are `first[c]..first[c + 1]`, in rising order.
    first: Vec<u32>,
    /// Each node's height (its hull origin's); its x and y are its cell's centre.
    z: Vec<f32>,
    /// Each node's cell, its index in the tile.
    cell: Vec<u16>,
    /// Each node's links by direction: the floor of the neighbouring cell it leads to, `EXIT`
    /// across the tile's edge, or `NO_LINK`.
    links: Vec<[u8; 8]>,
    /// Bit `i`: link `i` is a drop (one way down).
    drops: Vec<u8>,
    /// The links that leave the tile, by node and direction.
    exits: Vec<Exit>,
    /// The flood stopped at its cap with floor left to look at.
    cut: bool,
    /// How many seeds the flood was given and how many of them made a node of their own.
    seeds: (u32, u32),
    /// The nodes found from the tile's entries (the last ones the flood found).
    entered: u32,
    /// Bit `k`: node `k` stands on a road's ground ([`Land::roads`]); empty on a land with
    /// none.
    road: Vec<u8>,
}

/// What tiles are built from: the world a body walks in, the ground's height under a point
/// (every cell of a tile is sought there for a floor), the places known to be stood on
/// (spawns, posts), which seed the tiles they are in, and where the ground is a road's.
#[derive(Clone, Copy)]
pub struct Land<'a> {
    pub world: &'a dyn CollisionWorld,
    pub ground: &'a dyn Fn(f32, f32) -> Option<f32>,
    pub places: &'a [Vec3],
    /// Whether the ground at a point is of a road's kind ([`ROAD_KINDS`]): a way pays
    /// [`ROAD_COST`] of a step between two nodes on such ground. `None`: the land has no roads
    /// (a test's land), and every step costs its length.
    pub roads: Option<&'a dyn Fn(f32, f32) -> bool>,
}

/// The ground's kinds that are a road's, by their key in the land's palette (docs/WORLD.md 7,
/// "Roads"): the ways' formations and their shoulders, the City's streets and lanes, and the
/// valley's gravel walks.
pub const ROAD_KINDS: [&str; 5] = ["bo_road", "bo_verge", "bo_paving", "bo_lane", "bo_gravel"];

/// What a step between two nodes on a road's ground costs, of its length: a long way keeps to
/// a road where one goes its way (docs/WORLD.md 7, "Roads", measured on the designer's walk
/// and a hundred ways of the pair).
pub const ROAD_COST: f32 = 0.5;

/// A link while a tile is flooded.
#[derive(Clone, Copy)]
enum Link {
    None,
    In(u32),
    Out(f32),
}

/// A tile's flood in the making: nodes in the order they are found.
struct Flood {
    c0: i32,
    r0: i32,
    n: i32,
    cap: usize,
    cut: bool,
    /// Each cell's oldest node and newest node; each node's next newer in its cell.
    oldest: Vec<u32>,
    newest: Vec<u32>,
    newer: Vec<u32>,
    pos: Vec<Vec3>,
    links: Vec<[Link; 8]>,
    drops: Vec<u8>,
    queue: VecDeque<u32>,
}

impl Flood {
    fn inside(&self, c: (i32, i32)) -> bool {
        c.0 >= self.c0 && c.0 < self.c0 + self.n && c.1 >= self.r0 && c.1 < self.r0 + self.n
    }

    fn local(&self, c: (i32, i32)) -> usize {
        ((c.1 - self.r0) * self.n + (c.0 - self.c0)) as usize
    }

    /// The node of `cell` whose floor is within a layer of `z`, the oldest first, as the whole
    /// map's grid finds it.
    fn find(&self, cell: (i32, i32), z: f32) -> Option<u32> {
        let mut k = self.oldest[self.local(cell)];
        while k != NONE {
            if (self.pos[k as usize].z - z).abs() < LAYER {
                return Some(k);
            }
            k = self.newer[k as usize];
        }
        None
    }

    fn add(&mut self, cell: (i32, i32), pos: Vec3) -> u32 {
        let id = self.pos.len() as u32;
        let c = self.local(cell);
        self.pos.push(pos);
        self.links.push([Link::None; 8]);
        self.drops.push(0);
        self.newer.push(NONE);
        match self.newest[c] {
            NONE => self.oldest[c] = id,
            last => self.newer[last as usize] = id,
        }
        self.newest[c] = id;
        self.queue.push_back(id);
        id
    }

    /// A seed's first node, if it is in the tile and on a floor not yet found. (A seed on a
    /// floor found already is passed over before any trace.)
    fn seed(&mut self, world: &dyn CollisionWorld, seed: Vec3) -> bool {
        let c = cell_of(seed);
        if self.inside(c) && self.find(c, seed.z).is_some() {
            return false;
        }
        match seed_node(world, seed) {
            Some((cell, pos)) if self.inside(cell) && self.find(cell, pos.z).is_none() => {
                self.add(cell, pos);
                true
            }
            _ => false,
        }
    }

    /// Flood from everything queued, by the whole map's rules, keeping to the tile.
    fn run(&mut self, world: &dyn CollisionWorld) {
        while let Some(id) = self.queue.pop_front() {
            if self.pos.len() >= self.cap {
                self.cut = true;
                self.queue.clear();
                return;
            }
            let a = self.pos[id as usize];
            let cell = cell_of(a);
            let lifted = lift(world, a);
            for (i, d) in DIRS.iter().enumerate() {
                let to = (cell.0 + d.0, cell.1 + d.1);
                let Some((b, drop)) = step_to(world, a, lifted, to) else {
                    continue;
                };
                let link = if self.inside(to) {
                    Link::In(match self.find(to, b.z) {
                        Some(n) => n,
                        None => self.add(to, b),
                    })
                } else {
                    Link::Out(b.z)
                };
                self.links[id as usize][i] = link;
                if drop {
                    self.drops[id as usize] |= 1 << i;
                }
            }
        }
    }
}

impl NavTile {
    /// Flood the tile at `at`, `cells` a side: from the places in it, then the ground of every
    /// one of its cells, then `entries` (floors of it that neighbouring tiles' floods lead
    /// onto).
    pub fn build(land: &Land, at: [i32; 2], cells: u32, entries: &[Vec3]) -> NavTile {
        let n = cells as i32;
        let count = (cells * cells) as usize;
        let mut f = Flood {
            c0: at[0] * n,
            r0: at[1] * n,
            n,
            cap: count * FLOORS_A_CELL,
            cut: false,
            oldest: vec![NONE; count],
            newest: vec![NONE; count],
            newer: Vec::new(),
            pos: Vec::new(),
            links: Vec::new(),
            drops: Vec::new(),
            queue: VecDeque::new(),
        };
        let mut seeds = (0u32, 0u32);
        for &p in land.places {
            if f.inside(cell_of(p)) {
                seeds.0 += 1;
                seeds.1 += u32::from(f.seed(land.world, p));
            }
        }
        f.run(land.world);
        // Then every cell's ground not yet on a floor: what no place leads to is still floor.
        for j in 0..n {
            for i in 0..n {
                let c = (f.c0 + i, f.r0 + j);
                let xy = centre(c);
                let Some(g) = (land.ground)(xy.x, xy.y) else {
                    continue;
                };
                let at = Vec3::new(xy.x, xy.y, g + STAND);
                if f.find(c, at.z).is_some() || f.cut {
                    continue;
                }
                seeds.0 += 1;
                if f.seed(land.world, at) {
                    seeds.1 += 1;
                    f.run(land.world);
                }
            }
        }
        // Last what only the neighbours lead to.
        let before = f.pos.len();
        for &p in entries {
            seeds.0 += 1;
            if f.seed(land.world, p) {
                seeds.1 += 1;
                f.run(land.world);
            }
        }
        let entered = (f.pos.len() - before) as u32;
        let mut tile = NavTile::pack(at, cells, f, seeds);
        tile.entered = entered;
        if let Some(on) = land.roads {
            // A node on the ground (not a roof, a bridge or a piece's floor over it) whose
            // ground is a road's.
            let mut road = vec![0u8; tile.len().div_ceil(8)];
            for k in 0..tile.len() as u32 {
                let p = tile.pos(k);
                let grounded =
                    (land.ground)(p.x, p.y).is_some_and(|g| (p.z - (g + STAND)).abs() < LAYER);
                if grounded && on(p.x, p.y) {
                    road[k as usize / 8] |= 1 << (k % 8);
                }
            }
            tile.road = road;
        }
        tile
    }

    /// The flood's nodes in the tile's order: by cell, row by row, and by height in a cell.
    fn pack(at: [i32; 2], cells: u32, f: Flood, seeds: (u32, u32)) -> NavTile {
        let count = f.pos.len();
        let local: Vec<usize> = f.pos.iter().map(|p| f.local(cell_of(*p))).collect();
        let mut order: Vec<u32> = (0..count as u32).collect();
        order.sort_by(|&a, &b| {
            let (a, b) = (a as usize, b as usize);
            local[a]
                .cmp(&local[b])
                .then(f.pos[a].z.total_cmp(&f.pos[b].z))
        });
        let mut new_of = vec![0u32; count];
        for (k, &o) in order.iter().enumerate() {
            new_of[o as usize] = k as u32;
        }
        let cells_n = (cells * cells) as usize;
        let mut first = vec![0u32; cells_n + 1];
        for &c in &local {
            first[c + 1] += 1;
        }
        for c in 0..cells_n {
            first[c + 1] += first[c];
        }
        let mut tile = NavTile {
            at,
            cells,
            first,
            z: Vec::with_capacity(count),
            cell: Vec::with_capacity(count),
            links: Vec::with_capacity(count),
            drops: Vec::with_capacity(count),
            exits: Vec::new(),
            cut: f.cut,
            seeds,
            entered: 0,
            road: Vec::new(),
        };
        for (k, &o) in order.iter().enumerate() {
            let o = o as usize;
            tile.z.push(f.pos[o].z);
            tile.cell.push(local[o] as u16);
            tile.drops.push(f.drops[o]);
            let mut links = [NO_LINK; 8];
            for (d, link) in f.links[o].iter().enumerate() {
                links[d] = match *link {
                    Link::None => NO_LINK,
                    Link::In(m) => {
                        let m = m as usize;
                        let floor = new_of[m] - tile.first[local[m]];
                        if floor >= u32::from(EXIT) {
                            // More floors over one cell than a link can name: the flood is cut.
                            tile.cut = true;
                            NO_LINK
                        } else {
                            floor as u8
                        }
                    }
                    Link::Out(z) => {
                        tile.exits.push(Exit {
                            node: k as u32,
                            dir: d as u8,
                            z,
                        });
                        EXIT
                    }
                };
            }
            tile.links.push(links);
        }
        tile
    }

    /// Whether `other` is this tile to the byte: every node, height (to the bit), link, drop,
    /// exit, road mark and count.
    pub fn identical(&self, other: &NavTile) -> bool {
        let bits = |v: &[f32]| v.iter().map(|z| z.to_bits()).collect::<Vec<u32>>();
        let exits = |t: &NavTile| {
            t.exits
                .iter()
                .map(|e| (e.node, e.dir, e.z.to_bits()))
                .collect::<Vec<_>>()
        };
        self.at == other.at
            && self.cells == other.cells
            && self.first == other.first
            && bits(&self.z) == bits(&other.z)
            && self.cell == other.cell
            && self.links == other.links
            && self.drops == other.drops
            && exits(self) == exits(other)
            && self.cut == other.cut
            && self.seeds == other.seeds
            && self.entered == other.entered
            && self.road == other.road
    }

    /// Whether node `k` stands on a road's ground.
    pub fn is_road(&self, k: u32) -> bool {
        self.road
            .get(k as usize / 8)
            .is_some_and(|b| b & (1 << (k % 8)) != 0)
    }

    pub fn at(&self) -> [i32; 2] {
        self.at
    }

    pub fn len(&self) -> usize {
        self.z.len()
    }

    pub fn is_empty(&self) -> bool {
        self.z.is_empty()
    }

    /// Whether the flood stopped at its cap with floor left to look at.
    pub fn cut(&self) -> bool {
        self.cut
    }

    /// How many seeds the flood was given (its places, every cell's ground not yet on a
    /// floor, its entries) and how many of them made a node of their own.
    pub fn seeds(&self) -> (u32, u32) {
        self.seeds
    }

    /// How many of its nodes the tile has from its entries alone: floors reached only through
    /// a neighbour.
    pub fn entered(&self) -> u32 {
        self.entered
    }

    /// The links that leave the tile.
    pub fn exits(&self) -> &[Exit] {
        &self.exits
    }

    /// The bytes the tile holds.
    pub fn bytes(&self) -> usize {
        std::mem::size_of::<NavTile>()
            + self.first.capacity() * 4
            + self.z.capacity() * 4
            + self.cell.capacity() * 2
            + self.links.capacity() * 8
            + self.drops.capacity()
            + self.exits.capacity() * std::mem::size_of::<Exit>()
            + self.road.capacity()
    }

    /// The global cell of node `k`.
    pub fn cell_of(&self, k: u32) -> (i32, i32) {
        let c = i32::from(self.cell[k as usize]);
        let n = self.cells as i32;
        (self.at[0] * n + c % n, self.at[1] * n + c / n)
    }

    /// Where node `k` stands: its hull origin over its cell's centre.
    pub fn pos(&self, k: u32) -> Vec3 {
        let xy = centre(self.cell_of(k));
        Vec3::new(xy.x, xy.y, self.z[k as usize])
    }

    /// The tile's cell index of a global cell in it.
    fn local(&self, c: (i32, i32)) -> Option<usize> {
        let n = self.cells as i32;
        let (i, j) = (c.0 - self.at[0] * n, c.1 - self.at[1] * n);
        ((0..n).contains(&i) && (0..n).contains(&j)).then_some((j * n + i) as usize)
    }

    /// The floors of a global cell in the tile.
    fn floors(&self, c: (i32, i32)) -> std::ops::Range<u32> {
        match self.local(c) {
            Some(l) if !self.first.is_empty() => self.first[l]..self.first[l + 1],
            _ => 0..0,
        }
    }

    /// A tile nobody holds, read by a store that does not build ([`Tiles::set_builds`]):
    /// no floor, no link, no exit.
    fn unheld(at: [i32; 2], cells: u32) -> NavTile {
        NavTile {
            at,
            cells,
            first: Vec::new(),
            z: Vec::new(),
            cell: Vec::new(),
            links: Vec::new(),
            drops: Vec::new(),
            exits: Vec::new(),
            cut: false,
            seeds: (0, 0),
            entered: 0,
            road: Vec::new(),
        }
    }

    /// The node of global cell `c` whose floor is within a layer of `z`, the lowest first.
    pub fn find(&self, c: (i32, i32), z: f32) -> Option<u32> {
        self.floors(c)
            .find(|&k| (self.z[k as usize] - z).abs() < LAYER)
    }

    /// Node `k`'s link in direction `d`: within the tile (`Ok`, with whether it is a drop),
    /// out of it onto a floor of height `z` (`Err(z)`), or none.
    pub(crate) fn link(&self, k: u32, d: usize) -> Option<Result<(u32, bool), f32>> {
        let drop = self.drops[k as usize] & (1 << d) != 0;
        match self.links[k as usize][d] {
            NO_LINK => None,
            EXIT => {
                let at = self
                    .exits
                    .binary_search_by(|e| (e.node, e.dir).cmp(&(k, d as u8)))
                    .expect("an exit of every EXIT link");
                Some(Err(self.exits[at].z))
            }
            floor => {
                let (ci, cj) = self.cell_of(k);
                let to = (ci + DIRS[d].0, cj + DIRS[d].1);
                let l = self.local(to).expect("a link within the tile");
                Some(Ok((self.first[l] + u32::from(floor), drop)))
            }
        }
    }

    /// Whether node `k`'s link `d` is a drop.
    fn is_drop(&self, k: u32, d: usize) -> bool {
        self.drops[k as usize] & (1 << d) != 0
    }

    /// Where exit `e` lands: the global cell beyond the edge, and the floor's point there.
    pub fn landing(&self, e: &Exit) -> ((i32, i32), Vec3) {
        let (ci, cj) = self.cell_of(e.node);
        let d = DIRS[e.dir as usize];
        let to = (ci + d.0, cj + d.1);
        let xy = centre(to);
        (to, Vec3::new(xy.x, xy.y, e.z))
    }

    /// Where the exits of this tile into the tile at `to` land.
    pub fn exits_into(&self, to: [i32; 2]) -> impl Iterator<Item = Vec3> + '_ {
        let n = self.cells as i32;
        self.exits
            .iter()
            .map(|e| self.landing(e))
            .filter(move |(c, _)| [c.0.div_euclid(n), c.1.div_euclid(n)] == to)
            .map(|(_, p)| p)
    }

    /// The exits of this tile into `other` that it has no floor for: `other`'s flood never
    /// found the floor beyond the edge.
    pub fn dangling(&self, other: &NavTile) -> Vec<Vec3> {
        self.exits
            .iter()
            .map(|e| self.landing(e))
            .filter(|(to, p)| other.local(*to).is_some() && other.find(*to, p.z).is_none())
            .map(|(_, p)| p)
            .collect()
    }
}

/// Why a store of tiles cannot be made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TilesError {
    /// A tile's side is not a whole number of cells, of at most [`MAX_TILE_CELLS`].
    Side(u32),
}

impl std::fmt::Display for TilesError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TilesError::Side(side) => write!(
                f,
                "A tile of the grid is a whole number of {CELL}-unit cells a side, of at most \
                 {MAX_TILE_CELLS}: {side} units is not."
            ),
        }
    }
}

impl std::error::Error for TilesError {}

/// The tiles of one process: built when first asked for, shared by every mind in it, dropped
/// when nothing but the store holds them.
#[derive(Debug)]
pub struct Tiles {
    cells: u32,
    state: Mutex<State>,
    /// Whether a tile asked for and not held is built ([`Tiles::set_builds`]).
    builds: AtomicBool,
}

#[derive(Debug, Default)]
struct State {
    held: HashMap<[i32; 2], Arc<NavTile>>,
    /// Each tile's entries: floors of it that a neighbour's flood leads onto and that its own
    /// ground may not (a floor off the ground, or one its flood was seen to miss). Kept when
    /// the tiles are dropped, so that every later build of the tile has them. Shared with a
    /// job made of the store ([`Tiles::job`]), and copied when written while one has it.
    entries: Arc<Entries>,
    /// The earlier builds of a tile built again for an entry: a hold that took the tile before
    /// keeps that build, and the tile counts as held while it does ([`Tiles::drop_idle`]).
    superseded: HashMap<[i32; 2], Vec<Weak<NavTile>>>,
    /// How many calls of [`Tiles::drop_idle`] in a row found a tile held by nobody.
    idle: HashMap<[i32; 2], u32>,
    stats: Stats,
}

/// What a store has done since it was made.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    /// Tiles built, the rebuilds for a new entry among them.
    pub built: usize,
    pub rebuilt: usize,
    /// Tiles dropped.
    pub dropped: usize,
    /// The most bytes of tiles held at once.
    pub peak_bytes: usize,
    /// Tiles asked for while the store did not build, and read as without a floor.
    pub unheld: usize,
}

/// Each tile's entries, by tile.
type Entries = HashMap<[i32; 2], Vec<Vec3>>;

impl State {
    /// `tile` held at its place; an earlier build there is kept as superseded while a hold has
    /// it.
    fn replace(&mut self, tile: Arc<NavTile>) {
        let k = tile.at;
        if let Some(earlier) = self.held.insert(k, tile) {
            self.superseded
                .entry(k)
                .or_default()
                .push(Arc::downgrade(&earlier));
        }
    }

    /// The most bytes held at once, with what is held now.
    fn note_peak(&mut self) {
        let bytes: usize = self.held.values().map(|t| t.bytes()).sum();
        self.stats.peak_bytes = self.stats.peak_bytes.max(bytes);
    }
}

/// The eight tiles around a tile.
fn around(at: [i32; 2]) -> impl Iterator<Item = [i32; 2]> {
    DIRS.iter().map(move |d| [at[0] + d.0, at[1] + d.1])
}

/// What a build of `k` is seeded with besides its places and its ground: what its neighbours'
/// floods lead onto in it, the entries remembered and every exit of a held neighbour into it
/// (passed over at once where its own flood found the floor already).
fn entries_for(
    held: &HashMap<[i32; 2], Arc<NavTile>>,
    entries: &Entries,
    k: [i32; 2],
) -> Vec<Vec3> {
    let mut e = entries.get(&k).cloned().unwrap_or_default();
    for nb in around(k) {
        if let Some(t) = held.get(&nb) {
            e.extend(t.exits_into(k));
        }
    }
    e
}

/// What `tile`, just held, shows its neighbours: where it leads onto a floor a neighbour lacks
/// or may lack, the neighbour's new entries. The neighbours that gained one, in order, and
/// whether each is held (a held one is built again with them).
fn learn(
    held: &HashMap<[i32; 2], Arc<NavTile>>,
    entries: &mut Entries,
    ground: &dyn Fn(f32, f32) -> Option<f32>,
    tile: &NavTile,
) -> Vec<([i32; 2], bool)> {
    let mut gained = Vec::new();
    for nb in around(tile.at) {
        let fresh: Vec<Vec3> = match held.get(&nb) {
            Some(u) => tile.dangling(u),
            None => tile
                .exits_into(nb)
                .filter(|p| ground(p.x, p.y).is_none_or(|g| (p.z - (g + STAND)).abs() >= LAYER))
                .collect(),
        };
        let known = entries.entry(nb).or_default();
        let fresh: Vec<Vec3> = fresh.into_iter().filter(|p| !known.contains(p)).collect();
        if fresh.is_empty() {
            continue;
        }
        known.extend(fresh);
        gained.push((nb, held.contains_key(&nb)));
    }
    gained
}

/// Tiles to build away from their store (docs/WORLD.md 7, "As built: tiles built off the
/// tick's thread"): which, in order, and the store as it was when the job was made, its held
/// tiles and its entries (shared: a tile is never changed once built). It borrows nothing, so
/// a worker can run it ([`TileJob::run`]) on what it floods against.
#[derive(Debug)]
pub struct TileJob {
    asks: Vec<[i32; 2]>,
    cells: u32,
    held: HashMap<[i32; 2], Arc<NavTile>>,
    entries: Arc<Entries>,
}

/// What a job built, to be taken into its store ([`Tiles::take`]).
#[derive(Debug)]
pub struct TileBuilt {
    asks: Vec<[i32; 2]>,
    /// Every tile built, in the order built: each asked one, then the rebuilds it called for.
    tiles: Vec<Arc<NavTile>>,
    /// The entries learned, by tile, in the order first learned (each tile's in its order).
    entries: Vec<([i32; 2], Vec<Vec3>)>,
    rebuilt: usize,
}

impl TileJob {
    /// The tiles it builds, in order.
    pub fn asks(&self) -> &[[i32; 2]] {
        &self.asks
    }

    /// Build, from the job's copy of the store alone, what [`Tiles::get`] would have built in
    /// the store for each tile asked, one after the other: the tile, and every held neighbour
    /// built again for the entries it gained. A tile asked that was held is passed over.
    pub fn run(self, land: &Land) -> TileBuilt {
        let TileJob {
            asks,
            cells,
            mut held,
            entries,
        } = self;
        let mut entries = Arc::unwrap_or_clone(entries);
        // The tiles whose entries grew, and how many each had before.
        let mut grew: Vec<([i32; 2], usize)> = Vec::new();
        let (mut tiles, mut rebuilt) = (Vec::new(), 0);
        for &at in &asks {
            if held.contains_key(&at) {
                continue;
            }
            let mut work = vec![at];
            while let Some(k) = work.pop() {
                let seeds = entries_for(&held, &entries, k);
                let tile = Arc::new(NavTile::build(land, k, cells, &seeds));
                held.insert(k, tile.clone());
                let before: Vec<([i32; 2], usize)> = around(k)
                    .map(|nb| (nb, entries.get(&nb).map_or(0, Vec::len)))
                    .collect();
                for (nb, is_held) in learn(&held, &mut entries, land.ground, &tile) {
                    if !grew.iter().any(|(g, _)| *g == nb) {
                        let had = before.iter().find(|(b, _)| *b == nb).map_or(0, |b| b.1);
                        grew.push((nb, had));
                    }
                    if is_held && !work.contains(&nb) {
                        rebuilt += 1;
                        work.push(nb);
                    }
                }
                tiles.push(tile);
            }
        }
        let entries = grew
            .into_iter()
            .map(|(k, had)| (k, entries.get(&k).map_or(&[][..], |e| &e[had..]).to_vec()))
            .collect();
        TileBuilt {
            asks,
            tiles,
            entries,
            rebuilt,
        }
    }
}

impl TileBuilt {
    /// The tiles asked of the job, in order.
    pub fn asks(&self) -> &[[i32; 2]] {
        &self.asks
    }

    /// How many tiles it built, the rebuilds among them.
    pub fn built(&self) -> (usize, usize) {
        (self.tiles.len(), self.rebuilt)
    }
}

/// Tiles kept for one user (a creature's post, a body that is followed): while it lives the
/// store does not drop them.
#[derive(Clone, Debug, Default)]
pub struct Hold {
    tiles: Vec<Arc<NavTile>>,
}

impl Hold {
    /// The tiles held, by column and row.
    pub fn tiles(&self) -> Vec<[i32; 2]> {
        self.tiles.iter().map(|t| t.at).collect()
    }
}

impl Tiles {
    /// A store of tiles `side` units a side (the land's tiles').
    pub fn new(side: u32) -> Result<Tiles, TilesError> {
        let cells = side / CELL as u32;
        if cells == 0 || cells * CELL as u32 != side || cells > MAX_TILE_CELLS {
            return Err(TilesError::Side(side));
        }
        Ok(Tiles {
            cells,
            state: Mutex::new(State::default()),
            builds: AtomicBool::new(true),
        })
    }

    /// Whether a tile that is asked for and not held is built now (the default) or read as
    /// one without a floor, and counted ([`Stats::unheld`]): a zone's minds think while their
    /// store does not build, so that no search of theirs floods a tile inside a tick (a tile
    /// of the pair takes a fifth of a second); the zone builds what they need when it renews
    /// their holds (docs/WORLD.md 7, "Minds on land").
    pub fn set_builds(&self, on: bool) {
        self.builds.store(on, Ordering::Relaxed);
    }

    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().expect("the store's lock")
    }

    /// A tile's side in cells.
    pub fn cells(&self) -> u32 {
        self.cells
    }

    /// A tile's side in units.
    pub fn side(&self) -> f32 {
        self.cells as f32 * CELL
    }

    /// The tile a global cell is in.
    pub fn tile_of_cell(&self, c: (i32, i32)) -> [i32; 2] {
        let n = self.cells as i32;
        [c.0.div_euclid(n), c.1.div_euclid(n)]
    }

    /// The tile a point is in.
    pub fn tile_of(&self, p: Vec3) -> [i32; 2] {
        self.tile_of_cell(cell_of(p))
    }

    /// The tile at `at`, held or built now and kept; while the store does not build, a tile
    /// that is not held is one without a floor, and is not kept.
    pub fn get(&self, land: &Land, at: [i32; 2]) -> Arc<NavTile> {
        if let Some(t) = self.held(at) {
            return t;
        }
        if !self.builds.load(Ordering::Relaxed) {
            self.state().stats.unheld += 1;
            return Arc::new(NavTile::unheld(at, self.cells));
        }
        let mut asked = None;
        let mut work = vec![at];
        while let Some(k) = work.pop() {
            let entries = {
                let st = self.state();
                entries_for(&st.held, &st.entries, k)
            };
            // Built outside the lock: another mind may build the same tile meanwhile, and the
            // first one in is kept (the two are the same).
            let built = Arc::new(NavTile::build(land, k, self.cells, &entries));
            let mut guard = self.state();
            let st = &mut *guard;
            st.stats.built += 1;
            let tile = if k == at {
                st.held.entry(k).or_insert(built).clone()
            } else {
                st.replace(built.clone());
                built
            };
            if k == at {
                asked = Some(tile.clone());
            }
            // Where it leads onto a floor a neighbour lacks or may lack: the neighbour's
            // entries, and a held neighbour that lacks it is built again with them.
            let gained = learn(&st.held, Arc::make_mut(&mut st.entries), land.ground, &tile);
            for (nb, is_held) in gained {
                if is_held && !work.contains(&nb) {
                    st.stats.rebuilt += 1;
                    work.push(nb);
                }
            }
            st.note_peak();
        }
        asked.expect("the asked tile is built first")
    }

    /// A job that builds `asks`, in that order, as [`Tiles::get`] would build them now (those
    /// held already are passed over): a copy of the store as it is, its held tiles and its
    /// entries, shared and not copied. Run it anywhere ([`TileJob::run`]) and take its tiles in
    /// with [`Tiles::take`]. Nothing may build in the store in between, or what is taken in is
    /// not what `get` would have built (the director's renewals keep to that: docs/WORLD.md 7).
    pub fn job(&self, asks: Vec<[i32; 2]>) -> TileJob {
        let st = self.state();
        TileJob {
            asks,
            cells: self.cells,
            held: st.held.clone(),
            entries: Arc::clone(&st.entries),
        }
    }

    /// A job's tiles into the store as [`Tiles::get`] puts in its own: each in the order built
    /// (an earlier build of a tile kept as superseded while a hold has it), the entries it
    /// learned, the counts and the most bytes held.
    pub fn take(&self, built: TileBuilt) {
        let mut guard = self.state();
        let st = &mut *guard;
        let entries = Arc::make_mut(&mut st.entries);
        for (k, more) in built.entries {
            entries.entry(k).or_default().extend(more);
        }
        st.stats.built += built.tiles.len();
        st.stats.rebuilt += built.rebuilt;
        for tile in built.tiles {
            st.replace(tile);
            st.note_peak();
        }
    }

    /// The tile at `at` if it is held.
    pub fn held(&self, at: [i32; 2]) -> Option<Arc<NavTile>> {
        self.state().held.get(&at).cloned()
    }

    /// The tiles within `radius` of `around` (the square of them), row by row.
    fn within(&self, around: Vec3, radius: f32) -> impl Iterator<Item = [i32; 2]> + use<> {
        let side = self.side();
        let lo = ((around.truncate() - Vec2::splat(radius)) / side).floor();
        let hi = ((around.truncate() + Vec2::splat(radius)) / side).floor();
        let (c0, c1) = (lo.x as i32, hi.x as i32);
        (lo.y as i32..=hi.y as i32).flat_map(move |row| (c0..=c1).map(move |c| [c, row]))
    }

    /// Every tile within `radius` of `around`, built where they are not held, kept for as long
    /// as the hold lives.
    pub fn hold(&self, land: &Land, around: Vec3, radius: f32) -> Hold {
        let tiles = self
            .within(around, radius)
            .map(|at| self.get(land, at))
            .collect();
        Hold { tiles }
    }

    /// The tiles within `radius` of `around`, kept for as long as the hold lives: those that
    /// are held, and of the others at most `builds`, built now, the nearest to `around` first;
    /// how many were built, and how many are left unheld. (A zone that may not stall for long
    /// holds a body's tiles over a few calls.)
    pub fn hold_some(
        &self,
        land: &Land,
        around: Vec3,
        radius: f32,
        builds: usize,
    ) -> (Hold, usize, usize) {
        let (mut hold, missing) = self.hold_built(around, radius);
        let built = missing.len().min(builds);
        hold.tiles
            .extend(missing[..built].iter().map(|&at| self.get(land, at)));
        (hold, built, missing.len() - built)
    }

    /// The tiles within `radius` of `around` that are held, kept for as long as the hold
    /// lives, and the others, the nearest to `around` first: nothing is built (a zone builds
    /// those away from its tick: [`Tiles::job`]).
    pub fn hold_built(&self, around: Vec3, radius: f32) -> (Hold, Vec<[i32; 2]>) {
        let side = self.side();
        let mut missing: Vec<(f32, [i32; 2])> = Vec::new();
        let mut tiles = Vec::new();
        for at in self.within(around, radius) {
            match self.held(at) {
                Some(t) => tiles.push(t),
                None => {
                    let mid = Vec2::new(at[0] as f32 + 0.5, at[1] as f32 + 0.5) * side;
                    missing.push(((mid - around.truncate()).length(), at));
                }
            }
        }
        missing.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let missing = missing.into_iter().map(|(_, at)| at).collect();
        (Hold { tiles }, missing)
    }

    /// Drop every tile that nothing but the store holds; how many were dropped. (The entries
    /// they showed their neighbours are kept.)
    pub fn drop_unused(&self) -> usize {
        let mut st = self.state();
        let before = st.held.len();
        st.held.retain(|_, t| Arc::strong_count(t) > 1);
        let dropped = before - st.held.len();
        st.stats.dropped += dropped;
        dropped
    }

    /// Drop the tiles that nobody but the store has held at more than `keep` calls of this in
    /// a row, and, while the tiles nobody holds now come to more than `bytes`, more of them,
    /// the longest unheld first; how many were dropped. (What a hold keeps is not counted
    /// against `bytes`: a zone's posts hold theirs for as long as it runs, and with some
    /// thirty camps they alone came to the line and nothing unheld was kept: review RV6, 6.) A tile counts as held while a hold keeps
    /// an earlier build of it (it was built again for an entry since: review RV2, F3). A zone
    /// calls it once a renewal, so that a tile built for a body that comes back within `keep`
    /// renewals is found, not built again (F4).
    pub fn drop_idle(&self, keep: u32, bytes: usize) -> usize {
        let mut guard = self.state();
        let st = &mut *guard;
        st.superseded.retain(|_, w| {
            w.retain(|w| w.strong_count() > 0);
            !w.is_empty()
        });
        let mut unheld: Vec<([i32; 2], u32)> = Vec::new();
        for (at, t) in &st.held {
            if Arc::strong_count(t) > 1 || st.superseded.contains_key(at) {
                st.idle.remove(at);
            } else {
                let n = st.idle.entry(*at).or_insert(0);
                *n += 1;
                unheld.push((*at, *n));
            }
        }
        // The longest unheld first (ties by place, so that the same calls drop the same).
        unheld.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        let mut total: usize = unheld
            .iter()
            .filter_map(|(at, _)| st.held.get(at))
            .map(|t| t.bytes())
            .sum();
        let mut gone = 0;
        for (at, n) in unheld {
            if n <= keep && total <= bytes {
                break;
            }
            if let Some(t) = st.held.remove(&at) {
                total -= t.bytes();
                gone += 1;
            }
            st.idle.remove(&at);
        }
        st.stats.dropped += gone;
        gone
    }

    /// How many tiles are held, and their bytes.
    pub fn in_use(&self) -> (usize, usize) {
        let st = self.state();
        (st.held.len(), st.held.values().map(|t| t.bytes()).sum())
    }

    /// What the store has done since it was made.
    pub fn stats(&self) -> Stats {
        self.state().stats
    }

    /// How many entries the store remembers, over all tiles.
    pub fn entries(&self) -> usize {
        self.state().entries.values().map(Vec::len).sum()
    }
}

/// The tiles as one grid to walk: a store, and what it builds its tiles from. Answers what the
/// whole map's grid answers, building the tiles it is asked about.
#[derive(Clone, Copy)]
pub struct TiledNav<'a> {
    pub tiles: &'a Tiles,
    pub land: Land<'a>,
    /// What a way pays, in units, for each node it passes at an edge (a node that a wall, a
    /// face or a drop takes a link from), so that it keeps a cell off a drop where the ground
    /// lets it: 0 is the map's costs, to the bit; [`EDGE_COST`] is what minds on land walk by.
    pub edges: f32,
}

/// The cost of passing a node at an edge that minds on land walk by: a walker going at its
/// full speed along the very top of a face (a pit's bench) leaves the ground at a crest and
/// lands on the face (`gm-tools land nav`, WORLD.md 7).
pub const EDGE_COST: f32 = 64.0;

/// The tiles one search has looked at, so it asks the store once for each.
struct Seen<'a> {
    nav: &'a TiledNav<'a>,
    tiles: HashMap<[i32; 2], Arc<NavTile>>,
}

impl Seen<'_> {
    fn tile(&mut self, at: [i32; 2]) -> &Arc<NavTile> {
        let nav = self.nav;
        self.tiles
            .entry(at)
            .or_insert_with(|| nav.tiles.get(&nav.land, at))
    }

    fn pos(&mut self, n: Node) -> Vec3 {
        self.tile(n.tile).pos(n.index)
    }

    /// The node a global cell has within a layer of `z`, building its tile if need be.
    fn find(&mut self, c: (i32, i32), z: f32) -> Option<Node> {
        let at = self.nav.tiles.tile_of_cell(c);
        let index = self.tile(at).find(c, z)?;
        Some(Node { tile: at, index })
    }

    /// Whether node `n` stands on a road's ground.
    fn is_road(&mut self, n: Node) -> bool {
        self.tile(n.tile).is_road(n.index)
    }

    /// Whether node `n` is at an edge: a link of it is missing (a wall, a face, a rise) or a
    /// drop. (A link out of its tile counts as a link.)
    fn at_edge(&mut self, n: Node) -> bool {
        let tile = self.tile(n.tile);
        (0..8).any(|d| match tile.link(n.index, d) {
            None => true,
            Some(_) => tile.is_drop(n.index, d),
        })
    }

    /// Node `n`'s neighbour by link `d` and whether it is a drop, across a tile's edge too.
    fn next(&mut self, n: Node, d: usize) -> Option<(Node, bool)> {
        let tile = self.tile(n.tile).clone();
        match tile.link(n.index, d)? {
            Ok((index, drop)) => Some((
                Node {
                    tile: n.tile,
                    index,
                },
                drop,
            )),
            Err(z) => {
                let (ci, cj) = tile.cell_of(n.index);
                let to = (ci + DIRS[d].0, cj + DIRS[d].1);
                Some((self.find(to, z)?, tile.is_drop(n.index, d)))
            }
        }
    }
}

impl<'a> TiledNav<'a> {
    fn seen(&'a self) -> Seen<'a> {
        Seen {
            nav: self,
            tiles: HashMap::new(),
        }
    }

    /// Where node `n` stands.
    pub fn pos(&self, n: Node) -> Vec3 {
        self.tiles.get(&self.land, n.tile).pos(n.index)
    }

    /// The node nearest to `p` among its cell and the cells around it (two rings), on a floor
    /// not more than a body's height away: the whole map's grid's rule.
    pub fn nearest(&self, p: Vec3) -> Option<Node> {
        let mut seen = self.seen();
        Self::nearest_in(&mut seen, p)
    }

    fn nearest_in(seen: &mut Seen, p: Vec3) -> Option<Node> {
        let c = cell_of(p);
        let mut best: Option<(f32, Node)> = None;
        for dy in -2..=2 {
            for dx in -2..=2 {
                let cell = (c.0 + dx, c.1 + dy);
                let at = seen.nav.tiles.tile_of_cell(cell);
                let tile = seen.tile(at);
                for index in tile.floors(cell) {
                    let q = tile.pos(index);
                    if (q.z - p.z).abs() > 56.0 {
                        continue;
                    }
                    let d = (q - p).length_squared();
                    if best.is_none_or(|(bd, _)| d < bd) {
                        best = Some((d, Node { tile: at, index }));
                    }
                }
            }
        }
        best.map(|(_, n)| n)
    }

    /// The shortest way from `from` to `to`, building the tiles the search reaches, up to
    /// [`MAX_EXPANSIONS`] nodes.
    pub fn search(&self, from: Node, to: Node) -> Search {
        self.search_capped(from, to, MAX_EXPANSIONS)
    }

    /// [`TiledNav::search`] with a cap of `max_expansions`: the whole map's A*, with its
    /// estimate and its costs, over the tiles.
    pub fn search_capped(&self, from: Node, to: Node, max_expansions: usize) -> Search {
        self.search_counted(from, to, max_expansions).0
    }

    /// [`TiledNav::search_capped`], and how many nodes it expanded (at most `max_expansions`;
    /// a cap of 0 gives up at once unless the two ends are one node).
    pub fn search_counted(&self, from: Node, to: Node, max_expansions: usize) -> (Search, usize) {
        #[derive(PartialEq)]
        struct Open(f32, Node);
        impl Eq for Open {}
        impl Ord for Open {
            fn cmp(&self, other: &Self) -> std::cmp::Ordering {
                other.0.total_cmp(&self.0).then(other.1.cmp(&self.1))
            }
        }
        impl PartialOrd for Open {
            fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
                Some(self.cmp(other))
            }
        }
        let mut seen = self.seen();
        if from == to {
            return (Search::Way(vec![seen.pos(from)]), 0);
        }
        let goal = seen.pos(to);
        // On a land with roads a step may cost less than its length: the estimate is scaled
        // so that it never says more than a way along roads would cost.
        let roads = self.land.roads.is_some();
        let scale = if roads { ROAD_COST } else { 1.0 };
        let h = |p: Vec3| estimate(p - goal) * scale;
        let mut cost: HashMap<Node, (f32, Option<Node>)> = HashMap::new();
        let mut open = BinaryHeap::new();
        cost.insert(from, (0.0, None));
        open.push(Open(h(seen.pos(from)), from));
        let mut expanded = 0usize;
        while let Some(Open(estimate, n)) = open.pop() {
            if n == to {
                let mut out = vec![goal];
                let mut at = to;
                while let Some(&(_, Some(parent))) = cost.get(&at) {
                    out.push(seen.pos(parent));
                    at = parent;
                }
                out.reverse();
                return (Search::Way(out), expanded);
            }
            let here = seen.pos(n);
            let g = cost[&n].0;
            if estimate > g + h(here) + 1e-3 {
                continue; // a stale entry
            }
            if expanded >= max_expansions {
                return (Search::GaveUp, expanded);
            }
            expanded += 1;
            for d in 0..8 {
                let Some((next, drop)) = seen.next(n, d) else {
                    continue;
                };
                let there = seen.pos(next);
                let mut step = (there - here).length();
                if roads && seen.is_road(n) && seen.is_road(next) {
                    step *= ROAD_COST;
                }
                if drop {
                    // A drop is a commitment: take it only when it saves a real detour.
                    step += 96.0;
                }
                if self.edges > 0.0 && seen.at_edge(next) {
                    step += self.edges;
                }
                let ng = g + step;
                if cost.get(&next).is_none_or(|&(old, _)| ng < old - 1e-3) {
                    cost.insert(next, (ng, Some(n)));
                    open.push(Open(ng + h(there), next));
                }
            }
        }
        (Search::NoWay, expanded)
    }

    /// The floor a body off the grid (on a face too steep to stand on, in the air) comes down
    /// to: of the floors under it and within four cells round it, up to a body's height above
    /// and 300 units below, the nearest.
    pub fn floor_under(&self, p: Vec3) -> Option<Node> {
        let mut seen = self.seen();
        let c = cell_of(p);
        let mut best: Option<(f32, Node)> = None;
        for dy in -4..=4 {
            for dx in -4..=4 {
                let cell = (c.0 + dx, c.1 + dy);
                let at = seen.nav.tiles.tile_of_cell(cell);
                let tile = seen.tile(at);
                for index in tile.floors(cell) {
                    let q = tile.pos(index);
                    if q.z - p.z > 56.0 || p.z - q.z > 300.0 {
                        continue;
                    }
                    let d = (q - p).length_squared();
                    if best.is_none_or(|(bd, _)| d < bd) {
                        best = Some((d, Node { tile: at, index }));
                    }
                }
            }
        }
        best.map(|(_, n)| n)
    }

    /// The way between two points (snapped to their nearest nodes), ending at `to` itself. A
    /// body off the grid starts from the floor it comes down to ([`TiledNav::floor_under`]).
    pub fn path_between(&self, from: Vec3, to: Vec3) -> Option<Vec<Vec3>> {
        self.path_between_capped(from, to, MAX_EXPANSIONS).way()
    }

    /// [`TiledNav::path_between`] with a search of at most `max_expansions` nodes: the way, no
    /// way (an end has no floor near it, or the search ran out of places), or gave up.
    pub fn path_between_capped(&self, from: Vec3, to: Vec3, max_expansions: usize) -> Search {
        self.path_between_counted(from, to, max_expansions).0
    }

    /// [`TiledNav::path_between_capped`], and how many nodes its search expanded.
    pub fn path_between_counted(
        &self,
        from: Vec3,
        to: Vec3,
        max_expansions: usize,
    ) -> (Search, usize) {
        let (Some(a), Some(b)) = (
            self.nearest(from).or_else(|| self.floor_under(from)),
            self.nearest(to),
        ) else {
            return (Search::NoWay, 0);
        };
        match self.search_counted(a, b, max_expansions) {
            (Search::Way(mut path), n) => {
                path.push(to);
                (Search::Way(path), n)
            }
            other => other,
        }
    }

    /// Whether `to` can be walked to from `from` at all: a search, up to its cap.
    pub fn reachable(&self, from: Vec3, to: Vec3) -> bool {
        match (self.nearest(from), self.nearest(to)) {
            (Some(a), Some(b)) => matches!(self.search(a, b), Search::Way(_)),
            _ => false,
        }
    }

    /// Whether a body may walk the straight line from `a` to `b`: the whole map's grid's rule
    /// (every cell under the line standable at about its height, neighbours on it linked
    /// without a drop, the hull's sweep clear), across tiles.
    pub fn walkable_line(&self, world: &dyn CollisionWorld, a: Vec3, b: Vec3) -> bool {
        let flat = (b - a).truncate();
        let len = flat.length();
        if len < 1.0 {
            return (a.z - b.z).abs() < LAYER;
        }
        let mut seen = self.seen();
        let steps = (len / (CELL * 0.5)).ceil() as usize;
        let mut prev: Option<Node> = None;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let p = a.lerp(b, t);
            let Some(n) = seen.find(cell_of(p), p.z) else {
                return false;
            };
            if let Some(q) = prev
                && q != n
            {
                let linked = (0..8).any(|d| seen.next(q, d) == Some((n, false)));
                if !linked {
                    return false;
                }
            }
            prev = Some(n);
        }
        let lift = Vec3::Z;
        world.trace(Hull::Player, a + lift, b + lift).fraction >= 1.0
    }
}

#[cfg(test)]
mod tests;
