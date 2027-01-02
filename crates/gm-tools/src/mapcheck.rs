//! `gm-tools map check`: what a compiled map must be before a zone or a client loads it
//! (docs/BUILDING.md, "Maps"), and `gm-tools map same`: whether a rebuilt map is the
//! committed one.

use std::collections::BTreeSet;
use std::path::Path;

use anyhow::{Context, Result, bail};
use glam::Vec3;
use gm_bsp::{Bsp, Entity, NUM_LUMPS};
use gm_core::trace::{CollisionWorld, Hull};
use gm_nav::NavGrid;

/// What a class of the vocabulary needs: the keys it cannot do without, and whether a body
/// must be able to walk to it.
struct Class {
    name: &'static str,
    needs: &'static [&'static str],
    walked_to: bool,
}

const fn class(name: &'static str, needs: &'static [&'static str], walked_to: bool) -> Class {
    Class {
        name,
        needs,
        walked_to,
    }
}

/// Every class a map may hold. A brush entity that is not merged into the world
/// (`func_wall`, `func_illusionary`, the old `gm_zone`) is not here: it compiles to a model
/// that nothing draws or collides with.
const CLASSES: &[Class] = &[
    class("worldspawn", &[], false),
    class("light", &["origin"], false),
    class("info_player_start", &["origin"], true),
    class("gm_spawn", &["origin"], true),
    class("gm_creature", &["origin", "creature"], true),
    class("gm_forge", &["origin"], true),
    class("gm_shrine", &["origin"], true),
    class("gm_campfire", &["origin"], true),
    class("gm_stall_grid", &["origin"], true),
    class("gm_area", &["origin", "key", "size"], false),
    class("gm_goal", &["origin", "key"], true),
    class("gm_altar", &["origin"], true),
    class("gm_fixture", &["origin", "key", "kind"], true),
    class("gm_rack", &["origin"], true),
    class("gm_travel", &["origin", "to"], true),
    class("gm_sign", &["origin", "text"], true),
    class("gm_stage", &["origin", "name"], true),
    class("gm_camera", &["origin", "name"], false),
    class("gm_flame", &["origin"], false),
    class("gm_prop", &["origin", "model"], false),
];

/// Classes whose `key` or `name` may not repeat in one map.
const UNIQUE: &[(&str, &str)] = &[
    ("gm_goal", "key"),
    ("gm_area", "key"),
    ("gm_camera", "name"),
    ("gm_stage", "name"),
    ("gm_fixture", "key"),
];

/// The widest and tallest the client's lightmap atlas may be (`gm-client`'s `world.rs`).
const ATLAS: u32 = 2048;

/// What was wrong with a map, and what was counted in it.
#[derive(Debug, Default)]
pub struct Report {
    pub faults: Vec<String>,
    pub notes: Vec<String>,
}

fn label(e: &Entity) -> String {
    let at = e.get("origin").unwrap_or("?");
    format!("{} at {at}", e.classname())
}

/// Each entity is of a known class and has its keys; names that must be unique are.
fn entities(bsp: &Bsp, report: &mut Report) {
    for e in &bsp.entities {
        let Some(class) = CLASSES.iter().find(|c| c.name == e.classname()) else {
            report.faults.push(format!(
                "{}: not a class of the vocabulary (a brush entity must be func_group or \
                 func_detail*: anything else compiles to a model nothing reads)",
                label(e)
            ));
            continue;
        };
        for key in class.needs {
            let ok = match *key {
                "origin" => e.origin().is_some(),
                "size" => e.vec3("size").is_some_and(|s| s.min_element() > 0.0),
                _ => e.get(key).is_some_and(|v| !v.trim().is_empty()),
            };
            if !ok {
                report.faults.push(format!("{}: no `{key}`", label(e)));
            }
        }
    }
    for (class, key) in UNIQUE {
        let mut seen = BTreeSet::new();
        for e in bsp.entities.iter().filter(|e| e.classname() == *class) {
            if let Some(v) = e.get(key)
                && !seen.insert(v)
            {
                report
                    .faults
                    .push(format!("{class} `{v}` is in the map twice"));
            }
        }
    }
    if bsp
        .entities
        .iter()
        .filter(|e| e.classname() == "gm_area")
        .count()
        > 0
        && !bsp
            .entities
            .iter()
            .any(|e| e.classname() == "gm_spawn" || e.classname() == "info_player_start")
    {
        report.faults.push("areas but no spawn".into());
    }
}

/// Every prop reads (a `when` that is no condition hides it for ever) and names a model
/// of `scenery`, the keys of `assets/scenery/scenery.toml`, when that list is given.
fn props(bsp: &Bsp, scenery: Option<&BTreeSet<String>>, report: &mut Report) {
    let written = bsp
        .entities
        .iter()
        .filter(|e| e.classname() == "gm_prop")
        .count();
    let props = bsp.props();
    if props.len() != written {
        report.faults.push(format!(
            "{} of {written} gm_prop cannot be read (no model, a scale of zero, or a `when` \
             that is none of open:<zone>, locked:<zone>, passed:<key>, unpassed:<key>)",
            written - props.len()
        ));
    }
    match scenery {
        Some(models) => {
            let missing: BTreeSet<&str> = props
                .iter()
                .map(|p| p.model.as_str())
                .filter(|m| !models.contains(*m))
                .collect();
            for m in missing {
                report
                    .faults
                    .push(format!("gm_prop model `{m}` is not in the scenery list"));
            }
        }
        None if !props.is_empty() => report.notes.push(format!(
            "{} props, their models not checked (no scenery list)",
            props.len()
        )),
        None => {}
    }
}

/// The client packs the faces' lightmaps on shelves into one atlas and cannot draw a map
/// whose do not fit: the same packing, tried at the same widths.
fn lightmaps_fit(bsp: &Bsp) -> bool {
    let world = bsp.world();
    let mut rects: Vec<(u32, u32)> = (world.first_face..world.first_face + world.num_faces)
        .filter_map(|f| bsp.face_lightmap(f as usize))
        .map(|lm| (lm.width, lm.height))
        .collect();
    rects.sort_by_key(|r| std::cmp::Reverse(r.1));
    [256u32, 512, 1024, ATLAS].into_iter().any(|width| {
        // The two 2x2 blocks the client adds come first.
        let (mut x, mut y, mut shelf) = (4u32, 0u32, 2u32);
        for &(w, h) in &rects {
            if w > width {
                return false;
            }
            if x + w > width {
                x = 0;
                y += shelf;
                shelf = 0;
            }
            x += w;
            shelf = shelf.max(h);
        }
        (y + shelf).next_power_of_two() <= ATLAS
    })
}

/// Every place a body is meant to stand at or walk up to is on the nav grid flooded from
/// the map's spawns, and joined to the first of them.
fn reach(bsp: &Bsp, report: &mut Report) {
    let spawns: Vec<Vec3> = bsp
        .entities
        .iter()
        .filter(|e| matches!(e.classname(), "info_player_start" | "gm_spawn"))
        .filter_map(|e| e.origin())
        .collect();
    let Some(&home) = spawns.first() else {
        report
            .faults
            .push("no spawn (info_player_start or gm_spawn)".into());
        return;
    };
    let grid = NavGrid::build(bsp, &spawns);
    report.notes.push(format!(
        "{} nav nodes from {} spawns",
        grid.len(),
        spawns.len()
    ));
    if grid.cut() {
        report.faults.push(format!(
            "the nav flood stopped at its cap of {} nodes with floor left to look at: the grid \
             is not the whole map, and a mark beyond it is said to be out of reach",
            gm_nav::MAX_NODES
        ));
    }
    for e in &bsp.entities {
        let walked_to = CLASSES
            .iter()
            .any(|c| c.name == e.classname() && c.walked_to);
        let Some(at) = e.origin().filter(|_| walked_to) else {
            continue;
        };
        // A mark may stand on the ground or at a body's middle: the floor under it counts.
        let floor = bsp.trace(Hull::Point, at, at - Vec3::Z * 128.0).end;
        let stood = [at, floor + Vec3::Z * 24.0];
        let found: Vec<Option<bool>> = stood
            .iter()
            .map(|p| grid.reaches_between(home, *p))
            .collect();
        if found.contains(&Some(true)) {
            continue;
        }
        report.faults.push(if found.contains(&None) {
            format!(
                "{}: the search for a way there from the first spawn gave up after {} nodes",
                label(e),
                gm_nav::MAX_EXPANSIONS
            )
        } else {
            format!("{}: no body can walk there from the first spawn", label(e))
        });
    }
}

/// What a `gm_fixture` names is in the map (START.md 5, "Doors"): the fixture a chest's key
/// is for, the encounter that guards it, the area its party stands in. Whether its `kind` is
/// a row of the content is the content's check: the map tools read no content.
fn fixtures(bsp: &Bsp, report: &mut Report) {
    let of = |class: &'static str, key: &'static str| {
        let all = bsp.entities.iter();
        all.filter(move |e| e.classname() == class)
            .filter_map(move |e| e.get(key))
    };
    for e in bsp
        .entities
        .iter()
        .filter(|e| e.classname() == "gm_fixture")
    {
        let named = |key: &str| e.get(key).map(str::trim).filter(|v| !v.is_empty());
        let own = named("key").unwrap_or("?");
        if let Some(door) = named("opens")
            && (door == own || !of("gm_fixture", "key").any(|k| k == door))
        {
            report.faults.push(format!(
                "gm_fixture `{own}` opens `{door}`, which is no other fixture of the map"
            ));
        }
        if let Some(fight) = named("encounter")
            && !of("gm_creature", "encounter").any(|n| n.split('#').next() == Some(fight))
        {
            report.faults.push(format!(
                "gm_fixture `{own}` is guarded by `{fight}`, which no gm_creature of the map is of"
            ));
        }
        if let Some(room) = named("room")
            && !of("gm_area", "key").any(|k| k == room)
        {
            report.faults.push(format!(
                "gm_fixture `{own}` stands in `{room}`, which is no gm_area of the map"
            ));
        }
    }
}

/// Check a loaded map. `scenery` is the list of model keys props may name.
pub fn check(bsp: &Bsp, scenery: Option<&BTreeSet<String>>) -> Report {
    let mut report = Report::default();
    if !bsp.has_crouch_hull() {
        report
            .faults
            .push("no crouched hull (gm-tools map crouch)".into());
    }
    if bsp.models.len() != 1 {
        report.faults.push(format!(
            "{} models: only the world is drawn and collided with",
            bsp.models.len()
        ));
    }
    if !lightmaps_fit(bsp) {
        report.faults.push(format!(
            "the lightmaps do not fit the client's {ATLAS}x{ATLAS} atlas"
        ));
    }
    entities(bsp, &mut report);
    fixtures(bsp, &mut report);
    props(bsp, scenery, &mut report);
    reach(bsp, &mut report);
    let lights = bsp
        .entities
        .iter()
        .filter(|e| e.classname() == "light")
        .count();
    let flames = bsp.flames().len();
    report.notes.push(format!(
        "{} entities, {lights} lights of which {flames} have a flame",
        bsp.entities.len()
    ));
    report
}

/// `[art] max_zone_textures`: how many textures one map's array holds.
pub const MAX_ZONE_TEXTURES: usize = 32;

/// What is wrong with a map's textures (CONTENT.md 15): too many for one array, or a
/// name without pixels in the map that no tile and no older name answers to, which a
/// client would draw as a checkerboard.
pub fn textures(textures: &[gm_bsp::MipTex], table: &crate::tiles::Table) -> Vec<String> {
    let mut faults = Vec::new();
    let drawn: Vec<&gm_bsp::MipTex> = textures
        .iter()
        .filter(|t| {
            !["clip", "skip", "trigger"]
                .iter()
                .any(|n| t.name.starts_with(n))
        })
        .collect();
    if drawn.len() > MAX_ZONE_TEXTURES {
        faults.push(format!(
            "{} textures: one map's array holds {MAX_ZONE_TEXTURES}",
            drawn.len()
        ));
    }
    let names = table.names();
    for t in drawn {
        if t.pixels.is_some() || t.name.starts_with("sky") {
            continue;
        }
        match names.iter().find(|(n, _)| *n == t.name) {
            None => faults.push(format!(
                "texture {}: no tile and no older name in textures.toml",
                t.name
            )),
            Some((_, row)) if (t.width, t.height) != (row.span as u32, row.span as u32) => faults
                .push(format!(
                    "texture {}: {}x{} in the map, the tile's span is {} (rebuild the map)",
                    t.name, t.width, t.height, row.span
                )),
            Some(_) => {}
        }
    }
    faults
}

/// The props drawn by a trial or question (`passed:<key>`, `unpassed:<key>`) whose key is
/// none of `keys` (the pack's trials, its questions among them as acts): such a prop would be
/// drawn the one way for everybody for ever.
pub fn passes(bsp: &Bsp, keys: &BTreeSet<String>) -> Vec<String> {
    bsp.props()
        .iter()
        .filter_map(|p| {
            let key = p.when.as_ref()?.passes()?;
            (!keys.contains(key)).then(|| {
                format!(
                    "gm_prop `{}` is drawn by `{key}`, which is no trial or question of the pack",
                    p.model
                )
            })
        })
        .collect()
}

/// The keys a `passed:` may name: the pack's trials, with its questions carried among them.
pub fn pack_keys(content: &Path) -> Result<BTreeSet<String>> {
    let pack = gm_content::load_dir(content, gm_core::tick::TickRate::COMBAT)
        .with_context(|| format!("loading the pack of {}", content.display()))?;
    let trials = pack.trials.iter().map(|t| t.key.clone());
    Ok(trials
        .chain(pack.quests.iter().map(|q| q.key.clone()))
        .collect())
}

/// The model keys of a scenery list: the names of the tables of `scenery.toml`.
pub fn scenery_keys(path: &Path) -> Result<BTreeSet<String>> {
    let text =
        std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    let table: toml::Table = text
        .parse()
        .with_context(|| format!("parsing {}", path.display()))?;
    Ok(table
        .into_iter()
        .filter(|(_, v)| v.is_table())
        .map(|(k, _)| k)
        .collect())
}

/// `gm-tools map check`: print each map's report; fail if any has a fault.
pub fn check_cli(
    maps: &[std::path::PathBuf],
    scenery: &Path,
    tiles: &Path,
    content: &Path,
) -> Result<()> {
    let keys = if content.join("trials.toml").is_file() {
        Some(pack_keys(content)?)
    } else {
        None
    };
    let table = if tiles.join("textures.toml").is_file() {
        Some(crate::tiles::Table::load(tiles)?)
    } else {
        None
    };
    let models = if scenery.is_file() {
        Some(scenery_keys(scenery)?)
    } else {
        None
    };
    let mut bad = 0;
    for path in maps {
        let bsp = Bsp::load(path).with_context(|| format!("loading {}", path.display()))?;
        let mut report = check(&bsp, models.as_ref());
        if let Some(table) = &table {
            report.faults.extend(textures(&bsp.textures, table));
        }
        if let Some(keys) = &keys {
            report.faults.extend(passes(&bsp, keys));
        }
        for fault in &report.faults {
            println!("map check: {}: FAULT: {fault}", path.display());
        }
        println!(
            "map check: {}: {} ({})",
            path.display(),
            if report.faults.is_empty() {
                "ok"
            } else {
                "FAILED"
            },
            report.notes.join("; ")
        );
        bad += usize::from(!report.faults.is_empty());
    }
    if bad > 0 {
        bail!("{bad} of {} maps failed the check", maps.len());
    }
    Ok(())
}

const LUMP_NAMES: [&str; NUM_LUMPS] = [
    "entities",
    "planes",
    "textures",
    "vertices",
    "visibility",
    "nodes",
    "texinfo",
    "faces",
    "lighting",
    "clipnodes",
    "leaves",
    "marksurfaces",
    "edges",
    "surfedges",
    "models",
];

/// The most of a map's light samples another machine's `light` may bake differently, as a
/// share of them, and the most any one may differ by (of 255). On one machine `light
/// -threads 1` is the same bytes every time; between machines its arithmetic may not be
/// (measured 2026-12-23: one of GitHub's runners against the development machine, the
/// test room, 6 of 4,896 samples by 1 or 2; another runner, all five maps the same bytes).
/// A light that was moved or a map that was not rebuilt differs in most of its samples.
pub const LIGHT_DRIFT_SHARE: f64 = 0.01;
pub const LIGHT_DRIFT_MOST: u8 = 12;

/// One thing that differs between two compiled maps.
#[derive(Clone, Debug, PartialEq)]
pub struct Difference {
    pub what: String,
    /// Baked light that differs no more than another machine's would.
    pub drift: bool,
}

/// How two byte strings differ: not at all, or in how many bytes, by how much on average
/// and at most (the lengths, when they are not the same).
fn differ(a: &[u8], b: &[u8]) -> Option<(String, bool)> {
    if a == b {
        return None;
    }
    if a.len() != b.len() {
        return Some((format!("{} bytes against {}", a.len(), b.len()), false));
    }
    let n = a.iter().zip(b).filter(|(x, y)| x != y).count();
    let sum: u64 = a.iter().zip(b).map(|(x, y)| x.abs_diff(*y) as u64).sum();
    let most = a
        .iter()
        .zip(b)
        .map(|(x, y)| x.abs_diff(*y))
        .max()
        .unwrap_or(0);
    let small = n as f64 <= a.len() as f64 * LIGHT_DRIFT_SHARE && most <= LIGHT_DRIFT_MOST;
    Some((
        format!(
            "{n} of {} bytes differ, by {:.2} on average and {most} at most",
            a.len(),
            sum as f64 / n as f64
        ),
        small,
    ))
}

/// What differs between two compiled maps, lump by lump, and between their `.lit` files.
pub fn differences(a: &Path, b: &Path) -> Result<Vec<Difference>> {
    let read = |p: &Path| std::fs::read(p).with_context(|| format!("reading {}", p.display()));
    let (bytes_a, bytes_b) = (read(a)?, read(b)?);
    let mut out = Vec::new();
    if bytes_a != bytes_b {
        let (ha, hb) = (Bsp::parse_header(&bytes_a)?, Bsp::parse_header(&bytes_b)?);
        let lump = |bytes: &[u8], l: gm_bsp::Lump| {
            bytes
                .get(l.ofs as usize..(l.ofs + l.len) as usize)
                .map(<[u8]>::to_vec)
                .unwrap_or_default()
        };
        for (i, name) in LUMP_NAMES.iter().enumerate() {
            if let Some((d, small)) =
                differ(&lump(&bytes_a, ha.lumps[i]), &lump(&bytes_b, hb.lumps[i]))
            {
                out.push(Difference {
                    what: format!("lump {name}: {d}"),
                    // Only the light may drift: geometry, hulls and visibility may not.
                    drift: small && i == gm_bsp::LUMP_LIGHTING,
                });
            }
        }
        if out.is_empty() {
            out.push(Difference {
                what: "the lumps are equal but laid out differently".into(),
                drift: false,
            });
        }
    }
    let (lit_a, lit_b) = (a.with_extension("lit"), b.with_extension("lit"));
    match (lit_a.is_file(), lit_b.is_file()) {
        (true, true) => {
            if let Some((d, small)) = differ(&read(&lit_a)?, &read(&lit_b)?) {
                out.push(Difference {
                    what: format!(".lit: {d}"),
                    drift: small,
                });
            }
        }
        (false, false) => {}
        _ => out.push(Difference {
            what: ".lit: one map has it and the other does not".into(),
            drift: false,
        }),
    }
    Ok(out)
}

/// `gm-tools map same`: fail, saying what differs, unless the two maps are byte for byte
/// one; with `light_drift`, baked light may differ as far as another machine's would.
pub fn same_cli(a: &Path, b: &Path, light_drift: bool) -> Result<()> {
    let diffs = differences(a, b)?;
    if diffs.is_empty() {
        println!("map same: {} = {}", a.display(), b.display());
        return Ok(());
    }
    for d in &diffs {
        let note = if d.drift {
            " (another machine's light)"
        } else {
            ""
        };
        println!(
            "map same: {} != {}: {}{note}",
            a.display(),
            b.display(),
            d.what
        );
    }
    if light_drift && diffs.iter().all(|d| d.drift) {
        println!(
            "map same: {} is {} but for light baked on another machine",
            a.display(),
            b.display()
        );
        return Ok(());
    }
    bail!(
        "{} is not {}: rebuild it (gm-tools map build) and commit the result",
        a.display(),
        b.display()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_maps_textures_are_tiles_of_the_table_at_their_spans() {
        let table: crate::tiles::Table = toml::from_str(
            r#"
            [[tile]]
            name = "brick_red"
            span = 192
            source = "a kit, by somebody"
            from = "a sheet"
            licence = "CC0-1.0"
            pixels_sha256 = ""
            [[alias]]
            name = "wall_brick"
            tile = "brick_red"
            "#,
        )
        .unwrap();
        let tex = |name: &str, side: u32, pixels: bool| gm_bsp::MipTex {
            name: name.to_string(),
            width: side,
            height: side,
            pixels: pixels.then(Vec::new),
        };
        let good = [
            tex("brick_red", 192, false),
            tex("wall_brick", 192, false),
            tex("sky_day", 64, false),
            tex("clip", 64, false),
            tex("anything", 64, true),
        ];
        assert_eq!(textures(&good, &table), Vec::<String>::new());
        let said = textures(
            &[tex("brick_rad", 192, false), tex("brick_red", 64, false)],
            &table,
        )
        .join("\n");
        assert!(said.contains("texture brick_rad: no tile"), "{said}");
        assert!(said.contains("the tile's span is 192"), "{said}");
        let many: Vec<_> = (0..33).map(|i| tex(&format!("t{i}"), 64, true)).collect();
        assert!(textures(&many, &table)[0].contains("33 textures"));
    }

    const BUILT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/maps/built");

    fn load(name: &str) -> Bsp {
        Bsp::load(&Path::new(BUILT).join(format!("{name}.bsp"))).expect("the map is built")
    }

    #[test]
    fn every_committed_map_passes() {
        for name in [
            "test_room",
            "arena",
            "town",
            "dungeon",
            "title",
            "vocab",
            "smithy",
            "cloister",
            "church",
            "porter_lodge",
            "masters_shelter",
            "infirmary",
            "monastery_barn",
        ] {
            let report = check(&load(name), None);
            assert!(report.faults.is_empty(), "{name}: {:?}", report.faults);
        }
    }

    #[test]
    fn the_vocabulary_map_names_only_models_it_is_given() {
        let bsp = load("vocab");
        let all: BTreeSet<String> = bsp.props().into_iter().map(|p| p.model).collect();
        assert!(check(&bsp, Some(&all)).faults.is_empty());
        let mut some = all.clone();
        some.remove("barrel");
        let faults = check(&bsp, Some(&some)).faults;
        assert_eq!(
            faults,
            ["gm_prop model `barrel` is not in the scenery list"]
        );
    }

    /// A prop drawn by a trial or question names one of the pack's (TB-222): a key the pack
    /// has passes, one it has not is refused, a misspelt word is no condition at all.
    #[test]
    fn a_prop_drawn_by_a_passed_key_names_a_trial_or_question_of_the_pack() {
        let mut bsp = load("vocab");
        let prop = |when: &str| {
            let text = format!(
                r#"{{ "classname" "gm_prop" "origin" "0 0 0" "model" "barrel" "when" "{when}" }}"#
            );
            gm_bsp::entity::parse_entities(&text).unwrap().remove(0)
        };
        bsp.entities.push(prop("passed:toma_attack"));
        bsp.entities.push(prop("unpassed:toma_attack"));
        bsp.entities.push(prop("passed:yard"));
        let content = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content"));
        let keys = pack_keys(content).expect("the pack");
        assert!(keys.contains("toma_attack") && keys.contains("yard"));
        assert!(passes(&bsp, &keys).is_empty());
        bsp.entities.push(prop("unpassed:toma_atack"));
        assert_eq!(
            passes(&bsp, &keys),
            [
                "gm_prop `barrel` is drawn by `toma_atack`, which is no trial or question of the pack"
            ]
        );
        bsp.entities.push(prop("passing:yard"));
        assert!(
            check(&bsp, None)
                .faults
                .iter()
                .any(|f| f.contains("unpassed:<key>"))
        );
    }

    /// The faults of the vocabulary map with its entities rewritten by `edit`.
    fn faults_after(edit: impl Fn(&mut Vec<Entity>)) -> Vec<String> {
        let mut bsp = load("vocab");
        edit(&mut bsp.entities);
        check(&bsp, None).faults
    }

    fn set(e: &mut Entity, key: &str, value: &str) {
        match e.props.iter_mut().find(|(k, _)| k == key) {
            Some(p) => p.1 = value.into(),
            None => e.props.push((key.into(), value.into())),
        }
    }

    fn first<'a>(es: &'a mut [Entity], class: &str) -> &'a mut Entity {
        es.iter_mut()
            .find(|e| e.classname() == class)
            .expect("the class is in the map")
    }

    #[test]
    fn a_fault_is_said_in_words() {
        // A goal behind the wall: nobody walks there.
        let f = faults_after(|es| set(first(es, "gm_goal"), "origin", "0 2000 24"));
        assert_eq!(
            f,
            ["gm_goal at 0 2000 24: no body can walk there from the first spawn"]
        );
        // A goal's key twice.
        let f = faults_after(|es| {
            let keys: Vec<usize> = (0..es.len())
                .filter(|&i| es[i].classname() == "gm_goal")
                .collect();
            set(&mut es[keys[1]], "key", "arrival");
        });
        assert_eq!(f, ["gm_goal `arrival` is in the map twice"]);
        // An unknown class, a missing key, a misspelt condition.
        let f = faults_after(|es| set(first(es, "gm_altar"), "classname", "gm_zone"));
        assert!(
            f[0].contains("gm_zone") && f[0].contains("not a class"),
            "{f:?}"
        );
        let f = faults_after(|es| set(first(es, "gm_travel"), "to", " "));
        assert_eq!(f.len(), 1);
        assert!(f[0].ends_with("no `to`"), "{f:?}");
        let f = faults_after(|es| {
            let gate = es.iter_mut().find(|e| e.get("when").is_some()).unwrap();
            set(gate, "when", "closed:arena");
        });
        assert!(f[0].starts_with("1 of 9 gm_prop cannot be read"), "{f:?}");
        // No spawn at all.
        let f = faults_after(|es| {
            es.retain(|e| !matches!(e.classname(), "gm_spawn" | "info_player_start"))
        });
        assert!(f.iter().any(|x| x.starts_with("no spawn")), "{f:?}");
    }

    /// START.md 5, "Doors": the dungeon's doors and chests name each other, their guards
    /// and their rooms, and a name that is not in the map is a fault in words.
    #[test]
    fn a_fixture_names_what_is_in_the_map() {
        let dungeon = || load("dungeon");
        let named = |es: &mut [Entity], key: &str| -> usize {
            let is = |e: &Entity| e.classname() == "gm_fixture" && e.get("key") == Some(key);
            es.iter().position(is).expect("the fixture is in the map")
        };
        let after = |edit: &dyn Fn(&mut Vec<Entity>)| {
            let mut bsp = dungeon();
            edit(&mut bsp.entities);
            check(&bsp, None).faults
        };
        assert_eq!(check(&dungeon(), None).faults, Vec::<String>::new());
        assert_eq!(dungeon().fixtures().len(), 8);
        let f = after(&|es| {
            let chest = named(es, "chest_hall");
            set(&mut es[chest], "opens", "door_cellar");
        });
        let want =
            "gm_fixture `chest_hall` opens `door_cellar`, which is no other fixture of the map";
        assert_eq!(f, [want]);
        let f = after(&|es| {
            let chest = named(es, "chest_gate");
            set(&mut es[chest], "encounter", "gatehouse");
            set(&mut es[chest], "room", "gatehouse");
        });
        assert_eq!(f.len(), 2, "{f:?}");
        assert!(
            f[0].ends_with("which no gm_creature of the map is of"),
            "{f:?}"
        );
        assert!(f[1].ends_with("which is no gm_area of the map"), "{f:?}");
        let f = after(&|es| {
            let door = named(es, "door_altar");
            set(&mut es[door], "key", "door_hall");
        });
        assert!(
            f.contains(&"gm_fixture `door_hall` is in the map twice".to_string()),
            "{f:?}"
        );
        assert!(f.iter().any(|x| x.contains("opens `door_altar`")), "{f:?}");
        let f = after(&|es| {
            let door = named(es, "door_warden");
            set(&mut es[door], "origin", "832 -64 -1000");
        });
        assert_eq!(f.len(), 1, "{f:?}");
        assert!(
            f[0].ends_with("no body can walk there from the first spawn"),
            "{f:?}"
        );
    }

    #[test]
    fn a_map_is_itself_and_not_another() {
        let (town, arena) = (
            Path::new(BUILT).join("town.bsp"),
            Path::new(BUILT).join("arena.bsp"),
        );
        assert!(differences(&town, &town).unwrap().is_empty());
        let d = differences(&town, &arena).unwrap();
        assert!(
            d.iter().any(|l| l.what.starts_with("lump entities")),
            "{d:?}"
        );
        assert!(d.iter().any(|l| l.what.starts_with(".lit")), "{d:?}");
        assert!(
            d.iter().all(|l| !l.drift),
            "another map is not a drift: {d:?}"
        );
        assert!(same_cli(&town, &arena, true).is_err());
    }

    #[test]
    fn a_few_light_samples_off_by_a_little_is_another_machine_and_more_is_not() {
        let mut a = vec![100u8; 1000];
        let b = a.clone();
        assert_eq!(differ(&a, &b), None);
        // Six samples in a thousand, by two at most: what another machine's light does.
        for i in 0..6 {
            a[i * 100] += 1 + (i as u8 % 2);
        }
        let (text, small) = differ(&a, &b).unwrap();
        assert_eq!(
            text,
            "6 of 1000 bytes differ, by 1.50 on average and 2 at most"
        );
        assert!(small);
        // One sample far off, or many a little off: a light moved, a map not rebuilt.
        a[500] = 200;
        assert!(!differ(&a, &b).unwrap().1);
        let c: Vec<u8> = b.iter().map(|v| v + 1).collect();
        assert!(!differ(&c, &b).unwrap().1);
        assert_eq!(
            differ(&[1, 2], &[1, 2, 3]).unwrap(),
            ("2 bytes against 3".into(), false)
        );
    }
}
