//! Each node's height rounded once to its tile's step (W5 1.1, 2.14; docs/WORLD.md 2.1):
//! quarter units, half away from zero; on a tile that rises more than a quarter unit's u16
//! holds (512 m), half units, the tile's edges included, so its neighbours share them.

use std::collections::BTreeSet;

use anyhow::{Result, bail};
use gm_land::tile::{MAX_HALF_RISE, MAX_RISE};

use super::ground::{Ground, Sheet};

/// The rounded heights of the sheet's nodes and which tiles are of half units.
pub struct Heights {
    /// Quarter units, a node.
    pub q: Vec<i32>,
    /// The tiles of half units, by column and row.
    pub half: BTreeSet<[i32; 2]>,
}

/// The nodes of a tile: its first column and row of nodes on the sheet.
pub fn tile_nodes(sheet: &Sheet, at: [i32; 2]) -> (usize, usize) {
    let per = sheet.per_tile();
    (
        (at[0] - sheet.columns[0]) as usize * per,
        (at[1] - sheet.rows[0]) as usize * per,
    )
}

/// Every tile of the sheet, by row, then column.
pub fn tiles(sheet: &Sheet) -> Vec<[i32; 2]> {
    let mut all = Vec::new();
    for r in sheet.rows[0]..=sheet.rows[1] {
        for c in sheet.columns[0]..=sheet.columns[1] {
            all.push([c, r]);
        }
    }
    all
}

fn rise(sheet: &Sheet, q: &[i32], at: [i32; 2]) -> i64 {
    let per = sheet.per_tile();
    let (i0, j0) = tile_nodes(sheet, at);
    let (mut lo, mut hi) = (i32::MAX, i32::MIN);
    for j in j0..=j0 + per {
        for i in i0..=i0 + per {
            let v = q[sheet.idx(i, j)];
            lo = lo.min(v);
            hi = hi.max(v);
        }
    }
    i64::from(hi) - i64::from(lo)
}

pub fn round(g: &Ground) -> Result<Heights> {
    let sheet = &g.sheet;
    let mut q: Vec<i32> = g.z.iter().map(|z| (z * 128.0).round() as i32).collect();
    let mut half = BTreeSet::new();
    loop {
        let new: Vec<[i32; 2]> = tiles(sheet)
            .into_iter()
            .filter(|at| !half.contains(at) && rise(sheet, &q, *at) > i64::from(MAX_RISE))
            .collect();
        if new.is_empty() {
            break;
        }
        let per = sheet.per_tile();
        for at in new {
            let (i0, j0) = tile_nodes(sheet, at);
            for j in j0..=j0 + per {
                for i in i0..=i0 + per {
                    let n = sheet.idx(i, j);
                    q[n] = 2 * (g.z[n] * 64.0).round() as i32;
                }
            }
            half.insert(at);
        }
    }
    for at in &half {
        let r = rise(sheet, &q, *at);
        if r > i64::from(MAX_HALF_RISE) {
            bail!(
                "the tile at column {}, row {} rises {r} quarter units; a tile of half units \
                 holds {MAX_HALF_RISE}",
                at[0],
                at[1]
            );
        }
    }
    Ok(Heights { q, half })
}
