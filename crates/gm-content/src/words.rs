//! The pack's names from the words table (docs/WORDS.md 5.6). The tables say what things
//! do; `assets/words/en.toml` says what they are called. A hub and a zone serve the pack
//! named ([`load_named`]), so its shape on the wire is what it was and one file renames the
//! world. `load_dir` stays the tables as authored: what the tests and the tools compare.

use std::path::Path;

use gm_core::build::ContentPack;
use gm_core::tick::TickRate;

use crate::ContentError;

/// Give every row of `pack` that has words its name (and a body its blurb). A row without
/// words keeps what its table said; `gm-tools words check` is what fails on one.
pub fn name(pack: &mut ContentPack) {
    let word = |family: &str, key: &str, field: &str| gm_words::find(family, key, field);
    for ability in &mut pack.abilities {
        if let Some(name) = word("ability", &ability.key, "name") {
            ability.ability.name = name.to_string();
        }
    }
    for body in &mut pack.bodies {
        if let Some(name) = word("body", &body.key, "name") {
            body.name = name.to_string();
        }
        if let Some(blurb) = word("body", &body.key, "blurb") {
            body.blurb = blurb.to_string();
        }
    }
    for creature in &mut pack.creatures {
        // Somebody of the town is named by trade (`person.smith`), a creature by its key.
        let named = match creature.npc && !creature.role.is_empty() {
            true => word("person", &creature.role, "name"),
            false => None,
        };
        if let Some(name) = named.or_else(|| word("creature", &creature.key, "name")) {
            creature.name = name.to_string();
        }
    }
    for trial in &mut pack.trials {
        // A step of the journey is named as its stage, a role trial as itself.
        let name = word("stage", &trial.key, "name").or_else(|| word("trial", &trial.key, "name"));
        if let Some(name) = name {
            trial.name = name.to_string();
        }
    }
}

/// [`crate::load_dir`], named: what a hub and a zone serve.
pub fn load_named(dir: &Path, rate: TickRate) -> Result<ContentPack, ContentError> {
    let mut pack = crate::load_dir(dir, rate)?;
    name(&mut pack);
    Ok(pack)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");

    #[test]
    fn the_served_pack_carries_the_tables_names_and_nothing_else_changes() {
        let raw = crate::load_dir(Path::new(DIR), TickRate::COMBAT).expect("content loads");
        let named = load_named(Path::new(DIR), TickRate::COMBAT).expect("content loads");
        let name_of = |key: &str| {
            let (_, def) = named
                .abilities
                .iter()
                .enumerate()
                .find(|(_, a)| a.key == key)
                .unwrap();
            def.ability.name.as_str()
        };
        assert_eq!(name_of("fire_blow"), "Ember Flick");
        assert_eq!(name_of("charge"), "Bull Rush");
        assert_eq!(name_of("sword_2"), "Backcut");
        let creature = |key: &str| {
            named
                .creatures
                .iter()
                .find(|c| c.key == key)
                .unwrap()
                .name
                .as_str()
        };
        assert_eq!(creature("dummy"), "Training Dummy");
        assert_eq!(creature("smith"), "Smith");
        let trial = |key: &str| {
            named
                .trials
                .iter()
                .find(|t| t.key == key)
                .unwrap()
                .name
                .as_str()
        };
        assert_eq!(trial("gate"), "The Gate");
        assert_eq!(trial("warden_vanguard"), "Warden's Trial: Vanguard");
        let whelp = named.bodies.iter().find(|b| b.key == "whelp").unwrap();
        assert!(
            whelp.blurb.starts_with("A lad of barely eighteen"),
            "{}",
            whelp.blurb
        );
        // Every row a player can meet got its words, and a blurb fits its 160 characters.
        for (a, b) in raw.abilities.iter().zip(&named.abilities) {
            assert!(
                gm_words::find("ability", &a.key, "name").is_some(),
                "{}",
                a.key
            );
            assert_eq!(a.ability.steps, b.ability.steps, "{}", a.key);
            assert_eq!(a.ability.id, b.ability.id, "{}", a.key);
            assert_eq!(a.key, b.key);
        }
        for body in &named.bodies {
            assert!(
                body.blurb.len() <= 160 && body.blurb.is_ascii(),
                "{}",
                body.key
            );
        }
        // Nothing but words moved: the builds (the squad's presets are asked for by key).
        assert_eq!(raw.builds, named.builds);
        assert_eq!(raw.abilities.len(), named.abilities.len());
    }
}
