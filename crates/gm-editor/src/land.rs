//! The built land as the page sees it (docs/EDITOR.md 2): its zones, pieces, places and
//! instances, the ground under a point, and the plan `gm-tools land picture` draws of it.
//! Everything here is read from the land's directory through `gm-land`; nothing is computed
//! anew from the tables.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, anyhow, bail};
use gm_land::LandDir;
use gm_land::world::LandWorld;
use serde_json::{Value, json};

/// A model placed by the generator (a tree, a crop, a rock, a thing of the dressing).
#[derive(Clone, Debug)]
pub struct Inst {
    pub model: String,
    /// Units.
    pub at: [f64; 3],
    pub yaw: f64,
    pub scale: f64,
}

/// A land's directory, read.
pub struct Built {
    pub dir: PathBuf,
    pub hash: u64,
    /// A tile's side in units.
    pub side: u32,
    pub tiles: Vec<[i32; 2]>,
    pub zones: Vec<(String, Vec<[i32; 2]>)>,
    pub pieces: Vec<Value>,
    pub places: Vec<Value>,
    pub instances: Vec<Inst>,
    /// The instances by cell of `GRID` units, for the nearest one to a point.
    grid: HashMap<[i32; 2], Vec<usize>>,
    world: LandWorld,
    palette: Vec<String>,
}

const GRID: f64 = 512.0;

impl Built {
    /// The land in `dir`: its manifest, every tile, every piece.
    pub fn open(dir: &Path) -> Result<Built> {
        let land =
            LandDir::open(dir).with_context(|| format!("reading the land in {}", dir.display()))?;
        let m = &land.manifest;
        let mut instances = Vec::new();
        let mut grid: HashMap<[i32; 2], Vec<usize>> = HashMap::new();
        for t in &m.tiles {
            let r = land.tile(t.at)?;
            for i in &r.data.instances {
                let at = [
                    f64::from(i.at[0]) / 4.0,
                    f64::from(i.at[1]) / 4.0,
                    f64::from(i.at[2]) / 4.0,
                ];
                let cell = [(at[0] / GRID).floor() as i32, (at[1] / GRID).floor() as i32];
                grid.entry(cell).or_default().push(instances.len());
                instances.push(Inst {
                    model: m
                        .models
                        .get(usize::from(i.model))
                        .cloned()
                        .unwrap_or_default(),
                    at,
                    yaw: f64::from(i.yaw) / 10.0,
                    scale: f64::from(i.scale) / 1000.0,
                });
            }
        }
        let pieces = m
            .pieces
            .iter()
            .map(|p| json!({"name": p.name, "offset": p.offset, "mins": p.mins, "maxs": p.maxs}))
            .collect();
        let places = m
            .entities()?
            .iter()
            .map(|e| {
                let props: Vec<[&str; 2]> = e
                    .props
                    .iter()
                    .map(|(k, v)| [k.as_str(), v.as_str()])
                    .collect();
                json!({"class": e.classname(), "props": props})
            })
            .collect();
        let world = land.world()?;
        Ok(Built {
            dir: dir.to_path_buf(),
            hash: land.hash,
            side: m.side,
            tiles: m.tiles.iter().map(|t| t.at).collect(),
            zones: m
                .zones
                .iter()
                .map(|z| (z.key.clone(), z.outline.clone()))
                .collect(),
            pieces,
            places,
            instances,
            grid,
            world,
            palette: m.palette.iter().map(|p| p.key.clone()).collect(),
        })
    }

    /// The ground under a point: its height in units, its kind's paint, its zone.
    pub fn ground(&self, x: f64, y: f64) -> Value {
        let g = self.world.ground_at(x as f32, y as f32);
        let zone = self
            .world
            .zone_at(x as f32, y as f32)
            .and_then(|z| self.zones.get(z.zone))
            .map(|(k, _)| k.clone());
        match g {
            Some(g) => json!({
                "height": g.height,
                "kind": g.kind.and_then(|k| self.palette.get(usize::from(k))),
                "zone": zone,
            }),
            None => json!({"height": Value::Null, "kind": Value::Null, "zone": zone}),
        }
    }

    /// The ground's height under a point, or none (no tile, a hole).
    pub fn height(&self, x: f64, y: f64) -> Option<f64> {
        self.world
            .ground_at(x as f32, y as f32)
            .map(|g| f64::from(g.height))
    }

    /// The instance nearest to a point within `within` units, and how far.
    pub fn nearest(&self, x: f64, y: f64, within: f64) -> Option<(&Inst, f64)> {
        let c = [(x / GRID).floor() as i32, (y / GRID).floor() as i32];
        let reach = (within / GRID).ceil() as i32;
        let mut best: Option<(&Inst, f64)> = None;
        for dx in -reach..=reach {
            for dy in -reach..=reach {
                let Some(list) = self.grid.get(&[c[0] + dx, c[1] + dy]) else {
                    continue;
                };
                for &k in list {
                    let i = &self.instances[k];
                    let d = ((i.at[0] - x).powi(2) + (i.at[1] - y).powi(2)).sqrt();
                    if d <= within && best.is_none_or(|(_, b)| d < b) {
                        best = Some((i, d));
                    }
                }
            }
        }
        best
    }

    /// A zone's outline's bounds in units: west, south, east, north.
    pub fn bounds(&self, zone: &str) -> Result<[i64; 4]> {
        let (_, o) = self.zones.iter().find(|(k, _)| k == zone).ok_or_else(|| {
            anyhow!(
                "the land has no zone {zone}; it has {}",
                self.zone_keys().join(", ")
            )
        })?;
        let mut b = [i64::MAX, i64::MAX, i64::MIN, i64::MIN];
        for p in o {
            b[0] = b[0].min(i64::from(p[0]));
            b[1] = b[1].min(i64::from(p[1]));
            b[2] = b[2].max(i64::from(p[0]));
            b[3] = b[3].max(i64::from(p[1]));
        }
        Ok(b)
    }

    pub fn zone_keys(&self) -> Vec<String> {
        self.zones.iter().map(|(k, _)| k.clone()).collect()
    }

    /// The window of tiles (first and last column, first and last row) that holds a
    /// rectangle of units, clipped to the tiles the land has.
    pub fn tiles_over(&self, b: [i64; 4]) -> [i32; 4] {
        let side = i64::from(self.side);
        let div = |v: i64| v.div_euclid(side) as i32;
        let mut w = [div(b[0]), div(b[2]), div(b[1]), div(b[3])];
        let cs: Vec<i32> = self.tiles.iter().map(|t| t[0]).collect();
        let rs: Vec<i32> = self.tiles.iter().map(|t| t[1]).collect();
        if let (Some(&c0), Some(&c1), Some(&r0), Some(&r1)) = (
            cs.iter().min(),
            cs.iter().max(),
            rs.iter().min(),
            rs.iter().max(),
        ) {
            w = [w[0].max(c0), w[1].min(c1), w[2].max(r0), w[3].min(r1)];
        }
        w
    }

    /// What the page wants of the land at once.
    pub fn summary(&self, zone: &str) -> Result<Value> {
        let b = self.bounds(zone)?;
        Ok(json!({
            "dir": self.dir.display().to_string(),
            "hash": format!("{:#018x}", self.hash),
            "side": self.side,
            "bounds": b,
            "tiles": self.tiles_over(b),
            "zones": self.zones.iter().map(|(k, o)| json!({"key": k, "outline": o})).collect::<Vec<_>>(),
            "pieces": self.pieces,
            "places": self.places,
            "instances": self.instances.len(),
        }))
    }
}

/// What a drawing needs of the built land: where it is, which build it is, its tiles' side.
pub struct Drawn {
    pub dir: PathBuf,
    pub hash: u64,
    pub side: u32,
}

/// The most a picture may be: pixels (a window of 4,096 by 4,096), and tiles at once (the
/// zone's own window at 2 m a pixel and coarser; a few tiles finer). A request past these is
/// refused before anything is drawn (a whole land at 0.0625 m a pixel would be 49,000 by
/// 53,000 pixels and eat the machine).
pub const MAX_PIXELS: f64 = 4096.0 * 4096.0;
pub const MAX_TILES_FINE: i64 = 16;
pub const MAX_TILES_COARSE: i64 = 400;

/// A plan of a window of tiles at `scale` metres a pixel, drawn once by `gm-tools land
/// picture` and kept under the editor's scratch directory by the land's hash: the frame is
/// the tiles' (`x0 = c0 * side`, `y0 = r0 * side`; rows from the north). The file's path.
pub fn picture(
    gm_tools: &Path,
    root: &Path,
    built: &Drawn,
    cache: &Path,
    tiles: [i32; 4],
    scale: f64,
) -> Result<PathBuf> {
    if tiles[0] > tiles[1] || tiles[2] > tiles[3] {
        bail!("an empty window of tiles");
    }
    if !(0.25..=16.0).contains(&scale) {
        bail!("a scale of {scale} m a pixel is not drawn (0.25 to 16)");
    }
    let n = i64::from(tiles[1] - tiles[0] + 1) * i64::from(tiles[3] - tiles[2] + 1);
    let most = if scale >= 2.0 {
        MAX_TILES_COARSE
    } else {
        MAX_TILES_FINE
    };
    if n > most {
        bail!("{n} tiles at {scale} m a pixel: at most {most} are drawn at once");
    }
    let px_a_tile = f64::from(built.side) / (32.0 * scale);
    if n as f64 * px_a_tile * px_a_tile > MAX_PIXELS {
        bail!("{n} tiles at {scale} m a pixel would be more than 4,096 by 4,096 pixels: not drawn");
    }
    std::fs::create_dir_all(cache)?;
    let out = cache.join(format!(
        "{:016x}-c{}_{}-r{}_{}-s{}.png",
        built.hash,
        tiles[0],
        tiles[1],
        tiles[2],
        tiles[3],
        (scale * 1000.0).round() as u32
    ));
    if out.is_file() {
        return Ok(out);
    }
    let tmp = out.with_extension("part.png");
    let o = Command::new(gm_tools)
        .current_dir(root)
        .args(["land", "picture"])
        .arg(&built.dir)
        .arg("--out")
        .arg(&tmp)
        .args(["--scale", &scale.to_string(), "--tiles"])
        .arg(format!(
            "{},{},{},{}",
            tiles[0], tiles[1], tiles[2], tiles[3]
        ))
        .output()
        .context("starting gm-tools land picture")?;
    if !o.status.success() {
        bail!(
            "land picture failed: {}{}",
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        );
    }
    std::fs::rename(&tmp, &out)?;
    Ok(out)
}
