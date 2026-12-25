//! `gm-tools scenes` (docs/SCENES.md 8.2): the scene table against the tables its beats
//! name (a cue, a sentence, a clip, a model) and against the built maps: every anchor a
//! row can be played at, with the marks that can be stood on there, and whether each
//! shot's eye finds a stand. A mark in a wall is found here before it is found by a
//! player.
//!
//! What a row itself may be is `gm_core::scene::faults`, which `gm-content` runs when it
//! reads the table. The standing and the eye are asked of the map through the functions
//! the zone's runner and the client's player use (`SceneDef::seat`, `seating`,
//! `SceneDef::eye`), so that what passes here is what a player gets.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use clap::Subcommand;
use glam::Vec3;
use gm_bsp::Bsp;
use gm_core::scene::{
    About, BeatKind, FLOOR, Frame, MAX_PLAYERS, MAX_WORDS, MarkSet, Part, SceneDef, Seat, Start,
};
use gm_core::tick::TickRate;
use gm_core::trace::{CollisionWorld, Hull};

#[derive(Subcommand)]
pub enum ScenesCmd {
    /// The table against the other tables; with `--maps`, against every built map too.
    Check {
        #[arg(long, default_value = "assets/content")]
        content: PathBuf,
        /// A directory of built maps (`assets/maps/built`): every anchor of each is tried.
        #[arg(long)]
        maps: Option<PathBuf>,
    },
}

pub fn run(cmd: ScenesCmd) -> Result<()> {
    let ScenesCmd::Check { content, maps } = cmd;
    let rows = rows(&content)?;
    let mut faults = table_faults(&content, &rows)?;
    if let Some(dir) = maps {
        for (name, bsp) in built_maps(&dir)? {
            let (lines, bad) = map_report(&name, &bsp, &rows);
            for line in lines {
                println!("{line}");
            }
            faults.extend(bad);
        }
    }
    for fault in &faults {
        eprintln!("scenes: {fault}");
    }
    if !faults.is_empty() {
        bail!("{} fault(s) in the scenes", faults.len());
    }
    println!("scenes: {} rows are sound", rows.len());
    Ok(())
}

/// `content check`'s part of it: the rows are sound and name what exists.
pub fn check_table(content: &Path) -> Result<()> {
    let rows = rows(content)?;
    let faults = table_faults(content, &rows)?;
    for fault in &faults {
        eprintln!("scenes: {fault}");
    }
    if !faults.is_empty() {
        bail!("{} fault(s) in the scenes", faults.len());
    }
    println!("scenes: {} rows are sound", rows.len());
    Ok(())
}

/// The rows of a content directory (none without a `scenes.toml`).
pub fn rows(content: &Path) -> Result<Vec<SceneDef>> {
    let path = content.join("scenes.toml");
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e).with_context(|| format!("reading {}", path.display())),
    };
    Ok(gm_content::scenes::load(&text)?)
}

/// The keys of a TOML file's `[[table]]` rows or of its top-level tables; none for a
/// file that is not there.
fn keys_of(path: &Path, rows: Option<&str>) -> Result<Option<Vec<String>>> {
    let Ok(text) = std::fs::read_to_string(path) else {
        return Ok(None);
    };
    let doc: toml::Table = text
        .parse()
        .with_context(|| format!("parsing {}", path.display()))?;
    let keys = match rows {
        Some(name) => {
            let list = doc.get(name).and_then(|v| v.as_array());
            let key = |row: &toml::Value| row.get("key")?.as_str().map(str::to_string);
            list.into_iter().flatten().filter_map(key).collect()
        }
        None => doc.keys().cloned().collect(),
    };
    Ok(Some(keys))
}

/// What the rows name of other tables (docs/SCENES.md 3.6): a cue that exists, a sentence
/// the words table has (or the starter's own word), a clip of the bundle, a model of the
/// fixtures' table. Called by `content check` too.
pub fn table_faults(content: &Path, rows: &[SceneDef]) -> Result<Vec<String>> {
    let clips = keys_of(&content.join("anims.toml"), Some("clip"))?.unwrap_or_default();
    let models = keys_of(&content.join("../fixtures/models.toml"), None)?;
    let mut out = Vec::new();
    for row in rows {
        let mut bad = |why: String| out.push(format!("scene {}: {why}", row.key));
        for beat in &row.beats {
            match &beat.kind {
                BeatKind::Cue { cue, .. } if gm_model::sound::Cue::named(cue).is_none() => {
                    bad(format!("no cue {cue:?}"));
                }
                BeatKind::Words { key, .. } if !sentence_exists(key) => {
                    bad(format!("no sentence {key:?} in the words table"));
                }
                BeatKind::Pose { clip, .. } if !clip.is_empty() && !clips.contains(clip) => {
                    bad(format!("no clip {clip:?} in anims.toml"));
                }
                BeatKind::Thing(thing) if !thing.model.is_empty() => match &models {
                    Some(known) if known.contains(&thing.model) => {}
                    Some(_) => bad(format!("no model {:?} in the fixtures' table", thing.model)),
                    None => bad(format!("a thing {:?}, and no fixtures' table", thing.model)),
                },
                _ => {}
            }
        }
    }
    Ok(out)
}

/// A row's `words`: `{0}` to `{2}` (the starter's own word), or `family.key.field` of the
/// words table.
fn sentence_exists(key: &str) -> bool {
    if let Some(n) = key.strip_prefix('{').and_then(|k| k.strip_suffix('}')) {
        return n.parse::<usize>().is_ok_and(|n| n < MAX_WORDS);
    }
    let Some((family, rest)) = key.split_once('.') else {
        return false;
    };
    let Some((inner, field)) = rest.rsplit_once('.') else {
        return false;
    };
    gm_words::find(family, inner, field).is_some()
}

/// Every `.bsp` of a directory, by name.
fn built_maps(dir: &Path) -> Result<Vec<(String, Bsp)>> {
    let mut maps = Vec::new();
    let list = std::fs::read_dir(dir).with_context(|| format!("reading {}", dir.display()))?;
    let mut paths: Vec<PathBuf> = list.filter_map(|e| Some(e.ok()?.path())).collect();
    paths.sort();
    for path in paths {
        if path.extension().is_some_and(|e| e == "bsp") {
            let name = path.file_stem().unwrap_or_default().to_string_lossy();
            let bsp = Bsp::load(&path).with_context(|| format!("loading {}", path.display()))?;
            maps.push((name.into_owned(), bsp));
        }
    }
    Ok(maps)
}

/// A place of a map a row can be played at.
struct Anchor {
    /// What it is called in a report: a fixture's key, `altar 2`.
    name: String,
    row: usize,
    frame: Frame,
    /// The key of its room's areas; empty: those its origin lies in.
    room: String,
    /// The set of marks the map names for it.
    set: Option<String>,
}

/// The floor under a point of a map, within a body's height of it.
fn floor_under(bsp: &Bsp, at: Vec3) -> Option<f32> {
    let tr = bsp.trace(Hull::Point, at + Vec3::Z * 32.0, at - Vec3::Z * 64.0);
    (!tr.start_solid && tr.fraction < 1.0).then_some(tr.end.z)
}

/// The row a fixture's kind plays, until the fixtures' own table names it (START.md 5,
/// "Doors"): the row of the kind's own key, else of its first word (`chest_plain`: `chest`).
fn row_of_kind(kind: &str, rows: &[SceneDef]) -> Option<usize> {
    let by = |key: &str| {
        rows.iter()
            .position(|r| r.key == key && r.about == About::Fixture)
    };
    by(kind).or_else(|| by(kind.split('_').next()?))
}

/// The anchors of a map: its `gm_fixture`s, and its `gm_altar`s for the row `rite` (at the
/// altar's stone, the `altar*` prop nearest the point, looking to the point: the frame of
/// a post).
fn anchors(bsp: &Bsp, rows: &[SceneDef]) -> (Vec<Anchor>, Vec<String>) {
    let (mut out, mut faults) = (Vec::new(), Vec::new());
    for e in bsp
        .entities
        .iter()
        .filter(|e| e.classname() == "gm_fixture")
    {
        let key = e.get("key").unwrap_or("?").to_string();
        let (Some(at), Some(kind)) = (e.origin(), e.get("kind")) else {
            faults.push(format!("{key}: a fixture without a place or a kind"));
            continue;
        };
        let Some(row) = row_of_kind(kind, rows) else {
            continue;
        };
        let floor = floor_under(bsp, at).unwrap_or(at.z);
        let scale = e.f32("scale").unwrap_or(1.0);
        out.push(Anchor {
            name: key,
            row,
            frame: Frame::new(
                Vec3::new(at.x, at.y, floor),
                e.f32("angle").unwrap_or(0.0),
                scale,
            ),
            room: e.get("room").unwrap_or_default().to_string(),
            set: e.get("marks").filter(|m| !m.is_empty()).map(str::to_string),
        });
    }
    let Some(rite) = rows
        .iter()
        .position(|r| r.key == "rite" && r.about == About::Post)
    else {
        return (out, faults);
    };
    let stones: Vec<Vec3> = bsp
        .props()
        .into_iter()
        .filter(|p| p.model.starts_with("altar"))
        .map(|p| p.origin)
        .collect();
    let altars = bsp.entities.iter().filter(|e| e.classname() == "gm_altar");
    for (n, point) in altars.filter_map(|e| e.origin()).enumerate() {
        let far = |s: &Vec3| (*s - point).truncate().length();
        let near = stones.iter().copied().filter(|s| far(s) <= 96.0);
        // (An altar with no stone of its own, as the tests' court has one, has no front
        // a map can be asked about: nothing is tried there.)
        let Some(stone) = near.min_by(|a, b| far(a).total_cmp(&far(b))) else {
            continue;
        };
        let floor = floor_under(bsp, point).unwrap_or(point.z);
        out.push(Anchor {
            name: format!("altar {n}"),
            row: rite,
            frame: Frame::of_post(stone, Vec3::new(point.x, point.y, floor)),
            room: String::new(),
            set: None,
        });
    }
    (out, faults)
}

/// Whether a body can stand at a place of an anchor's floor, as the zone's runner asks it
/// (`gm-server/src/zone/scenes.rs`, `standable`): on the floor within a step of the
/// anchor's, in sight of the anchor, in its room. Where it then stands.
fn stands(bsp: &Bsp, frame: &Frame, room: &[(Vec3, Vec3)], at: Vec3) -> Option<Vec3> {
    let up = -Hull::Player.mins().z;
    let top = at + Vec3::Z * (up + FLOOR);
    let down = bsp.trace(Hull::Player, top, top - Vec3::Z * (2.0 * FLOOR));
    if down.start_solid || down.fraction >= 1.0 {
        return None;
    }
    let origin = down.end;
    let eye = frame.origin() + Vec3::Z * (up + 8.0);
    if bsp.trace(Hull::Point, eye, origin + Vec3::Z * 8.0).fraction < 1.0 {
        return None;
    }
    let feet = origin - Vec3::Z * up;
    let inside = |(lo, hi): &(Vec3, Vec3)| feet.cmpge(*lo).all() && feet.cmple(*hi).all();
    (room.is_empty() || room.iter().any(inside)).then_some(origin)
}

/// The boxes of an anchor's room: the areas of the key it names, else those its origin
/// lies in and every area of their keys.
fn room_of(bsp: &Bsp, anchor: &Anchor) -> Vec<(Vec3, Vec3)> {
    let areas = bsp.areas();
    let at = anchor.frame.origin() + Vec3::Z;
    let keys: Vec<&str> = match anchor.room.as_str() {
        "" => areas
            .iter()
            .filter(|a| a.contains(at))
            .map(|a| a.key.as_str())
            .collect(),
        key => vec![key],
    };
    let of_it = areas.iter().filter(|a| keys.contains(&a.key.as_str()));
    of_it.map(|a| (a.min, a.max)).collect()
}

/// The marks of a set that can be stood on at an anchor, as seats, and those that cannot.
fn seats(bsp: &Bsp, def: &SceneDef, set: &MarkSet, anchor: &Anchor) -> (Vec<Seat>, Vec<u8>) {
    let room = room_of(bsp, anchor);
    let (mut ok, mut dropped) = (Vec::new(), Vec::new());
    for mark in 0..set.marks.len() as u8 {
        let place = def.seat(set, &anchor.frame, mark, 0);
        let stood = place.and_then(|(at, yaw)| Some((stands(bsp, &anchor.frame, &room, at)?, yaw)));
        match stood {
            Some((at, yaw)) => ok.push(Seat {
                id: 1 + ok.len() as u32,
                part: match ok.len() {
                    0 => Part::Opener,
                    n if n < MAX_PLAYERS => Part::Player,
                    _ => Part::Companion,
                },
                mark,
                slot: 0,
                at: at.into(),
                yaw,
            }),
            None => dropped.push(mark),
        }
    }
    (ok, dropped)
}

/// One anchor tried with one set: a line for the report, how many of its marks can be
/// stood on, and its faults. A set seats a party when its opener's mark and at least five
/// of its marks can be stood on (the runner passes a mark over that cannot).
fn try_set(
    bsp: &Bsp,
    def: &SceneDef,
    (n, set): (u8, &MarkSet),
    anchor: &Anchor,
) -> (String, usize, Vec<String>) {
    let (cast, dropped) = seats(bsp, def, set, anchor);
    let name = if set.name.is_empty() {
        "its own"
    } else {
        &set.name
    };
    let mut faults = Vec::new();
    if dropped.contains(&0) {
        faults.push(format!(
            "set {name}: the opener's mark cannot be stood on (a wall, a ledge, out of the \
             room, out of the anchor's sight)"
        ));
    }
    let least = set.marks.len().min(MAX_PLAYERS);
    if cast.len() < least {
        faults.push(format!(
            "set {name}: {} of its marks can be stood on; a party is {least}",
            cast.len()
        ));
    }
    // Bodies are boxes on the world's axes: two that stand in each other here.
    for (i, a) in cast.iter().enumerate() {
        for b in &cast[..i] {
            let d = (Vec3::from(a.at) - Vec3::from(b.at)).abs();
            if d.x < 32.0 - 1e-3 && d.y < 32.0 - 1e-3 {
                faults.push(format!(
                    "set {name}: marks {} and {} stand in each other",
                    b.mark, a.mark
                ));
            }
        }
    }
    let mut shots = Vec::new();
    for (i, beat) in def.beats.iter().enumerate() {
        let BeatKind::Shot(shot) = &beat.kind else {
            continue;
        };
        let eye = |cast: &[Seat]| {
            let start = Start {
                row: 0,
                set: n,
                t0: gm_core::scene::ticks(def.lead, TickRate::COMBAT),
                frame: anchor.frame,
                cast: cast.to_vec(),
                ..Start::default()
            };
            let bodies: Vec<Vec3> = cast.iter().map(|s| Vec3::from(s.at)).collect();
            def.eye(&start, shot, bsp, &bodies, &|_| None)
                .map(|e| e.stand)
        };
        let (alone, all) = (eye(&cast[..cast.len().min(1)]), eye(&cast));
        let said = |e: Option<usize>| e.map_or("own eyes".to_string(), |s| format!("stand {s}"));
        shots.push(format!(
            "shot {i}: {} alone, {} with {}",
            said(alone),
            said(all),
            cast.len()
        ));
        if (alone.is_none() || all.is_none()) && !shot.own_eyes {
            faults.push(format!(
                "set {name}: shot {i} finds no stand, and may not be left to the own eyes"
            ));
        }
    }
    let line = format!(
        "set {name}: {} of {} marks stand{}; {}",
        cast.len(),
        set.marks.len(),
        match dropped.is_empty() {
            true => String::new(),
            false => format!(" (not {dropped:?})"),
        },
        shots.join("; ")
    );
    (line, cast.len(), faults)
}

/// Every anchor of a map tried with the set it names, or, where it names none, with the
/// row's own and, if that does not seat a party there, with each of its named sets: the
/// runner's rule (`gm-server/src/zone/scenes.rs`, `set_for`) takes the one with the most
/// marks to stand on.
pub fn map_report(map: &str, bsp: &Bsp, rows: &[SceneDef]) -> (Vec<String>, Vec<String>) {
    let (found, mut faults) = anchors(bsp, rows);
    faults.iter_mut().for_each(|f| *f = format!("{map}: {f}"));
    let mut lines = Vec::new();
    for anchor in &found {
        let def = &rows[anchor.row];
        let at = anchor.frame.origin();
        lines.push(format!(
            "{map}: {} plays `{}` at ({:.0}, {:.0}, {:.0}), yaw {:.0}",
            anchor.name, def.key, at.x, at.y, at.z, anchor.frame.yaw
        ));
        let sets: Vec<(u8, &MarkSet)> = match &anchor.set {
            Some(name) => vec![def.set(name)],
            None => def
                .sets
                .iter()
                .enumerate()
                .map(|(n, s)| (n as u8, s))
                .collect(),
        };
        let mut tried = Vec::new();
        let mut taken: Option<(usize, &str)> = None;
        for set in sets {
            let (line, stand, bad) = try_set(bsp, def, set, anchor);
            lines.push(format!("    {line}"));
            let seats = bad.is_empty();
            tried.extend(bad);
            if seats && taken.is_none_or(|(most, _)| stand > most) {
                taken = Some((stand, &set.1.name));
            }
            // (The row's own is taken as soon as it seats a party.)
            if seats && set.0 == 0 {
                break;
            }
        }
        match taken {
            Some((_, name)) if anchor.set.is_none() && !name.is_empty() => {
                lines.push(format!("    the runner takes `{name}` here"));
            }
            Some(_) => {}
            None => {
                let why = tried
                    .into_iter()
                    .map(|f| format!("{map}: {}: {f}", anchor.name));
                faults.extend(why);
            }
        }
    }
    (lines, faults)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ASSETS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets");

    /// The game's rows name cues, sentences, clips and models that exist.
    #[test]
    fn the_game_s_rows_name_what_exists() {
        let content = Path::new(ASSETS).join("content");
        let rows = rows(&content).unwrap();
        assert!(rows.len() >= 6);
        assert_eq!(table_faults(&content, &rows).unwrap(), Vec::<String>::new());
        assert!(sentence_exists("{1}") && !sentence_exists("{3}"));
        assert!(!sentence_exists("scene.nothing.name") && !sentence_exists("nothing"));
        // A row that names what does not exist is said so.
        let mut bad = rows.clone();
        if let Some(beat) = bad[0]
            .beats
            .iter_mut()
            .find(|b| matches!(b.kind, BeatKind::Cue { .. }))
        {
            beat.kind = BeatKind::Cue {
                cue: "trumpet".into(),
                from: Default::default(),
            };
        }
        let said = table_faults(&content, &bad).unwrap();
        assert_eq!(said, ["scene chest: no cue \"trumpet\""]);
    }

    /// Every anchor of the game's maps seats the players of the row it plays, and every
    /// shot finds its eye there or may be left to the watcher's own.
    #[test]
    fn every_anchor_of_the_game_s_maps_seats_its_row() {
        let rows = rows(&Path::new(ASSETS).join("content")).unwrap();
        let mut anchors = 0;
        for (name, bsp) in built_maps(&Path::new(ASSETS).join("maps/built")).unwrap() {
            let (lines, faults) = map_report(&name, &bsp, &rows);
            for line in &lines {
                println!("{line}");
            }
            anchors += lines.iter().filter(|l| l.contains(" plays `")).count();
            assert_eq!(faults, Vec::<String>::new(), "{name}");
        }
        assert!(
            anchors >= 2,
            "the Town's altar and the Dungeon's: {anchors}"
        );
    }
}
