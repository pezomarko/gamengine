//! `gm-tools land picture DIR --out FILE.png`: a plan of what a land's directory holds, drawn
//! from its files alone (docs/WORLD.md 15), so that a land can be looked at before anything
//! draws it: the ground in its kinds' colours shaded by the land's one sun (its zones' air),
//! the water where it stands over the ground, every solid from above in its paints (a roof's
//! planes shaded as the ground), the trees' crowns, the pieces' bounds and the places.
//! Over the tiles that touch the land's zones, at `scale` metres a pixel.

use std::path::Path;

use anyhow::{Context, Result, anyhow};
use glam::Vec3;
use gm_land::regions::zone_at;
use gm_land::{Ground, Roof, Solid};

use super::check::View;
use super::things::UNSEEN;

/// An image being drawn: `w` by `h` pixels, the south-west corner at `x0, y0` units, `px`
/// units a pixel, rows from the north.
struct Canvas {
    w: usize,
    h: usize,
    x0: f64,
    y0: f64,
    px: f64,
    rgb: Vec<u8>,
}

impl Canvas {
    /// The middle of pixel `(i, j)` in the land's frame, in units.
    fn at(&self, i: usize, j: usize) -> (f64, f64) {
        (
            self.x0 + (i as f64 + 0.5) * self.px,
            self.y0 + (self.h as f64 - j as f64 - 0.5) * self.px,
        )
    }

    fn put(&mut self, i: usize, j: usize, c: [u8; 3]) {
        let k = (j * self.w + i) * 3;
        self.rgb[k..k + 3].copy_from_slice(&c);
    }

    /// The pixels whose middles lie in a convex polygon (units, either turning), each with its
    /// middle.
    fn fill(&self, poly: &[[f64; 2]], mut f: impl FnMut(usize, usize, f64, f64)) {
        let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
        for p in poly {
            for a in 0..2 {
                lo[a] = lo[a].min(p[a]);
                hi[a] = hi[a].max(p[a]);
            }
        }
        let i0 = (((lo[0] - self.x0) / self.px).floor().max(0.0)) as usize;
        let i1 = (((hi[0] - self.x0) / self.px).ceil().max(0.0) as usize).min(self.w);
        let jn = |y: f64| self.h as f64 - (y - self.y0) / self.px;
        let j0 = (jn(hi[1]).floor().max(0.0)) as usize;
        let j1 = (jn(lo[1]).ceil().max(0.0) as usize).min(self.h);
        let n = poly.len();
        let sign = {
            let a: f64 = (0..n)
                .map(|k| {
                    let (p, q) = (poly[k], poly[(k + 1) % n]);
                    p[0] * q[1] - q[0] * p[1]
                })
                .sum();
            a.signum()
        };
        for j in j0..j1 {
            for i in i0..i1 {
                let (x, y) = self.at(i, j);
                let inside = (0..n).all(|k| {
                    let (p, q) = (poly[k], poly[(k + 1) % n]);
                    ((q[0] - p[0]) * (y - p[1]) - (q[1] - p[1]) * (x - p[0])) * sign >= 0.0
                });
                if inside {
                    f(i, j, x, y);
                }
            }
        }
    }
}

/// A colour lit as the reference's plan is: `0.42 + 0.72 max(0, n · sun)`.
fn lit(c: [u8; 3], n: Vec3, sun: Vec3) -> [u8; 3] {
    let k = 0.42 + 0.72 * n.dot(sun).max(0.0);
    c.map(|v| (f32::from(v) * k).round().clamp(0.0, 255.0) as u8)
}

/// The direction to the sun from a zone's `_sunlight_mangle` (the way its light goes: yaw,
/// pitch).
fn sun_of(view: &View) -> Vec3 {
    let mangle = view
        .manifest
        .zones
        .iter()
        .flat_map(|z| z.air.iter())
        .find(|(k, _)| k == "_sunlight_mangle")
        .map(|(_, v)| v.clone())
        .unwrap_or_else(|| "20 -38 0".into());
    let v: Vec<f32> = mangle
        .split_whitespace()
        .filter_map(|t| t.parse().ok())
        .collect();
    let (yaw, pitch) = (v[0].to_radians(), v[1].to_radians());
    -Vec3::new(
        pitch.cos() * yaw.cos(),
        pitch.cos() * yaw.sin(),
        pitch.sin(),
    )
}

/// A solid's corners in units of the land's frame.
fn corners(s: &Solid) -> Vec<[f64; 2]> {
    s.corners
        .iter()
        .map(|c| {
            [
                f64::from(s.at[0]) + f64::from(c[0]) / 4.0,
                f64::from(s.at[1]) + f64::from(c[1]) / 4.0,
            ]
        })
        .collect()
}

/// The up-facing normal of a roof's plane over `(x, y)`: a gable's on the pixel's side of
/// the ridge, a pyramid's on the face over it; level for a flat top.
fn roof_normal(s: &Solid, c: &[[f64; 2]], x: f64, y: f64) -> Vec3 {
    let top = f64::from(s.top) / 4.0;
    let plane = |a: [f64; 3], b: [f64; 3], d: [f64; 3]| {
        let u = Vec3::new(
            (b[0] - a[0]) as f32,
            (b[1] - a[1]) as f32,
            (b[2] - a[2]) as f32,
        );
        let v = Vec3::new(
            (d[0] - a[0]) as f32,
            (d[1] - a[1]) as f32,
            (d[2] - a[2]) as f32,
        );
        let n = u.cross(v).normalize();
        if n.z < 0.0 { -n } else { n }
    };
    match s.roof {
        Roof::Flat => Vec3::Z,
        Roof::Gable { eaves, rise } => {
            let k = usize::from(eaves);
            let (e0, e1) = (c[k % 4], c[(k + 1) % 4]);
            let (f0, f1) = (c[(k + 2) % 4], c[(k + 3) % 4]);
            let r = top + f64::from(rise) / 4.0;
            let ra = [(e1[0] + f0[0]) / 2.0, (e1[1] + f0[1]) / 2.0, r];
            let rb = [(f1[0] + e0[0]) / 2.0, (f1[1] + e0[1]) / 2.0, r];
            // Which side of the ridge the pixel is on: the eaves' side 0 or 2.
            let side = (rb[0] - ra[0]) * (y - ra[1]) - (rb[1] - ra[1]) * (x - ra[0]);
            let ref0 = (rb[0] - ra[0]) * (e0[1] - ra[1]) - (rb[1] - ra[1]) * (e0[0] - ra[0]);
            if side * ref0 >= 0.0 {
                plane([e0[0], e0[1], top], [e1[0], e1[1], top], ra)
            } else {
                plane([f0[0], f0[1], top], [f1[0], f1[1], top], rb)
            }
        }
        Roof::Apex { at, rise } => {
            let apex = [
                f64::from(s.at[0]) + f64::from(at[0]) / 4.0,
                f64::from(s.at[1]) + f64::from(at[1]) / 4.0,
                top + f64::from(rise) / 4.0,
            ];
            let n = c.len();
            for k in 0..n {
                let (a, b) = (c[k], c[(k + 1) % n]);
                let in_tri = [(a, b), (b, [apex[0], apex[1]]), ([apex[0], apex[1]], a)]
                    .iter()
                    .all(|(p, q)| (q[0] - p[0]) * (y - p[1]) - (q[1] - p[1]) * (x - p[0]) >= 0.0);
                if in_tri {
                    return plane([a[0], a[1], top], [b[0], b[1], top], apex);
                }
            }
            Vec3::Z
        }
    }
}

/// Draw the land in `view` at `scale` metres a pixel, over the tiles `window` names (first
/// and last column, first and last row) or, without it, those that touch its zones.
pub fn draw(view: &View, scale: f64, window: Option<[i32; 4]>) -> Result<image::RgbImage> {
    let ground = Ground::new(view.tiles.iter().map(|(t, _, _)| t.clone()).collect())?;
    let side = f64::from(view.manifest.side);
    // The tiles that touch a zone (a node every 16 m in one), and their bounds.
    let zones = &view.manifest.zones;
    let touching: Vec<[i32; 2]> = view
        .tiles
        .iter()
        .filter(|(t, _, _)| {
            let [cx, cy] = t.corner();
            let step = (t.spacing() * 4) as usize;
            (0..=t.side() as i64).step_by(step).any(|b| {
                (0..=t.side() as i64)
                    .step_by(step)
                    .any(|a| zone_at(zones, (cx + a) as f32, (cy + b) as f32).is_some())
            })
        })
        .map(|(t, _, _)| t.at())
        .collect();
    if touching.is_empty() {
        return Err(anyhow!("no tile of the land touches a zone"));
    }
    let [c0, c1, r0, r1] = window.map(|w| [w[0], w[1] + 1, w[2], w[3] + 1]).unwrap_or([
        touching.iter().map(|a| a[0]).min().unwrap_or(0),
        touching.iter().map(|a| a[0]).max().unwrap_or(0) + 1,
        touching.iter().map(|a| a[1]).min().unwrap_or(0),
        touching.iter().map(|a| a[1]).max().unwrap_or(0) + 1,
    ]);
    let px = scale * 32.0;
    let (w, h) = (
        (f64::from(c1 - c0) * side / px).round() as usize,
        (f64::from(r1 - r0) * side / px).round() as usize,
    );
    let mut cv = Canvas {
        w,
        h,
        x0: f64::from(c0) * side,
        y0: f64::from(r0) * side,
        px,
        rgb: vec![0; w * h * 3],
    };
    let palette: Vec<[u8; 3]> = view.manifest.palette.iter().map(|p| p.rgb).collect();
    let paint = |key: &str| {
        view.manifest
            .palette
            .iter()
            .find(|p| p.key == key)
            .map(|p| p.rgb)
            .unwrap_or([255, 0, 255])
    };
    let unseen = view
        .manifest
        .palette
        .iter()
        .position(|p| p.key == UNSEEN)
        .map(|k| k as u8);
    let sun = sun_of(view);
    let tiles: std::collections::BTreeMap<[i32; 2], usize> = view
        .tiles
        .iter()
        .enumerate()
        .map(|(k, (t, _, _))| (t.at(), k))
        .collect();
    // The ground and the water: the highest body whose outline holds a pixel, found from each
    // outline's crossings of the pixel's row.
    let waters = &view.manifest.waters;
    let sea = paint("bo_sea");
    let fresh = paint("bo_water");
    let outlines: Vec<Vec<[f64; 2]>> = waters
        .iter()
        .map(|wa| {
            wa.outline
                .iter()
                .map(|p| [f64::from(p[0]), f64::from(p[1])])
                .collect()
        })
        .collect();
    for j in 0..h {
        let (_, y) = cv.at(0, j);
        let rows: Vec<Vec<f64>> = outlines
            .iter()
            .map(|o| super::geom::crossings(o, y))
            .collect();
        for i in 0..w {
            let (x, y) = cv.at(i, j);
            let at = [(x / side).floor() as i32, (y / side).floor() as i32];
            let Some(&k) = tiles.get(&at) else { continue };
            let (t, d, _) = &view.tiles[k];
            let [tx, ty] = t.corner();
            let s = f64::from(t.spacing());
            let last = t.cells() - 1;
            let ci = (((x - tx as f64) / s) as u32).min(last);
            let cj = (((y - ty as f64) / s) as u32).min(last);
            let (fx, fy) = (
                (x - tx as f64) / s - f64::from(ci),
                (y - ty as f64) / s - f64::from(cj),
            );
            let kind = d
                .kinds
                .get((cj * t.cells() + ci) as usize)
                .and_then(|&k| palette.get(usize::from(k)))
                .copied()
                .unwrap_or([255, 0, 255]);
            let n = t.normal(ci, cj, fx < fy);
            let mut c = lit(kind, n, sun);
            let over = rows
                .iter()
                .enumerate()
                .filter(|(_, xs)| xs.partition_point(|&v| v < x) % 2 == 1)
                .map(|(k, _)| k)
                .max_by_key(|&k| waters[k].level);
            if let (Some(height), Some(k)) = (ground.height_at(x as f32, y as f32), over)
                && waters[k].level_units() > height
            {
                c = if waters[k].key == "sea" { sea } else { fresh };
            }
            cv.put(i, j, c);
        }
    }
    // The solids from above, the lower first.
    let mut solids: Vec<(Solid, gm_land::file::Look)> = Vec::new();
    for (_, d, _) in &view.tiles {
        for (k, s) in d.solids.iter().enumerate() {
            let look = d.looks.get(k).copied().unwrap_or_default();
            if Some(look.walls) == unseen {
                continue;
            }
            solids.push((s.clone(), look));
        }
    }
    solids.sort_by(|a, b| a.0.cmp(&b.0));
    solids.dedup_by(|a, b| a.0 == b.0);
    solids.sort_by_key(|(s, _)| {
        let rise = match s.roof {
            Roof::Flat => 0,
            Roof::Gable { rise, .. } | Roof::Apex { rise, .. } => rise,
        };
        i64::from(s.at[2]) * 4 + i64::from(s.top) + i64::from(rise)
    });
    for (s, look) in &solids {
        let c = corners(s);
        let walls = palette
            .get(usize::from(look.walls))
            .copied()
            .unwrap_or([255, 0, 255]);
        let roof = palette
            .get(usize::from(look.roof))
            .copied()
            .unwrap_or(walls);
        let mut todo = Vec::new();
        cv.fill(&c, |i, j, x, y| {
            let n = roof_normal(s, &c, x, y);
            let colour = if s.roof == Roof::Flat { walls } else { roof };
            todo.push((i, j, lit(colour, n, sun)));
        });
        for (i, j, col) in todo {
            cv.put(i, j, col);
        }
    }
    // The trees' crowns: 2.5 m across a pine's, 3 m a broadleaf's (W5 6.3), as dots.
    let pines = paint("bo_pines");
    let canopy = paint("bo_canopy");
    for (_, d, _) in &view.tiles {
        for inst in &d.instances {
            let (x, y) = (f64::from(inst.at[0]) / 4.0, f64::from(inst.at[1]) / 4.0);
            let (r, c) = if inst.model == 0 {
                (80.0, pines)
            } else {
                (96.0, canopy)
            };
            let ring: Vec<[f64; 2]> = (0..8)
                .map(|k| {
                    let a = f64::from(k) * std::f64::consts::TAU / 8.0;
                    [x + r * a.cos(), y + r * a.sin()]
                })
                .collect();
            let mut todo = Vec::new();
            cv.fill(&ring, |i, j, _, _| todo.push((i, j)));
            if todo.is_empty() {
                let i = ((x - cv.x0) / cv.px) as usize;
                let j = (cv.h as f64 - (y - cv.y0) / cv.px) as usize;
                if i < cv.w && j < cv.h {
                    todo.push((i, j));
                }
            }
            for (i, j) in todo {
                cv.put(i, j, lit(c, Vec3::Z, sun));
            }
        }
    }
    // The pieces' bounds, and the places: spawns red, signs and posts yellow, goals white.
    for p in &view.pieces {
        let (lo, hi) = p.bounds();
        let (lo, hi) = (
            [f64::from(lo[0]), f64::from(lo[1])],
            [f64::from(hi[0]), f64::from(hi[1])],
        );
        let outline = [
            [lo[0], lo[1]],
            [hi[0], lo[1]],
            [hi[0], hi[1]],
            [lo[0], hi[1]],
        ];
        let mut todo = Vec::new();
        cv.fill(&outline, |i, j, x, y| {
            let edge = (x - lo[0]).min(hi[0] - x).min(y - lo[1]).min(hi[1] - y) < cv.px * 1.5;
            todo.push((i, j, edge));
        });
        let stone = paint("bo_curtain");
        for (i, j, edge) in todo {
            cv.put(
                i,
                j,
                if edge {
                    [20, 20, 24]
                } else {
                    lit(stone, Vec3::Z, sun)
                },
            );
        }
    }
    for e in &view.places {
        let colour = match (e.classname(), e.get("model")) {
            ("gm_spawn" | "info_player_start", _) => [220, 30, 30],
            ("gm_sign", _) | ("gm_prop", Some("sign_post")) => [250, 220, 40],
            ("gm_goal", _) => [255, 255, 255],
            _ => continue,
        };
        let Some(o) = e.origin() else { continue };
        let (x, y) = (f64::from(o.x), f64::from(o.y));
        let r = (cv.px * 1.6).max(40.0);
        let square = [
            [x - r, y - r],
            [x + r, y - r],
            [x + r, y + r],
            [x - r, y + r],
        ];
        let mut todo = Vec::new();
        cv.fill(&square, |i, j, _, _| todo.push((i, j)));
        for (i, j) in todo {
            cv.put(i, j, colour);
        }
    }
    image::RgbImage::from_raw(cv.w as u32, cv.h as u32, cv.rgb)
        .ok_or_else(|| anyhow!("the picture's pixels do not fill it"))
}

/// `gm-tools land picture DIR --out FILE.png`.
pub fn run(dir: &Path, out: &Path, scale: f64, window: Option<[i32; 4]>) -> Result<()> {
    let t0 = std::time::Instant::now();
    let view = View::open(dir).with_context(|| format!("reading the land in {}", dir.display()))?;
    let img = draw(&view, scale, window)?;
    if let Some(parent) = out.parent() {
        std::fs::create_dir_all(parent)?;
    }
    img.save(out)
        .with_context(|| format!("writing {}", out.display()))?;
    println!(
        "land picture: {} by {} pixels at {scale} m a pixel into {}, {:.1} s",
        img.width(),
        img.height(),
        out.display(),
        t0.elapsed().as_secs_f64()
    );
    Ok(())
}
