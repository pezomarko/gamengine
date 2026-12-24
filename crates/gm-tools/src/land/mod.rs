//! `gm-tools land`: the generator of land (docs/WORLD.md 15). `land build pair --out DIR`
//! writes the test pair, Quarry Hills and the City (study W5), as a land's directory from
//! its inputs in `assets/land/pair/`; the same inputs give the same bytes on every run.

// What the ground keeps for the solids, the checks and the picture (the next commits).
#![allow(dead_code)]

mod geom;
mod ground;
mod heights;
mod inputs;
mod kinds;

use std::path::{Path, PathBuf};
use std::time::Instant;

use anyhow::{Context, Result};
use clap::Subcommand;
use gm_land::Tile;
use gm_land::file::TileData;
use gm_land::land::{Paint, Source};
use gm_land::regions::{Water, Zone};

use geom::{P, dist};
use ground::Ground;
use heights::Heights;
use inputs::Inputs;
use kinds::Kinds;

#[derive(Subcommand)]
pub enum LandCmd {
    /// Write a land from its inputs (`assets/land/<name>/`) into a directory.
    Build {
        /// The land: `pair`, the test pair of Quarry Hills and the City.
        name: String,
        #[arg(long)]
        out: PathBuf,
        /// The inputs' directory (default: assets/land/<name>).
        #[arg(long)]
        inputs: Option<PathBuf>,
    },
}

pub fn run(cmd: LandCmd) -> Result<()> {
    match cmd {
        LandCmd::Build { name, out, inputs } => {
            let dir = inputs.unwrap_or_else(|| Path::new("assets/land").join(&name));
            let t0 = Instant::now();
            let built = build(&dir)?;
            let hash = built.source.write(&out)?;
            println!(
                "land build {name}: {} tiles ({} of half units) into {}, hash {hash:#018x}, {:.1} s",
                built.source.tiles.len(),
                built.heights.half.len(),
                out.display(),
                t0.elapsed().as_secs_f64()
            );
            Ok(())
        }
    }
}

/// A land as built, with what was built it from (for the checks and the tests).
pub struct Built {
    pub inputs: Inputs,
    pub ground: Ground,
    pub heights: Heights,
    pub source: Source,
}

/// Build the land whose inputs are in `dir`.
pub fn build(dir: &Path) -> Result<Built> {
    let inputs = Inputs::load(dir)?;
    let ground = Ground::build(&inputs).context("the ground")?;
    let heights = heights::round(&ground)?;
    let kinds = Kinds::new(&inputs, &ground)?;
    let sheet = ground.sheet;
    let side = (sheet.tile * 32.0).round() as u32;
    let spacing = (sheet.step * 32.0).round() as u32;
    let per = sheet.per_tile();
    let mut tiles = Vec::new();
    for at in heights::tiles(&sheet) {
        let (i0, j0) = heights::tile_nodes(&sheet, at);
        let mut quarters = Vec::with_capacity((per + 1) * (per + 1));
        for j in j0..=j0 + per {
            for i in i0..=i0 + per {
                quarters.push(heights.q[sheet.idx(i, j)]);
            }
        }
        let tile = Tile::new(at, side, spacing, &quarters)
            .with_context(|| format!("the tile at column {}, row {}", at[0], at[1]))?;
        let mut cells = Vec::with_capacity(per * per);
        for j in j0..j0 + per {
            for i in i0..i0 + per {
                cells.push(kinds.of(&ground, &heights, i, j));
            }
        }
        tiles.push((
            tile,
            TileData {
                kinds: cells,
                ..TileData::default()
            },
        ));
    }
    let source = Source {
        side,
        spacing,
        tiles,
        zones: zones(&inputs)?,
        waters: waters(&inputs, &ground)?,
        palette: inputs
            .palette
            .iter()
            .map(|c| Paint {
                key: c.key.clone(),
                rgb: c.rgb,
            })
            .collect(),
        ..Source::default()
    };
    Ok(Built {
        inputs,
        ground,
        heights,
        source,
    })
}

/// The tiles of the pair (W5 1.2): those that touch Quarry Hills or the City, as the
/// reference finds them, a node every 16 m of the tile.
pub fn pair_tiles(g: &Ground) -> Vec<[i32; 2]> {
    let s = &g.sheet;
    let per = s.per_tile();
    heights::tiles(s)
        .into_iter()
        .filter(|&at| {
            let (i0, j0) = heights::tile_nodes(s, at);
            (0..=per).step_by(4).any(|b| {
                (0..=per).step_by(4).any(|a| {
                    let z = g.zone[s.idx(i0 + a, j0 + b)];
                    z == g.qh || z == g.city
                })
            })
        })
        .collect()
}

/// A point of metres in whole units.
fn units(p: P) -> [i32; 2] {
    [(p[0] * 32.0).round() as i32, (p[1] * 32.0).round() as i32]
}

/// The two zones of the pair (W5 7, 8): their outlines and their air, the one sun's keys too.
fn zones(inp: &Inputs) -> Result<Vec<Zone>> {
    let text = |v: &toml::Value| match v {
        toml::Value::String(s) => s.clone(),
        other => other.to_string(),
    };
    let bake: Vec<(String, String)> = inp
        .param(&["air", "bake"])?
        .as_table()
        .map(|t| t.iter().map(|(k, v)| (k.clone(), text(v))).collect())
        .unwrap_or_default();
    let mut out = Vec::new();
    for (id, key) in [("qh", "quarry_hills"), ("city", "city")] {
        let mut air: Vec<(String, String)> = inp
            .param(&["air", key])?
            .as_table()
            .map(|t| t.iter().map(|(k, v)| (k.clone(), text(v))).collect())
            .unwrap_or_default();
        air.extend(bake.iter().cloned());
        out.push(Zone {
            key: key.to_string(),
            outline: inp.zone(id)?.iter().map(|&p| units(p)).collect(),
            air,
        });
    }
    Ok(out)
}

/// The water (W5 2.13): each reach of the river the channel's strip between its weirs at its
/// level, the lake at the river's first designed height, the sea at 0 over the sheet.
fn waters(inp: &Inputs, g: &Ground) -> Result<Vec<Water>> {
    let r = &g.river;
    let n = r.pts.len();
    // A weir stands where the reference changes reach: half way along the segment before a
    // reach's first control point.
    let mid = |k: usize| {
        let (a, b) = (r.pts[k - 1], r.pts[k]);
        [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]
    };
    let normal = |k: usize| {
        let (a, b) = (r.pts[k.saturating_sub(1)], r.pts[(k + 1).min(n - 1)]);
        let l = dist(a, b);
        [-(b[1] - a[1]) / l, (b[0] - a[0]) / l]
    };
    let mut out = Vec::new();
    for (k, &(a, b, level)) in r.reaches.iter().enumerate() {
        let (ka, kb) = (r.at[a], r.at[b]);
        let mut line: Vec<(P, P)> = Vec::new();
        let start = if ka == 0 { r.pts[0] } else { mid(ka) };
        line.push((start, normal(ka)));
        for j in ka..kb {
            line.push((r.pts[j], normal(j)));
        }
        let end = if kb == n - 1 { r.pts[n - 1] } else { mid(kb) };
        line.push((end, normal(kb)));
        let half = r.half;
        let left = line
            .iter()
            .map(|(p, nv)| units([p[0] + nv[0] * half, p[1] + nv[1] * half]));
        let right: Vec<[i32; 2]> = line
            .iter()
            .rev()
            .map(|(p, nv)| units([p[0] - nv[0] * half, p[1] - nv[1] * half]))
            .collect();
        let mut outline: Vec<[i32; 2]> = left.collect();
        outline.extend(right);
        outline.dedup();
        out.push(Water {
            key: format!("river.{k:02}"),
            level: (level * 128.0).round() as i32,
            outline,
        });
    }
    let lake = inp.f64s(&["river", "designed_surface_m"])?[0];
    let mut lake_line = inp.pts("lake")?;
    lake_line.pop();
    out.push(Water {
        key: "lake".into(),
        level: (lake * 128.0).round() as i32,
        outline: lake_line.into_iter().map(units).collect(),
    });
    let s = &g.sheet;
    let (x0, y0) = (s.x0, s.y0);
    let (x1, y1) = (s.x(s.w - 1), s.y(s.h - 1));
    out.push(Water {
        key: "sea".into(),
        level: 0,
        outline: [[x0, y0], [x1, y0], [x1, y1], [x0, y1]]
            .into_iter()
            .map(units)
            .collect(),
    });
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::OnceLock;

    /// The pair's inputs.
    pub fn pair_dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/land/pair")
    }

    /// The pair, built once for all the tests that read it.
    pub fn pair() -> &'static Built {
        static PAIR: OnceLock<Built> = OnceLock::new();
        PAIR.get_or_init(|| build(&pair_dir()).expect("the pair builds"))
    }

    /// The check heights the generator does not meet within a quarter unit, each with its
    /// height and why. All are the reference's data, not its rules: it read the plan's lines
    /// at their centimetre samples (`m`) where W5 1.1 says the whole-unit ones (`u`, the
    /// curve rounded to 1/32 m, up to 1.6 cm from the centimetres), and it pulls the North
    /// Road off the pad to 466 m where the control point is at 465.64 m on the `u` samples.
    /// Run on the `u` samples with the true length (a scratch copy of the reference), it
    /// gives these heights to the quarter unit at all 1,374 nodes; given the `m` samples and
    /// 466, this generator gives all 1,374 of the file's (WL3 logs 06 to 08).
    const EXCEPTIONS: [(i64, i64, i32, &str); 12] = [
        (
            768,
            60160,
            7576,
            "the North Road's pull to its next control point at 465.64, not 466",
        ),
        (
            -7936,
            115328,
            27093,
            "the Main Quarry's north face, 3 in 1: its line's samples",
        ),
        (
            -3584,
            107008,
            23299,
            "the North Road's bank on the spine: the road's samples",
        ),
        (
            -3584,
            110592,
            23832,
            "the Main Quarry's face, 3 in 1: its line's samples",
        ),
        (
            -3584,
            110848,
            23435,
            "the Main Quarry's face, 3 in 1: its line's samples",
        ),
        (
            -3584,
            112256,
            24062,
            "the Main Quarry's face, 3 in 1: its line's samples",
        ),
        (
            -4224,
            105600,
            22600,
            "the spine's side, 3 in 1: the North Road's samples",
        ),
        (
            -2816,
            105600,
            21989,
            "the spine's side, 3 in 1: the North Road's samples",
        ),
        (
            -128,
            105600,
            22202,
            "the spine's side, 3 in 1: the North Road's samples",
        ),
        (
            4096,
            105600,
            23454,
            "the Main Quarry's east face, 3 in 1: its line's samples",
        ),
        (
            0,
            8832,
            3283,
            "North Street's cut bank, 1 in 1.5: the street's samples",
        ),
        (
            0,
            8576,
            3209,
            "North Street's cut bank, 1 in 1.5: the street's samples",
        ),
    ];

    #[test]
    fn the_pair_agrees_with_the_reference_s_check_heights() {
        // W5 2.9: the 1,374 heights of check-heights.csv within a quarter unit, but where a
        // node falls on the other side of a face or an edge; here every exception is listed.
        let b = pair();
        let text = std::fs::read_to_string(pair_dir().join("check-heights.csv")).unwrap();
        let s = &b.ground.sheet;
        let (mut same, mut off) = (0, Vec::new());
        for row in text.lines().skip(1) {
            let c: Vec<&str> = row.split(',').collect();
            let (xu, yu, want): (i64, i64, i32) = (
                c[0].parse().unwrap(),
                c[1].parse().unwrap(),
                c[2].parse().unwrap(),
            );
            let (i, j) = s
                .node(xu as f64 / 32.0, yu as f64 / 32.0)
                .expect("a check height on a node");
            let n = s.idx(i, j);
            let got = b.heights.q[n];
            if (got - want).abs() <= 1 {
                same += 1;
            } else {
                off.push((xu, yu, got, want, c[3].to_string()));
            }
        }
        println!(
            "check heights: {same} within a quarter unit, {} not:",
            off.len()
        );
        for (xu, yu, got, want, by) in &off {
            let why = EXCEPTIONS
                .iter()
                .find(|e| (e.0, e.1) == (*xu, *yu))
                .map_or("not listed", |e| e.3);
            println!(
                "  {xu},{yu} {by}: {got} against {want} ({:+}): {why}",
                got - want
            );
        }
        let got: Vec<(i64, i64, i32)> = off.iter().map(|o| (o.0, o.1, o.2)).collect();
        let listed: Vec<(i64, i64, i32)> = EXCEPTIONS.iter().map(|e| (e.0, e.1, e.2)).collect();
        assert_eq!(got, listed);
        assert_eq!(same + off.len(), 1374);
    }

    #[test]
    fn the_tiles_meet_along_every_edge_and_rise_within_their_step() {
        // W5 2.14 and docs/WORLD.md 2.1: every tile of the sheet is one tile of the grid, its
        // edges equal to its neighbours' (Ground::new refuses a seam), and the tiles that rise
        // more than 512 m are of half units: the seven of the pair's row 16 among them.
        let b = pair();
        let tiles: Vec<Tile> = b.source.tiles.iter().map(|(t, _)| t.clone()).collect();
        assert_eq!(tiles.len(), 38 * 39);
        gm_land::Ground::new(tiles).expect("the sheet's tiles meet");
        let half: Vec<[i32; 2]> = b
            .source
            .tiles
            .iter()
            .filter(|(t, _)| t.scale() == gm_land::Scale::Half)
            .map(|(t, _)| t.at())
            .collect();
        for at in [
            [6, 16],
            [5, 16],
            [4, 16],
            [-2, 16],
            [-3, 16],
            [1, 16],
            [-8, 16],
        ] {
            assert!(half.contains(&at), "{at:?} is of half units");
        }
        let pair_half: Vec<[i32; 2]> = half
            .iter()
            .copied()
            .filter(|a| (-8..=6).contains(&a[0]) && (-6..=17).contains(&a[1]))
            .collect();
        println!(
            "tiles of half units: {} on the sheet, {} in the pair's window: {pair_half:?}",
            half.len(),
            pair_half.len()
        );
    }

    #[test]
    fn the_pair_is_the_tiles_that_touch_quarry_hills_or_the_city() {
        // W5 1.2: 301 tiles of the window touch one of the two zones (found as the reference
        // finds them, at every fourth node); the rest of the sheet is bare land.
        let b = pair();
        let pair = pair_tiles(&b.ground);
        assert_eq!(pair.len(), 301);
    }
}
