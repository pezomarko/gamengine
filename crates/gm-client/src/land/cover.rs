//! Ground cover grown round the eye (CONTENT.md 17, WORLD.md 8 "Ground cover grown round
//! the eye"): tufts, tall grass, flowers, pebbles and mushrooms are no instances of the
//! land; the client grows them from the kind of ground under each cell by the content's
//! table (`assets/content/cover.toml`, encoded at build time).
//!
//! - **A cell** of the table's side holds one thing at most. Its place in the cell, whether
//!   it grows, its model, its yaw and its scale are a hash of the cell's two indices in the
//!   land's frame, so a thing stands still and is the same on every machine.
//! - **It grows** where the hash's share is under the row's density at its distance from
//!   the eye times the cell's area: the thinning keeps the same things as the eye comes
//!   and goes, each standing until the density at its distance falls under its share. It
//!   rises from the ground over the last `GROW_M` before that distance and sinks into it
//!   past it (review RV6, finding 1: it came and went at its full size).
//! - **It keeps off** ground steeper than the table's slope, water over the ground, a kind
//!   that grows nothing (a way, a bank, a bed) by 1.5 m, and where a body's box would meet
//!   a solid, a trunk, a rock or a piece (a margin of about half a metre: the land's solids
//!   are what the client has).
//! - **By block** of 16 m: a block's cells are looked at when it comes within reach,
//!   nearest first, a row at a time within a frame's budget (`LOOK_MS`, a row at least:
//!   review RV6, finding 4, sixty blocks at once were 65 ms); it is let go past its reach
//!   and a block. While the eye stands and no block came or went, the last frame's things
//!   stand.

use std::collections::HashMap;

use glam::Vec3;
use gm_content::cover::Table;
use gm_core::trace::{CollisionWorld, Contents, Hull};
use gm_land::LandWorld;

use super::trees::Instance;

/// The table as the client was built with it.
const TABLE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/cover.bin"));

/// The content's table.
pub fn table() -> Table {
    Table::decode(TABLE).expect("the build script encoded it")
}

const UNITS_PER_METRE: f32 = gm_content::wear::UNITS_PER_METRE;
/// A block's side, in cells.
const BLOCK_CELLS: i32 = 16;
/// How far a thing keeps off a kind of ground that grows nothing (a way, a bank, a
/// bed), metres.
const KEEP_OFF: f32 = 1.5;
/// How far from the eye anything grows on an adapter that is a CPU, units: as far as a tree
/// is drawn as its model there (`trees::Bands::CPU`; the stream's meadow on llvmpipe at
/// 720p was 12.1 ms a frame without the cover and 27.9 with it to 60 m, 2026-12-27).
const CPU_REACH: f32 = super::trees::Bands::CPU.model;

/// What a frame may spend looking at blocks, milliseconds (a row of a block at least):
/// beside the stream's 2 ms, the land's other share of a frame (a block's 256 cells cost
/// about 1.1 ms natively).
const LOOK_MS: f32 = 1.0;
/// An eye that moved less than this since the last frame's things were made stands, units.
const STANDS: f32 = 3.2;
/// Over how many metres nearer than the distance it grows to a thing rises from the ground
/// to its whole size (a run covers them in about four tenths of a second).
const GROW_M: f32 = 4.0;

/// A cell's thing, as it may grow.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Candidate {
    foot: [f32; 3],
    /// The hash's share: it grows where this is under the density at its distance times a
    /// cell's area.
    share: f32,
    /// How far from the eye it grows, metres: where the density at its distance times a
    /// cell's area falls to its share.
    appears: f32,
    row: u16,
    model: u8,
    scale: f32,
    yaw: f32,
}

/// The cells of a block that may grow something.
#[derive(Clone, Debug, Default)]
struct Block {
    things: Vec<Candidate>,
}

/// A run of a frame's grown things: one model's in one block, within the box `low..high`
/// of their feet (the land's frame).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Grown {
    pub model: u8,
    pub low: [f32; 3],
    pub high: [f32; 3],
    pub things: Vec<Instance>,
}

/// The grower of a land.
pub struct Cover {
    table: Table,
    /// The table's row of each paint of the land's palette.
    by_kind: Vec<Option<u16>>,
    /// Each row's models and their summed shares, as fractions of the row's whole.
    picks: Vec<Vec<(u8, f32)>>,
    /// The models' keys, in the table's order: what the drawing reads from the pack.
    pub keys: Vec<String>,
    cell: f32,
    /// The farthest any row grows, units.
    reach: f32,
    blocks: HashMap<[i32; 2], Block>,
    /// A block being looked at: where, its next row of cells, what it may grow so far.
    looking: Option<([i32; 2], i32, Block)>,
    /// Where the eye was when the things were last made, and whether a block came or went
    /// since.
    made_at: Option<Vec3>,
    changed: bool,
    /// How many things were grown last frame, and how many cells are held.
    pub grown: usize,
    pub held: usize,
}

/// A hash of a cell's indices and a salt: the same on every machine.
fn hash(i: i32, j: i32, salt: u32) -> u32 {
    let mut h = (i as u32).wrapping_mul(0x8DA6_B343)
        ^ (j as u32).wrapping_mul(0xD816_3841)
        ^ salt.wrapping_mul(0xCB1A_B31F);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^ (h >> 15)
}

fn unit(h: u32) -> f32 {
    (h >> 8) as f32 / (1u32 << 24) as f32
}

impl Cover {
    /// The grower of a land whose palette's keys are `palette`. On an adapter that is a CPU
    /// nothing grows past `CPU_REACH`, the band a tree is drawn as its model there.
    pub fn new(table: Table, palette: &[String], cpu: bool) -> Cover {
        let keys: Vec<String> = table.models.iter().map(|m| m.key.clone()).collect();
        let by_kind = palette
            .iter()
            .map(|k| {
                table
                    .ground
                    .iter()
                    .position(|g| &g.kind == k)
                    .map(|r| r as u16)
            })
            .collect();
        let picks = table
            .ground
            .iter()
            .map(|g| {
                let whole: f32 = g.grows.iter().map(|(_, s)| s).sum();
                let mut sum = 0.0;
                g.grows
                    .iter()
                    .filter_map(|(key, s)| {
                        sum += s / whole.max(1e-6);
                        keys.iter().position(|k| k == key).map(|m| (m as u8, sum))
                    })
                    .collect()
            })
            .collect();
        let mut reach = table.ground.iter().map(|g| g.gone_m).fold(0.0, f32::max) * UNITS_PER_METRE;
        if cpu {
            reach = reach.min(CPU_REACH);
        }
        Cover {
            cell: table.cell_m * UNITS_PER_METRE,
            table,
            by_kind,
            picks,
            keys,
            reach,
            blocks: HashMap::new(),
            looking: None,
            made_at: None,
            changed: false,
            grown: 0,
            held: 0,
        }
    }

    fn block_side(&self) -> f32 {
        self.cell * BLOCK_CELLS as f32
    }

    /// What the cells of row `j` of block `b` may grow, asked of the world a body walks on,
    /// into `block`.
    fn look_row(&self, world: &LandWorld, b: [i32; 2], j: i32, block: &mut Block) {
        let steep = self.table.steep_deg.to_radians().tan();
        let area = self.table.cell_m * self.table.cell_m;
        let probe = self.cell * 0.25;
        {
            for i in b[0] * BLOCK_CELLS..(b[0] + 1) * BLOCK_CELLS {
                let share = unit(hash(i, j, 0x434F_5645));
                let x = (i as f32 + unit(hash(i, j, 1))) * self.cell;
                let y = (j as f32 + unit(hash(i, j, 2))) * self.cell;
                let Some(ground) = world.ground_at(x, y) else {
                    continue;
                };
                let Some(row) = ground
                    .kind
                    .and_then(|k| self.by_kind.get(k as usize).copied().flatten())
                else {
                    continue;
                };
                let g = &self.table.ground[row as usize];
                if share >= g.feet * area {
                    continue;
                }
                // Steepness from the ground a quarter cell either side.
                let h = |dx: f32, dy: f32| world.ground_at(x + dx, y + dy).map(|g| g.height);
                let (Some(e), Some(w), Some(n), Some(s)) =
                    (h(probe, 0.0), h(-probe, 0.0), h(0.0, probe), h(0.0, -probe))
                else {
                    continue;
                };
                let slope = ((e - w).powi(2) + (n - s).powi(2)).sqrt() / (2.0 * probe);
                if slope > steep {
                    continue;
                }
                // Off a way, a bank or any kind that grows nothing by `KEEP_OFF` (a verge
                // grows on the half away from its way).
                let grows_at = |dx: f32, dy: f32| {
                    world
                        .ground_at(x + dx, y + dy)
                        .and_then(|g| g.kind)
                        .and_then(|k| self.by_kind.get(k as usize).copied().flatten())
                        .is_some()
                };
                let off = KEEP_OFF * UNITS_PER_METRE;
                if !(grows_at(off, 0.0)
                    && grows_at(-off, 0.0)
                    && grows_at(0.0, off)
                    && grows_at(0.0, -off))
                {
                    continue;
                }
                if world
                    .water_at(x, y)
                    .is_some_and(|water| water.level > ground.height)
                {
                    continue;
                }
                // The box's floor over the ground the cell's slope may raise under its
                // side (half a body's width at the steepest slope that grows).
                let standing = Hull::Player.mins().z.abs() + 2.0 + 16.0 * steep;
                let at = Vec3::new(x, y, ground.height + standing);
                if world.point_contents(Hull::Player, at) == Contents::Solid {
                    continue;
                }
                let pick = unit(hash(i, j, 3));
                let picks = &self.picks[row as usize];
                let Some(&(model, _)) = picks.iter().find(|(_, sum)| pick < *sum).or(picks.last())
                else {
                    continue;
                };
                let range = self.table.models[model as usize].scale;
                block.things.push(Candidate {
                    foot: [x, y, ground.height],
                    share,
                    appears: appears_m(&self.table, g, share / area)
                        .min(self.reach / UNITS_PER_METRE),
                    row,
                    model,
                    scale: range[0] + (range[1] - range[0]) * unit(hash(i, j, 4)),
                    yaw: unit(hash(i, j, 5)) * std::f32::consts::TAU,
                });
            }
        }
    }

    /// The frame's grown things about the eye at `eye`: the blocks within reach looked at
    /// within the frame's budget (nearest first, a row of cells at a time), those past it
    /// let go, and the things that grow at their distance, by block and model. `None`
    /// where the eye stands and no block came or went: the last frame's things stand.
    pub fn grow(&mut self, world: &LandWorld, eye: Vec3) -> Option<Vec<Grown>> {
        self.grow_within(world, eye, LOOK_MS)
    }

    /// [`Cover::grow`] with the frame's budget given. A test gives none, so that a frame
    /// looks at one row and the count of its frames does not hang on the machine's clock.
    fn grow_within(&mut self, world: &LandWorld, eye: Vec3, look_ms: f32) -> Option<Vec<Grown>> {
        let began = web_time::Instant::now();
        let side = self.block_side();
        let keep = self.reach + side;
        let near = |b: &[i32; 2]| {
            let mid = [(b[0] as f32 + 0.5) * side, (b[1] as f32 + 0.5) * side];
            (mid[0] - eye.x).hypot(mid[1] - eye.y) <= keep + side
        };
        let before = self.blocks.len();
        self.blocks.retain(|b, _| near(b));
        self.changed |= self.blocks.len() != before;
        if self.looking.as_ref().is_some_and(|(b, ..)| !near(b)) {
            self.looking = None;
        }
        let (lo, hi) = (
            [
                ((eye.x - self.reach) / side).floor() as i32,
                ((eye.y - self.reach) / side).floor() as i32,
            ],
            [
                ((eye.x + self.reach) / side).floor() as i32,
                ((eye.y + self.reach) / side).floor() as i32,
            ],
        );
        let mut wanted: Vec<(f64, [i32; 2], ())> = Vec::new();
        for bj in lo[1]..=hi[1] {
            for bi in lo[0]..=hi[0] {
                if self.blocks.contains_key(&[bi, bj])
                    || self.looking.as_ref().is_some_and(|(b, ..)| *b == [bi, bj])
                {
                    continue;
                }
                // How far the eye is from the block's square.
                let off = |a: f32, b0: i32| {
                    let (low, high) = (b0 as f32 * side, (b0 + 1) as f32 * side);
                    (low - a).max(a - high).max(0.0)
                };
                let d = off(eye.x, bi).hypot(off(eye.y, bj));
                if d <= self.reach {
                    wanted.push((d as f64, [bi, bj], ()));
                }
            }
        }
        super::stream::nearest_first(&mut wanted);
        // Rows of the nearest blocks while the budget lasts, one at least.
        let mut wanted = wanted.into_iter().map(|(_, b, ())| b);
        let mut rows = 0;
        loop {
            if rows > 0 && began.elapsed().as_secs_f32() * 1000.0 >= look_ms {
                break;
            }
            let (b, j, mut block) = match self.looking.take() {
                Some(l) => l,
                None => match wanted.next() {
                    Some(b) => (b, b[1] * BLOCK_CELLS, Block::default()),
                    None => break,
                },
            };
            self.look_row(world, b, j, &mut block);
            rows += 1;
            if j + 1 < (b[1] + 1) * BLOCK_CELLS {
                self.looking = Some((b, j + 1, block));
            } else {
                self.blocks.insert(b, block);
                self.changed = true;
            }
        }
        let stands = self.made_at.is_some_and(|at| at.distance(eye) < STANDS);
        if stands && !self.changed {
            return None;
        }
        self.made_at = Some(eye);
        self.changed = false;
        Some(self.runs(eye))
    }

    /// The things of the blocks held that grow for an eye at `eye`, by block and model,
    /// each risen as far as its distance says.
    fn runs(&mut self, eye: Vec3) -> Vec<Grown> {
        let mut out = Vec::new();
        let mut grown = 0;
        let mut held = 0;
        let models = self.keys.len();
        for block in self.blocks.values() {
            held += block.things.len();
            let start = out.len();
            out.extend((0..models).map(|m| Grown {
                model: m as u8,
                low: [f32::MAX; 3],
                high: [f32::MIN; 3],
                things: Vec::new(),
            }));
            for c in &block.things {
                let d = Vec3::from(c.foot).distance(eye) / UNITS_PER_METRE;
                if d >= c.appears {
                    continue;
                }
                let risen = ((c.appears - d) / GROW_M).min(1.0);
                let run = &mut out[start + c.model as usize];
                for a in 0..3 {
                    run.low[a] = run.low[a].min(c.foot[a]);
                    run.high[a] = run.high[a].max(c.foot[a]);
                }
                run.things
                    .push(Instance::grown(c.foot, c.scale * risen, c.yaw));
                grown += 1;
            }
        }
        out.retain(|r| !r.things.is_empty());
        self.grown = grown;
        self.held = held;
        out
    }
}

/// How far from the eye a thing of `row` whose share is `of_density` (its share over a
/// cell's area) grows, metres: the distance at which the row's density falls to it (the
/// density falls with the distance, `Table::density`); 0 where it grows nowhere.
fn appears_m(table: &Table, row: &gm_content::cover::Ground, of_density: f32) -> f32 {
    let grows = |d: f32| of_density < table.density(row, d);
    if !grows(0.0) {
        return 0.0;
    }
    let (mut near, mut far) = (0.0f32, row.gone_m.max(0.0));
    if grows(far) {
        return far;
    }
    for _ in 0..24 {
        let mid = 0.5 * (near + far);
        if grows(mid) {
            near = mid;
        } else {
            far = mid;
        }
    }
    near
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A meadow of 256 m a side about the origin: level grass, nothing on it.
    fn meadow() -> LandWorld {
        let mut tiles = Vec::new();
        for r in -2..2 {
            for c in -2..2 {
                let tile = gm_land::Tile::flat([c, r], 2048, 128, 0).unwrap();
                let data = gm_land::file::TileData {
                    kinds: vec![0; 16 * 16],
                    ..Default::default()
                };
                tiles.push((tile, data));
            }
        }
        LandWorld::from_parts(gm_land::Parts {
            tiles,
            pieces: Vec::new(),
            zones: Vec::new(),
            waters: Vec::new(),
            places: Vec::new(),
        })
        .unwrap()
    }

    /// Review RV6, finding 4: the blocks are looked at within a frame's budget, a row at a
    /// time (sixty blocks at once were 65 ms on the first frame), and a frame whose eye
    /// stands and whose blocks did not change makes nothing new.
    #[test]
    fn the_cover_is_looked_at_within_a_frames_budget_and_stands_while_the_eye_does() {
        let world = meadow();
        let mut cover = Cover::new(table(), &["bo_grass".to_string()], false);
        let eye = Vec3::new(0.0, 0.0, 0.0);
        let (mut frames, mut grown) = (0, 0);
        loop {
            // No budget: a frame looks at one row, whatever the machine's clock says.
            let held = cover.blocks.len();
            if let Some(runs) = cover.grow_within(&world, eye, 0.0) {
                grown = runs.iter().map(|r| r.things.len()).sum();
            }
            if cover.looking.is_none() && cover.blocks.len() == held {
                break; // No row was left to look at.
            }
            frames += 1;
            assert!(frames < 100_000, "the blocks were never all looked at");
        }
        // About sixty blocks of sixteen rows, a row a frame: no frame looks at them all.
        assert!(frames > 20 * 16, "{frames} frames");
        assert!(grown > 1_000, "{grown} things grown about the eye");
        assert_eq!(cover.grow(&world, eye), None, "the eye stands");
        let moved = cover.grow(&world, eye + Vec3::new(5.0 * UNITS_PER_METRE, 0.0, 0.0));
        assert!(moved.is_some(), "the eye moved 5 m");
    }

    /// On an adapter that is a CPU nothing grows past the band a tree is drawn as its model
    /// there, and what grows near its end rises from the ground towards it.
    #[test]
    fn on_a_cpu_the_cover_grows_no_farther_than_a_trees_model() {
        let world = meadow();
        let mut cover = Cover::new(table(), &["bo_grass".to_string()], true);
        assert_eq!(cover.reach, CPU_REACH);
        let eye = Vec3::new(0.0, 0.0, 0.0);
        // Until every block is looked at (a frame that finished no block makes nothing new).
        let all = |c: &mut Cover| while c.grow(&world, eye).is_some() || c.looking.is_some() {};
        all(&mut cover);
        let things: Vec<&Candidate> = cover.blocks.values().flat_map(|b| &b.things).collect();
        assert!(!things.is_empty());
        assert!(
            things
                .iter()
                .all(|c| c.appears <= CPU_REACH / UNITS_PER_METRE)
        );
        let far = cover.runs(eye).iter().flat_map(|r| r.things.iter()).count();
        let mut whole = Cover::new(table(), &["bo_grass".to_string()], false);
        all(&mut whole);
        let near = whole.runs(eye).iter().flat_map(|r| r.things.iter()).count();
        assert!(far * 3 < near, "{far} things on a CPU against {near}");
    }

    /// Review RV6, finding 1: nothing comes or goes at its whole size. A thing grows to
    /// the distance where the density falls to its share, and is whole only `GROW_M`
    /// nearer than that.
    #[test]
    fn a_thing_rises_from_the_ground_as_the_eye_comes_and_sinks_as_it_goes() {
        let t = table();
        let area = t.cell_m * t.cell_m;
        for row in &t.ground {
            for k in 1..40 {
                let share = row.feet * area * k as f32 / 40.0;
                let at = appears_m(&t, row, share / area);
                if at <= 0.0 {
                    continue;
                }
                // Grown nearer than its distance, not past it.
                assert!(
                    share < t.density(row, at - 0.01) * area || at < 0.02,
                    "{} {share}",
                    row.kind
                );
                assert!(
                    share >= t.density(row, at + 0.01) * area,
                    "{} {share}",
                    row.kind
                );
            }
        }
        let mut cover = Cover::new(t, &["bo_grass".to_string()], false);
        let c = Candidate {
            foot: [0.0, 0.0, 0.0],
            share: 0.1,
            appears: 20.0,
            row: 0,
            model: 0,
            scale: 1.0,
            yaw: 0.0,
        };
        cover.blocks.insert([1000, 1000], Block { things: vec![c] });
        let scale_at = |cover: &mut Cover, metres: f32| {
            let runs = cover.runs(Vec3::new(metres * UNITS_PER_METRE, 0.0, 0.0));
            runs.iter()
                .flat_map(|r| &r.things)
                .map(|i| i.scale())
                .next()
        };
        assert_eq!(scale_at(&mut cover, 21.0), None);
        let s = scale_at(&mut cover, 19.0).unwrap();
        assert!(s > 0.2 && s < 0.3, "{s}");
        assert!((scale_at(&mut cover, 15.0).unwrap() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn a_cells_hash_is_the_same_every_time_and_spread_over_its_range() {
        assert_eq!(hash(12, -7, 3), hash(12, -7, 3));
        assert_ne!(hash(12, -7, 3), hash(-7, 12, 3));
        let n = 10_000;
        let under: usize = (0..n)
            .filter(|k| unit(hash(k % 100, k / 100, 0x434F_5645)) < 0.4)
            .count();
        assert!((3_700..4_300).contains(&under), "{under}");
    }

    #[test]
    fn the_committed_table_grows_the_meadow_thickest_at_the_feet_and_nothing_past_its_reach() {
        let t = table();
        let meadow = t.ground.iter().find(|g| g.kind == "bo_grass").unwrap();
        assert!(t.density(meadow, 4.0) > t.density(meadow, 40.0));
        assert_eq!(t.density(meadow, meadow.gone_m), 0.0);
        let palette = vec!["bo_road".to_string(), "bo_grass".to_string()];
        let cover = Cover::new(t, &palette, false);
        assert_eq!(cover.by_kind[0], None);
        assert!(cover.by_kind[1].is_some());
        // The shares of a row end at the whole.
        let row = cover.by_kind[1].unwrap() as usize;
        assert!((cover.picks[row].last().unwrap().1 - 1.0).abs() < 1e-5);
    }
}
