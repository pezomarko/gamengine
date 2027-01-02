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
    /// The solids (each once) by the cells their footprints' bounds touch.
    solid_grid: HashMap<[i32; 2], Vec<usize>>,
    world: LandWorld,
    palette: Vec<String>,
}

/// A solid's footprint in units: its corners and its bottom and top heights.
struct Footprint {
    corners: Vec<[f64; 2]>,
    base: f64,
    top: f64,
}

fn footprint(s: &gm_land::Solid) -> Footprint {
    let (x, y, z) = (f64::from(s.at[0]), f64::from(s.at[1]), f64::from(s.at[2]));
    let rise = match s.roof {
        gm_land::solid::Roof::Flat => 0.0,
        gm_land::solid::Roof::Gable { rise, .. } | gm_land::solid::Roof::Apex { rise, .. } => {
            f64::from(rise) / 4.0
        }
    };
    Footprint {
        corners: s
            .corners
            .iter()
            .map(|c| [x + f64::from(c[0]) / 4.0, y + f64::from(c[1]) / 4.0])
            .collect(),
        base: z + f64::from(s.base) / 4.0,
        top: z + f64::from(s.top) / 4.0 + rise,
    }
}

fn inside(poly: &[[f64; 2]], x: f64, y: f64) -> bool {
    let n = poly.len();
    let mut c = false;
    let mut j = n.saturating_sub(1);
    for i in 0..n {
        let (p, q) = (poly[i], poly[j]);
        if (p[1] > y) != (q[1] > y) && x < (q[0] - p[0]) * (y - p[1]) / (q[1] - p[1]) + p[0] {
            c = !c;
        }
        j = i;
    }
    c
}

/// Where the segments `a-b` and `c-d` cross, or none.
fn crossing(a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]) -> Option<[f64; 2]> {
    let (r, s) = ([b[0] - a[0], b[1] - a[1]], [d[0] - c[0], d[1] - c[1]]);
    let den = r[0] * s[1] - r[1] * s[0];
    if den.abs() < 1e-9 {
        return None;
    }
    let q = [c[0] - a[0], c[1] - a[1]];
    let t = (q[0] * s[1] - q[1] * s[0]) / den;
    let u = (q[0] * r[1] - q[1] * r[0]) / den;
    ((0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u))
        .then(|| [a[0] + t * r[0], a[1] + t * r[1]])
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
        let mut solid_grid: HashMap<[i32; 2], Vec<usize>> = HashMap::new();
        for (k, s) in world.solids().iter().enumerate() {
            let f = footprint(s);
            let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
            for c in &f.corners {
                for a in 0..2 {
                    lo[a] = lo[a].min(c[a]);
                    hi[a] = hi[a].max(c[a]);
                }
            }
            if f.corners.is_empty() {
                continue;
            }
            for cx in (lo[0] / GRID).floor() as i32..=(hi[0] / GRID).floor() as i32 {
                for cy in (lo[1] / GRID).floor() as i32..=(hi[1] / GRID).floor() as i32 {
                    solid_grid.entry([cx, cy]).or_default().push(k);
                }
            }
        }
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
            solid_grid,
            world,
            palette: m.palette.iter().map(|p| p.key.clone()).collect(),
        })
    }

    /// The piece whose bounds hold `(x, y)`, by name (`church`), or none.
    pub fn piece_at(&self, x: f64, y: f64) -> Option<String> {
        self.world.pieces().iter().find_map(|p| {
            let (x0, y0) = (
                f64::from(p.offset[0] + p.mins[0]),
                f64::from(p.offset[1] + p.mins[1]),
            );
            let (x1, y1) = (
                f64::from(p.offset[0] + p.maxs[0]),
                f64::from(p.offset[1] + p.maxs[1]),
            );
            (x >= x0 && x <= x1 && y >= y0 && y <= y1).then(|| p.name.clone())
        })
    }

    /// Why a thing should not stand at `(x, y)` with its foot at `z` (units), each a warning
    /// in words, or none: off every zone or in another one than `zone`; in the water; inside a
    /// solid that is drawn (a wall, a house); inside a piece; on another thing. A thing is not
    /// in the way of itself: `own` are the places (units) of its own built instance (where its
    /// row stood when the land was built) and of the solids its row replaces or hides; a solid
    /// whose footprint's middle and an instance that stand within 12 units of one of them are
    /// left out.
    pub fn trouble(
        &self,
        x: f64,
        y: f64,
        z: f64,
        zone: &str,
        name: &str,
        own: &[[f64; 2]],
    ) -> Vec<String> {
        let is_own = |px: f64, py: f64| {
            own.iter()
                .any(|o| (o[0] - px).abs() <= 12.0 && (o[1] - py).abs() <= 12.0)
        };
        let mut out = Vec::new();
        match self.world.zone_at(x as f32, y as f32) {
            None => out.push(format!("{name} stands outside every zone of the land")),
            Some(z) => {
                if let Some((key, _)) = self.zones.get(z.zone)
                    && key != zone
                {
                    out.push(format!("{name} stands in {key}, not in this zone"));
                }
            }
        }
        if let (Some(w), Some(g)) = (
            self.world.water_at(x as f32, y as f32),
            self.world.ground_at(x as f32, y as f32),
        ) && f64::from(w.level) > f64::from(g.height) + 2.0
        {
            out.push(format!(
                "{name} stands in the water ({}, {:.1} m deep)",
                self.world
                    .waters()
                    .get(w.water)
                    .map(|b| b.key.as_str())
                    .unwrap_or("?"),
                (f64::from(w.level) - f64::from(g.height)) / 32.0
            ));
        }
        if let Some(p) = self.piece_at(x, y) {
            out.push(format!(
                "{name} stands inside the piece {p} (its rooms are in the piece's own table)"
            ));
        }
        let cell = [(x / GRID).floor() as i32, (y / GRID).floor() as i32];
        if let Some(list) = self.solid_grid.get(&cell) {
            let solids = self.world.solids();
            for &k in list {
                let s = &solids[k];
                let f = footprint(s);
                if is_own(f64::from(s.at[0]), f64::from(s.at[1])) {
                    continue;
                }
                if inside(&f.corners, x, y) && z + 8.0 >= f.base && z + 8.0 <= f.top {
                    out.push(format!(
                        "{name} stands inside a solid ({} high over {:.1} m of ground{})",
                        format_args!("{:.1} m", (f.top - f.base) / 32.0),
                        f.base / 32.0,
                        if s.clip { ", a clip" } else { "" }
                    ));
                    break;
                }
            }
        }
        if let Some((i, d)) = self.nearest_but(x, y, 16.0, &is_own)
            && d < 16.0
        {
            out.push(format!(
                "{name} stands on another thing ({}, {:.1} m off)",
                i.model,
                d / 32.0
            ));
        }
        out
    }

    /// A drawn solid (a wall, a house; not a clip) whose footprint meets the rectangle
    /// `[x0, y0, x1, y1]` (units) above the ground: said in words, with where it meets, or
    /// none. A plot or a level pad laid across a wall is nothing the land's check sees.
    pub fn solid_in_rect(&self, r: [f64; 4], name: &str) -> Option<String> {
        let solids = self.world.solids();
        let corners = [[r[0], r[1]], [r[2], r[1]], [r[2], r[3]], [r[0], r[3]]];
        let mut seen: Vec<usize> = Vec::new();
        for cx in (r[0] / GRID).floor() as i32..=(r[2] / GRID).floor() as i32 {
            for cy in (r[1] / GRID).floor() as i32..=(r[3] / GRID).floor() as i32 {
                let Some(list) = self.solid_grid.get(&[cx, cy]) else {
                    continue;
                };
                for &k in list {
                    if seen.contains(&k) {
                        continue;
                    }
                    seen.push(k);
                    let s = &solids[k];
                    if s.clip {
                        continue;
                    }
                    let f = footprint(s);
                    // A solid that stands on the ground there: its base within 3 m of the
                    // ground under its first corner (a wall top or a roof is not in the way).
                    let Some(c0) = f.corners.first() else {
                        continue;
                    };
                    let ground = self.height(c0[0], c0[1]).unwrap_or(f.base);
                    if f.base > ground + 96.0 || f.top - f.base < 16.0 {
                        continue;
                    }
                    // A thing's own collider (a haystack's 3 m box in its field) is not a
                    // wall: only a solid 5 m long or more is in the way of a plot.
                    let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
                    for c in &f.corners {
                        for a in 0..2 {
                            lo[a] = lo[a].min(c[a]);
                            hi[a] = hi[a].max(c[a]);
                        }
                    }
                    if (hi[0] - lo[0]).max(hi[1] - lo[1]) < 160.0 {
                        continue;
                    }
                    let met = f
                        .corners
                        .iter()
                        .find(|c| c[0] >= r[0] && c[0] <= r[2] && c[1] >= r[1] && c[1] <= r[3])
                        .copied()
                        .or_else(|| {
                            corners
                                .iter()
                                .find(|c| inside(&f.corners, c[0], c[1]))
                                .copied()
                        })
                        .or_else(|| {
                            // Neither holds a corner of the other: a wall through the whole
                            // rectangle crosses one of its edges.
                            let n = f.corners.len();
                            (0..n).find_map(|i| {
                                let (a, b) = (f.corners[i], f.corners[(i + 1) % n]);
                                (0..4)
                                    .find_map(|j| crossing(a, b, corners[j], corners[(j + 1) % 4]))
                            })
                        });
                    if let Some(at) = met {
                        return Some(format!(
                            "{name} lies across a solid ({:.1} m high) at {:.0}, {:.0} m: the land's check does not see this, so look at it in the game",
                            (f.top - f.base) / 32.0,
                            at[0] / 32.0,
                            at[1] / 32.0
                        ));
                    }
                }
            }
        }
        None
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
        self.nearest_but(x, y, within, &|_, _| false)
    }

    /// The nearest instance, leaving out those at places `skip` says are the thing's own.
    fn nearest_but(
        &self,
        x: f64,
        y: f64,
        within: f64,
        skip: &dyn Fn(f64, f64) -> bool,
    ) -> Option<(&Inst, f64)> {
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
                    if skip(i.at[0], i.at[1]) {
                        continue;
                    }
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
    // `land plan` reads the window's tiles alone (`land picture` read every tile of the land
    // for each window: 2.4 s a window of the first build on this machine).
    let o = Command::new(gm_tools)
        .current_dir(root)
        .args(["land", "plan"])
        .arg(&built.dir)
        .arg("--out")
        .arg(&tmp)
        .args(["--scale", &scale.to_string(), "--tiles"])
        .arg(format!(
            "{},{},{},{}",
            tiles[0], tiles[1], tiles[2], tiles[3]
        ))
        .output()
        .context("starting gm-tools land plan")?;
    if !o.status.success() {
        bail!(
            "land plan failed: {}{}",
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        );
    }
    std::fs::rename(&tmp, &out)?;
    Ok(out)
}
