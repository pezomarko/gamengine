//! Scenery (CONTENT.md 14): the models that stand in the maps. `art build` ingests the baked
//! `.glb` files of `assets/scenery/src` into `world/scenery/<key>.gmm` (and `.etc.gmm`) and
//! writes what it measured into the table, `assets/scenery/scenery.toml`; `art check`
//! proves the table against the models and, in CI, the committed files against the
//! sources; `art look` and `art sheet` draw them beside a body with the game's own
//! rasteriser. The table is what the map generators read: a model's bounds, whether it
//! blocks, and the boxes its collision and its baked shadow are made of.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow, bail};
use clap::Subcommand;
use gm_ingest::scenery::{Class, bounds, ingest_scenery};
use gm_model::Model;
use serde::Deserialize;

mod draw;

/// `[art] max_scenery_models`: how many rows the table may have (176 since 2027-01-01, 160
/// since 2026-12-30, 128 since 2026-12-25; a land's instances index at most 256 models,
/// `gm_land::land::LandError::Models`).
pub const MAX_MODELS: usize = 176;
/// How far a box may reach past its model's bounds, in units: a thin thing (a fence, a
/// banner) gets a collider or a shadow caster with some body to it.
pub const BOX_SLACK: i32 = 4;
/// Colliders of one model touch or stand at least this far apart (the nav grid's cells are
/// 32 units: a narrower gap is a place a body wedges into).
pub const MIN_GAP: i32 = 64;

#[derive(Subcommand)]
pub enum ArtCmd {
    /// Ingest every scenery model into <out>/scenery and write the table's measured columns;
    /// make the world's tiles from their pictures into <out> (CONTENT.md 15).
    Build {
        #[arg(long, default_value = "assets/scenery")]
        dir: PathBuf,
        #[arg(long, default_value = "assets/textures")]
        textures: PathBuf,
        #[arg(long, default_value = "assets/built/content/world")]
        out: PathBuf,
    },
    /// Prove the table: every model exists and is ingested under its class, the measured
    /// columns are what is measured, the boxes fit, the sources are licensed. With
    /// `--built`, also compare the committed files with what the sources build, byte for
    /// byte (CI's check).
    Check {
        #[arg(long, default_value = "assets/scenery")]
        dir: PathBuf,
        #[arg(long, default_value = "assets/textures")]
        textures: PathBuf,
        #[arg(long)]
        built: Option<PathBuf>,
        #[arg(long, default_value = "assets/content/LICENSES.md")]
        licenses: PathBuf,
        #[arg(long, default_value = "scripts/art/sources.toml")]
        sources: PathBuf,
    },
    /// One model beside a body from four sides, with its boxes drawn, as a PNG.
    Look {
        key: String,
        #[arg(long, default_value = "assets/scenery")]
        dir: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
    /// Every model as a contact sheet: beside a body, and alone and close.
    Sheet {
        #[arg(long, default_value = "assets/scenery")]
        dir: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 5)]
        cols: usize,
        /// Only these keys (default: all).
        keys: Vec<String>,
    },
    /// The table as text: triangles, bytes, bounds, and the totals a tier fetches.
    Report {
        #[arg(long, default_value = "assets/scenery")]
        dir: PathBuf,
    },
}

/// `assets/scenery/scenery.toml`: a table a model, named by the model's key (what
/// `gm-tools map check` reads the keys from), and the `[[kit]]` rows.
#[derive(Debug)]
pub struct Table {
    /// The short names `source` uses, each a key of `scripts/art/sources.toml`, or
    /// `ours:<directory of the repository>` for what this project made itself (the
    /// generated models, CONTENT.md 7.8).
    pub kits: BTreeMap<String, String>,
    /// By key.
    pub model: Vec<Row>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Kit {
    short: String,
    source: String,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Mount {
    /// Stands on the ground: the origin is the middle of its footprint.
    #[default]
    Ground,
    /// Hangs on a wall: the origin is on the wall under the model's middle, at its lowest
    /// point, and the model reaches out along +X.
    Wall,
    /// Lies over a block the generator builds (an altar's cloth): the origin is the middle
    /// of the block's top, and the model hangs below it. `place` says the block's size.
    Drape,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Tier {
    #[default]
    Base,
    /// Dropped on the phone tier: dressing a place reads without.
    Detail,
}

/// What a box is to the world: the generators' `mapgen::Solid`, by the same names
/// (docs/BUILDING.md, "Props"), so that a row's box is a `Collider` as it is written.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Solid {
    /// Stops bodies, arrows and the camera, and casts the baked shadow.
    Shadowed,
    /// Stops the same, casting none.
    Plain,
    /// Stops bodies and not arrows; no shadow.
    Clip,
    /// Casts the baked shadow and stops nothing.
    ShadowOnly,
}

impl Solid {
    pub fn blocks(self) -> bool {
        self != Solid::ShadowOnly
    }
}

/// A box in the model's space: units, +Z up, +X the model's front, the origin where the
/// model stands. A generator turns it by the prop's yaw and writes the brush.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Brush {
    pub solid: Solid,
    pub mins: [i32; 3],
    pub maxs: [i32; 3],
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Row {
    /// The table's name.
    #[serde(skip)]
    pub key: String,
    /// `kit:File` for every kit file the model is made of.
    pub source: Vec<String>,
    pub licence: String,
    /// Where the plans use it.
    pub place: String,
    #[serde(default)]
    pub hero: bool,
    #[serde(default)]
    pub tier: Tier,
    #[serde(default)]
    pub mount: Mount,
    // The measured columns: `art build` writes them, `art check` compares them.
    pub triangles: u32,
    /// The atlas's side.
    pub texture: u16,
    /// The `.gmm` file, and its ETC2 variant (0: a cutout has none, a phone reads the BC1 file).
    pub bytes: u32,
    pub etc_bytes: u32,
    pub cutout: bool,
    /// The model's bounds in units, rounded outward.
    pub mins: [i32; 3],
    pub maxs: [i32; 3],
    /// Whether a body is stopped by it: whether any box is not shadow only.
    pub blocks: bool,
    pub boxes: Vec<Brush>,
}

/// The measured columns of a row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Measured {
    pub triangles: u32,
    pub texture: u16,
    pub bytes: u32,
    pub etc_bytes: u32,
    pub cutout: bool,
    pub mins: [i32; 3],
    pub maxs: [i32; 3],
}

impl Row {
    pub fn measured(&self) -> Measured {
        Measured {
            triangles: self.triangles,
            texture: self.texture,
            bytes: self.bytes,
            etc_bytes: self.etc_bytes,
            cutout: self.cutout,
            mins: self.mins,
            maxs: self.maxs,
        }
    }
}

/// One model as built.
pub struct Built {
    pub key: String,
    pub gmm: Vec<u8>,
    pub etc: Option<Vec<u8>>,
    pub model: Model,
    pub measured: Measured,
}

pub fn valid_key(key: &str) -> bool {
    !key.is_empty()
        && key.len() <= 32
        && key.starts_with(|c: char| c.is_ascii_lowercase())
        && key
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

pub fn load(dir: &Path) -> Result<Table> {
    let path = dir.join("scenery.toml");
    let text =
        std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    parse(&text).with_context(|| format!("parsing {}", path.display()))
}

/// The table from its text: `[[kit]]` rows, and every other entry a model's table.
pub fn parse(text: &str) -> Result<Table> {
    let mut doc: toml::Table = text.parse()?;
    let kits: Vec<Kit> = match doc.remove("kit") {
        Some(v) => v.try_into().context("[[kit]]")?,
        None => Vec::new(),
    };
    let mut model = Vec::new();
    for (key, value) in doc {
        if !value.is_table() {
            bail!("`{key}`: every entry but [[kit]] is a model's table");
        }
        let mut row: Row = value.try_into().with_context(|| format!("[{key}]"))?;
        row.key = key;
        model.push(row);
    }
    Ok(Table {
        kits: kits.into_iter().map(|k| (k.short, k.source)).collect(),
        model,
    })
}

fn measure(model: &Model, gmm: &[u8], etc: Option<&[u8]>) -> Measured {
    let b = bounds(model);
    // A hundredth of a unit of give: quantisation must not push 12.0 out to 13.
    Measured {
        triangles: model.triangles() as u32,
        texture: model.tex_w,
        bytes: gmm.len() as u32,
        etc_bytes: etc.map_or(0, |e| e.len() as u32),
        cutout: model.cutout(),
        mins: b.min.map(|v| (v + 0.01).floor() as i32),
        maxs: b.max.map(|v| (v - 0.01).ceil() as i32),
    }
}

/// Ingest every row's file. `Err` lists every model that is missing or refused.
pub fn build(dir: &Path, table: &Table) -> Result<Vec<Built>> {
    let mut problems = Vec::new();
    let mut out = Vec::new();
    for row in &table.model {
        let path = dir.join("src").join(format!("{}.glb", row.key));
        let Ok(bytes) = std::fs::read(&path) else {
            problems.push(format!("{}: {} does not exist", row.key, path.display()));
            continue;
        };
        let (report, ingested) = ingest_scenery(&bytes, Class { hero: row.hero });
        match ingested {
            Some(i) if report.ok => out.push(Built {
                key: row.key.clone(),
                measured: measure(&i.model, &i.gmm, i.etc.as_deref()),
                gmm: i.gmm,
                etc: i.etc,
                model: i.model,
            }),
            _ => {
                for v in &report.violations {
                    problems.push(format!("{}: {v}", row.key));
                }
            }
        }
    }
    if !problems.is_empty() {
        for p in &problems {
            eprintln!("art: {p}");
        }
        bail!("{} scenery model(s) are missing or refused", problems.len());
    }
    Ok(out)
}

/// The files of the build: `scenery/<key>.gmm` and `scenery/<key>.etc.gmm`.
fn files(built: &[Built]) -> BTreeMap<String, &[u8]> {
    let mut files = BTreeMap::new();
    for b in built {
        files.insert(format!("scenery/{}.gmm", b.key), &b.gmm[..]);
        if let Some(etc) = &b.etc {
            files.insert(format!("scenery/{}.etc.gmm", b.key), &etc[..]);
        }
    }
    files
}

fn write(built: &[Built], out: &Path) -> Result<()> {
    let files = files(built);
    let dir = out.join("scenery");
    std::fs::create_dir_all(&dir)?;
    // What was there and is no longer made is removed: the directory is the build's.
    for entry in std::fs::read_dir(&dir)? {
        let entry = entry?;
        let name = format!("scenery/{}", entry.file_name().to_string_lossy());
        if entry.file_type()?.is_file() && !files.contains_key(&name) {
            std::fs::remove_file(entry.path())?;
        }
    }
    for (name, bytes) in &files {
        let path = out.join(name);
        std::fs::write(&path, bytes).with_context(|| format!("writing {}", path.display()))?;
    }
    Ok(())
}

/// The committed files against what the sources build: the same files, the same bytes.
fn compare(built: &[Built], committed: &Path) -> Vec<String> {
    let files = files(built);
    let mut wrong = Vec::new();
    for (name, bytes) in &files {
        match std::fs::read(committed.join(name)) {
            Ok(theirs) if theirs == *bytes => {}
            Ok(_) => wrong.push(format!("{name}: differs from what the sources build")),
            Err(_) => wrong.push(format!("{name}: missing")),
        }
    }
    if let Ok(dir) = std::fs::read_dir(committed.join("scenery")) {
        for entry in dir.flatten() {
            let name = format!("scenery/{}", entry.file_name().to_string_lossy());
            if !files.contains_key(&name) {
                wrong.push(format!("{name}: not made by the sources"));
            }
        }
    }
    wrong
}

/// The table's text with every model's measured columns set to what was measured. A
/// column is a line of the model's table that starts with its name, before its `boxes`
/// (whose own `mins` and `maxs` are never touched, however they are laid out): the rest
/// of the file is left as written.
pub fn rewrite(text: &str, measured: &BTreeMap<String, Measured>) -> String {
    let mut out = String::with_capacity(text.len());
    let mut current: Option<&Measured> = None;
    for line in text.lines() {
        if line.starts_with("boxes") {
            current = None;
        } else if let Some(rest) = line.strip_prefix('[') {
            // `[barrel]` opens a model's table; `[[kit]]` is no model's.
            current = measured.get(rest.trim_end().trim_end_matches(']'));
        }
        let column = line.split_once(" = ").map(|(name, _)| name);
        let value = match (current, column) {
            (Some(m), Some("triangles")) => Some(m.triangles.to_string()),
            (Some(m), Some("texture")) => Some(m.texture.to_string()),
            (Some(m), Some("bytes")) => Some(m.bytes.to_string()),
            (Some(m), Some("etc_bytes")) => Some(m.etc_bytes.to_string()),
            (Some(m), Some("cutout")) => Some(m.cutout.to_string()),
            (Some(m), Some("mins")) => Some(format!("{:?}", m.mins)),
            (Some(m), Some("maxs")) => Some(format!("{:?}", m.maxs)),
            _ => None,
        };
        match (value, column) {
            (Some(v), Some(name)) => out.push_str(&format!("{name} = {v}")),
            _ => out.push_str(line),
        }
        out.push('\n');
    }
    out
}

/// Rules of the table that need no model: keys, classes, sources, and the boxes against
/// the row's own bounds.
pub fn check_table(table: &Table) -> Vec<String> {
    let mut p = Vec::new();
    if table.model.len() > MAX_MODELS {
        p.push(format!(
            "{} models; the budget is {MAX_MODELS}",
            table.model.len()
        ));
    }
    let mut seen = std::collections::BTreeSet::new();
    for row in &table.model {
        let key = &row.key;
        if !valid_key(key) {
            p.push(format!(
                "`{key}`: a key is lower-case letters, digits and `_`, at most 32"
            ));
        }
        if !seen.insert(key.as_str()) {
            p.push(format!("`{key}`: two rows"));
        }
        if row.source.is_empty() {
            p.push(format!("{key}: no source"));
        }
        for s in &row.source {
            match s.split_once(':') {
                Some((kit, file)) if table.kits.contains_key(kit) && !file.is_empty() => {}
                _ => p.push(format!(
                    "{key}: source `{s}` is not `kit:File` of a [[kit]]"
                )),
            }
        }
        if row.place.trim().is_empty() {
            p.push(format!("{key}: `place` says where the plans use it"));
        }
        check_boxes(row, &mut p);
    }
    p
}

/// A row's boxes: well-formed, inside the model's bounds (with `BOX_SLACK`), on or over
/// the ground, colliders touching or `MIN_GAP` apart, and `blocks` saying what they say.
fn check_boxes(row: &Row, p: &mut Vec<String>) {
    let key = &row.key;
    let (lo, hi) = (row.mins, row.maxs);
    if row.mount == Mount::Wall && lo[0] < 0 {
        p.push(format!(
            "{key}: hangs on a wall but reaches {} units behind it",
            -lo[0]
        ));
    }
    // A thing that stands or hangs has its lowest point at its origin's height.
    if row.mount != Mount::Drape && lo[2] != 0 {
        p.push(format!(
            "{key}: its lowest point is at {}; it stands on its origin",
            lo[2]
        ));
    }
    for (n, b) in row.boxes.iter().enumerate() {
        for k in 0..3 {
            if b.mins[k] >= b.maxs[k] {
                p.push(format!("{key}: box {n} is empty along axis {k}"));
            }
            // Across, a little past the bounds; up, from the ground to the top.
            let (floor, top) = if k == 2 {
                (lo[k].min(0), hi[k])
            } else {
                (lo[k] - BOX_SLACK, hi[k] + BOX_SLACK)
            };
            if b.mins[k] < floor || b.maxs[k] > top {
                p.push(format!(
                    "{key}: box {n} ({}..{}) leaves the model's bounds ({}..{}) along axis {k}",
                    b.mins[k], b.maxs[k], lo[k], hi[k]
                ));
            }
        }
    }
    let blocks = row.boxes.iter().any(|b| b.solid.blocks());
    if blocks != row.blocks {
        p.push(format!(
            "{key}: `blocks = {}` but its boxes {}",
            row.blocks,
            if blocks {
                "stop a body"
            } else {
                "stop nothing"
            }
        ));
    }
    // A phone does not draw the detail tier: what it does not draw must not stop it.
    if row.tier == Tier::Detail && blocks {
        p.push(format!(
            "{key}: a detail model is dropped on the phone tier, so it never blocks"
        ));
    }
    let solid: Vec<&Brush> = row.boxes.iter().filter(|b| b.solid.blocks()).collect();
    for (i, a) in solid.iter().enumerate() {
        for b in &solid[i + 1..] {
            // The gap between two boxes on the ground plan: the larger of the two axes'.
            let gap = (0..2)
                .map(|k| (a.mins[k] - b.maxs[k]).max(b.mins[k] - a.maxs[k]))
                .max()
                .unwrap_or(0);
            if gap > 0 && gap < MIN_GAP {
                p.push(format!(
                    "{key}: two colliders stand {gap} units apart; they touch or leave {MIN_GAP} (a body wedges into less)"
                ));
            }
        }
    }
}

/// A kit that is no source's but this project's own work: `ours:<directory>`, whose models
/// carry the content's licence.
const OURS: &str = "ours:";
const OUR_LICENCE: &str = "CC-BY-SA-4.0";

/// The table against the models, the sources' manifest and the licences.
fn check_all(
    table: &Table,
    built: &[Built],
    dir: &Path,
    licenses: &Path,
    sources: &Path,
) -> Result<Vec<String>> {
    let mut p = check_table(table);
    for (row, b) in table.model.iter().zip(built) {
        if row.measured() != b.measured {
            p.push(format!(
                "{}: the table says {:?}; the model is {:?} (run `gm-tools art build`)",
                row.key,
                row.measured(),
                b.measured
            ));
        }
    }
    // Every file in src/ is a row's.
    for entry in std::fs::read_dir(dir.join("src"))? {
        let name = entry?.file_name().to_string_lossy().into_owned();
        let key = name.strip_suffix(".glb").unwrap_or(&name);
        if !table.model.iter().any(|r| r.key == key) {
            p.push(format!("src/{name}: no row in scenery.toml"));
        }
    }
    #[derive(Deserialize)]
    struct Source {
        key: String,
        licence: String,
    }
    #[derive(Deserialize)]
    struct Sources {
        source: Vec<Source>,
    }
    let text = std::fs::read_to_string(sources)
        .with_context(|| format!("reading {}", sources.display()))?;
    let manifest: Sources =
        toml::from_str(&text).with_context(|| format!("parsing {}", sources.display()))?;
    for (short, key) in &table.kits {
        if let Some(dir) = key.strip_prefix(OURS) {
            if !Path::new(dir).is_dir() {
                p.push(format!(
                    "kit `{short}`: `{dir}` is not a directory of the repository"
                ));
            }
            continue;
        }
        if !manifest.source.iter().any(|s| &s.key == key) {
            p.push(format!(
                "kit `{short}`: `{key}` is not a source of {}",
                sources.display()
            ));
        }
    }
    let credits = std::fs::read_to_string(licenses)
        .with_context(|| format!("reading {}", licenses.display()))?;
    for row in &table.model {
        if !credits.contains(&format!("`{}.glb`", row.key)) {
            p.push(format!(
                "{}: `{}.glb` is not named in {}",
                row.key,
                row.key,
                licenses.display()
            ));
        }
        for s in &row.source {
            let kit = s.split_once(':').and_then(|(k, _)| table.kits.get(k));
            let theirs = manifest.source.iter().find(|m| Some(&m.key) == kit);
            let ours = kit.is_some_and(|k| k.starts_with(OURS));
            if theirs.is_some_and(|m| m.licence != row.licence)
                || (ours && row.licence != OUR_LICENCE)
            {
                p.push(format!(
                    "{}: licence `{}`, but its source's is another",
                    row.key, row.licence
                ));
            }
        }
    }
    Ok(p)
}

/// What a tier fetches of the table: `(models, bytes)`. The desktop reads every BC1 file;
/// a phone skips the detail tier and reads the ETC2 variant where there is one.
pub fn totals(table: &Table) -> [(usize, u64); 2] {
    let desktop = table.model.iter().map(|r| r.bytes as u64).sum();
    let phone: Vec<&Row> = table
        .model
        .iter()
        .filter(|r| r.tier == Tier::Base)
        .collect();
    let phone_bytes = phone
        .iter()
        .map(|r| match r.etc_bytes {
            0 => r.bytes as u64,
            e => e as u64,
        })
        .sum();
    [(table.model.len(), desktop), (phone.len(), phone_bytes)]
}

fn print_totals(table: &Table) {
    let [(dn, db), (pn, pb)] = totals(table);
    let triangles: u32 = table.model.iter().map(|r| r.triangles).sum();
    let hero = table.model.iter().filter(|r| r.hero).count();
    println!(
        "art: scenery: {dn} models ({hero} hero), {triangles} triangles; desktop {db} bytes, phone {pn} models {pb} bytes"
    );
}

fn report(table: &Table) {
    println!(
        "{:<20} {:>5} {:>4} {:>7} {:>7}  {:<6} {:<6} {:<5} {:>3}  bounds",
        "key", "tris", "tex", "bytes", "etc", "class", "tier", "mount", "box"
    );
    for r in &table.model {
        let m = r.measured();
        println!(
            "{:<20} {:>5} {:>4} {:>7} {:>7}  {:<6} {:<6} {:<5} {:>3}  {:?}..{:?}",
            r.key,
            m.triangles,
            m.texture,
            m.bytes,
            m.etc_bytes,
            if r.hero { "hero" } else { "" },
            if r.tier == Tier::Detail {
                "detail"
            } else {
                "base"
            },
            match r.mount {
                Mount::Ground => "",
                Mount::Wall => "wall",
                Mount::Drape => "drape",
            },
            r.boxes.len(),
            m.mins,
            m.maxs
        );
    }
    print_totals(table);
}

pub fn run(cmd: ArtCmd) -> Result<()> {
    match cmd {
        ArtCmd::Build { dir, textures, out } => {
            let tiles = crate::tiles::build(&textures)?;
            crate::tiles::write(&tiles, &out)?;
            println!("art: {}", crate::tiles::summary(&tiles));
            let table = load(&dir)?;
            let built = build(&dir, &table)?;
            write(&built, &out)?;
            let path = dir.join("scenery.toml");
            let text = std::fs::read_to_string(&path)?;
            let measured = built
                .iter()
                .map(|b| (b.key.clone(), b.measured.clone()))
                .collect();
            let new = rewrite(&text, &measured);
            if new != text {
                std::fs::write(&path, &new)?;
                println!("art: wrote the measured columns of {}", path.display());
            }
            let table = load(&dir)?;
            // A row whose measured columns are missing or misplaced was not rewritten.
            for (row, b) in table.model.iter().zip(&built) {
                if row.measured() != b.measured {
                    bail!(
                        "{}: its measured columns could not be written: each is a line of its own before `boxes` (scripts/art/scenery.py --row {} prints a row to start from)",
                        row.key,
                        row.key
                    );
                }
            }
            print_totals(&table);
            println!("art: scenery written to {}", out.join("scenery").display());
            Ok(())
        }
        ArtCmd::Check {
            dir,
            textures,
            built,
            licenses,
            sources,
        } => {
            let table = load(&dir)?;
            let models = build(&dir, &table)?;
            let mut problems = check_all(&table, &models, &dir, &licenses, &sources)?;
            let credits = std::fs::read_to_string(&licenses)
                .with_context(|| format!("reading {}", licenses.display()))?;
            problems.extend(crate::tiles::check(&textures, &credits)?);
            if let Some(committed) = &built {
                problems.extend(compare(&models, committed));
                // The pictures are only built into tiles when they are what the table says.
                if problems.is_empty() {
                    let tiles = crate::tiles::build(&textures)?;
                    problems.extend(crate::tiles::compare(&tiles, committed));
                    println!("art: {}", crate::tiles::summary(&tiles));
                }
            }
            if !problems.is_empty() {
                for p in &problems {
                    eprintln!("art: {p}");
                }
                bail!(
                    "the scenery and the tiles are not proved: {} problem(s)",
                    problems.len()
                );
            }
            print_totals(&table);
            if let Some(committed) = built {
                println!(
                    "art: the committed scenery in {} is what the sources build",
                    committed.display()
                );
            }
            Ok(())
        }
        ArtCmd::Look { key, dir, out } => {
            let table = load(&dir)?;
            let row = table
                .model
                .iter()
                .find(|r| r.key == key)
                .ok_or_else(|| anyhow!("no scenery model `{key}`"))?;
            let one = Table {
                kits: table.kits.clone(),
                model: vec![row.clone()],
            };
            let built = build(&dir, &one)?;
            let (w, h, rgba) = draw::look(row, &built[0].model);
            std::fs::write(&out, gm_ingest::write::png(w, h, &rgba))
                .with_context(|| format!("writing {}", out.display()))?;
            println!("art: {key}, {w} x {h} -> {}", out.display());
            Ok(())
        }
        ArtCmd::Sheet {
            dir,
            out,
            cols,
            keys,
        } => {
            let mut table = load(&dir)?;
            if !keys.is_empty() {
                table.model.retain(|r| keys.contains(&r.key));
            }
            let built = build(&dir, &table)?;
            let (w, h, rgba) = draw::sheet(&table, &built, cols.max(1));
            std::fs::write(&out, gm_ingest::write::png(w, h, &rgba))
                .with_context(|| format!("writing {}", out.display()))?;
            println!(
                "art: {} models, {w} x {h} -> {}",
                built.len(),
                out.display()
            );
            Ok(())
        }
        ArtCmd::Report { dir } => {
            report(&load(&dir)?);
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn committed() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/scenery")
    }

    fn row(boxes: &str, blocks: bool) -> Table {
        parse(&format!(
            r#"
[[kit]]
short = "fp"
source = "quaternius-fantasy-props"

[thing]
source = ["fp:Thing"]
licence = "CC0-1.0"
place = "nowhere"
triangles = 12
texture = 256
bytes = 1000
etc_bytes = 900
cutout = false
mins = [-100, -20, 0]
maxs = [100, 20, 40]
blocks = {blocks}
boxes = [{boxes}]
"#
        ))
        .unwrap()
    }

    #[test]
    fn the_committed_table_parses_and_its_own_rules_hold() {
        let table = load(&committed()).unwrap();
        let problems = check_table(&table);
        assert!(problems.is_empty(), "{problems:#?}");
        // Every row's model and built files are in the repository.
        for r in &table.model {
            assert!(
                committed()
                    .join("src")
                    .join(format!("{}.glb", r.key))
                    .is_file(),
                "{}",
                r.key
            );
            let built = committed().join("../built/content/world/scenery");
            assert_eq!(
                std::fs::metadata(built.join(format!("{}.gmm", r.key)))
                    .map(|m| m.len())
                    .ok(),
                Some(r.bytes as u64),
                "{}",
                r.key
            );
            let etc = std::fs::metadata(built.join(format!("{}.etc.gmm", r.key)))
                .map(|m| m.len())
                .unwrap_or(0);
            assert_eq!(etc, r.etc_bytes as u64, "{}", r.key);
            // A cutout has no ETC2 variant, and only a cutout has none.
            assert_eq!(r.cutout, r.etc_bytes == 0, "{}", r.key);
            let class = Class { hero: r.hero };
            assert!(r.triangles as usize <= class.max_triangles());
            assert!(r.texture <= class.max_texture());
            assert!(r.bytes as usize <= gm_model::limits::SCENERY_MAX_FILE_BYTES);
        }
    }

    #[test]
    fn a_box_fits_its_model_and_blocks_says_what_the_boxes_say() {
        let ok = r#"{ solid = "shadowed", mins = [-100, -20, 0], maxs = [100, 20, 40] }"#;
        assert_eq!(check_table(&row(ok, true)), Vec::<String>::new());
        // A little past the bounds across is a thin thing's due; any more is not, nor
        // is under the ground or over the top.
        let slack = r#"{ solid = "clip", mins = [-104, -24, 0], maxs = [104, 24, 40] }"#;
        assert!(check_table(&row(slack, true)).is_empty());
        for bad in [
            r#"{ solid = "shadowed", mins = [-105, -20, 0], maxs = [100, 20, 40] }"#,
            r#"{ solid = "shadowed", mins = [-100, -20, -1], maxs = [100, 20, 40] }"#,
            r#"{ solid = "shadowed", mins = [-100, -20, 0], maxs = [100, 20, 41] }"#,
            r#"{ solid = "shadowed", mins = [10, -20, 0], maxs = [10, 20, 40] }"#,
        ] {
            assert_eq!(check_table(&row(bad, true)).len(), 1, "{bad}");
        }
        // `blocks` is the boxes' word: a shadow alone stops nothing.
        let shadow = r#"{ solid = "shadow_only", mins = [-100, -20, 0], maxs = [100, 20, 40] }"#;
        assert!(check_table(&row(shadow, false)).is_empty());
        assert_eq!(check_table(&row(shadow, true)).len(), 1);
        assert_eq!(check_table(&row(ok, false)).len(), 1);
        assert_eq!(check_table(&row("", true)).len(), 1);
        // What a phone does not draw does not stop it.
        let mut detail = row(ok, true);
        detail.model[0].tier = Tier::Detail;
        assert_eq!(check_table(&detail).len(), 1);
    }

    #[test]
    fn colliders_touch_or_leave_room_for_a_body() {
        let posts = |gap: i32| {
            format!(
                r#"{{ solid = "shadowed", mins = [-100, -20, 0], maxs = [-90, 20, 40] }},
                   {{ solid = "shadowed", mins = [{}, -20, 0], maxs = [{}, 20, 40] }}"#,
                -90 + gap,
                -80 + gap
            )
        };
        assert!(check_table(&row(&posts(0), true)).is_empty());
        assert!(check_table(&row(&posts(64), true)).is_empty());
        assert_eq!(check_table(&row(&posts(40), true)).len(), 1);
        // A shadow caster beside a collider is no gap to wedge into.
        let mixed = r#"{ solid = "shadowed", mins = [-100, -20, 0], maxs = [-90, 20, 40] },
                       { solid = "shadow_only", mins = [-50, -20, 0], maxs = [-40, 20, 40] }"#;
        assert!(check_table(&row(mixed, true)).is_empty());
    }

    #[test]
    fn the_measured_columns_are_rewritten_in_place_and_nothing_else() {
        let text = "# a comment\n[[kit]]\nshort = \"fp\"\n\n[a]\nplace = \"here\"\ntriangles = 0\ntexture = 0\nbytes = 0\netc_bytes = 0\ncutout = false\nmins = [0, 0, 0]\nmaxs = [0, 0, 0]\nblocks = true\nboxes = [\n  { solid = \"shadowed\", mins = [-1, -1, 0], maxs = [1, 1, 2] },\n]\n\n[b]\ntriangles = 7\n";
        let m = Measured {
            triangles: 824,
            texture: 256,
            bytes: 41_000,
            etc_bytes: 39_000,
            cutout: true,
            mins: [-12, -12, 0],
            maxs: [12, 12, 29],
        };
        let new = rewrite(text, &BTreeMap::from([("a".to_string(), m)]));
        assert!(new.contains("triangles = 824\ntexture = 256\nbytes = 41000\netc_bytes = 39000\ncutout = true\nmins = [-12, -12, 0]\nmaxs = [12, 12, 29]\nblocks = true\n"));
        // The box's own mins and maxs, the comment and the other row are as they were.
        assert!(
            new.contains("  { solid = \"shadowed\", mins = [-1, -1, 0], maxs = [1, 1, 2] },\n")
        );
        assert!(new.starts_with("# a comment\n") && new.ends_with("[b]\ntriangles = 7\n"));
        assert_eq!(rewrite(&new, &BTreeMap::new()), new);
        // A box laid out over lines keeps its own bounds: nothing after `boxes` is a column.
        let spread = "[a]\nmins = [0, 0, 0]\nboxes = [\n{ solid = \"shadowed\",\nmins = [-1, -1, 0],\nmaxs = [1, 1, 2] },\n]\n";
        let m = Measured {
            mins: [-12, -12, 0],
            ..Measured {
                triangles: 1,
                texture: 64,
                bytes: 1,
                etc_bytes: 1,
                cutout: false,
                mins: [0; 3],
                maxs: [0; 3],
            }
        };
        let new = rewrite(spread, &BTreeMap::from([("a".to_string(), m)]));
        assert!(new.contains(
            "[a]\nmins = [-12, -12, 0]\nboxes = [\n{ solid = \"shadowed\",\nmins = [-1, -1, 0],\n"
        ));
    }

    #[test]
    fn the_table_is_read_as_map_check_reads_it_and_holds_the_budget_s_count() {
        // `gm-tools map check` takes every top-level table for a model's key.
        let text = std::fs::read_to_string(committed().join("scenery.toml")).unwrap();
        let doc: toml::Table = text.parse().unwrap();
        let theirs: Vec<&String> = doc
            .iter()
            .filter(|(_, v)| v.is_table())
            .map(|(k, _)| k)
            .collect();
        let table = parse(&text).unwrap();
        let ours: Vec<&String> = table.model.iter().map(|r| &r.key).collect();
        assert_eq!(theirs, ours);
        assert!(ours.iter().any(|k| *k == "barrel") && !ours.iter().any(|k| *k == "kit"));
        let budgets = std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../budgets.toml"),
        )
        .unwrap();
        let budgets: toml::Table = budgets.parse().unwrap();
        assert_eq!(
            budgets["art"]["max_scenery_models"].as_integer(),
            Some(MAX_MODELS as i64)
        );
    }

    #[test]
    fn the_table_holds_the_budget_s_count_of_models_and_no_more() {
        let ok = r#"{ solid = "shadowed", mins = [-100, -20, 0], maxs = [100, 20, 40] }"#;
        let mut table = row(ok, true);
        let one = table.model[0].clone();
        table.model = (0..MAX_MODELS)
            .map(|i| Row {
                key: format!("thing{i}"),
                ..one.clone()
            })
            .collect();
        assert_eq!(check_table(&table), Vec::<String>::new());
        table.model.push(Row {
            key: "one_more".to_string(),
            ..one
        });
        assert_eq!(
            check_table(&table),
            vec![format!(
                "{} models; the budget is {MAX_MODELS}",
                MAX_MODELS + 1
            )]
        );
    }

    #[test]
    fn keys_are_plain() {
        assert!(valid_key("barrel") && valid_key("pine_a") && valid_key("crate2"));
        for bad in ["", "Barrel", "2crate", "a-b", "a b", "a/b", &"x".repeat(33)] {
            assert!(!valid_key(bad), "{bad}");
        }
    }
}
