use std::collections::BTreeSet;

use super::*;
use crate::app::keys_pin::{self, In};

const PLATFORMS: [(char, Platform); 3] = [
    ('N', Platform::Native),
    ('B', Platform::Browser),
    ('T', Platform::Touch),
];

fn pinned(input: Input) -> In {
    match input {
        Input::Key(code) => In::K(code),
        Input::Mouse(button) => In::M(button),
        Input::Move => In::Move,
        Input::Drag(button) => In::Drag(button),
        Input::Wheel => In::Wheel,
        Input::Stick => In::T("stick"),
        Input::Swipe => In::T("drag"),
        Input::Tap => In::T("tap"),
        Input::LongPress => In::T("long press"),
        Input::Pinch => In::T("pinch"),
        Input::Button(Button::Menu) => In::T("button menu"),
        Input::Button(Button::Jump) => In::T("button jump"),
        Input::Button(Button::Sit) => In::T("button sit"),
        Input::Button(Button::Secondary) => In::T("button second"),
        Input::Button(Button::Use) => In::T("button use"),
        Input::Button(Button::Journey) => In::T("button journey"),
        Input::Button(Button::Hot(_)) => panic!("a cell is `Input::Cell` in the table"),
        Input::Cell => In::T("cell"),
        Input::Pad(_) | Input::PadSecond(_) => panic!("a pad's rows are MODES.md 18's, not pinned"),
    }
}

/// The table is every binding as it was before the table (`app/keys_pin.rs`, written
/// against the old input code), and the keys of Q4 that are new; nothing else.
#[test]
fn the_table_is_the_pinned_pairs() {
    let mut table = BTreeSet::new();
    for (s, style) in keys_pin::STYLES {
        for (p, platform) in PLATFORMS {
            for b in binds(style, platform) {
                let pair = (s, p, pinned(b.input), format!("{:?}", b.action));
                assert!(table.insert(pair.clone()), "{pair:?} is in the table twice");
            }
        }
    }
    let old = keys_pin::expand(keys_pin::PAIRS);
    let new = keys_pin::expand(keys_pin::NEW);
    assert_eq!(old.len(), keys_pin::PAIR_COUNT);
    let gone: Vec<_> = old.difference(&table).collect();
    assert!(gone.is_empty(), "the table lost {gone:?}");
    let added: Vec<_> = table.difference(&old).collect();
    assert_eq!(
        added,
        new.iter().collect::<Vec<_>>(),
        "the table's new pairs"
    );
    // And the lookup the input code uses gives them back.
    for (s, p, input, action) in &table {
        let style = keys_pin::STYLES.iter().find(|(c, _)| c == s).unwrap().1;
        let platform = PLATFORMS.iter().find(|(c, _)| c == p).unwrap().1;
        let found = TABLE
            .iter()
            .map(|b| b.input)
            .find(|i| pinned(*i) == *input)
            .expect("an input of the table");
        assert!(
            actions(found, style, platform).any(|a| format!("{a:?}") == *action),
            "{input:?} is not {action} in {style:?} on {platform:?}"
        );
    }
}

#[test]
fn every_action_has_a_name_and_every_bound_control_a_cap() {
    for (i, (action, name)) in ACTIONS.iter().enumerate() {
        assert_eq!(Action::named(name), Some(*action));
        assert_eq!(action.name(), *name);
        assert!(
            ACTIONS[..i].iter().all(|(a, n)| a != action && n != name),
            "{name} is there twice"
        );
        assert!(
            TABLE.iter().any(|b| b.action == *action),
            "{name} is bound nowhere"
        );
    }
    for b in TABLE {
        assert!(!b.action.name().is_empty(), "{:?} has no name", b.action);
        assert_ne!(cap_of(b.input), "?", "{:?} has no cap", b.input);
        assert!(b.styles != 0 && b.styles & !ALL == 0 && b.platforms != 0);
        // A keyboard's row is not a finger's, nor the other way round.
        let fingers = !matches!(
            b.input,
            Input::Key(_) | Input::Mouse(_) | Input::Move | Input::Drag(_) | Input::Wheel
        );
        assert_eq!(b.platforms, if fingers { T } else { b.platforms & KB });
    }
}

#[test]
fn a_cap_is_the_first_key_of_the_action_there_and_a_finger_has_none() {
    use Platform::{Browser, Native, Touch};
    for (action, style, platform, want) in [
        (Action::Attack, Style::Action, Native, "LMB"),
        (Action::Attack, Style::Rpg, Native, "1"),
        (Action::Attack, Style::Fps, Touch, ""),
        (Action::Second, Style::Action, Browser, "RMB"),
        (Action::Second, Style::Rpg, Native, "2"),
        (Action::Second, Style::Fps, Native, ""),
        (Action::Guard, Style::Action, Native, "X"),
        (Action::Guard, Style::Rpg, Native, "Shift"),
        (Action::Guard, Style::Rpg, Browser, "Ctrl"),
        (Action::Guard, Style::Rpg, Touch, ""),
        (Action::Crouch, Style::Rpg, Native, "Ctrl"),
        (Action::Crouch, Style::Rpg, Browser, "Shift"),
        (Action::Crouch, Style::Rpg, Touch, ""),
        (Action::Skill(1), Style::Action, Native, "1"),
        (Action::Skill(1), Style::Rpg, Native, "3"),
        (Action::Skill(1), Style::Fps, Native, "4"),
        (Action::Item(1), Style::Fps, Browser, "F"),
        (Action::Sit, Style::Action, Native, "Z"),
        (Action::Sit, Style::Action, Touch, ""),
        (Action::Use, Style::Rpg, Native, "E"),
        (Action::OpenJourney, Style::Rpg, Native, "J"),
        (Action::Menu, Style::Fps, Native, "Esc"),
        (Action::Menu, Style::Fps, Touch, ""),
    ] {
        assert_eq!(
            cap(action, style, platform),
            want,
            "{action:?} {style:?} {platform:?}"
        );
    }
}

const QWERTZ: &str = "abcdefghijklmnopqrstuvwxzy";
const AZERTY: &str = "qbcdefghijkl,noparstuvzxyw";
const DVORAK: &str = "axje.uidchtnmbrl'poygk,qf;";
const RUSSIAN: &str = "фисвуапршолдьтщзйкыегмцчня";

fn on_layout<T>(letters: &str, f: impl FnOnce() -> T) -> T {
    set_layout(letters);
    let out = f();
    set_layout("");
    out
}

#[test]
fn a_letter_s_cap_is_what_stands_on_the_player_s_own_key() {
    use Platform::Browser;
    let sit = "Sit: {k.sit}. Walk: {k.move}. Crouch: {k.crouch}. Strike: {k.attack}.";
    for (letters, walk, sits, uses, says) in [
        (
            "",
            "W A S D",
            "Z or Insert",
            "E",
            "Sit: Z. Walk: W A S D. Crouch: Shift. Strike: 1.",
        ),
        (
            QWERTZ,
            "W A S D",
            "Y or Insert",
            "E",
            "Sit: Y. Walk: W A S D. Crouch: Shift. Strike: 1.",
        ),
        (
            AZERTY,
            "Z Q S D",
            "W or Insert",
            "E",
            "Sit: W. Walk: Z Q S D. Crouch: Shift. Strike: 1.",
        ),
        (
            DVORAK,
            ", A O E",
            "; or Insert",
            ".",
            "Sit: ;. Walk: , A O E. Crouch: Shift. Strike: 1.",
        ),
        (
            RUSSIAN,
            "W A S D",
            "Z or Insert",
            "E",
            "Sit: Z. Walk: W A S D. Crouch: Shift. Strike: 1.",
        ),
    ] {
        on_layout(letters, || {
            let lines = page(Style::Rpg, Browser, false);
            assert_eq!(line(&lines, "walk"), Some(walk), "{letters}");
            assert!(lines.iter().any(|l| l.keys == sits), "{letters}: {sits}");
            assert_eq!(cap(Action::Use, Style::Rpg, Browser), uses);
            assert_eq!(cap(Action::Attack, Style::Rpg, Browser), "1");
            assert_eq!(cap(Action::Menu, Style::Rpg, Browser), "Esc");
            assert_eq!(crate::words::caps(sit, Style::Rpg, Browser), says);
        });
    }
    assert_eq!(cap(Action::Sit, Style::Rpg, Browser), "Z", "put back");
}

#[test]
fn the_key_with_the_drawn_cap_on_it_is_the_key_that_is_heard() {
    for letters in ["", QWERTZ, AZERTY, DVORAK, RUSSIAN] {
        let typed: Vec<String> = letters.chars().map(String::from).collect();
        on_layout(letters, || {
            for bind in TABLE {
                let Input::Key(code) = bind.input else {
                    continue;
                };
                let types = LETTERS
                    .iter()
                    .position(|c| *c == code)
                    .and_then(|i| typed.get(i))
                    .map(String::as_str);
                let Some(heard) = pressed_cap(Some(code), types) else {
                    continue;
                };
                assert_eq!(heard, cap_of(bind.input), "{letters}: {code:?}");
            }
            for action in [
                Action::OpenBag,
                Action::OpenGear,
                Action::OpenCharacter,
                Action::OpenSkills,
                Action::OpenPeople,
                Action::OpenJourney,
                Action::Use,
            ] {
                let key = screen_key(action).expect("a screen's key");
                assert_eq!(key.cap(), cap(action, Style::Rpg, Platform::Browser));
            }
        });
    }
}

/// What opens what (leads/ui.md Q4): `C`, `O` and `K` my character's window on a tab
/// each, `I` the inventory, `J` the journey's map, `P` the people.
#[test]
fn the_windows_keys_open_their_windows() {
    for (action, opens) in [
        (Action::OpenCharacter, Some(Key::Sheet)),
        (Action::OpenGear, Some(Key::Equipment)),
        (Action::OpenSkills, Some(Key::Character)),
        (Action::OpenBag, Some(Key::Inventory)),
        (Action::OpenPeople, Some(Key::People)),
        (Action::OpenGm, Some(Key::Gm)),
        (Action::OpenJourney, Some(Key::Journey)),
        (Action::Jump, None),
    ] {
        assert_eq!(screen_key(action), opens, "{action:?}");
    }
}

fn line<'a>(lines: &'a [Line], does: &str) -> Option<&'a str> {
    lines
        .iter()
        .find(|l| l.does == does)
        .map(|l| l.keys.as_str())
}

#[test]
fn the_keys_page_is_the_styles_and_the_platforms() {
    use Platform::{Browser, Native, Touch};
    let action = page(Style::Action, Native, false);
    assert_eq!(line(&action, "walk"), Some("W A S D"));
    assert_eq!(line(&action, "look and aim"), Some("Mouse"));
    assert_eq!(line(&action, "attack"), Some("LMB"));
    assert_eq!(line(&action, "the second move"), Some("RMB"));
    assert_eq!(line(&action, "guard, while held"), Some("X"));
    assert_eq!(line(&action, "your skills"), Some("1 2 3 4"));
    assert_eq!(line(&action, "your first skill, too"), Some("Shift"));
    assert_eq!(
        line(&action, "jump, or dodge with the dash ready"),
        Some("Space")
    );
    assert_eq!(line(&action, "crouch, and the crouch-jump"), Some("Ctrl"));
    assert_eq!(
        line(&action, "sit to rest; again to stand"),
        Some("Z or Insert")
    );
    assert_eq!(line(&action, "quick items from the bag"), Some("F 8 9 0"));
    assert_eq!(line(&action, "open, close a market stall"), Some("B N"));
    assert_eq!(line(&action, "say something"), Some("Enter"));
    // Not this style's.
    for does in [
        "reload",
        "the next enemy in sight",
        "turn the camera",
        "fire",
    ] {
        assert_eq!(line(&action, does), None, "{does}");
    }
    // A browser: Shift and Ctrl trade places.
    let web = page(Style::Action, Browser, false);
    assert_eq!(line(&web, "your first skill, too"), Some("Ctrl"));
    assert_eq!(line(&web, "crouch, and the crouch-jump"), Some("Shift"));
    let rpg = page(Style::Rpg, Native, false);
    assert_eq!(line(&rpg, "walk there, pick a target"), Some("LMB"));
    assert_eq!(line(&rpg, "turn the camera"), Some("Right drag"));
    assert_eq!(line(&rpg, "camera nearer or farther"), Some("Wheel"));
    assert_eq!(line(&rpg, "attack"), Some("1"));
    assert_eq!(line(&rpg, "the second move"), Some("2 or RMB"));
    assert_eq!(line(&rpg, "guard, while held"), Some("Shift"));
    assert_eq!(line(&rpg, "your skills"), Some("3 4 5 6"));
    assert_eq!(line(&rpg, "the next enemy in sight"), Some("Tab"));
    assert_eq!(line(&rpg, "look and aim"), None);
    assert_eq!(
        line(&page(Style::Rpg, Browser, false), "guard, while held"),
        Some("Ctrl")
    );
    let fps = page(Style::Fps, Native, false);
    assert_eq!(line(&fps, "fire"), Some("LMB"));
    assert_eq!(line(&fps, "the gun's scope"), Some("RMB"));
    assert_eq!(line(&fps, "long gun, pistol, knife"), Some("1 2 3"));
    assert_eq!(line(&fps, "your skills"), Some("4 5 6 7"));
    assert_eq!(line(&fps, "crouch, and the crouch-jump"), Some("Ctrl or X"));
    assert_eq!(line(&fps, "walk softly, at half speed"), Some("Shift"));
    assert_eq!(line(&fps, "reload"), Some("R"));
    assert_eq!(line(&fps, "guard, while held"), None);
    // The game master's key is a game master's, on a keyboard that is no browser's.
    for style in Style::ALL {
        for platform in [Native, Browser] {
            let plain = page(style, platform, false);
            assert_eq!(line(&plain, "the game master's page"), None);
            assert_eq!(line(&plain, "the journey map"), Some("J"));
            assert_eq!(line(&plain, "the inventory"), Some("I"));
            assert_eq!(line(&plain, "the character sheet"), Some("C"));
            assert_eq!(line(&plain, "the equipment"), Some("O"));
            assert_eq!(line(&plain, "your points and your kit"), Some("K"));
            assert_eq!(line(&plain, "this menu"), Some("Esc"));
            let gm = page(style, platform, true);
            let listed = (platform == Native).then_some("G");
            assert_eq!(line(&gm, "the game master's page"), listed);
            assert_eq!(gm.len(), plain.len() + listed.iter().count());
        }
    }
    // Fingers: what is on the glass, and no key.
    let touch = page(Style::Rpg, Touch, true);
    assert_eq!(line(&touch, "walk there, pick a target"), Some("tap"));
    assert_eq!(line(&touch, "turn the camera"), Some("drag"));
    assert_eq!(
        line(&touch, "the second move"),
        Some("second or hold or bar")
    );
    assert_eq!(line(&touch, "your skills"), Some("bar"));
    assert_eq!(line(&touch, "this menu"), Some("menu"));
    assert_eq!(line(&touch, "the journey map"), Some("journey"));
    for does in [
        "walk",
        "jump",
        "say something",
        "the inventory",
        "the game master's page",
    ] {
        assert_eq!(line(&touch, does), None, "{does}");
    }
    let touch = page(Style::Action, Touch, false);
    assert_eq!(line(&touch, "walk"), Some("stick"));
    assert_eq!(line(&touch, "attack"), Some("tap or bar"));
    assert_eq!(
        line(&touch, "jump, or dodge with the dash ready"),
        Some("jump")
    );
}

/// Whatever a style binds on a platform is on its page, but a developer's keys, a window
/// not built, and the reload the action style's `R` sends to no gun.
#[test]
fn nothing_bound_is_missing_from_the_page() {
    for style in Style::ALL {
        for (_, platform) in PLATFORMS {
            let shown: Vec<Action> = PAGE
                .iter()
                .filter(|r| r.styles & style_bit(style) != 0)
                .flat_map(|r| r.actions.iter().copied())
                .collect();
            for b in binds(style, platform) {
                let left_out = matches!(
                    b.action,
                    Action::Travel | Action::Preset(_) | Action::Viewport
                ) || (b.action == Action::Reload && style == Style::Action);
                assert!(
                    left_out || shown.contains(&b.action),
                    "{:?} is bound in {style:?} on {platform:?} and on no row",
                    b.action
                );
            }
        }
    }
}

/// The table as docs/MODES.md 13 prints it: a row an action, a column a style on a
/// platform, every control of the action there.
fn doc_table() -> String {
    let mut out = String::from("| action |");
    let mut rule = String::from("|---|");
    for style in [Style::Action, Style::Rpg, Style::Fps] {
        for platform in ["keys", "in a browser", "fingers"] {
            out.push_str(&format!(" {} {platform} |", style.name()));
            rule.push_str("---|");
        }
    }
    out.push('\n');
    out.push_str(&rule);
    out.push('\n');
    for (action, name) in ACTIONS {
        out.push_str(&format!("| `{name}` |"));
        for style in [Style::Action, Style::Rpg, Style::Fps] {
            for (_, platform) in PLATFORMS {
                let mut caps: Vec<&str> = Vec::new();
                for input in inputs(*action, style, platform) {
                    let cap = cap_in(input, style);
                    if !caps.contains(&cap) {
                        caps.push(cap);
                    }
                }
                out.push_str(&format!(" {} |", caps.join(", ")));
            }
        }
        out.push('\n');
    }
    out
}

/// docs/MODES.md 13 is the table: the block between its two marks is `doc_table`'s text.
/// `GM_WRITE_KEYS_DOC=1 cargo test -p gm-client the_modes_doc` writes it there.
#[test]
fn the_modes_doc_prints_the_table() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/MODES.md");
    let doc = std::fs::read_to_string(path).expect("docs/MODES.md");
    let (begin, end) = ("<!-- keys:begin -->\n", "<!-- keys:end -->");
    let from = doc.find(begin).expect("the table's first mark") + begin.len();
    let to = doc.find(end).expect("the table's last mark");
    let want = doc_table();
    if std::env::var_os("GM_WRITE_KEYS_DOC").is_some() {
        std::fs::write(path, format!("{}{want}{}", &doc[..from], &doc[to..])).unwrap();
        return;
    }
    assert!(
        doc[from..to] == want,
        "docs/MODES.md 13 is not the action map's table; it should read:\n{want}"
    );
}

/// A key's name on its cap is the same from a hand, from a script and in the action map:
/// what is drawn is what is pressed (CLIENT.md 3, "A key's picture is a promise").
#[test]
fn a_key_is_pressed_by_the_name_on_its_cap() {
    for (action, _) in ACTIONS {
        let Some(key) = screen_key(*action) else {
            continue;
        };
        // (Tab moves about on a screen: nothing there has it drawn on it.)
        if *action == Action::NextTarget {
            continue;
        }
        for style in Style::ALL {
            let drawn = cap(*action, style, Platform::Native);
            assert_eq!(key.cap(), drawn, "{action:?} in {style:?}");
            let Some(Input::Key(code)) = first(*action, style, Platform::Native) else {
                panic!("{action:?} has no key");
            };
            assert_eq!(pressed_cap(Some(code), None).as_deref(), Some(drawn));
        }
    }
    // The letter it types, where it types one: a German keyboard's Z is on this one's Y.
    let pressed = |code, typed| pressed_cap(Some(code), typed);
    assert_eq!(pressed(KeyCode::KeyY, Some("z")).as_deref(), Some("Z"));
    assert_eq!(pressed(KeyCode::KeyJ, Some("j")).as_deref(), Some("J"));
    assert_eq!(
        pressed(KeyCode::KeyJ, Some("\u{458}")).as_deref(),
        Some("J")
    );
    assert_eq!(pressed(KeyCode::Digit4, Some("4")).as_deref(), Some("4"));
    assert_eq!(pressed(KeyCode::Space, Some(" ")).as_deref(), Some("Space"));
    // Held for another key, and a key no cap names.
    assert_eq!(pressed(KeyCode::ShiftLeft, None), None);
    assert_eq!(pressed(KeyCode::ControlRight, None), None);
    assert_eq!(pressed(KeyCode::F12, None), None);
}

/// The keyboard alone (MODES.md 13.1): no row asks for a mouse, the arrows turn the view and
/// walk nowhere, 1 and 2 are the mouse's two buttons, no key does a second thing it did not
/// do before, and everything but the pointer's own two actions can still be done.
#[test]
fn the_keyboard_alone_asks_for_no_mouse_and_gives_no_key_two_jobs() {
    let twice = |style, platform| {
        let all: Vec<&Bind> = binds(style, platform).collect();
        let mut pairs = Vec::new();
        for (i, a) in all.iter().enumerate() {
            for b in &all[i + 1..] {
                if a.input == b.input && a.action != b.action {
                    pairs.push(format!("{:?} {:?} {:?}", a.input, a.action, b.action));
                }
            }
        }
        pairs
    };
    for style in Style::ALL {
        for platform in [Platform::Native, Platform::Browser] {
            set_keyboard_only(false);
            let before = twice(style, platform);
            let could: Vec<Action> = binds(style, platform).map(|b| b.action).collect();
            let walks: Vec<&str> = caps(Action::Forward, style, platform).collect();
            assert_eq!(walks, ["W", "Up"]);
            set_keyboard_only(true);
            let what = format!("{style:?} on {platform:?}");
            assert_eq!(cap(Action::Look, style, platform), "Arrows", "{what}");
            assert!(caps(Action::Look, style, platform).all(|cap| cap == "Arrows"));
            assert!(
                binds(style, platform).all(|b| matches!(b.input, Input::Key(_))),
                "{what}"
            );
            for arrow in [
                KeyCode::ArrowUp,
                KeyCode::ArrowDown,
                KeyCode::ArrowLeft,
                KeyCode::ArrowRight,
            ] {
                let does: Vec<Action> = actions(Input::Key(arrow), style, platform).collect();
                assert_eq!(does, [Action::Look], "{what}: {arrow:?}");
            }
            let one = Input::Key(KeyCode::Digit1);
            assert!(does(one, Action::Attack, style, platform), "{what}");
            let second = if style == Style::Fps {
                Action::Scope
            } else {
                Action::Second
            };
            let two = Input::Key(KeyCode::Digit2);
            assert!(does(two, second, style, platform), "{what}");
            for pair in twice(style, platform) {
                assert!(before.contains(&pair), "{what}: {pair}");
            }
            for action in could {
                let pointers = matches!(action, Action::Pick | Action::Zoom);
                assert!(
                    pointers || first(action, style, platform).is_some(),
                    "{what}: {action:?} has no key"
                );
            }
        }
    }
    // Fingers are as they were.
    assert!(binds(Style::Action, Platform::Touch).any(|b| b.input == Input::Swipe));
    set_keyboard_only(false);
}

/// MODES.md 18: what the keyboard and the mouse do in a style a pad does too, but for what
/// it reaches otherwise: the windows of the menu's own rows (Options opens it), the action
/// style's Shift (its first skill again: R1 and Square is that skill), the Classic click
/// (R3 picks), and the arena's test presets.
#[test]
fn a_pad_does_what_the_keys_do_but_for_the_menu_s_rows() {
    for style in Style::ALL {
        let on = |platform| -> BTreeSet<String> {
            binds(style, platform)
                .map(|b| format!("{:?}", b.action))
                .collect()
        };
        let (keyboard, pad) = (on(Platform::Native), on(Platform::Pad));
        let missing: Vec<&String> = keyboard.difference(&pad).collect();
        let mut through_the_menu = vec![
            "OpenCharacter",
            "OpenGear",
            "OpenGm",
            "OpenPeople",
            "OpenSkills",
            "Preset(1)",
            "Preset(2)",
            "Preset(3)",
            "Preset(4)",
        ];
        match style {
            // (And the action style's R, which sends a reload to no gun: 13.)
            Style::Action => through_the_menu.extend(["QuickSkill", "Reload"]),
            Style::Rpg => through_the_menu.push("Pick"),
            Style::Fps => {}
        }
        through_the_menu.sort();
        assert_eq!(missing, through_the_menu, "{style:?}");
        let more: Vec<&String> = pad.difference(&keyboard).collect();
        assert!(
            more.is_empty(),
            "{style:?}: the pad does what no key does: {more:?}"
        );
    }
}

/// No control of a pad does two things in a style, but Cross in the action style, which is
/// Space there (the jump, the dash while it is ready); and every one has a cap.
#[test]
fn a_pad_s_control_does_one_thing_and_shows_its_cap() {
    for style in Style::ALL {
        let mut seen: Vec<(Input, Action)> = Vec::new();
        for b in binds(style, Platform::Pad) {
            assert!(matches!(b.input, Input::Pad(_) | Input::PadSecond(_)));
            assert!(!cap_of(b.input).is_empty() && cap_of(b.input) != "?");
            let twice: Vec<_> = seen.iter().filter(|(i, _)| *i == b.input).collect();
            let space = style == Style::Action
                && b.input == Input::Pad(crate::pad::Control::Cross)
                && matches!(b.action, Action::Jump | Action::Dodge);
            // The left stick is the four ways of walking.
            let walk = b.input == Input::Pad(crate::pad::Control::LeftStick);
            assert!(
                twice.is_empty() || space || walk,
                "{style:?}: {:?} is {twice:?} and {:?}",
                b.input,
                b.action
            );
            seen.push((b.input, b.action));
        }
    }
    assert_eq!(
        cap(Action::Skill(1), Style::Action, Platform::Pad),
        "R1+\u{25a1}"
    );
    assert_eq!(cap(Action::Attack, Style::Rpg, Platform::Pad), "R2");
    assert_eq!(cap(Action::Forward, Style::Fps, Platform::Pad), "L stick");
    assert_eq!(cap(Action::Pick, Style::Rpg, Platform::Pad), "");
    // The keyboard alone changes nothing of a pad's.
    set_keyboard_only(true);
    let alone: Vec<_> = binds(Style::Action, Platform::Pad)
        .map(|b| b.input)
        .collect();
    set_keyboard_only(false);
    let with: Vec<_> = binds(Style::Action, Platform::Pad)
        .map(|b| b.input)
        .collect();
    assert_eq!(alone, with);
}

/// The pad's table as docs/MODES.md 18 prints it: a row an action it does, a column a style.
fn pad_table() -> String {
    let mut out = String::from("| action | action | rpg | fps |\n|---|---|---|---|\n");
    for (action, name) in ACTIONS {
        let cells: Vec<String> = [Style::Action, Style::Rpg, Style::Fps]
            .iter()
            .map(|style| {
                let mut caps: Vec<String> = Vec::new();
                for input in inputs(*action, *style, Platform::Pad) {
                    let cap = spelled(cap_of(input));
                    if !caps.contains(&cap) {
                        caps.push(cap);
                    }
                }
                caps.join(", ")
            })
            .collect();
        if cells.iter().all(String::is_empty) {
            continue;
        }
        out.push_str(&format!("| `{name}` | {} |\n", cells.join(" | ")));
    }
    out
}

/// docs/MODES.md 18 is the pad's table: `GM_WRITE_KEYS_DOC=1 cargo test -p gm-client
/// the_modes_doc` writes it there with the keyboard's.
#[test]
fn the_modes_doc_prints_the_pad_s_table() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/MODES.md");
    let doc = std::fs::read_to_string(path).expect("docs/MODES.md");
    let (begin, end) = ("<!-- pad:begin -->\n", "<!-- pad:end -->");
    let from = doc.find(begin).expect("the pad table's first mark") + begin.len();
    let to = doc.find(end).expect("the pad table's last mark");
    let want = pad_table();
    if std::env::var_os("GM_WRITE_KEYS_DOC").is_some() {
        std::fs::write(path, format!("{}{want}{}", &doc[..from], &doc[to..])).unwrap();
        return;
    }
    assert!(
        doc[from..to] == want,
        "docs/MODES.md 18 is not the pad's table; it should read:\n{want}"
    );
}
