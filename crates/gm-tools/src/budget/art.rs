//! The art budget (PLAN.md 2.6, `budgets.toml [art]`): what a first session streams behind the
//! title, measured from the files a client would fetch, a share at a time, for the desktop and
//! for the phone. A file that does not exist yet weighs nothing; it is counted from the day it
//! is committed. Of the world's pack a first session is charged what its maps wear ([`wear`],
//! CONTENT.md 4.1); what no map of a first session names is measured beside it.

mod wear;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use gm_model::format::TextureFormat;
use gm_model::worldpack::{self, Pack};
use serde::Deserialize;

use super::{Budgets, Report};

/// `[art]`. A key this struct does not know is an error: a misspelt cap would gate nothing.
/// The fields nothing here reads belong to the gates that can measure them (budgets.toml
/// says which); they are parsed so that a missing one is an error too.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
pub struct ArtBudget {
    pub max_session_bytes_desktop: u64,
    pub max_session_bytes_phone: u64,
    pub max_world_bytes_desktop: u64,
    pub max_world_bytes_phone: u64,
    pub max_characters_bytes_desktop: u64,
    pub max_characters_bytes_phone: u64,
    /// Bodies a first session meets, and how many of them are seen in all they can wear.
    pub first_session_bodies: usize,
    pub first_session_wardrobes: usize,
    // A share whose number its area has not set yet: until then the session's cap is what
    // holds it.
    pub max_icons_bytes_desktop: Option<u64>,
    pub max_icons_bytes_phone: Option<u64>,
    pub max_title_bytes_desktop: u64,
    pub max_title_bytes_phone: u64,
    /// Built maps a first session does not visit; every other map is counted.
    pub maps_not_in_first_session: Vec<String>,
    pub max_textures: usize,
    pub max_zone_textures: u64,
    pub texture_side_desktop: u64,
    pub texture_side_phone: u64,
    pub max_zone_texture_vram_desktop: u64,
    pub max_zone_texture_vram_phone: u64,
    pub max_scenery_models: usize,
    pub max_scenery_triangles: u64,
    pub max_scenery_triangles_hero: u64,
    pub max_scenery_texture: u32,
    pub max_scenery_texture_hero: u32,
    pub max_scenery_file_bytes: u64,
    pub max_fixtures_bytes: u64,
    pub max_zone_scenery_instances: u64,
    pub max_zone_scenery_triangles_desktop: u64,
    pub max_zone_scenery_triangles_phone: u64,
    pub max_map_bytes: u64,
    pub max_rss_bytes_desktop: u64,
    pub max_store_bytes_desktop: u64,
    pub max_store_bytes_phone: u64,
    pub min_fps_reference: u64,
    pub max_software_frame_ms_720p: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tier {
    Desktop,
    Phone,
}

impl Tier {
    fn name(self) -> &'static str {
        match self {
            Tier::Desktop => "desktop",
            Tier::Phone => "phone",
        }
    }
}

/// Who answers for a file. A new share is a variant here, its two keys in `[art]` and its
/// line in `Share::of`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Share {
    /// What a first session's maps wear of the world's pack (tiles, scenery), the maps
    /// themselves and the pack's index ([`World`]).
    World,
    /// Bodies, what they wear and what they hold, and the clips that move them.
    Characters,
    /// The icon sheets, `icons*.gma`.
    Icons,
    /// What the title and the screens are drawn with: the manifest and the skin's atlases
    /// (the faces are in them), as one client fetches them. Its cap is `[content]
    /// max_bundle_bytes`. Anything no other share claims lands here, so that nothing goes
    /// uncounted; a test holds the committed bundle to files that belong.
    Interface,
}

impl Share {
    const ALL: [Share; 4] = [
        Share::World,
        Share::Characters,
        Share::Icons,
        Share::Interface,
    ];

    fn name(self) -> &'static str {
        match self {
            Share::World => "world",
            Share::Characters => "characters",
            Share::Icons => "icons",
            Share::Interface => "interface",
        }
    }

    /// Of a file of the content bundle, by its path under `assets/built/content`.
    fn of(rel: &str) -> Share {
        match rel.split_once('/') {
            Some(("world", _)) => Share::World,
            Some(("avatars" | "armour" | "props", _)) => Share::Characters,
            None if rel == "clips.gmk" => Share::Characters,
            None if atlas(rel, "icons").is_some() => Share::Icons,
            _ => Share::Interface,
        }
    }

    fn cap(self, budgets: &Budgets, tier: Tier) -> Option<u64> {
        let b = &budgets.art;
        let (desktop, phone) = match self {
            Share::World => (
                Some(b.max_world_bytes_desktop),
                Some(b.max_world_bytes_phone),
            ),
            Share::Characters => (
                Some(b.max_characters_bytes_desktop),
                Some(b.max_characters_bytes_phone),
            ),
            Share::Icons => (b.max_icons_bytes_desktop, b.max_icons_bytes_phone),
            Share::Interface => {
                let cap = Some(budgets.content.max_bundle_bytes);
                (cap, cap)
            }
        };
        match tier {
            Tier::Desktop => desktop,
            Tier::Phone => phone,
        }
    }
}

/// The density of `<stem>.gma` (one) or `<stem>N.gma`.
fn atlas(name: &str, stem: &str) -> Option<u32> {
    match name.strip_prefix(stem)?.strip_suffix(".gma")? {
        "" => Some(1),
        n => n.parse().ok(),
    }
}

/// A built file: its path under the directory it was found in, and its bytes.
type File = (String, u64);

fn files(dir: &Path) -> Result<Vec<File>> {
    let mut out = Vec::new();
    if !dir.exists() {
        return Ok(out);
    }
    for entry in walkdir::WalkDir::new(dir).sort_by_file_name() {
        let entry = entry?;
        if entry.file_type().is_file() {
            let rel = entry.path().strip_prefix(dir)?;
            out.push((
                rel.to_string_lossy().replace('\\', "/"),
                entry.metadata()?.len(),
            ));
        }
    }
    Ok(out)
}

/// Whether a file's name carries a mark between its stem and its extension: `etc` (the
/// variant for a GPU without BC, MODELS.md 5.2) or `hi` (a tile's finest level).
fn marked(rel: &str, mark: &str) -> bool {
    let name = rel.rsplit('/').next().unwrap_or(rel);
    let parts: Vec<&str> = name.split('.').collect();
    parts.len() > 2 && parts[1..parts.len() - 1].contains(&mark)
}

/// Whether a client of the tier ever fetches this file of the bundle, atlases aside: the
/// desktop takes the BC1 files, the phone their ETC2 variants (the original where there is
/// none, a cutout or a patch) and no tile's finest level.
fn fetched(rel: &str, tier: Tier, names: &BTreeSet<&str>) -> bool {
    match tier {
        Tier::Desktop => !marked(rel, "etc"),
        Tier::Phone if marked(rel, "hi") => false,
        Tier::Phone if marked(rel, "etc") => true,
        Tier::Phone => rel
            .rsplit_once('.')
            .is_none_or(|(stem, ext)| !names.contains(format!("{stem}.etc.{ext}").as_str())),
    }
}

/// The atlas bytes one client fetches at the most: of the skin the thinnest and the one of
/// its scale, of the icons the one of its scale, which on a phone is always the second.
fn atlas_bytes(content: &[File], stem: &str, tier: Tier) -> u64 {
    let sheets: Vec<(u32, u64)> = content
        .iter()
        .filter_map(|(rel, n)| Some((atlas(rel, stem)?, *n)))
        .collect();
    let of = |d: u32| sheets.iter().find(|s| s.0 == d).map(|s| s.1);
    let largest = |from: u32| {
        sheets
            .iter()
            .filter(|s| s.0 >= from)
            .map(|s| s.1)
            .max()
            .unwrap_or(0)
    };
    match (stem, tier) {
        ("icons", Tier::Phone) => of(2).unwrap_or_else(|| largest(1)),
        ("icons", Tier::Desktop) => largest(1),
        _ => of(1).unwrap_or(0) + largest(2),
    }
}

fn is_worn(rel: &str) -> bool {
    rel.starts_with("avatars/") || rel.starts_with("armour/")
}

/// The most a first session fetches of `avatars/` and `armour/`: nobody meets every body, or
/// every body in every armour, so the heaviest bodies of a session are charged and the
/// heaviest wardrobes (`armour/<model>_<body>.*`, all that one body can wear).
fn worn_bytes(worn: &[File], b: &ArtBudget) -> u64 {
    let heaviest = |mut bytes: Vec<u64>, n: usize| -> u64 {
        bytes.sort_unstable_by(|a, b| b.cmp(a));
        bytes.iter().take(n).sum()
    };
    let mut bodies = Vec::new();
    let mut wardrobes: BTreeMap<&str, u64> = BTreeMap::new();
    for (rel, n) in worn {
        match rel.strip_prefix("armour/") {
            None => bodies.push(*n),
            Some(name) => {
                let stem = name.split('.').next().unwrap_or(name);
                let body = stem.rsplit_once('_').map_or(stem, |(_, body)| body);
                *wardrobes.entry(body).or_default() += n;
            }
        }
    }
    heaviest(bodies, b.first_session_bodies)
        + heaviest(wardrobes.into_values().collect(), b.first_session_wardrobes)
}

/// A built map: its `.bsp` and `.lit` together, and what it makes a client fetch of the
/// world's pack, or why no client loads it.
struct Map {
    name: String,
    bytes: u64,
    wears: Result<wear::Wears, String>,
}

/// Every built map, by name, read as a client reads it (`pack`: the index it would have).
fn maps(built: &Path, pack: Option<&Pack>) -> Result<Vec<Map>> {
    let all = files(built)?;
    let mut out = Vec::new();
    for (rel, bsp) in &all {
        let Some(name) = rel.strip_suffix(".bsp") else {
            continue;
        };
        let lit = format!("{name}.lit");
        let lit = all.iter().find(|f| f.0 == lit).map_or(0, |f| f.1);
        let path = built.join(rel);
        let bytes = fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
        out.push(Map {
            name: name.to_owned(),
            bytes: bsp + lit,
            wears: gm_bsp::Bsp::parse(&bytes)
                .map(|bsp| wear::Wears::of(&bsp, pack))
                .map_err(|e| e.to_string()),
        });
    }
    Ok(out)
}

/// The pack's index as a client reads it (`Pack::decode`): `None` where there is none, the
/// reason where a client would refuse it.
fn index(content_dir: &Path) -> Result<Option<Result<Pack, String>>> {
    let path = content_dir.join("world").join(worldpack::FILE);
    if !path.is_file() {
        return Ok(None);
    }
    let bytes = fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
    Ok(Some(Pack::decode(&bytes).map_err(|e| e.to_string())))
}

/// Where the fixtures' models lie in the world's pack.
const FIXTURES: &str = "fixtures/";

/// The files of a tile a client of the tier asks for (`art::stream`, `art::file`): the base
/// chain and the level above it in BC1 on a desktop, the base chain in ETC2 on a phone.
fn tile_files(tile: &str, tier: Tier) -> Vec<String> {
    match tier {
        Tier::Desktop => [false, true]
            .map(|hi| worldpack::file_name(tile, hi, TextureFormat::Bc1Srgb))
            .into(),
        Tier::Phone => vec![worldpack::file_name(tile, false, TextureFormat::Etc2Srgb)],
    }
}

/// The file of a scenery model a client of the tier asks for (`Scenery::ask`): on a phone
/// its ETC2 variant where the pack has one (a cutout has none), the BC1 file otherwise.
fn model_file(key: &str, tier: Tier, pack: &BTreeMap<&str, u64>) -> String {
    let etc = format!("scenery/{key}.etc.gmm");
    if tier == Tier::Phone && pack.contains_key(etc.as_str()) {
        etc
    } else {
        format!("scenery/{key}.gmm")
    }
}

/// The world's share of a first session on one tier, by its parts, and what the pack holds
/// that no first session asks for: each a count and its bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct World {
    tiles: (usize, u64),
    scenery: (usize, u64),
    /// The fixtures' models (CONTENT.md 14.8), all of them: the dungeon, which a first session
    /// goes down to, has a door and a chest of each kind there is.
    fixtures: (usize, u64),
    maps: (usize, u64),
    index: u64,
    rest_tiles: (usize, u64),
    rest_scenery: (usize, u64),
    /// Files of `world/` that are no tile, no model and not the index.
    rest_other: (usize, u64),
}

impl World {
    /// The maps not in `maps_not_in_first_session`, what they wear as the tier fetches it,
    /// each file once (a tile or a model two maps name is fetched once a session), and the
    /// index, which every client reads before its first map. The rest is what the tier
    /// would fetch of the pack if it went everywhere: a phone never asks for a tile's level
    /// above the base chain or a model of the `detail` tier.
    fn of(
        content: &[File],
        maps: &[Map],
        b: &ArtBudget,
        tier: Tier,
        detail: &BTreeSet<String>,
    ) -> World {
        let pack: BTreeMap<&str, u64> = content
            .iter()
            .filter_map(|(rel, n)| Some((rel.strip_prefix("world/")?, *n)))
            .collect();
        let weigh = |names: &[String]| -> u64 {
            names
                .iter()
                .filter_map(|name| pack.get(name.as_str()))
                .sum()
        };
        let first: Vec<&Map> = maps
            .iter()
            .filter(|m| !b.maps_not_in_first_session.contains(&m.name))
            .collect();
        let worn: Vec<&wear::Wears> = first.iter().filter_map(|m| m.wears.as_ref().ok()).collect();
        let tiles: BTreeSet<&str> = worn
            .iter()
            .flat_map(|w| w.tiles.iter().map(String::as_str))
            .collect();
        let models: BTreeSet<&str> = worn
            .iter()
            .flat_map(|w| &w.models)
            .filter(|(_, phone)| tier == Tier::Desktop || **phone)
            .map(|(key, _)| key.as_str())
            .collect();
        let tiles_bytes = |tiles: &BTreeSet<&str>| -> u64 {
            tiles.iter().map(|t| weigh(&tile_files(t, tier))).sum()
        };
        let models_bytes = |models: &BTreeSet<&str>| -> u64 {
            models
                .iter()
                .map(|k| weigh(&[model_file(k, tier, &pack)]))
                .sum()
        };
        // What the pack holds: tiles by their files' names, models by their keys.
        let stem = |name: &str| name.split('.').next().unwrap_or(name).to_owned();
        let pack_tiles: BTreeSet<String> = pack
            .keys()
            .filter(|r| !r.contains('/') && r.ends_with(".gmt"))
            .map(|r| stem(r))
            .collect();
        let pack_models: BTreeSet<String> = pack
            .keys()
            .filter_map(|r| r.strip_prefix("scenery/"))
            .filter(|name| name.ends_with(".gmm"))
            .map(stem)
            .collect();
        let rest_tiles: BTreeSet<&str> = pack_tiles
            .iter()
            .map(String::as_str)
            .filter(|t| !tiles.contains(t))
            .collect();
        let rest_models: BTreeSet<&str> = pack_models
            .iter()
            .map(String::as_str)
            .filter(|k| !models.contains(k))
            .filter(|k| tier == Tier::Desktop || !detail.contains(*k))
            .collect();
        let names: BTreeSet<&str> = content.iter().map(|f| f.0.as_str()).collect();
        let fixtures: Vec<u64> = pack
            .iter()
            .filter(|(r, _)| r.starts_with(FIXTURES) && r.ends_with(".gmm"))
            .filter(|(r, _)| fetched(&format!("world/{r}"), tier, &names))
            .map(|(_, n)| *n)
            .collect();
        let other: Vec<u64> = pack
            .iter()
            .filter(|(r, _)| **r != worldpack::FILE)
            .filter(|(r, _)| !(!r.contains('/') && r.ends_with(".gmt")))
            .filter(|(r, _)| {
                !((r.starts_with("scenery/") || r.starts_with(FIXTURES)) && r.ends_with(".gmm"))
            })
            .filter(|(r, _)| fetched(&format!("world/{r}"), tier, &names))
            .map(|(_, n)| *n)
            .collect();
        World {
            tiles: (tiles.len(), tiles_bytes(&tiles)),
            scenery: (models.len(), models_bytes(&models)),
            fixtures: (fixtures.len(), fixtures.iter().sum()),
            maps: (first.len(), first.iter().map(|m| m.bytes).sum()),
            index: pack.get(worldpack::FILE).copied().unwrap_or(0),
            rest_tiles: (rest_tiles.len(), tiles_bytes(&rest_tiles)),
            rest_scenery: (rest_models.len(), models_bytes(&rest_models)),
            rest_other: (other.len(), other.iter().sum()),
        }
    }

    fn bytes(&self) -> u64 {
        self.tiles.1 + self.scenery.1 + self.fixtures.1 + self.maps.1 + self.index
    }

    fn rest(&self) -> u64 {
        self.rest_tiles.1 + self.rest_scenery.1 + self.rest_other.1
    }

    /// The share's parts, as the world's line prints them.
    fn parts(&self) -> String {
        format!(
            "tiles worn {}: {} bytes, scenery placed {}: {}, fixtures {}: {}, maps {}: {}, the index: {}",
            self.tiles.0,
            self.tiles.1,
            self.scenery.0,
            self.scenery.1,
            self.fixtures.0,
            self.fixtures.1,
            self.maps.0,
            self.maps.1,
            self.index
        )
    }

    /// The line of what no first session asks for.
    fn rest_summary(&self) -> String {
        let mut s = format!(
            "bytes={}; in the pack, in no first session: tiles {}: {} bytes, scenery {}: {}",
            self.rest(),
            self.rest_tiles.0,
            self.rest_tiles.1,
            self.rest_scenery.0,
            self.rest_scenery.1
        );
        if self.rest_other.0 > 0 {
            s += &format!(", other files {}: {}", self.rest_other.0, self.rest_other.1);
        }
        s + "; no cap until the land's own bytes are measured"
    }
}

fn over(what: &str, n: u64, cap: u64, v: &mut Vec<String>) {
    if n > cap {
        v.push(format!("{n} {what} > {cap}"));
    }
}

fn report(name: &str, summary: String, violations: Vec<String>) -> Report {
    Report {
        path: PathBuf::from(format!("[art] {name}")),
        summary,
        violations,
    }
}

/// The shares of one tier against their caps, the session they add up to, and the rest of
/// the world beside them (`detail`: the models of the scenery table's `detail` tier).
fn check_tier(
    content: &[File],
    maps: &[Map],
    budgets: &Budgets,
    tier: Tier,
    detail: &BTreeSet<String>,
) -> Vec<Report> {
    let b = &budgets.art;
    let names: BTreeSet<&str> = content.iter().map(|f| f.0.as_str()).collect();
    let sum = |wanted: &dyn Fn(&str) -> bool| -> u64 {
        content
            .iter()
            .filter(|(rel, _)| atlas(rel, "ui").is_none() && atlas(rel, "icons").is_none())
            .filter(|(rel, _)| !is_worn(rel))
            .filter(|(rel, _)| wanted(rel) && fetched(rel, tier, &names))
            .map(|f| f.1)
            .sum()
    };
    let worn: Vec<File> = content
        .iter()
        .filter(|(rel, _)| is_worn(rel) && fetched(rel, tier, &names))
        .cloned()
        .collect();
    let world = World::of(content, maps, b, tier, detail);
    let bytes = Share::ALL.map(|share| match share {
        Share::World => world.bytes(),
        Share::Characters => sum(&|rel| Share::of(rel) == share) + worn_bytes(&worn, b),
        Share::Icons => sum(&|rel| Share::of(rel) == share) + atlas_bytes(content, "icons", tier),
        Share::Interface => sum(&|rel| Share::of(rel) == share) + atlas_bytes(content, "ui", tier),
    });
    let total: u64 = bytes.iter().sum();
    let session = match tier {
        Tier::Desktop => b.max_session_bytes_desktop,
        Tier::Phone => b.max_session_bytes_phone,
    };
    // What a share without a cap may grow to: the session less what the others are promised,
    // or already use.
    let left = |share: Share| {
        let others: u64 = Share::ALL
            .into_iter()
            .zip(bytes)
            .filter(|(s, _)| *s != share)
            .map(|(s, n)| s.cap(budgets, tier).unwrap_or(0).max(n))
            .sum();
        session.saturating_sub(others)
    };
    let mut reports = Vec::new();
    for (share, n) in Share::ALL.into_iter().zip(bytes) {
        let mut v = Vec::new();
        let mut summary = match share.cap(budgets, tier) {
            Some(cap) => {
                over("bytes", n, cap, &mut v);
                format!("bytes={n} cap={cap}")
            }
            None => format!(
                "bytes={n} no cap of its own yet; the session leaves it {}",
                left(share)
            ),
        };
        if share == Share::World {
            over(
                "bytes of fixtures' models",
                world.fixtures.1,
                b.max_fixtures_bytes,
                &mut v,
            );
            summary += &format!("; {}", world.parts());
        }
        reports.push(report(
            &format!("{} {}", tier.name(), share.name()),
            summary,
            v,
        ));
    }
    let mut v = Vec::new();
    over("bytes", total, session, &mut v);
    // Shares that promise more than the session holds would each pass and fail together.
    let promised: u64 = Share::ALL.iter().filter_map(|s| s.cap(budgets, tier)).sum();
    if promised > session {
        v.push(format!(
            "the shares' caps add up to {promised} > {session}: budgets.toml promises too much"
        ));
    }
    reports.push(report(
        &format!("{} session", tier.name()),
        format!("bytes={total} cap={session}"),
        v,
    ));
    reports.push(report(
        &format!("{} rest of the world", tier.name()),
        world.rest_summary(),
        Vec::new(),
    ));
    reports
}

/// The world pack's counts, its index as a client reads it, and every scenery model against
/// its limits. Which models are the marked heroes is the ingest's to hold; here the hero's
/// limits bind every model and the ones past the ordinary limits are counted.
fn check_pack(
    content_dir: &Path,
    content: &[File],
    b: &ArtBudget,
    index: Option<&Result<Pack, String>>,
) -> Result<Report> {
    let pack = |ext: &'static str| {
        content
            .iter()
            .filter(move |(r, _)| r.starts_with("world/") && r.ends_with(ext))
    };
    let tiles: BTreeSet<&str> = pack(".gmt")
        .map(|(rel, _)| rel.split('.').next().unwrap_or(rel))
        .collect();
    let mut v = Vec::new();
    over(
        "textures",
        tiles.len() as u64,
        b.max_textures as u64,
        &mut v,
    );
    // A client that refuses the index wears no tile at all: every face is drawn without one.
    if let Some(Err(e)) = index {
        v.push(format!(
            "{}: {e}: a client refuses this index (it holds {} tiles at the most) and draws no tile",
            worldpack::FILE,
            worldpack::MAX_TILES
        ));
    }
    let (mut models, mut heroes) = (0, 0);
    for (rel, n) in pack(".gmm") {
        over(
            &format!("bytes in {rel}"),
            *n,
            b.max_scenery_file_bytes,
            &mut v,
        );
        if marked(rel, "etc") {
            continue;
        }
        // A fixture's model has the ordinary class's limits, which its own tool holds it to
        // (`fixtures.rs`), and its own cap in the world's share; it is no scenery model.
        if rel.starts_with(&format!("world/{FIXTURES}")) {
            continue;
        }
        models += 1;
        let path = content_dir.join(rel);
        let bytes = fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
        let model = match gm_model::Model::decode(&bytes) {
            Ok(m) => m,
            Err(e) => {
                v.push(format!("{rel}: not a valid .gmm: {e}"));
                continue;
            }
        };
        let (triangles, side) = (model.triangles() as u64, model.tex_w.max(model.tex_h));
        let side = u32::from(side);
        over(
            &format!("triangles in {rel}"),
            triangles,
            b.max_scenery_triangles_hero,
            &mut v,
        );
        over(
            &format!("texels a side in {rel}"),
            u64::from(side),
            u64::from(b.max_scenery_texture_hero),
            &mut v,
        );
        if triangles > b.max_scenery_triangles || side > b.max_scenery_texture {
            heroes += 1;
        }
    }
    over(
        "scenery models",
        models,
        b.max_scenery_models as u64,
        &mut v,
    );
    Ok(report(
        "pack",
        format!(
            "textures={}/{} scenery={models}/{} hero-sized={heroes}",
            tiles.len(),
            b.max_textures,
            b.max_scenery_models
        ),
        v,
    ))
}

/// Everything `[art]` says about the files under `assets` (the directory that holds
/// `built/content` and `maps/built`).
pub fn check(assets: &Path, budgets: &Budgets) -> Result<Vec<Report>> {
    let b = &budgets.art;
    let content_dir = assets.join("built/content");
    let content = files(&content_dir)?;
    let index = index(&content_dir)?;
    let maps = maps(
        &assets.join("maps/built"),
        index.as_ref().and_then(|i| i.as_ref().ok()),
    )?;
    let table = assets.join("scenery");
    let detail: BTreeSet<String> = if table.join("scenery.toml").is_file() {
        let rows = crate::scenery::load(&table)?.model;
        rows.into_iter()
            .filter(|r| r.tier == crate::scenery::Tier::Detail)
            .map(|r| r.key)
            .collect()
    } else {
        BTreeSet::new()
    };
    let mut reports = check_tier(&content, &maps, budgets, Tier::Desktop, &detail);
    reports.extend(check_tier(&content, &maps, budgets, Tier::Phone, &detail));
    reports.push(check_pack(&content_dir, &content, b, index.as_ref())?);
    let mut v = Vec::new();
    for map in &maps {
        over(
            &format!("bytes in map {}", map.name),
            map.bytes,
            b.max_map_bytes,
            &mut v,
        );
        if let Err(e) = &map.wears {
            v.push(format!(
                "map {}: {e}: no client loads it, and what it wears is not counted",
                map.name
            ));
        }
    }
    let largest = maps.iter().max_by_key(|m| m.bytes);
    reports.push(report(
        "maps",
        match largest {
            Some(m) => format!(
                "count={} largest={} bytes={} cap={}",
                maps.len(),
                m.name,
                m.bytes,
                b.max_map_bytes
            ),
            None => "count=0".to_owned(),
        },
        v,
    ));
    Ok(reports)
}

/// A file of `bytes` zeros, its directories made.
fn blank(path: &Path, bytes: u64) -> Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::File::create(path)?.set_len(bytes)?;
    Ok(())
}

/// A file of these bytes, its directories made.
fn write(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(path, bytes)?;
    Ok(())
}

/// A pack over the budget must fail in every way it is over, one inside it must pass; and the
/// world's three cases are said one by one (CONTENT.md 4.1): a tile no map wears is not
/// charged, a worn tile that takes the share over its cap is refused, and so is the texture
/// name past `max_textures`.
pub fn self_test(dir: &Path, budgets: &Budgets) -> Result<()> {
    let (b, interface) = (&budgets.art, budgets.content.max_bundle_bytes);
    let over_dir = dir.join("over");
    let world = over_dir.join("built/content/world");
    // One name more than the pack may hold: `heavy` and these, which no map wears.
    for i in 0..b.max_textures {
        blank(&world.join(format!("t{i}.gmt")), 1)?;
    }
    // The one tile the map wears takes the world's share of each tier over its cap.
    blank(&world.join("heavy.gmt"), b.max_world_bytes_desktop + 1)?;
    blank(&world.join("heavy.etc.gmt"), b.max_world_bytes_phone + 1)?;
    write(
        &world.join(worldpack::FILE),
        &wear::index(&["heavy"], &[]).encode(),
    )?;
    blank(
        &over_dir.join("built/content/avatars/a.gmm"),
        b.max_session_bytes_desktop - b.max_world_bytes_desktop,
    )?;
    blank(&over_dir.join("built/content/ui.gma"), interface / 2)?;
    blank(
        &over_dir.join("built/content/ui4.gma"),
        interface - interface / 2 + 1,
    )?;
    let worldspawn = r#"{ "classname" "worldspawn" }"#;
    write(
        &over_dir.join("maps/built/m.bsp"),
        &wear::bsp(&[("heavy", false)], worldspawn, b.max_map_bytes + 1),
    )?;
    let within = dir.join("within");
    let world = within.join("built/content/world");
    blank(&world.join("t.gmt"), b.max_world_bytes_phone / 4)?;
    blank(&world.join("t.hi.gmt"), b.max_world_bytes_desktop / 4)?;
    blank(&world.join("t.etc.gmt"), b.max_world_bytes_phone / 4)?;
    // A tile no map wears, heavier than either share it would be charged to.
    blank(&world.join("unworn.gmt"), b.max_world_bytes_desktop + 1)?;
    blank(&world.join("unworn.etc.gmt"), b.max_world_bytes_phone + 1)?;
    // And as many names as the pack may hold, all told.
    for i in 2..b.max_textures {
        blank(&world.join(format!("n{i}.gmt")), 1)?;
    }
    write(
        &world.join(worldpack::FILE),
        &wear::index(&["t", "unworn"], &[]).encode(),
    )?;
    write(
        &within.join("maps/built/m.bsp"),
        &wear::bsp(&[("t", false)], worldspawn, b.max_map_bytes),
    )?;
    // An interface at its cap beside characters at theirs: the art is no part of the bundle's cap.
    blank(&within.join("built/content/ui.gma"), interface)?;
    let props = b.max_characters_bytes_phone / 2;
    blank(&within.join("built/content/props/p.gmm"), props)?;
    blank(
        &within.join("built/content/clips.gmk"),
        b.max_characters_bytes_phone - props,
    )?;

    let over_reports = check(&over_dir, budgets)?;
    let failed: Vec<String> = over_reports
        .iter()
        .filter(|r| !r.ok())
        .map(|r| r.path.display().to_string())
        .collect();
    println!("over-budget pack:   fails {}", failed.join(", "));
    for name in [
        "desktop world",
        "desktop characters",
        "desktop interface",
        "desktop session",
        "phone world",
        "phone characters",
        "phone interface",
        "phone session",
        "pack",
        "maps",
    ] {
        if !failed.contains(&format!("[art] {name}")) {
            bail!("self-test FAIL: the over-budget pack passed `[art] {name}`");
        }
    }
    let within_reports = check(&within, budgets)?;
    if let Some(r) = within_reports.iter().find(|r| !r.ok()) {
        bail!(
            "self-test FAIL: the in-budget pack was rejected: {} {:?}",
            r.path.display(),
            r.violations
        );
    }
    println!("in-budget pack:     passes");
    let line = |reports: &[Report], name: &str| -> Result<String> {
        let path = PathBuf::from(format!("[art] {name}"));
        let r = reports
            .iter()
            .find(|r| r.path == path)
            .with_context(|| format!("no line `[art] {name}`"))?;
        Ok(match r.violations.as_slice() {
            [] => format!("passes ({})", r.summary),
            v => format!("fails: {}", v.join("; ")),
        })
    };
    println!(
        "a tile no map wears ({} bytes beside a map that wears another):\n  desktop world {}\n  phone world {}",
        b.max_world_bytes_desktop + 1,
        line(&within_reports, "desktop world")?,
        line(&within_reports, "phone world")?
    );
    println!(
        "a worn tile that takes the share over its cap:\n  desktop world {}\n  phone world {}",
        line(&over_reports, "desktop world")?,
        line(&over_reports, "phone world")?
    );
    let limit = b.max_textures;
    let textures = |reports: &[Report]| -> Result<String> {
        let r = reports
            .iter()
            .find(|r| r.path == Path::new("[art] pack"))
            .context("no line `[art] pack`")?;
        let named = r.summary.split(' ').next().unwrap_or_default().to_owned();
        let refused = r
            .violations
            .iter()
            .find(|v| v.ends_with(&format!("textures > {limit}")));
        Ok(match refused {
            Some(why) => format!("{named}: refused ({why})"),
            None => format!("{named}: passes"),
        })
    };
    let (held, past) = (textures(&within_reports)?, textures(&over_reports)?);
    println!("texture names:\n  {held}\n  {past}");
    if !held.ends_with("passes") || past.ends_with("passes") {
        bail!(
            "self-test FAIL: {limit} texture names must pass and {} fail",
            limit + 1
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn budget() -> Budgets {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../budgets.toml");
        super::super::load_budgets(&path).unwrap()
    }

    fn bytes_of(reports: &[Report], name: &str) -> u64 {
        let path = PathBuf::from(format!("[art] {name}"));
        let r = reports.iter().find(|r| r.path == path).unwrap();
        let rest = r.summary.strip_prefix("bytes=").unwrap();
        rest.split([' ', ';']).next().unwrap().parse().unwrap()
    }

    /// A map that wears `tiles` and places `models` (each with whether a phone asks for it).
    fn map(name: &str, bytes: u64, tiles: &[&str], models: &[(&str, bool)]) -> Map {
        Map {
            name: name.to_owned(),
            bytes,
            wears: Ok(wear::Wears {
                tiles: tiles.iter().map(|t| t.to_string()).collect(),
                models: models.iter().map(|(k, p)| (k.to_string(), *p)).collect(),
            }),
        }
    }

    #[test]
    fn each_tier_is_charged_what_it_fetches() {
        let content: Vec<File> = [
            ("manifest.gmc", 1),
            ("ui.gma", 10),
            ("ui2.gma", 20),
            ("ui4.gma", 40),
            ("icons.gma", 100),
            ("icons2.gma", 200),
            ("icons4.gma", 400),
            ("avatars/a.gmm", 1_000),
            ("avatars/a.etc.gmm", 700),
            ("armour/hood_a.gmm", 2_000),
            ("armour/cuirass_a.gmp", 4_000),
            ("props/sword.gmm", 8_000),
            ("props/sword.etc.gmm", 5_000),
            ("world/brick.gmt", 10_000),
            ("world/brick.etc.gmt", 9_000),
            ("world/brick.hi.gmt", 20_000),
            ("world/brick.hi.etc.gmt", 19_000),
            ("world/scenery/barrel.gmm", 100_000),
            ("world/scenery/barrel.etc.gmm", 90_000),
            ("world/world.gmw", 3),
        ]
        .map(|(n, b)| (n.to_owned(), b))
        .into();
        // The arena is not in a first session (budgets.toml); the town is.
        let maps = [
            map("arena", 7_000_000, &["brick"], &[("barrel", true)]),
            map("town", 5, &["brick"], &[("barrel", true)]),
        ];
        let b = budget();
        let none = BTreeSet::new();
        let desktop = check_tier(&content, &maps, &b, Tier::Desktop, &none);
        assert_eq!(bytes_of(&desktop, "desktop world"), 130_008);
        assert_eq!(bytes_of(&desktop, "desktop characters"), 15_000);
        assert_eq!(bytes_of(&desktop, "desktop icons"), 400);
        assert_eq!(bytes_of(&desktop, "desktop interface"), 51);
        assert_eq!(bytes_of(&desktop, "desktop session"), 145_459);
        let phone = check_tier(&content, &maps, &b, Tier::Phone, &none);
        assert_eq!(bytes_of(&phone, "phone world"), 99_008);
        assert_eq!(bytes_of(&phone, "phone characters"), 11_700);
        assert_eq!(bytes_of(&phone, "phone icons"), 200);
        assert_eq!(bytes_of(&phone, "phone interface"), 51);
        assert_eq!(bytes_of(&phone, "phone session"), 110_959);
    }

    /// The world's share is what the first session's maps wear, as the tier fetches it, each
    /// file once; the pack's other files are the rest of the world, which is no part of it.
    #[test]
    fn a_first_session_is_charged_what_its_maps_wear() {
        let content: Vec<File> = [
            ("world/world.gmw", 3),
            ("world/brick.gmt", 10_000),
            ("world/brick.etc.gmt", 9_000),
            ("world/brick.hi.gmt", 20_000),
            ("world/brick.hi.etc.gmt", 19_000),
            // Worn by the arena alone, which no first session visits.
            ("world/sand.gmt", 1_000),
            ("world/sand.etc.gmt", 900),
            ("world/sand.hi.gmt", 2_000),
            ("world/sand.hi.etc.gmt", 1_900),
            // Worn by no map.
            ("world/moss.gmt", 400),
            ("world/moss.etc.gmt", 300),
            ("world/moss.hi.gmt", 800),
            ("world/moss.hi.etc.gmt", 700),
            ("world/scenery/barrel.gmm", 100_000),
            ("world/scenery/barrel.etc.gmm", 90_000),
            // A cutout: a phone takes its BC1 file.
            ("world/scenery/pine.gmm", 50_000),
            // Dressing: placed as such in the town, never fetched by a phone.
            ("world/scenery/sack.gmm", 7_000),
            ("world/scenery/sack.etc.gmm", 6_000),
            ("world/scenery/crate.gmm", 30_000),
            ("world/scenery/crate.etc.gmm", 20_000),
            // The next market's goods: dressing, in no map.
            ("world/scenery/cheese.gmm", 600),
            ("world/scenery/cheese.etc.gmm", 500),
            // A fixture's model: no map names it, and the dungeon has one of each.
            ("world/fixtures/door_leaf.gmm", 4_000),
            ("world/fixtures/door_leaf.etc.gmm", 3_000),
            ("world/land/valley.bin", 77),
        ]
        .map(|(n, b)| (n.to_owned(), b))
        .into();
        let maps = [
            map("arena", 7_000_000, &["sand", "brick"], &[("crate", true)]),
            map("town", 5, &["brick"], &[("barrel", true), ("sack", false)]),
            map(
                "dungeon",
                11,
                &["brick"],
                &[("pine", true), ("barrel", true)],
            ),
        ];
        let b = budget();
        let detail = BTreeSet::from(["sack".to_owned(), "cheese".to_owned()]);
        let world = |tier| World::of(&content, &maps, &b.art, tier, &detail);
        assert_eq!(
            world(Tier::Desktop),
            World {
                tiles: (1, 30_000),
                scenery: (3, 157_000),
                fixtures: (1, 4_000),
                maps: (2, 16),
                index: 3,
                rest_tiles: (2, 4_200),
                rest_scenery: (2, 30_600),
                rest_other: (1, 77),
            }
        );
        assert_eq!(world(Tier::Desktop).bytes(), 191_019);
        assert_eq!(
            world(Tier::Phone),
            World {
                tiles: (1, 9_000),
                scenery: (2, 140_000),
                fixtures: (1, 3_000),
                maps: (2, 16),
                index: 3,
                rest_tiles: (2, 1_200),
                rest_scenery: (1, 20_000),
                rest_other: (1, 77),
            }
        );
        // A tile worn by two maps is charged once; the arena's own tile only to the rest.
        let lines = check_tier(&content, &maps, &b, Tier::Phone, &detail);
        assert_eq!(bytes_of(&lines, "phone world"), 152_019);
        assert_eq!(bytes_of(&lines, "phone rest of the world"), 21_277);
        let rest = lines
            .iter()
            .find(|r| r.path == Path::new("[art] phone rest of the world"))
            .unwrap();
        assert!(rest.ok(), "the rest of the world has no cap yet");
    }

    /// The gate's verdicts on files: a heavy tile no map wears passes, the same tile worn
    /// fails both tiers, and an index no client reads fails the pack.
    #[test]
    fn a_tile_no_map_wears_is_not_charged_and_an_index_a_client_refuses_fails() {
        let dir = std::env::temp_dir().join(format!("gm-budget-wear-{}", std::process::id()));
        let b = budget();
        let failed = |wears: &[(&str, bool)], tiles: &[&str]| -> Vec<String> {
            let _ = fs::remove_dir_all(&dir);
            let world = dir.join("built/content/world");
            blank(&world.join("heavy.gmt"), b.art.max_world_bytes_desktop).unwrap();
            blank(&world.join("heavy.etc.gmt"), b.art.max_world_bytes_phone).unwrap();
            blank(&world.join("t.gmt"), 1).unwrap();
            blank(&world.join("t.etc.gmt"), 1).unwrap();
            write(
                &world.join(worldpack::FILE),
                &wear::index(tiles, &[]).encode(),
            )
            .unwrap();
            write(
                &dir.join("maps/built/m.bsp"),
                &wear::bsp(wears, r#"{ "classname" "worldspawn" }"#, 0),
            )
            .unwrap();
            check(&dir, &b)
                .unwrap()
                .into_iter()
                .filter(|r| !r.ok())
                .map(|r| r.path.display().to_string())
                .collect()
        };
        assert_eq!(
            failed(&[("t", false)], &["heavy", "t"]),
            Vec::<String>::new()
        );
        assert_eq!(
            failed(&[("t", false), ("heavy", false)], &["heavy", "t"]),
            ["[art] desktop world", "[art] phone world"]
        );
        // The map carries the tile's pixels itself: nothing is fetched for it.
        assert_eq!(
            failed(&[("heavy", true)], &["heavy", "t"]),
            Vec::<String>::new()
        );
        let many: Vec<String> = (0..=worldpack::MAX_TILES)
            .map(|i| format!("x{i}"))
            .collect();
        let many: Vec<&str> = many.iter().map(String::as_str).collect();
        assert_eq!(failed(&[("heavy", false)], &many), ["[art] pack"]);
        let _ = fs::remove_dir_all(&dir);
    }

    /// On every committed map the gate reads what it wears, a tile the index names and a
    /// model of the pack; and what a phone skips by the client's rule (the props' `tier`) is
    /// exactly the table's `detail` models the map places, because the generators write the
    /// props' tier from the table: the two ways of counting a phone agree.
    #[test]
    fn every_built_map_is_read_and_a_phone_skips_its_detail_models() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let index = index(&root.join("built/content"))
            .unwrap()
            .unwrap()
            .unwrap();
        let maps = maps(&root.join("maps/built"), Some(&index)).unwrap();
        let table = crate::scenery::load(&root.join("scenery")).unwrap().model;
        let detail = |key: &str| {
            table
                .iter()
                .any(|r| r.key == key && r.tier == crate::scenery::Tier::Detail)
        };
        assert!(maps.len() >= 6, "{} maps", maps.len());
        for map in &maps {
            let wears = map.wears.as_ref().unwrap();
            for tile in &wears.tiles {
                assert!(index.find(tile).is_some(), "{}: {tile}", map.name);
            }
            for (key, phone) in &wears.models {
                assert!(table.iter().any(|r| &r.key == key), "{}: {key}", map.name);
                if !wear::STALLS.contains(&key.as_str()) {
                    assert_eq!(*phone, !detail(key), "{}: {key}", map.name);
                }
            }
        }
        // The test room carries its own pixels and asks for no tile; the town wears tiles
        // and has a market.
        let named = |name: &str| maps.iter().find(|m| m.name == name).unwrap();
        assert!(named("test_room").wears.as_ref().unwrap().tiles.is_empty());
        let town = named("town").wears.as_ref().unwrap();
        assert!(!town.tiles.is_empty() && town.models.contains_key("stall_cart"));
    }

    #[test]
    fn a_share_set_later_is_held_and_too_many_promises_fail() {
        let content = [("icons2.gma".to_owned(), 11)];
        let mut b = budget();
        b.art.max_icons_bytes_desktop = Some(10);
        let failed = |b: &Budgets| -> Vec<PathBuf> {
            check_tier(&content, &[], b, Tier::Desktop, &BTreeSet::new())
                .into_iter()
                .filter(|r| !r.ok())
                .map(|r| r.path)
                .collect()
        };
        assert_eq!(failed(&b), [PathBuf::from("[art] desktop icons")]);
        b.art.max_icons_bytes_desktop = Some(b.art.max_session_bytes_desktop);
        assert_eq!(failed(&b), [PathBuf::from("[art] desktop session")]);
    }

    /// Props and clips are the characters' alone: they fill that share and leave the
    /// interface's cap untouched. An atlas past the cap fails it.
    #[test]
    fn the_bundles_cap_holds_the_interface_and_no_art() {
        let b = budget();
        let failed = |content: &[(&str, u64)]| -> Vec<String> {
            let content: Vec<File> = content.iter().map(|(n, b)| (n.to_string(), *b)).collect();
            [Tier::Desktop, Tier::Phone]
                .into_iter()
                .flat_map(|tier| check_tier(&content, &[], &b, tier, &BTreeSet::new()))
                .filter(|r| !r.ok())
                .map(|r| r.path.display().to_string())
                .collect()
        };
        let cap = b.content.max_bundle_bytes;
        let art = b.art.max_characters_bytes_phone / 2;
        let mut content = [
            ("manifest.gmc", 1),
            ("ui.gma", 1),
            ("ui2.gma", cap - 2),
            ("ui4.gma", cap - 2),
            ("props/sword.gmm", art),
            ("clips.gmk", art),
        ];
        assert_eq!(failed(&content), Vec::<String>::new());
        content[3].1 += 1;
        assert_eq!(
            failed(&content),
            ["[art] desktop interface", "[art] phone interface"]
        );
    }

    /// A new kind of file in the bundle is told apart from the interface here, by name, before
    /// it can eat the interface's cap as props and clips once did.
    #[test]
    fn every_file_of_the_committed_bundle_has_a_share_that_means_it() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/built/content");
        let files = files(&dir).unwrap();
        assert!(!files.is_empty());
        for (rel, _) in files {
            assert!(
                Share::of(&rel) != Share::Interface
                    || rel == "manifest.gmc"
                    || atlas(&rel, "ui").is_some(),
                "{rel}: give it a share in Share::of"
            );
        }
    }

    /// The numbers of `[art]` agree with each other: a full map's textures (BC1 or ETC2, 8
    /// bytes a block, every level) fit the memory they are given.
    #[test]
    fn a_full_maps_textures_fit_their_memory() {
        let chain = |mut side: u64| {
            let mut bytes = 0;
            loop {
                bytes += side.div_ceil(4).pow(2) * 8;
                if side == 1 {
                    return bytes;
                }
                side /= 2;
            }
        };
        let b = budget().art;
        assert!(
            b.max_zone_textures * chain(b.texture_side_desktop) <= b.max_zone_texture_vram_desktop
        );
        assert!(b.max_zone_textures * chain(b.texture_side_phone) <= b.max_zone_texture_vram_phone);
    }
}
