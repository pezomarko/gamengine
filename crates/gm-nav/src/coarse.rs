//! The long way (docs/WORLD.md 7): a coarse graph over the tiles, a way found on it first,
//! then walked on the fine grid a tile at a time as the walker comes to each.
//!
//! The coarse graph's nodes are **areas**: the floors of a block of cells (32 by 32, 1,024
//! units: eight by eight a tile of the pair) that are joined within the block, each pair of
//! neighbours by a link both ways. An area leads to another where a node of the one links to
//! a node of the other, within a tile or across its edge (a drop too, one way), and it is
//! stood for by its node nearest its middle. The graph is made once from every tile of the
//! land that is walked (each flooded once, two rows of them held at a time), and the tiles
//! are dropped; a long way then needs the tiles along it alone.
//!
//! The land's places name no roads (docs/WORLD.md 2.5: spawns, signs, goals and the like), but
//! its ground does (its road kinds, [`crate::tiles::ROAD_KINDS`]): an area an eighth of whose
//! nodes or more stand on a road's ground is a road's, and an edge between two road areas costs
//! [`crate::tiles::ROAD_COST`] of its length, so that a long way keeps to a road where one goes
//! its way (docs/WORLD.md 7, "Roads").

use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::sync::Arc;

use glam::{Vec2, Vec3};

use crate::tiles::{NavTile, ROAD_COST, TiledNav};
use crate::{CELL, DIRS, cell_of};

/// The coarse graph of a land's tiles.
#[derive(Clone, Debug, Default)]
pub struct Coarse {
    /// A block's side in cells.
    block: u32,
    areas: Vec<Area>,
    /// Each area's edges: `edges[first[a]..first[a + 1]]`, to an area and at what cost.
    first: Vec<u32>,
    edges: Vec<(u32, f32)>,
    /// Each block's areas: a range of `areas`.
    blocks: HashMap<(i32, i32), (u32, u32)>,
    /// Some area is a road's: an edge may cost less than its length.
    roads: bool,
}

/// An area of a block: where it is stood for, how many nodes it has, and how many of them stand
/// on a road's ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub pos: Vec3,
    pub nodes: u32,
    pub road: u32,
}

impl Area {
    /// Whether the area is a road's: an eighth of its nodes or more on a road's ground.
    pub fn is_road(&self) -> bool {
        self.road > 0 && self.road * 8 >= self.nodes
    }
}

/// What making the graph cost.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Made {
    pub tiles: usize,
    pub areas: usize,
    pub edges: usize,
    /// The most tiles held at once for it, and their bytes.
    pub most_held: usize,
    pub most_bytes: usize,
    /// Tiles built again for an entry after their areas were taken, by column and row: what
    /// the entry found is not in the graph. Empty after a second pass (`passes`).
    pub stale: Vec<[i32; 2]>,
    /// How many times the tiles were swept: a second time when the first found tiles whose
    /// entries came late (`late`), with every entry known from the start then.
    pub passes: u32,
    pub late: Vec<[i32; 2]>,
}

/// The most sweeps a graph is made in: a second one takes every entry the first found, and a
/// third would be for entries that only the second's floors lead onto.
const MAX_PASSES: u32 = 3;

/// A tile whose areas are taken, kept while a neighbour may still need them.
struct Taken {
    tile: Arc<NavTile>,
    /// Each node's area.
    area: Vec<u32>,
}

/// The neighbour of a link `d` is back by link `(d + 4) % 8`.
fn back(d: usize) -> usize {
    (d + 4) % 8
}

fn find_root(parent: &mut [u32], mut k: u32) -> u32 {
    while parent[k as usize] != k {
        let up = parent[parent[k as usize] as usize];
        parent[k as usize] = up;
        k = up;
    }
    k
}

impl Coarse {
    /// The block of a global cell.
    fn block_of(&self, c: (i32, i32)) -> (i32, i32) {
        let b = self.block as i32;
        (c.0.div_euclid(b), c.1.div_euclid(b))
    }

    /// The coarse graph of `tiles` (each flooded once a sweep, from the store of `nav`, and
    /// dropped when no neighbour still needs it), blocks of `block` cells a side (a divisor
    /// of the tiles' side). When a sweep finds tiles that gained an entry after their areas
    /// were taken (a floor only a later neighbour leads onto), the tiles are swept again:
    /// the store remembers every entry it has seen, so the next sweep builds each tile with
    /// them from the start and its areas have those floors (docs/WORLD.md 7, the second
    /// pass).
    pub fn build(nav: &TiledNav, tiles: &[[i32; 2]], block: u32) -> (Coarse, Made) {
        let mut late: Vec<[i32; 2]> = Vec::new();
        let mut passes = 0;
        loop {
            let (g, mut made) = Coarse::sweep(nav, tiles, block);
            passes += 1;
            if passes == 1 {
                late.clone_from(&made.stale);
            }
            if made.stale.is_empty() || passes == MAX_PASSES {
                made.passes = passes;
                made.late = late;
                return (g, made);
            }
        }
    }

    /// One sweep of [`Coarse::build`].
    fn sweep(nav: &TiledNav, tiles: &[[i32; 2]], block: u32) -> (Coarse, Made) {
        let cells = nav.tiles.cells();
        assert!(
            block > 0 && cells.is_multiple_of(block),
            "a block divides a tile: {block} does not divide {cells}"
        );
        let mut order = tiles.to_vec();
        order.sort_by_key(|at| (at[1], at[0]));
        order.dedup();
        let mut g = Coarse {
            block,
            ..Coarse::default()
        };
        let mut made = Made::default();
        let mut pairs: Vec<(u32, u32)> = Vec::new();
        let mut taken: HashMap<[i32; 2], Taken> = HashMap::new();
        let mut stale: HashSet<[i32; 2]> = HashSet::new();
        for &at in &order {
            // Two rows at a time: what is south of the row before is no one's neighbour now.
            taken.retain(|k, _| k[1] >= at[1] - 1);
            nav.tiles.drop_unused();
            let tile = nav.tiles.get(&nav.land, at);
            for (k, t) in &taken {
                if nav
                    .tiles
                    .held(*k)
                    .is_some_and(|h| !Arc::ptr_eq(&h, &t.tile))
                {
                    stale.insert(*k);
                }
            }
            let area = g.take(&tile);
            // Within the tile.
            for k in 0..tile.len() as u32 {
                for d in 0..8 {
                    if let Some(Ok((m, _))) = tile.link(k, d)
                        && area[k as usize] != area[m as usize]
                    {
                        pairs.push((area[k as usize], area[m as usize]));
                    }
                }
            }
            // Across its edges with the tiles already taken, both ways.
            for (nb, t) in &taken {
                if !DIRS.iter().any(|d| [at[0] + d.0, at[1] + d.1] == *nb) {
                    continue;
                }
                for (from, from_area, to, to_area) in [
                    (&tile, &area, &t.tile, &t.area),
                    (&t.tile, &t.area, &tile, &area),
                ] {
                    for e in from.exits() {
                        let (c, p) = from.landing(e);
                        if let Some(m) = to.find(c, p.z) {
                            pairs.push((from_area[e.node as usize], to_area[m as usize]));
                        }
                    }
                }
            }
            made.tiles += 1;
            taken.insert(at, Taken { tile, area });
            let (held, bytes) = nav.tiles.in_use();
            made.most_held = made.most_held.max(held);
            made.most_bytes = made.most_bytes.max(bytes);
        }
        drop(taken);
        nav.tiles.drop_unused();
        made.stale = stale.into_iter().collect();
        made.stale.sort_unstable();
        pairs.sort_unstable();
        pairs.dedup();
        g.first = vec![0; g.areas.len() + 1];
        for &(a, _) in &pairs {
            g.first[a as usize + 1] += 1;
        }
        for a in 0..g.areas.len() {
            g.first[a + 1] += g.first[a];
        }
        g.roads = g.areas.iter().any(Area::is_road);
        g.edges = pairs
            .iter()
            .map(|&(a, b)| {
                let (from, to) = (&g.areas[a as usize], &g.areas[b as usize]);
                let mut cost = (to.pos - from.pos).length();
                if from.is_road() && to.is_road() {
                    cost *= ROAD_COST;
                }
                (b, cost)
            })
            .collect();
        made.areas = g.areas.len();
        made.edges = g.edges.len();
        (g, made)
    }

    /// A tile's areas, numbered block by block after those already taken: each node's.
    fn take(&mut self, tile: &NavTile) -> Vec<u32> {
        let n = tile.len() as u32;
        let mut parent: Vec<u32> = (0..n).collect();
        for k in 0..n {
            let bk = self.block_of(tile.cell_of(k));
            for d in 0..4 {
                let Some(Ok((m, _))) = tile.link(k, d) else {
                    continue;
                };
                if self.block_of(tile.cell_of(m)) == bk
                    && matches!(tile.link(m, back(d)), Some(Ok((b, _))) if b == k)
                {
                    let (a, b) = (find_root(&mut parent, k), find_root(&mut parent, m));
                    parent[a.max(b) as usize] = a.min(b);
                }
            }
        }
        // Areas by block, in the order of their first node, so a block's areas are one range.
        let mut keys: Vec<((i32, i32), u32, u32)> = (0..n)
            .map(|k| (self.block_of(tile.cell_of(k)), find_root(&mut parent, k), k))
            .collect();
        keys.sort_unstable_by_key(|&((bx, by), root, k)| (by, bx, root, k));
        let mut area = vec![0u32; n as usize];
        let mut sums: Vec<(Vec2, f32, u32, u32)> = Vec::new();
        let mut last: Option<((i32, i32), u32)> = None;
        for &(bk, root, k) in &keys {
            if last != Some((bk, root)) {
                let id = self.areas.len() as u32 + sums.len() as u32;
                let range = self.blocks.entry(bk).or_insert((id, id));
                range.1 = id + 1;
                sums.push((Vec2::ZERO, 0.0, 0, 0));
                last = Some((bk, root));
            }
            let id = self.areas.len() as u32 + sums.len() as u32 - 1;
            area[k as usize] = id;
            let s = sums.last_mut().expect("an area");
            let p = tile.pos(k);
            s.0 += p.truncate();
            s.1 += p.z;
            s.2 += 1;
            s.3 += u32::from(tile.is_road(k));
        }
        // Each area stood for by its node nearest its middle.
        let base = self.areas.len() as u32;
        let mut best: Vec<(f32, Vec3)> = vec![(f32::MAX, Vec3::ZERO); sums.len()];
        for k in 0..n {
            let a = (area[k as usize] - base) as usize;
            let mid = sums[a].0 / sums[a].2 as f32;
            let p = tile.pos(k);
            let d = (p.truncate() - mid).length_squared();
            if d < best[a].0 {
                best[a] = (d, p);
            }
        }
        for (a, s) in sums.iter().enumerate() {
            self.areas.push(Area {
                pos: best[a].1,
                nodes: s.2,
                road: s.3,
            });
        }
        area
    }

    pub fn areas(&self) -> &[Area] {
        &self.areas
    }

    pub fn edges(&self) -> usize {
        self.edges.len()
    }

    /// The bytes the graph holds.
    pub fn bytes(&self) -> usize {
        self.areas.capacity() * std::mem::size_of::<Area>()
            + self.first.capacity() * 4
            + self.edges.capacity() * 8
            + self.blocks.capacity() * 20
    }

    /// The area of the node of the tiles nearest `p`: the floors joined to it within its
    /// block, by the rule the areas were made by, and of the block's areas the one they hold.
    pub fn area_of(&self, nav: &TiledNav, p: Vec3) -> Option<u32> {
        let n = nav.nearest(p)?;
        let tile = nav.tiles.get(&nav.land, n.tile);
        let bk = self.block_of(tile.cell_of(n.index));
        let mut joined = HashSet::from([n.index]);
        let mut queue = VecDeque::from([n.index]);
        while let Some(k) = queue.pop_front() {
            for d in 0..8 {
                let Some(Ok((m, _))) = tile.link(k, d) else {
                    continue;
                };
                if self.block_of(tile.cell_of(m)) == bk
                    && matches!(tile.link(m, back(d)), Some(Ok((b, _))) if b == k)
                    && joined.insert(m)
                {
                    queue.push_back(m);
                }
            }
        }
        let &(lo, hi) = self.blocks.get(&bk)?;
        (lo..hi).find(|&a| {
            let pos = self.areas[a as usize].pos;
            tile.find(cell_of(pos), pos.z)
                .is_some_and(|k| joined.contains(&k))
        })
    }

    /// The shortest way over the areas from `from` to `to`, area by area.
    pub fn search(&self, from: u32, to: u32) -> Option<Vec<u32>> {
        #[derive(PartialEq)]
        struct Open(f32, u32);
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
        let goal = self.areas.get(to as usize)?.pos;
        // With road areas an edge may cost less than its length: the estimate is scaled so that
        // it never says more than a way along roads would cost.
        let scale = if self.roads { ROAD_COST } else { 1.0 };
        let h = |a: u32| (self.areas[a as usize].pos - goal).length() * scale;
        let mut cost: HashMap<u32, (f32, u32)> = HashMap::new();
        let mut open = BinaryHeap::new();
        cost.insert(from, (0.0, u32::MAX));
        open.push(Open(h(from), from));
        while let Some(Open(estimate, a)) = open.pop() {
            if a == to {
                let mut out = vec![to];
                let mut at = to;
                while let Some(&(_, parent)) = cost.get(&at) {
                    if parent == u32::MAX {
                        break;
                    }
                    out.push(parent);
                    at = parent;
                }
                out.reverse();
                return Some(out);
            }
            let g = cost[&a].0;
            if estimate > g + h(a) + 1e-3 {
                continue;
            }
            let (lo, hi) = (self.first[a as usize], self.first[a as usize + 1]);
            for &(b, step) in &self.edges[lo as usize..hi as usize] {
                let ng = g + step;
                if cost.get(&b).is_none_or(|&(old, _)| ng < old - 1e-3) {
                    cost.insert(b, (ng, a));
                    open.push(Open(ng + h(b), b));
                }
            }
        }
        None
    }
}

/// A long way as a walker goes it: the areas' points along it and the goal, and how far along
/// it the walker is.
#[derive(Clone, Debug)]
pub struct LongWay {
    points: Vec<Vec3>,
    tiles: Vec<[i32; 2]>,
    /// The last point of the way's run in the tile the walker was last on it in, and the point
    /// its leg ends at.
    next: usize,
    goal: usize,
}

impl LongWay {
    /// The long way from `from` to `to`: over the coarse graph, from the area of the one to
    /// the area of the other (building the tiles they are in), ending at `to` itself.
    pub fn find(coarse: &Coarse, nav: &TiledNav, from: Vec3, to: Vec3) -> Option<LongWay> {
        let (a, b) = (coarse.area_of(nav, from)?, coarse.area_of(nav, to)?);
        let areas = coarse.search(a, b)?;
        let mut points: Vec<Vec3> = areas
            .iter()
            .map(|&a| coarse.areas[a as usize].pos)
            .collect();
        points.push(to);
        let tiles = points.iter().map(|&p| nav.tiles.tile_of(p)).collect();
        Some(LongWay {
            points,
            tiles,
            next: 0,
            goal: 0,
        })
    }

    /// The areas' points along the way, and the goal last.
    pub fn points(&self) -> &[Vec3] {
        &self.points
    }

    /// How long the way is from area to area.
    pub fn length(&self) -> f32 {
        self.points.windows(2).map(|w| (w[1] - w[0]).length()).sum()
    }

    /// Where to walk now for a walker in tile `at`: the way's first point beyond the run of it
    /// in this tile (the way into the next tile), or the goal from the last tile. A walker in a
    /// tile the way does not pass through (the fine way to the next tile cut the corner of a
    /// third) keeps to the leg it is on: sent back to the way, it would cross that corner back
    /// and forth.
    pub fn leg(&mut self, at: [i32; 2]) -> Vec3 {
        let last = self.points.len() - 1;
        if let Some(start) = (self.next..=last).find(|&i| self.tiles[i] == at) {
            let mut end = start;
            while end < last && self.tiles[end + 1] == at {
                end += 1;
            }
            self.next = end;
            self.goal = (end + 1).min(last);
        }
        self.points[self.goal]
    }

    /// Whether the walker's leg ends at the goal itself.
    pub fn on_last_leg(&self) -> bool {
        self.goal == self.points.len() - 1
    }
}

/// The side of a block in units, for a block of `block` cells.
pub fn block_units(block: u32) -> f32 {
    block as f32 * CELL
}

#[cfg(test)]
mod tests;
