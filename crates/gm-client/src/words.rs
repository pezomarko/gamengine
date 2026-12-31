//! The client's side of the words (WORDS.md 5): the table installed before the first
//! frame, key caps filled from the action map, the few HUD lines that come from the table
//! today, and the log of what was drawn for the lint.

use gm_core::vocab::Mode;
use gm_words::{W, find, say, w};

use crate::keys::{self, Action, Platform};

/// What the page is told when it has no words for this build (an old page beside a new
/// program, a blob of another table). The one sentence that cannot come from the table;
/// a test holds it to `ui.login_error.old_page`.
#[cfg(any(test, target_arch = "wasm32"))]
pub const NO_WORDS: &str = "This page is out of date. Reload it to play.";

/// The table's key-cap tokens that are not an action's own name (`keys::ACTIONS`).
const ALIASES: &[(&str, &str)] = &[
    ("body", "skill1"),
    ("weapon", "skill2"),
    ("signature", "skill3"),
    ("item", "item1"),
    ("next", "next_target"),
    ("build", "character"),
    ("inventory", "bag"),
];

/// The own part of a stage's fight as the zone sent it, for the one place that words it.
pub fn own(part: u16, need: u16, acts: &gm_net::control::Acts) -> gm_words::part::Own {
    gm_words::part::Own {
        part,
        need,
        acts: acts.did(),
        asked: acts.need(),
    }
}

/// The browser's words: the blob `web/boot.js` fetched beside the wasm and left in
/// `globalThis.gmWords` (WORDS.md 5.3). Nothing is drawn before this has succeeded.
#[cfg(target_arch = "wasm32")]
pub fn install_from_page() -> Result<(), String> {
    use wasm_bindgen::JsCast;
    let value = js_sys::Reflect::get(&js_sys::global(), &"gmWords".into())
        .map_err(|_| "the page left no words".to_string())?;
    let bytes = value
        .dyn_into::<js_sys::Uint8Array>()
        .map_err(|_| "the page left no words".to_string())?
        .to_vec();
    let words = gm_words::Words::from_bytes(bytes).map_err(|e| e.to_string())?;
    gm_words::install(words);
    Ok(())
}

/// What a control style is like, in a sentence: under fingers and with the keyboard alone its
/// own where it has one (nobody aims a phone with a mouse).
pub fn style_line(style: Mode, touch: bool) -> String {
    let key = style.name();
    let (form, platform) = match (touch, keys::keyboard_only()) {
        (true, _) => ("line_touch", Platform::Touch),
        (_, true) => ("line_keys", Platform::HERE),
        _ => ("line", Platform::HERE),
    };
    let line = find("style", key, form).or_else(|| find("style", key, "line"));
    caps(line.unwrap_or(""), style, platform)
}

/// The cap of a `{k.NAME}` token for a control style on a platform: an action's own
/// (`{k.guard}`), an alias's (`{k.body}` is the first skill's), or the four of walking. It is
/// the cap the bar draws, letter for letter: a key has one name (WORDS.md 2.14), and a
/// sentence that says `Left click` of the cell that says `LMB` names two. Nothing under
/// fingers, who have none (`caps` says it in words).
pub fn cap(token: &str, style: Mode, platform: Platform) -> Option<String> {
    if platform == Platform::Touch {
        return None;
    }
    if token == "move" {
        return Some(walk_caps(style, platform).join(" "));
    }
    let name = ALIASES
        .iter()
        .find(|(alias, _)| *alias == token)
        .map_or(token, |(_, name)| *name);
    let cap = keys::cap(Action::named(name)?, style, platform);
    (!cap.is_empty()).then(|| cap.to_string())
}

/// The caps of walking, each once: the four keys of a keyboard, a pad's one stick.
pub fn walk_caps(style: Mode, platform: Platform) -> Vec<&'static str> {
    let four = [Action::Forward, Action::Left, Action::Back, Action::Right];
    let mut caps: Vec<&'static str> = Vec::new();
    for cap in four.map(|a| keys::cap(a, style, platform)) {
        if !caps.contains(&cap) {
            caps.push(cap);
        }
    }
    caps
}

/// The way there under fingers, for a sentence that names a key: a server's own (it does not
/// know the hands that read it) or one that has no form for fingers. The control's own word
/// where it is on the glass, else the menu, which has all the rest.
fn finger(token: &str) -> &'static str {
    match token {
        "jump" => w(W::UiHudTouchJump),
        "sit" => w(W::UiHudTouchSit),
        "use" => w(W::UiHudTouchUse),
        "menu" => w(W::UiHudTouchMenu),
        "journey" => w(W::JourneyTitle),
        "people" => w(W::UiFingersToPeople),
        _ => w(W::UiFingersToOther),
    }
}

/// `text` with every `{k.NAME}` key cap filled for this style and platform (WORDS.md
/// 3.8). The table's sentences and a server's alike: a server leaves the token for the
/// client, which knows the keys. A token nobody knows stays, for the lint to find.
pub fn caps(text: &str, style: Mode, platform: Platform) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find("{k.") {
        out.push_str(&rest[..open]);
        let Some(close) = rest[open..].find('}') else {
            rest = &rest[open..];
            break;
        };
        // (In a sentence a pad's pictures are their names: `keys::spelled`.)
        match cap(&rest[open + 3..open + close], style, platform) {
            Some(cap) => out.push_str(&keys::spelled(&cap)),
            None if platform == Platform::Touch => {
                out.push_str(finger(&rest[open + 3..open + close]))
            }
            None => out.push_str(&rest[open..=open + close]),
        }
        rest = &rest[open + close + 1..];
    }
    out.push_str(rest);
    out
}

/// An ability's name for a player: the table's, else the pack's own (a hub with newer
/// content than this program), never the key.
pub fn ability_name(key: &str, packs: &str) -> String {
    find("ability", key, "name").unwrap_or(packs).to_string()
}

/// An item's name for a player; the template's id with its underscores as spaces for one
/// the table does not know.
pub fn item_name(template: &str) -> String {
    match find("item", template, "name") {
        Some(name) => name.to_string(),
        None => template.replace('_', " "),
    }
}

/// A zone's name on a label (`Town`), and inside a sentence (`the Town`); the zone's own
/// id for one the table does not know (a developer's test zone).
pub fn place(zone: &str) -> (&str, &str) {
    let name = find("place", zone, "name").unwrap_or(zone);
    (name, find("place", zone, "the").unwrap_or(name))
}

/// The corner's line while playing: where one is (`place`, its name), and the two keys that
/// open the rest.
pub fn corner(place: &str, style: Mode, platform: Platform) -> String {
    let here = say(W::CornerHere, &[("place", place.into())]);
    let keys = [
        caps(w(W::CornerMenu), style, platform),
        caps(w(W::CornerChat), style, platform),
    ];
    let parts: Vec<&str> = [here.as_str(), keys[0].as_str(), keys[1].as_str()]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect();
    parts.join(w(W::RulesJoin))
}

/// What the journey asks next, as the objective line says it: the stage's `do`, with the
/// place before it when it cannot be done where one stands ("In the Dungeon: Kill the
/// Warden."). `stage` is the stage's key and `its_zone` where it is done. A stage that can be
/// done in more places than that (the rite: the town has an altar too) says so in a line of
/// its own.
pub fn objective(stage: &str, its_zone: &str, here: &str) -> Option<String> {
    let todo = find("stage", stage, "do")?;
    if its_zone == here || here.is_empty() {
        return Some(todo.to_string());
    }
    if let Some(away) = find("stage", stage, "away") {
        return Some(away.to_string());
    }
    Some(say(
        W::JourneyPlacePrefix,
        &[("the", place(its_zone).1.into()), ("do", todo.into())],
    ))
}

#[cfg(not(target_arch = "wasm32"))]
mod log {
    use std::collections::HashSet;
    use std::io::Write;
    use std::sync::{Mutex, OnceLock};

    static LOG: OnceLock<Mutex<(std::fs::File, HashSet<String>)>> = OnceLock::new();

    /// Write every distinct string the client draws from now on to `path`, a line each
    /// (`--words-log`): `gm-tools words lint --log` reads it (WORDS.md 6).
    pub fn to(path: &std::path::Path) -> std::io::Result<()> {
        let file = std::fs::File::create(path)?;
        let _ = LOG.set(Mutex::new((file, HashSet::new())));
        Ok(())
    }

    /// A string was drawn. Nothing but a look at a static while no log was asked for.
    pub fn drew(text: &str) {
        let Some(log) = LOG.get() else { return };
        if text.trim().is_empty() {
            return;
        }
        if let Ok(mut log) = log.lock()
            && log.1.insert(text.to_string())
        {
            let _ = writeln!(log.0, "{}", text.replace('\n', " "));
        }
    }
}
#[cfg(not(target_arch = "wasm32"))]
pub use log::{drew, to as log_to};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sentence_for_a_page_without_words_is_the_table_s() {
        assert_eq!(NO_WORDS, w(W::UiLoginErrorOldPage));
    }

    #[test]
    fn a_key_cap_is_the_action_map_s_for_the_style_and_the_platform() {
        let native = |text: &str, style| caps(text, style, Platform::Native);
        assert_eq!(
            native("Hold {k.guard} to guard.", Mode::Action),
            "Hold X to guard."
        );
        assert_eq!(
            native("{k.attack} to attack.", Mode::Action),
            "LMB to attack."
        );
        assert_eq!(native("{k.attack} to attack.", Mode::Rpg), "1 to attack.");
        assert_eq!(
            native("{k.move} to walk. {k.jump} to jump.", Mode::Action),
            "W A S D to walk. Space to jump."
        );
        assert_eq!(native("{k.menu} Menu", Mode::Fps), "Esc Menu");
        // A server's sentence, with the token it left for the client.
        let said = gm_words::say(W::SaidPartyInvitedText, &[("who", "Mirela".into())]);
        assert_eq!(
            native(&said, Mode::Action),
            "Mirela invites you to a party. P to answer."
        );
        // A token nobody knows stays as it is, for the lint to find; so does an open brace.
        assert_eq!(
            native("{k.nothing} and {k.guard", Mode::Action),
            "{k.nothing} and {k.guard"
        );
    }

    /// Under fingers no sentence of the table is left with a key in it, nor with the name of
    /// a control nobody has seen named (PLAY-C, C-26).
    #[test]
    fn under_fingers_a_sentence_names_no_key() {
        let invited = gm_words::say(W::SaidPartyInvitedText, &[("who", "Mirela".into())]);
        for style in [Mode::Action, Mode::Rpg, Mode::Fps] {
            assert_eq!(
                caps(&invited, style, Platform::Touch),
                "Mirela invites you to a party. Menu, then People, to answer."
            );
            for i in 0..gm_words::COUNT {
                let text = gm_words::words().at(i);
                let said = caps(text, style, Platform::Touch);
                assert!(!said.contains("{k."), "{said}");
                let pieces = crate::notice::pieces(text, style, Platform::Touch);
                let capped = |p: &crate::notice::Piece| matches!(p, crate::notice::Piece::Cap(_));
                assert!(!pieces.iter().any(capped), "{text}");
            }
        }
    }

    #[test]
    fn every_key_cap_of_the_table_is_an_action_the_map_knows() {
        // Caps the caller fills itself (the unlock banner's own cell) or that have no
        // action yet (the squad's command, a game master's page in a browser).
        const NOT_YET: &[&str] = &["cell", "command", "gm"];
        let mut tokens = std::collections::BTreeSet::new();
        for i in 0..gm_words::COUNT {
            let mut rest = gm_words::words().at(i);
            while let Some(open) = rest.find("{k.") {
                let close = rest[open..].find('}').expect("a cap closes");
                tokens.insert(&rest[open + 3..open + close]);
                rest = &rest[open + close + 1..];
            }
        }
        assert!(tokens.len() > 20, "{tokens:?}");
        for token in tokens {
            if NOT_YET.contains(&token) {
                continue;
            }
            for style in [Mode::Action, Mode::Rpg, Mode::Fps] {
                // Not every style has every key (a gun build has no guard): the token
                // must name an action; its cap may be nothing in a style.
                let known = token == "move"
                    || ALIASES.iter().any(|(a, _)| *a == token)
                    || Action::named(token).is_some();
                assert!(
                    known,
                    "{{k.{token}}} names no action of keys::ACTIONS ({style:?})"
                );
            }
        }
    }

    #[test]
    fn the_corner_and_the_objective_are_the_table_s() {
        assert_eq!(
            corner(place("town").0, Mode::Action, Platform::Native),
            "Town \u{b7} Esc Menu \u{b7} Enter Chat"
        );
        assert_eq!(
            corner("", Mode::Action, Platform::Native),
            "Esc Menu \u{b7} Enter Chat"
        );
        assert_eq!(
            corner(place("test_zone").0, Mode::Rpg, Platform::Native),
            "test_zone \u{b7} Esc Menu \u{b7} Enter Chat"
        );
        assert_eq!(
            objective("yard", "town", "town").as_deref(),
            Some("Strike the Sparring Master. He teaches you three things.")
        );
        assert_eq!(
            objective("yard", "town", "dungeon").as_deref(),
            Some("In the Town: Strike the Sparring Master. He teaches you three things.")
        );
        assert_eq!(
            objective("warden", "dungeon", "dungeon").as_deref(),
            Some("Kill the Warden.")
        );
        // The rite has two altars: behind the Warden, and in the town.
        assert_eq!(
            objective("rite", "dungeon", "dungeon").as_deref(),
            Some("Begin the Rite at the altar behind the Warden, or in the Town.")
        );
        assert_eq!(
            objective("rite", "dungeon", "town").as_deref(),
            Some("Begin the Rite at an altar, in the Town or behind the Warden.")
        );
        assert_eq!(objective("no_such", "town", "town"), None);
        assert_eq!(ability_name("fire_blow", "Fire blow"), "Ember Flick");
        assert_eq!(ability_name("new_thing", "New Thing"), "New Thing");
        assert_eq!(item_name("great_helm"), "Great Helm");
        assert_eq!(item_name("odd_thing"), "odd thing");
    }
}
