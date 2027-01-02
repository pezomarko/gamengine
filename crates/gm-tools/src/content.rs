//! `gm-tools content` (CONTENT.md 5): the content directory checked, built into the bundle
//! the client loads, and reported on. Everything the client will draw for the content is
//! made here: props ingested from their `.glb`s, icons given or baked, the fonts rasterised,
//! the skin's pieces and all the pictures packed into one atlas, and the manifest that
//! names every one of them by key.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use ab_glyph::{Font, ScaleFont};
use anyhow::{Context, Result, anyhow, bail};
use clap::Subcommand;
use gm_content::looks::Looks;
use gm_core::tick::TickRate;
use gm_core::vocab::Status;
use gm_ingest::source::Fit;
use gm_model::atlas::{self, Atlas, Cell, Face, Glyph, Piece};
use gm_model::manifest::{
    AbilityEntry, AvatarEntry, BuildEntry, CreatureEntry, HELD_BACK, HELD_EITHER, HELD_LEFT,
    HELD_RIGHT, HELD_TWO, IconEntry, MANIFEST_VERSION, Manifest, MaterialEntry, OverlayEntry,
    PatchEntry, PropEntry, TemplateEntry, Variant,
};
use gm_model::{Model, Patch, mannequin, rig, smallfont};
use serde::Deserialize;
use sha2::{Digest, Sha256};

#[derive(Subcommand)]
pub enum ContentCmd {
    /// Every row, every link, every file, every budget; exit 1 on the first list of violations.
    Check {
        #[arg(default_value = "assets/content")]
        dir: PathBuf,
        /// Also rebuild into a temporary directory and compare with this committed bundle,
        /// byte for byte (CI's check, CONTENT.md 5.4).
        #[arg(long)]
        built: Option<PathBuf>,
    },
    /// Check, ingest, bake, assemble, write the manifest.
    Build {
        #[arg(default_value = "assets/content")]
        dir: PathBuf,
        #[arg(long, default_value = "assets/built/content")]
        out: PathBuf,
    },
    /// A table of everything: keys, files, triangles, bytes, icons baked or given.
    Report {
        #[arg(default_value = "assets/content")]
        dir: PathBuf,
        /// Instead: what each face and the skin's pieces cost in the atlas of each density
        /// (LOOK.md 2.3: the atlas built again without them, and the difference in bytes).
        #[arg(long)]
        atlas: bool,
    },
    /// Write a built atlas as a PNG to look at.
    Atlas {
        #[arg(default_value = "assets/content")]
        dir: PathBuf,
        /// Texels per dot: 1 to 4.
        #[arg(long, default_value_t = 1)]
        density: u8,
        #[arg(long)]
        out: PathBuf,
    },
    /// The fitting room (CONTENT.md 9): a body holding a prop as the game has it held, in
    /// every stance through the client's own player, from the front and from its right, as
    /// one PNG.
    Look {
        /// The prop's key (`sword`, `staff`, ...).
        key: String,
        #[arg(long, default_value = "assets/content")]
        dir: PathBuf,
        #[arg(long)]
        out: PathBuf,
        /// Whose hands: a body of bodies.toml, or a look of the bundle.
        #[arg(long, default_value = "soldier")]
        body: String,
        /// In the left hand (LOOK.md 6.5), and one in the right. (What its template puts in
        /// the left hand, a shield, is there without, beside its bearer's weapon.)
        #[arg(long)]
        left: bool,
        /// On the back (LOOK.md 6.7: the sheathed weapon), standing and running.
        #[arg(long)]
        back: bool,
        /// A clip of the shared animation set (MODELS.md 9.1) in twelve moments from its
        /// first frame to its last, in place of the stances: how the prop sits in a hand
        /// that moves as the clip moves it (`slash`, `block`, ...).
        #[arg(long)]
        clip: Option<String>,
    },
    /// The eight bodies in the resting pose or the kneel (LOOK.md 13.15), from four sides on
    /// the ground, or through the way down, as one PNG; how far over the ground each part of
    /// them is, printed.
    Pose {
        /// `sit` or `kneel`.
        stance: String,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value = "assets/built/content")]
        built: PathBuf,
        /// These looks of the bundle in place of the eight bodies.
        #[arg(long, value_delimiter = ',')]
        looks: Vec<String>,
        /// So many moments of the way down, from the right, in place of the four sides.
        #[arg(long)]
        moments: Option<usize>,
        /// The other way round: leaning on the left hand, the right one on the left knee.
        #[arg(long)]
        mirrored: bool,
        /// A prop on the back.
        #[arg(long)]
        back: Option<String>,
        /// The ground falls ahead of the body by so many degrees.
        #[arg(long, default_value_t = 0.0, allow_hyphen_values = true)]
        slope: f32,
    },
    /// Every weapon in the hands of every body (LOOK.md 6.3), in each stance of its hold,
    /// from the front, the side and behind: sheets of 1920 x 1080 in a directory, and in
    /// `counts.tsv` how many frames of each clip it goes through the head or the trunk in, and
    /// how many a hand is off the haft in. Reads the built bundle: `content build` first.
    Grips {
        /// The directory the sheets and `counts.tsv` go to.
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value = "assets/content")]
        dir: PathBuf,
        #[arg(long, default_value = "assets/built/content")]
        built: PathBuf,
        /// These props alone (`greataxe,spear`); none: every one a hold names.
        #[arg(long, value_delimiter = ',')]
        weapons: Vec<String>,
        /// These bodies (or official looks) alone; one alone has its three sides on one sheet.
        #[arg(long, value_delimiter = ',')]
        bodies: Vec<String>,
        /// The holding hand near, in place of the whole body.
        #[arg(long)]
        close: bool,
        /// On the back, standing and running, in place of in the hand.
        #[arg(long, conflicts_with = "close")]
        back: bool,
        /// At rest on the ground from its four sides, and the way down to it; of one body
        /// alone its two hands there too.
        #[arg(long, conflicts_with_all = ["close", "back"])]
        rest: bool,
        /// No sheets.
        #[arg(long)]
        count_only: bool,
    },
    /// Every look of a built bundle beside its face (CONTENT.md 5.3): `<key>.png`, the
    /// portrait as the build bakes it at four texels a dot, and `<key>_body.png`, the
    /// model it is of, whole, from the front and from its left.
    Faces {
        #[arg(long, default_value = "assets/built/content")]
        built: PathBuf,
        /// The directory the pictures go to.
        #[arg(long)]
        out: PathBuf,
    },
    /// Write one of the tool's own flat-coloured props as a .glb (CONTENT.md 7: the
    /// procedural source): sword, greatsword, shield, hammer, musket, pistol.
    Synth {
        /// `sword`, `greatsword`, `shield`, `hammer`, `musket` or `pistol`.
        what: String,
        #[arg(long)]
        out: PathBuf,
    },
    /// Bring a file in: a model (`.gltf` with its .bin and image beside it, or a `.glb`)
    /// packed as one `.glb` under models/<kind>/<key>.glb, or a picture as icons/<key>.png.
    Import {
        /// `prop`, `creature`, `avatar` or `icon`.
        kind: String,
        key: String,
        file: PathBuf,
        #[arg(long, default_value = "assets/content")]
        dir: PathBuf,
    },
}

pub fn run(cmd: ContentCmd) -> Result<()> {
    match cmd {
        ContentCmd::Check { dir, built } => {
            let bundle = build(&dir)?;
            print_summary(&bundle);
            crate::scenes::check_table(&dir)?;
            // The fixtures' kinds against their models and the maps that place them
            // (START.md 5, "Doors").
            let pack = gm_content::load_dir(&dir, gm_core::tick::TickRate::COMBAT)?;
            let (models, maps) = ("assets/fixtures", "assets/maps/built");
            crate::kinds::check(&pack, Path::new(models), Path::new(maps))?;
            // What the land wears (CONTENT.md 16) against the world's tiles and the lands'
            // palettes beside the content.
            check_wear(&dir)?;
            check_cover(&dir)?;
            crate::grips::check(&dir, &bundle.files)?;
            if let Some(committed) = built {
                compare(&bundle, &committed)?;
                println!(
                    "content: the committed bundle in {} is what the sources build",
                    committed.display()
                );
            }
            Ok(())
        }
        ContentCmd::Build { dir, out } => {
            let bundle = build(&dir)?;
            write(&bundle, &out)?;
            print_summary(&bundle);
            println!("content: bundle written to {}", out.display());
            // (After the writing: what is refused is there to be looked at, `content grips`.)
            crate::grips::check(&dir, &bundle.files)
        }
        ContentCmd::Report { dir, atlas } => {
            ATLAS_COSTS.store(atlas, std::sync::atomic::Ordering::Relaxed);
            let bundle = build(&dir)?;
            if atlas {
                atlas_costs(&bundle);
            } else {
                report(&bundle);
            }
            Ok(())
        }
        ContentCmd::Import {
            kind,
            key,
            file,
            dir,
        } => import(&kind, &key, &file, &dir),
        ContentCmd::Atlas { dir, density, out } => {
            let bundle = build(&dir)?;
            let Some(a) = bundle.atlases.iter().find(|a| a.density == density) else {
                bail!("no atlas at {density} texels a dot");
            };
            std::fs::write(
                &out,
                gm_ingest::write::png(a.w as u32, a.h as u32, &a.texels),
            )?;
            println!("content: atlas {} x {} -> {}", a.w, a.h, out.display());
            Ok(())
        }
        ContentCmd::Look {
            key,
            dir,
            out,
            body,
            left,
            back,
            clip,
        } => {
            let bundle = build(&dir)?;
            if !bundle.props.contains_key(&key) {
                bail!(
                    "no prop `{key}`: {}",
                    bundle.props.keys().cloned().collect::<Vec<_>>().join(", ")
                );
            }
            let asked = crate::grips::Look {
                content: &dir,
                key: &key,
                body: &body,
                left,
                back,
                clip: clip.as_deref(),
            };
            let (w, h, rgba) = crate::grips::look(&bundle.files, &asked)?;
            std::fs::write(&out, gm_ingest::write::png(w, h, &rgba))
                .with_context(|| format!("writing {}", out.display()))?;
            let place = if back { "on the back" } else { "in the hand" };
            println!("content: {key} {place}, {w} x {h} -> {}", out.display());
            Ok(())
        }
        ContentCmd::Pose {
            stance,
            out,
            built,
            looks,
            moments,
            mirrored,
            back,
            slope,
        } => {
            let (w, h, rgba) = crate::posed::sheet(&crate::posed::Asked {
                built: &built,
                stance: &stance,
                looks: &looks,
                moments,
                mirrored,
                back: back.as_deref(),
                slope,
            })?;
            std::fs::write(&out, gm_ingest::write::png(w, h, &rgba))
                .with_context(|| format!("writing {}", out.display()))?;
            println!("content: {stance}, {w} x {h} -> {}", out.display());
            Ok(())
        }
        ContentCmd::Grips {
            out,
            dir,
            built,
            weapons,
            bodies,
            close,
            back,
            rest,
            count_only,
        } => crate::grips::run(&crate::grips::Asked {
            content: &dir,
            built: &built,
            out: &out,
            weapons: &weapons,
            bodies: &bodies,
            close,
            back,
            rest,
            count_only,
        }),
        ContentCmd::Faces { built, out } => faces(&built, &out),
        ContentCmd::Synth { what, out } => {
            let glb = match what.as_str() {
                "sword" => gm_ingest::synth::sword_prop(0.85),
                "greatsword" => gm_ingest::synth::greatsword_prop(),
                "shield" => gm_ingest::synth::shield_prop(),
                "hammer" => gm_ingest::synth::hammer_prop(),
                "musket" => gm_ingest::synth::musket_prop(),
                "pistol" => gm_ingest::synth::pistol_prop(),
                other => {
                    bail!(
                        "`{other}` is not a prop the tool makes: sword, greatsword, shield, hammer, musket, pistol"
                    )
                }
            }
            .build();
            std::fs::write(&out, &glb).with_context(|| format!("writing {}", out.display()))?;
            println!("content: {what} -> {} ({} bytes)", out.display(), glb.len());
            Ok(())
        }
    }
}

/// `wear.toml` in the content directory `dir` (CONTENT.md 16), held to the world's tiles
/// (`../textures/textures.toml`: a tile by its own name) and to the paints of every land's
/// palette (`../land/*/palette.csv`). A content directory without the table passes.
fn check_wear(dir: &Path) -> Result<()> {
    use gm_content::wear::{FILE, Table};
    let path = dir.join(FILE);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e).with_context(|| format!("reading {}", path.display())),
    };
    let table = Table::parse(&text).map_err(|e| anyhow!("{e}"))?;
    let assets = dir.parent().unwrap_or(Path::new("."));
    let tiles = crate::tiles::Table::load(&assets.join("textures"))?;
    let mut paints = std::collections::BTreeSet::new();
    let lands = assets.join("land");
    let mut palettes: Vec<(String, Vec<String>)> = Vec::new();
    for entry in
        std::fs::read_dir(&lands).with_context(|| format!("reading {}", lands.display()))?
    {
        let at = entry?.path();
        let Ok(text) = std::fs::read_to_string(at.join("palette.csv")) else {
            continue;
        };
        let keys: Vec<String> = text
            .lines()
            .skip(1)
            .filter_map(|l| l.split(',').next())
            .map(|k| k.trim().to_string())
            .collect();
        paints.extend(keys.iter().cloned());
        let name = at
            .file_name()
            .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
        palettes.push((name, keys));
    }
    palettes.sort();
    let bad = table.problems(
        |t| tiles.tile.iter().any(|row| row.name == t),
        |k| paints.contains(k),
    );
    if !bad.is_empty() {
        bail!(
            "{}: {} problems:\n  {}",
            path.display(),
            bad.len(),
            bad.join("\n  ")
        );
    }
    // Each land's texture array holds `MAX_TILES` (review RV4, F2: the 33rd tile went flat
    // with one log line): the tiles the table names for each palette, and for all of them
    // together, as the first build holds the pair and the valley in one land.
    let all = (
        "all".to_string(),
        paints.iter().cloned().collect::<Vec<_>>(),
    );
    let mut counts = Vec::new();
    for (name, keys) in palettes.iter().chain(std::iter::once(&all)) {
        let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
        let n = table.tiles_for(&keys).len();
        if n > gm_content::wear::MAX_TILES {
            bail!(
                "{}: the palettes of {name} wear {n} tiles, more than a land's array holds ({})",
                path.display(),
                gm_content::wear::MAX_TILES
            );
        }
        counts.push(format!("{name} {n}"));
    }
    println!(
        "content: {FILE}: {} grounds and {} solids wear {} tiles of the pack, every key a paint of the {} lands' palettes",
        table.ground.len(),
        table.solids.len(),
        table.tiles().len(),
        palettes.len()
    );
    println!(
        "content: {FILE}: the tiles a land wears, of its array's {}: {}",
        gm_content::wear::MAX_TILES,
        counts.join(", ")
    );
    Ok(())
}

/// `cover.toml` in the content directory `dir` (CONTENT.md 17), held to the paints of
/// every land's palette (`../land/*/palette.csv`) and to the pack's detail models
/// (`../scenery/scenery.toml`). A content directory without the table passes.
fn check_cover(dir: &Path) -> Result<()> {
    use gm_content::cover::{FILE, Table};
    let path = dir.join(FILE);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e).with_context(|| format!("reading {}", path.display())),
    };
    let table = Table::parse(&text).map_err(|e| anyhow!("{e}"))?;
    let assets = dir.parent().unwrap_or(Path::new("."));
    let mut paints = std::collections::BTreeSet::new();
    let lands = assets.join("land");
    for entry in
        std::fs::read_dir(&lands).with_context(|| format!("reading {}", lands.display()))?
    {
        if let Ok(text) = std::fs::read_to_string(entry?.path().join("palette.csv")) {
            paints.extend(
                text.lines()
                    .skip(1)
                    .filter_map(|l| l.split(',').next())
                    .map(|k| k.trim().to_string()),
            );
        }
    }
    let scenery_path = assets.join("scenery/scenery.toml");
    let scenery: toml::Table = std::fs::read_to_string(&scenery_path)
        .with_context(|| format!("reading {}", scenery_path.display()))?
        .parse()
        .with_context(|| format!("reading {}", scenery_path.display()))?;
    // A model the cover may grow: a detail model, or since 2027-01-01 (board card TB-263) one
    // that stops nobody (`blocks = false`, every box of it a shadow's only), which the client
    // grows without a collider as it grows the rest.
    let grows = |key: &str| {
        let Some(m) = scenery.get(key) else {
            return false;
        };
        let detail = m.get("tier").and_then(|t| t.as_str()) == Some("detail");
        let nobody = m.get("blocks").and_then(|b| b.as_bool()) == Some(false)
            && m.get("boxes")
                .and_then(|b| b.as_array())
                .is_none_or(|boxes| {
                    boxes
                        .iter()
                        .all(|b| b.get("solid").and_then(|s| s.as_str()) == Some("shadow_only"))
                });
        detail || nobody
    };
    let bad = table.problems(|k| paints.contains(k), grows);
    if !bad.is_empty() {
        bail!(
            "{}: {} problems:\n  {}",
            path.display(),
            bad.len(),
            bad.join("\n  ")
        );
    }
    println!(
        "content: {FILE}: {} grounds grow {} models of the pack, every kind a paint of the lands' palettes ({})",
        table.ground.len(),
        table.models.len(),
        if table.on {
            "on"
        } else {
            "off: the land strews them"
        }
    );
    Ok(())
}

/// `gm-tools content faces --out DIR`: every look's face and the body it is of, from the
/// models the bundle holds.
fn faces(built: &Path, out: &Path) -> Result<()> {
    let manifest = Manifest::decode(&read(&built.join("manifest.gmc"))?)?;
    std::fs::create_dir_all(out)?;
    let side = atlas::ICON as u32 * atlas::MAX_DENSITY as u32;
    let edge = gm_ingest::raster::PREVIEW_SIDE as u32;
    for a in &manifest.avatars {
        let model =
            Model::decode(&read(&built.join(&a.file))?).map_err(|e| anyhow!("{}: {e}", a.file))?;
        let face = gm_ingest::raster::portrait(&model, side as usize);
        let height = model.pivot(rig::bone::HEAD).z * 1.05;
        let body = gm_ingest::raster::preview(&model, height);
        let png = |w, h, rgba: &[u8]| gm_ingest::write::png(w, h, rgba);
        std::fs::write(out.join(format!("{}.png", a.key)), png(side, side, &face))?;
        std::fs::write(
            out.join(format!("{}_body.png", a.key)),
            png(2 * edge, edge, &body),
        )?;
    }
    println!(
        "content: {} looks and their faces -> {}",
        manifest.avatars.len(),
        out.display()
    );
    Ok(())
}

/// `gm-tools content import KIND KEY FILE`: the file packed and put where the standard
/// looks for it (CONTENT.md 2), checked as its kind on the way. Nothing is written to a
/// table: the row that names the key is the author's.
fn import(kind: &str, key: &str, file: &Path, dir: &Path) -> Result<()> {
    if !gm_content::looks::valid_key(key) {
        bail!("`{key}` is not a key (lowercase letters, digits, `_`)");
    }
    let name = key.replace('/', "_");
    match kind {
        "prop" | "creature" | "avatar" => {
            let glb = crate::glb::pack(file)?;
            let (report, _) = if kind == "prop" {
                gm_ingest::ingest_prop(&glb, Fit::default())
            } else {
                // A body is checked for every frame; one must take it.
                let mut best: Option<gm_ingest::Report> = None;
                for frame in rig::FRAMES {
                    let (r, _) = gm_ingest::ingest(&glb, frame);
                    if r.ok
                        || best
                            .as_ref()
                            .is_none_or(|b| r.violations.len() < b.violations.len())
                    {
                        best = Some(r.clone());
                    }
                    if r.ok {
                        break;
                    }
                }
                (best.expect("four frames"), None)
            };
            for n in &report.notes {
                println!("content: note: {n}");
            }
            if !report.ok {
                for v in &report.violations {
                    eprintln!("content: {v}");
                }
                if kind == "prop" {
                    eprintln!(
                        "content: (a prop's fit is the row's; import takes the file as it is, and a reach past the hand is a fit to make)"
                    );
                }
                bail!("{} is not a {kind} the pipeline takes", file.display());
            }
            let out = dir.join(format!("models/{kind}s/{name}.glb"));
            std::fs::create_dir_all(out.parent().expect("a parent"))?;
            std::fs::write(&out, &glb).with_context(|| format!("writing {}", out.display()))?;
            println!(
                "content: {} -> {} ({} triangles, {} bytes); name it in LICENSES.md and in a row's `model`",
                file.display(),
                out.display(),
                report.facts.triangles,
                glb.len()
            );
        }
        "icon" => {
            let px = read_icon(file)?;
            let out = dir.join(format!("icons/{name}.png"));
            std::fs::create_dir_all(out.parent().expect("a parent"))?;
            std::fs::write(
                &out,
                gm_ingest::write::png(atlas::ICON as u32, atlas::ICON as u32, &px),
            )?;
            println!("content: {} -> {}", file.display(), out.display());
        }
        other => bail!("`{other}` is not a kind: prop, creature, avatar or icon"),
    }
    Ok(())
}

/// The bundle, in memory: every file by its path under the output directory.
pub struct Bundle {
    pub files: BTreeMap<String, Vec<u8>>,
    pub manifest: Manifest,
    /// One atlas per density, thinnest first (LOOK.md 2.2).
    pub atlases: Vec<Atlas>,
    /// What was baked rather than given, by icon key.
    pub baked: Vec<String>,
    /// The props as ingested, by key (the fitting room draws them).
    pub props: BTreeMap<String, Model>,
    /// The official avatars as ingested, by `<frame>_<armour>` (their portraits are baked
    /// from them).
    pub avatars: BTreeMap<String, Model>,
    /// The armour overlays as ingested (CONTENT.md 3.3), by `<model>_<frame>` (their icons
    /// are baked from them; a patch armour's cut is here for its icon alone).
    pub overlays: BTreeMap<String, Model>,
    /// The cloth patches as ingested (CONTENT.md 3.3), by `<model>_<avatar key>`.
    pub patches: BTreeMap<String, Patch>,
    pub facts: Vec<(String, gm_ingest::Facts)>,
    /// The clips of the shared animation set (MODELS.md 9.1), when the directory has an
    /// `anims.toml`, and how far each ability's own times stretch the clip it plays.
    pub clips: Option<crate::clips::Built>,
    pub stretches: Vec<crate::clips::Stretch>,
    /// When asked for (`ATLAS_COSTS`): the bytes each face, and the pieces together, add
    /// to the atlas of each density: (density, what, bytes).
    pub atlas_costs: Vec<(u8, String, i64)>,
    /// How many pictures each icon sheet holds (CONTENT.md 8).
    pub sheet_icons: usize,
}

/// Whether `build` also measures what the faces and the pieces cost (`content report
/// --atlas`): each atlas is assembled again without one of them.
pub static ATLAS_COSTS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// `skin.toml` (LOOK.md 2.2): the faces to rasterise and the pieces of the skin.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct SkinToml {
    #[serde(default)]
    font: BTreeMap<String, FontToml>,
    #[serde(default)]
    piece: BTreeMap<String, PieceToml>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FontToml {
    file: String,
    /// The face's height in dots, from the top of its ascenders to the bottom of its
    /// descenders.
    size: f32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PieceToml {
    /// The picture at one texel a dot; `<stem>@2x.png` (and 3x, 4x) beside it are the
    /// same picture drawn finer, used for the denser atlases when they exist.
    file: String,
    /// Nine-slice insets in dots: left, top, right, bottom.
    #[serde(default)]
    inset: [u8; 4],
}

/// The densities the bundle's atlases are made at (LOOK.md 2.2): the UI scales.
pub const DENSITIES: [u8; 4] = [1, 2, 3, 4];

/// `<stem>@<d>x.<ext>` beside `path`: the same picture at `d` texels a dot.
fn dense_path(path: &Path, density: u8) -> PathBuf {
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("png");
    path.with_file_name(format!("{stem}@{density}x.{ext}"))
}

/// A picture `k` times larger, every texel a square of `k`: what a density without a
/// picture of its own is drawn from.
fn enlarge(pic: &Picture, k: usize) -> Picture {
    let (w, h) = (pic.w as usize, pic.h as usize);
    let mut rgba = vec![0u8; w * k * h * k * 4];
    for y in 0..h * k {
        for x in 0..w * k {
            let src = ((y / k) * w + x / k) * 4;
            let dst = (y * w * k + x) * 4;
            rgba[dst..dst + 4].copy_from_slice(&pic.rgba[src..src + 4]);
        }
    }
    Picture {
        w: (w * k) as u16,
        h: (h * k) as u16,
        rgba,
    }
}

/// The picture at `path` for a density: its own file when there is one (it must be
/// exactly `density` times the base picture), else the base enlarged.
fn dense_picture(path: &Path, base: &Picture, density: u8) -> Result<Picture> {
    if density <= 1 {
        return Ok(enlarge(base, 1));
    }
    let dense = dense_path(path, density);
    if !dense.is_file() {
        return Ok(enlarge(base, density as usize));
    }
    let img = image::load_from_memory(&read(&dense)?)
        .with_context(|| format!("decoding {}", dense.display()))?
        .to_rgba8();
    let want = (
        base.w as u32 * density as u32,
        base.h as u32 * density as u32,
    );
    if (img.width(), img.height()) != want {
        bail!(
            "{}: {} × {}, but {density} times {} is {} × {}",
            dense.display(),
            img.width(),
            img.height(),
            path.display(),
            want.0,
            want.1
        );
    }
    Ok(Picture {
        w: img.width() as u16,
        h: img.height() as u16,
        rgba: img.into_raw(),
    })
}

/// Where an icon's picture comes from, at any density.
enum IconSource {
    /// A file of 32 × 32 (with its denser `@2x` ... beside it, when drawn).
    File(PathBuf),
    /// Baked from a prop, by key.
    Prop(String),
    /// Baked from a frame's mannequin in an armour's tint.
    Portrait(gm_core::vocab::ArchetypeFrame, [f32; 3]),
    /// Baked from the official avatar of a frame in an armour class, by `<frame>_<armour>`.
    Avatar(String),
    /// Baked from the model of a door's key (CONTENT.md 14.8).
    Key(Box<gm_model::Model>),
    /// Baked from an armour's overlay (CONTENT.md 3.3), by `<model>_<frame>`.
    Overlay(String),
}

/// The pieces the client's toolkit asks for (LOOK.md 2.2): every one must be in the skin,
/// and the skin has no other. `scripts/dev/skin-gen.py` draws them all.
pub const PIECES: &[&str] = &[
    // Wood: what holds the player's things.
    "window",
    "window_bar",
    "tab",
    "tab_on",
    "plate",
    "well",
    "tooltip",
    "tooltip_tip",
    "tooltip_tip_right",
    "tooltip_tip_down",
    "tooltip_tip_left",
    "toast",
    "tag",
    "tag_ally",
    "tag_foe",
    "chip_good",
    "chip_bad",
    "row_on",
    // Buttons, key caps, choices.
    "button",
    "button_hot",
    "button_down",
    "button_off",
    "button_lead",
    "button_lead_hot",
    "button_lead_down",
    "button_lead_off",
    "focus_ring",
    "seg",
    "seg_on",
    "seg_paper",
    "seg_on_paper",
    "step",
    "step_on",
    "step_done",
    "keycap",
    "keycap_dark",
    "field",
    "field_focus",
    "check_off",
    "check_on",
    "check_off_paper",
    "check_on_paper",
    "pip",
    "pip_on",
    "slider_rail",
    "slider_knob",
    "scroll_rail",
    "scroll_knob",
    "scroll_rail_paper",
    "scroll_knob_paper",
    // Bars.
    "bar_track",
    "bar_track_paper",
    "bar_fill",
    "bar_tick",
    // Cells, slots, portraits.
    "cell",
    "cell_locked",
    "cell_next",
    "cell_new",
    "slot",
    "slot_hot",
    "slot_picked",
    "slot_worn",
    "slot_off",
    "slot_ghost_weapon",
    "slot_ghost_off",
    "slot_ghost_armour",
    "slot_ghost_head",
    "slot_ghost_legs",
    "slot_ghost_accessory",
    "slot_ghost_core",
    "slot_ghost_frame",
    "slot_ghost_catalyst",
    "slot_ghost_gem",
    "portrait_frame",
    "portrait_foe",
    // Paper: the game speaking.
    "paper",
    "paper_inset",
    "stud",
    "row_on_paper",
    // Marks.
    "lock",
    "mark_done",
    "card_done",
    "card_dead",
    "mark_here",
    "mark_new",
    "mark_taken",
    "mark_worn",
    // The journey's map (white, tinted by the client).
    "tick",
    "medal_cut",
    "medal_ring",
    "medal_halo",
    "waypoint",
    "edge_arrow",
    "edge_arrow_down",
    "edge_arrow_left",
    "edge_arrow_up",
    "ring_self",
    "ring_ally",
    "ring_foe",
    "coin_gold",
    "coin_silver",
    "cursor",
    "cursor_drag",
];

/// The kinds of thing a cell may hold (LOOK.md 2.5): each has a glyph among the icons,
/// `kind/<kind>`, drawn where the thing has no picture of its own.
pub const KINDS: &[&str] = &[
    "attack",
    "second",
    "guard",
    "skill",
    "spell",
    "signature",
    "item",
];

/// What a face is rasterised for (LOOK.md 2.3): as few characters as the strings it
/// carries allow, because a glyph is paid for in every atlas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chars {
    /// Whatever a person may type or a tongue may need: the text face alone.
    All,
    /// The game's own words and people's names: printable ASCII, Gaj's letters (what a
    /// name may hold beyond ASCII, gm-hub-proto `names`) and the marks the game writes.
    /// A tongue with other letters adds them here.
    Words,
    /// A title, a name on a banner, a number over a body: letters (Gaj's too), digits
    /// and the marks such a line holds, `. , ! ? ' - : & ( ) / + % × −`; no other sign.
    Fixed,
    /// A headline: letters, digits, and the marks of a sentence.
    Headline,
}

/// The faces (LOOK.md 2.3): their names in `skin.toml`, their ids in the atlas (the
/// client's `FaceId`; 0 is the built-in five-by-seven) and what each is rasterised for.
pub const FACES: &[(&str, u8, Chars)] = &[
    ("text", 1, Chars::All),
    ("title", 2, Chars::Fixed),
    ("small", 3, Chars::Words),
    ("head", 4, Chars::Words),
    ("big", 5, Chars::Fixed),
    ("display", 6, Chars::Headline),
];

/// Gaj's letters: what a character's name may hold beyond ASCII.
const GAJ: &str = "čćđšžČĆĐŠŽ";

/// The characters a face is rasterised for (LOOK.md 2.3). `All`: printable ASCII; of the
/// Latin-1 Supplement the signs `¡ § « ° ± · » ¿` and everything from `À` to `ÿ` (the
/// accented letters of the western tongues, `×` and `÷` among them); Latin Extended-A
/// whole, `Ā` to `ž` (Gaj's letters, and the Polish, Czech, Slovak, Hungarian, Romanian,
/// Turkish and the rest); and the typographic marks the game and its players write (`– —
/// ‘ ’ “ ” … ‹ › • − → €`). The shorter sets are parts of it. A character the font has
/// no glyph for is left out of that face rather than baked as its `.notdef` box
/// (`rasterise`), and the client draws it as `?`.
pub(crate) fn charset(chars: Chars) -> Vec<char> {
    let ascii = (0x20u8..=0x7e).map(char::from);
    let letters = ('A'..='Z').chain('a'..='z').chain('0'..='9');
    match chars {
        Chars::All => ascii
            .chain("¡§«°±·»¿".chars())
            .chain('\u{c0}'..='\u{ff}')
            .chain('\u{100}'..='\u{17f}')
            .chain("–—‘’“”…‹›•−→€".chars())
            .collect(),
        Chars::Words => ascii
            .chain(GAJ.chars())
            .chain("°·×–—‘’“”…•−→".chars())
            .collect(),
        Chars::Fixed => letters
            .chain(" .,!?'-:&()/+%×−".chars())
            .chain(GAJ.chars())
            .collect(),
        Chars::Headline => letters.chain(" .,!?'-:".chars()).collect(),
    }
}

fn read(path: &Path) -> Result<Vec<u8>> {
    std::fs::read(path).with_context(|| format!("reading {}", path.display()))
}

fn sha(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

/// A 32 × 32 RGBA picture read from a PNG, or refused.
fn read_icon(path: &Path) -> Result<Vec<u8>> {
    let img = image::load_from_memory(&read(path)?)
        .with_context(|| format!("decoding {}", path.display()))?
        .to_rgba8();
    if img.width() != atlas::ICON as u32 || img.height() != atlas::ICON as u32 {
        bail!(
            "{}: an icon is {0} × {0} dots, this one is {} × {}",
            atlas::ICON,
            img.width(),
            img.height()
        );
    }
    Ok(img.into_raw())
}

/// A glyph as rasterised: its char, picture, bearing (texels) and advance (quarter dots).
type RasterGlyph = (char, Picture, [i16; 2], u8);
/// A face as rasterised: id, line height, ascent, glyphs.
type RasterFace = (u8, u8, u8, Vec<RasterGlyph>);

/// A picture to pack: its texels and size.
#[derive(Clone)]
struct Picture {
    w: u16,
    h: u16,
    rgba: Vec<u8>,
}

/// Build the bundle from the sources in `dir`, checking everything on the way (CONTENT.md
/// 5.1 and 5.2). The first violation is an error; a list of them where a list is cheap.
pub fn build(dir: &Path) -> Result<Bundle> {
    // What things do, validated as the zones validate it.
    let pack = gm_content::load_dir(dir, TickRate::COMBAT)
        .map_err(|e| anyhow!("{e}"))
        .context("the tables")?;
    let looks = Looks::load_dir(dir).map_err(|e| anyhow!("{e}"))?;
    // The sound sets (CONTENT.md 3, SOUND.md 2.1): every set a row names, and the verbs'.
    let sounds = gm_content::sounds::SoundSets::load_dir(dir, &looks.abilities);
    // The effect recipes (CONTENT.md 3, LOOK.md 13.14): every recipe a row names, the verbs'.
    let recipes = gm_content::fx::FxTable::load_dir(dir, &looks.abilities);
    let content_version: u32 = std::fs::read_to_string(dir.join("VERSION"))
        .with_context(|| {
            format!(
                "{}: every content directory has a VERSION file with a number",
                dir.join("VERSION").display()
            )
        })?
        .trim()
        .parse()
        .context("VERSION is a number")?;
    let licenses = std::fs::read_to_string(dir.join("LICENSES.md")).unwrap_or_default();
    let mut problems: Vec<String> = Vec::new();
    let mut files: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let mut facts: Vec<(String, gm_ingest::Facts)> = Vec::new();
    let mut baked: Vec<String> = Vec::new();
    // Where each icon's picture comes from, by icon key.
    let mut icons: BTreeMap<String, IconSource> = BTreeMap::new();
    // Models by prop key: ingested once however many rows name them.
    let mut props: BTreeMap<String, Model> = BTreeMap::new();

    let licensed = |file: &str| licenses.contains(file);
    let sounds = sounds.unwrap_or_else(|p| {
        problems.extend(p);
        Default::default()
    });
    let recipes = recipes.unwrap_or_else(|p| {
        problems.extend(p);
        Default::default()
    });

    // Props, from the templates and the abilities; each is brought into the props'
    // convention by its own row of grips.toml (CONTENT.md 3.1). An armour's model is its
    // overlay (CONTENT.md 3.3), not a prop: built below.
    let grips = gm_content::grips::Grips::load(dir)?;
    problems.extend(grips.problems());
    let mut prop_fits: BTreeMap<String, Fit> = BTreeMap::new();
    let held = looks.templates.iter().filter(|t| t.kind != "armour");
    let named = held
        .filter_map(|t| t.model.as_ref())
        .chain(looks.abilities.iter().filter_map(|a| a.prop.as_ref()));
    for model in named {
        let fit = grips.fit(model);
        let fit = Fit {
            mov: fit.mov,
            turn: fit.turn,
            scale: fit.scale,
        };
        prop_fits.insert(model.clone(), fit);
    }
    for (key, fit) in &prop_fits {
        let file = format!("models/props/{}.glb", key.replace('/', "_"));
        let path = dir.join(&file);
        if !path.is_file() {
            problems.push(format!("prop `{key}`: {file} does not exist"));
            continue;
        }
        if !licensed(&format!("{}.glb", key.replace('/', "_"))) {
            problems.push(format!("prop `{key}`: {file} is not named in LICENSES.md"));
        }
        let (report, ingested) = gm_ingest::ingest_prop(&read(&path)?, *fit);
        match ingested {
            Some(ing) if report.ok => {
                let out = format!("props/{}.gmm", key.replace('/', "_"));
                facts.push((key.clone(), report.facts.clone()));
                file_variant(&mut files, &out, ing.etc);
                files.insert(out, ing.gmm);
                props.insert(key.clone(), ing.model);
            }
            _ => {
                for v in &report.violations {
                    problems.push(format!("prop `{key}` ({file}): {v}"));
                }
            }
        }
    }

    // The official avatars (CONTENT.md 3.2): a frame's look, or a body's (BODIES.md 3.1,
    // 2026-10-23), ingested as the hub ingests an upload for that frame (the envelope, the
    // pose, the budgets). The bundle's name of one is the frame's, or the body's key.
    let avatar_name = |a: &gm_content::looks::AvatarLook| {
        a.body
            .clone()
            .unwrap_or_else(|| rig::frame_name(a.frame).to_string())
    };
    let mut avatars: BTreeMap<String, Model> = BTreeMap::new();
    let mut avatar_entries: Vec<AvatarEntry> = Vec::new();
    for a in &looks.avatars {
        let name = avatar_name(a);
        if let Some(body) = &a.body {
            match pack.bodies.iter().find(|b| &b.key == body) {
                None => {
                    problems.push(format!("avatar {name}: no body `{body}` in bodies.toml"));
                    continue;
                }
                Some(b) if b.frame != a.frame => {
                    problems.push(format!(
                        "avatar {name}: the body is a {}, the row says {}",
                        rig::frame_name(b.frame),
                        rig::frame_name(a.frame)
                    ));
                    continue;
                }
                Some(_) => {}
            }
        }
        let file = format!("models/avatars/{}.glb", a.model.replace('/', "_"));
        let path = dir.join(&file);
        if !path.is_file() {
            problems.push(format!("avatar {name}: {file} does not exist"));
            continue;
        }
        if !licensed(&format!("{}.glb", a.model.replace('/', "_"))) {
            problems.push(format!("avatar {name}: {file} is not named in LICENSES.md"));
        }
        let (report, ingested) = gm_ingest::ingest(&read(&path)?, a.frame);
        match ingested {
            Some(ing) if report.ok => {
                let out = format!("avatars/{name}.gmm");
                facts.push((format!("avatar/{name}"), report.facts.clone()));
                let etc2 = file_variant(&mut files, &out, ing.etc);
                avatar_entries.push(AvatarEntry {
                    frame: rig::frame_index(a.frame),
                    key: a.model.clone(),
                    body: a.body.clone(),
                    named: false,
                    file: out.clone(),
                    sha256: sha(&ing.gmm),
                    bytes: ing.gmm.len() as u32,
                    triangles: ing.model.triangles() as u32,
                    etc2,
                });
                files.insert(out, ing.gmm);
                avatars.insert(name, ing.model);
            }
            _ => {
                for v in &report.violations {
                    problems.push(format!("avatar {name} ({file}): {v}"));
                }
            }
        }
    }

    // The looks creatures and presets name (CONTENT.md 3.2): a row of avatars.toml, or a
    // model of its own under models/creatures/, ingested the same way for the row's frame.
    let creatures = looks
        .creatures
        .iter()
        .map(|c| (format!("creature {}", c.key), &c.frame, &c.worn.model));
    let builds = looks
        .builds
        .iter()
        .map(|b| (format!("build {}", b.name), &b.frame, &b.worn.model));
    let own: Vec<(String, &String, Option<String>)> = looks
        .named
        .iter()
        .map(|l| (format!("look {}", l.model), &l.frame, Some(l.model.clone())))
        .collect();
    let own = own
        .iter()
        .map(|(owner, frame, model)| (owner.clone(), *frame, model));
    for (owner, frame, model) in creatures.chain(builds).chain(own) {
        let Some(model) = model else { continue };
        let Some(frame) = rig::FRAMES
            .into_iter()
            .find(|f| rig::frame_name(*f) == frame.as_str())
        else {
            continue; // the pack's own check names the frame
        };
        let index = rig::frame_index(frame);
        if let Some(have) = avatar_entries.iter().find(|a| &a.key == model) {
            if have.frame != index {
                problems.push(format!(
                    "{owner}: look `{model}` is another frame's than its own ({})",
                    rig::frame_name(frame)
                ));
            }
            continue;
        }
        let stem = model.replace('/', "_");
        let file = format!("models/creatures/{stem}.glb");
        let path = dir.join(&file);
        if !path.is_file() {
            problems.push(format!(
                "{owner}: look `{model}` is no row of avatars.toml and {file} does not exist"
            ));
            continue;
        }
        if !licensed(&format!("{stem}.glb")) {
            problems.push(format!("{owner}: {file} is not named in LICENSES.md"));
        }
        let out = format!("avatars/{stem}.gmm");
        let (report, ingested) = gm_ingest::ingest(&read(&path)?, frame);
        match ingested {
            Some(ing) if report.ok && !files.contains_key(&out) => {
                facts.push((format!("avatar/{stem}"), report.facts.clone()));
                let etc2 = file_variant(&mut files, &out, ing.etc);
                avatar_entries.push(AvatarEntry {
                    frame: index,
                    key: model.clone(),
                    body: None,
                    named: true,
                    file: out.clone(),
                    sha256: sha(&ing.gmm),
                    bytes: ing.gmm.len() as u32,
                    triangles: ing.model.triangles() as u32,
                    etc2,
                });
                files.insert(out, ing.gmm);
                avatars.insert(stem, ing.model);
            }
            Some(_) if report.ok => problems.push(format!(
                "{owner}: look `{model}` has the name of a frame or a body"
            )),
            _ => {
                for v in &report.violations {
                    problems.push(format!("{owner} ({file}): {v}"));
                }
            }
        }
    }

    // The armour overlays (CONTENT.md 3.3): an armour template's model, per frame it was
    // made for (`models/armour/<model>_<frame>.glb`), ingested as a body of that frame under
    // an overlay's budgets and without the envelope. A frame without a file is not drawn.
    // A patch armour's cut is ingested the same way for its icon, and goes no further: on
    // the body it is its patch (below).
    let mut overlays: BTreeMap<String, Model> = BTreeMap::new();
    let mut overlay_entries: Vec<OverlayEntry> = Vec::new();
    for t in looks.templates.iter().filter(|t| t.kind == "armour") {
        let Some(model) = &t.model else {
            continue;
        };
        let mut any = false;
        for frame in (0..4u8).filter_map(rig::frame_from_index) {
            let name = format!("{}_{}", model.replace('/', "_"), rig::frame_name(frame));
            let file = format!("models/armour/{name}.glb");
            let path = dir.join(&file);
            if !path.is_file() {
                continue;
            }
            any = true;
            if !licensed(&format!("{name}.glb")) {
                problems.push(format!(
                    "armour {}: {file} is not named in LICENSES.md",
                    t.key
                ));
            }
            let (report, ingested) = gm_ingest::ingest_overlay(&read(&path)?, frame);
            match ingested {
                Some(ing) if report.ok => {
                    if !t.patch {
                        let out = format!("armour/{name}.gmm");
                        facts.push((format!("overlay/{name}"), report.facts.clone()));
                        let etc2 = file_variant(&mut files, &out, ing.etc);
                        overlay_entries.push(OverlayEntry {
                            key: model.clone(),
                            frame: rig::frame_index(frame),
                            body: None,
                            file: out.clone(),
                            sha256: sha(&ing.gmm),
                            bytes: ing.gmm.len() as u32,
                            triangles: ing.model.triangles() as u32,
                            etc2,
                        });
                        files.insert(out, ing.gmm);
                    }
                    overlays.insert(name, ing.model);
                }
                _ => {
                    for v in &report.violations {
                        problems.push(format!("armour {} ({file}): {v}", t.key));
                    }
                }
            }
        }
        // And the cuts for the official avatars (BODIES.md 3.1, 2026-10-23):
        // `models/armour/<model>_<avatar key>.glb`, an overlay of that look's frame worn
        // by a body in that look before the frame's cut (a body's shoulders are its own).
        for a in &looks.avatars {
            let name = format!("{}_{}", model.replace('/', "_"), a.model.replace('/', "_"));
            let file = format!("models/armour/{name}.glb");
            let path = dir.join(&file);
            if !path.is_file() {
                continue;
            }
            any = true;
            if !licensed(&format!("{name}.glb")) {
                problems.push(format!(
                    "armour {}: {file} is not named in LICENSES.md",
                    t.key
                ));
            }
            let (report, ingested) = gm_ingest::ingest_overlay(&read(&path)?, a.frame);
            match ingested {
                Some(ing) if report.ok => {
                    if !t.patch {
                        let out = format!("armour/{name}.gmm");
                        facts.push((format!("overlay/{name}"), report.facts.clone()));
                        let etc2 = file_variant(&mut files, &out, ing.etc);
                        overlay_entries.push(OverlayEntry {
                            key: model.clone(),
                            frame: rig::frame_index(a.frame),
                            body: Some(a.model.clone()),
                            file: out.clone(),
                            sha256: sha(&ing.gmm),
                            bytes: ing.gmm.len() as u32,
                            triangles: ing.model.triangles() as u32,
                            etc2,
                        });
                        files.insert(out, ing.gmm);
                    }
                    overlays.insert(name, ing.model);
                }
                _ => {
                    for v in &report.violations {
                        problems.push(format!("armour {} ({file}): {v}", t.key));
                    }
                }
            }
        }
        if !any {
            problems.push(format!(
                "armour {}: model `{model}` has no models/armour/{model}_<frame>.glb",
                t.key
            ));
        }
    }

    // The cloth patches (CONTENT.md 3.3, LOOK.md 6.6): an armour whose look is a patch has
    // `models/armour/<model>_<avatar key>.png` per official avatar it was baked for (by
    // scripts/dev/blender-bake-patch.py, in that body's atlas space), ingested as that
    // atlas is and kept only where there is cloth. A body without a file wears it unseen.
    let mut patches: BTreeMap<String, Patch> = BTreeMap::new();
    let mut patch_entries: Vec<PatchEntry> = Vec::new();
    for t in looks
        .templates
        .iter()
        .filter(|t| t.kind == "armour" && t.patch)
    {
        let Some(model) = &t.model else {
            continue;
        };
        let mut any = false;
        for a in &looks.avatars {
            let Some(body) = avatars.get(&avatar_name(a)) else {
                continue;
            };
            let name = format!("{}_{}", model.replace('/', "_"), a.model.replace('/', "_"));
            let file = format!("models/armour/{name}.png");
            let path = dir.join(&file);
            if !path.is_file() {
                continue;
            }
            any = true;
            if !licensed(&format!("{name}.png")) {
                problems.push(format!(
                    "armour {}: {file} is not named in LICENSES.md",
                    t.key
                ));
            }
            let (report, ingested) =
                gm_ingest::ingest_patch(&read(&path)?, a.frame, &a.model, (body.tex_w, body.tex_h));
            match ingested {
                Some(ing) if report.ok => {
                    let out = format!("armour/{name}.gmp");
                    facts.push((format!("patch/{name}"), report.facts.clone()));
                    patch_entries.push(PatchEntry {
                        key: model.clone(),
                        frame: rig::frame_index(a.frame),
                        body: a.model.clone(),
                        file: out.clone(),
                        sha256: sha(&ing.gmp),
                        bytes: ing.gmp.len() as u32,
                        blocks: ing.patch.blocks() as u32,
                    });
                    files.insert(out, ing.gmp);
                    patches.insert(name, ing.patch);
                }
                _ => {
                    for v in &report.violations {
                        problems.push(format!("armour {} ({file}): {v}", t.key));
                    }
                }
            }
        }
        if !any {
            problems.push(format!(
                "armour {}: model `{model}` is a patch but has no models/armour/{model}_<avatar>.png",
                t.key
            ));
        }
    }

    // Icons: given as files, or baked from models; the keys they go in the atlas under.
    let icon_file = |key: &str| dir.join(format!("icons/{}.png", key.replace('/', "_")));
    fn take_icon(
        path: PathBuf,
        key: &str,
        owner: &str,
        icons: &mut BTreeMap<String, IconSource>,
        problems: &mut Vec<String>,
    ) -> Option<String> {
        if path.is_file() {
            match read_icon(&path) {
                Ok(_) => {
                    icons.insert(key.to_string(), IconSource::File(path));
                    return Some(key.to_string());
                }
                Err(e) => problems.push(format!("{owner}: icon `{key}`: {e:#}")),
            }
        } else {
            problems.push(format!(
                "{owner}: icon `{key}` has no file {}",
                path.display()
            ));
        }
        None
    }

    // The elements' pictures (BODIES.md 6.7): `icons/elem_<element>.png`, no row of their
    // own; the creation screen draws them by key, and a pack without them draws the word.
    for e in gm_core::matrix::Element::ALL {
        let key = format!("elem_{}", e.name());
        let path = icon_file(&key);
        if path.is_file() {
            take_icon(path, &key, "the elements", &mut icons, &mut problems);
        }
    }
    // The glyphs of kinds (LOOK.md 2.5): `icons/kind_<kind>.png`, what a cell shows of an
    // ability or a thing that has no picture of its own, by the key `kind/<kind>`.
    for kind in KINDS {
        let key = format!("kind/{kind}");
        take_icon(
            icon_file(&key),
            &key,
            "the kinds",
            &mut icons,
            &mut problems,
        );
    }
    let mut manifest = Manifest {
        format: MANIFEST_VERSION,
        content_version,
        sounds: sounds.entries(),
        inks: recipes.ink_entries(),
        fx: recipes.entries(),
        points: recipes.points.clone(),
        ..Default::default()
    };
    // The pictures that go to the icon sheets and not to the skin's atlas (CONTENT.md 8):
    // what is painted for an ability, a status, and a thing given a picture of its own.
    // They are art, fetched after the atlas. What a client must draw before that stays in
    // the atlas: the kinds' glyphs, the elements, and what is baked from a model.
    let mut sheet: std::collections::BTreeSet<String> = Default::default();
    // The keys of the dungeon's doors, as the HUD shows them (START.md 5, "Doors"): by the
    // model's key, `fixture/<key>`.
    for (key, model) in crate::fixtures::keys(&dir.join("../fixtures"))? {
        let key = format!("fixture/{key}");
        sheet.insert(key.clone());
        icons.insert(key, IconSource::Key(Box::new(model)));
    }
    for t in &looks.templates {
        let owner = format!("template {}", t.key);
        let icon = match &t.icon {
            Some(k) => {
                let icon = take_icon(icon_file(k), k, &owner, &mut icons, &mut problems);
                sheet.extend(icon.clone());
                icon
            }
            None => match t.model.as_ref().filter(|m| props.contains_key(*m)) {
                Some(model) => {
                    let key = format!("item/{}", t.key);
                    icons.insert(key.clone(), IconSource::Prop(model.clone()));
                    baked.push(key.clone());
                    Some(key)
                }
                // An armour's icon is baked from its overlay, the first frame's.
                None => match t.model.as_ref().and_then(|m| {
                    overlays
                        .keys()
                        .find(|k| k.starts_with(&format!("{m}_")))
                        .cloned()
                }) {
                    Some(name) => {
                        let key = format!("item/{}", t.key);
                        icons.insert(key.clone(), IconSource::Overlay(name));
                        baked.push(key.clone());
                        Some(key)
                    }
                    None => None,
                },
            },
        };
        manifest.templates.push(TemplateEntry {
            key: t.key.clone(),
            kind: t.kind.clone(),
            model: t.model.clone(),
            icon,
            held: match t.held.as_str() {
                "left" => HELD_LEFT,
                "back" => HELD_BACK,
                "either" => HELD_EITHER,
                "two" => HELD_TWO,
                _ => HELD_RIGHT,
            },
            covers: t.covers,
            patch: t.patch,
            retired: t.retired,
        });
    }
    for m in &looks.materials {
        let owner = format!("material {}", m.key);
        let icon = m
            .icon
            .as_ref()
            .and_then(|k| take_icon(icon_file(k), k, &owner, &mut icons, &mut problems));
        manifest.materials.push(MaterialEntry {
            key: m.key.clone(),
            layer: m.layer.clone(),
            icon,
            tint: m.tint,
        });
    }
    for a in &looks.abilities {
        let owner = format!("ability {}", a.key);
        let icon = a
            .icon
            .as_ref()
            .and_then(|k| take_icon(icon_file(k), k, &owner, &mut icons, &mut problems));
        sheet.extend(icon.clone());
        manifest.abilities.push(AbilityEntry {
            key: a.key.clone(),
            icon,
            prop: a.prop.clone(),
            sound: a.sound.clone(),
            fx: a.fx.clone(),
        });
    }
    for c in &looks.creatures {
        let owner = format!("creature {}", c.key);
        let icon = c
            .icon
            .as_ref()
            .and_then(|k| take_icon(icon_file(k), k, &owner, &mut icons, &mut problems));
        manifest.creatures.push(CreatureEntry {
            key: c.key.clone(),
            model: c.worn.model.clone(),
            icon,
            scale: c.scale,
            rigid: c.rigid,
        });
    }
    for b in &looks.builds {
        let owner = format!("build {}", b.name);
        let icon = b
            .icon
            .as_ref()
            .and_then(|k| take_icon(icon_file(k), k, &owner, &mut icons, &mut problems));
        manifest.builds.push(BuildEntry {
            name: b.name.clone(),
            icon,
        });
    }
    for s in Status::ALL {
        let key = format!("status/{}", s.name());
        if icon_file(&key).is_file()
            && let Some(k) = take_icon(icon_file(&key), &key, "a status", &mut icons, &mut problems)
        {
            sheet.insert(k.clone());
            manifest.statuses.push(IconEntry {
                key: s.name().to_string(),
                icon: k,
            });
        }
    }
    manifest.avatars = avatar_entries;
    // Portraits (CONTENT.md 5.3): one a look, under its model's key, baked from the model
    // unless a file is given; and each frame's name for the face of what stands in for it
    // (no picture of its own), the mannequin's where nothing does.
    let mut face = |key: &str, source: IconSource| {
        let icon = format!("portrait/{key}");
        if icon_file(&icon).is_file() {
            let file = icon_file(&icon);
            return take_icon(file, &icon, "a portrait", &mut icons, &mut problems);
        }
        icons.insert(icon.clone(), source);
        baked.push(icon.clone());
        Some(icon)
    };
    // The eight bodies' are drawn before the game (creation, the account's characters), so
    // they are the atlas's; the cast's and the traders' are met in the world alone and are
    // art like an ability's picture: they go to the icon sheets (CONTENT.md 8.3).
    for a in manifest.avatars.clone() {
        let name = a
            .file
            .trim_start_matches("avatars/")
            .trim_end_matches(".gmm");
        if let Some(icon) = face(&a.key, IconSource::Avatar(name.to_string())) {
            if a.named {
                sheet.insert(icon.clone());
            }
            manifest.portraits.push(IconEntry { key: a.key, icon });
        }
    }
    for frame in rig::FRAMES {
        let key = rig::frame_name(frame).to_string();
        let icon = match manifest.stand_in(rig::frame_index(frame)) {
            Some(a) => manifest.portrait(&a.key).map(str::to_string),
            None => face(&key, IconSource::Portrait(frame, mannequin::MANNEQUIN_TINT)),
        };
        if let Some(icon) = icon {
            manifest.portraits.push(IconEntry { key, icon });
        }
    }
    manifest.overlays = overlay_entries;
    manifest.patches = patch_entries;
    for (key, model) in &props {
        let file = format!("props/{}.gmm", key.replace('/', "_"));
        let bytes = &files[&file];
        let etc2 = files
            .get(&gm_model::format::TextureFormat::Etc2Srgb.file_of(&file))
            .map(|etc| Variant {
                sha256: sha(etc),
                bytes: etc.len() as u32,
            });
        manifest.props.push(PropEntry {
            key: key.clone(),
            file,
            sha256: sha(bytes),
            bytes: bytes.len() as u32,
            triangles: model.triangles() as u32,
            etc2,
        });
    }
    // Every ability of the pack has a row of looks (the same file): a prop named by an
    // ability must have been ingested above.
    for a in &pack.abilities {
        if looks.abilities.iter().all(|l| l.key != a.key) {
            problems.push(format!(
                "ability {}: no look row (the tables disagree)",
                a.key
            ));
        }
    }

    // The skin and the fonts.
    let skin_path = dir.join("ui/skin.toml");
    let skin: SkinToml = match std::fs::read_to_string(&skin_path) {
        Ok(text) => {
            toml::from_str(&text).with_context(|| format!("parsing {}", skin_path.display()))?
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            problems.push(format!("{} does not exist", skin_path.display()));
            SkinToml::default()
        }
        Err(e) => return Err(e).with_context(|| format!("reading {}", skin_path.display())),
    };
    let mut pieces: BTreeMap<String, (PathBuf, Picture, [u8; 4])> = BTreeMap::new();
    for name in PIECES {
        let Some(p) = skin.piece.get(*name) else {
            problems.push(format!("skin.toml: no piece `{name}`"));
            continue;
        };
        let path = dir.join("ui").join(&p.file);
        let img = match read(&path).and_then(|b| {
            image::load_from_memory(&b)
                .map(|i| i.to_rgba8())
                .with_context(|| format!("decoding {}", path.display()))
        }) {
            Ok(i) => i,
            Err(e) => {
                problems.push(format!("skin piece `{name}`: {e:#}"));
                continue;
            }
        };
        if img.width() > 256 || img.height() > 256 || img.width() == 0 || img.height() == 0 {
            problems.push(format!(
                "skin piece `{name}`: {} × {} is not within 256 × 256",
                img.width(),
                img.height()
            ));
            continue;
        }
        if p.inset[0] as u32 + p.inset[2] as u32 > img.width()
            || p.inset[1] as u32 + p.inset[3] as u32 > img.height()
        {
            problems.push(format!(
                "skin piece `{name}`: the insets are larger than the picture"
            ));
            continue;
        }
        if p.inset
            .iter()
            .any(|v| *v as u32 * atlas::MAX_DENSITY as u32 > 255)
        {
            problems.push(format!(
                "skin piece `{name}`: an inset over {} dots",
                255 / atlas::MAX_DENSITY
            ));
            continue;
        }
        pieces.insert(
            name.to_string(),
            (
                path,
                Picture {
                    w: img.width() as u16,
                    h: img.height() as u16,
                    rgba: img.into_raw(),
                },
                p.inset,
            ),
        );
    }
    for name in skin.piece.keys() {
        if !PIECES.contains(&name.as_str()) {
            problems.push(format!(
                "skin.toml: piece `{name}` is not one the toolkit asks for"
            ));
        }
    }
    // The faces' files and sizes; rasterised once per density below.
    let mut fonts: Vec<(u8, &str, Vec<u8>, f32, Chars)> = Vec::new();
    for (name, id, chars) in FACES {
        let Some(f) = skin.font.get(*name) else {
            problems.push(format!("skin.toml: no font `{name}`"));
            continue;
        };
        let path = dir.join("ui").join(&f.file);
        if !licensed(
            Path::new(&f.file)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or(&f.file),
        ) {
            problems.push(format!(
                "font `{name}`: {} is not named in LICENSES.md",
                f.file
            ));
        }
        match read(&path).and_then(|bytes| rasterise(&bytes, f.size, 1, *chars).map(|_| bytes)) {
            Ok(bytes) => fonts.push((*id, name, bytes, f.size, *chars)),
            Err(e) => problems.push(format!("font `{name}`: {e:#}")),
        }
    }

    // The clips of the shared animation set (MODELS.md 9.1): `anims.toml` and the files
    // scripts/art/clips.py wrote, packed below as one file the manifest names.
    let mut clip_set = {
        let props: Vec<&String> = props.keys().collect();
        let abilities: Vec<&str> = pack.abilities.iter().map(|a| a.key.as_str()).collect();
        let models = crate::clips::look_keys(&looks);
        let models: Vec<&str> = models.iter().map(String::as_str).collect();
        crate::clips::build(dir, &props, &abilities, &models, &mut problems)?
    };
    if let Some(built) = &mut clip_set {
        built.outline(&props);
    }
    // Each prop of a hold against the convention and its row (LOOK.md 6.3).
    for (key, grip) in clip_set
        .iter()
        .flat_map(|b| b.set.holds.iter().zip(&b.set.grips))
    {
        if let Some(model) = props.get(&key.0) {
            let shape = grips.shape(&key.0);
            problems.extend(gm_model::grip::off_convention(&key.0, model, grip, shape));
        }
    }

    if !problems.is_empty() {
        for p in &problems {
            eprintln!("content: {p}");
        }
        bail!("{} problem(s) in {}", problems.len(), dir.display());
    }

    // The atlases, one per density: everything drawn at that many texels a dot and packed.
    let portraits: BTreeMap<String, Model> = icons
        .iter()
        .filter_map(|(key, src)| match src {
            IconSource::Portrait(frame, tint) => {
                Some((key.clone(), mannequin_model(*frame, *tint)))
            }
            IconSource::Avatar(name) => Some((key.clone(), avatars[name].clone())),
            _ => None,
        })
        .collect();
    let mut atlases = Vec::new();
    let mut atlas_costs = Vec::new();
    for density in DENSITIES {
        let side = atlas::ICON as usize * density as usize;
        let mut dense_pieces: BTreeMap<String, (Picture, [u8; 4])> = BTreeMap::new();
        for (name, (path, base, inset)) in &pieces {
            let pic = dense_picture(path, base, density)
                .with_context(|| format!("skin piece `{name}`"))?;
            dense_pieces.insert(name.clone(), (pic, inset.map(|v| v * density)));
        }
        let mut faces: Vec<RasterFace> = Vec::new();
        for (id, name, bytes, size, chars) in &fonts {
            let (line_height, ascent, glyphs) = rasterise(bytes, *size, density, *chars)
                .with_context(|| format!("font `{name}`"))?;
            faces.push((*id, line_height, ascent, glyphs));
        }
        let mut dense_icons: BTreeMap<String, Picture> = BTreeMap::new();
        let mut sheet_icons: Vec<(&str, Vec<u8>)> = Vec::new();
        for (key, src) in &icons {
            let rgba = match src {
                IconSource::File(path) => {
                    let base = Picture {
                        w: atlas::ICON,
                        h: atlas::ICON,
                        rgba: read_icon(path)?,
                    };
                    dense_picture(path, &base, density)
                        .with_context(|| format!("icon `{key}`"))?
                        .rgba
                }
                IconSource::Prop(model) => gm_ingest::raster::icon(&props[model], side),
                IconSource::Overlay(name) => gm_ingest::raster::icon(&overlays[name], side),
                IconSource::Key(model) => gm_ingest::raster::icon_of_key(model, side),
                IconSource::Portrait(..) | IconSource::Avatar(..) => {
                    gm_ingest::raster::portrait(&portraits[key], side)
                }
            };
            if sheet.contains(key) {
                sheet_icons.push((key, rgba));
                continue;
            }
            dense_icons.insert(
                key.clone(),
                Picture {
                    w: side as u16,
                    h: side as u16,
                    rgba,
                },
            );
        }
        // The icon sheet of this density (CONTENT.md 8), when anything is painted.
        if !sheet_icons.is_empty() {
            let pictures: Vec<(&str, &[u8])> =
                sheet_icons.iter().map(|(k, p)| (*k, &p[..])).collect();
            let gma = Atlas::sheet(density, &pictures)
                .and_then(|a| a.encode())
                .map_err(|e| anyhow!("the icon sheet at {density} texels a dot: {e}"))?;
            let file = atlas::sheet_name(density);
            manifest.icons.push(gm_model::manifest::AtlasEntry {
                density,
                file: file.clone(),
                sha256: sha(&gma),
                bytes: gma.len() as u32,
            });
            files.insert(file, gma);
        }
        let atlas = assemble(&dense_pieces, &faces, &dense_icons, density)
            .with_context(|| format!("the atlas at {density} texels a dot"))?;
        let gma = atlas.encode().map_err(|e| anyhow!("the atlas: {e}"))?;
        if ATLAS_COSTS.load(std::sync::atomic::Ordering::Relaxed) {
            let bytes = |pieces: &BTreeMap<String, (Picture, [u8; 4])>, faces: &[RasterFace]| {
                assemble(pieces, faces, &dense_icons, density)
                    .ok()
                    .and_then(|a| a.encode().ok())
                    .map_or(0, |b| gma.len() as i64 - b.len() as i64)
            };
            for (i, (_, name, ..)) in fonts.iter().enumerate() {
                let rest: Vec<RasterFace> = faces
                    .iter()
                    .enumerate()
                    .filter(|(j, _)| *j != i)
                    .map(|(_, f)| f.clone())
                    .collect();
                atlas_costs.push((density, format!("face {name}"), bytes(&dense_pieces, &rest)));
            }
            atlas_costs.push((
                density,
                "the pieces".to_string(),
                bytes(&BTreeMap::new(), &faces),
            ));
        }
        let file = atlas::file_name(density);
        manifest.atlases.push(gm_model::manifest::AtlasEntry {
            density,
            file: file.clone(),
            sha256: sha(&gma),
            bytes: gma.len() as u32,
        });
        files.insert(file, gma);
        atlases.push(atlas);
    }
    let mut stretches = Vec::new();
    if let Some(set) = clip_set.as_ref().map(|c| &c.set) {
        let bytes = set.encode().map_err(|e| anyhow!("clips.gmk: {e}"))?;
        manifest.clips = Some(gm_model::manifest::ClipsEntry {
            file: "clips.gmk".into(),
            sha256: sha(&bytes),
            bytes: bytes.len() as u32,
            clips: set.clips.len() as u16,
        });
        files.insert("clips.gmk".into(), bytes);
        stretches = crate::clips::stretches(set, &pack, &looks, TickRate::COMBAT.dt());
    }
    files.insert("manifest.gmc".into(), manifest.encode());
    Ok(Bundle {
        files,
        manifest,
        atlases,
        baked,
        props,
        avatars,
        overlays,
        patches,
        facts,
        clips: clip_set,
        stretches,
        atlas_costs,
        sheet_icons: sheet.len(),
    })
}

/// `content report --atlas`: what each face and the pieces add to each atlas, in bytes.
fn atlas_costs(b: &Bundle) {
    let sizes: Vec<String> = b
        .manifest
        .atlases
        .iter()
        .map(|e| e.bytes.to_string())
        .collect();
    println!("{:<14} {}", "atlas", sizes.join(" "));
    if let Some(thin) = b.atlases.first() {
        for (name, id, _) in FACES {
            if let Some(f) = thin.faces.get(id) {
                println!(
                    "face {name}: a line of {} dots, capitals of {}, {} characters",
                    f.line_height,
                    f.ascent,
                    f.glyphs.len()
                );
            }
        }
    }
    let mut names: Vec<&str> = Vec::new();
    for (_, what, _) in &b.atlas_costs {
        if !names.contains(&what.as_str()) {
            names.push(what);
        }
    }
    for name in names {
        let row: Vec<String> = b
            .atlas_costs
            .iter()
            .filter(|(_, what, _)| what == name)
            .map(|(_, _, bytes)| bytes.to_string())
            .collect();
        println!("{name:<14} {}", row.join(" "));
    }
}

/// The mannequin of a frame, tinted, as a model the rasteriser draws (for its portrait).
fn mannequin_model(frame: gm_core::vocab::ArchetypeFrame, tint: [f32; 3]) -> Model {
    let mesh = mannequin::build(frame, &mannequin::Shape::MANNEQUIN);
    let n = mannequin::MANNEQUIN_TEXTURE_SIZE;
    let mut rgba = mannequin::mannequin_texture();
    for px in rgba.chunks_exact_mut(4) {
        for k in 0..3 {
            px[k] = (px[k] as f32 * tint[k]).clamp(0.0, 255.0) as u8;
        }
    }
    let img = image::RgbaImage::from_raw(n, n, rgba).expect("the mannequin's texture");
    let atlas = gm_ingest::texture::build(&img, [1.0; 4], None);
    let (scale, vertices) = gm_model::format::quantize_vertices(
        &mesh.positions,
        &mesh.normals,
        &mesh.uvs,
        &mesh.joints,
        &mesh.weights,
    );
    Model {
        flags: 0,
        frame: rig::frame_index(frame),
        scale,
        average: atlas.average,
        bone_mask: mesh.bone_mask,
        pivots: mesh.pivots.map(|p| p.to_array()),
        vertices,
        indices: mesh.indices.iter().map(|i| *i as u16).collect(),
        tex_w: atlas.w,
        tex_h: atlas.h,
        texture: atlas.bc1,
        texture_format: gm_model::format::TextureFormat::Bc1Srgb,
        base: None,
    }
}

/// Rasterise a face at `size` dots per em for an atlas of `density` texels a dot: the line
/// height and the ascent in dots, and every glyph of the charset the font has as a picture
/// with its bearing in texels and its advance in quarter dots (LOOK.md 2.3).
///
/// The metrics are the same at every density, so a layout is: the ascent is the height of
/// the face's capitals (the baseline lies that far under the line's top; an accent stands
/// over it), the line is that and the descent, and an advance is the outline's own, to the
/// nearest quarter of a dot. Only the pictures are drawn finer.
fn rasterise(
    bytes: &[u8],
    size: f32,
    density: u8,
    chars: Chars,
) -> Result<(u8, u8, Vec<RasterGlyph>)> {
    if !(4.0..=64.0).contains(&size) {
        bail!("a face is 4 to 64 dots, not {size}");
    }
    let font = ab_glyph::FontRef::try_from_slice(bytes).context("not a font file")?;
    let dots = font.as_scaled(ab_glyph::PxScale::from(size));
    let capitals = dots
        .outline_glyph(font.glyph_id('H').with_scale(size))
        .map(|o| -o.px_bounds().min.y)
        .filter(|h| *h >= 1.0)
        .unwrap_or(dots.ascent() * 0.72);
    let ascent = capitals.round().clamp(1.0, 255.0);
    let descent = (-dots.descent()).round().max(0.0);
    let line_height = (ascent + descent).clamp(1.0, 255.0);
    let k = density.max(1) as f32;
    let fine = font.as_scaled(ab_glyph::PxScale::from(size * k));
    let mut glyphs = Vec::new();
    for c in charset(chars) {
        let id = font.glyph_id(c);
        if id.0 == 0 {
            // The font maps it to nothing: left out of the face, not baked as the
            // `.notdef` box; the client draws what is not in a face as `?`.
            continue;
        }
        let advance = (dots.h_advance(id) * atlas::ADVANCE_PARTS)
            .round()
            .clamp(0.0, 255.0) as u8;
        let glyph = id.with_scale_and_position(size * k, ab_glyph::point(0.0, ascent * k));
        let nothing = || {
            (
                Picture {
                    w: 0,
                    h: 0,
                    rgba: Vec::new(),
                },
                [0i16; 2],
            )
        };
        let (picture, bearing) = match fine.outline_glyph(glyph) {
            Some(outline) => {
                let b = outline.px_bounds();
                let (w, h) = (
                    (b.max.x - b.min.x).ceil() as usize,
                    (b.max.y - b.min.y).ceil() as usize,
                );
                if w > 255 || h > 255 {
                    bail!("{c:?} is {w} × {h} texels at density {density}: a smaller face");
                }
                let (w, h) = (w.max(1), h.max(1));
                let mut rgba = vec![0u8; w * h * 4];
                outline.draw(|x, y, cov| {
                    let (x, y) = (x as usize, y as usize);
                    if x < w && y < h {
                        let o = (y * w + x) * 4;
                        rgba[o] = 255;
                        rgba[o + 1] = 255;
                        rgba[o + 2] = 255;
                        rgba[o + 3] = (cov * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
                    }
                });
                if rgba.chunks_exact(4).all(|p| p[3] == 0) {
                    nothing()
                } else {
                    (
                        Picture {
                            w: w as u16,
                            h: h as u16,
                            rgba,
                        },
                        [b.min.x.round() as i16, b.min.y.round() as i16],
                    )
                }
            }
            None => nothing(),
        };
        glyphs.push((c, picture, bearing, advance));
    }
    Ok((line_height as u8, ascent as u8, glyphs))
}

/// Pack the pieces, the faces (face 0, the small font, first), and the icons into one
/// atlas of `density` texels a dot: shelves of pictures sorted by height, in a texture 512
/// wide (1024 or 2048 when that is not enough), each picture a texel of space from the
/// next.
fn assemble(
    pieces: &BTreeMap<String, (Picture, [u8; 4])>,
    faces: &[RasterFace],
    icons: &BTreeMap<String, Picture>,
    density: u8,
) -> Result<Atlas> {
    // Everything to place: a name, the picture, and what to do with its cell.
    enum Slot {
        Piece(String, [u8; 4]),
        Glyph(u8, char, [i16; 2], u8),
        Icon(String),
    }
    let mut items: Vec<(Slot, Picture)> = Vec::new();
    for (name, (pic, inset)) in pieces {
        items.push((
            Slot::Piece(name.clone(), *inset),
            Picture {
                w: pic.w,
                h: pic.h,
                rgba: pic.rgba.clone(),
            },
        ));
    }
    // Face 0: the small font's cells, white with the dot as alpha, from the shared table;
    // a dot is a square of the density.
    let advance = (smallfont::ADVANCE * atlas::ADVANCE_PARTS) as u8;
    let mut small: Vec<RasterGlyph> = Vec::new();
    for (c, rows) in smallfont::GLYPHS {
        let (w, h) = (smallfont::GLYPH_W as usize, smallfont::GLYPH_ROWS);
        let mut rgba = vec![0u8; w * h * 4];
        for (y, row) in rows.iter().enumerate() {
            for x in 0..w {
                if row & (1 << (w - 1 - x)) != 0 {
                    let o = (y * w + x) * 4;
                    rgba[o..o + 4].copy_from_slice(&[255, 255, 255, 255]);
                }
            }
        }
        let dots = Picture {
            w: w as u16,
            h: h as u16,
            rgba,
        };
        small.push((*c, enlarge(&dots, density.max(1) as usize), [0, 0], advance));
    }
    small.push((
        ' ',
        Picture {
            w: 0,
            h: 0,
            rgba: Vec::new(),
        },
        [0, 0],
        advance,
    ));
    let mut face_meta: Vec<(u8, u8, u8)> =
        vec![(0, smallfont::GLYPH_H as u8 + 2, smallfont::GLYPH_H as u8)];
    for (c, pic, bearing, advance) in small {
        items.push((Slot::Glyph(0, c, bearing, advance), pic));
    }
    for (id, line_height, ascent, glyphs) in faces {
        face_meta.push((*id, *line_height, *ascent));
        for (c, pic, bearing, advance) in glyphs {
            items.push((
                Slot::Glyph(*id, *c, *bearing, *advance),
                Picture {
                    w: pic.w,
                    h: pic.h,
                    rgba: pic.rgba.clone(),
                },
            ));
        }
    }
    for (key, pic) in icons {
        items.push((
            Slot::Icon(key.clone()),
            Picture {
                w: pic.w,
                h: pic.h,
                rgba: pic.rgba.clone(),
            },
        ));
    }
    // Shelves: tallest first; deterministic because the order is the sort's and the
    // sort is stable over a deterministic sequence.
    let mut order: Vec<usize> = (0..items.len()).collect();
    order.sort_by_key(|i| std::cmp::Reverse((items[*i].1.h, items[*i].1.w)));
    let place = |width: u16| -> (u16, Vec<(u16, u16)>) {
        let mut at: Vec<(u16, u16)> = vec![(0, 0); items.len()];
        let (mut x, mut y, mut shelf) = (1u16, 1u16, 0u16);
        for &i in &order {
            let p = &items[i].1;
            if p.w == 0 || p.h == 0 {
                continue;
            }
            if x + p.w + 1 > width {
                x = 1;
                y += shelf + 1;
                shelf = 0;
            }
            at[i] = (x, y);
            x += p.w + 1;
            shelf = shelf.max(p.h);
        }
        ((y + shelf + 1).div_ceil(4) * 4, at)
    };
    let (mut width, mut height, mut at) = (512u16, 0u16, Vec::new());
    for w in [512u16, 1024, 2048] {
        let (h, a) = place(w);
        width = w;
        height = h;
        at = a;
        if h <= atlas::MAX_SIDE {
            break;
        }
    }
    if height > atlas::MAX_SIDE {
        bail!(
            "the atlas does not fit in {0} × {0}: fewer or smaller pictures",
            atlas::MAX_SIDE
        );
    }
    let mut out = Atlas {
        density: density.max(1),
        w: width,
        h: height,
        texels: vec![0u8; width as usize * height as usize * 4],
        ..Default::default()
    };
    for (id, line_height, ascent) in face_meta {
        out.faces.insert(
            id,
            Face {
                line_height,
                ascent,
                glyphs: HashMap::new(),
            },
        );
    }
    let mut names: HashMap<u32, String> = HashMap::new();
    let mut collide = |key: &str| -> Result<u32> {
        let h = atlas::hash(key);
        if let Some(other) = names.get(&h)
            && other != key
        {
            bail!("`{key}` and `{other}` hash alike; rename one");
        }
        names.insert(h, key.to_string());
        Ok(h)
    };
    for (i, (slot, pic)) in items.iter().enumerate() {
        let (x, y) = at[i];
        for row in 0..pic.h as usize {
            let src = &pic.rgba[row * pic.w as usize * 4..(row + 1) * pic.w as usize * 4];
            let o = ((y as usize + row) * width as usize + x as usize) * 4;
            out.texels[o..o + src.len()].copy_from_slice(src);
        }
        let cell = Cell {
            x,
            y,
            w: pic.w,
            h: pic.h,
        };
        match slot {
            Slot::Piece(name, inset) => {
                let h = collide(name)?;
                out.pieces.insert(
                    h,
                    Piece {
                        cell,
                        inset: *inset,
                    },
                );
            }
            Slot::Glyph(face, c, bearing, advance) => {
                out.faces
                    .get_mut(face)
                    .expect("the face was made")
                    .glyphs
                    .insert(
                        *c,
                        Glyph {
                            cell: if pic.w == 0 { Cell::default() } else { cell },
                            bearing: *bearing,
                            advance: *advance,
                        },
                    );
            }
            Slot::Icon(key) => {
                let h = collide(key)?;
                out.icons.insert(h, cell);
            }
        }
    }
    out.validate().map_err(|e| anyhow!("the atlas: {e}"))?;
    Ok(out)
}

/// The part of the built directory that is not the bundle's: the world's streamed art
/// (CONTENT.md 14), written and checked by `gm-tools art`.
const WORLD: &str = "world/";

pub fn write(bundle: &Bundle, out: &Path) -> Result<()> {
    std::fs::create_dir_all(out.join("props"))?;
    // What was there and is no longer made is removed: the directory is the build's,
    // but `world/`, which is `gm-tools art build`'s (CONTENT.md 14).
    for entry in walkdir::WalkDir::new(out).into_iter().flatten() {
        if entry.file_type().is_file() {
            let rel = entry.path().strip_prefix(out).unwrap_or(entry.path());
            let rel = rel.to_string_lossy().replace('\\', "/");
            if !bundle.files.contains_key(&rel) && !rel.starts_with(WORLD) {
                std::fs::remove_file(entry.path())?;
            }
        }
    }
    for (name, bytes) in &bundle.files {
        let path = out.join(name);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&path, bytes).with_context(|| format!("writing {}", path.display()))?;
    }
    Ok(())
}

/// The committed bundle against what the sources build: the same files, the same bytes.
fn compare(bundle: &Bundle, committed: &Path) -> Result<()> {
    let mut wrong: Vec<String> = Vec::new();
    for (name, bytes) in &bundle.files {
        match std::fs::read(committed.join(name)) {
            Ok(theirs) if theirs == *bytes => {}
            Ok(_) => wrong.push(format!("{name}: differs")),
            Err(_) => wrong.push(format!("{name}: missing")),
        }
    }
    for entry in walkdir::WalkDir::new(committed).into_iter().flatten() {
        if entry.file_type().is_file() {
            let rel = entry.path().strip_prefix(committed).unwrap_or(entry.path());
            let rel = rel.to_string_lossy().replace('\\', "/");
            if !bundle.files.contains_key(&rel) && !rel.starts_with(WORLD) {
                wrong.push(format!("{rel}: not made by the sources"));
            }
        }
    }
    if !wrong.is_empty() {
        for w in &wrong {
            eprintln!("content: {w}");
        }
        bail!(
            "the committed bundle is not what the sources build ({} file(s)); run `gm-tools content build` and commit",
            wrong.len()
        );
    }
    Ok(())
}

/// File a model's ETC2 variant beside it (MODELS.md 5.2, CONTENT.md 4): `x.gmm` gets
/// `x.etc.gmm`, and the manifest's entry names its hash so that a client fetching it checks
/// it as it checks the original.
fn file_variant(
    files: &mut BTreeMap<String, Vec<u8>>,
    file: &str,
    etc: Option<Vec<u8>>,
) -> Option<Variant> {
    let etc = etc?;
    let entry = Variant {
        sha256: sha(&etc),
        bytes: etc.len() as u32,
    };
    files.insert(gm_model::format::TextureFormat::Etc2Srgb.file_of(file), etc);
    Some(entry)
}

fn print_summary(b: &Bundle) {
    let etc: usize = b
        .files
        .iter()
        .filter(|(n, _)| n.ends_with(".etc.gmm"))
        .map(|(_, f)| f.len())
        .sum();
    let total: usize = b.files.values().map(Vec::len).sum::<usize>() - etc;
    if !b.manifest.icons.is_empty() {
        // (Before the line of the whole: scripts read that one as the last but one.)
        println!(
            "content: icon sheets of {} pictures: {}",
            b.sheet_icons,
            b.manifest
                .icons
                .iter()
                .map(|e| format!("{}x: {} bytes", e.density, e.bytes))
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
    println!(
        "content: version {}, {} templates, {} materials, {} abilities, {} sound sets, {} effect recipes in {} inks, {} creatures, {} props, {} avatars, {} overlays, {} patches, {} icons ({} baked), atlases {}, bundle {} files, {} bytes as BC1 and {} bytes of ETC2 variants beside them (a client fetches one kind)",
        b.manifest.content_version,
        b.manifest.templates.len(),
        b.manifest.materials.len(),
        b.manifest.abilities.len(),
        b.manifest.sounds.len(),
        b.manifest.fx.len(),
        b.manifest.inks.len(),
        b.manifest.creatures.len(),
        b.manifest.props.len(),
        b.manifest.avatars.len(),
        b.manifest.overlays.len(),
        b.manifest.patches.len(),
        b.atlases[0].icons.len(),
        b.baked.len(),
        b.atlases
            .iter()
            .zip(&b.manifest.atlases)
            .map(|(a, e)| format!("{}x: {} x {} ({} bytes)", a.density, a.w, a.h, e.bytes))
            .collect::<Vec<_>>()
            .join(", "),
        b.files.len(),
        total,
        etc
    );
}

fn report(b: &Bundle) {
    println!(
        "{:<20} {:<10} {:>9} {:>9} {:>9} {:>8}  icon",
        "prop", "texture", "tris", "bytes", "etc2", "reach"
    );
    for p in &b.manifest.props {
        let f = b.facts.iter().find(|(k, _)| k == &p.key).map(|(_, f)| f);
        println!(
            "{:<20} {:<10} {:>9} {:>9} {:>9} {:>8.1}",
            p.key,
            f.map_or(String::new(), |f| format!(
                "{}x{}",
                f.texture[0], f.texture[1]
            )),
            p.triangles,
            p.bytes,
            p.etc2.map_or(0, |v| v.bytes),
            f.map_or(0.0, |f| f.top)
        );
    }
    println!();
    println!(
        "{:<20} {:<16} {:<10} {:>9} {:>9} {:>9} {:>6}",
        "avatar", "model", "texture", "tris", "bytes", "etc2", "bones"
    );
    for a in &b.manifest.avatars {
        let name = a
            .file
            .trim_start_matches("avatars/")
            .trim_end_matches(".gmm");
        let f = b
            .facts
            .iter()
            .find(|(k, _)| k == &format!("avatar/{name}"))
            .map(|(_, f)| f);
        println!(
            "{:<20} {:<16} {:<10} {:>9} {:>9} {:>9} {:>6}",
            name,
            a.key,
            f.map_or(String::new(), |f| format!(
                "{}x{}",
                f.texture[0], f.texture[1]
            )),
            a.triangles,
            a.bytes,
            a.etc2.map_or(0, |v| v.bytes),
            b.avatars.get(name).map_or(0, |m| m.bone_mask.count_ones())
        );
    }
    println!();
    println!(
        "{:<20} {:<16} {:<10} {:>9} {:>9} {:>9} {:>6}",
        "overlay", "model", "texture", "tris", "bytes", "etc2", "bones"
    );
    for o in &b.manifest.overlays {
        let name = o
            .file
            .trim_start_matches("armour/")
            .trim_end_matches(".gmm");
        let f = b
            .facts
            .iter()
            .find(|(k, _)| k == &format!("overlay/{name}"))
            .map(|(_, f)| f);
        println!(
            "{:<20} {:<16} {:<10} {:>9} {:>9} {:>9} {:>6}",
            name,
            o.key,
            f.map_or(String::new(), |f| format!(
                "{}x{}",
                f.texture[0], f.texture[1]
            )),
            o.triangles,
            o.bytes,
            o.etc2.map_or(0, |v| v.bytes),
            b.overlays.get(name).map_or(0, |m| m.bone_mask.count_ones())
        );
    }
    println!();
    println!(
        "{:<24} {:<12} {:<14} {:>7} {:>9}  cover",
        "patch", "model", "body", "blocks", "bytes"
    );
    for p in &b.manifest.patches {
        let name = p
            .file
            .trim_start_matches("armour/")
            .trim_end_matches(".gmp");
        println!(
            "{:<24} {:<12} {:<14} {:>7} {:>9}  {:.1}%",
            name,
            p.key,
            p.body,
            p.blocks,
            p.bytes,
            b.patches.get(name).map_or(0.0, |p| p.coverage() * 100.0)
        );
    }
    println!();
    println!(
        "{:<20} {:<8} {:<16} {:<16} held",
        "template", "kind", "model", "icon"
    );
    for t in &b.manifest.templates {
        println!(
            "{:<20} {:<8} {:<16} {:<16} {}{}",
            t.key,
            t.kind,
            t.model.as_deref().unwrap_or("-"),
            t.icon.as_deref().map_or("- (glyph)".to_string(), |i| {
                if b.baked.iter().any(|k| k == i) {
                    format!("{i} (baked)")
                } else {
                    i.to_string()
                }
            }),
            match t.held {
                HELD_LEFT => "left",
                HELD_BACK => "back",
                HELD_EITHER => "either",
                HELD_TWO => "two",
                _ => "right",
            },
            if t.retired { "  retired" } else { "" }
        );
    }
    println!();
    println!(
        "{:<20} {:<16} {:<16} {:<16} fx",
        "ability", "icon", "prop", "sound"
    );
    for a in &b.manifest.abilities {
        println!(
            "{:<20} {:<16} {:<16} {:<16} {}",
            a.key,
            a.icon.as_deref().unwrap_or("- (glyph)"),
            a.prop.as_deref().unwrap_or("-"),
            a.sound.as_deref().unwrap_or("- (by verb)"),
            a.fx.as_deref().unwrap_or("- (by verb)")
        );
    }
    println!();
    // The sound sets (SOUND.md 2.1): a line a beat, its patch and how it is played.
    println!("{:<20} {:<12} {:<8} line", "sound set", "beat", "patch");
    for set in &b.manifest.sounds {
        for l in &set.lines {
            let mut how = vec![if l.charge {
                "pitch charge".to_string()
            } else {
                format!("pitch {}", l.pitch)
            }];
            if l.vary > 0.0 {
                how.push(format!("vary {}", l.vary));
            }
            how.push(format!("gain {}", l.gain));
            how.extend(l.at.as_ref().map(|a| format!("at {a}")));
            if !l.stop.is_empty() {
                how.push(format!("stop {}", l.stop.join(" ")));
            }
            if l.most > 0 {
                how.push(format!("most {}", l.most));
            }
            how.extend(
                l.layer
                    .as_ref()
                    .map(|y| format!("layer {} pitch {} gain {}", y.patch, y.pitch, y.gain)),
            );
            println!(
                "{:<20} {:<12} {:<8} {}",
                set.key,
                l.beat,
                l.patch,
                how.join(", ")
            );
        }
    }
    println!();
    // The effect recipes (LOOK.md 13.14): a line a layer, as the table has it; and the inks.
    println!("{:<20} {:<12} layer", "effect recipe", "beat");
    for r in &b.manifest.fx {
        if let Some(like) = &r.like {
            println!("{:<20} {:<12} like {like}", r.key, "");
        }
        for beat in &r.beats {
            if let Some(lasts) = &beat.lasts {
                println!("{:<20} {:<12} lasts {lasts}", r.key, beat.beat);
            }
            for l in &beat.layers {
                let mut fields: Vec<String> = l
                    .iter()
                    .map(|f| match f.name.as_str() {
                        "shape" => f.value.clone(),
                        name => format!("{name} {}", f.value),
                    })
                    .collect();
                // (The shape first: a field's name has a space in it, a shape has none.)
                fields.sort_by_key(|f| f.contains(' '));
                println!("{:<20} {:<12} {}", r.key, beat.beat, fields.join(", "));
            }
        }
    }
    println!();
    println!("{:<20} core, main, edge (linear light)", "ink");
    for i in &b.manifest.inks {
        println!("{:<20} {:?} {:?} {:?}", i.key, i.core, i.main, i.edge);
    }
    for p in &b.manifest.points {
        let hand = if p.left { "left" } else { "right" };
        println!(
            "point {:<14} of the {hand} hand's prop at {:?}, at rest {:?}",
            p.key, p.at, p.rest
        );
    }
    println!();
    let thin = &b.atlases[0];
    let mut faces: Vec<_> = thin.faces.iter().collect();
    faces.sort_by_key(|(id, _)| **id);
    for (id, f) in faces {
        let widest = f.glyphs.values().map(|g| g.cell.w).max().unwrap_or(0);
        let tallest = f.glyphs.values().map(|g| g.cell.h).max().unwrap_or(0);
        println!(
            "face {id}: line {} ascent {} glyphs {} (widest {widest}, tallest {tallest}, 'M' advance {})",
            f.line_height,
            f.ascent,
            f.glyphs.len(),
            f.glyphs
                .get(&'M')
                .map_or(0.0, |g| g.advance as f32 / atlas::ADVANCE_PARTS)
        );
    }
    println!(
        "atlas {} x {}: {} pieces, {} faces, {} icons; statuses with pictures: {}; portraits: {}",
        thin.w,
        thin.h,
        thin.pieces.len(),
        thin.faces.len(),
        thin.icons.len(),
        b.manifest.statuses.len(),
        b.manifest.portraits.len()
    );
    if let (Some(built), Some(entry)) = (&b.clips, &b.manifest.clips) {
        crate::clips::report(built, entry.bytes as usize, &b.stretches);
    }
    print_summary(b);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sources() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/content")
    }

    /// CONTENT.md 3.2: the official avatar of a frame in an armour class is in the bundle
    /// as a body of that frame under the avatar budgets, named by the manifest with its
    /// hash, and its portrait is baked from it, not from the mannequin.
    #[test]
    fn the_official_avatar_is_built_as_a_body_and_sits_for_its_portrait() {
        let bundle = build(&sources()).expect("the content builds");
        let striker = rig::frame_index(gm_core::vocab::ArchetypeFrame::Striker);
        let a = bundle
            .manifest
            .avatar(striker)
            .expect("the striker (avatars.toml)");
        assert_eq!(a.file, "avatars/striker.gmm");
        assert_eq!(a.key, "striker_mail");
        let bytes = &bundle.files[&a.file];
        assert_eq!(gm_model::model_id(bytes), a.sha256);
        assert_eq!(bytes.len() as u32, a.bytes);
        let model = Model::decode(bytes).expect("a model the strict reader takes");
        assert!(!model.is_prop());
        assert_eq!(model.frame, striker);
        assert_eq!(model.triangles() as u32, a.triangles);
        assert!(model.triangles() <= gm_model::limits::MAX_TRIANGLES);
        assert!(bundle.avatars.contains_key("striker"));
        assert!(bundle.baked.contains(&"portrait/striker_mail".to_string()));
        assert_eq!(
            bundle.manifest.portrait("striker"),
            Some("portrait/striker_mail")
        );
    }

    /// CONTENT.md 3.2, 5.3: nobody is a mannequin. Every frame has a look standing in for
    /// it and every body one of its own or its frame's, each with a face baked from that
    /// very model: the huntress's is not the striker's.
    #[test]
    fn every_frame_and_every_body_has_a_look_and_a_face_of_its_own_model() {
        let bundle = build(&sources()).expect("the content builds");
        let m = &bundle.manifest;
        for frame in rig::FRAMES {
            let a = m.stand_in(rig::frame_index(frame)).expect("a look");
            assert_eq!(a.frame, rig::frame_index(frame));
            let face = format!("portrait/{}", a.key);
            assert_eq!(m.portrait(rig::frame_name(frame)), Some(face.as_str()));
        }
        let pack = gm_content::load_dir(&sources(), TickRate::COMBAT).expect("the pack");
        let mut faces = BTreeMap::new();
        let atlas = &bundle.atlases[0];
        for body in &pack.bodies {
            let a = m
                .avatar_of(Some(&body.key), rig::frame_index(body.frame))
                .expect("a look");
            let icon = m.portrait(&a.key).expect("a face");
            assert_eq!(icon, format!("portrait/{}", a.key));
            let cell = atlas.icon(icon).expect("in the atlas");
            let mut picture = Vec::new();
            for y in cell.y..cell.y + cell.h {
                let at = (y as usize * atlas.w as usize + cell.x as usize) * 4;
                picture.extend_from_slice(&atlas.texels[at..at + cell.w as usize * 4]);
            }
            assert!(
                faces.insert(picture, &body.key).is_none(),
                "{} has another's face",
                body.key
            );
        }
        // (The eight, and the men of four: BODIES.md 6.10.)
        assert_eq!(faces.len(), 12);
    }

    /// CONTENT.md 3.3: an armour's overlay is in the bundle as an overlay of the frame it
    /// was cut for, under the overlay budgets, named by model and frame, with the template's
    /// `covers` in the manifest and its icon baked from it; a frame without a file has none.
    #[test]
    fn an_armour_s_overlay_is_built_for_its_frame_and_the_template_says_what_it_covers() {
        let bundle = build(&sources()).expect("the content builds");
        let striker = rig::frame_index(gm_core::vocab::ArchetypeFrame::Striker);
        {
            let (key, file) = ("robe", "armour/robe_striker.gmm");
            let o = bundle.manifest.overlay(key, striker).expect(key);
            assert_eq!(o.file, file);
            let bytes = &bundle.files[&o.file];
            assert_eq!(gm_model::model_id(bytes), o.sha256);
            assert_eq!(bytes.len() as u32, o.bytes);
            assert!(bytes.len() <= gm_model::limits::OVERLAY_MAX_FILE_BYTES);
            let model = Model::decode(bytes).expect("an overlay the strict reader takes");
            assert!(model.is_overlay() && !model.is_prop());
            assert_eq!(model.frame, striker);
            assert_eq!(model.triangles() as u32, o.triangles);
            assert!(model.triangles() <= gm_model::limits::OVERLAY_MAX_TRIANGLES);
            assert!(model.tex_w <= gm_model::limits::OVERLAY_MAX_TEXTURE);
            assert!(
                bundle.manifest.overlay(key, 0).is_none(),
                "no colossus overlay yet"
            );
            assert!(
                bundle.manifest.prop(key).is_none(),
                "an overlay is not a prop"
            );
            let t = bundle.manifest.template(key).unwrap();
            assert_eq!(t.covers, (1 << rig::bone::SPINE) | (1 << rig::bone::CHEST));
            assert_eq!(t.icon.as_deref(), Some(&*format!("item/{key}")));
            assert!(bundle.baked.contains(&format!("item/{key}")));
        }
        // The shield is a prop in the left hand, and the sword goes either way.
        assert_eq!(bundle.manifest.template("shield").unwrap().held, HELD_LEFT);
        assert_eq!(bundle.manifest.template("sword").unwrap().held, HELD_EITHER);
        assert!(bundle.manifest.prop("shield").is_some());
    }

    /// CONTENT.md 3.3, LOOK.md 6.6: a patch armour is in the bundle as a `.gmp` per official
    /// avatar it was baked for, named by model and body, covering no bone, its icon baked
    /// from its cut, and it is no overlay.
    #[test]
    fn a_patch_armour_is_built_per_body_and_is_no_overlay() {
        let bundle = build(&sources()).expect("the content builds");
        let striker = rig::frame_index(gm_core::vocab::ArchetypeFrame::Striker);
        let avatar = bundle.manifest.avatar(striker).expect("the striker");
        let body = Model::decode(&bundle.files[&avatar.file]).unwrap();
        for key in ["cuirass", "trousers"] {
            let p = bundle.manifest.patch(key, "striker_mail").expect(key);
            assert_eq!(
                p.file,
                format!("armour/{key}_striker_mail.gmm").replace(".gmm", ".gmp")
            );
            assert_eq!(p.frame, striker);
            let bytes = &bundle.files[&p.file];
            assert_eq!(gm_model::model_id(bytes), p.sha256);
            assert_eq!(bytes.len() as u32, p.bytes);
            let patch = Patch::decode(bytes).expect("a patch the strict reader takes");
            assert_eq!((patch.tex_w, patch.tex_h), (body.tex_w, body.tex_h));
            assert_eq!(patch.body, "striker_mail");
            assert_eq!(patch.blocks() as u32, p.blocks);
            assert!(patch.blocks() > 0);
            assert!(
                bundle.manifest.overlay(key, striker).is_none(),
                "a patch is no overlay"
            );
            let t = bundle.manifest.template(key).unwrap();
            assert!(t.patch);
            assert_eq!(t.covers, 0);
            assert_eq!(t.icon.as_deref(), Some(&*format!("item/{key}")));
            assert!(bundle.baked.contains(&format!("item/{key}")));
        }
        assert!(!bundle.manifest.template("robe").unwrap().patch);
        // The composite is the body's chain with the cloth in it: the same length.
        let mut texture = body.texture.clone();
        let cuirass = &bundle.patches["cuirass_striker_mail"];
        let changed = gm_model::patch::composite(&mut texture, body.tex_w, body.tex_h, &[cuirass]);
        assert_eq!(changed, cuirass.blocks());
        assert_eq!(texture.len(), body.texture.len());
        assert_ne!(texture, body.texture);
    }

    /// LOOK.md 2.2: an atlas per density, and nothing a layout counts with differs
    /// between them: the same lines, the same advances, the same things, each drawn
    /// with that many texels a dot.
    #[test]
    fn the_atlases_differ_in_texels_and_in_nothing_a_layout_counts() {
        let bundle = build(&sources()).expect("the content builds");
        assert_eq!(
            bundle.atlases.iter().map(|a| a.density).collect::<Vec<_>>(),
            DENSITIES
        );
        let thin = &bundle.atlases[0];
        for a in &bundle.atlases {
            let d = a.density as u16;
            assert_eq!(
                bundle.files[&atlas::file_name(a.density)],
                a.encode().unwrap()
            );
            assert_eq!(a.faces.len(), thin.faces.len());
            for (id, face) in &a.faces {
                let base = &thin.faces[id];
                assert_eq!(
                    (face.line_height, face.ascent, face.glyphs.len()),
                    (base.line_height, base.ascent, base.glyphs.len())
                );
                for (c, g) in &face.glyphs {
                    assert_eq!(g.advance, base.glyphs[c].advance, "face {id} {c:?}");
                }
            }
            // A capital of the text face is as tall as the face's ascent says, to a texel.
            let h = a.faces[&1].glyphs[&'H'];
            assert!(
                (h.cell.h as i32 - a.faces[&1].ascent as i32 * d as i32).abs() <= 1,
                "density {d}: H is {} texels, the ascent {} dots",
                h.cell.h,
                a.faces[&1].ascent
            );
            assert_eq!(a.icons.len(), thin.icons.len());
            for cell in a.icons.values() {
                assert_eq!((cell.w, cell.h), (atlas::ICON * d, atlas::ICON * d));
            }
            assert_eq!(a.pieces.len(), thin.pieces.len());
            for (key, piece) in &a.pieces {
                let base = &thin.pieces[key];
                assert_eq!(
                    (piece.cell.w, piece.cell.h),
                    (base.cell.w * d, base.cell.h * d)
                );
                assert_eq!(piece.inset, base.inset.map(|v| v * d as u8));
            }
        }
        // The manifest names each, and a client finds the one of its scale.
        assert_eq!(bundle.manifest.atlases.len(), DENSITIES.len());
        for scale in 1..=6u8 {
            let e = bundle
                .manifest
                .atlas(scale)
                .expect("an atlas for every scale");
            assert_eq!(e.density, scale.min(4));
            assert_eq!(e.sha256, sha(&bundle.files[&e.file]));
        }
    }

    /// LOOK.md 2.3: every face holds what it is rasterised for and the font has, each a
    /// picture and not a blank: the text face what people type and other tongues need (the
    /// `×` of a stack, the dashes, quotes and ellipsis, the accented letters), the faces
    /// of the game's own words Gaj's letters and the marks the game writes, a headline its
    /// letters; and a character the font has no glyph for is not in the face at all, so
    /// nothing is drawn as the `.notdef` box.
    #[test]
    fn the_faces_hold_the_signs_the_game_writes_and_nothing_the_font_lacks() {
        let bundle = build(&sources()).expect("the content builds");
        let skin: SkinToml = toml::from_str(
            &std::fs::read_to_string(sources().join("ui/skin.toml")).expect("skin.toml"),
        )
        .expect("skin.toml parses");
        assert_eq!(charset(Chars::All).len(), 308);
        assert_eq!(charset(Chars::Words).len(), 118);
        assert_eq!(charset(Chars::Fixed).len(), 88);
        assert_eq!(charset(Chars::Headline).len(), 70);
        for (name, id, chars) in FACES {
            let wanted: Vec<char> = charset(*chars);
            let must = match chars {
                Chars::All => "×÷°±–—…‘’“”«»éñüßčđłşő",
                Chars::Words => "×°–—…‘’“”·−•čćđšžČĆĐŠŽ",
                Chars::Fixed => "čćđšžČĆĐŠŽ'-09×−+/%",
                Chars::Headline => "AZaz09.,!?'-:",
            };
            let bytes = std::fs::read(sources().join("ui").join(&skin.font[*name].file))
                .expect("the font file");
            let font = ab_glyph::FontRef::try_from_slice(&bytes).expect("a font");
            for a in &bundle.atlases {
                let face = &a.faces[id];
                for c in must.chars() {
                    let g = face.glyphs.get(&c).unwrap_or_else(|| {
                        panic!("face {name}: no {c:?} at density {}", a.density)
                    });
                    assert!(
                        g.cell.w > 0 && g.cell.h > 0 && g.advance > 0,
                        "face {name}: {c:?} is blank at density {}",
                        a.density
                    );
                }
                for c in face.glyphs.keys() {
                    assert!(
                        wanted.contains(c),
                        "face {name}: {c:?} is not in the charset"
                    );
                    assert_ne!(font.glyph_id(*c).0, 0, "face {name}: the font has no {c:?}");
                }
                for c in &wanted {
                    assert_eq!(
                        face.glyphs.contains_key(c),
                        font.glyph_id(*c).0 != 0,
                        "face {name}: {c:?} is in the face iff the font has it"
                    );
                }
            }
        }
        // Every face of the skin is in every atlas, beside the built-in one.
        for a in &bundle.atlases {
            assert_eq!(a.faces.len(), FACES.len() + 1);
        }
    }

    /// CONTENT.md 8: the pictures painted for abilities, statuses and things go to the icon
    /// sheets, one a density, which the manifest names; the atlas keeps what a client
    /// draws before a sheet is there (the kinds' glyphs, the elements, what is baked).
    #[test]
    fn the_painted_pictures_are_in_the_icon_sheets_and_not_in_the_atlas() {
        let bundle = build(&sources()).expect("the content builds");
        assert!(bundle.sheet_icons > 0, "the bundle has painted pictures");
        assert_eq!(bundle.manifest.icons.len(), DENSITIES.len());
        let painted = |key: &str| key.starts_with("ab_") || key.starts_with("it_");
        for (entry, atlas) in bundle.manifest.icons.iter().zip(&bundle.atlases) {
            assert_eq!(entry.file, atlas::sheet_name(entry.density));
            let bytes = &bundle.files[&entry.file];
            assert_eq!(entry.sha256, sha(bytes));
            assert_eq!(entry.bytes as usize, bytes.len());
            let sheet = Atlas::decode(bytes).expect("a sheet decodes");
            assert_eq!(sheet.density, entry.density);
            assert_eq!(sheet.icons.len(), bundle.sheet_icons);
            assert!(sheet.pieces.is_empty() && sheet.faces.is_empty());
            // Every ability's picture is in the sheet and none is in the atlas; a status's
            // too; the kinds stay with the atlas.
            for a in bundle
                .manifest
                .abilities
                .iter()
                .filter_map(|a| a.icon.as_deref())
            {
                assert!(painted(a), "ability icon `{a}` is not of the sheets' names");
                assert!(sheet.icon(a).is_some(), "`{a}` is not in the sheet");
                assert!(atlas.icon(a).is_none(), "`{a}` is in the atlas too");
            }
            for s in &bundle.manifest.statuses {
                assert!(sheet.icon(&s.icon).is_some() && atlas.icon(&s.icon).is_none());
            }
            for kind in KINDS {
                assert!(atlas.icon(&format!("kind/{kind}")).is_some());
            }
        }
        assert!(
            bundle
                .manifest
                .icon_sheet(9)
                .is_some_and(|e| e.density == 4)
        );
        // An ability a newcomer meets has a picture: the eight bodies' own skills.
        for skill in [
            "charge", "bellow", "overhead", "leap", "haste", "purify", "dash", "slip",
        ] {
            let a = bundle.manifest.abilities.iter().find(|a| a.key == skill);
            assert!(
                a.is_some_and(|a| a.icon.is_some()),
                "{skill} has no picture"
            );
        }
    }

    /// CONTENT.md 3 and 5.2, SOUND.md 2.1: the sound sets are in the manifest as the table
    /// has them, a set for every verb, each line's patch one of the synthesiser's; the first
    /// kit's rows name their own (since AP6a), and the second kit's (the Soldier's, since
    /// AP6b), every other row none (each heard by its verbs' sets: today's sound, as data).
    #[test]
    fn the_sound_sets_are_in_the_manifest() {
        use gm_model::sound::{Beat, Cue, VERBS};
        let bundle = build(&sources()).expect("the content builds");
        let m = &bundle.manifest;
        for verb in VERBS {
            let set = m
                .sound_set(&format!("verb/{verb}"))
                .unwrap_or_else(|| panic!("no set of {verb}"));
            for l in &set.lines {
                assert!(Beat::named(&l.beat).is_some(), "{verb}: {}", l.beat);
                assert!(Cue::named(&l.patch).is_some(), "{verb}: {}", l.patch);
            }
        }
        let strike = &m.sound_set("verb/melee_arc").unwrap().lines[0];
        assert_eq!(
            (strike.beat.as_str(), strike.patch.as_str(), strike.vary),
            ("strike", "swing", 0.08)
        );
        let named: Vec<(&str, &str)> = m
            .abilities
            .iter()
            .filter_map(|a| Some((a.key.as_str(), a.sound.as_deref()?)))
            .collect();
        let kit = [
            "staff",
            "firebolt",
            "parry",
            "haste",
            "fireball",
            "kick",
            "flame_burst",
            "fire_blow",
            "seal_of_silence",
            "sword",
            "sword_2",
            "sword_3",
            "thrust",
            "shield_bash",
            "shield_wall",
            "overhead",
            "illusion_slash",
            "break_armor",
            "fists",
            "fists_2",
            "knife",
            "musket",
            "carbine",
        ];
        assert_eq!(named.len(), kit.len(), "{named:?}");
        for (key, set) in &named {
            assert!(kit.contains(key) && key == set, "{key}: {set}");
            assert!(m.sound_set(set).is_some(), "{set}");
        }
        let file = Manifest::decode(&bundle.files["manifest.gmc"]).expect("it decodes");
        assert_eq!(file.sounds, m.sounds);
    }

    /// CONTENT.md 5.1: a sound set that names what does not exist fails the build (the
    /// sentences that name the rows are gm-content's, and its tests hold each).
    #[cfg(unix)]
    #[test]
    fn a_sound_set_s_unknown_name_fails_the_build() {
        let dir = std::env::temp_dir().join(format!("gm-sounds-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for entry in std::fs::read_dir(sources()).unwrap() {
            let entry = entry.unwrap();
            if entry.file_name() != "sounds.toml" {
                std::os::unix::fs::symlink(entry.path(), dir.join(entry.file_name())).unwrap();
            }
        }
        // (`fire_charge` until it was made, AP7a: a name no patch will have.)
        let table = std::fs::read_to_string(sources().join("sounds.toml")).unwrap()
            + "\n[[set]]\nkey = \"test/unknown\"\ncast = { patch = \"not_a_patch\" }\n";
        std::fs::write(dir.join("sounds.toml"), table).unwrap();
        let err = build(&dir).err().expect("refused");
        assert!(err.to_string().contains("1 problem(s)"), "{err:#}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// LOOK.md 13.14 (2027-01-01, the second half of the skills joined): nothing of the game
    /// draws on the floor. No recipe of the built content has, at any beat, a shape that lies on
    /// the ground (a `sector`, the `edges` of an arc) or stands on it as a rim (a `wall`, a
    /// `band`) at a body's feet or where a bolt ended and an area lies, unless it is lifted a
    /// hand's breadth and more over it (Whirlwind's sweep is at the waist). The marker shown
    /// while a player chooses a place is no recipe's beat and is not meant.
    #[test]
    fn no_recipe_draws_on_the_floor() {
        use gm_model::fx::{Anchor, Beat, Layer, Shape};
        const HAND: f32 = 4.0;
        let bundle = build(&sources()).expect("the content builds");
        let mut on_the_floor = Vec::new();
        for r in &bundle.manifest.fx {
            for b in &r.beats {
                let beat = Beat::named(&b.beat).unwrap_or_else(|| panic!("{}: {}", r.key, b.beat));
                for l in &b.layers {
                    let fields: Vec<(&str, &str)> = l
                        .iter()
                        .map(|f| (f.name.as_str(), f.value.as_str()))
                        .collect();
                    let read = Layer::parse(&fields, beat, b.lasts.is_some());
                    let layer = read.unwrap_or_else(|p| panic!("{}: {}: {p}", r.key, b.beat));
                    let low = matches!(layer.at, Anchor::Feet | Anchor::Impact);
                    let of_the_floor = matches!(
                        layer.shape,
                        Shape::Sector | Shape::Edges | Shape::Wall | Shape::Band
                    );
                    if low && of_the_floor && layer.lift[0] < HAND {
                        on_the_floor.push(format!("{} {}: {:?}", r.key, b.beat, layer.shape));
                    }
                }
            }
        }
        assert!(on_the_floor.is_empty(), "{on_the_floor:#?}");
    }

    /// CONTENT.md 3 and 5.2, LOOK.md 13.14: the effect recipes and their inks are in the
    /// manifest as the table has them, a recipe for every verb, every layer one the
    /// client's reader reads; one row names a recipe of its own, Frost Breath (2026-12-27:
    /// fifteen layers of particles and glints and the ink `water`), every other is drawn
    /// by its verbs' recipes (the look of before the table, as data).
    #[test]
    fn the_effect_recipes_are_in_the_manifest() {
        use gm_model::fx::{Beat, Layer};
        use gm_model::sound::VERBS;
        let bundle = build(&sources()).expect("the content builds");
        let m = &bundle.manifest;
        for verb in VERBS {
            assert!(
                m.recipe(&format!("verb/{verb}")).is_some(),
                "no recipe of {verb}"
            );
        }
        let mut layers = 0;
        for r in &m.fx {
            assert!(
                r.like.as_ref().is_none_or(|l| m.recipe(l).is_some()),
                "{}",
                r.key
            );
            for b in &r.beats {
                let beat = Beat::named(&b.beat).unwrap_or_else(|| panic!("{}: {}", r.key, b.beat));
                assert_eq!(b.lasts.is_some(), !beat.lasting(), "{}: {}", r.key, b.beat);
                for l in &b.layers {
                    let fields: Vec<(&str, &str)> = l
                        .iter()
                        .map(|f| (f.name.as_str(), f.value.as_str()))
                        .collect();
                    let read = Layer::parse(&fields, beat, b.lasts.is_some());
                    let layer = read.unwrap_or_else(|p| panic!("{}: {}: {p}", r.key, b.beat));
                    for ink in &layer.ink {
                        let keys = ink.chosen.map_or(vec![ink.key.clone()], |c| c.inks());
                        for key in keys {
                            assert!(m.inks.iter().any(|i| i.key == key), "{}: ink {key}", r.key);
                        }
                    }
                    layers += 1;
                }
            }
        }
        assert_eq!((m.fx.len(), layers, m.inks.len()), (123, 939, 68));
        // A blow with no recipe of its own is drawn by its kind's, which shows no wind-up; one of
        // nobody knows what falls dully; a spark's rays run out in 0.22 s.
        for kind in ["slash", "pierce", "blunt"] {
            let recipe = m.recipe(&format!("blow/{kind}")).expect(kind);
            let beats: Vec<&str> = recipe.beats.iter().map(|b| b.beat.as_str()).collect();
            assert_eq!(beats, ["strike", "hit"], "{kind}");
        }
        let melee = m.recipe("verb/melee_arc").unwrap();
        assert_eq!(melee.like.as_deref(), Some("blow/blunt"));
        assert!(melee.beats.is_empty());
        let hit = &m.recipe("base").unwrap().beats[0];
        assert_eq!(
            (hit.beat.as_str(), hit.lasts.as_deref()),
            ("hit", Some("0.22"))
        );
        let own: Vec<(&str, &str)> = m
            .abilities
            .iter()
            .filter_map(|a| Some((a.key.as_str(), a.fx.as_deref()?)))
            .collect();
        let finished = [
            "sword",
            "hammer",
            "staff",
            "dagger",
            "crossbow",
            "firebolt",
            "ice_shard",
            "stone_throw",
            "shadow_dart",
            "spark",
            "shield_wall",
            "parry",
            "brace",
            "dash",
            "leap",
            "charge",
            "blink",
            "overhead",
            "stomp",
            "fortify",
            "frost_nova",
            "haste",
            "thunderclap",
            "vanish",
            "slip",
            "poison_cloud",
            "fireball",
            "mend",
            "sanctuary",
            "war_standard",
            "maul",
            "quake",
            "musket",
            "kick",
            "shield_bash",
            "throwing_knife",
            "sword_2",
            "sword_3",
            "dagger_2",
            "dagger_3",
            "knife",
            "pistol",
            "carbine",
            "greatsword",
            "bellow",
            "slam",
            "briar",
            "entangle",
            "axe",
            "spear",
            "bow",
            "wand",
            "mace",
            "katana",
            "claymore",
            "greataxe",
            "warhammer",
            "scythe",
            "thorn",
            "flame_burst",
            "briar_burst",
            "gust",
            "staff_sweep",
            "pommel",
            "thrust",
            "hammer_sweep",
            "volley",
            "fists",
            "fists_2",
            "knife_hands",
            "force_blow",
            "fire_blow",
            "water_blow",
            "grass_blow",
            "electric_blow",
            "ground_blow",
            "air_blow",
            "chill_wave",
            "static",
            "illusion_slash",
            "tiger_roar",
            "whirlwind",
            "deadeye",
            "dispel",
            "purify",
            "break_armor",
            "primal_rage",
            "will_of_steel",
            "earthshaker",
            "tail_wind",
            "shadow_slash",
            "arrow_rain",
            "venom_bolt",
            "seal_of_silence",
            "drill",
            "venom_thorn",
            "tremor",
            "hurled_stone",
        ];
        assert_eq!(own, finished.map(|key| (key, key)));
        for key in finished {
            let recipe = m.recipe(key).expect(key);
            let beats: Vec<&str> = recipe.beats.iter().map(|b| b.beat.as_str()).collect();
            // (What a body puts on itself is let go at once and strikes nobody.)
            let has: &[&str] = match key {
                "will_of_steel" | "haste" | "fortify" | "blink" | "vanish" | "slip" => &["release"],
                // (A bolt flies, and bursts where it lands.)
                "fireball" | "firebolt" | "ice_shard" | "stone_throw" | "fire_blow"
                | "water_blow" | "ground_blow" | "hurled_stone" | "shadow_dart" | "spark"
                | "thorn" | "wand" | "force_blow" | "air_blow" | "electric_blow" | "grass_blow"
                | "venom_thorn" => &["cast", "travel", "impact", "hit"],
                // (Areas that lie a while; the spring strikes nobody.)
                "briar" => &["cast", "release", "hit", "pulse", "ends", "stands"],
                "sanctuary" => &["cast", "release", "pulse", "ends", "stands"],
                "primal_rage" | "war_standard" | "tail_wind" => &["cast", "release"],
                // (Whom it struck is told by the status it left.)
                "tiger_roar" => &["release", "caught"],
                // (A blow's own beat; and what is struck or shot shows no gathering.)
                "whirlwind" | "staff_sweep" => &["strike", "hit"],
                // (Bolts, and what an arrow carries to its place.)
                "deadeye" | "venom_bolt" => &["cast", "travel", "hit"],
                "poison_cloud" => &[
                    "cast", "release", "travel", "hit", "pulse", "ends", "stands",
                ],
                "slam" | "arrow_rain" => &["release", "hit"],
                // (A warning, and the blast when it is over; the second is the first's look.)
                "quake" => &["release", "ends", "stands"],
                "tremor" => &[],
                // (A gift is no blow: it is seen on whom it came to. Dispel is a bolt.)
                "mend" => &["cast", "release", "travel", "impact_body"],
                "purify" => &["cast", "release"],
                "dispel" => &["cast", "travel", "impact_body", "hit", "caught"],
                "pommel" => &["hit"],
                // (As its kind's: `blow/slash`, `blow/pierce`.)
                "sword" | "thrust" => &[],
                "sword_2" | "sword_3" => &["strike", "hit"],
                "katana" | "claymore" | "greatsword" | "scythe" | "axe" | "greataxe" => {
                    &["strike", "hit"]
                }
                // (The short blades, the spear and the fists, 2027-01-01.)
                "dagger" | "dagger_2" | "dagger_3" | "spear" | "fists" => &["strike", "hit"],
                "knife" | "knife_hands" => &[],
                "fists_2" => &["strike"],
                "staff" | "mace" | "hammer" | "hammer_sweep" | "warhammer" => &["strike", "hit"],
                // (A creature's are read before they fall.)
                "maul" | "drill" => &["windup", "strike", "hit"],
                "break_armor" | "shadow_slash" => &["windup", "strike", "hit"],
                "throwing_knife" | "illusion_slash" => &["cast", "travel", "hit"],
                // (A shot leaves what the body holds, flies, and ends in a body or the world.)
                "bow" | "volley" | "crossbow" | "musket" | "carbine" => {
                    &["release", "travel", "impact", "hit"]
                }
                // (It hits as the carbine it is like.)
                "pistol" => &["release", "travel"],
                // (The body's own moves; a guard speaks when it is struck.)
                "dash" => &["release", "mark", "pulse", "ends"],
                "leap" => &["release", "ends"],
                "charge" => &["release", "hit", "mark", "pulse", "ends"],
                "overhead" => &["windup", "strike", "hit"],
                "kick" | "shield_bash" => &["strike", "hit"],
                "bellow" => &["cast", "release", "caught"],
                "shield_wall" => &["hit", "caught"],
                "brace" => &["caught"],
                "parry" => &["parried"],
                // (The vines on whom Entangle roots are `status/root`'s.)
                _ => &["cast", "release", "hit"],
            };
            assert_eq!(beats, has, "{key}");
        }
        let file = Manifest::decode(&bundle.files["manifest.gmc"]).expect("it decodes");
        assert_eq!((&file.fx, &file.inks), (&m.fx, &m.inks));
    }

    /// CONTENT.md 5.1: a recipe that names what does not exist fails the build (the
    /// sentences that name the rows are gm-content's, and its tests hold each).
    #[cfg(unix)]
    #[test]
    fn a_recipe_s_unknown_name_fails_the_build() {
        let dir = std::env::temp_dir().join(format!("gm-fx-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for entry in std::fs::read_dir(sources()).unwrap() {
            let entry = entry.unwrap();
            if entry.file_name() != "fx.toml" {
                std::os::unix::fs::symlink(entry.path(), dir.join(entry.file_name())).unwrap();
            }
        }
        let table = std::fs::read_to_string(sources().join("fx.toml")).unwrap()
            + "\n[[fx]]\nkey = \"firebolt\"\n[fx.impact]\nlasts = 0.3\nlayers = [{ shape = \"sphere\", at = \"impact\" }]\n";
        std::fs::write(dir.join("fx.toml"), table).unwrap();
        let err = build(&dir).err().expect("refused");
        assert!(err.to_string().contains("1 problem(s)"), "{err:#}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A piece's finer picture is the piece's own size times the density, or refused; one
    /// that is missing is the first picture enlarged.
    #[test]
    fn a_denser_picture_must_be_the_same_picture_finer() {
        let base = Picture {
            w: 2,
            h: 1,
            rgba: vec![1, 2, 3, 255, 9, 8, 7, 255],
        };
        let big = enlarge(&base, 2);
        assert_eq!((big.w, big.h), (4, 2));
        assert_eq!(&big.rgba[..8], &[1, 2, 3, 255, 1, 2, 3, 255]);
        assert_eq!(&big.rgba[24..], &[9, 8, 7, 255, 9, 8, 7, 255]);
        let dir = sources().join("ui");
        let lock = dir.join("lock.png");
        assert_eq!(dense_path(&lock, 3), dir.join("lock@3x.png"));
        // The padlock has finer pictures of its own (a piece with a curve: LOOK.md 2.2);
        // asked for against a base of another size they are refused.
        assert!(dense_picture(&lock, &base, 2).is_err());
        // A piece of straight lines has the one picture, and is enlarged.
        assert!(!dense_path(&dir.join("window.png"), 2).is_file());
        let missing = dir.join("no_such_piece.png");
        assert_eq!(dense_picture(&missing, &base, 3).unwrap().w, 6);
    }

    /// LOOK.md 6.3: the fist holds a blade across the forearm, and what a row's fit lays
    /// along the arm points where the arm does.
    #[test]
    fn a_blade_stands_across_the_arm_and_a_crossbow_along_it() {
        use gm_core::sim::anim;
        let bundle = build(&sources()).expect("the content builds");
        let frame = gm_core::vocab::ArchetypeFrame::Striker;
        let pivots = rig::rest_pivots(frame);
        // The far end of a prop: its vertex furthest from the grip.
        let tip = |key: &str| {
            let m = &bundle.props[key];
            (0..m.vertices.len())
                .map(|i| m.position(i))
                .max_by(|a, b| a.length().partial_cmp(&b.length()).unwrap())
                .unwrap()
                .normalize()
        };
        let aimed = |key: &str, state: u8| {
            let pose = gm_model::anim::pose(&gm_model::anim::AnimInput {
                state,
                t: 0.0,
                hips_z: 29.0,
                ..Default::default()
            });
            let skin = gm_model::skin_matrices(&pivots, rig::ALL_BONES, &pose);
            // (Each by its row of grips.toml: a haft through the fist, a bore along the
            // knuckles. These are the arm's own poses, without the holds' stances.)
            let grips = &bundle.clips.as_ref().expect("the set").set;
            let grip = grips.grip_of(key).expect("a row");
            let rig = gm_model::grip::Rig {
                pivots: &pivots,
                mask: rig::ALL_BONES,
                hull: Default::default(),
                hands: None,
            };
            let attach = grip.attach(false, &rig, &skin);
            let arm = (skin[rig::bone::HAND_R].transform_point3(pivots[rig::bone::HAND_R])
                - skin[rig::bone::FOREARM_R].transform_point3(pivots[rig::bone::FOREARM_R]))
            .normalize();
            (attach.transform_vector3(tip(key)).normalize(), arm)
        };
        // Standing: the sword's blade points ahead, nowhere near the line of the arm.
        let (blade, arm) = aimed("sword", anim::IDLE);
        assert!(blade.x > 0.85, "the blade points ahead: {blade:?}");
        assert!(
            blade.dot(arm).abs() < 0.45,
            "and across the arm: {}",
            blade.dot(arm)
        );
        // Casting: the staff is raised, the crossbow levelled along the arm.
        let (staff, _) = aimed("staff", anim::CAST);
        assert!(staff.z > 0.7, "the staff stands up: {staff:?}");
        let (bow, arm) = aimed("crossbow", anim::CAST);
        assert!(
            bow.dot(arm) > 0.9 && bow.x > 0.9,
            "levelled: {bow:?} along {arm:?}"
        );
        let (bow, _) = aimed("crossbow", anim::IDLE);
        assert!(bow.z < -0.8, "carried muzzle down: {bow:?}");
    }
}
