//! The pack's names from the words table (docs/WORDS.md 5.6). The tables say what things
//! do; `assets/words/en.toml` says what they are called. A hub and a zone serve the pack
//! named ([`load_named`]), so its shape on the wire is what it was and one file renames the
//! world. `load_dir` stays the tables as authored: what the tests and the tools compare.

use std::path::Path;

use gm_core::build::{Build, BuildError, ContentPack};
use gm_core::matrix::Attributes;
use gm_core::tick::TickRate;
use gm_words::{P, W, count, find, say, w};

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

/// What a thing is called (WORDS.md 2.11): its template's name in the table; the
/// template's id with its underscores as spaces for one the table does not know.
pub fn item(template: &str) -> String {
    match find("item", template, "name") {
        Some(name) => name.to_string(),
        None => template.replace('_', " "),
    }
}

/// A layer of a craft by its name (`catalyst` is `Element Stone`).
pub fn layer(layer: &str) -> &str {
    find("layer", layer, "name").unwrap_or(layer)
}

/// A zone at the beginning of a sentence: `The Arena`.
pub fn place(zone: &str) -> String {
    gm_words::capital(find("place", zone, "the").unwrap_or(zone))
}

/// Why the rules of `pack` refuse `build`, as the player reads it: what is wrong and what
/// to do (WORDS.md 3.7). The screens offer nothing that is refused here, so what is left
/// (a body or an ability nobody has, a kit slotted by hand) is told in one sentence and is
/// the log's in full: the caller writes `why` there.
pub fn build_refused(pack: &ContentPack, build: &Build, why: &BuildError) -> String {
    let key = match why {
        BuildError::AttributePoints { spent } => {
            let over = spent.saturating_sub(Attributes::FREE_POINTS);
            return count(P::SaidBuildPointsOverText, over.into(), &[]);
        }
        BuildError::AttributeUnderFloor => {
            const KEYS: [&str; 5] = ["str", "agi", "con", "int", "spr"];
            let low = build.body_def(pack).and_then(|body| {
                let floors = body.floors.as_array();
                let i = (0..5).find(|&i| build.attributes.as_array()[i] < floors[i])?;
                Some((find("attribute", KEYS[i], "name")?, body, floors[i]))
            });
            match low {
                Some((attribute, body, floor)) => {
                    let args = [
                        ("attribute", attribute.into()),
                        ("body", (&body.name).into()),
                        ("n", u32::from(floor).into()),
                    ];
                    return say(W::SaidBuildTooLowText, &args);
                }
                None => W::SaidNotPossibleText,
            }
        }
        BuildError::MissingAspect { index, needs } => {
            let ability = pack.abilities.get(*index as usize);
            match (ability, find("element", needs.name(), "name")) {
                (Some(def), Some(element)) => {
                    let args = [
                        ("ability", (&def.ability.name).into()),
                        ("element", element.into()),
                    ];
                    return say(W::SaidBuildNeedsElementText, &args);
                }
                _ => W::SaidNotPossibleText,
            }
        }
        BuildError::TooManyAspects => W::SaidBuildTwoElementsText,
        BuildError::GunNeedsRanged => W::SaidBuildStyleWeaponText,
        BuildError::GunHasNoGuard => W::SaidBuildStyleGuardText,
        BuildError::FirearmNeedsGun(_) => W::SaidBuildGunStyleText,
        BuildError::AttributeOutOfRange
        | BuildError::UnknownAbility(_)
        | BuildError::WrongSlot { .. }
        | BuildError::DuplicateAbility(_)
        | BuildError::SharedCooldownGroup(_)
        | BuildError::TooManyActives
        | BuildError::CreatureOnly(_)
        | BuildError::NotSlottable(_)
        | BuildError::UnknownBody(_)
        | BuildError::BodyFrame => W::SaidNotPossibleText,
    };
    w(key).to_string()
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
            whelp.blurb.starts_with("A boy of fourteen"),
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

    #[test]
    fn a_weapon_says_both_hands_where_it_takes_both_and_nowhere_else() {
        let looks = crate::looks::Looks::load_dir(Path::new(DIR)).expect("looks load");
        let says = |family: &str, key: &str| {
            let line = find(family, key, "line").unwrap_or_default().to_lowercase();
            ["both hands", "two hands", "two-handed"]
                .iter()
                .any(|said| line.contains(said))
        };
        let mut two = 0;
        for t in &looks.templates {
            let takes_both = t.held == "two";
            two += usize::from(takes_both);
            assert_eq!(says("item", &t.key), takes_both, "item {}", t.key);
            for a in &looks.abilities {
                if t.model.is_some() && a.prop == t.model {
                    assert!(takes_both || !says("ability", &a.key), "ability {}", a.key);
                }
            }
        }
        assert!(two >= 7, "{two} weapons take both hands");
    }

    /// Every reason the rules have against a build is a sentence for the player, with the
    /// table's names in it, and says more than "not possible" where a page could be wrong.
    #[test]
    fn a_build_refused_is_told_why() {
        use gm_core::matrix::Element;
        let pack = load_named(Path::new(DIR), TickRate::COMBAT).expect("content loads");
        let brute = pack.body("brute").expect("the Brute");
        let floors = pack.bodies[brute as usize].floors;
        let mut build = Build::of_body(
            &pack,
            brute,
            gm_core::vocab::Mode::Action,
            floors,
            Default::default(),
            Vec::new(),
        )
        .expect("a build of its floors");
        let firebolt = pack.find("firebolt").expect("Firebolt");
        build.attributes.con = floors.con - 1;
        let told = |why: BuildError| build_refused(&pack, &build, &why);
        assert_eq!(
            told(BuildError::AttributePoints { spent: 31 }),
            "That is 1 point more than you have. Take one back first."
        );
        assert_eq!(
            told(BuildError::AttributePoints { spent: 35 }),
            "That is 5 points more than you have. Take some back first."
        );
        assert_eq!(
            told(BuildError::AttributeUnderFloor),
            format!(
                "Constitution cannot go under Brute's base of {}.",
                floors.con
            )
        );
        assert_eq!(
            told(BuildError::MissingAspect {
                index: firebolt,
                needs: Element::Fire
            }),
            "Firebolt needs Fire. Choose Fire as one of your elements."
        );
        assert_eq!(told(BuildError::UnknownBody(99)), w(W::SaidNotPossibleText));
    }
}
