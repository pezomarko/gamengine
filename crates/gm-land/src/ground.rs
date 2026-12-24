//! Land in one frame (docs/WORLD.md 3): a sparse grid of tiles of one side and one spacing.
//! The frame's origin is a tile corner, so every tile's corner is a whole number of units
//! and a position near a tile moves into the tile's own coordinates by an exact subtraction.

use thiserror::Error;

use crate::tile::{Tile, check_grid};

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum GroundError {
    #[error("Land needs at least one tile.")]
    Empty,
    #[error(
        "The tile at column {column}, row {row} is {side} units a side with heights \
         {spacing} apart, where the land's first tile is {first_side} and {first_spacing}."
    )]
    Mixed {
        column: i32,
        row: i32,
        side: u32,
        spacing: u32,
        first_side: u32,
        first_spacing: u32,
    },
    #[error("Two tiles are at column {column}, row {row}.")]
    Twice { column: i32, row: i32 },
    #[error(
        "The tile at column {column}, row {row} and the one {towards} of it disagree at \
         corner {k} of their shared edge: {here} against {there} quarter units."
    )]
    Seam {
        column: i32,
        row: i32,
        towards: &'static str,
        k: u32,
        here: i32,
        there: i32,
    },
}

/// Tiles in one frame, in order of row, then column.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ground {
    side: u32,
    spacing: u32,
    tiles: Vec<Tile>,
    /// The lowest column and row of any tile, and the highest.
    low: [i32; 2],
    high: [i32; 2],
    /// The tiles the land lists that this ground does not hold (docs/WORLD.md 4), by row,
    /// then column, each once; none unless the ground was told its land's tiles.
    unheld: Vec<[i32; 2]>,
    /// For each of them, the sides it shares with another of them: bit 0 its west side, 1
    /// its east, 2 its south, 3 its north.
    shared: Vec<u8>,
}

impl Ground {
    /// The tiles as one land; refused if they differ in side or spacing, overlap, or do not
    /// meet along a shared edge.
    pub fn new(mut tiles: Vec<Tile>) -> Result<Ground, GroundError> {
        let first = tiles.first().ok_or(GroundError::Empty)?;
        let (side, spacing) = (first.side(), first.spacing());
        for t in &tiles {
            if (t.side(), t.spacing()) != (side, spacing) {
                return Err(GroundError::Mixed {
                    column: t.at()[0],
                    row: t.at()[1],
                    side: t.side(),
                    spacing: t.spacing(),
                    first_side: side,
                    first_spacing: spacing,
                });
            }
        }
        tiles.sort_by_key(|t| (t.at()[1], t.at()[0]));
        if let Some(w) = tiles.windows(2).find(|w| w[0].at() == w[1].at()) {
            let [column, row] = w[0].at();
            return Err(GroundError::Twice { column, row });
        }
        let span = |a: usize| {
            let of = tiles.iter().map(|t| t.at()[a]);
            (of.clone().min().unwrap_or(0), of.max().unwrap_or(0))
        };
        let ((x0, x1), (y0, y1)) = (span(0), span(1));
        let ground = Ground {
            side,
            spacing,
            tiles,
            low: [x0, y0],
            high: [x1, y1],
            unheld: Vec::new(),
            shared: Vec::new(),
        };
        for t in &ground.tiles {
            ground.check_seams(t)?;
        }
        Ok(ground)
    }

    /// Every tile's side, in units.
    pub fn side(&self) -> u32 {
        self.side
    }

    /// How far apart every tile's heights are, in units.
    pub fn spacing(&self) -> u32 {
        self.spacing
    }

    /// The tiles, in order of row, then column.
    pub fn tiles(&self) -> &[Tile] {
        &self.tiles
    }

    /// The same ground, told the tiles its land lists (a manifest's): those of them it does
    /// not hold have not come yet, and each stands solid over its whole square at every
    /// height until it does, so a sweep that reaches one is stopped at its side, as by a wall
    /// (docs/WORLD.md 4). A place the land does not list stays open, as the land's end is.
    /// A ground that holds every tile listed, or was told nothing, has none: the zone's.
    /// Tiles listed twice, held, or past the land's reach count for nothing.
    pub fn with_listed(mut self, listed: impl IntoIterator<Item = [i32; 2]>) -> Ground {
        let mut unheld: Vec<[i32; 2]> = listed
            .into_iter()
            .filter(|&at| {
                self.index(at).is_none() && check_grid(at, self.side, self.spacing).is_ok()
            })
            .collect();
        unheld.sort_by_key(|at| (at[1], at[0]));
        unheld.dedup();
        let has = |column: i32, row: i32| {
            unheld
                .binary_search_by_key(&(row, column), |t| (t[1], t[0]))
                .is_ok()
        };
        self.shared = unheld
            .iter()
            .map(|&[c, r]| {
                u8::from(has(c - 1, r))
                    | u8::from(has(c + 1, r)) << 1
                    | u8::from(has(c, r - 1)) << 2
                    | u8::from(has(c, r + 1)) << 3
            })
            .collect();
        self.unheld = unheld;
        self
    }

    /// The tiles the land lists that this ground does not hold, by row, then column.
    pub fn unheld(&self) -> &[[i32; 2]] {
        &self.unheld
    }

    /// Which sides each of [`Ground::unheld`] shares with another of them.
    pub(crate) fn unheld_shared(&self) -> &[u8] {
        &self.shared
    }

    /// Whether the land lists a tile at a column and row that this ground does not hold.
    pub(crate) fn is_unheld(&self, at: [i32; 2]) -> bool {
        !self.unheld.is_empty()
            && self
                .unheld
                .binary_search_by_key(&(at[1], at[0]), |t| (t[1], t[0]))
                .is_ok()
    }

    /// The lowest column and row any tile is at, and the highest: a sweep looks for tiles
    /// no farther, wherever it goes.
    pub(crate) fn extent(&self) -> ([i32; 2], [i32; 2]) {
        (self.low, self.high)
    }

    /// The tile at a column and row of the grid.
    pub fn tile(&self, at: [i32; 2]) -> Option<&Tile> {
        self.index(at).map(|k| &self.tiles[k])
    }

    /// The index in [`Ground::tiles`] of the tile at a column and row.
    pub fn index(&self, at: [i32; 2]) -> Option<usize> {
        self.tiles
            .binary_search_by_key(&(at[1], at[0]), |t| (t.at()[1], t.at()[0]))
            .ok()
    }

    /// The ground's height at `(x, y)` in the land's frame; `None` where there is no tile or
    /// a hole.
    pub fn height_at(&self, x: f32, y: f32) -> Option<f32> {
        let side = self.side as f32;
        let at = [(x / side).floor() as i32, (y / side).floor() as i32];
        let t = self.tile(at)?;
        let [cx, cy] = t.corner();
        t.height_at(x - cx as f32, y - cy as f32)
    }

    /// The tile's east and north edges against its neighbours'.
    fn check_seams(&self, t: &Tile) -> Result<(), GroundError> {
        let n = t.cells();
        let [column, row] = t.at();
        let seam = |towards, k, here: i32, there: i32| {
            if here == there {
                Ok(())
            } else {
                Err(GroundError::Seam {
                    column,
                    row,
                    towards,
                    k,
                    here,
                    there,
                })
            }
        };
        if let Some(east) = self.tile([column + 1, row]) {
            for k in 0..=n {
                seam("east", k, t.quarters(n, k), east.quarters(0, k))?;
            }
        }
        if let Some(north) = self.tile([column, row + 1]) {
            for k in 0..=n {
                seam("north", k, t.quarters(k, n), north.quarters(k, 0))?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiles_meet_in_one_frame_whose_origin_is_a_tile_corner() {
        let ramp = |at| Tile::from_fn(at, 512, 32, |x, _| (x + 10_000) as i32).unwrap();
        let g = Ground::new(vec![ramp([0, 0]), ramp([-1, 0]), ramp([0, -1])]).unwrap();
        let order: Vec<[i32; 2]> = g.tiles().iter().map(Tile::at).collect();
        assert_eq!(order, [[0, -1], [-1, 0], [0, 0]]);
        assert_eq!(g.height_at(-0.25, 3.0), Some((-0.25 + 10_000.0) / 4.0));
        assert_eq!(g.height_at(100.0, -300.0), Some(10_100.0 / 4.0));
        assert_eq!(g.height_at(-100.0, -300.0), None);
    }

    #[test]
    fn tiles_that_do_not_meet_or_do_not_match_are_refused() {
        let flat = |at, q| Tile::flat(at, 256, 64, q).unwrap();
        let seam = Ground::new(vec![flat([0, 0], 0), flat([1, 0], 4)]);
        assert!(matches!(
            seam,
            Err(GroundError::Seam {
                towards: "east",
                ..
            })
        ));
        let north = Ground::new(vec![flat([0, 0], 0), flat([0, 1], 4)]);
        assert!(matches!(
            north,
            Err(GroundError::Seam {
                towards: "north",
                ..
            })
        ));
        let twice = Ground::new(vec![flat([2, 3], 0), flat([2, 3], 0)]);
        assert_eq!(twice, Err(GroundError::Twice { column: 2, row: 3 }));
        let mixed = Ground::new(vec![
            flat([0, 0], 0),
            Tile::flat([5, 5], 256, 32, 0).unwrap(),
        ]);
        assert!(matches!(mixed, Err(GroundError::Mixed { .. })));
        assert_eq!(Ground::new(Vec::new()), Err(GroundError::Empty));
        // Apart, they need not match.
        assert!(Ground::new(vec![flat([0, 0], 0), flat([2, 0], 4)]).is_ok());
        let e = seam.unwrap_err().to_string();
        assert!(e.starts_with(char::is_uppercase) && e.ends_with('.'), "{e}");
    }
}
