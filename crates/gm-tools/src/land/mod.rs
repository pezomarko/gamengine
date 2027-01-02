//! `gm-tools land`: the generator of land (docs/WORLD.md 15). `land build pair --out DIR`
//! writes the test pair, Quarry Hills and the City (study W5), as a land's directory from
//! its inputs in `assets/land/pair/`; the same inputs give the same bytes on every run.

mod check;
mod contour;
mod flights;
mod geom;
mod ground;
mod heights;
mod inputs;
mod kinds;
mod kits;
mod nav;
mod picture;
mod pin;
mod plan;
mod probe;
mod six;
mod surface;
mod things;
mod valley;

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
    /// Write a land from its inputs (`assets/land/<name>/`) into a directory, or pin it, or
    /// check that it is its pin.
    Build {
        /// The land: `pair`, the test pair of Quarry Hills and the City; `first`, the first
        /// build of the country: the pair and Monastery Valley beside it (its inputs
        /// `assets/land/valley/`, the pair's `assets/land/pair/` beside them); `lake`, the
        /// first build and Lake Country (the six zones' inputs `assets/land/six/` beside them);
        /// `country`, all nine zones (docs/WORLD.md 17).
        name: String,
        /// The directory to write the land into.
        #[arg(long)]
        out: Option<PathBuf>,
        /// Write the land's pin (`pin.txt` in its inputs): its hash and each file's.
        #[arg(long)]
        pin: bool,
        /// Write nothing: fail unless the land is its pin.
        #[arg(long)]
        check: bool,
        /// The inputs' directory (default: assets/land/<name>; for `first` the valley's,
        /// `assets/land/valley`, the pair's `pair` beside it).
        #[arg(long)]
        inputs: Option<PathBuf>,
        /// The scenery table's directory: the boxes of the models the land places.
        #[arg(long, default_value = "assets/scenery")]
        scenery: PathBuf,
        /// The built maps' directory: the pieces the land places (`north_gate.bsp`, `.lit`).
        #[arg(long, default_value = "assets/maps/built")]
        maps: PathBuf,
        /// The content's tables: a post whose creature `creatures.toml` lacks is left out.
        #[arg(long, default_value = "assets/content")]
        content: PathBuf,
    },
    /// Check a land's directory against its specification's own checks (docs/WORLD.md 15).
    Check {
        dir: PathBuf,
        /// The land's inputs: the roads, the fork, the notch the checks name.
        #[arg(long, default_value = "assets/land/pair")]
        inputs: PathBuf,
        /// The scenery table's directory: the boxes of the models the land places (the first
        /// build's dressing is checked by them).
        #[arg(long, default_value = "assets/scenery")]
        scenery: PathBuf,
        /// The content's tables: every post's creature is held to `creatures.toml`, and the
        /// shut valley's flights fly the kits read from them.
        #[arg(long, default_value = "assets/content")]
        content: PathBuf,
        /// The long scan of the shut valley's flights on gm-core's mover (TB-233): from every
        /// 2 m within this many metres inside the valley's line (the everyday scan: 2 m to
        /// 20 m, 4 m to 30 m). A change that raises ground within 150 m of the line, or touches
        /// a wall, a gateway or the Spring's shelf, runs `--band 150` on the country.
        #[arg(long)]
        band: Option<f64>,
        /// Fly every kit of the content and every kit not pressing its move, none left out as
        /// covered by another (TB-233): the proof of the covering rule, run once on the
        /// country at the long band before the valley's walls are called shut (with `--band`).
        #[arg(long)]
        every_kit: bool,
        /// Write every way out of the shut valley's flights on gm-core's mover to this file,
        /// a row a flight (CSV; TB-233).
        #[arg(long)]
        ways: Option<PathBuf>,
    },
    /// Draw a plan of a land's directory from its files alone, as a PNG.
    Picture {
        dir: PathBuf,
        #[arg(long)]
        out: PathBuf,
        /// Metres a pixel.
        #[arg(long, default_value_t = 2.0)]
        scale: f64,
        /// The tiles to draw: first and last column, first and last row (default: those that
        /// touch the land's zones).
        #[arg(long, value_delimiter = ',', allow_hyphen_values = true)]
        tiles: Option<Vec<i32>>,
    },
    /// Draw the plan of a window of tiles from those tiles alone (as `picture` draws it; for
    /// the land editor, docs/EDITOR.md 2): first and last column, first and last row.
    Plan {
        dir: PathBuf,
        #[arg(long)]
        out: PathBuf,
        /// Metres a pixel.
        #[arg(long, default_value_t = 0.5)]
        scale: f64,
        #[arg(long, value_delimiter = ',', allow_hyphen_values = true)]
        tiles: Vec<i32>,
    },
    /// The land's navigation grid in tiles (docs/WORLD.md 7): what a tile costs, the long way
    /// and a mind walking it.
    Nav {
        dir: PathBuf,
        /// Tiles to measure, column and row after column and row (default: the densest street,
        /// the densest wood, open ground and the gate's piece).
        #[arg(long, value_delimiter = ',', allow_hyphen_values = true)]
        tiles: Option<Vec<i32>>,
        /// The land's inputs: the roads of the designer's walk.
        #[arg(long, default_value = "assets/land/pair")]
        inputs: PathBuf,
        /// Ways between random places to find and walk, half in the City, half in Quarry Hills.
        #[arg(long, default_value_t = 100)]
        ways: usize,
        /// The random places' seed.
        #[arg(long, default_value_t = 1)]
        seed: u64,
        /// What to show: `tiles`, `walk`, `ways` (the coarse graph is made for all of them).
        #[arg(long, value_delimiter = ',', default_value = "tiles,walk,ways")]
        parts: Vec<String>,
        /// Walk only these of the random ways, by number (as a run lists them).
        #[arg(long, value_delimiter = ',')]
        only: Option<Vec<usize>>,
        /// Say every second of a walk where the walker is and where it steers, and every time it
        /// leaves the ground.
        #[arg(long)]
        trace: bool,
        /// Instead of the rest: two points, `x,y,z;x,y,z`: the floors round them and the search
        /// between them.
        #[arg(long)]
        probe: Option<String>,
    },
}

pub fn run(cmd: LandCmd) -> Result<()> {
    match cmd {
        LandCmd::Build {
            name,
            out,
            pin: write_pin,
            check,
            inputs,
            scenery: table,
            maps,
            content,
        } => {
            if out.is_none() && !write_pin && !check {
                anyhow::bail!("land build: say where (--out DIR), or --pin, or --check");
            }
            let t0 = Instant::now();
            let table = scenery::load(&table)?;
            let (built, pin_file) = match name.as_str() {
                "pair" => {
                    let dir = inputs.unwrap_or_else(|| Path::new("assets/land/pair").into());
                    (build(&dir, &table, &maps)?, dir.join("pin.txt"))
                }
                "first" => {
                    let dir = inputs.unwrap_or_else(|| Path::new("assets/land/valley").into());
                    let pair = dir.join("../pair");
                    (
                        build_first(&pair, &dir, &table, &maps, &content)?,
                        dir.join("pin.txt"),
                    )
                }
                "lake" | "country" => {
                    let dir = inputs.unwrap_or_else(|| Path::new("assets/land/six").into());
                    let open: Vec<&str> = if name == "lake" {
                        vec!["lc"]
                    } else {
                        six::ZONES.iter().map(|(id, _)| *id).collect()
                    };
                    let built = build_country(
                        &dir.join("../pair"),
                        &dir.join("../valley"),
                        &dir,
                        &open,
                        &table,
                        &maps,
                        &content,
                    )?;
                    let pin = if name == "lake" {
                        "pin-lake.txt"
                    } else {
                        "pin.txt"
                    };
                    (built, dir.join(pin))
                }
                other => anyhow::bail!("land build: no land {other} (pair, first, lake, country)"),
            };
            let (files, hash) = built.source.files()?;
            let bytes: usize = files.iter().map(|(_, b)| b.len()).sum();
            let mut kinds: std::collections::BTreeMap<&str, usize> = Default::default();
            for p in &built.things.solids {
                *kinds.entry(p.kind).or_default() += 1;
            }
            let kinds: Vec<String> = kinds.iter().map(|(k, n)| format!("{n} {k}")).collect();
            println!(
                "land build {name}: {} solids ({}), {} instances, {} places",
                built.things.solids.len(),
                kinds.join(", "),
                built.things.instances.len(),
                built.places.len()
            );
            println!(
                "land build {name}: {} files, {bytes} bytes, {} tiles ({} of half units), the land \
                 {hash:#018x}, {:.1} s",
                files.len(),
                built.source.tiles.len(),
                built.heights.half.len(),
                t0.elapsed().as_secs_f64()
            );
            for n in &built.things.notes {
                println!("land build {name}: {n}");
            }
            // By zone (the zone that holds a thing's origin): what stands and what is placed.
            let mut by: Vec<(String, usize, usize, usize)> = built
                .source
                .zones
                .iter()
                .map(|z| (z.key.clone(), 0, 0, 0))
                .chain([("outside".to_string(), 0, 0, 0)])
                .collect();
            let zone_of = |x: f32, y: f32| {
                built
                    .source
                    .zones
                    .iter()
                    .position(|z| z.holds(x, y))
                    .unwrap_or(built.source.zones.len())
            };
            for s in &built.source.solids {
                let k = zone_of(s.at[0] as f32, s.at[1] as f32);
                by[k].1 += 1;
            }
            for i in &built.source.instances {
                let k = zone_of(i.at[0] as f32 / 4.0, i.at[1] as f32 / 4.0);
                by[k].2 += 1;
            }
            for e in &built.places {
                if let Some(o) = e.origin() {
                    by[zone_of(o.x, o.y)].3 += 1;
                }
            }
            println!(
                "land build {name}: by zone, solids, instances, places: {}",
                by.iter()
                    .map(|(k, a, b, c)| format!("{k} {a}, {b}, {c}"))
                    .collect::<Vec<_>>()
                    .join("; ")
            );
            if let Some(out) = out {
                for (path, b) in &files {
                    let full = out.join(path);
                    if let Some(parent) = full.parent() {
                        std::fs::create_dir_all(parent)?;
                    }
                    std::fs::write(&full, b)
                        .with_context(|| format!("writing {}", full.display()))?;
                }
                println!("land build {name}: written into {}", out.display());
            }
            if write_pin || check {
                pin::pin(&pin_file, &files, hash, check)?;
            }
            Ok(())
        }
        LandCmd::Check {
            dir,
            inputs,
            scenery: table,
            content,
            band,
            every_kit,
            ways,
        } => check::run(
            &dir,
            &inputs,
            &table,
            &content,
            band,
            every_kit,
            ways.as_deref(),
        ),
        LandCmd::Nav {
            dir,
            tiles,
            inputs,
            ways,
            seed,
            parts,
            only,
            trace,
            probe,
        } => nav::run(
            &dir,
            &inputs,
            &nav::Options {
                tiles: tiles.unwrap_or_default(),
                ways,
                seed,
                parts,
                only,
                trace,
                probe,
            },
        ),
        LandCmd::Picture {
            dir,
            out,
            scale,
            tiles,
        } => {
            let window = match tiles.as_deref() {
                None => None,
                Some(&[c0, c1, r0, r1]) => Some([c0, c1, r0, r1]),
                Some(_) => anyhow::bail!("--tiles takes four numbers: C0,C1,R0,R1"),
            };
            picture::run(&dir, &out, scale, window)
        }
        LandCmd::Plan {
            dir,
            out,
            scale,
            tiles,
        } => match tiles.as_slice() {
            &[c0, c1, r0, r1] => plan::run(&dir, &out, scale, [c0, c1, r0, r1]),
            _ => anyhow::bail!("--tiles takes four numbers: C0,C1,R0,R1"),
        },
    }
}

/// A land as built, with what was built it from (the tests read it).
#[cfg_attr(not(test), allow(dead_code))]
pub struct Built {
    pub inputs: Inputs,
    /// The valley's inputs and what its ground's rules made, in the first build.
    pub valley: Option<valley::Valley>,
    pub vground: Option<valley::ground::ValleyGround>,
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
    assemble(Inputs::load(dir)?, None, None, table, maps, None)
}

/// The creatures the content has (`creatures.toml`'s keys): a post names one of them.
pub fn creatures(content: &Path) -> Result<Vec<String>> {
    let path = content.join("creatures.toml");
    let t: toml::Table = std::fs::read_to_string(&path)
        .with_context(|| format!("reading {}", path.display()))?
        .parse()
        .with_context(|| format!("parsing {}", path.display()))?;
    Ok(t.get("creature")
        .and_then(|c| c.as_array())
        .ok_or_else(|| anyhow!("{} has no creatures", path.display()))?
        .iter()
        .filter_map(|c| c.get("key").and_then(|k| k.as_str()).map(str::to_string))
        .collect())
}

/// Build the first build of the country (docs/WORLD.md 16): the pair from its inputs in
/// `pair`, as `build` builds it, and Monastery Valley from its inputs in `valley`.
pub fn build_first(
    pair: &Path,
    valley: &Path,
    table: &scenery::Table,
    maps: &Path,
    content: &Path,
) -> Result<Built> {
    let v = valley::Valley::load(valley).context("the valley's inputs")?;
    assemble(
        Inputs::load(pair)?,
        Some(v),
        None,
        table,
        maps,
        Some(&creatures(content)?),
    )
}

/// Build a land of the country (docs/WORLD.md 17): the first build and the six zones' ground,
/// the zones `open` (the plan's ids) opened from their inputs in `six`: `lake` opens Lake
/// Country, `country` all six.
pub fn build_country(
    pair: &Path,
    valley: &Path,
    six_dir: &Path,
    open: &[&str],
    table: &scenery::Table,
    maps: &Path,
    content: &Path,
) -> Result<Built> {
    let mut v = valley::Valley::load(valley).context("the valley's inputs")?;
    let s = six::Six::load(six_dir, open).context("the six zones' inputs")?;
    v.narrows_open = s.opens("lc");
    assemble(
        Inputs::load(pair)?,
        Some(v),
        Some(s),
        table,
        maps,
        Some(&creatures(content)?),
    )
}

/// A land of the pair's inputs and, in the first build, the valley's.
fn assemble(
    mut inputs: Inputs,
    valley: Option<valley::Valley>,
    six: Option<six::Six>,
    table: &scenery::Table,
    maps: &Path,
    creatures: Option<&[String]>,
) -> Result<Built> {
    if six.is_some() && valley.is_none() {
        anyhow::bail!("the six zones are built beside the valley");
    }
    // The first build's palette: the pair's, and after it every colour of the valley the
    // pair's has not (so the pair's kinds keep their indices).
    if let Some(v) = &valley {
        for c in &v.palette {
            if !inputs.palette.iter().any(|p| p.key == c.key) {
                inputs.palette.push(c.clone());
            }
        }
        // The woods' far canopy shells' one colour (W13 5.1: the mean of the valley's real
        // trees' crown paint).
        inputs.palette.push(inputs::Colour {
            key: valley::trees::SHELL_PAINT.to_string(),
            rgb: valley::trees::SHELL_RGB,
        });
    }
    // The country's palette: after the first build's, every colour of the six zones the first
    // build's has not.
    if let Some(s) = &six {
        for c in &s.palette {
            if !inputs.palette.iter().any(|p| p.key == c.key) {
                inputs.palette.push(c.clone());
            }
        }
    }
    let mut ground = Ground::build_with(&inputs, six.as_ref()).context("the ground")?;
    let mut filled = None;
    let vground = match &valley {
        Some(v) => Some({
            let inp = &inputs;
            let s = six.as_ref();
            valley::ground::apply_with(&mut ground, inp, v, &mut |g| {
                if let Some(s) = s {
                    let ed = six::ground::Edges::new(inp)?;
                    filled = Some(six::ground::fill_hollows(g, inp, s, &ed)?);
                }
                Ok(())
            })
            .context("the valley's ground")?
        }),
        None => None,
    };
    if let (Some(s), Some(_)) = (&six, &vground) {
        six::ground::mountains(&mut ground, &inputs, s).context("the country's mountains")?;
    }
    let heights = heights::round(&ground)?;
    let kinds = Kinds::new(&inputs, &ground)?;
    let vwater = match (&valley, &vground) {
        (Some(v), Some(vg)) => Some(valley::water::levels(&ground, v, vg)?.level),
        _ => None,
    };
    let skinds = match &six {
        Some(s) => Some(six::kinds::SixKinds::new(
            &inputs,
            s,
            &ground,
            six::water::levels(&ground, &inputs, s)?,
        )?),
        None => None,
    };
    let vkinds = match (&valley, &vground, &vwater) {
        (Some(v), Some(vg), Some(w)) => {
            Some(valley::kinds::ValleyKinds::new(&inputs, v, vg, w.clone())?)
        }
        _ => None,
    };
    let sheet = ground.sheet;
    let side = (sheet.tile * 32.0).round() as u32;
    let spacing = (sheet.step * 32.0).round() as u32;
    let per = sheet.per_tile();
    let mut pieces = vec![north_gate(maps)?];
    if let Some(v) = &valley {
        pieces.extend(valley::pieces(v, maps)?);
    }
    // The City's East, South and West Gates as their pieces (W8 13), once their maps are built.
    let mut gates_pieced = false;
    if let Some(s) = &six {
        let g = six::gate_pieces(s, maps)?;
        gates_pieced = g.len() == 3;
        pieces.extend(g);
    }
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
        for p in &pieces {
            hole_under(&mut tile, p);
        }
        let mut cells = Vec::with_capacity(per * per);
        for j in j0..j0 + per {
            for i in i0..i0 + per {
                let zone = ground.zone[sheet.idx(i, j)];
                cells.push(match (&vkinds, &vground, &skinds) {
                    (Some(vk), Some(vg), _) if zone == vg.mv => vk.of(&ground, vg, &heights, i, j),
                    (_, _, Some(sk)) if sk.decides(zone) => sk.of(&ground, &heights, i, j),
                    _ => kinds.of(&ground, &heights, i, j),
                });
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
    let mut places = read_places(&inputs)?;
    let mut left = Vec::new();
    if let Some(v) = &valley {
        let mut ids = vec!["qh", "city", v.str(&["frame", "zone"])?];
        if let Some(s) = &six {
            ids.extend(s.open.iter().map(String::as_str));
        }
        let zones: Vec<Vec<P>> = ids
            .iter()
            .map(|z| inputs.zone(z).map(<[P]>::to_vec))
            .collect::<Result<_>>()?;
        let (theirs, out) = valley::places(v, &zones)?;
        places.extend(theirs);
        left = out;
    }
    // A post whose creature the content does not have yet is left out, and said, so that a
    // zone runs on the land (who stands where, and as what, is the valley's design to come).
    let mut unknown = Vec::new();
    if let Some(known) = creatures {
        places.retain(|e| {
            if e.classname() != "gm_creature" {
                return true;
            }
            let c = e.get("creature").unwrap_or("");
            let keep = known.iter().any(|k| k == c);
            if !keep {
                unknown.push(format!(
                    "{c}{}",
                    e.get("origin")
                        .map_or(String::new(), |o| format!(" at {o}"))
                ));
            }
            keep
        });
    }
    // The valley's dressing (W14): its placed things take the places of the props they
    // replace, and its lights move the flames and lights of what they dress.
    let mut dressed = Vec::new();
    let dressing = match &valley {
        Some(v) => {
            let rows = valley::dressing::rows(v).context("the valley's dressing.csv")?;
            dressed = valley::dressing::dress_places(&rows, &mut places)?;
            rows
        }
        None => Vec::new(),
    };
    // The houses' table: each building's model over the boxes it hides; a row whose model the
    // pack does not have yet is left out, and said.
    let mut buildings = Vec::new();
    if let Some(v) = &valley {
        let (mut have, mut lack) = (Vec::new(), Vec::new());
        for r in valley::dressing::buildings(v).context("the valley's buildings.csv")? {
            if valley::dressing::model(table, &r.model).is_ok() {
                have.push(r);
            } else {
                lack.push(format!("line {} ({})", r.line, r.model));
            }
        }
        if !lack.is_empty() {
            dressed.push(format!(
                "the houses' table: {} rows whose model the pack does not have, left out: {}",
                lack.len(),
                lack.join(", ")
            ));
        }
        if have.iter().any(|r| r.light.is_some()) {
            dressed.extend(valley::dressing::dress_places(&have, &mut places)?);
        }
        buildings = have;
    }
    let paints = Paints::new(&inputs);
    let mut b = Builder {
        gates_pieced,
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
    // In the first build the valley's West Pass wall and gateway stand in place of the test
    // edge's 26 West Pass rows (W10 1.2, 4.5): its stretch on the pass's line and its gate.
    let west = match &valley {
        Some(v) => Some((
            v.str(&["passes", "west", "line"])?.to_string(),
            v.f64(&["passes", "west", "from_s_m"])?,
            v.f64(&["passes", "west", "to_s_m"])?,
        )),
        None => None,
    };
    // With all six zones the test's edge goes, all of it (W8 1.3); with Lake Country alone
    // it stands as in the first build.
    if six.as_ref().is_none_or(|s| s.open.len() < six::ZONES.len()) {
        b.test_edge(west.as_ref().map(|(l, a, c)| (l.as_str(), *a, *c)))
            .context("the test's edge")?;
    }
    if let Some(s) = &six {
        let made = six::things::solids(&inputs, s).context("what stands on the six zones")?;
        let n = made.len();
        let (mut theirs, out) = six::things::places(&inputs, s, gates_pieced)?;
        let moved = six::things::clear_goals(&mut theirs, &made);
        if !moved.is_empty() {
            b.out
                .notes
                .push(format!("the six zones' goals: {}", moved.join("; ")));
        }
        for (m, _) in made {
            b.put(m.kind, m.solid, &m.walls, &m.roof)?;
        }
        b.out.notes.push(format!(
            "the six zones ({}): {n} solids of their table, {} places; {} places of the zones \
             not built, left out",
            s.open.join(", "),
            theirs.len(),
            out.len()
        ));
        places.extend(theirs);
        if let Some(f) = &filled {
            b.out.notes.push(format!(
                "the six zones' hollows: {} nodes filled, the most by {:.1} m at ({:.0}, {:.0} m)",
                f.nodes, f.most, f.at[0], f.at[1]
            ));
        }
    }
    b.trees(table).context("the trees")?;
    // The six zones' woods by rule (W8 4.5 to 9.5), with the pair's trees.
    if let Some(s) = &six {
        let water = six::water::levels(&ground, &inputs, s)?;
        let ts = six::trees::trees(&inputs, s, &ground, &heights, &water)?;
        let mut by: std::collections::BTreeMap<&str, usize> = Default::default();
        for t in &ts {
            *by.entry(t.zone).or_default() += 1;
        }
        six::trees::stand(&mut b, table, &ts).context("the six zones' trees")?;
        b.out.notes.push(format!(
            "the six zones' trees by rule: {} ({})",
            ts.len(),
            by.iter()
                .map(|(z, n)| format!("{z} {n}"))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    b.props(&places, table).context("the props' colliders")?;
    let mut valley_waters = Vec::new();
    if let (Some(v), Some(vg)) = (&valley, &vground) {
        let sills = valley::water::sills(v, vg, &b.surf)?;
        for s in &sills {
            b.put("weir", s.clone(), "bo_stone", "bo_stone")?;
        }
        valley_waters = valley::water::bodies(&ground, &heights, v, vg)?;
        let vwaters = &valley_waters;
        // The table's solids as the designer drew them: their footprints (which the trees keep
        // clear of, the replaced ones too: a thing stands there) and their names (which the
        // dressing's rows replace).
        let table0 = valley::things::solids(v, &|_, _, z0, z1| Ok((z0, z1)))?;
        let footprints: Vec<valley::things::Footprint> = table0.iter().map(|(_, fp)| *fp).collect();
        let replacing = valley::dressing::replacing(&dressing, &table0)?;
        let hidden = valley::dressing::hiding(&buildings, &table0)?;
        let reaches = valley::dressing::hidden_reaches(&buildings, &table0)?;
        let pieces_at = valley::piece_places(v)?;
        let trees = valley::trees::trees(
            &inputs,
            v,
            &ground,
            &heights,
            vg,
            vwater.as_deref().unwrap_or_default(),
            &footprints,
            &pieces_at,
            (valley::trees::UNDER_CELL_M, valley::trees::UNDER_CHANCE),
        )
        .context("the valley's trees")?;
        b.out.notes.extend(trees.said.iter().cloned());
        // The strewn things (W14's rules), off the solids, the pieces, the placed things, the
        // water, the ways and the trees.
        let spots: Vec<P> = valley::trees::spots(&trees);
        let strewn = valley::strewn::strew(
            v,
            &valley::strewn::Land {
                inp: &inputs,
                g: &ground,
                h: &heights,
                vg,
                water: vwater.as_deref().unwrap_or_default(),
                waters: vwaters,
                sills: &sills,
                kinds: vkinds
                    .as_ref()
                    .ok_or_else(|| anyhow!("the valley has no kinds"))?,
            },
            &footprints,
            &pieces_at,
            &dressing,
            &spots,
            table,
        )
        .context("the valley's strewn things")?;
        let base = b.out.models.len() as u8;
        b.out
            .models
            .extend(trees.models.iter().map(|m| m.key.clone()));
        // The dressing's models after the trees', in the order of their first row, then the
        // strewn things' in the order of their first thing.
        for m in dressing
            .iter()
            .map(|r| &r.model)
            .chain(strewn.things.iter().map(|t| &t.model))
            .chain(buildings.iter().map(|r| &r.model))
        {
            if !b.out.models.contains(m) {
                b.out.models.push(m.clone());
            }
        }
        let listed = b.out.models.clone();
        let index_of = |key: &str| -> Result<u8> {
            listed
                .iter()
                .position(|m| m == key)
                .map(|k| k as u8)
                .ok_or_else(|| anyhow!("the land lists no model {key}"))
        };
        let (placed, colliders) =
            valley::dressing::place(&dressing, &replacing.keeps, table, &index_of, &b.surf)
                .context("the valley's dressing")?;
        let (mut thrown, mut thrown_solids) = (Vec::with_capacity(strewn.things.len()), Vec::new());
        for t in &strewn.things {
            let row = valley::dressing::model(table, &t.model)?;
            let (i, s) = valley::dressing::stand(
                row,
                index_of(&t.model)?,
                [t.at[0] * 32.0, t.at[1] * 32.0, t.z],
                t.yaw,
                t.scale,
                true,
                true,
                &b.surf,
            )?;
            thrown.push(i);
            thrown_solids.extend(s);
        }
        let extra: Vec<gm_land::Solid> = colliders.iter().chain(&thrown_solids).cloned().collect();
        valley_things(&mut b, v, &heights, (&replacing.solids, &reaches), &extra)
            .context("what stands on the valley")?;
        // The buildings: each its model, no collider of its own (its boxes stay).
        let mut housed = Vec::with_capacity(buildings.len());
        for r in &buildings {
            let (i, _) = valley::dressing::stand(
                valley::dressing::model(table, &r.model)?,
                index_of(&r.model)?,
                r.at,
                r.yaw,
                r.scale,
                r.on_ground,
                false,
                &b.surf,
            )?;
            housed.push(i);
        }
        b.out.notes.push(format!(
            "the valley's buildings: {} models over their boxes, drawn within their reach ({} m \
             but where a row says); {} boxes drawn only beyond it",
            housed.len(),
            valley::dressing::BUILDING_REACH_M,
            hidden.iter().filter(|h| **h).count()
        ));
        let n_placed = (placed.len(), colliders.len());
        for s in colliders {
            b.put("dressing", s, UNSEEN, UNSEEN)?;
        }
        b.out.notes.append(&mut dressed);
        b.out.notes.push(format!(
            "the valley's dressing: {} things placed by its table, {} boxes of their models \
             stop a body, {} replaced solids that close the valley stay as their colliders",
            n_placed.0,
            n_placed.1,
            replacing
                .solids
                .iter()
                .zip(&table0)
                .filter(|(r, (m, _))| **r && m.closing)
                .count()
        ));
        let paint = b.paints.of(valley::trees::SHELL_PAINT)?;
        let (by_tile, counts) = valley::trees::shells(&inputs, &trees, &ground, &heights, paint)?;
        for (tile, data) in &mut tiles {
            if let Some(list) = by_tile.get(&tile.at()) {
                data.shells = list.clone();
            }
        }
        let blocks: usize = by_tile.values().map(Vec::len).sum();
        b.out.notes.push(format!(
            "the woods' far canopy shells: {blocks} blocks of 64 m in {} tiles; {}",
            by_tile.len(),
            counts
                .iter()
                .map(|c| format!(
                    "{} {} trees, {} cells, {} edges, {:.1} m",
                    c.wood, c.trees, c.cells, c.edges, c.mean_height_m
                ))
                .collect::<Vec<_>>()
                .join("; ")
        ));
        let (inst, trunks) = valley::trees::place(&trees, &b.surf, base)?;
        let n = (inst.len(), trunks.len());
        b.out.instances.extend(inst);
        for s in trunks {
            b.put("trunk", s, UNSEEN, UNSEEN)?;
        }
        b.out.notes.push(format!(
            "the valley's growth: {} instances, {} trunks and bushes' boxes",
            n.0, n.1
        ));
        b.out.instances.extend(placed);
        let n_thrown = (thrown.len(), thrown_solids.len());
        // Every instance before them at its model's own rule, the buildings within their
        // reach, each strewn one within its own.
        b.out.within_m = vec![0; b.out.instances.len()];
        b.out.within_m.extend(buildings.iter().map(|r| r.reach_m));
        b.out.instances.extend(housed);
        for t in &strewn.things {
            let detail = valley::dressing::model(table, &t.model)?.tier == scenery::Tier::Detail;
            b.out.within_m.push(t.reach_m.unwrap_or(if detail {
                valley::strewn::COVER_WITHIN_M
            } else {
                valley::strewn::STANDING_WITHIN_M
            }));
        }
        b.out.instances.extend(thrown);
        for s in thrown_solids {
            b.put("strewn", s, UNSEEN, UNSEEN)?;
        }
        b.out.notes.push(format!(
            "the valley's strewn things: {} by rule ({}), {} boxes of their models stop a body; \
             of the {} the rules drew, left out: {}",
            n_thrown.0,
            strewn
                .kept
                .iter()
                .map(|((r, m), n)| format!("{r} {m} {n}"))
                .collect::<Vec<_>>()
                .join(", "),
            n_thrown.1,
            strewn.drawn.values().sum::<usize>(),
            strewn
                .left
                .iter()
                .map(|(why, n)| format!("{n} as {why}"))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    if valley.is_some() {
        let solids: Vec<gm_land::Solid> = b.out.solids.iter().map(|p| p.solid.clone()).collect();
        let moved = valley::clear_spawns(&mut places, &solids, &b.surf);
        if !moved.is_empty() {
            b.out.notes.push(format!(
                "the valley's spawns clear of solids: {}",
                moved.join("; ")
            ));
        }
    }
    // Rest places in every zone (W6 5.1; docs/WORLD.md 17): once the valley's spawns name rest
    // places, a spawn that names none is no rest place, so each zone with none of its own has
    // its spawns' groups made rest places.
    let zones_now = zones(&inputs, valley.as_ref(), six.as_ref())?;
    if valley.is_some() {
        let made = rest_places(&mut places, &zones_now);
        if !made.is_empty() {
            b.out
                .notes
                .push(format!("rest places made: {}", made.join(", ")));
        }
    }
    let mut things = b.out;
    if !unknown.is_empty() {
        things.notes.push(format!(
            "posts whose creature the content does not have, left out: {}",
            unknown.join(", ")
        ));
    }
    if !left.is_empty() {
        things.notes.push(format!(
            "the valley's places in no zone of the land, left out: {}",
            left.join(", ")
        ));
    }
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
        // None where every solid is drawn at every distance (the pair).
        beyond_m: if things.solids.iter().any(|p| p.beyond_m != 0) {
            things.solids.iter().map(|p| p.beyond_m).collect()
        } else {
            Vec::new()
        },
        instances: things.instances.clone(),
        within_m: things.within_m.clone(),
        models: things.models.clone(),
        zones: zones(&inputs, valley.as_ref(), six.as_ref())?,
        waters: {
            let mut w = waters(&inputs, &ground)?;
            w.append(&mut valley_waters);
            if let Some(s) = &six {
                w.extend(six::water::bodies(&inputs, s)?);
            }
            w
        },
        places: places_text(&places)?,
        palette,
        pieces,
    };
    Ok(Built {
        inputs,
        valley,
        vground,
        ground,
        heights,
        things,
        places,
        source,
    })
}

/// What stands on the valley (W10 4, 5): `boxes.csv`'s rows, the closing barriers by the
/// barrier's rule over the ground as built and the tops of the solids near them that a body
/// gets onto (the pair's, the valley's and `extra`, the dressing's colliders), as the
/// generator's floor (docs/WORLD.md 16). A solid the dressing `replaced` is not drawn: one
/// that closes the valley stays as its thing's collider, unseen; any other goes.
fn valley_things(
    b: &mut Builder,
    v: &valley::Valley,
    heights: &Heights,
    (replaced, hidden): (&[bool], &[u16]),
    extra: &[gm_land::Solid],
) -> Result<()> {
    use valley::things::{
        Footprint, Rule, Stand, closing_top, platforms, solids, top_arrival, way_out,
    };
    let rule = Rule::of(v)?;
    let sheet = b.g.sheet;
    let table = solids(v, &|_, _, z0, z1| Ok((z0, z1)))?;
    let barriers: Vec<Footprint> = table
        .iter()
        .filter(|(m, _)| m.closing)
        .map(|(_, fp)| *fp)
        .collect();
    let reach = rule.reach_m + 2.0;
    let near = |s: &Stand| {
        barriers
            .iter()
            .any(|fp| fp.dist(s.fp.c[0], s.fp.c[1]) <= reach + s.fp.hl.hypot(s.fp.hw))
    };
    let mut stands: Vec<Stand> = b
        .out
        .solids
        .iter()
        .map(|p| Stand::of(&p.solid))
        .filter(near)
        .collect();
    stands.extend(
        table
            .iter()
            .zip(replaced)
            .filter(|((m, _), r)| !m.closing && !**r)
            .map(|((m, _), _)| Stand::of(&m.solid))
            .filter(near),
    );
    stands.extend(extra.iter().map(Stand::of).filter(near));
    let plat = platforms(&sheet, heights, &rule, &stands);
    let tops: Vec<(Footprint, f64)> = stands
        .iter()
        .zip(&plat)
        .filter_map(|(s, p)| p.map(|t| (s.fp, t)))
        .collect();
    let surf = &b.surf;
    let adjust = |r: &things::Row, fp: Footprint, z0: f64, z1: f64| -> Result<(f64, f64)> {
        // The moves (G19, `[barrier_moves]`) on a way out of the valley where the barrier
        // stands on gentle ground: its table's top no more than `moves_where_over_u` over the
        // ground at its middle (the passes' floors, the gates' piers and block). On the
        // climbing parts the table's own rule already stands it higher.
        let gentle = z1 - surf.quarters(fp.c[0], fp.c[1]) / 4.0 <= rule.moves_where_over_u;
        let top = closing_top(
            &sheet,
            heights,
            &rule,
            &fp,
            z1,
            &tops,
            way_out(r.get("thing")?) && gentle,
        );
        let foot = if r.get("part")? == "beam over the opening" {
            z0
        } else {
            let yaw = fp.sin.atan2(fp.cos);
            let (lo, _) = surf.under(fp.c[0], fp.c[1], 2.0 * fp.hl, 2.0 * fp.hw, yaw);
            z0.min((lo / 4.0).floor() - 32.0)
        };
        Ok((foot, top))
    };
    let ruled = solids(v, &adjust)?;
    let (mut raised, mut most) = (Vec::new(), 0.0f64);
    for ((m, fp), (t, _)) in ruled.iter().zip(&table) {
        let (a, b) = (
            f64::from(m.solid.at[2]) + f64::from(m.solid.top) / 4.0,
            f64::from(t.solid.at[2]) + f64::from(t.solid.top) / 4.0,
        );
        if a > b {
            raised.push(format!(
                "{} at ({:.0}, {:.0} m) by {:.0} u",
                m.kind,
                fp.c[0],
                fp.c[1],
                a - b
            ));
            most = most.max(a - b);
        }
    }
    // The precinct's caps (2026-12-31, board card TB-242; `[things.monastery] wall_caps`). The
    // rule holds the precinct's wall, the east gate's piers and the gate's beam against a running jump only
    // (they close no way out), and a jump and the Leap stood a body on their tops all round
    // the court. Over each, on its own footprint, a clip from its top to the top of the
    // flight of the rule's moves (with the walk's lift up the floor's slope) from the highest
    // floor within `reach_m`, wherever it is (a hopped Leap with a Blink at its top carries
    // that top far out), and the moves' margin: unseen, it stops bodies and nothing else, and
    // it moves with the wall's row.
    let mut caps = Vec::new();
    if let Ok(reach) = v.f64(&["things", "monastery", "wall_caps", "reach_m"]) {
        for (m, fp) in &ruled {
            // And the beam over the gate (TB-242's tester, 2026-12-31): the one top in the
            // wall's line the caps left open, a body's feet within 22 units of it.
            let capped = m.kind == "precinct wall"
                || m.names.iter().any(|n| {
                    n.starts_with("the east gate: pier")
                        || n.starts_with("the monastery's gate: beam over the opening")
                });
            if !capped {
                continue;
            }
            let at = f64::from(m.solid.at[2]);
            let top = at + f64::from(m.solid.top) / 4.0;
            let arrival = top_arrival(&sheet, heights, fp, reach, &rule.moves);
            let want = (arrival + rule.moves_margin_u).ceil();
            if want > top {
                let mut cap = m.solid.clone();
                cap.base = m.solid.top;
                cap.top = ((want - at) * 4.0).round() as i32;
                cap.roof = gm_land::Roof::Flat;
                cap.clip = true;
                caps.push((cap, want - top));
            }
        }
    }
    let n_tops = tops.len();
    if replaced.len() != ruled.len() || hidden.len() != ruled.len() {
        anyhow::bail!("the dressing replaced solids of another table");
    }
    for (((m, _), gone), far) in ruled.into_iter().zip(replaced).zip(hidden) {
        if *gone && *far > 0 {
            anyhow::bail!(
                "{:?} is both replaced by the dressing and hidden by a building",
                m.names
            );
        }
        if !gone {
            b.put(m.kind, m.solid, &m.walls, &m.roof)?;
            if *far > 0
                && let Some(p) = b.out.solids.last_mut()
            {
                p.beyond_m = *far;
            }
        } else if m.closing {
            b.put(m.kind, m.solid, UNSEEN, UNSEEN)?;
        }
    }
    let (n_caps, cap_most) = (
        caps.len(),
        caps.iter().map(|(_, h)| *h).fold(0.0f64, f64::max),
    );
    for (cap, _) in caps {
        b.put("precinct cap", cap, UNSEEN, UNSEEN)?;
    }
    b.out.notes.push(format!(
        "the precinct's caps: {n_caps} clips over the wall's stretches, the east gate's \
         piers and the gate's beam, the most {cap_most:.0} u over the solid's top"
    ));
    b.out.notes.push(format!(
        "the valley's closing barriers: {} solids, {} raised over the table by the rule \
         (the most {most:.0} u: {}); {n_tops} tops near them a body gets onto",
        barriers.len(),
        raised.len(),
        raised.join(", ")
    ));
    Ok(())
}

/// The tiles of the pair (W5 1.2): those that touch Quarry Hills or the City, as the
/// reference finds them, a node every 16 m of the tile.
#[cfg(test)]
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

/// The two zones of the pair (W5 7, 8) and, in the first build, the valley's (W10 6.1):
/// their outlines and their air, the one sun's keys too.
fn zones(
    inp: &Inputs,
    valley: Option<&valley::Valley>,
    six: Option<&six::Six>,
) -> Result<Vec<Zone>> {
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
        // The one sun's keys the zone's own air does not give (its row of light.csv gives the
        // strength, colour, dome and least light: 2026-12-26).
        let own: Vec<String> = air.iter().map(|(k, _)| k.clone()).collect();
        air.extend(bake.iter().filter(|(k, _)| !own.contains(k)).cloned());
        out.push(Zone {
            key: key.to_string(),
            outline: inp.zone(id)?.iter().map(|&p| units(p)).collect(),
            air,
        });
    }
    if let Some(v) = valley {
        let mut air = valley::air(v)?;
        air.extend(bake.iter().cloned());
        out.push(Zone {
            key: v.str(&["zone", "key"])?.to_string(),
            outline: inp
                .zone(v.str(&["frame", "zone"])?)?
                .iter()
                .map(|&p| units(p))
                .collect(),
            air,
        });
    }
    // The six zones the build opens, in the plan's order: their air (G3's light.csv and W8's
    // ambience), the music keys (the zone's own of its `[air]` table, else the orchestrator's
    // of 2026-12-26: no piece of its own, the round of its fights), the one sun's keys after
    // them (the row's own strength, colour, dome and least light first: a zone's air takes
    // the first of a key).
    if let Some(s) = six {
        for (id, key) in six::ZONES {
            if !s.opens(id) {
                continue;
            }
            let mut air = s.air(key)?;
            let (music, danger) = s.music(key)?;
            air.push(("gm_music".into(), music));
            air.push(("gm_danger".into(), danger));
            air.sort();
            air.extend(
                bake.iter()
                    .filter(|(k, _)| !air.iter().any(|(a, _)| a == k))
                    .cloned()
                    .collect::<Vec<_>>(),
            );
            out.push(Zone {
                key: key.to_string(),
                outline: inp.zone(id)?.iter().map(|&p| units(p)).collect(),
                air,
            });
        }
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
    for (k, &(_, b, level)) in r.reaches.iter().enumerate() {
        // From the reach's first sample to the next's: a weir moved off a water gate's
        // grille (ground.rs `WEIR_OUT_M`) moves its water's end with it.
        let (ka, kb) = (r.begin[k], r.begin.get(k + 1).map_or(r.at[b], |&e| e));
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

/// How near a spawn lies to another of its group (units): the spawns about one place.
const REST_GROUP_U: f32 = 48.0 * 32.0;

/// Each zone none of whose spawns names a rest place: its spawns (not a newcomer's, not a
/// door's arrivals) in groups of those within 48 m of one another, each group a rest place
/// keyed by the zone and its number. The keys made, said.
fn rest_places(places: &mut [Entity], zones: &[Zone]) -> Vec<String> {
    let zone_of = |e: &Entity| {
        e.origin()
            .and_then(|o| zones.iter().position(|z| z.holds(o.x, o.y)))
    };
    let spawn = |e: &Entity| {
        e.classname() == "gm_spawn"
            && e.f32("first").unwrap_or(0.0) == 0.0
            && !e.get("rest").unwrap_or("").starts_with("from:")
    };
    let mut made = Vec::new();
    for (zi, z) in zones.iter().enumerate() {
        let has = places.iter().any(|e| {
            spawn(e) && zone_of(e) == Some(zi) && !e.get("rest").unwrap_or("").trim().is_empty()
        });
        if has {
            continue;
        }
        let ids: Vec<usize> = (0..places.len())
            .filter(|&k| spawn(&places[k]) && zone_of(&places[k]) == Some(zi))
            .collect();
        let mut group: Vec<Option<usize>> = vec![None; ids.len()];
        let mut n = 0;
        for a in 0..ids.len() {
            if group[a].is_some() {
                continue;
            }
            group[a] = Some(n);
            let mut stack = vec![a];
            while let Some(c) = stack.pop() {
                let oc = places[ids[c]].origin().expect("a spawn has an origin");
                for b in 0..ids.len() {
                    if group[b].is_none() {
                        let ob = places[ids[b]].origin().expect("a spawn has an origin");
                        if (oc.x - ob.x).hypot(oc.y - ob.y) <= REST_GROUP_U {
                            group[b] = Some(n);
                            stack.push(b);
                        }
                    }
                }
            }
            n += 1;
        }
        for (a, &k) in ids.iter().enumerate() {
            let key = format!("{}.{}", z.key, group[a].unwrap_or(0) + 1);
            let e = &mut places[k];
            e.props.retain(|kv| kv.0 != "rest");
            e.props.push(("rest".to_string(), key.clone()));
            if !made.contains(&key) {
                made.push(key);
            }
        }
    }
    made
}
