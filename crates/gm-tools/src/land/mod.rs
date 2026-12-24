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
mod surface;
mod things;

use std::path::{Path, PathBuf};
use std::time::Instant;

use anyhow::{Context, Result, anyhow};
use clap::Subcommand;
use gm_bsp::Entity;
use gm_land::Tile;
use gm_land::file::TileData;
use gm_land::land::{Paint, PieceSource, Source, places_text};
use gm_land::regions::{Water, Zone};

use crate::scenery;

use geom::{P, dist};
use ground::Ground;
use heights::Heights;
use inputs::Inputs;
use kinds::Kinds;
use surface::Surface;
use things::{Builder, Paints, Things, UNSEEN};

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
        /// The scenery table's directory: the boxes of the models the land places.
        #[arg(long, default_value = "assets/scenery")]
        scenery: PathBuf,
        /// The built maps' directory: the pieces the land places (`north_gate.bsp`, `.lit`).
        #[arg(long, default_value = "assets/maps/built")]
        maps: PathBuf,
    },
}

pub fn run(cmd: LandCmd) -> Result<()> {
    match cmd {
        LandCmd::Build {
            name,
            out,
            inputs,
            scenery: table,
            maps,
        } => {
            let dir = inputs.unwrap_or_else(|| Path::new("assets/land").join(&name));
            let t0 = Instant::now();
            let built = build(&dir, &scenery::load(&table)?, &maps)?;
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
    pub things: Things,
    pub places: Vec<Entity>,
    pub source: Source,
}

/// The places (W5 4.7): the designer's entity text, the land manifest's form.
fn read_places(inp: &Inputs) -> Result<Vec<Entity>> {
    let path = inp.dir.join("entities.map.txt");
    let text =
        std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    gm_bsp::entity::parse_entities(&text).map_err(|e| anyhow!("{}: {e}", path.display()))
}

/// The North Gate as the land's piece (W5 5): its map built from `maps`, its offset and bounds.
fn north_gate(maps: &Path) -> Result<PieceSource> {
    use crate::northgate::{MAXS, MINS, NAME, OFFSET};
    let read = |ext: &str| {
        let path = maps.join(format!("{NAME}.{ext}"));
        std::fs::read(&path).with_context(|| format!("reading {}", path.display()))
    };
    Ok(PieceSource {
        name: NAME.to_string(),
        offset: OFFSET,
        mins: MINS,
        maxs: MAXS,
        bsp: read("bsp")?,
        lit: Some(read("lit")?),
    })
}

/// Hole every cell under a piece's footprint (W5 5.3): the piece's floor covers it.
fn hole_under(tile: &mut Tile, p: &PieceSource) {
    let (x0, x1) = (
        i64::from(p.offset[0] + p.mins[0]),
        i64::from(p.offset[0] + p.maxs[0]),
    );
    let (y0, y1) = (
        i64::from(p.offset[1] + p.mins[1]),
        i64::from(p.offset[1] + p.maxs[1]),
    );
    let [cx, cy] = tile.corner();
    let s = i64::from(tile.spacing());
    for j in 0..tile.cells() {
        for i in 0..tile.cells() {
            let (a, b) = (cx + i64::from(i) * s, cy + i64::from(j) * s);
            if a >= x0 && a + s <= x1 && b >= y0 && b + s <= y1 {
                tile.set_hole(i, j, true);
            }
        }
    }
}

/// Build the land whose inputs are in `dir`, its models' boxes from the scenery `table`, its
/// pieces' maps from `maps`.
pub fn build(dir: &Path, table: &scenery::Table, maps: &Path) -> Result<Built> {
    let inputs = Inputs::load(dir)?;
    let ground = Ground::build(&inputs).context("the ground")?;
    let heights = heights::round(&ground)?;
    let kinds = Kinds::new(&inputs, &ground)?;
    let sheet = ground.sheet;
    let side = (sheet.tile * 32.0).round() as u32;
    let spacing = (sheet.step * 32.0).round() as u32;
    let per = sheet.per_tile();
    let gate = north_gate(maps)?;
    let mut tiles = Vec::new();
    for at in heights::tiles(&sheet) {
        let (i0, j0) = heights::tile_nodes(&sheet, at);
        let mut quarters = Vec::with_capacity((per + 1) * (per + 1));
        for j in j0..=j0 + per {
            for i in i0..=i0 + per {
                quarters.push(heights.q[sheet.idx(i, j)]);
            }
        }
        let mut tile = Tile::new(at, side, spacing, &quarters)
            .with_context(|| format!("the tile at column {}, row {}", at[0], at[1]))?;
        hole_under(&mut tile, &gate);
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
    let places = read_places(&inputs)?;
    let paints = Paints::new(&inputs);
    let mut b = Builder {
        inp: &inputs,
        g: &ground,
        surf: Surface::new(&ground.sheet, &heights),
        paints: &paints,
        out: Things::default(),
    };
    b.wall().context("the City's wall")?;
    b.wall_boxes().context("the towers and gates")?;
    b.houses().context("the houses")?;
    b.landmarks().context("the landmarks")?;
    b.rocks().context("the rocks")?;
    b.test_edge().context("the test's edge")?;
    b.trees(table).context("the trees")?;
    b.props(&places, table).context("the props' colliders")?;
    let things = b.out;
    let mut palette: Vec<Paint> = inputs
        .palette
        .iter()
        .map(|c| Paint {
            key: c.key.clone(),
            rgb: c.rgb,
        })
        .collect();
    // The colliders of models are not drawn (things::UNSEEN): magenta, should a drawing
    // not know it.
    palette.push(Paint {
        key: UNSEEN.into(),
        rgb: [255, 0, 255],
    });
    let source = Source {
        side,
        spacing,
        tiles,
        solids: things.solids.iter().map(|p| p.solid.clone()).collect(),
        looks: things.solids.iter().map(|p| p.look).collect(),
        instances: things.instances.clone(),
        models: things.models.clone(),
        zones: zones(&inputs)?,
        waters: waters(&inputs, &ground)?,
        places: places_text(&places)?,
        palette,
        pieces: vec![gate],
    };
    Ok(Built {
        inputs,
        ground,
        heights,
        things,
        places,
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
mod tests;
