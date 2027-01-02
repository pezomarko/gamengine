//! The house's own fields (TB-288, the valley's `[fields]`; docs/WORLD.md 16): worked land
//! inside the monastery's wall, as ground first and a few standing things where a body comes
//! near. A plot is a rectangle of natural ground and the kind it wears; a cart way a line of
//! packed earth; rows lay a model every so many metres along lines inside a rectangle (or along
//! one line, with gaps), the model's Y along the line; single things stand where the table says.
//! The kinds read the plots and the ways (`kinds.rs`), the strewn rules leave the plots to their
//! own rows and lay them (`strewn.rs`); each thing is drawn within the table's reach.

use anyhow::{Result, anyhow, bail};

use super::super::geom::P;
use super::Valley;
use super::num;

/// A plot: its rectangle (west, south, east, north, metres) and the kind of ground it wears;
/// mown in swathes where it says.
pub struct Plot {
    pub key: String,
    pub rect: [f64; 4],
    pub kind: String,
    pub swathes: Option<Swathes>,
}

/// A plot's swathes: inside a rectangle, lines along x or y every `every` metres, a swathe
/// `width` metres wide from each (the first at the rectangle's near edge), its own kind.
pub struct Swathes {
    pub rect: [f64; 4],
    pub along_x: bool,
    pub every: f64,
    pub width: f64,
    pub kind: String,
}

impl Plot {
    /// The kind of ground at a point of the plot: a swathe's where one lies, else the plot's.
    pub fn kind_at(&self, p: P) -> &str {
        if let Some(w) = &self.swathes {
            let r = w.rect;
            if p[0] >= r[0] && p[0] <= r[2] && p[1] >= r[1] && p[1] <= r[3] {
                let c = if w.along_x { p[1] - r[1] } else { p[0] - r[0] };
                if c.rem_euclid(w.every) < w.width {
                    return &w.kind;
                }
            }
        }
        &self.kind
    }
}

/// How a row's things are laid.
pub enum Lay {
    /// Lines `across` apart inside a rectangle (west, south, east, north), along x or y, the
    /// first half a line in.
    Rect {
        rect: [f64; 4],
        along_x: bool,
        across: f64,
    },
    /// One line from `a` to `b`, less its gaps (a point and a width each).
    Line { a: P, b: P, gaps: Vec<(P, f64)> },
}

/// A row rule: which plot it belongs to, its model, how it is laid, a thing every `along`
/// metres, every other line half a step on when staggered, and by a draw of `seed` (when it
/// has one) any yaw and a place up to `jitter` metres off its spot either way.
pub struct Rows {
    pub plot: String,
    pub model: String,
    pub lay: Lay,
    pub along: f64,
    pub stagger: bool,
    pub seed: Option<u64>,
    pub jitter: f64,
}

/// A thing of a plot where the table says: its model, place (metres) and yaw (degrees).
pub struct Single {
    pub plot: String,
    pub model: String,
    pub at: P,
    pub yaw: f64,
}

/// The valley's `[fields]`.
pub struct Fields {
    /// How far from the eye each thing of the fields is drawn, metres (`TileData::within_m`).
    pub reach_m: u16,
    pub way_kind: String,
    pub way_half: f64,
    pub ways: Vec<(String, Vec<P>)>,
    pub plots: Vec<Plot>,
    pub rows: Vec<Rows>,
    pub things: Vec<Single>,
}

/// A place a row lays: its spot (metres), its yaw (degrees), and the line and the step it is
/// (its draw's cell).
pub struct Spot {
    pub at: P,
    pub yaw: f64,
    pub cell: (i64, i64),
}

fn rect(v: &toml::Value, what: &str) -> Result<[f64; 4]> {
    let r: Vec<f64> = v
        .as_array()
        .and_then(|a| a.iter().map(num).collect())
        .ok_or_else(|| anyhow!("[fields] {what}: rect_m is not four numbers"))?;
    if r.len() != 4 || r[0] >= r[2] || r[1] > r[3] {
        bail!("[fields] {what}: rect_m is west, south, east, north");
    }
    Ok([r[0], r[1], r[2], r[3]])
}

fn along_x(e: &toml::Value, what: &str) -> Result<bool> {
    match text(e, "along", what)? {
        "x" => Ok(true),
        "y" => Ok(false),
        o => bail!("[fields] {what}: along is x or y, not {o}"),
    }
}

fn text<'a>(e: &'a toml::Value, k: &str, what: &str) -> Result<&'a str> {
    e.get(k)
        .and_then(|s| s.as_str())
        .ok_or_else(|| anyhow!("[fields] {what}: no {k}"))
}

fn number(e: &toml::Value, k: &str, what: &str) -> Result<f64> {
    e.get(k)
        .and_then(num)
        .ok_or_else(|| anyhow!("[fields] {what}: no {k}"))
}

fn points(e: &toml::Value, k: &str, what: &str) -> Result<Vec<P>> {
    e.get(k)
        .and_then(super::pts)
        .ok_or_else(|| anyhow!("[fields] {what}: {k} is not a list of points"))
}

impl Fields {
    /// The valley's `[fields]`, when it has the table.
    pub fn of(v: &Valley) -> Result<Option<Fields>> {
        if !v.params.contains_key("fields") {
            return Ok(None);
        }
        let mut plots = Vec::new();
        for e in v.list(&["fields", "plots"])? {
            let key = text(e, "key", "a plot")?.to_string();
            let swathes = match e.get("swathes") {
                Some(w) => {
                    let what = format!("{key}'s swathes");
                    let s = Swathes {
                        rect: rect(
                            w.get("rect_m")
                                .ok_or_else(|| anyhow!("[fields] {what}: no rect_m"))?,
                            &what,
                        )?,
                        along_x: along_x(w, &what)?,
                        every: number(w, "every_m", &what)?,
                        width: number(w, "width_m", &what)?,
                        kind: text(w, "kind", &what)?.to_string(),
                    };
                    if s.every <= 0.0 || s.width <= 0.0 {
                        bail!("[fields] {what}: every_m and width_m are over nothing");
                    }
                    Some(s)
                }
                None => None,
            };
            plots.push(Plot {
                rect: rect(
                    e.get("rect_m")
                        .ok_or_else(|| anyhow!("[fields] {key}: no rect_m"))?,
                    &key,
                )?,
                kind: text(e, "kind", &key)?.to_string(),
                swathes,
                key,
            });
        }
        let known = |p: &str, what: &str| -> Result<String> {
            if plots.iter().any(|q| q.key == p) {
                Ok(p.to_string())
            } else {
                bail!("[fields] {what}: no plot {p}")
            }
        };
        let mut ways = Vec::new();
        for e in v.list(&["fields", "ways"])? {
            let key = text(e, "key", "a way")?.to_string();
            let line = points(e, "line_m", &key)?;
            if line.len() < 2 {
                bail!("[fields] {key}: a way's line has two points or more");
            }
            ways.push((key, line));
        }
        let mut rows = Vec::new();
        for e in v.list(&["fields", "rows"])? {
            let model = text(e, "model", "a row")?.to_string();
            let what = format!("the row of {model}");
            let plot = known(text(e, "plot", &what)?, &what)?;
            let lay = if let Some(r) = e.get("rect_m") {
                Lay::Rect {
                    rect: rect(r, &what)?,
                    along_x: along_x(e, &what)?,
                    across: number(e, "across_m", &what)?,
                }
            } else {
                let line = points(e, "line_m", &what)?;
                if line.len() != 2 {
                    bail!("[fields] {what}: line_m is two points");
                }
                let mut gaps = Vec::new();
                if let Some(g) = e.get("gaps_m").and_then(|g| g.as_array()) {
                    for g in g {
                        let g: Vec<f64> = g
                            .as_array()
                            .and_then(|a| a.iter().map(num).collect())
                            .ok_or_else(|| anyhow!("[fields] {what}: a gap is x, y, width"))?;
                        if g.len() != 3 {
                            bail!("[fields] {what}: a gap is x, y, width");
                        }
                        gaps.push(([g[0], g[1]], g[2]));
                    }
                }
                Lay::Line {
                    a: line[0],
                    b: line[1],
                    gaps,
                }
            };
            let along = number(e, "along_m", &what)?;
            if along <= 0.0 || matches!(lay, Lay::Rect { across, .. } if across <= 0.0) {
                bail!("[fields] {what}: its steps are over nothing");
            }
            rows.push(Rows {
                plot,
                model,
                lay,
                along,
                stagger: e.get("stagger").and_then(|s| s.as_bool()).unwrap_or(false),
                seed: e.get("seed").and_then(|s| s.as_integer()).map(|s| s as u64),
                jitter: e.get("jitter_m").and_then(num).unwrap_or(0.0),
            });
        }
        let mut things = Vec::new();
        for e in v.list(&["fields", "things"])? {
            let model = text(e, "model", "a thing")?.to_string();
            let what = format!("the {model}");
            let at = e
                .get("at_m")
                .and_then(super::pt)
                .ok_or_else(|| anyhow!("[fields] {what}: at_m is not a point"))?;
            things.push(Single {
                plot: known(text(e, "plot", &what)?, &what)?,
                model,
                at,
                yaw: number(e, "yaw", &what)?,
            });
        }
        let reach = v.f64(&["fields", "reach_m"])?;
        if !(1.0..=f64::from(u16::MAX)).contains(&reach) {
            bail!("[fields] reach_m: {reach} m");
        }
        Ok(Some(Fields {
            reach_m: reach.round() as u16,
            way_kind: v.str(&["fields", "way_kind"])?.to_string(),
            way_half: v.f64(&["fields", "way_half_m"])?,
            ways,
            plots,
            rows,
            things,
        }))
    }

    /// The plot a point lies in (the first that holds it).
    pub fn plot_at(&self, p: P) -> Option<&Plot> {
        self.plots.iter().find(|q| {
            let r = q.rect;
            p[0] >= r[0] && p[0] <= r[2] && p[1] >= r[1] && p[1] <= r[3]
        })
    }

    /// Whether a point lies within the half width of a cart way's line.
    pub fn on_way(&self, p: P) -> bool {
        self.ways.iter().any(|(_, line)| {
            line.windows(2)
                .any(|w| seg_dist(w[0], w[1], p) <= self.way_half)
        })
    }
}

/// The distance of `p` from the segment `a`-`b`.
fn seg_dist(a: P, b: P, p: P) -> f64 {
    let (ux, uy) = (b[0] - a[0], b[1] - a[1]);
    let l2 = ux * ux + uy * uy;
    let t = if l2 > 0.0 {
        (((p[0] - a[0]) * ux + (p[1] - a[1]) * uy) / l2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (p[0] - a[0] - t * ux).hypot(p[1] - a[1] - t * uy)
}

impl Rows {
    /// The spots the row lays, before the land is asked: on each line a thing every `along`
    /// from half a step in (a whole step on every other line when staggered), none whose half
    /// step passes the line's far end, none in a gap (its middle within half the gap's width
    /// of the gap's point); the model's Y along the line.
    pub fn spots(&self) -> Vec<Spot> {
        let mut out = Vec::new();
        let mut line = |k: i64, a: P, b: P, gaps: &[(P, f64)]| {
            let l = (b[0] - a[0]).hypot(b[1] - a[1]);
            if l <= 0.0 {
                return;
            }
            let (tx, ty) = ((b[0] - a[0]) / l, (b[1] - a[1]) / l);
            let yaw = ty.atan2(tx).to_degrees() - 90.0;
            let first = if self.stagger && k % 2 == 1 {
                self.along
            } else {
                self.along / 2.0
            };
            // A count of steps, not a sum of floats: it ends.
            let n = ((l - first - self.along / 2.0) / self.along + 1e-6).floor();
            for i in 0..=(n.max(-1.0) as i64) {
                let s = first + self.along * i as f64;
                let p = [a[0] + tx * s, a[1] + ty * s];
                if gaps
                    .iter()
                    .any(|(g, w)| (p[0] - g[0]).hypot(p[1] - g[1]) <= w / 2.0)
                {
                    continue;
                }
                out.push(Spot {
                    at: p,
                    yaw,
                    cell: (k, i),
                });
            }
        };
        match &self.lay {
            Lay::Rect {
                rect: r,
                along_x,
                across,
            } => {
                let (lo, hi) = if *along_x { (r[1], r[3]) } else { (r[0], r[2]) };
                let n = ((hi - lo - across / 2.0) / across + 1e-6).floor();
                for k in 0..=(n.max(-1.0) as i64) {
                    let c = lo + across * (k as f64 + 0.5);
                    if *along_x {
                        line(k, [r[0], c], [r[2], c], &[]);
                    } else {
                        line(k, [c, r[1]], [c, r[3]], &[]);
                    }
                }
            }
            Lay::Line { a, b, gaps } => line(0, *a, *b, gaps),
        }
        out
    }
}
