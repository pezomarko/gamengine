//! The starting valley, Monastery Valley (study W10, its tables corrected by W13), and the
//! first build of the country: the pair's two zones (Quarry Hills and the City, built from
//! `assets/land/pair/` as `land build pair` builds them) and the valley beside them, the West
//! Pass open, the Narrows shut (docs/WORLD.md 16). The valley's inputs are
//! `assets/land/valley/`, the designer's corrected tables as they are: `params.toml` holds
//! every constant, seed and rule of the valley, the rest are tables the generator reads.
//!
//! Every rule of the valley writes only the valley's nodes (zone `mv`) but the Spring's shelf
//! and the hollow fill, which also write the band of nodes outside every zone by the valley
//! (W10 1.4); so the pair's nodes are the pair's, to the bit, in the first build.

pub mod dressing;
pub mod fields;
pub mod forest;
pub mod ground;
pub mod kinds;
pub mod lines;
pub mod relief;
pub mod shapes;
pub mod strewn;
pub mod things;
pub mod trees;
pub mod water;

#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow};

use super::geom::P;
use super::inputs::Colour;

/// The valley's inputs.
#[cfg_attr(not(test), allow(dead_code))]
pub struct Valley {
    pub dir: PathBuf,
    pub params: toml::Table,
    /// Every colour the valley wears (`palette.csv`).
    pub palette: Vec<Colour>,
    /// Whether the Narrows' gateway stands open (the builds that hold Lake Country: `[passes]
    /// states`, "the Narrows open when the six zones' package lands").
    pub narrows_open: bool,
}

/// A number of a table: a float or a whole number.
pub fn num(v: &toml::Value) -> Option<f64> {
    v.as_float().or_else(|| v.as_integer().map(|i| i as f64))
}

/// A point of a table: two numbers.
pub fn pt(v: &toml::Value) -> Option<P> {
    let a = v.as_array()?;
    Some([num(a.first()?)?, num(a.get(1)?)?])
}

/// A list of points of a table.
pub fn pts(v: &toml::Value) -> Option<Vec<P>> {
    v.as_array()?.iter().map(pt).collect()
}

/// A value of a table by its path.
pub fn get<'a>(v: &'a toml::Value, path: &[&str]) -> Option<&'a toml::Value> {
    path.iter().try_fold(v, |v, k| v.get(*k))
}

impl Valley {
    pub fn load(dir: &Path) -> Result<Valley> {
        let read = |name: &str| {
            let path = dir.join(name);
            std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))
        };
        let mut params: toml::Table = read("params.toml")?
            .parse()
            .with_context(|| format!("parsing {}/params.toml", dir.display()))?;
        // The strewn things' rules (W14), a table of the designer's own beside params.toml,
        // are the valley's parameters as `[dressing]`.
        let rules: toml::Table = read("dressing-rules.toml")?
            .parse()
            .with_context(|| format!("parsing {}/dressing-rules.toml", dir.display()))?;
        for (k, v) in rules {
            if params.insert(k.clone(), v).is_some() {
                return Err(anyhow!(
                    "the valley's dressing-rules.toml and params.toml both have [{k}]"
                ));
            }
        }
        let palette = read("palette.csv")?
            .trim()
            .lines()
            .skip(1)
            .map(|row| {
                let c: Vec<&str> = row.splitn(5, ',').collect();
                let byte = |k: usize| {
                    c.get(k)
                        .and_then(|v| v.trim().parse::<u8>().ok())
                        .ok_or_else(|| anyhow!("the valley's palette.csv: {row:?}"))
                };
                Ok(Colour {
                    key: c[0].trim().to_string(),
                    rgb: [byte(1)?, byte(2)?, byte(3)?],
                })
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(Valley {
            dir: dir.to_path_buf(),
            params,
            palette,
            narrows_open: false,
        })
    }

    /// `boxes.csv`'s rows; with the Narrows open, its shut gate's block gives way to its two
    /// leaves standing open, as the West Pass's stand (`narrows_open_rows`).
    pub fn boxes(&self) -> Result<Vec<super::things::Row>> {
        let rows = super::things::table_in(&self.dir, "boxes.csv")?;
        if self.narrows_open {
            Ok(narrows_open_rows(rows)?.0)
        } else {
            Ok(rows)
        }
    }

    /// A value of `params.toml` by its path; a key with a dot in it (`"road.qhE"`) is one
    /// step.
    pub fn param(&self, path: &[&str]) -> Result<&toml::Value> {
        let (first, rest) = path
            .split_first()
            .ok_or_else(|| anyhow!("an empty path into the valley's params.toml"))?;
        self.params
            .get(*first)
            .and_then(|v| get(v, rest))
            .ok_or_else(|| anyhow!("the valley's params.toml has no {}", path.join(".")))
    }

    pub fn f64(&self, path: &[&str]) -> Result<f64> {
        num(self.param(path)?)
            .ok_or_else(|| anyhow!("the valley's {} is not a number", path.join(".")))
    }

    pub fn f64s(&self, path: &[&str]) -> Result<Vec<f64>> {
        self.param(path)?
            .as_array()
            .and_then(|a| a.iter().map(num).collect::<Option<Vec<f64>>>())
            .ok_or_else(|| anyhow!("the valley's {} is not a list of numbers", path.join(".")))
    }

    pub fn str(&self, path: &[&str]) -> Result<&str> {
        self.param(path)?
            .as_str()
            .ok_or_else(|| anyhow!("the valley's {} is not text", path.join(".")))
    }

    pub fn pt(&self, path: &[&str]) -> Result<P> {
        pt(self.param(path)?)
            .ok_or_else(|| anyhow!("the valley's {} is not a point", path.join(".")))
    }

    pub fn pts(&self, path: &[&str]) -> Result<Vec<P>> {
        pts(self.param(path)?)
            .ok_or_else(|| anyhow!("the valley's {} is not a list of points", path.join(".")))
    }

    pub fn list(&self, path: &[&str]) -> Result<&Vec<toml::Value>> {
        self.param(path)?
            .as_array()
            .ok_or_else(|| anyhow!("the valley's {} is not a list", path.join(".")))
    }

    /// A point of the heart's frame in the land's metres (W10 1.1, `frame.heart`: the plan's
    /// own transform).
    pub fn heart(&self, l: P) -> Result<P> {
        let o = self.pt(&["frame", "heart", "origin_m"])?;
        let k = self.f64(&["frame", "heart", "scale"])?;
        Ok([o[0] + k * l[0], o[1] + k * l[1]])
    }

    /// A point of the training ground's frame in the land's metres (`frame.training`, since
    /// 2026-12-31: the heart's frame moved into the monastery's wall, not turned, so that every
    /// local number of the Yard keeps its value).
    pub fn training(&self, l: P) -> Result<P> {
        let o = self.pt(&["frame", "training", "origin_m"])?;
        let k = self.f64(&["frame", "training", "scale"])?;
        Ok([o[0] + k * l[0], o[1] + k * l[1]])
    }
}

/// The valley's zone's air (W10 6.1, `[zone]`): its ambience, music and danger, and W4 5.3's
/// sky, sun and fog for the valley, which `[zone] sky_and_light` gives in words.
pub fn air(v: &Valley) -> Result<Vec<(String, String)>> {
    let sky = v.str(&["zone", "sky_and_light"])?;
    for part in [
        "zenith 52 108 196",
        "horizon 214 222 226",
        "sun 255 240 210",
        "fog 0.000007 of 180 186 190",
    ] {
        if !sky.contains(part) {
            return Err(anyhow!(
                "the valley's [zone] sky_and_light no longer says {part:?}: read it again"
            ));
        }
    }
    let mut air = vec![
        ("gm_sky_zenith".to_string(), "52 108 196".to_string()),
        ("gm_sky_horizon".to_string(), "214 222 226".to_string()),
        ("gm_sun_color".to_string(), "255 240 210".to_string()),
        ("gm_fog_density".to_string(), "0.000007".to_string()),
        ("gm_fog_color".to_string(), "180 186 190".to_string()),
    ];
    for k in ["gm_ambience", "gm_music", "gm_danger"] {
        air.push((k.to_string(), v.str(&["zone", k])?.to_string()));
    }
    air.sort();
    Ok(air)
}

/// A piece of the valley (W10 5.2): its name, its origin in the land (units) and its bounds
/// about it, as its table (`church.csv`, `cloister.csv`, `smithy.csv`, `porter_lodge.csv`,
/// `masters_shelter.csv`, `infirmary.csv`, `monastery_barn.csv`) gives them, read by the
/// pieces' own reader (`crate::piece::Table`, the map generator's).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PieceAt {
    pub name: String,
    pub offset: [i32; 3],
    pub mins: [i32; 3],
    pub maxs: [i32; 3],
}

/// The pieces' places, from their tables (the porter's lodge since 2027-01-02, TB-298; the
/// masters' shelter, the infirmary and the monastery's barn the same day, TB-299, TB-301 and
/// TB-300).
pub fn piece_places(v: &Valley) -> Result<Vec<PieceAt>> {
    let mut out = Vec::new();
    for name in [
        "church",
        "cloister",
        "smithy",
        "porter_lodge",
        "masters_shelter",
        "infirmary",
        "monastery_barn",
    ] {
        let path = v.dir.join(format!("{name}.csv"));
        let text = std::fs::read_to_string(&path)
            .with_context(|| format!("reading {}", path.display()))?;
        let t = crate::piece::Table::parse(&text)
            .with_context(|| format!("reading {}", path.display()))?;
        out.push(PieceAt {
            name: t.name,
            offset: t.offset,
            mins: t.mins,
            maxs: t.maxs,
        });
    }
    Ok(out)
}

/// The valley's pieces whose maps are built (`maps/<name>.bsp` and `.lit`): the land holes
/// the cells under each and carries its record; a piece whose map is not built yet leaves the
/// land whole, its pad level ground (W10 2.9).
pub fn pieces(v: &Valley, maps: &Path) -> Result<Vec<gm_land::land::PieceSource>> {
    let mut out = Vec::new();
    for p in piece_places(v)? {
        let bsp = maps.join(format!("{}.bsp", p.name));
        if !bsp.exists() {
            continue;
        }
        let lit = maps.join(format!("{}.lit", p.name));
        out.push(gm_land::land::PieceSource {
            name: p.name.clone(),
            offset: p.offset,
            mins: p.mins,
            maxs: p.maxs,
            bsp: std::fs::read(&bsp).with_context(|| format!("reading {}", bsp.display()))?,
            lit: if lit.exists() {
                Some(std::fs::read(&lit).with_context(|| format!("reading {}", lit.display()))?)
            } else {
                None
            },
        });
    }
    Ok(out)
}

/// The valley's places (W10 6, `entities.map.txt`), in the land manifest's form: every one
/// that lies in a zone of the land; one beyond a zone the land does not have yet (the goal
/// `to:lake_country`, 8 m past the shut Narrows in Lake Country, bare land in the first
/// build) is left for the package that builds that zone.
pub fn places(v: &Valley, zones: &[Vec<P>]) -> Result<(Vec<gm_bsp::Entity>, Vec<String>)> {
    let path = v.dir.join("entities.map.txt");
    let text =
        std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    let all =
        gm_bsp::entity::parse_entities(&text).map_err(|e| anyhow!("{}: {e}", path.display()))?;
    let (mut kept, mut left) = (Vec::new(), Vec::new());
    for e in all {
        let inside = e.origin().is_none_or(|o| {
            let (x, y) = (f64::from(o.x) / 32.0, f64::from(o.y) / 32.0);
            zones.iter().any(|z| super::geom::in_poly(z, x, y))
        });
        if inside {
            kept.push(e);
        } else {
            left.push(format!(
                "{} {}",
                e.classname(),
                e.get("key").or_else(|| e.get("model")).unwrap_or("")
            ));
        }
    }
    Ok((kept, left))
}

/// Whether a body's box (32 units square, from 24 under its origin to 32 over) at `o` meets
/// a solid: their heights overlap and no side of either footprint parts them.
fn body_meets(s: &gm_land::Solid, o: [f64; 3]) -> bool {
    let z = f64::from(s.at[2]);
    let (base, top) = (z + f64::from(s.base) / 4.0, z + f64::from(s.top) / 4.0);
    let top = match s.roof {
        gm_land::solid::Roof::Flat => top,
        gm_land::solid::Roof::Gable { rise, .. } | gm_land::solid::Roof::Apex { rise, .. } => {
            top + f64::from(rise) / 4.0
        }
    };
    if base >= o[2] + 32.0 || top <= o[2] - 24.0 {
        return false;
    }
    let poly: Vec<P> = s
        .corners
        .iter()
        .map(|c| {
            [
                f64::from(s.at[0]) + f64::from(c[0]) / 4.0,
                f64::from(s.at[1]) + f64::from(c[1]) / 4.0,
            ]
        })
        .collect();
    let sq = [
        [o[0] - 16.0, o[1] - 16.0],
        [o[0] + 16.0, o[1] - 16.0],
        [o[0] + 16.0, o[1] + 16.0],
        [o[0] - 16.0, o[1] + 16.0],
    ];
    let parts = |axis: P| {
        let proj = |p: &P| p[0] * axis[0] + p[1] * axis[1];
        let (a0, a1) = poly.iter().fold((f64::MAX, f64::MIN), |(lo, hi), p| {
            (lo.min(proj(p)), hi.max(proj(p)))
        });
        let (b0, b1) = sq.iter().fold((f64::MAX, f64::MIN), |(lo, hi), p| {
            (lo.min(proj(p)), hi.max(proj(p)))
        });
        a1 <= b0 || b1 <= a0
    };
    if parts([1.0, 0.0]) || parts([0.0, 1.0]) {
        return false;
    }
    for k in 0..poly.len() {
        let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
        if parts([b[1] - a[1], a[0] - b[0]]) {
            return false;
        }
    }
    true
}

/// A rest place's spawn whose body meets a solid as the land is built (the props' colliders
/// among them) moves out along its ray from its group's middle to the first clear place, its
/// origin 40 units over the ground there (`[rest_places] spawns`: "a point that falls on a
/// solid ... moves out along its ray to the first clear ground"). What moved, said.
pub fn clear_spawns(
    places: &mut [gm_bsp::Entity],
    solids: &[gm_land::Solid],
    surf: &super::surface::Surface,
) -> Vec<String> {
    use std::collections::BTreeMap;
    let mut groups: BTreeMap<String, Vec<[f64; 2]>> = BTreeMap::new();
    for e in places.iter() {
        if let (Some(r), Some(o)) = (e.get("rest"), e.origin()) {
            groups
                .entry(r.to_string())
                .or_default()
                .push([f64::from(o.x), f64::from(o.y)]);
        }
    }
    let near = |o: [f64; 3]| {
        solids.iter().any(|s| {
            let d = (f64::from(s.at[0]) - o[0]).hypot(f64::from(s.at[1]) - o[1]);
            d < 4096.0 && body_meets(s, o)
        })
    };
    let mut said = Vec::new();
    for e in places.iter_mut() {
        if e.classname() != "gm_spawn" {
            continue;
        }
        let (Some(r), Some(o)) = (e.get("rest").map(str::to_string), e.origin()) else {
            continue;
        };
        let o = [f64::from(o.x), f64::from(o.y), f64::from(o.z)];
        if !near(o) {
            continue;
        }
        let g = &groups[&r];
        let c = [
            g.iter().map(|p| p[0]).sum::<f64>() / g.len() as f64,
            g.iter().map(|p| p[1]).sum::<f64>() / g.len() as f64,
        ];
        let d = (o[0] - c[0]).hypot(o[1] - c[1]);
        let ray = if d < 1.0 {
            [1.0, 0.0]
        } else {
            [(o[0] - c[0]) / d, (o[1] - c[1]) / d]
        };
        let mut moved = None;
        for step in 1..=24 {
            let k = 8.0 * f64::from(step);
            let (x, y) = (o[0] + ray[0] * k, o[1] + ray[1] * k);
            let z = (surf.quarters(x / 32.0, y / 32.0) / 4.0).round() + 40.0;
            if !near([x, y, z]) {
                moved = Some([x.round(), y.round(), z]);
                break;
            }
        }
        if let Some(p) = moved {
            let text = format!("{} {} {}", p[0], p[1], p[2]);
            for kv in &mut e.props {
                if kv.0 == "origin" {
                    kv.1 = text.clone();
                }
            }
            said.push(format!(
                "{r}'s spawn at ({:.0}, {:.0}) u moved {:.1} m out",
                o[0],
                o[1],
                (p[0] - o[0]).hypot(p[1] - o[1]) / 32.0
            ));
        } else {
            said.push(format!(
                "{r}'s spawn at ({:.0}, {:.0}) u: no clear place within 6 m",
                o[0], o[1]
            ));
        }
    }
    said
}

/// The valley's open gateways (W10 4.4: the first build's West Pass): each the box (units:
/// west, east, south, north) of its two piers, where a body crosses between Quarry Hills and
/// the valley by design.
pub fn open_gateways(v: &Valley) -> Result<Vec<[f64; 4]>> {
    let rows = v.boxes()?;
    let mut out = Vec::new();
    for post in ["West Pass watch post", "Narrows watch post"] {
        let open = rows
            .iter()
            .any(|r| r.get("thing").ok() == Some(post) && r.get("state").ok() == Some("open"));
        if !open {
            continue;
        }
        let mut b = [f64::MAX, f64::MIN, f64::MAX, f64::MIN];
        for r in rows.iter().filter(|r| {
            r.get("thing").ok() == Some(post) && r.get("part").ok() == Some("gate pier")
        }) {
            let fp = things::Footprint::of_row(r)?;
            let e = fp.bbox(0.0);
            b = [
                b[0].min(e[0]),
                b[1].max(e[1]),
                b[2].min(e[2]),
                b[3].max(e[3]),
            ];
        }
        if b[0] < b[1] {
            out.push(b.map(|v| v * 32.0));
        }
    }
    Ok(out)
}

/// The Narrows' gateway open (`[passes] states`: "open: no block; the two leaves stand back
/// against the wall's inner face either side"): its shut block's row gives way to two leaves
/// as the West Pass's open leaves stand by their piers (128 by 8 units, square to the wall,
/// 36 units along it from a pier's middle towards the other, 83 units into the valley, from
/// the block's foot 128 units up). The rows, and each leaf's middle (units) and the wall's
/// yaw (degrees) for the dressing's leaves.
pub fn narrows_open_rows(
    rows: Vec<super::things::Row>,
) -> Result<(Vec<super::things::Row>, Vec<[f64; 2]>, f64)> {
    const POST: &str = "Narrows watch post";
    let piers: Vec<[f64; 2]> = rows
        .iter()
        .filter(|r| r.get("thing").ok() == Some(POST) && r.get("part").ok() == Some("gate pier"))
        .map(|r| Ok([r.num("cx")?, r.num("cy")?]))
        .collect::<Result<_>>()?;
    let k = rows
        .iter()
        .position(|r| {
            r.get("thing").ok() == Some(POST)
                && r.get("part").ok() == Some("gate; shut (its two leaves)")
        })
        .ok_or_else(|| anyhow!("boxes.csv has no shut gate at the Narrows"))?;
    if piers.len() != 2 {
        return Err(anyhow!("the Narrows' gateway has {} piers", piers.len()));
    }
    let shut = rows[k].clone();
    let yaw = shut.num("yaw")?;
    let (u, w) = {
        let r = yaw.to_radians();
        ([r.cos(), r.sin()], [-r.sin(), r.cos()])
    };
    let z0 = shut.num("z0")?;
    let mut leaves = Vec::new();
    let mut mids = Vec::new();
    for (p, q) in [(piers[0], piers[1]), (piers[1], piers[0])] {
        let dir = ((q[0] - p[0]) * u[0] + (q[1] - p[1]) * u[1]).signum();
        let c = [
            (p[0] + dir * 36.0 * u[0] + 83.0 * w[0]).round(),
            (p[1] + dir * 36.0 * u[1] + 83.0 * w[1]).round(),
        ];
        mids.push(c);
        leaves.push(
            shut.with("part", "gate leaf; open".into())
                .with("cx", format!("{}", c[0]))
                .with("cy", format!("{}", c[1]))
                .with("len", "128".into())
                .with("wid", "8".into())
                .with("yaw", format!("{:.2}", yaw + 90.0))
                .with("z1", format!("{}", z0 + 128.0))
                .with("state", "open".into()),
        );
    }
    let mut out = rows;
    out.splice(k..=k, leaves);
    Ok((out, mids, yaw))
}
