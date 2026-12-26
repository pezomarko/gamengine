//! The fixtures' kinds, checked (START.md 5, "Doors"): `assets/content/fixtures.toml` and
//! `raid.toml` against the models they name (`assets/fixtures/models.toml`) and against the
//! maps that place them (`gm_fixture`). `gm-tools content check` runs it; the rows' own
//! shape is the loader's (`gm-content/src/fixtures.rs`).

use std::path::Path;

use anyhow::{Result, bail};
use gm_bsp::Bsp;
use gm_core::build::ContentPack;
use gm_core::fixture::{Axis, FixtureIs, FixtureKind, PartMove};

use crate::fixtures::Row;

/// What is wrong with a kind against the models' table: a model that is no row of it, a
/// part whose place or axis is not its model's (the kind says both again, so that the pack
/// needs no second file), a turn past what the model can turn.
fn against_models(kind: &FixtureKind, models: &[Row], faults: &mut Vec<String>) {
    let row = |key: &str| models.iter().find(|m| m.key == key);
    let named = [&kind.body, &kind.key_model];
    for model in named.into_iter().filter(|m| !m.is_empty()) {
        if row(model).is_none() {
            faults.push(format!(
                "kind {}: no model {model} in models.toml",
                kind.key
            ));
        }
    }
    for (i, part) in kind.parts.iter().enumerate() {
        let Some(model) = row(&part.model) else {
            let (kind, part) = (&kind.key, &part.model);
            faults.push(format!("kind {kind}: no model {part} in models.toml"));
            continue;
        };
        let axis = |a: crate::fixtures::Axis| match a {
            crate::fixtures::Axis::X => Axis::X,
            crate::fixtures::Axis::Y => Axis::Y,
            crate::fixtures::Axis::Z => Axis::Z,
        };
        let moves = match (model.hinge, model.slide) {
            (Some(a), _) => Some(PartMove::Hinge(axis(a))),
            (_, Some(a)) => Some(PartMove::Slide(axis(a))),
            _ => None,
        };
        if moves != Some(part.moves) {
            let (kind, part) = (&kind.key, &part.model);
            faults.push(format!(
                "kind {kind}: {part} does not move as its model's row says"
            ));
        }
        // A part `of` a body stands where its row puts it; one of no body (a leaf) where
        // the kind hangs it.
        if model.of.is_some() && model.at.is_some_and(|at| at != part.at) {
            let (kind, part) = (&kind.key, &part.model);
            faults.push(format!("kind {kind}: {part} is not at its model's `at`"));
        }
        let most = kind
            .states
            .iter()
            .filter_map(|s| s.parts.get(i))
            .map(|t| t.abs());
        let most = most.fold(0.0, f32::max);
        if matches!(part.moves, PartMove::Hinge(_)) && model.swing.is_some_and(|s| most > s) {
            let (kind, part) = (&kind.key, &part.model);
            faults.push(format!(
                "kind {kind}: {part} turns {most}, past its model's swing"
            ));
        }
    }
}

/// What is wrong with a map's fixtures against the pack: a kind the pack has not, a door
/// that does not stand square to the map, a chest nobody guards or whose `opens` is no
/// door, a door of a kind that asks a key and has no chest, and a raid that ends with an
/// encounter no creature of the map is of.
fn against_map(name: &str, bsp: &Bsp, pack: &ContentPack, faults: &mut Vec<String>) {
    let posts = bsp.fixtures();
    let placed = gm_bsp::fixtures::placed(&posts, &pack.fixtures);
    let fights: Vec<String> = bsp
        .creature_posts()
        .iter()
        .map(|p| {
            p.encounter
                .split('#')
                .next()
                .unwrap_or_default()
                .to_string()
        })
        .collect();
    for (i, (post, p)) in posts.iter().zip(&placed).enumerate() {
        let key = &post.key;
        let Some(kind) = pack.fixtures.get(p.kind) else {
            faults.push(format!(
                "{name}: {key} is of the kind {}, which fixtures.toml has not",
                post.kind
            ));
            continue;
        };
        match kind.is {
            FixtureIs::Door => {
                if !post.is_square() {
                    faults.push(format!(
                        "{name}: the door {key} does not stand square to the map"
                    ));
                }
                if !placed.iter().any(|c| c.opens == Some(i)) {
                    faults.push(format!("{name}: no chest holds the key of the door {key}"));
                }
            }
            FixtureIs::Chest => {
                let door = p.opens.and_then(|d| pack.fixtures.get(placed[d].kind));
                if door.is_none_or(|d| d.is != FixtureIs::Door) {
                    faults.push(format!("{name}: the chest {key} opens no door"));
                }
                if !fights.contains(&post.encounter) {
                    faults.push(format!("{name}: nobody guards the chest {key}"));
                }
            }
        }
    }
    for raid in pack.raids.iter().filter(|r| r.map == name) {
        if !fights.contains(&raid.ends) {
            faults.push(format!(
                "{name}: its raid ends with {}, which no creature is of",
                raid.ends
            ));
        }
    }
}

/// The kinds of `pack` against the models in `models` and the built maps in `maps`.
pub fn check(pack: &ContentPack, models: &Path, maps: &Path) -> Result<()> {
    let mut faults = Vec::new();
    if !pack.fixtures.is_empty() {
        let rows = crate::fixtures::load(models)?;
        for kind in &pack.fixtures {
            against_models(kind, &rows, &mut faults);
        }
    }
    let mut placed = 0;
    // (Every map a raid names, and the dungeon whether or not one does; each once.)
    let mut names: Vec<String> = pack.raids.iter().map(|r| r.map.clone()).collect();
    names.push("dungeon".to_string());
    names.sort();
    names.dedup();
    for name in names {
        let path = maps.join(format!("{name}.bsp"));
        if let Ok(bsp) = Bsp::load(&path) {
            placed += bsp.fixtures().len();
            against_map(&name, &bsp, pack, &mut faults);
        }
    }
    faults.sort();
    faults.dedup();
    if !faults.is_empty() {
        bail!("fixtures:\n  {}", faults.join("\n  "));
    }
    let (kinds, raids) = (pack.fixtures.len(), pack.raids.len());
    println!(
        "content: {kinds} kinds of fixtures, {raids} raids, {placed} fixtures placed, checked"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use gm_core::tick::TickRate;

    const CONTENT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
    const MODELS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/fixtures");
    const MAPS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/maps/built");

    fn pack() -> ContentPack {
        gm_content::load_dir(Path::new(CONTENT), TickRate::COMBAT).expect("content")
    }

    #[test]
    fn the_shipped_kinds_fit_their_models_and_the_dungeon() {
        check(&pack(), Path::new(MODELS), Path::new(MAPS)).expect("the kinds are sound");
    }

    #[test]
    fn what_does_not_fit_is_said_in_words() {
        let why = |pack: &ContentPack| {
            let fault = check(pack, Path::new(MODELS), Path::new(MAPS));
            fault.expect_err("it is refused").to_string()
        };
        let mut p = pack();
        p.fixtures[0].parts[0].model = "door_of_glass".into();
        assert!(why(&p).contains("no model door_of_glass"), "{}", why(&p));
        let mut p = pack();
        let chest = p
            .fixtures
            .iter()
            .position(|k| k.key == "chest_plain")
            .unwrap();
        p.fixtures[chest].parts[0].at = [-12.0, 0.0, 16.0];
        assert!(
            why(&p).contains("is not at its model's `at`"),
            "{}",
            why(&p)
        );
        p.fixtures[chest].parts[0].moves = PartMove::Hinge(Axis::Z);
        assert!(
            why(&p).contains("does not move as its model's row says"),
            "{}",
            why(&p)
        );
        let mut p = pack();
        p.fixtures.retain(|k| k.key != "door_boss");
        assert!(
            why(&p).contains("door_boss, which fixtures.toml has not"),
            "{}",
            why(&p)
        );
        let mut p = pack();
        p.raids[0].ends = "dragon".into();
        assert!(why(&p).contains("ends with dragon"), "{}", why(&p));
    }
}
