//! The fixtures' models (CONTENT.md 14.8): the bodies, the moving parts and the loose things a
//! door, a chest and a key are drawn with. `fixtures build` ingests the `.glb` files of
//! `assets/fixtures/src` (made by `scripts/art/fixtures.py`) as scenery is ingested, each a
//! rigid model of its own, into `world/fixtures/<key>.gmm` (and `.etc.gmm`), and writes what it
//! measured into their table, `assets/fixtures/models.toml`; `fixtures check` proves the table:
//! that a part's origin is on its hinge and that everything lies as a turn about it needs;
//! `fixtures look` draws a body with its parts turned.
//!
//! The scenery's table and its tool are another's (`scenery.rs`): only what is the same for any
//! rigid model is taken from there.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow, bail};
use clap::Subcommand;
use glam::{Mat3, Vec3};
use gm_ingest::scenery::{Bounds, Class, bounds, ingest_scenery};
use gm_model::Model;
use gm_model::raster::{self, ModelSoup, Soup, Window};
use serde::Deserialize;

use crate::scenery::{Measured, rewrite, valid_key};

/// The directory of the built files under `world/`.
pub const DIR: &str = "fixtures";
/// How far a named point may lie from its model's bounds.
const POINT_SLACK: f32 = 4.0;
/// What quantisation may move a vertex by, with room.
const EPS: f32 = 0.05;
/// How far a leaf's two faces may differ.
const FACES: f32 = 1.0;

#[derive(Subcommand)]
pub enum FixturesCmd {
    /// Ingest every model into <out>/fixtures and write the table's measured columns.
    Build {
        #[arg(long, default_value = "assets/fixtures")]
        dir: PathBuf,
        #[arg(long, default_value = "assets/built/content/world")]
        out: PathBuf,
    },
    /// Prove the table: every row has its model and every model its row, each is inside its
    /// class, lies about its hinge as it must, and is credited. With `--built`, also compare
    /// the committed files with what the sources build, byte for byte.
    Check {
        #[arg(long, default_value = "assets/fixtures")]
        dir: PathBuf,
        #[arg(long)]
        built: Option<PathBuf>,
        #[arg(long, default_value = "assets/content/LICENSES.md")]
        licenses: PathBuf,
        /// Where the pictures and shapes the models are painted from are listed.
        #[arg(long, default_value = "scripts/art/fixtures/pictures.toml")]
        pictures: PathBuf,
        #[arg(long, default_value = "assets/textures/textures.toml")]
        tiles: PathBuf,
    },
    /// A body with its parts turned to each angle (or slid that many units), a part or a
    /// thing alone, from three sides, as a PNG.
    Look {
        key: String,
        #[arg(long, default_value = "assets/fixtures")]
        dir: PathBuf,
        #[arg(long, value_delimiter = ',', default_value = "0,45,105")]
        angle: Vec<f32>,
        #[arg(long)]
        out: PathBuf,
    },
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Axis {
    X,
    Y,
    Z,
}

impl Axis {
    fn unit(self) -> Vec3 {
        match self {
            Axis::X => Vec3::X,
            Axis::Y => Vec3::Y,
            Axis::Z => Vec3::Z,
        }
    }
}

/// A place on a model that a scene aims at, in the model's space.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Point {
    pub at: [f32; 3],
    /// The way out of the surface there: where a key comes from.
    pub out: [f32; 3],
}

/// A model of `assets/fixtures/models.toml`.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Row {
    #[serde(skip)]
    pub key: String,
    /// `paint:`, `shape:` (scripts/art/fixtures/pictures.toml) or `tile:` (assets/textures).
    pub source: Vec<String>,
    pub licence: String,
    /// The body a part belongs to, and where the part's origin sits in it, shut.
    pub of: Option<String>,
    pub at: Option<[f32; 3]>,
    /// The axis of its own a part turns about: opening is clockwise seen from its positive
    /// end, looking back at the origin.
    pub hinge: Option<Axis>,
    /// The axis a part slides along, towards its positive end.
    pub slide: Option<Axis>,
    /// How many degrees a part can turn before it meets its own body.
    pub swing: Option<f32>,
    #[serde(default)]
    pub points: BTreeMap<String, Point>,
    // The measured columns: `fixtures build` writes them, `fixtures check` compares them.
    pub triangles: u32,
    pub texture: u16,
    pub bytes: u32,
    pub etc_bytes: u32,
    pub mins: [i32; 3],
    pub maxs: [i32; 3],
}

impl Row {
    fn measured(&self) -> Measured {
        Measured {
            triangles: self.triangles,
            texture: self.texture,
            bytes: self.bytes,
            etc_bytes: self.etc_bytes,
            cutout: false,
            mins: self.mins,
            maxs: self.maxs,
        }
    }

    fn moves(&self) -> bool {
        self.hinge.is_some() || self.slide.is_some()
    }
}

pub fn parse(text: &str) -> Result<Vec<Row>> {
    let doc: toml::Table = text.parse()?;
    doc.into_iter()
        .map(|(key, value)| {
            let mut row: Row = value.try_into().with_context(|| format!("[{key}]"))?;
            row.key = key;
            Ok(row)
        })
        .collect()
}

pub fn load(dir: &Path) -> Result<Vec<Row>> {
    let path = dir.join("models.toml");
    let text =
        std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    parse(&text).with_context(|| format!("parsing {}", path.display()))
}

/// The table's keys (`key_*`), each with its model: what the HUD's pictures of them are
/// baked from. None where there is no table (a test's content).
pub fn keys(dir: &Path) -> Result<Vec<(String, Model)>> {
    if !dir.join("models.toml").is_file() {
        return Ok(Vec::new());
    }
    let mut rows = load(dir)?;
    rows.retain(|r| r.key.starts_with("key_"));
    let built = ingest(dir, &rows)?;
    let keys = rows.into_iter().map(|r| r.key);
    Ok(keys.zip(built.into_iter().map(|b| b.model)).collect())
}

struct Built {
    gmm: Vec<u8>,
    etc: Option<Vec<u8>>,
    model: Model,
    measured: Measured,
}

fn measure(model: &Model, gmm: &[u8], etc: Option<&[u8]>) -> Measured {
    let b = bounds(model);
    Measured {
        triangles: model.triangles() as u32,
        texture: model.tex_w,
        bytes: gmm.len() as u32,
        etc_bytes: etc.map_or(0, |e| e.len() as u32),
        cutout: model.cutout(),
        // Rounded outward, less what quantisation adds.
        mins: b.min.map(|v| (v + 0.01).floor() as i32),
        maxs: b.max.map(|v| (v - 0.01).ceil() as i32),
    }
}

/// Every row's file as the game reads it, in the rows' order.
fn ingest(dir: &Path, rows: &[Row]) -> Result<Vec<Built>> {
    let mut problems = Vec::new();
    let mut out = Vec::new();
    for row in rows {
        let path = dir.join("src").join(format!("{}.glb", row.key));
        let Ok(bytes) = std::fs::read(&path) else {
            problems.push(format!("{}: {} does not exist", row.key, path.display()));
            continue;
        };
        // Never a hero: the ordinary scenery class is a fixture's.
        let (report, ingested) = ingest_scenery(&bytes, Class { hero: false });
        match ingested {
            Some(i) if report.ok => out.push(Built {
                measured: measure(&i.model, &i.gmm, i.etc.as_deref()),
                gmm: i.gmm,
                etc: i.etc,
                model: i.model,
            }),
            _ => problems.extend(
                report
                    .violations
                    .iter()
                    .map(|v| format!("{}: {v}", row.key)),
            ),
        }
    }
    told(&problems, "missing or refused")?;
    Ok(out)
}

fn told(problems: &[String], what: &str) -> Result<()> {
    for p in problems {
        eprintln!("fixtures: {p}");
    }
    if !problems.is_empty() {
        bail!("{} problem(s): {what}", problems.len());
    }
    Ok(())
}

fn files<'a>(rows: &[Row], built: &'a [Built]) -> BTreeMap<String, &'a [u8]> {
    let mut files = BTreeMap::new();
    for (row, b) in rows.iter().zip(built) {
        files.insert(format!("{}.gmm", row.key), &b.gmm[..]);
        if let Some(etc) = &b.etc {
            files.insert(format!("{}.etc.gmm", row.key), &etc[..]);
        }
    }
    files
}

/// The names of the files of a directory; none when there is no such directory.
fn names(dir: &Path) -> Result<BTreeSet<String>> {
    if !dir.is_dir() {
        return Ok(BTreeSet::new());
    }
    std::fs::read_dir(dir)
        .with_context(|| dir.display().to_string())?
        .map(|e| Ok(e?.file_name().to_string_lossy().into_owned()))
        .collect()
}

fn write(files: &BTreeMap<String, &[u8]>, dir: &Path) -> Result<()> {
    std::fs::create_dir_all(dir)?;
    // The directory is the build's: what is no longer made goes.
    for name in names(dir)? {
        if !files.contains_key(&name) {
            std::fs::remove_file(dir.join(name))?;
        }
    }
    for (name, bytes) in files {
        std::fs::write(dir.join(name), bytes)
            .with_context(|| format!("writing {}", dir.join(name).display()))?;
    }
    Ok(())
}

fn compare(files: &BTreeMap<String, &[u8]>, dir: &Path) -> Result<Vec<String>> {
    let mut wrong = Vec::new();
    for (name, bytes) in files {
        match std::fs::read(dir.join(name)) {
            Ok(theirs) if theirs == *bytes => {}
            Ok(_) => wrong.push(format!("{DIR}/{name}: differs from what the sources build")),
            Err(_) => wrong.push(format!("{DIR}/{name}: missing")),
        }
    }
    for name in names(dir)? {
        if !files.contains_key(&name) {
            wrong.push(format!("{DIR}/{name}: not made by the sources"));
        }
    }
    Ok(wrong)
}

/// What the table says of itself, without a model: keys, bodies and their parts, the hinge's
/// columns, the points' directions.
fn check_rows(rows: &[Row]) -> Vec<String> {
    let mut p = Vec::new();
    for row in rows {
        let key = &row.key;
        if !valid_key(key) {
            p.push(format!(
                "`{key}`: a key is lower-case letters, digits and `_`, at most 32"
            ));
        }
        if row.source.is_empty() {
            p.push(format!("{key}: no source"));
        }
        match (&row.of, row.at) {
            (Some(body), Some(_)) => match rows.iter().find(|r| &r.key == body) {
                None => p.push(format!("{key}: its body `{body}` has no row")),
                Some(b) if b.of.is_some() || b.moves() => {
                    p.push(format!("{key}: `{body}` moves itself; a body does not"));
                }
                Some(_) if !row.moves() => {
                    p.push(format!(
                        "{key}: a part of `{body}` with no `hinge` or `slide`"
                    ));
                }
                Some(_) => {}
            },
            (None, None) => {}
            _ => p.push(format!(
                "{key}: `of` and `at` go together: whose part, and where"
            )),
        }
        if row.hinge.is_some() && row.slide.is_some() {
            p.push(format!("{key}: a part turns or slides, not both"));
        }
        if row.hinge == Some(Axis::X) {
            p.push(format!(
                "{key}: a hinge is `y` (a lid) or `z` (a leaf); nothing is hung on `x` yet"
            ));
        }
        match row.swing {
            Some(s) if row.hinge.is_none() || !(0.0..=180.0).contains(&s) => p.push(format!(
                "{key}: `swing = {s}` is the degrees a hinged part can turn, 0 to 180"
            )),
            None if row.hinge.is_some() => {
                p.push(format!("{key}: a hinged part says how far it can `swing`"));
            }
            _ => {}
        }
        for (name, point) in &row.points {
            if (Vec3::from(point.out).length() - 1.0).abs() > 1e-3 {
                p.push(format!(
                    "{key}: `{name}`: `out` is a direction, of length 1"
                ));
            }
        }
    }
    p
}

/// How a model lies in its own space: what makes the turn about its hinge a door's or a lid's.
fn check_model(row: &Row, model: &Model, body: Option<Bounds>) -> Vec<String> {
    let (key, b) = (&row.key, bounds(model));
    let mut p = Vec::new();
    if model.cutout() {
        p.push(format!(
            "{key}: a cutout has no ETC2 file; a fixture is opaque"
        ));
    }
    let stands = !row.moves() && !row.points.contains_key("tip");
    if stands && b.min[2].abs() > EPS {
        p.push(format!(
            "{key}: a body stands on the floor, z = 0; its lowest point is at {:.2}",
            b.min[2]
        ));
    }
    match row.hinge {
        Some(Axis::Y) if b.min[2].abs() > EPS || b.min[0] < -EPS => p.push(format!(
            "{key}: a lid's hinge is its outer back edge on the rim: nothing at x < 0 or z < 0, its lowest at z = 0 (its corner is at x {:.2}, z {:.2})",
            b.min[0], b.min[2]
        )),
        Some(Axis::Z) => {
            let half = -b.min[1];
            if half <= 0.0 || b.min[0] < -half - EPS || b.max[0] > half + EPS || b.min[2] < -EPS {
                p.push(format!(
                    "{key}: a leaf hangs on a round post of half its thickness: |x| within {half:.2} (it is {:.2} to {:.2}), z from 0 ({:.2})",
                    b.min[0], b.max[0], b.min[2]
                ));
            }
            if let Some(v) = odd_faced(model) {
                p.push(format!(
                    "{key}: its two faces differ by more than {FACES} unit at {v:.1}: turned half round it is no pair's other leaf"
                ));
            }
        }
        _ => {}
    }
    if let (Some(at), Some(body)) = (row.at, body) {
        let inside = |k: usize| (body.min[k] - EPS..=body.max[k] + EPS).contains(&at[k]);
        if !(0..3).all(inside) {
            p.push(format!(
                "{key}: `at` {at:?} is outside its body ({:?} to {:?})",
                body.min, body.max
            ));
        }
    }
    for (name, point) in &row.points {
        let near =
            |k: usize| (b.min[k] - POINT_SLACK..=b.max[k] + POINT_SLACK).contains(&point.at[k]);
        if !(0..3).all(near) {
            p.push(format!(
                "{key}: `{name}` at {:?} is not on it ({:?} to {:?})",
                point.at, b.min, b.max
            ));
        }
    }
    p
}

/// A corner of one face of a leaf that the other face has nothing like.
fn odd_faced(model: &Model) -> Option<Vec3> {
    let all: Vec<Vec3> = (0..model.vertices.len())
        .map(|i| model.position(i))
        .collect();
    all.iter().copied().find(|v| {
        let there = *v * Vec3::new(-1.0, 1.0, 1.0);
        !all.iter()
            .any(|w| (*w - there).abs().max_element() <= FACES)
    })
}

/// Every source is listed where its kind is, and the row's licence is that source's.
fn check_sources(
    rows: &[Row],
    pictures: &Path,
    tiles: &Path,
    credits: &str,
) -> Result<Vec<String>> {
    #[derive(Deserialize)]
    struct Named {
        key: String,
    }
    #[derive(Deserialize)]
    struct Pictures {
        picture: Vec<Named>,
        shape: Vec<Named>,
    }
    #[derive(Deserialize)]
    struct Tile {
        name: String,
        licence: String,
    }
    #[derive(Deserialize)]
    struct Tiles {
        tile: Vec<Tile>,
    }
    let read = |path: &Path| {
        std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))
    };
    let ours: Pictures =
        toml::from_str(&read(pictures)?).with_context(|| pictures.display().to_string())?;
    let tiles: Tiles =
        toml::from_str(&read(tiles)?).with_context(|| tiles.display().to_string())?;
    const OUR_LICENCE: &str = "CC-BY-SA-4.0";
    let mut p = Vec::new();
    for row in rows {
        for s in &row.source {
            let listed = |all: &[Named], name: &str| {
                all.iter().any(|n| n.key == name).then_some(OUR_LICENCE)
            };
            let licence = match s.split_once(':') {
                Some(("paint", name)) => listed(&ours.picture, name),
                Some(("shape", name)) => listed(&ours.shape, name),
                Some(("tile", name)) => tiles
                    .tile
                    .iter()
                    .find(|t| t.name == name)
                    .map(|t| t.licence.as_str()),
                _ => None,
            };
            match licence {
                None => p.push(format!(
                    "{}: source `{s}` is no `paint:`, `shape:` or `tile:` that is listed",
                    row.key
                )),
                Some(l) if l != row.licence => p.push(format!(
                    "{}: licence `{}`, but `{s}` is {l}",
                    row.key, row.licence
                )),
                Some(_) => {}
            }
        }
        if !credits.contains(&format!("`{}.glb`", row.key)) {
            p.push(format!(
                "{}: `{}.glb` is not named in LICENSES.md",
                row.key, row.key
            ));
        }
    }
    Ok(p)
}

fn check(dir: &Path, rows: &[Row], built: &[Built]) -> Result<Vec<String>> {
    let mut p = check_rows(rows);
    for (row, b) in rows.iter().zip(built) {
        if row.measured() != b.measured {
            p.push(format!(
                "{}: the table says {:?}; the model is {:?} (run `gm-tools fixtures build`)",
                row.key,
                row.measured(),
                b.measured
            ));
        }
        let body = rows
            .iter()
            .zip(built)
            .find(|(r, _)| Some(&r.key) == row.of.as_ref())
            .map(|(_, b)| bounds(&b.model));
        p.extend(check_model(row, &b.model, body));
    }
    for name in names(&dir.join("src"))? {
        let key = name.strip_suffix(".glb").unwrap_or(&name);
        if !rows.iter().any(|r| r.key == key) {
            p.push(format!("src/{name}: no row in models.toml"));
        }
    }
    Ok(p)
}

fn summary(rows: &[Row]) -> String {
    let sum = |of: fn(&Row) -> u32| rows.iter().map(of).sum::<u32>();
    format!(
        "{} models, {} triangles; desktop {} bytes, phone {}",
        rows.len(),
        sum(|r| r.triangles),
        sum(|r| r.bytes),
        sum(|r| r.etc_bytes)
    )
}

pub fn run(cmd: FixturesCmd) -> Result<()> {
    match cmd {
        FixturesCmd::Build { dir, out } => {
            let rows = load(&dir)?;
            let built = ingest(&dir, &rows)?;
            write(&files(&rows, &built), &out.join(DIR))?;
            let path = dir.join("models.toml");
            let text = std::fs::read_to_string(&path)?;
            let measured = rows
                .iter()
                .zip(&built)
                .map(|(r, b)| (r.key.clone(), b.measured.clone()))
                .collect();
            let new = rewrite(&text, &measured);
            if new != text {
                std::fs::write(&path, &new)?;
                println!("fixtures: wrote the measured columns of {}", path.display());
            }
            let rows = load(&dir)?;
            println!("fixtures: {}", summary(&rows));
            Ok(())
        }
        FixturesCmd::Check {
            dir,
            built,
            licenses,
            pictures,
            tiles,
        } => {
            let rows = load(&dir)?;
            let models = ingest(&dir, &rows)?;
            let mut problems = check(&dir, &rows, &models)?;
            let credits = std::fs::read_to_string(&licenses)
                .with_context(|| format!("reading {}", licenses.display()))?;
            problems.extend(check_sources(&rows, &pictures, &tiles, &credits)?);
            if let Some(committed) = &built {
                problems.extend(compare(&files(&rows, &models), &committed.join(DIR))?);
            }
            told(&problems, "the fixtures' models are not proved")?;
            println!("fixtures: {}", summary(&rows));
            Ok(())
        }
        FixturesCmd::Look {
            key,
            dir,
            angle,
            out,
        } => {
            let rows = load(&dir)?;
            let shown: Vec<Row> = rows
                .into_iter()
                .filter(|r| r.key == key || r.of.as_ref() == Some(&key))
                .collect();
            if !shown.iter().any(|r| r.key == key) {
                return Err(anyhow!("no fixture model `{key}`"));
            }
            let built = ingest(&dir, &shown)?;
            let (w, h, rgba) = look(&shown, &built, &angle);
            std::fs::write(&out, gm_ingest::write::png(w, h, &rgba))
                .with_context(|| format!("writing {}", out.display()))?;
            println!(
                "fixtures: {key} at {angle:?}, {w} x {h} -> {}",
                out.display()
            );
            Ok(())
        }
    }
}

/// A part turned `much` degrees (or slid `much` units) from shut, in its body's space.
fn posed(row: &Row, model: &Model, much: f32) -> ModelSoup {
    let mut soup = ModelSoup::new(model);
    let turn = row.hinge.map_or(Mat3::IDENTITY, |axis| {
        Mat3::from_axis_angle(axis.unit(), -much.to_radians())
    });
    let by = Vec3::from(row.at.unwrap_or_default())
        + row.slide.map_or(Vec3::ZERO, |axis| axis.unit() * much);
    for p in &mut soup.positions {
        *p = turn * *p + by;
    }
    for n in &mut soup.normals {
        *n = turn * *n;
    }
    soup
}

/// A row of pictures an angle: from its front left, from its front, from behind on its right.
fn look(rows: &[Row], built: &[Built], angles: &[f32]) -> (u32, u32, Vec<u8>) {
    const SIDE: usize = 480;
    const GAP: usize = 8;
    const VIEWS: [(f32, f32); 3] = [(35.0, 24.0), (0.0, 8.0), (215.0, 24.0)];
    let (w, h) = (
        VIEWS.len() * (SIDE + GAP) + GAP,
        angles.len() * (SIDE + GAP) + GAP,
    );
    let mut px = [28u8, 30, 36, 255].repeat(w * h);
    let poses: Vec<Vec<ModelSoup>> = angles
        .iter()
        .map(|a| {
            rows.iter()
                .zip(built)
                .map(|(r, b)| posed(r, &b.model, *a))
                .collect()
        })
        .collect();
    let everywhere: Vec<Vec3> = poses
        .iter()
        .flatten()
        .flat_map(|s| s.positions.iter().copied())
        .collect();
    for (col, (yaw, pitch)) in VIEWS.into_iter().enumerate() {
        let (y, p) = (yaw.to_radians(), pitch.to_radians());
        let toward = Vec3::new(p.cos() * y.cos(), p.cos() * y.sin(), p.sin());
        let right = Vec3::new(-y.sin(), y.cos(), 0.0);
        let up = toward.cross(right);
        // One window for all the angles, so that they can be compared.
        let span = |axis: Vec3| {
            everywhere
                .iter()
                .map(|p| p.dot(axis))
                .fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(v), hi.max(v)))
        };
        let ((x0, x1), (z0, z1)) = (span(right), span(up));
        let half = (x1 - x0).max(z1 - z0).max(1.0) * 0.54;
        let (cx, cz) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
        let window = Window {
            x0: cx - half,
            x1: cx + half,
            z0: cz - half,
            z1: cz + half,
            width: SIDE,
            height: SIDE,
        };
        let light = (toward * 0.55 + Vec3::Z * 0.75 - right * 0.35).normalize();
        for (line, pose) in poses.iter().enumerate() {
            let tile = drawn(pose, built, [right, up, toward, light], window);
            for (n, rgb) in tile.iter().enumerate() {
                let x = GAP + col * (SIDE + GAP) + n % SIDE;
                let y = GAP + line * (SIDE + GAP) + n / SIDE;
                px[(y * w + x) * 4..][..3].copy_from_slice(rgb);
            }
        }
    }
    (w as u32, h as u32, px)
}

/// One tile: the nearest of the models at each pixel, lit as the game lights scenery.
fn drawn(
    pose: &[ModelSoup],
    built: &[Built],
    [right, up, toward, light]: [Vec3; 4],
    window: Window,
) -> Vec<[u8; 3]> {
    let mut depth = vec![f32::MIN; window.width * window.height];
    let mut out = vec![[104u8, 108, 116]; depth.len()];
    for (soup, b) in pose.iter().zip(built) {
        let soup: Soup<'_> = soup.soup();
        let r = raster::draw_axes(&soup, right, up, toward, light, window, &|_, _| true);
        for at in 0..depth.len() {
            if r.depth[at] > depth[at] {
                depth[at] = r.depth[at];
                let [u, v, shade] = r.frag[at];
                let c = raster::sample(&b.model, u, v);
                out[at] = [0, 1, 2].map(|k| (c[k] as f32 * (0.35 + 0.65 * shade)) as u8);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn committed() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fixtures")
    }

    fn rows(extra: &str) -> Vec<Row> {
        const MEASURED: &str = "source = [\"paint:x\"]\nlicence = \"CC-BY-SA-4.0\"\ntriangles = 1\ntexture = 1\nbytes = 1\netc_bytes = 1\nmins = [0, 0, 0]\nmaxs = [1, 1, 1]\n";
        parse(&format!(
            "[box]\n{MEASURED}\n[box_lid]\n{MEASURED}{extra}\n"
        ))
        .unwrap()
    }

    #[test]
    fn the_committed_table_is_proved() {
        let rows = load(&committed()).unwrap();
        let built = ingest(&committed(), &rows).unwrap();
        assert_eq!(
            check(&committed(), &rows, &built).unwrap(),
            Vec::<String>::new()
        );
        let out = committed().join("../built/content/world").join(DIR);
        assert_eq!(
            compare(&files(&rows, &built), &out).unwrap(),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_part_says_whose_it_is_how_it_moves_and_how_far() {
        let lid = "of = \"box\"\nat = [0, 0, 1]\n";
        assert!(check_rows(&rows(&format!("{lid}hinge = \"y\"\nswing = 110"))).is_empty());
        for (bad, said) in [
            (lid.to_owned(), "no `hinge` or `slide`"),
            (format!("{lid}hinge = \"y\""), "how far it can `swing`"),
            (format!("{lid}hinge = \"x\"\nswing = 90"), "nothing is hung"),
            (format!("{lid}slide = \"z\"\nswing = 90"), "`swing = 90`"),
            ("of = \"box\"\nslide = \"z\"".to_owned(), "go together"),
            (
                "of = \"jar\"\nat = [0, 0, 1]\nslide = \"z\"".to_owned(),
                "has no row",
            ),
        ] {
            let p = check_rows(&rows(&bad));
            assert!(
                p.iter().any(|p| p.contains(said)),
                "{bad}: {p:?} says nothing of {said}"
            );
        }
    }

    /// The contract's one rule of the turn: a lid's front edge goes up and back, a leaf's free
    /// edge goes the way on.
    #[test]
    fn opening_is_clockwise_from_the_hinges_positive_end() {
        let rows = load(&committed()).unwrap();
        let built = ingest(&committed(), &rows).unwrap();
        let far = |key: &str, much: f32, of: fn(&Vec3) -> f32| {
            let n = rows.iter().position(|r| r.key == key).unwrap();
            let shut = posed(&rows[n], &built[n].model, 0.0);
            let end = (0..shut.positions.len())
                .max_by(|a, b| of(&shut.positions[*a]).total_cmp(&of(&shut.positions[*b])))
                .unwrap();
            (
                shut.positions[end],
                posed(&rows[n], &built[n].model, much).positions[end],
            )
        };
        let (shut, open) = far("chest_plain_lid", 90.0, |p| p.x);
        assert!(open.z > shut.z + 20.0 && open.x < -8.0, "{shut} {open}");
        let (shut, open) = far("door_dungeon_leaf", 90.0, |p| p.y);
        assert!(
            shut.y > 91.0 && open.x > 91.0 && open.y.abs() < 5.0,
            "{shut} {open}"
        );
    }

    #[test]
    fn a_leaf_off_its_post_is_refused() {
        let rows = load(&committed()).unwrap();
        let built = ingest(&committed(), &rows).unwrap();
        let of = |key: &str| rows.iter().position(|r| r.key == key).unwrap();
        // A lid's model in a leaf's row, a leaf's in a lid's: neither lies about that hinge.
        let (leaf, lid) = (of("door_dungeon_leaf"), of("chest_plain_lid"));
        assert!(!check_model(&rows[leaf], &built[lid].model, None).is_empty());
        assert!(!check_model(&rows[lid], &built[leaf].model, None).is_empty());
    }
}
