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

pub mod ground;
pub mod kinds;
pub mod lines;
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
        })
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
}

/// The valley's zone's air (W10 6.1, `[zone]`): its ambience, music and danger, and W4 5.3's
/// sky, sun and fog for the valley, which `[zone] sky_and_light` gives in words.
pub fn air(v: &Valley) -> Result<Vec<(String, String)>> {
    let sky = v.str(&["zone", "sky_and_light"])?;
    for part in [
        "zenith 52 108 196",
        "horizon 214 222 226",
        "sun 255 240 210",
        "fog 0.000012 of 180 186 190",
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
        ("gm_fog_density".to_string(), "0.000012".to_string()),
        ("gm_fog_color".to_string(), "180 186 190".to_string()),
    ];
    for k in ["gm_ambience", "gm_music", "gm_danger"] {
        air.push((k.to_string(), v.str(&["zone", k])?.to_string()));
    }
    air.sort();
    Ok(air)
}
