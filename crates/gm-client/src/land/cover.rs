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
//! - **By block** of 16 m: a block's cells are looked at once, when it comes within reach,
//!   nearest first and a few a frame; it is let go past its reach and a block.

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
/// The most blocks looked at in a frame once the first frame's are.
const BLOCKS_A_FRAME: usize = 6;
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
    /// The grower of a land whose palette's keys are `palette`.
    pub fn new(table: Table, palette: &[String]) -> Cover {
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
        let reach = table.ground.iter().map(|g| g.gone_m).fold(0.0, f32::max) * UNITS_PER_METRE;
        Cover {
            cell: table.cell_m * UNITS_PER_METRE,
            table,
            by_kind,
            picks,
            keys,
            reach,
            blocks: HashMap::new(),
            grown: 0,
            held: 0,
        }
    }

    fn block_side(&self) -> f32 {
        self.cell * BLOCK_CELLS as f32
    }

    /// What the cells of block `b` may grow, asked of the world a body walks on.
    fn look(&self, world: &LandWorld, b: [i32; 2]) -> Block {
        let mut block = Block::default();
        let steep = self.table.steep_deg.to_radians().tan();
        let area = self.table.cell_m * self.table.cell_m;
        let probe = self.cell * 0.25;
        for j in b[1] * BLOCK_CELLS..(b[1] + 1) * BLOCK_CELLS {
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
                    appears: appears_m(&self.table, g, share / area),
                    row,
                    model,
                    scale: range[0] + (range[1] - range[0]) * unit(hash(i, j, 4)),
                    yaw: unit(hash(i, j, 5)) * std::f32::consts::TAU,
                });
            }
        }
        block
    }

    /// The frame's grown things about the eye at `eye`: the blocks within reach looked at
    /// (all of them on the first frame or after a jump, else a few, nearest first), those
    /// past it let go, and the things whose share is under their row's density at their
    /// distance, by block and model.
    pub fn grow(&mut self, world: &LandWorld, eye: Vec3) -> Vec<Grown> {
        let side = self.block_side();
        let keep = self.reach + side;
        self.blocks.retain(|b, _| {
            let mid = [(b[0] as f32 + 0.5) * side, (b[1] as f32 + 0.5) * side];
            (mid[0] - eye.x).hypot(mid[1] - eye.y) <= keep + side
        });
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
        let mut wanted: Vec<(f32, [i32; 2])> = Vec::new();
        for bj in lo[1]..=hi[1] {
            for bi in lo[0]..=hi[0] {
                if self.blocks.contains_key(&[bi, bj]) {
                    continue;
                }
                // How far the eye is from the block's square.
                let off = |a: f32, b0: i32| {
                    let (low, high) = (b0 as f32 * side, (b0 + 1) as f32 * side);
                    (low - a).max(a - high).max(0.0)
                };
                let d = off(eye.x, bi).hypot(off(eye.y, bj));
                if d <= self.reach {
                    wanted.push((d, [bi, bj]));
                }
            }
        }
        wanted.sort_by(|a, b| a.0.total_cmp(&b.0));
        let first = self.blocks.is_empty();
        let take = if first { wanted.len() } else { BLOCKS_A_FRAME };
        for (_, b) in wanted.into_iter().take(take) {
            let block = self.look(world, b);
            self.blocks.insert(b, block);
        }
        self.runs(eye)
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
        let mut cover = Cover::new(t, &["bo_grass".to_string()]);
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
        let cover = Cover::new(t, &palette);
        assert_eq!(cover.by_kind[0], None);
        assert!(cover.by_kind[1].is_some());
        // The shares of a row end at the whole.
        let row = cover.by_kind[1].unwrap() as usize;
        assert!((cover.picks[row].last().unwrap().1 - 1.0).abs() < 1e-5);
    }
}
