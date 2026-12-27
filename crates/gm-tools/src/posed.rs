//! `gm-tools content pose` (LOOK.md 13.15): the eight bodies as the game has them, their own
//! meshes and pictures, in the resting pose or the kneel, from four sides on a line that is the
//! ground; or one after another through the way down. What is in the ground shows under the line.

use std::path::Path;

use anyhow::{Context, Result, anyhow, bail};
use glam::Vec3;
use gm_core::sim::anim;
use gm_model::clips::ClipSet;
use gm_model::hand::{self, HandShape, Hands};
use gm_model::manifest::Manifest;
use gm_model::raster::{self, ModelSoup, Soup, Window};
use gm_model::rest::{Fit, Ground};
use gm_model::stow::{self, Back, Bearer, Lay, Outline, Thing};
use gm_model::{Model, Pose, rig, skin_matrices};

/// The side of one body's cell, and the units it shows.
const CELL: (usize, usize) = (480, 384);
const SHOWN: f32 = 80.0;
/// The ground stands this high in the cell.
const UNDER: f32 = 8.0;

/// What is asked of `content pose`.
pub struct Asked<'a> {
    pub built: &'a Path,
    pub stance: &'a str,
    /// Keys of the bundle's looks; none: the eight bodies'.
    pub looks: &'a [String],
    /// How many moments of the way down, in place of the four sides.
    pub moments: Option<usize>,
    pub mirrored: bool,
    /// A prop on the back, by its key.
    pub back: Option<&'a str>,
    /// How far the ground falls ahead of the body, in degrees.
    pub slope: f32,
}

const BODIES: [&str; 8] = [
    "brute",
    "veteran",
    "striker",
    "huntress",
    "sorceress",
    "elder",
    "whelp",
    "thief",
];

/// The model's vertices as `Fit::of_mesh` reads them.
fn vertices(m: &Model) -> impl Iterator<Item = (Vec3, [u8; 4], [f32; 4])> + '_ {
    (0..m.vertices.len()).map(|i| {
        let v = &m.vertices[i];
        (m.position(i), v.joints, v.weights.map(|w| w as f32 / 255.0))
    })
}

fn load(built: &Path, file: &str) -> Result<Model> {
    let path = built.join(file);
    let bytes = std::fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
    Model::decode(&bytes).map_err(|e| anyhow!("{file}: {e}"))
}

/// The heights of a slope of `deg` degrees falling ahead, under a body's marks.
fn slope(fit: &Fit, mirrored: bool, deg: f32) -> Ground {
    let tan = deg.to_radians().tan();
    Ground {
        over: fit.marks(mirrored).map(|p| -p.x * tan),
        normal: Vec3::new(deg.to_radians().sin(), 0.0, deg.to_radians().cos()),
    }
}

/// The hands of a body at rest: the one it leans on flat, the other limp (`Rest::hands`).
fn on_ground(mirrored: bool) -> [HandShape; 2] {
    match mirrored {
        true => [HandShape::Relaxed, HandShape::Open],
        false => [HandShape::Open, HandShape::Relaxed],
    }
}

/// The picture: RGBA, its width and height.
pub fn sheet(asked: &Asked<'_>) -> Result<(u32, u32, Vec<u8>)> {
    let bytes = std::fs::read(asked.built.join("manifest.gmc"))?;
    let manifest = Manifest::decode(&bytes)?;
    let keys: Vec<&str> = if asked.looks.is_empty() {
        BODIES.to_vec()
    } else {
        asked.looks.iter().map(String::as_str).collect()
    };
    let prop = match asked.back {
        None => None,
        Some(key) => {
            let e = manifest.props.iter().find(|p| p.key == key);
            let e = e.with_context(|| format!("no prop `{key}`"))?;
            // (It lies as its row says, LOOK.md 6.7.)
            let clips = manifest.clips.as_ref().context("the bundle has no clips")?;
            let set = ClipSet::decode(&std::fs::read(asked.built.join(&clips.file))?)?;
            let lay = set.grip_of(key).map_or(Lay::SLUNG, |g| g.back);
            Some((load(asked.built, &e.file)?, lay))
        }
    };
    let prop = prop.as_ref().map(|(m, lay)| (m, *lay));
    let columns = asked.moments.unwrap_or(4);
    let (w, h) = (columns * CELL.0, keys.len() * CELL.1);
    let mut out = [58u8, 62, 70, 255].repeat(w * h);
    for (row, key) in keys.iter().enumerate() {
        // (By its look's key or its file's: the soldier's is the striker's.)
        let file = format!("avatars/{key}.gmm");
        let mut looks = manifest.avatars.iter();
        let entry = looks.find(|a| a.key == *key || a.file == file);
        let entry = entry.with_context(|| format!("no look `{key}` in the bundle"))?;
        let model = load(asked.built, &entry.file)?;
        let pivots = model.pivots.map(Vec3::from);
        let fit = Fit::of_model(&model);
        let hands = Hands::of_model(&model);
        let ground = slope(&fit, asked.mirrored, asked.slope);
        for column in 0..columns {
            let (u, side) = match asked.moments {
                Some(n) => (column as f32 / (n - 1).max(1) as f32, 1),
                None => (1.0, column),
            };
            let pose = match asked.stance {
                "sit" => {
                    let p = fit.resting(u, 0.0, 0.0, asked.mirrored, &ground);
                    let stands = gm_model::anim::pose(&gm_model::anim::AnimInput {
                        state: anim::IDLE,
                        hips_z: pivots[rig::bone::HIPS].z,
                        ..Default::default()
                    });
                    let p = stands.blend(&p, (u / 0.15).min(1.0));
                    hand::shaped(&hands, on_ground(asked.mirrored), p)
                }
                "kneel" => gm_model::anim::pose(&gm_model::anim::AnimInput {
                    state: anim::KNEEL,
                    hips_z: pivots[rig::bone::HIPS].z,
                    ..Default::default()
                }),
                other => bail!("no stance `{other}`: sit, kneel"),
            };
            if side == 0 {
                measured(key, &model, &pose);
            }
            let cell = Cell {
                x: column * CELL.0,
                y: row * CELL.1,
                width: w,
                side,
                fall: asked.slope.to_radians().tan(),
                ground,
                down: u,
            };
            draw(&mut out, &cell, &model, &pose, prop);
        }
    }
    Ok((w as u32, h as u32, out))
}

/// The lowest of each part of the body in its pose.
fn lowest(model: &Model, pose: &Pose) -> [f32; rig::BONES] {
    let skin = skin_matrices(&model.pivots.map(Vec3::from), model.bone_mask, pose);
    let mut low = [f32::MAX; rig::BONES];
    for (p, j, w) in vertices(model) {
        let b = (0..4).max_by(|a, b| w[*a].total_cmp(&w[*b])).unwrap_or(0);
        let z: f32 = (0..4)
            .map(|i| skin[j[i] as usize].transform_point3(p).z * w[i])
            .sum();
        // (A finger is of its hand.)
        let b = rig::body_bone(j[b] as usize);
        low[b] = low[b].min(z);
    }
    low
}

/// How far over the ground each part of the body is, printed.
fn measured(key: &str, model: &Model, pose: &Pose) {
    let line: Vec<String> = lowest(model, pose)
        .iter()
        .enumerate()
        .filter(|(_, z)| **z < 4.0)
        .map(|(b, z)| format!("{} {z:.1}", rig::NAMES[b]))
        .collect();
    println!("{key:<10} {}", line.join(", "));
}

struct Cell {
    x: usize,
    y: usize,
    width: usize,
    side: usize,
    fall: f32,
    ground: Ground,
    down: f32,
}

fn draw(out: &mut [u8], cell: &Cell, model: &Model, pose: &Pose, prop: Option<(&Model, Lay)>) {
    let pivots = model.pivots.map(Vec3::from);
    let skin = skin_matrices(&pivots, model.bone_mask, pose);
    let mut body = ModelSoup::new(model);
    let behind = skin[rig::bone::HIPS].transform_vector3(Vec3::NEG_X);
    for (i, (p, j, w)) in vertices(model).enumerate() {
        let normal = body.normals[i];
        let (mut at, mut n) = (Vec3::ZERO, Vec3::ZERO);
        for k in 0..4 {
            let m = &skin[j[k] as usize];
            at += m.transform_point3(p) * w[k];
            n += m.transform_vector3(normal) * w[k];
        }
        // (Its cloth lies along the ground, as the client's shader has it.)
        (body.positions[i], body.normals[i]) = (cell.ground.lain(at, behind), n);
    }
    // From before him, his right, behind him, his left; a little from above.
    let turn = [25.0f32, -90.0, 180.0, 90.0][cell.side].to_radians();
    let level = Vec3::new(turn.cos(), turn.sin(), 0.0);
    let right = Vec3::new(-turn.sin(), turn.cos(), 0.0);
    let window = Window {
        x0: -SHOWN * 0.5,
        x1: SHOWN * 0.5,
        z0: -UNDER,
        z1: SHOWN * CELL.1 as f32 / CELL.0 as f32 - UNDER,
        width: CELL.0,
        height: CELL.1,
    };
    let light = (level * 0.6 + Vec3::Z * 0.7 - right * 0.3).normalize();
    let view = |soup: &Soup<'_>, m: &Model| {
        let cut = m.cutout();
        raster::draw_axes(soup, right, Vec3::Z, level, light, window, &|u, v| {
            !cut || raster::sample(m, u, v)[3] >= 128
        })
    };
    let a = view(&body.soup(), model);
    let b = prop.map(|(prop, lay)| {
        let mut soup = ModelSoup::new(prop);
        let on = Bearer {
            pivots: &pivots,
            skin: &skin,
            backs: &[&Back::of_model(model)],
            ground: &cell.ground,
            down: cell.down,
        };
        let thing = Thing {
            lay,
            outline: &Outline::of_model(prop),
            left: false,
        };
        let [at, _] = stow::stations(&on, [Some(thing), None]);
        for p in &mut soup.positions {
            *p = at.transform_point3(*p);
        }
        for n in &mut soup.normals {
            *n = at.transform_vector3(*n);
        }
        (view(&soup.soup(), prop), prop)
    });
    for y in 0..CELL.1 {
        for x in 0..CELL.0 {
            let at = y * CELL.0 + x;
            let o = ((cell.y + y) * cell.width + cell.x + x) * 4;
            let nearer = b.as_ref().filter(|(b, _)| b.depth[at] > a.depth[at]);
            let (from, m, depth) = match nearer {
                Some((b, prop)) => (b.frag[at], *prop, b.depth[at]),
                None => (a.frag[at], model, a.depth[at]),
            };
            let across = window.x0 + (x as f32 + 0.5) * SHOWN / CELL.0 as f32;
            let z = window.z1 - (y as f32 + 0.5) * SHOWN / CELL.0 as f32;
            let floor = -(right.x * across) * cell.fall;
            if depth > f32::MIN {
                let [u, v, shade] = from;
                let c = raster::sample(m, u, v);
                let sunk = z < floor && cell.side != 0 && cell.side != 2;
                for k in 0..3 {
                    out[o + k] = (c[k] as f32 * shade * 1.25).min(255.0) as u8;
                }
                if sunk {
                    out[o] = 255;
                }
            } else if z < floor {
                out[o..o + 3].copy_from_slice(&[40, 42, 48]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bodies the game ships, each on its own mesh: the seat, the sole, the heel and the
    /// palm are on the ground in the resting pose, and neither limb goes under it.
    #[test]
    fn every_body_of_the_game_sits_on_the_ground() {
        let built = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/built/content");
        for key in BODIES {
            let model = load(&built, &format!("avatars/{key}.gmm")).unwrap();
            let fit = Fit::of_model(&model);
            let hands = Hands::of_model(&model);
            for mirrored in [false, true] {
                let pose = fit.resting(1.0, 0.0, 0.0, mirrored, &Ground::LEVEL);
                let pose = hand::shaped(&hands, on_ground(mirrored), pose);
                let low = lowest(&model, &pose);
                use rig::bone::*;
                let foot = |f: usize, t: usize| low[f].min(low[t]);
                for (what, z) in [
                    ("seat", low[THIGH_L].min(low[THIGH_R])),
                    ("left foot", foot(FOOT_L, TOE_L)),
                    ("right foot", foot(FOOT_R, TOE_R)),
                    ("hand", low[HAND_L].min(low[HAND_R])),
                ] {
                    // (The mirrored one is fitted to its other side's skin.)
                    // (And a thumb laid beside the palm is a little thicker than it.)
                    let give = match (mirrored, what) {
                        (true, _) => 0.9,
                        (_, "hand") => 0.5,
                        _ => 0.2,
                    };
                    assert!(
                        z.abs() < give,
                        "{key}, mirrored {mirrored}: its {what} at {z}"
                    );
                }
                for b in [FOREARM_L, FOREARM_R, SHIN_L, SHIN_R] {
                    assert!(low[b] > -0.9, "{key}: {} at {}", rig::NAMES[b], low[b]);
                }
            }
        }
    }
}
