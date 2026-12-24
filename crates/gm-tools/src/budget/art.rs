//! The art budget (PLAN.md 2.6, `budgets.toml [art]`): what a first session streams behind the
//! title, measured from the files a client would fetch, a share at a time, for the desktop and
//! for the phone. A file that does not exist yet weighs nothing; it is counted from the day it
//! is committed.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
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
    /// Tiles, scenery and maps.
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

/// The bundle as a phone has it: without the scenery its tier never draws and so never
/// fetches (`tier = "detail"` of `assets/scenery/scenery.toml`, CONTENT.md 14.4).
fn without_detail(content: &[File], detail: &BTreeSet<String>) -> Vec<File> {
    content
        .iter()
        .filter(|(rel, _)| {
            rel.strip_prefix("world/scenery/")
                .and_then(|name| name.split('.').next())
                .is_none_or(|key| !detail.contains(key))
        })
        .cloned()
        .collect()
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

/// `.bsp` + `.lit` of every built map, by name.
fn maps(built: &Path) -> Result<Vec<File>> {
    let all = files(built)?;
    Ok(all
        .iter()
        .filter_map(|(rel, bsp)| {
            let name = rel.strip_suffix(".bsp")?;
            let lit = format!("{name}.lit");
            let lit = all.iter().find(|f| f.0 == lit).map_or(0, |f| f.1);
            Some((name.to_owned(), bsp + lit))
        })
        .collect())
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

/// The shares of one tier against their caps, and the session they add up to.
fn check_tier(content: &[File], maps: &[File], budgets: &Budgets, tier: Tier) -> Vec<Report> {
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
    let visited: u64 = maps
        .iter()
        .filter(|m| !b.maps_not_in_first_session.contains(&m.0))
        .map(|m| m.1)
        .sum();
    let bytes = Share::ALL.map(|share| {
        sum(&|rel| Share::of(rel) == share)
            + match share {
                Share::World => visited,
                Share::Characters => worn_bytes(&worn, b),
                Share::Icons => atlas_bytes(content, "icons", tier),
                Share::Interface => atlas_bytes(content, "ui", tier),
            }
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
            let tiles = sum(&|r| r.starts_with("world/") && r.ends_with(".gmt"));
            let scenery = sum(&|r| r.starts_with("world/") && r.ends_with(".gmm"));
            summary += &format!(" tiles={tiles} scenery={scenery} maps={visited}");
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
    reports
}

/// The world pack's counts and every scenery model against its limits. Which models are the
/// marked heroes is the ingest's to hold; here the hero's limits bind every model and the
/// ones past the ordinary limits are counted.
fn check_pack(content_dir: &Path, content: &[File], b: &ArtBudget) -> Result<Report> {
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
    let maps = maps(&assets.join("maps/built"))?;
    let mut reports = check_tier(&content, &maps, budgets, Tier::Desktop);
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
    let phone = without_detail(&content, &detail);
    reports.extend(check_tier(&phone, &maps, budgets, Tier::Phone));
    reports.push(check_pack(&content_dir, &content, b)?);
    let mut v = Vec::new();
    for (name, n) in &maps {
        over(&format!("bytes in map {name}"), *n, b.max_map_bytes, &mut v);
    }
    let largest = maps.iter().max_by_key(|m| m.1);
    reports.push(report(
        "maps",
        match largest {
            Some((name, n)) => format!(
                "count={} largest={name} bytes={n} cap={}",
                maps.len(),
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

/// A pack over the budget must fail in every way it is over, one inside it must pass.
pub fn self_test(dir: &Path, budgets: &Budgets) -> Result<()> {
    let (b, interface) = (&budgets.art, budgets.content.max_bundle_bytes);
    let over_dir = dir.join("over");
    let world = over_dir.join("built/content/world");
    let tiles = b.max_textures as u64 + 1;
    for i in 0..tiles {
        blank(
            &world.join(format!("t{i}.gmt")),
            b.max_world_bytes_desktop / tiles + 1,
        )?;
    }
    blank(
        &over_dir.join("built/content/avatars/a.gmm"),
        b.max_session_bytes_desktop - b.max_world_bytes_desktop,
    )?;
    blank(&over_dir.join("built/content/ui.gma"), interface / 2)?;
    blank(
        &over_dir.join("built/content/ui4.gma"),
        interface - interface / 2 + 1,
    )?;
    blank(&over_dir.join("maps/built/m.bsp"), b.max_map_bytes + 1)?;
    let within = dir.join("within");
    let world = within.join("built/content/world");
    blank(&world.join("t.gmt"), b.max_world_bytes_phone / 4)?;
    blank(&world.join("t.hi.gmt"), b.max_world_bytes_desktop / 4)?;
    blank(&within.join("maps/built/m.bsp"), b.max_map_bytes)?;
    // An interface at its cap beside characters at theirs: the art is no part of the bundle's cap.
    blank(&within.join("built/content/ui.gma"), interface)?;
    let props = b.max_characters_bytes_phone / 2;
    blank(&within.join("built/content/props/p.gmm"), props)?;
    blank(
        &within.join("built/content/clips.gmk"),
        b.max_characters_bytes_phone - props,
    )?;

    let failed: Vec<String> = check(&over_dir, budgets)?
        .into_iter()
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
    if let Some(r) = check(&within, budgets)?.iter().find(|r| !r.ok()) {
        bail!(
            "self-test FAIL: the in-budget pack was rejected: {} {:?}",
            r.path.display(),
            r.violations
        );
    }
    println!("in-budget pack:     passes");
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
        rest.split(' ').next().unwrap().parse().unwrap()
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
        let maps = [("arena".to_owned(), 7_000_000), ("town".to_owned(), 5)];
        let b = budget();
        let desktop = check_tier(&content, &maps, &b, Tier::Desktop);
        assert_eq!(bytes_of(&desktop, "desktop world"), 130_008);
        assert_eq!(bytes_of(&desktop, "desktop characters"), 15_000);
        assert_eq!(bytes_of(&desktop, "desktop icons"), 400);
        assert_eq!(bytes_of(&desktop, "desktop interface"), 51);
        assert_eq!(bytes_of(&desktop, "desktop session"), 145_459);
        let phone = check_tier(&content, &maps, &b, Tier::Phone);
        assert_eq!(bytes_of(&phone, "phone world"), 99_008);
        assert_eq!(bytes_of(&phone, "phone characters"), 11_700);
        assert_eq!(bytes_of(&phone, "phone icons"), 200);
        assert_eq!(bytes_of(&phone, "phone interface"), 51);
        assert_eq!(bytes_of(&phone, "phone session"), 110_959);
    }

    #[test]
    fn a_session_is_charged_its_heaviest_bodies_and_wardrobes() {
        let worn = [
            ("avatars/a.gmm", 5),
            ("avatars/b.gmm", 7),
            ("avatars/c.gmm", 6),
            ("armour/hood_a.gmm", 100),
            ("armour/robe_a.gmm", 100),
            ("armour/hood_b.gmm", 150),
        ]
        .map(|(n, b)| (n.to_owned(), b));
        let mut b = budget().art;
        b.first_session_bodies = 2;
        b.first_session_wardrobes = 1;
        assert_eq!(worn_bytes(&worn, &b), 213);
    }

    #[test]
    fn a_phone_is_not_charged_for_detail_scenery() {
        let content: Vec<File> = [
            ("world/scenery/barrel.etc.gmm", 90),
            ("world/scenery/bread_basket.gmm", 70),
            ("world/scenery/bread_basket.etc.gmm", 60),
            ("props/bread_basket.gmm", 5),
        ]
        .map(|(n, b)| (n.to_owned(), b))
        .into();
        let detail = BTreeSet::from(["bread_basket".to_owned()]);
        let left = without_detail(&content, &detail);
        let left: Vec<&str> = left.iter().map(|f| f.0.as_str()).collect();
        assert_eq!(
            left,
            ["world/scenery/barrel.etc.gmm", "props/bread_basket.gmm"]
        );
        assert_eq!(without_detail(&content, &BTreeSet::new()).len(), 4);
    }

    #[test]
    fn a_share_set_later_is_held_and_too_many_promises_fail() {
        let content = [("icons2.gma".to_owned(), 11)];
        let mut b = budget();
        b.art.max_icons_bytes_desktop = Some(10);
        let failed = |b: &Budgets| -> Vec<PathBuf> {
            check_tier(&content, &[], b, Tier::Desktop)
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
                .flat_map(|tier| check_tier(&content, &[], &b, tier))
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
