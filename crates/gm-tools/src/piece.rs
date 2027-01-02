//! A piece of the land written from its table (docs/WORLD.md 2.2 and 15; study W10 5.2): a
//! building one walks into, as a small map the land places at a whole-unit offset, never
//! turned, its floor level with the land round it and the land holed under it.
//! `gm-tools map gen-piece assets/land/valley/church.csv` writes
//! `assets/maps/src/church.map`; `map build` compiles it as every map is.
//!
//! A table is the designer's, copied as it is (`assets/land/<land>/<name>.csv`). Its first
//! line says the piece's name, its origin on the land, its inner bounds and how far outside
//! them the sky seals it; then comes a row a brush (`name,kind,geometry,tex,note`) and a row
//! a thing (`entity,at,angle,note`), all in the piece's own units: x east, y north, z 0 the
//! floor.
//!
//! - `kind` is `box` (`x A..B y C..D z E..F`), `prism-xy`, `prism-xz` or `prism-yz` (a
//!   convex polygon in the first two axes swept along the third: `x,z P P P .. y C..D`), or
//!   `hull` (the convex hull of its points: `x,y,z P P ..`).
//! - `tex` is a tile, or tiles for parts: `paving (top); skip (sides, bottom)`; a face looks
//!   up (top), down (bottom) or neither (sides). `plaster_warm; stone_wall (lowest 32)` is a
//!   course of the second from the brush's foot to 32 units over the floor, the first above.
//!   A tile written `plaster_warm x2` is drawn twice as large (its faces' texture scale 2,
//!   2 to 4 allowed), and so is its baked light: a luxel is 16 texels, so the face's
//!   lightmap holds a quarter of the luxels, and the piece's `.bsp` and `.lit` a quarter of
//!   the bytes for it (2027-01-02: the infirmary's and the barn's plain walls, roofs and
//!   grounds, for the phone's world budget; docs/WORLD.md 16).
//! - A thing is a model of the scenery table (its colliders are its row's boxes, as every
//!   generator writes them), a `gm_flame` (`size` in the note), a `light` (`light` and
//!   `_color` in the note) or the `gm_spawn` that `map check` asks of every map.
//! - A model's row may have a fifth field, `when` (the header then `entity,at,angle,note,when`):
//!   a prop's condition (docs/BUILDING.md, "Props"). One drawn for some and not for others
//!   writes no collider and no shadow (TB-222): nothing of it is in the world or in the bake,
//!   as a land's gate leaves are not.
//!
//! The generator reads two things into a table that it does not write out (`Reading`): which
//! tile a roof's underside and ends wear, and the few mends where a row's own neighbours show
//! it wrong (a roof's end standing out of another roof, a dais through the apse's wall). Each
//! names the rows it changes and what it expects to find there, refuses a table where it does
//! not, and is said in the map's first lines.

use anyhow::{Context, Result, anyhow, bail};

use crate::mapgen::{Air, Bake, Collider, Map, Prop, Solid, Sun};
use crate::scenery;

const SCENERY: &str = include_str!("../../../assets/scenery/scenery.toml");

/// The land's one sun (W5 8, the pair's `[air.bake]`), which bakes every piece as it baked the
/// North Gate: the country's sun, because shadows are baked (WORLD.md 2.4).
const BAKE: Bake = Bake {
    minlight: 18,
    minlight_color: [170, 185, 220],
    sun: Some(Sun {
        light: 230,
        mangle: [20.0, -38.0, 0.0],
        color: [255, 236, 200],
        dome: 80,
        dome_color: [170, 195, 255],
        penumbra: 3,
    }),
    bounce_scale: 1.5,
    dirt_depth: 96,
};

/// Monastery Valley's air (W10 6.1, W4 5.3): the piece's own, should it be drawn as a map; on
/// the land the zone's air is drawn.
const VALLEY: Air = Air {
    sky: Some(([52, 108, 196], [214, 222, 226])),
    sun_color: Some([255, 240, 210]),
    fog: Some((0.000_012, [180, 186, 190])),
};

/// A piece's table, as read.
#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    /// The study that wrote it (`W10`).
    pub study: String,
    /// The piece's name: the stem of its table and of its map's files.
    pub name: String,
    /// Its own origin in the land's frame, whole units.
    pub offset: [i32; 3],
    /// Its inner bounds in its own frame, whole units.
    pub mins: [i32; 3],
    pub maxs: [i32; 3],
    /// How far outside the bounds the sky seals it.
    pub sky: i32,
    pub brushes: Vec<Brush>,
    pub things: Vec<Thing>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Brush {
    pub name: String,
    pub shape: Shape,
    pub tex: Tex,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    Box {
        mins: [f64; 3],
        maxs: [f64; 3],
    },
    /// A convex polygon in the axes `plane` swept along the axis `along` over `span`.
    Prism {
        plane: [usize; 2],
        along: usize,
        points: Vec<[f64; 2]>,
        span: [f64; 2],
    },
    /// The convex hull of its points.
    Hull(Vec<[f64; 3]>),
}

/// The tiles of a brush's faces: those that look up, those that look down, the rest; and a
/// course of another tile from its foot to a height over the floor.
#[derive(Clone, Debug, PartialEq)]
pub struct Tex {
    pub top: String,
    pub sides: String,
    pub bottom: String,
    pub course: Option<(String, f64)>,
}

/// A row of the things: a model, a flame, a light or the spawn.
#[derive(Clone, Debug, PartialEq)]
pub struct Thing {
    pub what: String,
    pub at: [f64; 3],
    pub angle: f64,
    pub note: String,
    /// A model's condition (`passed:toma_attack`), or none.
    pub when: Option<String>,
}

/// The fields of one line of a table: commas split them but inside quotes, `""` is a quote.
fn fields(line: &str) -> Result<Vec<String>> {
    let (mut out, mut cur, mut quoted) = (Vec::new(), String::new(), false);
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                cur.push('"');
                chars.next();
            }
            '"' => quoted = !quoted,
            ',' if !quoted => out.push(std::mem::take(&mut cur)),
            c => cur.push(c),
        }
    }
    if quoted {
        bail!("a quote is not closed");
    }
    out.push(cur);
    Ok(out)
}

fn num(s: &str) -> Result<f64> {
    s.trim()
        .parse::<f64>()
        .map_err(|_| anyhow!("`{s}` is not a number"))
}

fn whole(s: &str) -> Result<i32> {
    s.trim()
        .parse::<i32>()
        .map_err(|_| anyhow!("`{s}` is not a whole number of units"))
}

/// `A..B`.
fn range(s: &str) -> Result<[f64; 2]> {
    let (a, b) = s
        .split_once("..")
        .ok_or_else(|| anyhow!("`{s}` is not a range A..B"))?;
    let r = [num(a)?, num(b)?];
    if r[0] >= r[1] {
        bail!("the range `{s}` is empty");
    }
    Ok(r)
}

fn axis(s: &str) -> Result<usize> {
    match s {
        "x" => Ok(0),
        "y" => Ok(1),
        "z" => Ok(2),
        _ => bail!("`{s}` is not an axis"),
    }
}

/// The text of `s` after `a` and before the next `b`.
fn between<'a>(s: &'a str, a: &str, b: &str) -> Result<&'a str> {
    let from = s
        .find(a)
        .ok_or_else(|| anyhow!("the first line has no `{a}`"))?
        + a.len();
    let len = s[from..]
        .find(b)
        .ok_or_else(|| anyhow!("the first line has no `{b}` after `{a}`"))?;
    Ok(&s[from..from + len])
}

impl Shape {
    fn parse(kind: &str, geometry: &str) -> Result<Shape> {
        let words: Vec<&str> = geometry.split_whitespace().collect();
        match kind {
            "box" => {
                let [ax, ar, bx, br, cx, cr] = words[..] else {
                    bail!("a box is `x A..B y C..D z E..F`");
                };
                if [ax, bx, cx] != ["x", "y", "z"] {
                    bail!("a box is `x A..B y C..D z E..F`");
                }
                let (a, b, c) = (range(ar)?, range(br)?, range(cr)?);
                Ok(Shape::Box {
                    mins: [a[0], b[0], c[0]],
                    maxs: [a[1], b[1], c[1]],
                })
            }
            "prism-xy" | "prism-xz" | "prism-yz" => {
                let axes: Vec<usize> = kind[6..]
                    .chars()
                    .map(|c| axis(&c.to_string()))
                    .collect::<Result<_>>()?;
                let plane = [axes[0], axes[1]];
                let along = 3 - plane[0] - plane[1];
                let names = ["x", "y", "z"];
                let head = format!("{},{}", names[plane[0]], names[plane[1]]);
                if words.first() != Some(&head.as_str()) || words.len() < 6 {
                    bail!("a {kind} is `{head} P P P .. {} A..B`", names[along]);
                }
                let n = words.len();
                if axis(words[n - 2])? != along {
                    bail!("a {kind} is swept along {}", names[along]);
                }
                let points = words[1..n - 2]
                    .iter()
                    .map(|p| {
                        let (a, b) = p
                            .split_once(',')
                            .ok_or_else(|| anyhow!("`{p}` is not a point a,b"))?;
                        Ok([num(a)?, num(b)?])
                    })
                    .collect::<Result<Vec<_>>>()?;
                if points.len() < 3 {
                    bail!("a prism's polygon has three corners at least");
                }
                Ok(Shape::Prism {
                    plane,
                    along,
                    points,
                    span: range(words[n - 1])?,
                })
            }
            "hull" => {
                if words.first() != Some(&"x,y,z") || words.len() < 5 {
                    bail!("a hull is `x,y,z P P P P ..`");
                }
                let points = words[1..]
                    .iter()
                    .map(|p| {
                        let v: Vec<&str> = p.split(',').collect();
                        let [a, b, c] = v[..] else {
                            bail!("`{p}` is not a point a,b,c");
                        };
                        Ok([num(a)?, num(b)?, num(c)?])
                    })
                    .collect::<Result<Vec<_>>>()?;
                Ok(Shape::Hull(points))
            }
            _ => bail!("`{kind}` is no kind of brush (box, prism-xy, prism-xz, prism-yz, hull)"),
        }
    }

    /// Its least and greatest corner.
    pub fn bounds(&self) -> ([f64; 3], [f64; 3]) {
        match self {
            Shape::Box { mins, maxs } => (*mins, *maxs),
            Shape::Prism {
                plane,
                along,
                points,
                span,
            } => {
                let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
                for p in points {
                    for k in 0..2 {
                        lo[plane[k]] = lo[plane[k]].min(p[k]);
                        hi[plane[k]] = hi[plane[k]].max(p[k]);
                    }
                }
                (lo[*along], hi[*along]) = (span[0], span[1]);
                (lo, hi)
            }
            Shape::Hull(points) => {
                let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
                for p in points {
                    for k in 0..3 {
                        lo[k] = lo[k].min(p[k]);
                        hi[k] = hi[k].max(p[k]);
                    }
                }
                (lo, hi)
            }
        }
    }

    /// Its faces: three of its corners on each, and a point inside it.
    fn faces(&self) -> Result<Faces> {
        match self {
            Shape::Box { mins, maxs } => {
                let points: Vec<[f64; 3]> = (0..8)
                    .map(|i| [0, 1, 2].map(|k| if i >> k & 1 == 1 { maxs[k] } else { mins[k] }))
                    .collect();
                hull(&points)
            }
            Shape::Prism {
                plane,
                along,
                points,
                span,
            } => {
                let at = |p: [f64; 2], w: f64| {
                    let mut v = [0.0; 3];
                    (v[plane[0]], v[plane[1]], v[*along]) = (p[0], p[1], w);
                    v
                };
                let corners: Vec<[f64; 3]> = span
                    .iter()
                    .flat_map(|&w| points.iter().map(move |&p| at(p, w)))
                    .collect();
                let (faces, inside) = hull(&corners)?;
                if faces.len() != points.len() + 2 {
                    bail!(
                        "a prism of {} corners has {} faces: its polygon is not convex",
                        points.len(),
                        faces.len()
                    );
                }
                Ok((faces, inside))
            }
            Shape::Hull(points) => hull(points),
        }
    }
}

/// A face of a brush: three of its corners, seen from outside in the order they are given.
type Face = [[f64; 3]; 3];

/// A brush's faces and a point inside it.
type Faces = (Vec<Face>, [f64; 3]);

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The faces of the convex hull of `points`: every plane through three of them that has all
/// of them on one side, once (by the three that span the most of it), its normal outward;
/// and their middle, which is inside. A brush is a handful of corners, so every three are
/// tried.
fn hull(points: &[[f64; 3]]) -> Result<Faces> {
    let n = points.len();
    let mut planes: Vec<([f64; 3], f64, f64, [usize; 3])> = Vec::new();
    for i in 0..n {
        for j in i + 1..n {
            for k in j + 1..n {
                let (a, b, c) = (points[i], points[j], points[k]);
                let m = cross(sub(b, a), sub(c, a));
                let area = dot(m, m).sqrt();
                if area < 1e-6 {
                    continue;
                }
                let u = m.map(|v| v / area);
                let d = dot(u, a);
                let (mut over, mut under) = (false, false);
                for p in points {
                    let s = dot(u, *p) - d;
                    over |= s > 1e-6;
                    under |= s < -1e-6;
                }
                let (u, d, tri) = match (over, under) {
                    (false, _) => (u, d, [i, j, k]),
                    (true, false) => (u.map(|v| -v), -d, [i, k, j]),
                    (true, true) => continue,
                };
                match planes.iter_mut().find(|p| {
                    (0..3).all(|q| (p.0[q] - u[q]).abs() < 1e-9) && (p.1 - d).abs() < 1e-6
                }) {
                    Some(p) if p.2 < area => (p.2, p.3) = (area, tri),
                    Some(_) => {}
                    None => planes.push((u, d, area, tri)),
                }
            }
        }
    }
    if planes.len() < 4 {
        bail!("the brush's corners are flat: it has no inside");
    }
    let mut inside = [0.0; 3];
    for p in points {
        for k in 0..3 {
            inside[k] += p[k] / n as f64;
        }
    }
    Ok((
        planes.iter().map(|p| p.3.map(|i| points[i])).collect(),
        inside,
    ))
}

impl Tex {
    fn parse(s: &str) -> Result<Tex> {
        let (mut all, mut top, mut sides, mut bottom, mut course) = (None, None, None, None, None);
        for item in s.split(';').map(str::trim) {
            let Some((tile, rest)) = item.split_once('(') else {
                if all.replace(item.to_string()).is_some() {
                    bail!("`{s}` names two tiles for every face");
                }
                continue;
            };
            let tile = tile.trim().to_string();
            let what = rest
                .strip_suffix(')')
                .ok_or_else(|| anyhow!("`{item}`: a part is said in brackets"))?;
            if let Some(h) = what.strip_prefix("lowest ") {
                course = Some((tile, num(h)?));
                continue;
            }
            for part in what.split(',').map(str::trim) {
                let slot = match part {
                    "top" => &mut top,
                    "sides" => &mut sides,
                    "bottom" => &mut bottom,
                    _ => bail!("`{item}`: `{part}` is not top, sides, bottom or lowest N"),
                };
                if slot.replace(tile.clone()).is_some() {
                    bail!("`{s}` names two tiles for its {part}");
                }
            }
        }
        // A tile is one word, or one word and how many times as large it is drawn (`x2`).
        for tile in [&all, &top, &sides, &bottom]
            .into_iter()
            .flatten()
            .chain(course.as_ref().map(|c| &c.0))
        {
            if let Some((_, n)) = tile.split_once(' ')
                && !matches!(n, "x2" | "x3" | "x4")
            {
                bail!("`{tile}`: a tile is a name, or a name and x2, x3 or x4");
            }
        }
        let or = |slot: Option<String>, part: &str| {
            slot.or_else(|| all.clone())
                .ok_or_else(|| anyhow!("`{s}` names no tile for its {part}"))
        };
        Ok(Tex {
            top: or(top, "top")?,
            sides: or(sides, "sides")?,
            bottom: or(bottom, "bottom")?,
            course,
        })
    }

    /// The tile of a face whose outward normal is `n`.
    fn of(&self, n: [f64; 3]) -> &str {
        let len = dot(n, n).sqrt();
        if n[2] > 1e-3 * len {
            &self.top
        } else if n[2] < -1e-3 * len {
            &self.bottom
        } else {
            &self.sides
        }
    }

    fn all(tile: &str) -> Tex {
        Tex {
            top: tile.into(),
            sides: tile.into(),
            bottom: tile.into(),
            course: None,
        }
    }
}

impl Table {
    /// A table from its text.
    pub fn parse(text: &str) -> Result<Table> {
        let mut lines = text.lines();
        let head = lines.next().context("the table is empty")?;
        let head = head
            .strip_prefix("# ")
            .context("the first line says the piece: `# STUDY: NAME: ...`")?;
        let mut parts = head.splitn(3, ": ");
        let (study, name) = (
            parts.next().unwrap_or("").to_string(),
            parts.next().unwrap_or("").to_string(),
        );
        if !scenery::valid_key(&name) {
            bail!("`{name}` is no piece's name (small letters, digits and underscores)");
        }
        let origin: Vec<i32> = between(head, "Origin at land (", ")")?
            .split(',')
            .map(whole)
            .collect::<Result<_>>()?;
        let [ox, oy, oz] = origin[..] else {
            bail!("the origin is three numbers");
        };
        let bounds = between(head, "Bounds ", " (local u)")?;
        let (mut mins, mut maxs) = ([0; 3], [0; 3]);
        for (k, part) in bounds.split(", ").enumerate() {
            let (a, r) = part
                .split_once(' ')
                .ok_or_else(|| anyhow!("`{part}`: the bounds are `x A..B, y C..D, z E..F`"))?;
            if k > 2 || axis(a)? != k {
                bail!("the bounds are `x A..B, y C..D, z E..F`");
            }
            let (lo, hi) = r
                .split_once("..")
                .ok_or_else(|| anyhow!("`{r}` is not a range"))?;
            (mins[k], maxs[k]) = (whole(lo)?, whole(hi)?);
        }
        let sky = whole(between(head, "sealed with sky ", " u")?)?;
        let floor = num(between(head, "z 0 = the floor at ", " m")?)?;
        if f64::from(oz) != floor * 32.0 {
            bail!("the origin's z {oz} is not the floor's {floor} m");
        }
        if (0..3).any(|k| mins[k] >= maxs[k]) {
            bail!("the bounds are empty");
        }
        let mut table = Table {
            study,
            name,
            offset: [ox, oy, oz],
            mins,
            maxs,
            sky,
            brushes: Vec::new(),
            things: Vec::new(),
        };
        let mut things = false;
        for (i, line) in lines.enumerate() {
            let at = || format!("line {}", i + 2);
            if line.trim().is_empty() {
                continue;
            }
            let f = fields(line).with_context(at)?;
            match (f[0].as_str(), things) {
                ("name", false) if f == ["name", "kind", "geometry", "tex", "note"] => {}
                ("entity", _) if f[..4] == ["entity", "at", "angle", "note"] && f.len() <= 5 => {
                    things = true
                }
                (_, false) => {
                    let [name, kind, geometry, tex, _note] = &f[..] else {
                        bail!("{}: a brush's row is name,kind,geometry,tex,note", at());
                    };
                    let brush = Brush {
                        name: name.clone(),
                        shape: Shape::parse(kind, geometry)
                            .with_context(|| format!("{}: {name}", at()))?,
                        tex: Tex::parse(tex).with_context(|| format!("{}: {name}", at()))?,
                    };
                    table.brushes.push(brush);
                }
                (_, true) => {
                    let (what, place, angle, note, when) = match &f[..] {
                        [what, place, angle, note] => (what, place, angle, note, ""),
                        [what, place, angle, note, when] => {
                            (what, place, angle, note, when.as_str())
                        }
                        _ => bail!("{}: a thing's row is entity,at,angle,note[,when]", at()),
                    };
                    let when = (!when.is_empty()).then(|| when.to_string());
                    if let Some(w) = &when
                        && gm_bsp::When::parse(w).is_none()
                    {
                        bail!(
                            "{}: `{w}` is no condition (open:, locked:, passed:, unpassed:)",
                            at()
                        );
                    }
                    let p: Vec<f64> = place
                        .split_whitespace()
                        .map(num)
                        .collect::<Result<_>>()
                        .with_context(at)?;
                    let [x, y, z] = p[..] else {
                        bail!("{}: `{place}` is not a point x y z", at());
                    };
                    table.things.push(Thing {
                        what: what.clone(),
                        at: [x, y, z],
                        angle: num(angle).with_context(at)?,
                        note: note.clone(),
                        when,
                    });
                }
            }
        }
        if table.brushes.is_empty() {
            bail!("the table has no brushes");
        }
        Ok(table)
    }

    fn brush_mut(&mut self, name: &str) -> Result<&mut Brush> {
        self.brushes
            .iter_mut()
            .find(|b| b.name == name)
            .ok_or_else(|| anyhow!("the table has no row `{name}`"))
    }
}

/// What the generator reads into a table: the tile of its roofs' undersides and ends, and its
/// mends, each with the sentence the map's first lines say.
pub struct Reading {
    pub table: Table,
    pub said: Vec<String>,
}

/// A roof is drawn by its slopes: the table names one tile for it, and that is what its faces
/// that look up wear; its underside (the ceiling under it) and its ends (the gables' faces)
/// wear the tile of what it stands on, as `Map::gable_x` writes a house's. By the piece: the
/// tile, and what it is.
fn under_roof(name: &str) -> Option<(&'static str, &'static str)> {
    match name {
        "church" => Some(("stone_wall", "the walls' stone")),
        "cloister" => Some(("plaster_warm", "the ranges' plaster")),
        "smithy" => Some(("wood_dark", "the shed's timber")),
        "porter_lodge" => Some(("plaster_warm", "the lodge's plaster")),
        "masters_shelter" => Some(("wood_dark", "the shelter's boards")),
        "infirmary" => Some(("plaster_warm x2", "the ward's plaster")),
        "monastery_barn" => Some(("wood_dark", "the barn's boards")),
        _ => None,
    }
}

/// Set a prism's span from `was` to `now`.
fn set_span(t: &mut Table, row: &str, was: [f64; 2], now: [f64; 2]) -> Result<()> {
    let b = t.brush_mut(row)?;
    let Shape::Prism { span, .. } = &mut b.shape else {
        bail!("`{row}` is not a prism");
    };
    if *span != was {
        bail!("`{row}`: expected the span {was:?}, found {span:?}");
    }
    *span = now;
    Ok(())
}

/// Set a box's coordinate `k` of corner `end` (0 the least, 1 the greatest) from `was` to `now`.
fn set_box(t: &mut Table, row: &str, end: usize, k: usize, was: f64, now: f64) -> Result<()> {
    let b = t.brush_mut(row)?;
    let Shape::Box { mins, maxs } = &mut b.shape else {
        bail!("`{row}` is not a box");
    };
    let v = if end == 0 { &mut mins[k] } else { &mut maxs[k] };
    if *v != was {
        bail!("`{row}`: expected {was} there, found {v}");
    }
    *v = now;
    Ok(())
}

/// Set a prism's polygon from `was` to `now`.
fn set_polygon(t: &mut Table, row: &str, was: &[[f64; 2]], now: &[[f64; 2]]) -> Result<()> {
    let b = t.brush_mut(row)?;
    let Shape::Prism { points, .. } = &mut b.shape else {
        bail!("`{row}` is not a prism");
    };
    if points[..] != *was {
        bail!("`{row}`: expected the polygon {was:?}, found {points:?}");
    }
    *points = now.to_vec();
    Ok(())
}

/// Whether the prism `row` has every one of `corners` among its corners.
fn has_corners(t: &Table, row: &str, corners: &[[f64; 2]]) -> Result<()> {
    let b = t
        .brushes
        .iter()
        .find(|b| b.name == row)
        .ok_or_else(|| anyhow!("the table has no row `{row}`"))?;
    let Shape::Prism { points, .. } = &b.shape else {
        bail!("`{row}` is not a prism");
    };
    for c in corners {
        if !points.contains(c) {
            bail!("`{row}` has no corner {c:?}");
        }
    }
    Ok(())
}

fn thing_mut<'a>(t: &'a mut Table, what: &str, at: [f64; 3]) -> Result<&'a mut Thing> {
    t.things
        .iter_mut()
        .find(|e| e.what == what && e.at == at)
        .ok_or_else(|| anyhow!("the table has no `{what}` at {at:?}"))
}

/// The church's mends (W10 5.2's table, as the generator found it on 2026-12-25).
fn mend_church(t: &mut Table, said: &mut Vec<String>) -> Result<()> {
    // The nave's roof ended at the crossing's west piers (x 1,408), its end standing up to 177
    // units out of the transept roof's west slope (15 units over its eaves there); the
    // choir's ended at x 1,792, standing up to 145 units out of its east slope. Both run on
    // to the transept's ridge, where the three roofs meet as a crossing's do.
    set_span(t, "nave roof", [-16.0, 1408.0], [-16.0, 1600.0])?;
    set_span(t, "choir roof", [1792.0, 2432.0], [1600.0, 2432.0])?;
    said.push(
        "the nave's and the choir's roofs run on to the transept's ridge (x 1600): their ends \
         stood out of the transept roof's slopes"
            .into(),
    );
    // Over each aisle's mouth into its transept, from the aisle roof's underside to the
    // transept's eaves, the table has no wall: an opening 128 units wide and up to 220 high
    // from the transept to the sky over the aisle roof. The wall follows the aisle roof's
    // underside (the line through two of its corners) and runs into the crossing pier and
    // the transept's west wall.
    for (side, s) in [("north", 1.0), ("south", -1.0)] {
        has_corners(
            t,
            &format!("aisle roof {side}"),
            &[[360.0 * s, 192.0], [192.0 * s, 256.0]],
        )?;
        t.brushes.push(Brush {
            name: format!("{side} transept, west wall over the aisle"),
            shape: Shape::Prism {
                plane: [1, 2],
                along: 0,
                points: vec![
                    [192.0 * s, 256.0],
                    [360.0 * s, 192.0],
                    [360.0 * s, 416.0],
                    [192.0 * s, 416.0],
                ],
                span: [1408.0, 1440.0],
            },
            tex: Tex::all("stone_wall"),
        });
    }
    said.push(
        "a wall over each aisle's mouth into its transept, from the aisle roof's underside to \
         the eaves (x 1408..1440): the transepts were open to the sky there"
            .into(),
    );
    // The aisles' walls stopped at 192, under the lean-to roofs, whose undersides pass 3 to
    // 15 units over them: a slit of light along each aisle's 44 m. They go up into the roof
    // (its underside is at 195 to 207 over them, its top at 211 to 223). The aisles' gables
    // at the west front stood 0 to 3 units under the roofs alike: their tops go into them too.
    for (side, s) in [("north", 1.0), ("south", -1.0)] {
        set_box(
            t,
            &format!("aisle wall {side}, over the windows"),
            1,
            2,
            192.0,
            208.0,
        )?;
        set_polygon(
            t,
            &format!("aisle gable {side} (the west end under the lean-to)"),
            &[[192.0 * s, 192.0], [352.0 * s, 192.0], [192.0 * s, 256.0]],
            &[
                [192.0 * s, 192.0],
                [352.0 * s, 192.0],
                [352.0 * s, 208.0],
                [192.0 * s, 272.0],
            ],
        )?;
    }
    said.push(
        "the aisles' walls and west gables go up into their lean-to roofs (to 208 over the \
         walls): a slit of light ran under each roof"
            .into(),
    );
    // The dais "runs into the apse wall", but as a box its two east corners stood 61 units
    // outside the apse's outer face: its east end is the polygon of the apse walls' inner
    // corners.
    let apse = [
        [2517.721, -206.949],
        [2590.392, -158.392],
        [2638.949, -85.721],
        [2656.0, 0.0],
        [2638.949, 85.721],
        [2590.392, 158.392],
        [2517.721, 206.949],
    ];
    for (k, row) in ["apse wall 1", "apse wall 3", "apse wall 5", "apse wall 7"]
        .iter()
        .enumerate()
    {
        has_corners(t, row, &[apse[2 * k]])?;
    }
    let b = t.brush_mut("dais")?;
    let was = Shape::Box {
        mins: [2240.0, -224.0, 0.0],
        maxs: [2656.0, 224.0, 24.0],
    };
    if b.shape != was {
        bail!("`dais`: expected {was:?}, found {:?}", b.shape);
    }
    let mut points = vec![[2240.0, -224.0], [2432.0, -224.0]];
    points.extend(apse);
    points.extend([[2432.0, 224.0], [2240.0, 224.0]]);
    b.shape = Shape::Prism {
        plane: [0, 1],
        along: 2,
        points,
        span: [0.0, 24.0],
    };
    said.push(
        "the dais's east end follows the apse walls' inner corners: as a box its corners stood \
         61 units outside the apse"
            .into(),
    );
    // The cloth hangs down the model's +X face (the scenery table's row): turned 180 it hangs
    // to the nave, as the Dungeon's hangs to whoever comes in.
    let cloth = thing_mut(t, "altar_cloth", [2544.0, 0.0, 56.0])?;
    if cloth.angle != 0.0 {
        bail!(
            "the altar cloth: expected the angle 0, found {}",
            cloth.angle
        );
    }
    cloth.angle = 180.0;
    said.push("the altar cloth hangs to the nave (angle 180): at 0 it hung to the apse".into());
    Ok(())
}

/// The cloister's mends.
fn mend_cloister(t: &mut Table, said: &mut Vec<String>) -> Result<()> {
    // The east and west ranges' roofs ended 16 units into the north and south ranges, their
    // ends slate gables standing up to 105 units out of those roofs' slopes. They run on to
    // the north and south ranges' ridges (y 800 and -800), where two gable roofs meet at an
    // inside corner.
    set_span(
        t,
        "east range (chapter house, dormitory over), roof",
        [-656.0, 656.0],
        [-800.0, 800.0],
    )?;
    set_span(
        t,
        "west range, north part (stores), roof",
        [48.0, 656.0],
        [48.0, 800.0],
    )?;
    set_span(
        t,
        "west range, south part (stores), roof",
        [-656.0, -48.0],
        [-800.0, -48.0],
    )?;
    said.push(
        "the east and west ranges' roofs run on to the north and south ranges' ridges (y 800, \
         -800): their ends stood out of those roofs' slopes"
            .into(),
    );
    // The garth stands 2 units proud of the walks "so it shows", and its sides were `skip`:
    // along its edge the walks looked through a strip 2 units high into nothing.
    let garth = t.brush_mut("the garth")?;
    if garth.tex.sides != "skip" {
        bail!(
            "the garth: expected `skip` sides, found `{}`",
            garth.tex.sides
        );
    }
    garth.tex.sides = "meadow".into();
    said.push(
        "the garth's sides wear meadow: they stand 2 units over the walks, where `skip` showed \
         nothing"
            .into(),
    );
    Ok(())
}

/// The smithy's mends.
fn mend_smithy(t: &mut Table, said: &mut Vec<String>) -> Result<()> {
    // A wall model's origin is on the wall's face (the scenery table's `mount`); the back
    // wall's face is at x 40, and at 44 the rack hung 4 units off it.
    let rack = thing_mut(t, "tool_rack", [44.0, 300.0, 40.0])?;
    rack.at[0] = 40.0;
    said.push("the tool rack hangs on the back wall's face (x 40): at 44 it hung off it".into());
    Ok(())
}

/// The table as the generator builds it (`Reading`).
pub fn read(mut table: Table) -> Result<Reading> {
    let mut said = Vec::new();
    if let Some((tile, what)) = under_roof(&table.name) {
        for b in &mut table.brushes {
            // A clip over a roof is no roof (2026-12-31, TB-242): it stays clip on every face.
            let clip = b.tex.sides == "clip";
            if b.name.contains("roof") && !matches!(b.shape, Shape::Box { .. }) && !clip {
                b.tex = Tex {
                    sides: tile.into(),
                    bottom: tile.into(),
                    ..b.tex.clone()
                };
            }
        }
        said.push(format!(
            "a roof's slopes wear its tile, its underside and its ends `{tile}`, {what}"
        ));
    }
    match (table.study.as_str(), table.name.as_str()) {
        ("W10", "church") => mend_church(&mut table, &mut said),
        ("W10", "cloister") => mend_cloister(&mut table, &mut said),
        ("W10", "smithy") => mend_smithy(&mut table, &mut said),
        _ => Ok(()),
    }
    .with_context(|| format!("the {}'s mends", table.name))?;
    Ok(Reading { table, said })
}

/// A number as the map's text says it: as an f32 prints it, as every generator writes one.
fn f(v: f64) -> f32 {
    v as f32
}

fn colliders(row: &scenery::Row) -> Vec<Collider> {
    row.boxes
        .iter()
        .map(|b| Collider {
            solid: match b.solid {
                scenery::Solid::Shadowed => Solid::Shadowed,
                scenery::Solid::Plain => Solid::Plain,
                scenery::Solid::Clip => Solid::Clip,
                scenery::Solid::ShadowOnly => Solid::ShadowOnly,
            },
            mins: b.mins.map(|v| v as f32),
            maxs: b.maxs.map(|v| v as f32),
        })
        .collect()
}

/// The number after `key ` in a note: `size 1.4: the forge fire`.
fn said_in(note: &str, key: &str) -> Result<String> {
    let at = note
        .split([',', ';', ':'])
        .map(str::trim)
        .find_map(|part| part.strip_prefix(&format!("{key} ")))
        .ok_or_else(|| anyhow!("the note `{note}` says no `{key}`"))?;
    Ok(at.trim().to_string())
}

/// Write one brush of a shape: its faces' tiles by where they look.
fn write_brush(m: &mut Map, shape: &Shape, tex: &Tex) -> Result<()> {
    if let Shape::Box { mins, maxs } = shape {
        m.boxb(mins.map(f), maxs.map(f), &tex.sides, &tex.top, &tex.bottom);
        return Ok(());
    }
    let (faces, inside) = shape.faces()?;
    let tiles: Vec<String> = faces
        .iter()
        .map(|[a, b, c]| tex.of(cross(sub(*b, *a), sub(*c, *a))).to_string())
        .collect();
    // `convex` turns each face to look away from the inside; the tile was chosen by the
    // normal of the hull's own winding, which already looks out.
    type Plane<'a> = ([f32; 3], [f32; 3], [f32; 3], &'a str);
    let planes: Vec<Plane<'_>> = faces
        .iter()
        .zip(&tiles)
        .map(|([a, b, c], t)| (a.map(f), b.map(f), c.map(f), t.as_str()))
        .collect();
    m.convex(&planes, inside.map(f));
    Ok(())
}

fn brush(m: &mut Map, b: &Brush) -> Result<()> {
    match (&b.shape, &b.tex.course) {
        (Shape::Box { mins, maxs }, Some((tile, h))) if mins[2] < *h && *h < maxs[2] => {
            // The course from the foot, and the rest over it.
            let low = Shape::Box {
                mins: *mins,
                maxs: [maxs[0], maxs[1], *h],
            };
            write_brush(m, &low, &Tex::all(tile))?;
            let high = Shape::Box {
                mins: [mins[0], mins[1], *h],
                maxs: *maxs,
            };
            write_brush(m, &high, &b.tex)
        }
        (_, Some(_)) => bail!("`{}`: a course is a box's, inside its height", b.name),
        _ => write_brush(m, &b.shape, &b.tex),
    }
}

fn title(name: &str) -> String {
    let mut c = name.chars();
    c.next()
        .map(|first| first.to_uppercase().chain(c).collect::<String>())
        .unwrap_or_default()
        .replace('_', " ")
}

/// The map of a piece from its table.
pub fn generate(table: &Table) -> Result<String> {
    let rows = scenery::parse(SCENERY).context("the scenery table")?.model;
    let Reading { table: t, said } = read(table.clone())?;
    let (lo, hi) = (t.mins, t.maxs);
    for b in &t.brushes {
        let (a, c) = b.shape.bounds();
        if (0..3).any(|k| a[k] < f64::from(lo[k]) || c[k] > f64::from(hi[k])) {
            bail!("`{}` reaches outside the piece's bounds", b.name);
        }
    }
    let mut m = Map::new();
    let mut head = vec![
        format!(
            "The {}, a piece of the land (study {} 5.2): written by `gm-tools map gen-piece` from its table, {}.csv.",
            t.name.replace('_', " "),
            t.study,
            t.name
        ),
        format!(
            "Origin at land ({}, {}, {}); inner bounds x {}..{}, y {}..{}, z {}..{}; sealed with sky {} units outside them.",
            t.offset[0], t.offset[1], t.offset[2], lo[0], hi[0], lo[1], hi[1], lo[2], hi[2], t.sky
        ),
    ];
    head.extend(said.iter().map(|s| format!("Read into the table: {s}.")));
    let head: Vec<&str> = head.iter().map(String::as_str).collect();
    m.comment(&head);
    m.worldspawn(&format!("The {}", title(&t.name)), &BAKE, &VALLEY);
    for b in &t.brushes {
        brush(&mut m, b).with_context(|| format!("`{}`", b.name))?;
    }
    // The sky round it: a compiled map's outside is solid (WORLD.md 2.2).
    let s = t.sky as f32;
    let (x0, x1) = (lo[0] as f32 - s, hi[0] as f32 + s);
    let (y0, y1) = (lo[1] as f32 - s, hi[1] as f32 + s);
    let (z0, z1) = (lo[2] as f32 - s, hi[2] as f32 + s);
    let w = 16.0;
    for (mins, maxs) in [
        ([x0 - w, y0 - w, z0 - w], [x1 + w, y1 + w, z0]),
        ([x0 - w, y0 - w, z1], [x1 + w, y1 + w, z1 + w]),
        ([x0 - w, y0 - w, z0], [x0, y1 + w, z1]),
        ([x1, y0 - w, z0], [x1 + w, y1 + w, z1]),
        ([x0, y0 - w, z0], [x1, y0, z1]),
        ([x0, y1, z0], [x1, y1 + w, z1]),
    ] {
        m.boxb(mins, maxs, "sky_day", "sky_day", "sky_day");
    }
    for e in &t.things {
        let at = e.at.map(f);
        match e.what.as_str() {
            "gm_flame" => {
                let size: f32 = said_in(&e.note, "size")?
                    .parse()
                    .map_err(|_| anyhow!("a flame's size in `{}`", e.note))?;
                m.entity(&[
                    ("classname", "gm_flame".into()),
                    ("origin", format!("{} {} {}", at[0], at[1], at[2])),
                    ("size", size.to_string()),
                ]);
            }
            "light" => {
                let light: u32 = said_in(&e.note, "light")?
                    .parse()
                    .map_err(|_| anyhow!("a light's brightness in `{}`", e.note))?;
                let c: Vec<u8> = said_in(&e.note, "_color")?
                    .split_whitespace()
                    .map(|v| v.parse::<u8>())
                    .collect::<Result<_, _>>()
                    .map_err(|_| anyhow!("a light's colour in `{}`", e.note))?;
                let [r, g, b] = c[..] else {
                    bail!("a light's colour is three bytes: `{}`", e.note);
                };
                m.light(at[0], at[1], at[2], light, [r, g, b]);
            }
            "gm_spawn" => m.spawn(at[0], at[1], at[2], e.angle.round() as i32, 0),
            model => {
                let row = rows
                    .iter()
                    .find(|r| r.key == model)
                    .ok_or_else(|| anyhow!("no model `{model}` in scenery.toml"))?;
                // A model the table marks `detail` is one a phone leaves out: so is its prop.
                let prop = Prop {
                    detail: row.tier == scenery::Tier::Detail,
                    when: e.when.as_deref(),
                    ..Prop::new(&row.key, at, f(e.angle))
                };
                // (Drawn for some and not for others: nothing of it in the world or the bake.)
                let solid = if e.when.is_some() {
                    Vec::new()
                } else {
                    colliders(row)
                };
                m.prop(&prop, &solid);
            }
        }
    }
    if !t.things.iter().any(|e| e.what == "gm_spawn") {
        bail!("the piece has no gm_spawn, which `map check` asks of every map");
    }
    Ok(drawn_larger(&m.finish()))
}

/// The faces of a tile written `NAME xN` (`Tex::parse`) with the texture scale N: every
/// brush writer sets a face's tile as `NAME 0 0 0 1 1`.
fn drawn_larger(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        let (body, end) = match line.strip_suffix('\n') {
            Some(body) => (body, "\n"),
            None => (line, ""),
        };
        if let Some(head) = body.strip_suffix(" 0 0 0 1 1")
            && let Some((tile, n)) = head.rsplit_once(' ')
            && let Some(n) = n
                .strip_prefix('x')
                .filter(|n| matches!(*n, "2" | "3" | "4"))
        {
            out.push_str(&format!("{tile} 0 0 0 {n} {n}{end}"));
        } else {
            out.push_str(line);
        }
    }
    out
}

/// The piece's name and its map's text, from the table at `path` (`gm-tools map gen-piece`).
pub fn generate_from(path: &std::path::Path) -> Result<(String, String)> {
    let text =
        std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    let table = Table::parse(&text).with_context(|| format!("reading {}", path.display()))?;
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    if stem != table.name {
        bail!(
            "{} says it is the piece `{}`: a table is named by its piece",
            path.display(),
            table.name
        );
    }
    Ok((table.name.clone(), generate(&table)?))
}

#[cfg(test)]
mod tests {
    use std::fmt::Write as _;

    use super::*;

    const LAND: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/land/valley");
    const SRC: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/maps/src");

    /// The pieces committed so far, by name.
    const PIECES: [&str; 7] = [
        "smithy",
        "cloister",
        "church",
        "porter_lodge",
        "masters_shelter",
        "infirmary",
        "monastery_barn",
    ];

    fn table(name: &str) -> Table {
        let path = std::path::Path::new(LAND).join(format!("{name}.csv"));
        Table::parse(&std::fs::read_to_string(path).unwrap()).unwrap()
    }

    #[test]
    fn a_row_s_fields_tiles_and_shapes_read_as_the_tables_write_them() {
        assert_eq!(
            fields(r#""the garth's well, kerb","prism-xy","x,y 1,2 3,4","a "" b","#).unwrap(),
            [
                "the garth's well, kerb",
                "prism-xy",
                "x,y 1,2 3,4",
                "a \" b",
                ""
            ]
        );
        assert!(fields(r#""open,"#).is_err());
        let t = Tex::parse("paving (top); skip (sides, bottom)").unwrap();
        assert_eq!(
            (t.top.as_str(), t.sides.as_str(), t.bottom.as_str()),
            ("paving", "skip", "skip")
        );
        let t = Tex::parse("plaster_warm; stone_wall (lowest 32)").unwrap();
        assert_eq!(
            (t.sides.as_str(), t.course),
            ("plaster_warm", Some(("stone_wall".into(), 32.0)))
        );
        let t = Tex::parse("soot_stone; coals (top)").unwrap();
        assert_eq!((t.top.as_str(), t.bottom.as_str()), ("coals", "soot_stone"));
        assert!(Tex::parse("paving (top)").is_err(), "no tile for the sides");
        assert!(Tex::parse("a; b").is_err(), "two tiles for every face");
        assert!(Tex::parse("a (front)").is_err());
        // A tile drawn twice as large (2027-01-02): its faces' texture scale 2.
        let t = Tex::parse("plaster_warm x2; stone_wall (lowest 24)").unwrap();
        assert_eq!(t.sides.as_str(), "plaster_warm x2");
        assert!(Tex::parse("plaster_warm x5").is_err(), "2 to 4 times");
        assert!(Tex::parse("plaster warm").is_err(), "a tile is one word");
        assert_eq!(
            drawn_larger(
                "( 0 0 0 ) ( 1 0 0 ) ( 0 1 0 ) plaster_warm x2 0 0 0 1 1\n( 0 0 0 ) ( 1 0 0 ) ( 0 1 0 ) paving 0 0 0 1 1\n"
            ),
            "( 0 0 0 ) ( 1 0 0 ) ( 0 1 0 ) plaster_warm 0 0 0 2 2\n( 0 0 0 ) ( 1 0 0 ) ( 0 1 0 ) paving 0 0 0 1 1\n"
        );
        assert_eq!(
            Shape::parse("prism-xz", "x,z 8,144 8,160 248,112 248,96 y 24..360").unwrap(),
            Shape::Prism {
                plane: [0, 2],
                along: 1,
                points: vec![[8.0, 144.0], [8.0, 160.0], [248.0, 112.0], [248.0, 96.0]],
                span: [24.0, 360.0],
            }
        );
        assert!(Shape::parse("prism-xz", "x,z 8,144 8,160 248,112 z 24..360").is_err());
        assert!(
            Shape::parse("box", "x 0..1 y 1..0 z 0..1").is_err(),
            "an empty range"
        );
        assert!(Shape::parse("cone", "x 0..1").is_err());
    }

    #[test]
    fn a_hull_has_a_face_for_each_plane_of_its_points() {
        // A cube's eight corners and its middle: six faces, each looking out.
        let mut cube: Vec<[f64; 3]> = (0..8)
            .map(|i| [0, 1, 2].map(|k| f64::from((i >> k) & 1) * 64.0))
            .collect();
        cube.push([32.0; 3]);
        let (faces, inside) = hull(&cube).unwrap();
        assert_eq!(faces.len(), 6);
        for [a, b, c] in &faces {
            assert!(dot(cross(sub(*b, *a), sub(*c, *a)), sub(*a, inside)) > 0.0);
        }
        // A half cone of eight sides under its point: the base, the back and eight slopes.
        let mut cone: Vec<[f64; 3]> = (0..=8)
            .map(|k| {
                let a = (f64::from(k) / 8.0 - 0.5) * std::f64::consts::PI;
                [272.0 * a.cos(), 272.0 * a.sin(), 0.0]
            })
            .collect();
        cone.push([0.0, 0.0, 160.0]);
        assert_eq!(hull(&cone).unwrap().0.len(), 10);
        // A polygon that is not convex is refused as a prism.
        let bent = Shape::Prism {
            plane: [0, 1],
            along: 2,
            points: vec![
                [0.0, 0.0],
                [64.0, 0.0],
                [32.0, 16.0],
                [64.0, 64.0],
                [0.0, 64.0],
            ],
            span: [0.0, 8.0],
        };
        assert!(bent.faces().is_err());
    }

    #[test]
    fn each_table_s_first_line_is_the_piece_s_place_and_bounds() {
        // W10 5.2's table, to the unit: the land's coder cuts the hole by the same line.
        let t = table("cloister");
        assert_eq!(
            (t.offset, t.mins, t.maxs, t.sky),
            (
                [96000, 115712, 9440],
                [-1024, -1024, -128],
                [1024, 1024, 448],
                64
            )
        );
        // The well's roof, its bucket, the spawn and the ten Glagolitic stones (2026-12-30), and
        // the six letters' gilded twins (2026-12-31, TB-222); a clip over the well's roof and
        // eight over the walks' and the ranges' roofs (2026-12-31, TB-242). The south range
        // opened (2027-01-02, TB-297): its walls with five windows and a door each way, the
        // kitchen's and the refectory's inner walls, the doors' frames, the hearth and its
        // chimney, the dais, six beams and four clips (the windows, the hood); the kitchen's
        // and the refectory's things, their lamps and the two at the south door. The west
        // range opened (the same day): the cellar's and the storeroom's walls with two windows
        // each and a door from the slype, the kitchen's back door, two clips; their things.
        // The chapter house (the same day): its walls with a door and two openings on the walk
        // and two windows east, the door's frame, the prior's seat and cloth, a clip; its
        // benches and lamps.
        // The writing room and the library (the same day): the north range's walls with a door
        // from the walk and seven windows, the library's wall and door, the door's frame, two
        // clips; their desks, lecterns, presses, books and lamps.
        assert_eq!((t.brushes.len(), t.things.len()), (189, 315));
        let lit = t.things.iter().filter(|e| e.when.is_some()).count();
        assert_eq!(lit, 12, "six letters, plain and lit, each by its question");
        let t = table("church");
        assert_eq!(
            (t.offset, t.mins, t.maxs, t.sky),
            (
                [102912, 115008, 9408],
                [-128, -704, -128],
                [2816, 704, 704],
                64
            )
        );
        // With the lintel and the slab and the altar's front (2026-12-30), and the clip over the
        // slab's top (2026-12-30, TB-238); and sixteen clips where a Leap stood a body or let it
        // out: the altar, the four open door leaves, the windows (2026-12-31, TB-239); and eight
        // more from outside: over the six roofs and in the clerestory (2026-12-31, TB-242).
        assert_eq!((t.brushes.len(), t.things.len()), (183, 60));
        let t = table("smithy");
        assert_eq!((t.study.as_str(), t.name.as_str()), ("W10", "smithy"));
        assert_eq!(
            (t.offset, t.mins, t.maxs, t.sky),
            ([75904, 74752, 6480], [0, 0, -128], [256, 384, 256], 64)
        );
        // And a clip over its roof and chimney (2026-12-31, TB-242).
        assert_eq!((t.brushes.len(), t.things.len()), (12, 6));
        // The porter's lodge (2027-01-02, TB-298): the model's footprint on the 4 m grid round
        // it, the precinct wall's foot and the gate's forecourt inside its bounds.
        let t = table("porter_lodge");
        assert_eq!((t.study.as_str(), t.name.as_str()), ("W10", "porter_lodge"));
        assert_eq!(
            (t.offset, t.mins, t.maxs, t.sky),
            ([92544, 106496, 8960], [0, 0, -128], [384, 384, 256], 64)
        );
        // Its floors and sill, four walls in twelve rows round a door and two windows, the
        // door's frame, four shutters, the roof and its eaves and barge boards, the hearth with
        // its cheeks, hood and chimney, the bed and its mattress, the door's leaf, the chest and
        // its band, three clips; its things, two fires' flames and lights, and the spawn.
        assert_eq!((t.brushes.len(), t.things.len()), (42, 15));
        // The masters' shelter (2027-01-02, TB-299): the model's footprint on the 4 m grid
        // round it, on the bank between the Yard's terrace and the rings'; its clip to the
        // monastery's 9900 u, so its bounds reach 768 u up.
        let t = table("masters_shelter");
        assert_eq!(
            (t.study.as_str(), t.name.as_str()),
            ("W10", "masters_shelter")
        );
        assert_eq!(
            (t.offset, t.mins, t.maxs, t.sky),
            ([93184, 112640, 9162], [0, 0, -128], [384, 256, 768], 64)
        );
        // Its floors and sill, four walls in eleven rows round a door and two windows, the
        // door's frame, four window bars, the roof, four clips (one over the brazier and the
        // weapons since its second tester: a jump landed on them); its things, two fires'
        // flames and lights, and the spawn.
        assert_eq!((t.brushes.len(), t.things.len()), (27, 13));
        // The infirmary (2027-01-02, TB-301): the model's footprint on the 4 m grid round it, on
        // the court's west grass; its clip to the model's 9550 u.
        let t = table("infirmary");
        assert_eq!((t.study.as_str(), t.name.as_str()), ("W10", "infirmary"));
        assert_eq!(
            (t.offset, t.mins, t.maxs, t.sky),
            ([91648, 107776, 8960], [0, 0, -128], [512, 1408, 640], 64)
        );
        // Its floors and sill, the long walls in bands round two rows of windows and the door,
        // the gables, the door's frame and hood, six buttresses, the roof and its eaves boards,
        // two hearths with their cheeks, hoods and chimneys, sixteen beds and their mattresses,
        // six clips, and the cross on the north apex (its shaft and arms); its things, the
        // bedrolls, six fires' flames and lights, and the spawn.
        assert_eq!((t.brushes.len(), t.things.len()), (111, 41));
        // The monastery's barn (2027-01-02, TB-300): the model's footprint on the 4 m grid round
        // it, 3 m of the ground west of it, 4 m at its gables and 1 m before its great doors.
        let t = table("monastery_barn");
        assert_eq!(
            (t.study.as_str(), t.name.as_str()),
            ("W10", "monastery_barn")
        );
        assert_eq!(
            (t.offset, t.mins, t.maxs, t.sky),
            ([92032, 110336, 9112], [0, 0, -128], [512, 1408, 512], 64)
        );
        // Its ground, its floor in four rows round the threshing floor level with it, two sills,
        // four walls in eight rows round two great doors, their frames, leaves and braces, nine
        // battens on the court's side, two shut doors with their lintels, ten posts and five tie
        // beams, the haymow in two rows and fallen hay, the roof and its clip; its things, the
        // cart, stooks, sacks, barrels, crates, tools, four lamps with their flames and lights,
        // the spawn.
        assert_eq!((t.brushes.len(), t.things.len()), (63, 37));
    }

    #[test]
    fn every_brush_stands_inside_its_piece_s_bounds_and_the_floor_is_the_bounds() {
        for name in PIECES {
            let t = read(table(name)).unwrap().table;
            let floor = &t.brushes[0];
            assert!(floor.name.starts_with("floor"), "{name}: {}", floor.name);
            let (lo, hi) = floor.shape.bounds();
            for k in 0..2 {
                assert_eq!(
                    (lo[k], hi[k]),
                    (f64::from(t.mins[k]), f64::from(t.maxs[k])),
                    "{name}"
                );
            }
            assert_eq!(hi[2], 0.0, "{name}: the floor's top is z 0");
        }
        // A row that reaches out of the bounds is refused.
        let mut t = table("smithy");
        t.brushes.push(Brush {
            name: "a post outside".into(),
            shape: Shape::Box {
                mins: [250.0, 0.0, 0.0],
                maxs: [270.0, 16.0, 64.0],
            },
            tex: Tex::all("wood_dark"),
        });
        assert!(
            generate(&t)
                .unwrap_err()
                .to_string()
                .contains("outside the piece's bounds")
        );
    }

    #[test]
    fn a_mend_finds_what_it_expects_or_refuses_the_table() {
        let mut t = table("smithy");
        thing_mut(&mut t, "tool_rack", [44.0, 300.0, 40.0])
            .unwrap()
            .at[0] = 42.0;
        assert!(read(t).is_err());
    }

    /// A model's row may carry a condition (TB-222): the prop has it, and one drawn for some and
    /// not for others writes no collider or shadow; a word that is no condition is refused.
    #[test]
    fn a_thing_s_condition_reaches_its_prop_and_keeps_it_out_of_the_world() {
        let text = std::fs::read_to_string(std::path::Path::new(LAND).join("smithy.csv")).unwrap();
        let plain = generate(&Table::parse(&text).unwrap()).unwrap();
        let five = text
            .replace("entity,at,angle,note", "entity,at,angle,note,when")
            .replace(
                "\"anvil_log\",\"136 192 0\",\"0\",\"\"",
                "\"anvil_log\",\"136 192 0\",\"0\",\"\",\"passed:toma_attack\"",
            );
        assert_ne!(five, text, "the anvil's row");
        let lit = generate(&Table::parse(&five).unwrap()).unwrap();
        assert!(
            lit.contains(
                "\"model\" \"anvil_log\"\n\"angle\" \"0\"\n\"when\" \"passed:toma_attack\""
            )
        );
        let brushes = |t: &str| t.matches("\n( ").count();
        assert!(
            brushes(&lit) < brushes(&plain),
            "the anvil's colliders are gone"
        );
        let bad = five.replace("passed:toma_attack", "passing:toma_attack");
        assert!(Table::parse(&bad).is_err());
    }

    #[test]
    fn each_piece_is_its_generator_s_output() {
        for name in PIECES {
            let text = generate(&table(name)).unwrap();
            assert_eq!(
                text,
                generate(&table(name)).unwrap(),
                "{name}: the same text twice"
            );
            let path = std::path::Path::new(SRC).join(format!("{name}.map"));
            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                text,
                "assets/maps/src/{name}.map is the generator's output"
            );
            assert!(text.contains("\"classname\" \"gm_spawn\""), "{name}");
        }
    }

    #[test]
    fn the_church_holds_its_altar_its_candles_and_its_benches() {
        let text = generate(&table("church")).unwrap();
        // Four candles and twelve wall lanterns (2026-12-26), each a flame and its light.
        assert_eq!(text.matches("\"classname\" \"gm_flame\"").count(), 16);
        assert_eq!(text.matches("\"size\" \"0.5\"").count(), 16);
        assert_eq!(
            text.matches("\"light\" \"80\"\n\"_color\" \"255 200 140\"")
                .count(),
            4
        );
        assert_eq!(text.matches("\"model\" \"lantern\"").count(), 12);
        assert_eq!(text.matches("\"model\" \"bench\"").count(), 12);
        for want in [
            "\"origin\" \"2544 0 56\"\n\"model\" \"altar_cloth\"\n\"angle\" \"180\"",
            // A candle's flame at its wick on the cloth (the cloth's recipe, turned 180).
            "\"classname\" \"gm_flame\"\n\"origin\" \"2553.6 -10.6 67.4\"",
            " altar_stone 0 0 0 1 1",
            "\"classname\" \"gm_spawn\"\n\"origin\" \"256 0 24\"",
        ] {
            assert!(text.contains(want), "{want}");
        }
        // Nothing of the journey moves with the pieces: the places are the land's.
        for class in ["gm_altar", "gm_goal", "gm_area", "gm_forge"] {
            assert!(!text.contains(&format!("\"{class}\"")), "{class}");
        }
    }

    #[test]
    fn the_cloister_s_rooms_hold_their_tables_fire_stores_and_lamps() {
        // 2027-01-02, TB-297: the south range's kitchen, screens passage and refectory; the
        // west range's cellar and storeroom.
        let text = generate(&table("cloister")).unwrap();
        // The kitchen's fire and 23 wall lamps (the kitchen's, the passage's, two at the
        // south door, ten in the refectory, three in the cellar, two in the storeroom, four in
        // the chapter house), each a flame and its light.
        // With the writing room's six and the library's three (the same day), 32.
        assert_eq!(text.matches("\"classname\" \"gm_flame\"").count(), 33);
        assert_eq!(text.matches("\"classname\" \"light\"").count(), 33);
        assert_eq!(text.matches("\"model\" \"lantern\"").count(), 32);
        // The refectory's two rows along the walls and its high table, the kitchen's, the
        // cellar's two and the storeroom's one, the writing room's and the library's: 29
        // tables; the refectory's 23 benches and the chapter house's ten round its walls.
        assert_eq!(text.matches("\"model\" \"table\"").count(), 29);
        assert_eq!(text.matches("\"model\" \"bench\"").count(), 33);
        // The cellar's casks in three stacks of nine, the storeroom's six, the kitchen's two.
        assert_eq!(text.matches("\"model\" \"barrel\"").count(), 35);
        // The writing room's four desks under its windows, a lectern in it and one in the
        // library, seven presses in the writing room and twenty in the library.
        assert_eq!(text.matches("\"model\" \"writing_desk\"").count(), 4);
        assert_eq!(text.matches("\"model\" \"lectern\"").count(), 2);
        assert_eq!(text.matches("\"model\" \"bookcase\"").count(), 27);
        for want in [
            "\"classname\" \"gm_flame\"\n\"origin\" \"-904 -800 40\"\n\"size\" \"1.4\"",
            "\"model\" \"campfire_logs\"",
            " coals 0 0 0 1 1",
            " wood_plank 0 0 0 1 1",
        ] {
            assert!(text.contains(want), "{want}");
        }
        // Nothing of the journey moves with the rooms: the places are the land's.
        for class in ["gm_altar", "gm_goal", "gm_area", "gm_forge"] {
            assert!(!text.contains(&format!("\"{class}\"")), "{class}");
        }
    }

    #[test]
    fn the_smithy_holds_its_hearth_its_forge_fire_and_its_tools() {
        let text = generate(&table("smithy")).unwrap();
        for want in [
            "\"model\" \"anvil_log\"",
            "\"model\" \"workbench\"",
            "\"model\" \"tool_rack\"\n\"angle\" \"0\"\n\"tier\" \"detail\"",
            "\"origin\" \"40 300 40\"",
            "\"classname\" \"gm_flame\"\n\"origin\" \"64 192 40\"\n\"size\" \"1.4\"",
            "\"classname\" \"light\"\n\"origin\" \"64 192 56\"\n\"light\" \"240\"\n\"_color\" \"255 150 70\"",
            " coals 0 0 0 1 1",
            " roof_tile 0 0 0 1 1",
        ] {
            assert!(text.contains(want), "{want}");
        }
        assert_eq!(text.matches("\"classname\" \"light\"").count(), 1);
    }

    #[test]
    fn the_porter_s_lodge_holds_his_fire_his_bed_his_table_and_a_lamp() {
        // 2027-01-02, TB-298: the lodge by the gate a room, the first piece the valley took after
        // its three.
        let text = generate(&table("porter_lodge")).unwrap();
        // The hearth's fire and the wall lamp, each a flame and its light.
        assert_eq!(text.matches("\"classname\" \"gm_flame\"").count(), 2);
        assert_eq!(text.matches("\"classname\" \"light\"").count(), 2);
        for (model, n) in [
            ("lantern", 1),
            ("table", 1),
            ("bench", 1),
            ("bedroll", 1),
            ("campfire_logs", 1),
            ("barrel", 1),
            ("books", 1),
            // The leaf is boards of the table, not the pair's `door` model.
            ("door", 0),
        ] {
            assert_eq!(
                text.matches(&format!("\"model\" \"{model}\"")).count(),
                n,
                "{model}"
            );
        }
        for want in [
            "\"classname\" \"gm_flame\"\n\"origin\" \"104 166 40\"\n\"size\" \"1\"",
            "\"classname\" \"light\"\n\"origin\" \"104 166 54\"\n\"light\" \"200\"\n\"_color\" \"255 150 70\"",
            " stone_wall 0 0 0 1 1",
            " paving 0 0 0 1 1",
            " roof_slate 0 0 0 1 1",
        ] {
            assert!(text.contains(want), "{want}");
        }
        // Eleven tiles and no more (2027-01-02): each is a layer of the piece's texture array,
        // whose upload the WebGL2 build passes through the page's memory; the lodge's seventeen
        // took the Gateway's page over its line. The six it gave up wear the tiles it has.
        for gone in [
            "coals",
            "soot_stone",
            "stone_trim",
            "cloth_cream",
            "wood_plank",
            "metal_iron",
        ] {
            assert!(!text.contains(&format!(" {gone} ")), "{gone}");
        }
        // The roof's underside and its gables' faces wear the walls' plaster (`under_roof`).
        assert!(text.contains("underside and its ends `plaster_warm`, the lodge's plaster"));
        // Nothing of the journey moves with it: the places are the land's.
        for class in ["gm_altar", "gm_goal", "gm_area", "gm_forge"] {
            assert!(!text.contains(&format!("\"{class}\"")), "{class}");
        }
    }

    #[test]
    fn the_masters_shelter_holds_their_benches_a_table_a_brazier_and_weapons() {
        // 2027-01-02, TB-299: the shelter by the rings a room the masters rest in; every model
        // of it is one the valley places already.
        let text = generate(&table("masters_shelter")).unwrap();
        // The brazier's fire and the wall lamp, each a flame and its light.
        assert_eq!(text.matches("\"classname\" \"gm_flame\"").count(), 2);
        assert_eq!(text.matches("\"classname\" \"light\"").count(), 2);
        for (model, n) in [
            ("bench", 2),
            ("table", 1),
            ("brazier", 1),
            ("weapon_stand", 1),
            ("lantern", 1),
            ("bread_basket", 1),
            ("cheese", 1),
        ] {
            assert_eq!(
                text.matches(&format!("\"model\" \"{model}\"")).count(),
                n,
                "{model}"
            );
        }
        for want in [
            "\"classname\" \"gm_flame\"\n\"origin\" \"296 52 30\"\n\"size\" \"0.8\"",
            "\"classname\" \"light\"\n\"origin\" \"296 52 48\"\n\"light\" \"200\"\n\"_color\" \"255 150 70\"",
            " thatch 0 0 0 1 1",
            " stone_rough 0 0 0 1 1",
            " wood_dark 0 0 0 1 1",
        ] {
            assert!(text.contains(want), "{want}");
        }
        // The roof's underside and its gables' faces wear the walls' boards (`under_roof`).
        assert!(text.contains("underside and its ends `wood_dark`, the shelter's boards"));
        // Its tiles kept few (the WebGL build holds a layer of the piece's own array for each):
        // no `wood_plank`, no `metal_iron`.
        for gone in [" wood_plank 0 0 0 1 1", " metal_iron 0 0 0 1 1"] {
            assert!(!text.contains(gone), "{gone}");
        }
        // Nothing of the trial moves with it: the rings' places are the land's.
        for class in ["gm_altar", "gm_goal", "gm_area", "gm_forge", "gm_creature"] {
            assert!(!text.contains(&format!("\"{class}\"")), "{class}");
        }
    }

    #[test]
    fn the_infirmary_holds_its_beds_its_fires_and_a_table_of_herbs() {
        // 2027-01-02, TB-301: the infirmary a ward; every model of it is one the valley places
        // already.
        let text = generate(&table("infirmary")).unwrap();
        // The two hearths and four wall lamps, each a flame and its light.
        assert_eq!(text.matches("\"classname\" \"gm_flame\"").count(), 6);
        assert_eq!(text.matches("\"classname\" \"light\"").count(), 6);
        for (model, n) in [
            ("bedroll", 16),
            ("table", 1),
            ("bench", 1),
            ("pots", 2),
            ("basket", 1),
            ("barrel", 1),
            ("lantern", 4),
            ("campfire_logs", 2),
        ] {
            assert_eq!(
                text.matches(&format!("\"model\" \"{model}\"")).count(),
                n,
                "{model}"
            );
        }
        // Its plaster, roofs and grass drawn twice as large, and so their light (2027-01-02,
        // the phone's world budget): a quarter of the luxels on them; the stone and the
        // flagstones as they were.
        for want in [
            " stone_wall 0 0 0 1 1",
            " paving 0 0 0 1 1",
            " plaster_warm 0 0 0 2 2",
            " roof_slate 0 0 0 2 2",
            " roof_tile 0 0 0 2 2",
            " meadow 0 0 0 2 2",
        ] {
            assert!(text.contains(want), "{want}");
        }
        assert!(text.contains("underside and its ends `plaster_warm x2`, the ward's plaster"));
        assert!(!text.contains(" x2 0 0 0 1 1"));
        // Its tiles kept few (the WebGL build holds a layer of the piece's own array for each):
        // no `soot_stone`, `coals`, `cloth_cream` or `stone_trim`.
        for gone in [
            " soot_stone 0",
            " coals 0",
            " cloth_cream 0",
            " stone_trim 0",
        ] {
            assert!(!text.contains(gone), "{gone}");
        }
        // The infirmarian is the land's, as every person is.
        for class in ["gm_altar", "gm_goal", "gm_area", "gm_forge", "gm_creature"] {
            assert!(!text.contains(&format!("\"{class}\"")), "{class}");
        }
    }

    #[test]
    fn the_monastery_s_barn_holds_its_threshing_floor_its_hay_its_grain_and_lamps() {
        // 2027-01-02, TB-300: the barn north-west of the court a room, the valley's seventh
        // piece.
        let text = generate(&table("monastery_barn")).unwrap();
        // Four wall lamps, each a flame and its light.
        assert_eq!(text.matches("\"classname\" \"gm_flame\"").count(), 4);
        assert_eq!(text.matches("\"classname\" \"light\"").count(), 4);
        for (model, n) in [
            ("lantern", 4),
            ("cart", 1),
            ("sheaf", 3),
            ("sack", 11),
            ("barrel", 3),
            ("crate", 3),
            ("basket", 1),
            ("tool_rack", 1),
            ("barrow", 1),
            // The leaves are boards of the table, not the pair's `door` model.
            ("door", 0),
        ] {
            assert_eq!(
                text.matches(&format!("\"model\" \"{model}\"")).count(),
                n,
                "{model}"
            );
        }
        // The roof's thatch, the beaten earth and the grass drawn twice as large, and so
        // their light (2027-01-02, the phone's world budget); the hay, the boards and the stone
        // as they were.
        for want in [
            " thatch 0 0 0 1 1",
            " thatch 0 0 0 2 2",
            " dirt 0 0 0 2 2",
            " meadow 0 0 0 2 2",
            " stone_rough 0 0 0 1 1",
            " wood_dark 0 0 0 1 1",
        ] {
            assert!(text.contains(want), "{want}");
        }
        // The roof's underside and its gables' faces wear the walls' boards (`under_roof`).
        assert!(text.contains("underside and its ends `wood_dark`, the barn's boards"));
        // Its boards dark, as the model's (2027-01-02, its tester: `wood_plank` read too light
        // beside it), which is also one tile fewer for the WebGL build.
        assert!(!text.contains(" wood_plank 0"));
        // Nothing of the journey moves with it: the places are the land's.
        for class in ["gm_altar", "gm_goal", "gm_area", "gm_forge"] {
            assert!(!text.contains(&format!("\"{class}\"")), "{class}");
        }
    }

    /// A body walked by gm-core's mover along `route` (the piece's own x and y), on flat land
    /// level with the piece's floor and holed under its bounds, the piece placed as the land
    /// places it (WORLD.md 2.2), at 64 and 20 ticks a second; every tick it is in nothing,
    /// never half a second in the air, never under the floor nor over `rise`, and it reaches
    /// each point of the route in the time its distance takes at 250 units a second and a
    /// second more. Says the time each rate took and the slowest half second.
    /// The built piece `name` on flat land level with its floor, holed under its bounds, as
    /// the land places it (WORLD.md 2.2), and its table.
    fn on_land(name: &str) -> (gm_land::LandWorld, Table) {
        let t = table(name);
        let built = std::path::Path::new(SRC).join(format!("../built/{name}.bsp"));
        let bsp = gm_bsp::Bsp::load(&built).expect("the piece is built");
        let piece = gm_land::Piece::new(name, bsp, t.offset, t.mins, t.maxs).unwrap();
        let (lo, hi) = (
            [0, 1].map(|k| i64::from(t.offset[k] + t.mins[k])),
            [0, 1].map(|k| i64::from(t.offset[k] + t.maxs[k])),
        );
        let (side, step) = (8192i64, 128i64);
        let tiles_of = |k: usize| (lo[k].div_euclid(side) - 1)..=(hi[k].div_euclid(side) + 1);
        let mut tiles = Vec::new();
        for r in tiles_of(1) {
            for c in tiles_of(0) {
                let at = [c as i32, r as i32];
                let mut tile =
                    gm_land::Tile::from_fn(at, side as u32, step as u32, |_, _| t.offset[2] * 4)
                        .unwrap();
                let [cx, cy] = tile.corner();
                for j in 0..tile.cells() {
                    for i in 0..tile.cells() {
                        let (x, y) = (cx + i64::from(i) * step, cy + i64::from(j) * step);
                        if x >= lo[0] && x + step <= hi[0] && y >= lo[1] && y + step <= hi[1] {
                            tile.set_hole(i, j, true);
                        }
                    }
                }
                tiles.push(tile);
            }
        }
        let world = gm_land::LandWorld::with(
            gm_land::Ground::new(tiles).unwrap(),
            Vec::new(),
            vec![piece],
        )
        .unwrap();
        (world, t)
    }

    fn walk(name: &str, route: &[[f32; 2]], rise: f32) -> String {
        use gm_core::movement::{MoveInput, MoveVars, PlayerState, player_move};
        use gm_core::trace::{CollisionWorld, Contents, Hull};
        let (world, t) = on_land(name);
        let o = glam::Vec3::new(t.offset[0] as f32, t.offset[1] as f32, t.offset[2] as f32);
        let route: Vec<glam::Vec3> = route
            .iter()
            .map(|p| o + glam::Vec3::new(p[0], p[1], 0.0))
            .collect();
        let mut said = String::new();
        for hz in [64.0f32, 20.0] {
            let dt = 1.0 / hz;
            let mut st = PlayerState::new(route[0] + glam::Vec3::Z * 40.0);
            for _ in 0..(0.5 / dt) as usize {
                player_move(&world, &MoveVars::QUAKE, &mut st, &MoveInput::default(), dt);
            }
            let (mut time, mut air, mut trail) = (0.0f32, 0.0f32, Vec::new());
            for (leg, to) in route.iter().enumerate().skip(1) {
                let limit = time + to.distance(route[leg - 1]) / 250.0 + 1.0;
                while (st.origin - *to).truncate().length() > 16.0 {
                    let aim = (*to - st.origin).truncate();
                    let input = MoveInput {
                        yaw: aim.y.atan2(aim.x).to_degrees(),
                        forward: 1.0,
                        ..Default::default()
                    };
                    let before = st.origin;
                    player_move(&world, &MoveVars::QUAKE, &mut st, &input, dt);
                    time += dt;
                    trail.push((st.origin - before).truncate().length() / dt);
                    let at = st.origin - o;
                    assert_eq!(
                        world.point_contents(Hull::Player, st.origin),
                        Contents::Empty,
                        "{name} at {hz} Hz, leg {leg}: in something at {at}"
                    );
                    // Off a step down it is in the air a few ticks (off the dais's 24 units at
                    // the run, 0.25 s), and no longer.
                    air = if st.on_ground { 0.0 } else { air + dt };
                    assert!(air < 0.5, "{name} at {hz} Hz, leg {leg}: falling at {at}");
                    assert!(
                        (23.95..=24.05 + rise).contains(&at.z),
                        "{name} at {hz} Hz, leg {leg}: {} over the floor at {at}",
                        at.z - 24.0
                    );
                    assert!(
                        time < limit,
                        "{name} at {hz} Hz: held on leg {leg}, at {at}, bound for {}",
                        *to - o
                    );
                }
            }
            let half = (0.5 / dt) as usize;
            let slowest = trail
                .windows(half)
                .map(|w| w.iter().sum::<f32>() / half as f32)
                .fold(f32::MAX, f32::min);
            let _ = write!(
                said,
                "{name} at {hz} ticks a second: {} legs in {time:.2} s, the slowest half second {slowest:.0} u/s; ",
                route.len() - 1
            );
        }
        said
    }

    #[test]
    fn a_body_walks_into_each_piece_and_out() {
        // The smithy: in at its open front between two posts, to the hearth (the forge) and
        // the anvil, past the bench, and out between the other two.
        let smithy = [
            [400.0, 260.0],
            [200.0, 260.0],
            [110.0, 250.0],
            [110.0, 140.0],
            [200.0, 140.0],
            [400.0, 140.0],
        ];
        println!("{}", walk("smithy", &smithy, 0.0));
        // The cloister: in from the outer court by the slype, round the four walks, through
        // the west arcade onto the garth (2 units up), round it past the well, and out.
        let cloister = [
            [-1150.0, 0.0],
            [-800.0, 0.0],
            [-580.0, 0.0],
            [-580.0, 580.0],
            [580.0, 580.0],
            [580.0, -580.0],
            [-580.0, -580.0],
            [-580.0, 64.0],
            [-400.0, 64.0],
            [-300.0, 300.0],
            [300.0, 300.0],
            [300.0, -300.0],
            [-300.0, -300.0],
            [-400.0, 64.0],
            [-580.0, 64.0],
            [-800.0, 0.0],
            [-1150.0, 0.0],
        ];
        println!("{}", walk("cloister", &cloister, 2.0));
        // The cloister from the court's side (2027-01-02, TB-297): in at the south door,
        // through the screens passage onto the walk and the garth; in at the refectory's door
        // from the walk, down its aisle to the high table's dais and back to the screens'
        // arch, into the kitchen past its table, and out at the south door.
        let refectory = [
            [-576.0, -1150.0],
            [-576.0, -960.0],
            [-576.0, -800.0],
            [-576.0, -600.0],
            [-448.0, -576.0],
            [-448.0, -400.0],
            [-448.0, -576.0],
            [-192.0, -576.0],
            [-192.0, -800.0],
            [760.0, -800.0],
            [-440.0, -800.0],
            [-576.0, -800.0],
            [-700.0, -800.0],
            [-830.0, -700.0],
            [-700.0, -800.0],
            [-576.0, -800.0],
            [-576.0, -960.0],
            [-576.0, -1150.0],
        ];
        println!("{}", walk("cloister", &refectory, 2.0));
        // The cellar and the storeroom (the same day): in by the slype, through the cellar's
        // door to its north end and back, across the slype into the storeroom, down it
        // through the kitchen's back door into the kitchen, back, and out by the slype.
        let stores = [
            [-1150.0, 0.0],
            [-800.0, 0.0],
            [-784.0, 130.0],
            [-800.0, 500.0],
            [-784.0, 130.0],
            [-800.0, 0.0],
            [-784.0, -130.0],
            [-800.0, -400.0],
            [-800.0, -600.0],
            [-800.0, -700.0],
            [-800.0, -600.0],
            [-784.0, -130.0],
            [-800.0, 0.0],
            [-1150.0, 0.0],
        ];
        println!("{}", walk("cloister", &stores, 2.0));
        // The chapter house (the same day): from the garth across the east walk between the
        // piers at y 0 and 128, in at its door, round its floor before the benches and the
        // prior's seat, and back onto the garth.
        let chapter = [
            [300.0, 64.0],
            [576.0, 64.0],
            [780.0, 64.0],
            [800.0, 220.0],
            [800.0, -90.0],
            [840.0, 64.0],
            [780.0, 64.0],
            [576.0, 64.0],
            [300.0, 64.0],
        ];
        println!("{}", walk("cloister", &chapter, 2.0));
        // The writing room and the library (the same day): from the garth across the north walk
        // past brother Krševan's post, in at the door, round the lectern and the table, through
        // the library's door, down it between its presses and back, and out onto the garth.
        let writing = [
            [40.0, 300.0],
            [40.0, 600.0],
            [64.0, 700.0],
            [140.0, 780.0],
            [140.0, 845.0],
            [-240.0, 845.0],
            [-240.0, 760.0],
            [-100.0, 720.0],
            [380.0, 720.0],
            [380.0, 800.0],
            [500.0, 800.0],
            [500.0, 740.0],
            [860.0, 740.0],
            [860.0, 860.0],
            [500.0, 860.0],
            [500.0, 800.0],
            [380.0, 800.0],
            [140.0, 720.0],
            [64.0, 700.0],
            [40.0, 600.0],
            [40.0, 300.0],
        ];
        println!("{}", walk("cloister", &writing, 2.0));
        // The church: in at the west door, up the nave and through the crossing and the
        // choir, up the dais's three steps to the altar's foot (the Rite's goal is at x
        // 2,464), back to the crossing, out at the north door; in at it again and out at the
        // west door.
        let church = [
            [-250.0, 0.0],
            [100.0, 0.0],
            [2100.0, 0.0],
            [2460.0, 0.0],
            [2100.0, 0.0],
            [1600.0, 0.0],
            [1600.0, 400.0],
            [1600.0, 800.0],
            [1600.0, 400.0],
            [1600.0, 0.0],
            [100.0, 0.0],
            [-250.0, 0.0],
        ];
        println!("{}", walk("church", &church, 24.0));
        // The porter's lodge (2027-01-02, TB-298): from the court in at its door, between the
        // bench's end and the chest at the bed's foot, along the south wall to the hearth, and
        // back out into the court.
        let lodge = [
            [262.0, 340.0],
            [262.0, 290.0],
            [262.0, 240.0],
            [248.0, 212.0],
            [246.0, 150.0],
            [150.0, 150.0],
            [246.0, 150.0],
            [248.0, 212.0],
            [262.0, 240.0],
            [262.0, 290.0],
            [262.0, 340.0],
        ];
        println!("{}", walk("porter_lodge", &lodge, 2.0));
        // The masters' shelter (2027-01-02, TB-299): from the rings' side in at its door,
        // down the door's line to the south wall between the benches and the brazier, and out.
        let shelter = [
            [266.0, 230.0],
            [266.0, 180.0],
            [266.0, 120.0],
            [266.0, 60.0],
            [266.0, 120.0],
            [266.0, 180.0],
            [266.0, 230.0],
        ];
        println!("{}", walk("masters_shelter", &shelter, 2.0));
        // The infirmary (2027-01-02, TB-301): from the court in at its door, along the ward's
        // axis past the table to its north end, and back out.
        let ward = [
            [500.0, 704.0],
            [420.0, 704.0],
            [320.0, 704.0],
            [320.0, 900.0],
            [256.0, 1100.0],
            [320.0, 900.0],
            [320.0, 704.0],
            [420.0, 704.0],
            [500.0, 704.0],
        ];
        println!("{}", walk("infirmary", &ward, 2.0));
        // The monastery's barn (2027-01-02, TB-300): from the court in at the first great door,
        // north past the cart and along the threshing floor's west edge to the second, out into
        // the court and back along the barn's front to the first.
        let barn = [
            [576.0, 416.0],
            [420.0, 416.0],
            [330.0, 416.0],
            [330.0, 992.0],
            [420.0, 992.0],
            [576.0, 992.0],
            [576.0, 416.0],
        ];
        println!("{}", walk("monastery_barn", &barn, 2.0));
    }

    /// Whether the empty space of `t`'s brushes, with `plugs` (boxes) made solid, joins
    /// `outside` to any of `rooms` (in 8 unit cells over the bounds, from the floor up):
    /// the path the flood took to the first room it reached, if any. A clip is no wall
    /// here: it is in the body hulls only and seals nothing (2026-12-31, TB-242: the clips
    /// over the church's roofs would close the ways the mends are proved by).
    fn leak(
        t: &Table,
        plugs: &[[f64; 6]],
        outside: [f64; 3],
        rooms: &[[f64; 3]],
    ) -> Option<Vec<[f64; 3]>> {
        const CELL: f64 = 8.0;
        let lo = [t.mins[0], t.mins[1], 0].map(f64::from);
        let n = [0, 1, 2].map(|k| ((f64::from(t.maxs[k]) - lo[k]) / CELL) as usize);
        let at = |i: usize, k: usize| lo[k] + (i as f64 + 0.5) * CELL;
        let index = |c: [usize; 3]| (c[2] * n[1] + c[1]) * n[0] + c[0];
        let cell = |p: [f64; 3]| [0, 1, 2].map(|k| ((p[k] - lo[k]) / CELL) as usize);
        let mut solid = vec![false; n[0] * n[1] * n[2]];
        let mut fill = |a: [f64; 3], b: [f64; 3], inside: &dyn Fn([f64; 3]) -> bool| {
            // The cells whose middles lie within a..b along k (none, for a brush under the floor).
            let r = |k: usize| {
                let from = ((a[k] - lo[k]) / CELL - 0.5).ceil().max(0.0) as isize;
                let to = (((b[k] - lo[k]) / CELL - 0.5).floor() as isize).min(n[k] as isize - 1);
                (from..=to).map(|v| v as usize)
            };
            for z in r(2) {
                for y in r(1) {
                    for x in r(0) {
                        let p = [at(x, 0), at(y, 1), at(z, 2)];
                        if inside(p) {
                            solid[index([x, y, z])] = true;
                        }
                    }
                }
            }
        };
        for b in t.brushes.iter().filter(|b| b.tex.sides != "clip") {
            let (faces, _) = b.shape.faces().unwrap();
            let planes: Vec<([f64; 3], f64)> = faces
                .iter()
                .map(|[p, q, r]| {
                    let m = cross(sub(*q, *p), sub(*r, *p));
                    let len = dot(m, m).sqrt();
                    let u = m.map(|v| v / len);
                    (u, dot(u, *p))
                })
                .collect();
            let (a, c) = b.shape.bounds();
            fill(a, c, &|p| {
                planes.iter().all(|(u, d)| dot(*u, p) <= *d + 1e-6)
            });
        }
        for p in plugs {
            fill([p[0], p[2], p[4]], [p[1], p[3], p[5]], &|_| true);
        }
        let start = cell(outside);
        assert!(!solid[index(start)], "the outside point is in a brush");
        let mut from = vec![usize::MAX; solid.len()];
        from[index(start)] = index(start);
        let mut queue = std::collections::VecDeque::from([start]);
        let goals: Vec<usize> = rooms.iter().map(|r| index(cell(*r))).collect();
        while let Some(c) = queue.pop_front() {
            if goals.contains(&index(c)) {
                let mut path = Vec::new();
                let mut i = index(c);
                while from[i] != i {
                    let (x, y, z) = (i % n[0], (i / n[0]) % n[1], i / (n[0] * n[1]));
                    path.push([at(x, 0), at(y, 1), at(z, 2)]);
                    i = from[i];
                }
                path.reverse();
                return Some(path);
            }
            for (k, step) in [(0, -1isize), (0, 1), (1, -1), (1, 1), (2, -1), (2, 1)] {
                let v = c[k] as isize + step;
                if v < 0 || v >= n[k] as isize {
                    continue;
                }
                let mut d = c;
                d[k] = v as usize;
                if !solid[index(d)] && from[index(d)] == usize::MAX {
                    from[index(d)] = index(c);
                    queue.push_back(d);
                }
            }
        }
        None
    }

    #[test]
    fn the_church_is_closed_but_for_its_doors_and_windows() {
        // Its two doors and its windows filled, the space round it does not reach any of its
        // rooms: the nave, both aisles and transepts, the crossing, the choir, the apse.
        let mut plugs = vec![
            [0.0, 32.0, -64.0, 64.0, 0.0, 192.0],
            [1552.0, 1648.0, 544.0, 576.0, 0.0, 128.0],
            [1536.0, 1664.0, -576.0, -544.0, 192.0, 352.0],
        ];
        for s in [1.0, -1.0] {
            let wall = |x: [f64; 2], y: [f64; 2], z: [f64; 2]| {
                let y = [y[0] * s, y[1] * s];
                [x[0], x[1], y[0].min(y[1]), y[0].max(y[1]), z[0], z[1]]
            };
            plugs.push(wall([0.0, 1408.0], [160.0, 192.0], [288.0, 384.0]));
            plugs.push(wall([0.0, 1408.0], [320.0, 352.0], [80.0, 160.0]));
            plugs.push(wall([1792.0, 2432.0], [224.0, 256.0], [192.0, 352.0]));
        }
        let rooms = [
            [700.0, 0.0, 200.0],
            [700.0, 256.0, 100.0],
            [700.0, -256.0, 100.0],
            [1600.0, 400.0, 200.0],
            [1600.0, -400.0, 200.0],
            [1600.0, 0.0, 300.0],
            [2100.0, 0.0, 300.0],
            [2560.0, 0.0, 300.0],
        ];
        let t = read(table("church")).unwrap().table;
        // The apse's six windows (2026-12-26, facets 2 to 7, 192..352 over the floor): each
        // facet's own row, whole under its window, bounds it.
        for k in 2..=7 {
            let facet = t
                .brushes
                .iter()
                .find(|b| b.name == format!("apse wall {k}"));
            let (lo, hi) = facet.expect("the apse's facet").shape.bounds();
            plugs.push([lo[0], hi[0], lo[1], hi[1], 192.0, 352.0]);
        }
        let path = leak(&t, &plugs, [-100.0, -650.0, 300.0], &rooms);
        assert!(
            path.is_none(),
            "a way in: {:?}",
            path.map(|p| p.iter().step_by(8).copied().collect::<Vec<_>>())
        );
        // Each of the two mends that close it is needed: without the walls over the aisles'
        // mouths the flood comes in there, and with the aisles' gables as the table had them
        // it comes in under the lean-to roofs (between the gable's top and the roof).
        let mut open = t.clone();
        open.brushes
            .retain(|b| !b.name.ends_with("west wall over the aisle"));
        let path = leak(&open, &plugs, [-100.0, -650.0, 300.0], &rooms).expect("a way in");
        assert!(path.iter().any(|p| (1408.0..1440.0).contains(&p[0])));
        let mut open = t.clone();
        for (side, s) in [("north", 1.0), ("south", -1.0)] {
            set_polygon(
                &mut open,
                &format!("aisle gable {side} (the west end under the lean-to)"),
                &[
                    [192.0 * s, 192.0],
                    [352.0 * s, 192.0],
                    [352.0 * s, 208.0],
                    [192.0 * s, 272.0],
                ],
                &[[192.0 * s, 192.0], [352.0 * s, 192.0], [192.0 * s, 256.0]],
            )
            .unwrap();
        }
        let path = leak(&open, &plugs, [-100.0, -650.0, 300.0], &rooms).expect("a way in");
        assert!(
            path.iter()
                .any(|p| (0.0..32.0).contains(&p[0]) && p[2] > 192.0)
        );
    }

    #[test]
    fn nowhere_on_a_piece_s_floor_is_a_body_held() {
        // A body dropped every 32 units over each piece's bounds (16 units in from their
        // edges) that comes to stand on its floor, its dais or its garth (no higher than
        // `rise`), and pushed from there each of eight ways for half a second each:
        // every tick it is in nothing and never under the floor, and from every place it goes
        // a body's length (64 units) one way at least. A drop that comes to rest on a thing's
        // top (a wall, a bench's ends, the hearth) is not a place on the floor.
        use gm_core::movement::{MoveInput, MoveVars, PlayerState, player_move};
        use gm_core::trace::{CollisionWorld, Contents, Hull};
        for (name, rise) in [
            ("smithy", 0.0f32),
            ("cloister", 2.0),
            ("church", 24.0),
            ("porter_lodge", 2.0),
            ("masters_shelter", 2.0),
            ("infirmary", 2.0),
            ("monastery_barn", 2.0),
        ] {
            let (world, t) = on_land(name);
            let o = glam::Vec3::new(t.offset[0] as f32, t.offset[1] as f32, t.offset[2] as f32);
            let dt = 1.0 / 64.0;
            let (mut stood, mut dropped) = (0, 0);
            let mut x = t.mins[0] as f32 + 16.0;
            while x < t.maxs[0] as f32 - 16.0 {
                let mut y = t.mins[1] as f32 + 16.0;
                while y < t.maxs[1] as f32 - 16.0 {
                    let from = o + glam::Vec3::new(x, y, rise + 40.0);
                    y += 32.0;
                    if world.point_contents(Hull::Player, from) != Contents::Empty {
                        continue;
                    }
                    dropped += 1;
                    let mut st = PlayerState::new(from);
                    for _ in 0..32 {
                        player_move(&world, &MoveVars::QUAKE, &mut st, &MoveInput::default(), dt);
                    }
                    let at = st.origin - o;
                    if !st.on_ground || at.z > 24.05 + rise {
                        continue;
                    }
                    stood += 1;
                    let mut farthest = 0.0f32;
                    for yaw in (0..8).map(|k| k as f32 * 45.0) {
                        let mut b = st;
                        let input = MoveInput {
                            yaw,
                            forward: 1.0,
                            ..Default::default()
                        };
                        for k in 0..32 {
                            player_move(&world, &MoveVars::QUAKE, &mut b, &input, dt);
                            let here = b.origin - o;
                            assert_eq!(
                                world.point_contents(Hull::Player, b.origin),
                                Contents::Empty,
                                "{name}: from {at}, pushed at {yaw}, tick {k}: in something at {here}"
                            );
                            assert!(
                                here.z > 23.95,
                                "{name}: from {at}: under the floor at {here}"
                            );
                        }
                        farthest = farthest.max((b.origin - st.origin).truncate().length());
                    }
                    assert!(
                        farthest >= 64.0,
                        "{name}: held at {at}: {farthest} units at most"
                    );
                }
                x += 32.0;
            }
            println!("{name}: {stood} of {dropped} drops stood on the floor and went off it");
            assert!(stood * 2 > dropped, "{name}: {stood} of {dropped}");
        }
    }
}
