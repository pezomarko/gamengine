//! The six outer zones (study W8, its tables corrected by W13): High Moor, Old Forest, Lake
//! Country, Salt Marsh, River Mouth and Sea Cliffs round the City, the world's edge all round
//! them, the four ways out that are theirs and the City's other three gates. Their inputs are
//! `assets/land/six/`, the designer's corrected tables as they are: `params.toml` holds every
//! constant of W8's rules, the rest are tables the generator reads (docs/WORLD.md 17).
//!
//! The ground is the whole country's in every build that holds a zone of these: W8's rules
//! run at their places in W8's order (2.16) between the pair's (`ground.rs`) and the valley's
//! (`valley/ground.rs`), over the whole sheet. What a build opens (its zones in the land's
//! `ZONE` section, their places, what stands on them, their kinds, their water) is the zones it
//! names: Lake Country alone in the build `lake`, all six in the build `country`.

pub mod ground;
pub mod kinds;
pub mod things;
pub mod trees;
pub mod water;

#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow};

use super::geom::P;
use super::inputs::Colour;
use super::valley::{get, num, pt, pts};

/// A zone's air: its keys and their values.
pub type Air = Vec<(String, String)>;

/// The six zones by the plan's id, and their keys in the land (`ZONE`, `place.<key>.name`).
pub const ZONES: [(&str, &str); 6] = [
    ("hm", "high_moor"),
    ("of", "old_forest"),
    ("lc", "lake_country"),
    ("sm", "salt_marsh"),
    ("rm", "river_mouth"),
    ("sc", "sea_cliffs"),
];

/// A six zone's music (the orchestrator's decision of 2026-12-26): no piece of its own,
/// unless its `[air.<zone>]` names one ([`Six::music`]).
pub const MUSIC: &str = "none";
/// The round of a six zone's fights (the same decision), unless its `[air.<zone>]` names one.
pub const DANGER: &str = "danger-8 D2 A2 C2";

/// The six zones' inputs, and which of them the build opens.
pub struct Six {
    pub dir: PathBuf,
    pub params: toml::Table,
    /// Every colour the six zones wear (`palette.csv`).
    pub palette: Vec<Colour>,
    /// Each zone's sky, fog and light (`light.csv`, G3): its key and its air's keys.
    pub light: Vec<(String, Air)>,
    /// The zones the build opens, by the plan's id.
    pub open: Vec<String>,
}

impl Six {
    /// The six zones' inputs in `dir`; the build opens the zones `open` (the plan's ids).
    pub fn load(dir: &Path, open: &[&str]) -> Result<Six> {
        let read = |name: &str| {
            let path = dir.join(name);
            std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))
        };
        let params: toml::Table = read("params.toml")?
            .parse()
            .with_context(|| format!("parsing {}/params.toml", dir.display()))?;
        let palette = read("palette.csv")?
            .trim()
            .lines()
            .skip(1)
            .map(|row| {
                let c: Vec<&str> = row.splitn(5, ',').collect();
                let byte = |k: usize| {
                    c.get(k)
                        .and_then(|v| v.trim().parse::<u8>().ok())
                        .ok_or_else(|| anyhow!("the six zones' palette.csv: {row:?}"))
                };
                Ok(Colour {
                    key: c[0].trim().to_string(),
                    rgb: [byte(1)?, byte(2)?, byte(3)?],
                })
            })
            .collect::<Result<Vec<_>>>()?;
        let light = light(&read("light.csv")?)?;
        for z in open {
            if !ZONES.iter().any(|(id, _)| id == z) {
                return Err(anyhow!("the six zones have no zone {z}"));
            }
        }
        Ok(Six {
            dir: dir.to_path_buf(),
            params,
            palette,
            light,
            open: open.iter().map(|z| z.to_string()).collect(),
        })
    }

    /// Whether the build opens the zone `id` (the plan's).
    pub fn opens(&self, id: &str) -> bool {
        self.open.iter().any(|z| z == id)
    }

    /// A value of `params.toml` by its path; a key with a dot in it (`"road.east"`) is one
    /// step.
    pub fn param(&self, path: &[&str]) -> Result<&toml::Value> {
        let (first, rest) = path
            .split_first()
            .ok_or_else(|| anyhow!("an empty path into the six zones' params.toml"))?;
        self.params
            .get(*first)
            .and_then(|v| get(v, rest))
            .ok_or_else(|| anyhow!("the six zones' params.toml has no {}", path.join(".")))
    }

    pub fn f64(&self, path: &[&str]) -> Result<f64> {
        num(self.param(path)?)
            .ok_or_else(|| anyhow!("the six zones' {} is not a number", path.join(".")))
    }

    pub fn f64s(&self, path: &[&str]) -> Result<Vec<f64>> {
        self.param(path)?
            .as_array()
            .and_then(|a| a.iter().map(num).collect::<Option<Vec<f64>>>())
            .ok_or_else(|| anyhow!("the six zones' {} is not a list of numbers", path.join(".")))
    }

    pub fn str(&self, path: &[&str]) -> Result<&str> {
        self.param(path)?
            .as_str()
            .ok_or_else(|| anyhow!("the six zones' {} is not text", path.join(".")))
    }

    pub fn pt(&self, path: &[&str]) -> Result<P> {
        pt(self.param(path)?)
            .ok_or_else(|| anyhow!("the six zones' {} is not a point", path.join(".")))
    }

    pub fn pts(&self, path: &[&str]) -> Result<Vec<P>> {
        pts(self.param(path)?)
            .ok_or_else(|| anyhow!("the six zones' {} is not a list of points", path.join(".")))
    }

    pub fn list(&self, path: &[&str]) -> Result<&Vec<toml::Value>> {
        self.param(path)?
            .as_array()
            .ok_or_else(|| anyhow!("the six zones' {} is not a list", path.join(".")))
    }

    /// The air of an open zone (W8 4.9 to 9.9; G3's `light.csv`): the sky, the sun's
    /// colour, its strength and the dome's, the least light and the fog of its row, and the
    /// ambience of `[air.<key>]`.
    /// A six zone's `gm_music` and `gm_danger` (MUSIC.md 11): what `[air.<zone>]` of
    /// `params.toml` says of each, as the pair's zones and the valley say theirs in their
    /// tables (since 2026-12-26: a zone with a piece of its own names it there, MUSIC.md 17);
    /// a zone whose table has no such line has [`MUSIC`] and [`DANGER`].
    pub fn music(&self, key: &str) -> Result<(String, String)> {
        let said =
            |k: &str, or: &str| match self.params.get("air").and_then(|air| get(air, &[key, k])) {
                None => Ok(or.to_string()),
                Some(v) => v
                    .as_str()
                    .map(str::to_string)
                    .ok_or_else(|| anyhow!("the six zones' air.{key}.{k} is not text")),
            };
        Ok((said("gm_music", MUSIC)?, said("gm_danger", DANGER)?))
    }

    pub fn air(&self, key: &str) -> Result<Vec<(String, String)>> {
        let mut air = self
            .light
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, a)| a.clone())
            .ok_or_else(|| anyhow!("the six zones' light.csv has no row {key}"))?;
        air.push((
            "gm_ambience".to_string(),
            self.str(&["air", key, "gm_ambience"])?.to_string(),
        ));
        air.sort();
        Ok(air)
    }
}

/// The air's keys a row of `light.csv` gives a zone: those a zone's air carries in the land
/// (WORLD.md 2.4); the table's worked-out columns (the sun's bearing and height, which are the
/// bake's and the same in every row, the fog's tenth and half, what is lit) are read by people.
const LIGHT_KEYS: [&str; 11] = [
    "gm_sky_zenith",
    "gm_sky_horizon",
    "gm_sun_color",
    "_sunlight",
    "_sunlight_color",
    "_sunlight2",
    "_sunlight2_color",
    "light",
    "_minlight_color",
    "gm_fog_color",
    "gm_fog_density",
];

/// `light.csv`: a zone a row, its key first, the air's keys by the header.
fn light(text: &str) -> Result<Vec<(String, Air)>> {
    let mut rows = text.trim().lines();
    let head: Vec<&str> = rows
        .next()
        .ok_or_else(|| anyhow!("light.csv is empty"))?
        .split(',')
        .collect();
    let col = |k: &str| {
        head.iter()
            .position(|h| *h == k)
            .ok_or_else(|| anyhow!("light.csv has no column {k}"))
    };
    let cols: Vec<(String, usize)> = LIGHT_KEYS
        .iter()
        .map(|k| Ok((k.to_string(), col(k)?)))
        .collect::<Result<_>>()?;
    let zone = col("zone")?;
    let mut out = Vec::new();
    for row in rows {
        let c: Vec<&str> = row.split(',').collect();
        let key = c
            .get(zone)
            .ok_or_else(|| anyhow!("light.csv: {row:?}"))?
            .to_string();
        let air = cols
            .iter()
            .map(|(k, i)| {
                c.get(*i)
                    .map(|v| (k.clone(), v.trim().to_string()))
                    .ok_or_else(|| anyhow!("light.csv: {key} has no {k}"))
            })
            .collect::<Result<Vec<_>>>()?;
        out.push((key, air));
    }
    Ok(out)
}

/// The City's East, South and West Gates (W8 13) as the land's pieces, from their tables
/// (`east_gate.csv`, ...: the piece generator's form, read by its reader) and their maps built
/// from them (`maps/<name>.bsp`, `.lit`); a gate whose map is not built is left out.
pub fn gate_pieces(six: &Six, maps: &Path) -> Result<Vec<gm_land::land::PieceSource>> {
    let mut out = Vec::new();
    for name in ["east_gate", "south_gate", "west_gate"] {
        let path = six.dir.join(format!("{name}.csv"));
        let text = std::fs::read_to_string(&path)
            .with_context(|| format!("reading {}", path.display()))?;
        let t = crate::piece::Table::parse(&text)
            .with_context(|| format!("reading {}", path.display()))?;
        let bsp = maps.join(format!("{name}.bsp"));
        if !bsp.exists() {
            continue;
        }
        let lit = maps.join(format!("{name}.lit"));
        out.push(gm_land::land::PieceSource {
            name: t.name.clone(),
            offset: t.offset,
            mins: t.mins,
            maxs: t.maxs,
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
