//! The heightfield tile (docs/WORLD.md 2.1).
//!
//! A tile is a square of the land's grid: `cells` by `cells` square cells `spacing` units
//! apart, with a height at each of the `(cells + 1)²` corners (the edge rows are shared with
//! the neighbours). A height is a whole number of the tile's step, stored as a u16 over a
//! base of the tile's own, so every height is an exact f32. The step is a quarter unit, or a
//! half unit on a tile that rises more than a quarter unit's u16 holds (512 m): its
//! [`Scale`]. Each cell is two triangles, split along the
//! diagonal from its south-west corner to its north-east corner: the lower triangle (south
//! and east of the diagonal) and the upper one. A cell can be a hole: there the land is not.
//!
//! Columns run east (x), rows run north (y). The tile at column `c`, row `r` has its
//! south-west corner at `(c * side, r * side)` in the land's frame (docs/WORLD.md 3).

use glam::Vec3;
use thiserror::Error;

/// The finest step of a height, in units.
pub const QUARTER: f32 = 0.25;
/// The most cells a tile has along a side.
pub const MAX_CELLS: u32 = 1024;
/// The longest side a tile can have, in units (2 km).
pub const MAX_SIDE: u32 = 65_536;
/// How far a tile's corner may lie from the frame's origin, in units: positions in quarter
/// units are exact in f32 up to here (docs/WORLD.md 3).
pub const MAX_REACH: i64 = 1 << 22;
/// The highest (and, negated, the lowest) height, in quarter units: exact as an f32.
pub const MAX_QUARTERS: i32 = (1 << 24) - 1;
/// The most a tile of quarter units may rise over its base, in quarter units (512 m).
pub const MAX_RISE: i32 = u16::MAX as i32;
/// The most a tile of half units may rise over its base, in quarter units (1,024 m).
pub const MAX_HALF_RISE: i32 = 2 * MAX_RISE;

/// The step of a tile's heights.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Scale {
    /// Quarter units: a tile rises 512 m at most. Every tile that fits is written so.
    #[default]
    Quarter,
    /// Half units: a tile rises 1,024 m at most (the mountain faces of the world).
    Half,
}

impl Scale {
    /// The step in quarter units: 1 or 2.
    pub const fn quarters(self) -> i32 {
        match self {
            Scale::Quarter => 1,
            Scale::Half => 2,
        }
    }

    /// The step in units: 0.25 or 0.5, exact.
    pub const fn units(self) -> f32 {
        match self {
            Scale::Quarter => 0.25,
            Scale::Half => 0.5,
        }
    }

    /// The most a tile of this scale rises over its base, in quarter units.
    pub const fn max_rise(self) -> i32 {
        MAX_RISE * self.quarters()
    }
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum TileError {
    #[error("A tile's side is {0} units; it must be between 1 and 65,536.")]
    Side(u32),
    #[error(
        "A tile's side, {side} units, must be a whole number of cells of its spacing, \
         {spacing} units, and at most 1,024 of them."
    )]
    Spacing { side: u32, spacing: u32 },
    #[error(
        "The tile at column {column}, row {row} would reach more than 4,194,304 units from \
         the land's origin."
    )]
    Reach { column: i32, row: i32 },
    #[error("A tile of {cells} cells a side has {expected} heights; {got} were given.")]
    Samples {
        cells: u32,
        expected: usize,
        got: usize,
    },
    #[error(
        "A height of {0} quarter units is outside the land's range of 16,777,215 either side \
         of zero."
    )]
    Height(i32),
    #[error(
        "The tile's heights rise {rise} quarter units from their lowest to their highest; a \
         tile holds at most 65,535 in quarter units (512 m), or 131,070 in half units \
         (1,024 m)."
    )]
    Rise { rise: i64 },
    #[error(
        "The tile rises more than 512 m, so its heights must be whole half units; a height of \
         {0} quarter units is not."
    )]
    HalfUnits(i32),
}

/// One tile of land: its place, its grid and its heights.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tile {
    at: [i32; 2],
    side: u32,
    spacing: u32,
    /// The step of `base` and `rise`.
    scale: Scale,
    /// The lowest height, in the tile's steps.
    base: i32,
    /// Each corner's height over `base`, in the tile's steps, row by row from the south-west.
    rise: Vec<u16>,
    /// One bit a cell, row by row from the south-west; empty when the tile has no hole.
    holes: Vec<u64>,
}

impl Tile {
    /// A tile from every corner's height in quarter units, row by row from the south-west
    /// corner (`(cells + 1)²` of them), in quarter units when they rise 512 m at most and in
    /// half units else (the heights must then be whole half units).
    pub fn new(at: [i32; 2], side: u32, spacing: u32, quarters: &[i32]) -> Result<Tile, TileError> {
        let (low, high) = (
            quarters.iter().copied().min().unwrap_or(0),
            quarters.iter().copied().max().unwrap_or(0),
        );
        let scale = if i64::from(high) - i64::from(low) <= i64::from(MAX_RISE) {
            Scale::Quarter
        } else {
            Scale::Half
        };
        Tile::scaled(at, side, spacing, scale, quarters)
    }

    /// A tile of the given scale from every corner's height in quarter units, as
    /// [`Tile::new`]: each a whole number of the scale's steps, rising at most its range.
    pub fn scaled(
        at: [i32; 2],
        side: u32,
        spacing: u32,
        scale: Scale,
        quarters: &[i32],
    ) -> Result<Tile, TileError> {
        let cells = check_grid(at, side, spacing)?;
        let expected = samples(cells);
        if quarters.len() != expected {
            return Err(TileError::Samples {
                cells,
                expected,
                got: quarters.len(),
            });
        }
        if let Some(&q) = quarters
            .iter()
            .find(|q| q.unsigned_abs() > MAX_QUARTERS as u32)
        {
            return Err(TileError::Height(q));
        }
        let base = quarters.iter().copied().min().unwrap_or(0);
        let top = quarters.iter().copied().max().unwrap_or(0);
        let rise = i64::from(top) - i64::from(base);
        if rise > i64::from(scale.max_rise()) {
            return Err(TileError::Rise { rise });
        }
        let step = scale.quarters();
        if let Some(&q) = quarters.iter().find(|&&q| q % step != 0) {
            return Err(TileError::HalfUnits(q));
        }
        Ok(Tile {
            at,
            side,
            spacing,
            scale,
            base: base / step,
            rise: quarters
                .iter()
                .map(|&q| ((q - base) / step) as u16)
                .collect(),
            holes: Vec::new(),
        })
    }

    /// A tile whose heights `height(x, y)` gives in quarter units, for each corner at whole
    /// units `(x, y)` of the land's frame: a generator that is a function of the frame makes
    /// tiles that agree along their shared edges.
    pub fn from_fn(
        at: [i32; 2],
        side: u32,
        spacing: u32,
        mut height: impl FnMut(i64, i64) -> i32,
    ) -> Result<Tile, TileError> {
        let cells = check_grid(at, side, spacing)?;
        let (x0, y0) = (
            i64::from(at[0]) * i64::from(side),
            i64::from(at[1]) * i64::from(side),
        );
        let step = i64::from(spacing);
        let mut quarters = Vec::with_capacity(samples(cells));
        for j in 0..=i64::from(cells) {
            for i in 0..=i64::from(cells) {
                quarters.push(height(x0 + i * step, y0 + j * step));
            }
        }
        Tile::new(at, side, spacing, &quarters)
    }

    /// A level tile `quarters` quarter units high.
    pub fn flat(at: [i32; 2], side: u32, spacing: u32, quarters: i32) -> Result<Tile, TileError> {
        Tile::from_fn(at, side, spacing, |_, _| quarters)
    }

    /// The tile's column and row in the grid.
    pub fn at(&self) -> [i32; 2] {
        self.at
    }

    /// The tile's side, in units.
    pub fn side(&self) -> u32 {
        self.side
    }

    /// How far apart the heights are, in units.
    pub fn spacing(&self) -> u32 {
        self.spacing
    }

    /// Cells along a side.
    pub fn cells(&self) -> u32 {
        self.side / self.spacing
    }

    /// The south-west corner in the land's frame, in whole units.
    pub fn corner(&self) -> [i64; 2] {
        [
            i64::from(self.at[0]) * i64::from(self.side),
            i64::from(self.at[1]) * i64::from(self.side),
        ]
    }

    /// The step of the tile's heights.
    pub fn scale(&self) -> Scale {
        self.scale
    }

    /// The lowest height, in quarter units: the base the others are stored over.
    pub fn base(&self) -> i32 {
        self.base * self.scale.quarters()
    }

    /// The height of corner `(i, j)` in quarter units (`i` east, `j` north, `0..=cells`).
    pub fn quarters(&self, i: u32, j: u32) -> i32 {
        self.steps(self.rise[self.sample(i, j)]) * self.scale.quarters()
    }

    /// The height of corner `(i, j)` in units; exact.
    pub fn height(&self, i: u32, j: u32) -> f32 {
        self.unit(self.rise[self.sample(i, j)])
    }

    /// Every corner's height in quarter units, row by row from the south-west.
    pub fn to_quarters(&self) -> Vec<i32> {
        self.rise
            .iter()
            .map(|&r| self.steps(r) * self.scale.quarters())
            .collect()
    }

    /// The highest corner of cell `(i, j)` (`0..cells`), in units.
    pub fn cell_top(&self, i: u32, j: u32) -> f32 {
        let k = self.sample(i, j);
        let row = self.cells() as usize + 1;
        let top = self.rise[k]
            .max(self.rise[k + 1])
            .max(self.rise[k + row])
            .max(self.rise[k + row + 1]);
        self.unit(top)
    }

    /// Whether cell `(i, j)` is a hole.
    pub fn is_hole(&self, i: u32, j: u32) -> bool {
        let k = (j * self.cells() + i) as usize;
        self.holes
            .get(k / 64)
            .is_some_and(|w| (w >> (k % 64)) & 1 == 1)
    }

    /// Make cell `(i, j)` a hole, or ground again.
    pub fn set_hole(&mut self, i: u32, j: u32, hole: bool) {
        let cells = self.cells();
        assert!(
            i < cells && j < cells,
            "cell ({i}, {j}) is outside the tile"
        );
        let k = (j * cells + i) as usize;
        if self.holes.is_empty() {
            if !hole {
                return;
            }
            self.holes = vec![0; (cells as usize).pow(2).div_ceil(64)];
        }
        if hole {
            self.holes[k / 64] |= 1 << (k % 64);
        } else {
            self.holes[k / 64] &= !(1 << (k % 64));
            if self.holes.iter().all(|&w| w == 0) {
                self.holes.clear();
            }
        }
    }

    /// Whether any cell is a hole.
    pub fn has_holes(&self) -> bool {
        !self.holes.is_empty()
    }

    /// The ground's height at `(x, y)` in the tile's own coordinates (its south-west corner at
    /// the origin), on the cell's triangles; `None` outside the tile or over a hole.
    pub fn height_at(&self, x: f32, y: f32) -> Option<f32> {
        let side = self.side as f32;
        if !(0.0..=side).contains(&x) || !(0.0..=side).contains(&y) {
            return None;
        }
        let s = self.spacing as f32;
        let last = self.cells() - 1;
        let i = ((x / s) as u32).min(last);
        let j = ((y / s) as u32).min(last);
        if self.is_hole(i, j) {
            return None;
        }
        let (u, v) = ((x - i as f32 * s) / s, (y - j as f32 * s) / s);
        let [h00, h10, h01, h11] = self.cell_corners(i, j);
        Some(if u >= v {
            h00 + (h10 - h00) * u + (h11 - h10) * v
        } else {
            h00 + (h11 - h01) * u + (h01 - h00) * v
        })
    }

    /// The unit normal of a cell's lower (`upper == false`) or upper triangle, pointing up.
    pub fn normal(&self, i: u32, j: u32, upper: bool) -> Vec3 {
        let [h00, h10, h01, h11] = self.cell_corners(i, j);
        let s = self.spacing as f32;
        let n = if upper {
            Vec3::new(h01 - h11, h00 - h01, s)
        } else {
            Vec3::new(h00 - h10, h10 - h11, s)
        };
        n / (n.x * n.x + n.y * n.y + n.z * n.z).sqrt()
    }

    /// The heights of cell `(i, j)`'s corners in units: south-west, south-east, north-west,
    /// north-east.
    pub fn cell_corners(&self, i: u32, j: u32) -> [f32; 4] {
        let k = self.sample(i, j);
        let row = self.cells() as usize + 1;
        let h = |k: usize| self.unit(self.rise[k]);
        [h(k), h(k + 1), h(k + row), h(k + row + 1)]
    }

    /// Each corner's height over the base, in the tile's steps (as the file stores them).
    pub(crate) fn rises(&self) -> &[u16] {
        &self.rise
    }

    /// The base in the tile's steps (as the file stores it).
    pub(crate) fn base_steps(&self) -> i32 {
        self.base
    }

    /// A height in steps over the base, in steps from zero: a whole number under 2^24.
    fn steps(&self, rise: u16) -> i32 {
        self.base + i32::from(rise)
    }

    /// A height in steps over the base, in units: a whole number of steps times a power of
    /// two, so exact.
    fn unit(&self, rise: u16) -> f32 {
        self.steps(rise) as f32 * self.scale.units()
    }

    pub(crate) fn hole_words(&self) -> &[u64] {
        &self.holes
    }

    fn sample(&self, i: u32, j: u32) -> usize {
        (j as usize) * (self.cells() as usize + 1) + i as usize
    }
}

/// Corners in a tile of `cells` cells a side.
pub fn samples(cells: u32) -> usize {
    (cells as usize + 1).pow(2)
}

/// The cells a side of a valid grid, or why it is not one.
pub fn check_grid(at: [i32; 2], side: u32, spacing: u32) -> Result<u32, TileError> {
    if side == 0 || side > MAX_SIDE {
        return Err(TileError::Side(side));
    }
    if spacing == 0 || !side.is_multiple_of(spacing) || side / spacing > MAX_CELLS {
        return Err(TileError::Spacing { side, spacing });
    }
    let far = |a: i32| {
        let west = i64::from(a) * i64::from(side);
        west.abs() > MAX_REACH || (west + i64::from(side)).abs() > MAX_REACH
    };
    if far(at[0]) || far(at[1]) {
        return Err(TileError::Reach {
            column: at[0],
            row: at[1],
        });
    }
    Ok(side / spacing)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slope() -> Tile {
        // 4 cells of 32 units; rises 2 quarter units a unit east, 1 north.
        Tile::from_fn([0, 0], 128, 32, |x, y| (2 * x + y) as i32 * 4).unwrap()
    }

    #[test]
    fn every_height_is_an_exact_f32() {
        let q = [-MAX_QUARTERS, -1, 0, 1, 3, 4097, MAX_QUARTERS];
        for &v in &q {
            let t = Tile::flat([0, 0], 64, 64, v).unwrap();
            assert_eq!(t.height(0, 0) as f64, v as f64 / 4.0, "{v}");
        }
        assert_eq!(
            Tile::flat([0, 0], 64, 64, MAX_QUARTERS + 1),
            Err(TileError::Height(MAX_QUARTERS + 1))
        );
    }

    #[test]
    fn a_tile_keeps_its_heights_over_a_base_of_its_own() {
        let t = slope();
        assert_eq!(t.cells(), 4);
        assert_eq!(t.base(), 0);
        assert_eq!(t.quarters(4, 4), (2 * 128 + 128) * 4);
        assert_eq!(t.height(1, 0), 64.0);
        let q = t.to_quarters();
        assert_eq!(Tile::new([0, 0], 128, 32, &q).unwrap(), t);
        let high = Tile::flat([0, 0], 64, 32, 1_000_000).unwrap();
        assert_eq!(high.base(), 1_000_000);
        assert_eq!(high.height(2, 2), 250_000.0);
    }

    #[test]
    fn a_grid_that_does_not_divide_or_reaches_too_far_is_refused() {
        assert_eq!(
            Tile::flat([0, 0], 8000, 128, 0),
            Err(TileError::Spacing {
                side: 8000,
                spacing: 128
            })
        );
        assert_eq!(Tile::flat([0, 0], 0, 1, 0), Err(TileError::Side(0)));
        assert!(matches!(
            Tile::flat([600, 0], 8192, 128, 0),
            Err(TileError::Reach { .. })
        ));
        assert!(matches!(
            Tile::new([0, 0], 64, 32, &[0; 8]),
            Err(TileError::Samples { expected: 9, .. })
        ));
        // Past 512 m a tile is of half units, so its heights must be whole half units; past
        // 1,024 m it is refused.
        let odd = Tile::new([0, 0], 64, 64, &[0, 0, 0, MAX_RISE + 2]);
        assert_eq!(odd, Err(TileError::HalfUnits(MAX_RISE + 2)));
        let rise = Tile::new([0, 0], 64, 64, &[0, 0, 0, MAX_HALF_RISE + 2]);
        assert_eq!(rise, Err(TileError::Rise { rise: 131_072 }));
        let quarter = Tile::scaled([0, 0], 64, 64, Scale::Quarter, &[0, 0, 0, MAX_RISE + 1]);
        assert_eq!(quarter, Err(TileError::Rise { rise: 65_536 }));
        for e in [
            TileError::Side(0),
            TileError::Rise { rise: 7 },
            TileError::HalfUnits(3),
        ] {
            let s = e.to_string();
            assert!(s.starts_with(char::is_uppercase) && s.ends_with('.'), "{s}");
        }
    }

    #[test]
    fn height_at_lies_on_the_two_triangles_of_a_cell() {
        let t = slope();
        // A plane is its own triangulation: anywhere on it, x and y give the height.
        for (x, y) in [
            (0.0, 0.0),
            (10.5, 3.25),
            (31.0, 31.0),
            (96.0, 100.0),
            (128.0, 128.0),
        ] {
            assert_eq!(t.height_at(x, y), Some(2.0 * x + y), "{x} {y}");
        }
        assert_eq!(t.height_at(-0.5, 3.0), None);
        // A cell whose north-east corner alone is raised: the lower triangle rises along the
        // diagonal and the east edge, the upper one along the diagonal and the north edge.
        let mut q = vec![0; 9];
        q[4] = 64 * 4; // corner (1, 1)
        let peak = Tile::new([0, 0], 64, 32, &q).unwrap();
        assert_eq!(peak.height_at(16.0, 16.0), Some(32.0));
        assert_eq!(peak.height_at(32.0, 16.0), Some(32.0));
        assert_eq!(peak.height_at(16.0, 32.0), Some(32.0));
        assert_eq!(peak.height_at(16.0, 0.0), Some(0.0));
        assert_eq!(
            peak.normal(0, 0, false),
            Vec3::new(0.0, -2.0, 1.0).normalize()
        );
        assert_eq!(
            peak.normal(0, 0, true),
            Vec3::new(-2.0, 0.0, 1.0).normalize()
        );
    }

    #[test]
    fn a_hole_is_a_cell_without_ground() {
        let mut t = Tile::flat([0, 0], 256, 32, 40).unwrap();
        assert!(!t.has_holes());
        t.set_hole(3, 5, true);
        assert!(t.is_hole(3, 5) && !t.is_hole(5, 3) && t.has_holes());
        assert_eq!(t.height_at(3.0 * 32.0 + 1.0, 5.0 * 32.0 + 1.0), None);
        assert_eq!(t.height_at(1.0, 1.0), Some(10.0));
        t.set_hole(3, 5, false);
        assert!(!t.has_holes());
        assert_eq!(t, Tile::flat([0, 0], 256, 32, 40).unwrap());
    }
}
