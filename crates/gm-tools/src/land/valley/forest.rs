//! The valley's forest (docs/WORLD.md 16, board card TB-207; the land's design, section 5, kept
//! outside the repository): wood wherever the valley is not a clearing (`clearings.csv`: the
//! fields, the Green, the farms, the orchard, the terraces, the precinct, the meadows, the
//! quarry, the camps' grounds, the passes' inner ground, the bare hilltops and the glades), a
//! way's or the stream's margin, or a ride along a kept sight line, nor shaped by another rule,
//! nor steeper than 35 degrees, nor within `[forest] line_m` of the valley's line. In place of
//! the owner's five woods' outlines.

use anyhow::{Context, Result, anyhow, bail};

use super::super::geom::{Indexed, P, SegIndex, dist, in_poly};
use super::super::ground::Ground;
use super::super::heights::Heights;
use super::super::inputs::Inputs;
use super::Valley;
use super::ground::{ValleyGround, tag};

/// A clearing's outline: a polygon (with its bounds: west, east, south, north) or a circle.
#[derive(Clone, Debug)]
pub enum Shape {
    Poly(Vec<P>, [f64; 4]),
    Circle(P, f64),
}

/// A clearing of `clearings.csv`: its key (K01..., G01...), its kind (green, field, terraces,
/// farm, precinct, meadow, quarry, camp, pass, hilltop, glade) and its outline.
#[derive(Clone, Debug)]
#[cfg_attr(not(test), allow(dead_code))]
pub struct Clearing {
    pub key: String,
    pub kind: String,
    pub shape: Shape,
}

impl Clearing {
    pub fn holds(&self, x: f64, y: f64) -> bool {
        match &self.shape {
            Shape::Poly(p, b) => {
                x >= b[0] && x <= b[1] && y >= b[2] && y <= b[3] && in_poly(p, x, y)
            }
            Shape::Circle(c, r) => dist(*c, [x, y]) < *r,
        }
    }

    /// Whether the meadows' single oaks and groups grow in it (the open land of before the
    /// forest: the Green, the fields, the meadows).
    pub fn open_land(&self) -> bool {
        ["green", "field", "meadow"].contains(&self.kind.as_str())
    }
}

/// A kept sight line a ride runs along (`[relief] lines` by its key, `[forest] rides`): its
/// eye and target (metres), how far short of the target it stops and the room it keeps over
/// what stands under it.
#[derive(Clone, Debug)]
struct Line {
    e: [f64; 3],
    t: [f64; 3],
    stop: f64,
    room: f64,
}

/// Where a point of the valley stands with respect to the forest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Site {
    Forest,
    /// In the clearing of that index.
    Clearing(usize),
    /// Within a way's or the stream's margin, or within `[forest] line_m` of the valley's line.
    Margin,
    /// Along a ride: within its half width of a kept line that runs low over the ground.
    Ride,
}

/// How old a stand of the forest is (TB-261): young trees close and low, grown wood, or an
/// old grove where the old trees stand together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Age {
    Young,
    Grown,
    Old,
}

/// The forest's rule and its numbers (`[forest]`).
pub struct Forest {
    pub clearings: Vec<Clearing>,
    /// The ways (each within its formation's half and its margin), the stream's line and the
    /// valley's line.
    margins: SegIndex,
    margin_of: Vec<f64>,
    rides: Vec<Line>,
    ride_half: f64,
    ride_room: f64,
    old_half: f64,
    old_room: f64,
    pub steep_deg: f64,
    /// The clumps' noise (`[forest] clumps`), its period (units) and octaves, and the noise
    /// below which the wood opens and above which it stands closed.
    clumps: (gm_land::noise::ValueNoise, u32, u32, f64, f64),
    /// The stands' ages (`[forest] ages`, TB-261): the noise, its period (units) and octaves,
    /// and the noise below which a stand is young and above which it is an old grove.
    ages: (gm_land::noise::ValueNoise, u32, u32, f64, f64),
    /// The first walk's ways (`[forest] ages` off_walk, TB-264), each within off_walk_m: no
    /// young stand there, grown wood in its place.
    off_walk: SegIndex,
    /// Under this clumps' weight the wood's floor is the open land's kind (an opening).
    pub grass_below: f64,
}

/// A point of `points_m`: "x y".
fn point(s: &str) -> Result<P> {
    let v: Vec<f64> = s
        .split_whitespace()
        .map(|n| n.parse::<f64>().map_err(|e| anyhow!("{s:?}: {e}")))
        .collect::<Result<_>>()?;
    match v[..] {
        [x, y] => Ok([x, y]),
        _ => bail!("{s:?} is not a point"),
    }
}

impl Forest {
    pub fn new(inp: &Inputs, v: &Valley, vg: &ValleyGround) -> Result<Forest> {
        let f = |k: &str| v.f64(&["forest", k]);
        let name = v.str(&["forest", "clearings"])?;
        let path = v.dir.join(name);
        let text = std::fs::read_to_string(&path)
            .with_context(|| format!("reading {}", path.display()))?;
        let mut lines = text.lines();
        let head = super::dressing::cells(lines.next().ok_or_else(|| anyhow!("{name} is empty"))?);
        let col = |k: &str| {
            head.iter()
                .position(|h| h == k)
                .ok_or_else(|| anyhow!("{name} has no column {k}"))
        };
        let (ck, ckind, cshape, cpts) =
            (col("key")?, col("kind")?, col("shape")?, col("points_m")?);
        let mut clearings = Vec::new();
        for l in lines.filter(|l| !l.trim().is_empty()) {
            let c = super::dressing::cells(l);
            if c.len() != head.len() {
                bail!("{name}: {l:?} has {} cells of {}", c.len(), head.len());
            }
            let shape = match c[cshape].as_str() {
                "poly" => {
                    let pts: Vec<P> = c[cpts].split(';').map(point).collect::<Result<_>>()?;
                    let b = super::lines::bbox(&pts);
                    Shape::Poly(pts, b)
                }
                "circle" => {
                    let v: Vec<f64> = c[cpts]
                        .split_whitespace()
                        .map(|n| n.parse::<f64>())
                        .collect::<Result<_, _>>()
                        .map_err(|e| anyhow!("{name} {}: {e}", c[ck]))?;
                    if v.len() != 3 {
                        bail!("{name} {}: a circle is x y r", c[ck]);
                    }
                    Shape::Circle([v[0], v[1]], v[2])
                }
                s => bail!("{name} {}: no shape {s}", c[ck]),
            };
            clearings.push(Clearing {
                key: c[ck].clone(),
                kind: c[ckind].clone(),
                shape,
            });
        }
        let roads: Vec<String> = v
            .list(&["forest", "road_ways"])?
            .iter()
            .filter_map(|w| w.as_str().map(str::to_string))
            .collect();
        for r in &roads {
            if !vg.ways.iter().any(|w| &w.id == r) {
                bail!("[forest] road_ways: the valley has no way {r}");
            }
        }
        let (road_m, path_m, stream_m) = (
            f("margin_road_m")?,
            f("margin_path_m")?,
            f("margin_stream_m")?,
        );
        let mut indexed = Vec::new();
        let mut margin_of = Vec::new();
        for w in &vg.ways {
            let m = w.a
                + if roads.contains(&w.id) {
                    road_m
                } else {
                    path_m
                };
            indexed.push(Indexed {
                pts: w.pts.clone(),
                s: w.s.clone(),
                reach: m,
            });
            margin_of.push(m);
        }
        indexed.push(Indexed {
            pts: vg.stream.pts.clone(),
            s: vg.stream.s.clone(),
            reach: stream_m,
        });
        margin_of.push(stream_m);
        // The valley's line: no trunk a body could stand on within `line_m` of it (a Leap onto
        // a trunk's top is no floor the land check's flights launch from).
        let line_m = f("line_m")?;
        let ring = super::lines::closed(inp.zone("mv")?);
        indexed.push(Indexed {
            s: super::super::geom::arcs(&ring),
            pts: ring,
            reach: line_m,
        });
        margin_of.push(line_m);
        let keys: Vec<&str> = v
            .list(&["forest", "rides"])?
            .iter()
            .filter_map(|k| k.as_str())
            .collect();
        let mut rides = Vec::new();
        for k in &keys {
            let t = v
                .list(&["relief", "lines"])?
                .iter()
                .find(|t| t.get("key").and_then(|x| x.as_str()) == Some(k))
                .ok_or_else(|| anyhow!("[forest] rides: [relief] lines has no {k}"))?;
            let g = |c: &str| {
                t.get(c)
                    .and_then(super::num)
                    .ok_or_else(|| anyhow!("[relief] lines {k}: no {c}"))
            };
            rides.push(Line {
                e: [g("x")?, g("y")?, g("z")?],
                t: [g("tx")?, g("ty")?, g("tz")?],
                stop: g("stop_m")?,
                room: g("room_m")?,
            });
        }
        // The first walk (TB-264): the first way whole, every later one from its point nearest
        // the first's start (where the cart track leaves the Dungeon Road) to its end.
        let off_walk = {
            let off_m = v.f64(&["forest", "ages", "off_walk_m"])?;
            let mut lines = Vec::new();
            let mut start: Option<P> = None;
            for id in v.list(&["forest", "ages", "off_walk"])?.iter() {
                let id = id
                    .as_str()
                    .ok_or_else(|| anyhow!("[forest] ages off_walk: a way's id is a string"))?;
                let w =
                    vg.ways.iter().find(|w| w.id == id).ok_or_else(|| {
                        anyhow!("[forest] ages off_walk: the valley has no way {id}")
                    })?;
                let from = match start {
                    None => {
                        start = w.pts.first().copied();
                        0
                    }
                    Some(s) => (0..w.pts.len())
                        .min_by(|&a, &b| dist(w.pts[a], s).total_cmp(&dist(w.pts[b], s)))
                        .unwrap_or(0),
                };
                lines.push(Indexed::new(w.pts[from..].to_vec(), off_m));
            }
            SegIndex::new(lines)
        };
        Ok(Forest {
            clearings,
            off_walk,
            margins: SegIndex::new(indexed),
            margin_of,
            rides,
            ride_half: f("ride_half_m")?,
            ride_room: f("ride_room_m")?,
            old_half: f("old_half_m")?,
            old_room: f("old_room_m")?,
            clumps: {
                let c = |k: &str| v.f64(&["forest", "clumps", k]);
                (
                    gm_land::noise::ValueNoise::new(c("seed")? as u64),
                    (c("period_m")? * 32.0).round() as u32,
                    c("octaves")? as u32,
                    c("open_n")?,
                    c("closed_n")?,
                )
            },
            grass_below: v.f64(&["forest", "clumps", "grass_below"])?,
            ages: {
                let c = |k: &str| v.f64(&["forest", "ages", k]);
                (
                    gm_land::noise::ValueNoise::new(c("seed")? as u64),
                    (c("period_m")? * 32.0).round() as u32,
                    c("octaves")? as u32,
                    c("young_below")?,
                    c("old_above")?,
                )
            },
            steep_deg: f("steep_deg")?,
        })
    }

    /// The first clearing that holds a point.
    pub fn clearing(&self, x: f64, y: f64) -> Option<usize> {
        self.clearings.iter().position(|c| c.holds(x, y))
    }

    /// Whether a point lies within a way's or the stream's margin.
    pub fn margin(&self, x: f64, y: f64) -> bool {
        self.margins
            .query(x, y)
            .iter()
            .any(|n| n.d <= self.margin_of[n.line])
    }

    /// Whether a point on ground `z` lies within `half` of a ride's line where the line runs
    /// lower than `room` over it, `room` given or the line's own (between the eye and
    /// `stop_m` short of the target).
    fn under(&self, x: f64, y: f64, z: f64, half: f64, room: Option<f64>) -> bool {
        self.rides.iter().any(|l| {
            let (dx, dy) = (l.t[0] - l.e[0], l.t[1] - l.e[1]);
            let total = dx.hypot(dy);
            let (vx, vy) = (dx / total, dy / total);
            let along = (x - l.e[0]) * vx + (y - l.e[1]) * vy;
            if along < 0.0 || along > total - l.stop {
                return false;
            }
            let across = (-(x - l.e[0]) * vy + (y - l.e[1]) * vx).abs();
            across <= half
                && l.e[2] + (l.t[2] - l.e[2]) * along / total - z < room.unwrap_or(l.room)
        })
    }

    /// A ride: no tree of the forest there.
    pub fn ride(&self, x: f64, y: f64, z: f64) -> bool {
        self.under(x, y, z, self.ride_half, Some(self.ride_room))
    }

    /// Low wood along a ride: no old tree and no giant there.
    pub fn low_wood(&self, x: f64, y: f64, z: f64) -> bool {
        self.under(x, y, z, self.old_half, Some(self.old_room))
    }

    /// How closely the wood stands at a point, 0 (open) to 1 (a closed stand): the land's
    /// value noise (`[forest] clumps`) through a smoothstep from `open_n` to `closed_n`.
    pub fn clump(&self, x: f64, y: f64) -> f64 {
        let (n, period, octaves, open, closed) = &self.clumps;
        let v = n.fractal(
            (x * 32.0).round() as i64,
            (y * 32.0).round() as i64,
            *period,
            *octaves,
        ) as f64
            / gm_land::noise::ONE as f64;
        super::relief::smoothstep(*open, *closed, v)
    }

    /// The stand's age at a point (TB-261): a young stand, grown wood or an old grove, by the
    /// land's value noise (`[forest] ages`) under `young_below` or over `old_above`; within
    /// `off_walk_m` of the first walk's ways (TB-264) a young stand is grown wood.
    pub fn age(&self, x: f64, y: f64) -> Age {
        let (n, period, octaves, young, old) = &self.ages;
        let v = n.fractal(
            (x * 32.0).round() as i64,
            (y * 32.0).round() as i64,
            *period,
            *octaves,
        ) as f64
            / gm_land::noise::ONE as f64;
        if v < *young {
            if self.on_walk(x, y) {
                Age::Grown
            } else {
                Age::Young
            }
        } else if v > *old {
            Age::Old
        } else {
            Age::Grown
        }
    }

    /// Whether a point lies within `off_walk_m` of the first walk's ways (TB-264).
    pub fn on_walk(&self, x: f64, y: f64) -> bool {
        !self.off_walk.query(x, y).is_empty()
    }

    /// Whether a tree on ground `z` whose top stands `top` over it, within a ride's half width
    /// of its line, comes within the line's own room of it: none of any rule stands so (the
    /// Green's, the abbey slope's and the stream's trees too).
    pub fn blocks(&self, x: f64, y: f64, z: f64, top: f64) -> bool {
        self.under(x, y, z + top, self.ride_half, None)
    }

    /// Where a point on ground `z` stands: a clearing first, then a margin, then a ride.
    pub fn site(&self, x: f64, y: f64, z: f64) -> Site {
        if let Some(k) = self.clearing(x, y) {
            Site::Clearing(k)
        } else if self.margin(x, y) {
            Site::Margin
        } else if self.ride(x, y, z) {
            Site::Ride
        } else {
            Site::Forest
        }
    }

    /// The camps' grounds (clearings of kind `camp`) that hold a point.
    pub fn in_camp(&self, x: f64, y: f64) -> bool {
        self.clearings
            .iter()
            .any(|c| c.kind == "camp" && c.holds(x, y))
    }
}

/// The forest on the land's cells over the valley: a cell is wood where its middle's site is
/// the forest, its south-west node is the valley's natural ground (the terraces' banks, the
/// hollow fill and the new ground with it) and it is no steeper than `[forest] steep_deg`.
pub struct Raster {
    /// The first cell's column and row on the sheet, and the raster's size in cells.
    pub i0: usize,
    pub j0: usize,
    pub w: usize,
    pub h: usize,
    pub wood: Vec<bool>,
    /// Each cell's distance (metres, its middle's) to the nearest cell that is not wood.
    pub to_edge: Vec<f64>,
    /// Each cell's distance (metres) to the nearest face: a cell steeper than 45 degrees, no
    /// floor of gm-core's (a body slides off it).
    pub to_face: Vec<f64>,
    /// Each cell's distance (metres) to the nearest cell with a corner under water.
    pub to_water: Vec<f64>,
    /// Each cell's slope (its steepest rise over a run).
    pub rise: Vec<f64>,
}

impl Raster {
    pub fn new(f: &Forest, g: &Ground, h: &Heights, vg: &ValleyGround, water: &[f32]) -> Raster {
        let s = &g.sheet;
        let (mut i0, mut i1, mut j0, mut j1) = (usize::MAX, 0, usize::MAX, 0);
        for j in 0..s.h {
            for i in 0..s.w {
                if g.zone[s.idx(i, j)] == vg.mv {
                    i0 = i0.min(i);
                    i1 = i1.max(i);
                    j0 = j0.min(j);
                    j1 = j1.max(j);
                }
            }
        }
        // A frame of cells round the valley that are no wood, so that its edge is an edge.
        let (i0, j0) = (i0.saturating_sub(4), j0.saturating_sub(4));
        let (i1, j1) = ((i1 + 4).min(s.w - 2), (j1 + 4).min(s.h - 2));
        let (w, hh) = (i1 - i0 + 1, j1 - j0 + 1);
        let q = |k: usize| f64::from(h.q[k]) / 128.0;
        let rise = (f.steep_deg.to_radians()).tan();
        let mut wood = vec![false; w * hh];
        let mut face = vec![false; w * hh];
        let mut wet = vec![false; w * hh];
        let mut rises = vec![0.0; w * hh];
        for jj in 0..hh {
            for ii in 0..w {
                let (i, j) = (i0 + ii, j0 + jj);
                if i < 1 || j < 1 || i >= s.w - 2 || j >= s.h - 2 {
                    continue;
                }
                let n = s.idx(i, j);
                let (h00, h10, h01, h11) = (q(n), q(n + 1), q(n + s.w), q(n + s.w + 1));
                let a = ((h00 - h10).powi(2) + (h10 - h11).powi(2)).sqrt();
                let b = ((h01 - h11).powi(2) + (h00 - h01).powi(2)).sqrt();
                face[jj * w + ii] = a.max(b) > s.step;
                rises[jj * w + ii] = a.max(b) / s.step;
                wet[jj * w + ii] = [n, n + 1, n + s.w, n + s.w + 1]
                    .iter()
                    .any(|&m| water.get(m).is_some_and(|l| !l.is_nan()));
                if g.zone[n] != vg.mv {
                    continue;
                }
                let t = g.tag[n];
                if ![0, tag::FILL, tag::TERRACE, tag::RELIEF].contains(&t) {
                    continue;
                }
                if a.max(b) / s.step > rise {
                    continue;
                }
                let (x, y) = (s.x(i) + s.step / 2.0, s.y(j) + s.step / 2.0);
                wood[jj * w + ii] = f.site(x, y, (h00 + h10 + h01 + h11) / 4.0) == Site::Forest;
            }
        }
        let open: Vec<bool> = wood.iter().map(|w| !w).collect();
        let to_edge = super::relief::edt(&open, w, hh, s.step, 1000.0);
        let to_face = super::relief::edt(&face, w, hh, s.step, 1000.0);
        let to_water = super::relief::edt(&wet, w, hh, s.step, 1000.0);
        Raster {
            i0,
            j0,
            w,
            h: hh,
            wood,
            to_edge,
            to_face,
            to_water,
            rise: rises,
        }
    }

    /// The raster's index of the cell that holds a point, if it lies on the raster.
    pub fn at(&self, g: &Ground, x: f64, y: f64) -> Option<usize> {
        let s = &g.sheet;
        let (i, j) = (
            ((x - s.x0) / s.step).floor() as i64 - self.i0 as i64,
            ((y - s.y0) / s.step).floor() as i64 - self.j0 as i64,
        );
        (i >= 0 && j >= 0 && (i as usize) < self.w && (j as usize) < self.h)
            .then(|| j as usize * self.w + i as usize)
    }

    /// The way out of the wood from a cell: the unit vector down its distance to the edge (the
    /// cells either side), east and north; none on a flat of it.
    pub fn outward(&self, k: usize) -> Option<P> {
        let (i, j) = (k % self.w, k / self.w);
        if i == 0 || j == 0 || i + 1 >= self.w || j + 1 >= self.h {
            return None;
        }
        let gx = self.to_edge[k + 1] - self.to_edge[k - 1];
        let gy = self.to_edge[k + self.w] - self.to_edge[k - self.w];
        let l = gx.hypot(gy);
        (l > 0.0).then(|| [-gx / l, -gy / l])
    }

    /// The forest's area (hectares).
    pub fn hectares(&self, g: &Ground) -> f64 {
        self.wood.iter().filter(|w| **w).count() as f64 * g.sheet.step * g.sheet.step / 10_000.0
    }

    /// The forest's edge (metres): the cell sides between wood and what is not, times pi / 4
    /// (the mean length of a curve's crossing of a square lattice's sides, by Cauchy and
    /// Crofton: a side-count overstates a line at a random bearing by 4 / pi).
    pub fn edge_m(&self, g: &Ground) -> f64 {
        let mut sides = 0usize;
        for j in 0..self.h {
            for i in 0..self.w {
                let k = j * self.w + i;
                if i + 1 < self.w && self.wood[k] != self.wood[k + 1] {
                    sides += 1;
                }
                if j + 1 < self.h && self.wood[k] != self.wood[k + self.w] {
                    sides += 1;
                }
            }
        }
        sides as f64 * g.sheet.step * std::f64::consts::FRAC_PI_4
    }
}
