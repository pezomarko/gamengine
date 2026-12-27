//! Every binding of the game as it was on 2026-12-23, before the action map (`keys.rs`)
//! took them over: which action a key, a mouse button or a finger's control is, per
//! control style and platform. Written against the input code as it stood, and kept as
//! it was written: the action map must give the same pairs, and the input code that reads
//! it must still do the same with every key.

use std::collections::BTreeSet;

use super::*;
use gm_core::sim::buttons;
use gm_core::vocab::Mode;

/// A physical input, as the pin names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum In {
    K(KeyCode),
    M(MouseButton),
    /// The mouse moved with the pointer held.
    Move,
    /// A drag with a button held.
    Drag(MouseButton),
    Wheel,
    /// A finger's control (MODES.md 5.6), by its name here.
    T(&'static str),
}

use In::{Drag, K, M, Move, T, Wheel};
use KeyCode::*;
use MouseButton::{Left as Lmb, Middle as Mmb, Right as Rmb};

/// The pairs. Styles: `A` action, `R` RPG, `F` FPS. Platforms: `N` native, `B` a browser,
/// `T` fingers. The action is the action map's name for it.
pub(crate) const PAIRS: &[(&str, &str, In, &str)] = &[
    // The walk (input.rs `axes`): the letters and the arrows, in every style.
    ("ARF", "NB", K(KeyW), "Forward"),
    ("ARF", "NB", K(ArrowUp), "Forward"),
    ("ARF", "NB", K(KeyS), "Back"),
    ("ARF", "NB", K(ArrowDown), "Back"),
    ("ARF", "NB", K(KeyA), "Left"),
    ("ARF", "NB", K(ArrowLeft), "Left"),
    ("ARF", "NB", K(KeyD), "Right"),
    ("ARF", "NB", K(ArrowRight), "Right"),
    // Space jumps; in the action style it is the dash while that is ready (MODES.md 4.6).
    ("ARF", "NB", K(Space), "Jump"),
    ("A", "NB", K(Space), "Dodge"),
    // The crouch (MODES.md 12): Ctrl, Shift in a browser (WEB.md 3.4), `X` too in FPS.
    ("ARF", "N", K(ControlLeft), "Crouch"),
    ("ARF", "N", K(ControlRight), "Crouch"),
    ("ARF", "B", K(ShiftLeft), "Crouch"),
    ("ARF", "B", K(ShiftRight), "Crouch"),
    ("F", "NB", K(KeyX), "Crouch"),
    ("ARF", "NB", K(KeyZ), "Sit"),
    ("ARF", "NB", K(Insert), "Sit"),
    // The blows.
    ("AF", "NB", M(Lmb), "Attack"),
    ("R", "NB", K(Digit1), "Attack"),
    ("A", "NB", M(Rmb), "Second"),
    ("R", "NB", K(Digit2), "Second"),
    ("R", "NB", M(Rmb), "Second"),
    ("F", "NB", M(Rmb), "Scope"),
    ("A", "NB", K(KeyX), "Guard"),
    // Shift's part, Ctrl's in a browser: the RPG guard, the action style's first skill
    // held, the FPS walk.
    ("R", "N", K(ShiftLeft), "Guard"),
    ("R", "N", K(ShiftRight), "Guard"),
    ("R", "B", K(ControlLeft), "Guard"),
    ("R", "B", K(ControlRight), "Guard"),
    ("A", "N", K(ShiftLeft), "QuickSkill"),
    ("A", "N", K(ShiftRight), "QuickSkill"),
    ("A", "B", K(ControlLeft), "QuickSkill"),
    ("A", "B", K(ControlRight), "QuickSkill"),
    ("F", "N", K(ShiftLeft), "Walk"),
    ("F", "N", K(ShiftRight), "Walk"),
    ("F", "B", K(ControlLeft), "Walk"),
    ("F", "B", K(ControlRight), "Walk"),
    // The skills: 1-4 in the action style, 3-6 in RPG, 4-7 in FPS after the three weapons.
    ("A", "NB", K(Digit1), "Skill(1)"),
    ("A", "NB", K(Digit2), "Skill(2)"),
    ("A", "NB", K(Digit3), "Skill(3)"),
    ("A", "NB", K(Digit4), "Skill(4)"),
    ("R", "NB", K(Digit3), "Skill(1)"),
    ("R", "NB", K(Digit4), "Skill(2)"),
    ("R", "NB", K(Digit5), "Skill(3)"),
    ("R", "NB", K(Digit6), "Skill(4)"),
    ("F", "NB", K(Digit4), "Skill(1)"),
    ("F", "NB", K(Digit5), "Skill(2)"),
    ("F", "NB", K(Digit6), "Skill(3)"),
    ("F", "NB", K(Digit7), "Skill(4)"),
    ("F", "NB", K(Digit1), "Weapon(1)"),
    ("F", "NB", K(Digit2), "Weapon(2)"),
    ("F", "NB", K(Digit3), "Weapon(3)"),
    // The item bar (LOOK.md 3.2).
    ("ARF", "NB", K(KeyF), "Item(1)"),
    ("ARF", "NB", K(Digit8), "Item(2)"),
    ("ARF", "NB", K(Digit9), "Item(3)"),
    ("ARF", "NB", K(Digit0), "Item(4)"),
    ("AF", "NB", K(KeyR), "Reload"),
    // The pointer.
    ("AF", "NB", Move, "Look"),
    ("R", "NB", Drag(Rmb), "Look"),
    ("R", "NB", Wheel, "Zoom"),
    ("R", "NB", M(Lmb), "Pick"),
    ("R", "NB", K(Tab), "NextTarget"),
    // The keys that open things.
    ("ARF", "NB", K(KeyE), "Use"),
    ("ARF", "NB", K(KeyC), "OpenCharacter"),
    ("ARF", "NB", K(KeyO), "OpenGear"),
    ("ARF", "NB", K(KeyK), "OpenSkills"),
    ("ARF", "NB", K(KeyI), "OpenBag"),
    ("ARF", "NB", K(KeyP), "OpenPeople"),
    // (Both keyboards' until the browser diet took the game master's page, and so its
    // key, out of the browser builds the same day: three pairs fewer, 358 before.)
    ("ARF", "N", K(KeyG), "OpenGm"),
    ("ARF", "NB", K(Escape), "Menu"),
    ("ARF", "NB", K(Enter), "Chat"),
    ("ARF", "NB", K(NumpadEnter), "Chat"),
    // online.rs `respec_hotkeys`, and `V` outside a zone.
    ("ARF", "NB", K(F9), "Report"),
    ("ARF", "NB", K(KeyB), "StallOpen"),
    ("ARF", "NB", K(KeyN), "StallClose"),
    ("ARF", "NB", K(KeyT), "Travel"),
    // (F1 until 2026-12-25, when that became the controls'.)
    ("ARF", "NB", K(F5), "Preset(1)"),
    ("ARF", "NB", K(F2), "Preset(2)"),
    ("ARF", "NB", K(F3), "Preset(3)"),
    ("ARF", "NB", K(F4), "Preset(4)"),
    ("ARF", "NB", K(KeyV), "Viewport"),
    // Fingers (MODES.md 5.6, WEB.md 3.5).
    ("AF", "T", T("stick"), "Forward"),
    ("AF", "T", T("stick"), "Back"),
    ("AF", "T", T("stick"), "Left"),
    ("AF", "T", T("stick"), "Right"),
    ("ARF", "T", T("drag"), "Look"),
    ("R", "T", T("pinch"), "Zoom"),
    ("R", "T", T("tap"), "Pick"),
    ("AF", "T", T("tap"), "Attack"),
    ("R", "T", T("long press"), "Second"),
    ("ARF", "T", T("button menu"), "Menu"),
    ("ARF", "T", T("button sit"), "Sit"),
    ("ARF", "T", T("button use"), "Use"),
    ("AF", "T", T("button jump"), "Jump"),
    ("A", "T", T("button jump"), "Dodge"),
    ("AR", "T", T("button second"), "Second"),
    ("F", "T", T("button second"), "Scope"),
    // The hotbar's cells under a finger: what each cell's key does.
    ("AR", "T", T("cell"), "Attack"),
    ("AR", "T", T("cell"), "Second"),
    ("AR", "T", T("cell"), "Guard"),
    ("ARF", "T", T("cell"), "Skill(1)"),
    ("ARF", "T", T("cell"), "Skill(2)"),
    ("ARF", "T", T("cell"), "Skill(3)"),
    ("ARF", "T", T("cell"), "Skill(4)"),
    ("F", "T", T("cell"), "Weapon(1)"),
    ("F", "T", T("cell"), "Weapon(2)"),
    ("F", "T", T("cell"), "Weapon(3)"),
    ("ARF", "T", T("cell"), "Item(1)"),
    ("ARF", "T", T("cell"), "Item(2)"),
    ("ARF", "T", T("cell"), "Item(3)"),
    ("ARF", "T", T("cell"), "Item(4)"),
];

/// What the action map adds (leads/ui.md Q4): pressed, they did nothing before it. `J`
/// opens the journey's map since 2026-12-24, and so does a finger on the objective.
pub(crate) const NEW: &[(&str, &str, In, &str)] = &[
    ("ARF", "NB", K(KeyJ), "OpenJourney"),
    ("ARF", "T", T("button journey"), "OpenJourney"),
    ("ARF", "NB", K(F1), "Controls"),
    // The lock (MODES.md 16), 2026-12-26: Tab did nothing in the action style.
    ("A", "NB", K(Tab), "Lock"),
];

/// How many (style, platform, input, action) pairs the rows of `PAIRS` are.
pub(crate) const PAIR_COUNT: usize = 355;

/// A cell of the hotbar: its cap, what it does, the key a finger on it holds.
pub(crate) type Cell = (&'static str, &'static str, In);

/// The hotbar's ability cells per style and platform, in the bar's order, and the item
/// cells after them in every style: the cap a cell shows, what it does, and the key a
/// finger on it holds.
pub(crate) const CELLS: &[(&str, &str, [Cell; 7])] = &[
    (
        "A",
        "NB",
        [
            ("LMB", "Attack", M(Lmb)),
            ("RMB", "Second", M(Rmb)),
            ("X", "Guard", K(KeyX)),
            ("1", "Skill(1)", K(Digit1)),
            ("2", "Skill(2)", K(Digit2)),
            ("3", "Skill(3)", K(Digit3)),
            ("4", "Skill(4)", K(Digit4)),
        ],
    ),
    (
        "R",
        "N",
        [
            ("1", "Attack", K(Digit1)),
            ("2", "Second", K(Digit2)),
            ("Shift", "Guard", K(ShiftLeft)),
            ("3", "Skill(1)", K(Digit3)),
            ("4", "Skill(2)", K(Digit4)),
            ("5", "Skill(3)", K(Digit5)),
            ("6", "Skill(4)", K(Digit6)),
        ],
    ),
    (
        "R",
        "B",
        [
            ("1", "Attack", K(Digit1)),
            ("2", "Second", K(Digit2)),
            ("Ctrl", "Guard", K(ControlLeft)),
            ("3", "Skill(1)", K(Digit3)),
            ("4", "Skill(2)", K(Digit4)),
            ("5", "Skill(3)", K(Digit5)),
            ("6", "Skill(4)", K(Digit6)),
        ],
    ),
    (
        "F",
        "NB",
        [
            ("1", "Weapon(1)", K(Digit1)),
            ("2", "Weapon(2)", K(Digit2)),
            ("3", "Weapon(3)", K(Digit3)),
            ("4", "Skill(1)", K(Digit4)),
            ("5", "Skill(2)", K(Digit5)),
            ("6", "Skill(3)", K(Digit6)),
            ("7", "Skill(4)", K(Digit7)),
        ],
    ),
];

pub(crate) const ITEM_CELLS: [Cell; 4] = [
    ("F", "Item(1)", K(KeyF)),
    ("8", "Item(2)", K(Digit8)),
    ("9", "Item(3)", K(Digit9)),
    ("0", "Item(4)", K(Digit0)),
];

pub(crate) const STYLES: [(char, Mode); 3] =
    [('A', Mode::Action), ('R', Mode::Rpg), ('F', Mode::Fps)];

/// `rows` as single pairs: (style, platform, input, action).
pub(crate) fn expand(rows: &[(&str, &str, In, &str)]) -> BTreeSet<(char, char, In, String)> {
    let mut out = BTreeSet::new();
    for (styles, platforms, input, action) in rows {
        for s in styles.chars() {
            for p in platforms.chars() {
                assert!(
                    out.insert((s, p, *input, action.to_string())),
                    "{s} {p} {input:?} {action} is there twice"
                );
            }
        }
    }
    out
}

/// What cannot be asked of the input code without a window (it is in `App`'s own
/// methods: the mouse in the RPG style, the scope's toggle, the keys `respec_hotkeys`
/// reads, the viewport's): pinned by reading, and by the action map's table.
fn by_reading(style: char, input: In, action: &str) -> bool {
    let named = [
        "Scope",
        "Pick",
        "Look",
        "Zoom",
        "Report",
        "StallOpen",
        "StallClose",
        "Travel",
        "Viewport",
        "Lock",
    ];
    named.contains(&action)
        || action.starts_with("Preset")
        || (style == 'R' && input == M(Rmb) && action == "Second")
}

/// Every key the probe presses: each one a pair names, and others that do nothing.
const UNIVERSE: &[KeyCode] = &[
    KeyA,
    KeyB,
    KeyC,
    KeyD,
    KeyE,
    KeyF,
    KeyG,
    KeyH,
    KeyI,
    KeyJ,
    KeyK,
    KeyL,
    KeyM,
    KeyN,
    KeyO,
    KeyP,
    KeyQ,
    KeyR,
    KeyS,
    KeyT,
    KeyU,
    KeyV,
    KeyW,
    KeyX,
    KeyY,
    KeyZ,
    Digit0,
    Digit1,
    Digit2,
    Digit3,
    Digit4,
    Digit5,
    Digit6,
    Digit7,
    Digit8,
    Digit9,
    F1,
    F2,
    F3,
    F4,
    F5,
    F6,
    F7,
    F8,
    F9,
    F10,
    F11,
    F12,
    Space,
    Tab,
    Enter,
    NumpadEnter,
    Escape,
    ShiftLeft,
    ShiftRight,
    ControlLeft,
    ControlRight,
    AltLeft,
    AltRight,
    Insert,
    Delete,
    Home,
    End,
    PageUp,
    PageDown,
    ArrowUp,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
    Backquote,
    CapsLock,
    Minus,
    Equal,
    BracketLeft,
    BracketRight,
    Comma,
    Period,
    Slash,
    Backspace,
];

/// What the input code does with `input` alone in a style, as the names of the actions.
fn probe(mode: Mode, browser: bool, input: In) -> BTreeSet<String> {
    let (gun, rpg) = match mode {
        Mode::Action => (false, None),
        Mode::Fps => (true, None),
        Mode::Rpg => (false, Some(crate::rpg::RpgFrame::default())),
    };
    let fresh = |with: &[KeyCode]| {
        let mut i = Input {
            shift_crouches: browser,
            held: 9,
            ..Input::default()
        };
        match input {
            K(code) => {
                i.keys.insert(code);
                i.just_pressed.insert(code);
            }
            M(button) => {
                i.mouse.insert(button);
            }
            _ => {}
        }
        i.keys.extend(with.iter().copied());
        i
    };
    let mut out = BTreeSet::new();
    let mut add = |name: &str| {
        out.insert(name.to_string());
    };
    // The frame's input.
    let mut i = fresh(&[]);
    let (forward, side) = i.axes();
    for (on, name) in [
        (forward > 0.0, "Forward"),
        (forward < 0.0, "Back"),
        (side < 0.0, "Left"),
        (side > 0.0, "Right"),
    ] {
        if on {
            add(name);
        }
    }
    let f = i.sim_input(0.0, 0.0, 0.0, None, gun, rpg);
    for (bit, name) in [
        (buttons::JUMP, "Jump"),
        (buttons::CROUCH, "Crouch"),
        (buttons::PRIMARY, "Attack"),
        (buttons::SECONDARY, "Second"),
        (buttons::GUARD, "Guard"),
        (buttons::ABILITY1, "QuickSkill"),
        (buttons::SIT, "Sit"),
        (buttons::RELOAD, "Reload"),
        (buttons::SCOPE, "Scope"),
    ] {
        if f.buttons & bit != 0 {
            add(name);
        }
    }
    assert_eq!(f.buttons & buttons::USE != 0, f.use_slot != 0);
    if f.use_slot != 0 {
        add(&format!("Item({})", f.use_slot));
    }
    if f.ability != 0 {
        add(&format!("Skill({})", f.ability));
    }
    if i.held != 9 {
        add(&format!("Weapon({})", i.held + 1));
    }
    // The action style's dash on its key, while the kit has one ready (the app passes a
    // dodge in that style only).
    if mode == Mode::Action {
        let f = fresh(&[]).sim_input(0.0, 0.0, 0.0, Some(9), gun, rpg);
        if f.ability == 9 {
            add("Dodge");
        }
    }
    // The walk at half speed, with `W` held as well.
    if input != K(KeyW)
        && fresh(&[KeyW])
            .sim_input(0.0, 0.0, 0.0, None, gun, rpg)
            .forward
            == 0.5
    {
        add("Walk");
    }
    // The RPG style's keys with no target: the cast that waits for its click.
    if mode == Mode::Rpg {
        let mut rpg = crate::rpg::Rpg::new();
        App::rpg_keys(&mut rpg, &mut fresh(&[]), &[]);
        match rpg.cast {
            Some(crate::rpg::Act::Primary) => add("Attack"),
            Some(crate::rpg::Act::Secondary) => add("Second"),
            Some(crate::rpg::Act::Active(n)) => add(&format!("Skill({n})")),
            None => {}
        }
    }
    // The keys the screens act on from the game.
    if let K(code) = input {
        for key in screen_keys_of(code, mode, browser) {
            add(match key {
                Key::Enter => "Chat",
                Key::Escape => "Menu",
                Key::Inventory => "OpenBag",
                Key::Equipment => "OpenGear",
                Key::Sheet => "OpenCharacter",
                Key::Character => "OpenSkills",
                Key::People => "OpenPeople",
                Key::Journey => "OpenJourney",
                Key::Gm => "OpenGm",
                Key::Use => "Use",
                Key::Tab => "NextTarget",
                Key::Controls => "Controls",
                other => panic!("{code:?} is {other:?} to the screens"),
            });
        }
    }
    out
}

/// The keys of the screens that a key pressed in the game is (`game_key_press`). (Before
/// the action map: Enter and Escape as `toolkit_key` named them and what `opens` gave,
/// Tab in the RPG style only, as `ui_key` acts on it.)
fn screen_keys_of(code: KeyCode, mode: Mode, browser: bool) -> Vec<Key> {
    let platform = if browser {
        Platform::Browser
    } else {
        Platform::Native
    };
    screen_keys(code, mode, platform).collect()
}

#[test]
fn every_key_does_what_it_did() {
    let mut pairs = expand(PAIRS);
    assert_eq!(pairs.len(), PAIR_COUNT);
    pairs.extend(expand(NEW));
    for (.., input, _) in &pairs {
        if let K(code) = input {
            assert!(UNIVERSE.contains(code), "{code:?} is not probed");
        }
    }
    let inputs = UNIVERSE
        .iter()
        .map(|c| K(*c))
        .chain([M(Lmb), M(Rmb), M(Mmb)]);
    let mut asked = 0;
    let mut found = 0;
    for input in inputs {
        for (s, mode) in STYLES {
            for (p, browser) in [('N', false), ('B', true)] {
                let want: BTreeSet<String> = pairs
                    .iter()
                    .filter(|(ps, pp, pi, pa)| {
                        (*ps, *pp, *pi) == (s, p, input) && !by_reading(s, *pi, pa)
                    })
                    .map(|(.., a)| a.clone())
                    .collect();
                let got = probe(mode, browser, input);
                assert_eq!(got, want, "{input:?} in {mode:?}, browser {browser}");
                asked += 1;
                found += got.len();
            }
        }
    }
    // 82 inputs (79 keys, three mouse buttons) in three styles on two keyboards, and the
    // pairs the code itself answered: 223 of the 291 a keyboard and a mouse have (the
    // other 68, and the fingers' 64, are `by_reading`), and `J` and `F1` in each of the six.
    assert_eq!((asked, found), (492, 223 + 12));
}

/// (Before the action map this read the labels of `cell_keys` and the key `cell_press`
/// found by a label, on the platform of the build alone.)
#[test]
fn every_cell_shows_and_holds_what_it_did() {
    for (s, mode) in STYLES {
        for (p, platform) in [('N', Platform::Native), ('B', Platform::Browser)] {
            let (_, _, want) = CELLS
                .iter()
                .find(|(styles, platforms, _)| styles.contains(s) && platforms.contains(p))
                .expect("a row for the style");
            let items = (1..=4).map(keys::Action::Item);
            let cells = cell_actions(mode).into_iter().chain(items);
            for (i, (action, (cap, does, input))) in
                cells.zip(want.iter().chain(&ITEM_CELLS)).enumerate()
            {
                assert_eq!(format!("{action:?}"), *does, "{mode:?} cell {i}");
                assert_eq!(keys::cap(action, mode, platform), *cap, "{mode:?} cell {i}");
                let press = match keys::first(action, mode, platform) {
                    Some(keys::Input::Key(code)) => K(code),
                    Some(keys::Input::Mouse(button)) => M(button),
                    other => panic!("{mode:?} cell {i} holds {other:?}"),
                };
                assert_eq!(press, *input, "{mode:?} cell {i}");
            }
        }
    }
    // The bag names its item cells by these (`BAR_KEYS`), and the old key codes are the
    // table's.
    for (i, cap) in BAR_KEYS.iter().enumerate() {
        let action = keys::Action::Item(i as u8 + 1);
        for (_, mode) in STYLES {
            assert_eq!(keys::cap(action, mode, Platform::HERE), *cap);
            let first = keys::first(action, mode, Platform::HERE);
            assert_eq!(first, Some(keys::Input::Key(BAR_KEY_CODES[i])));
        }
    }
}

/// The keyboard alone (MODES.md 13.1), through the input code that reads the table: an
/// arrow walks nowhere and turns the view, 1 and 2 are the mouse's two buttons, a mouse's
/// button is nothing, and the letters walk as they did.
#[test]
fn the_keyboard_alone_is_read_as_the_table_says() {
    let did = |mode, browser, input| {
        let all: Vec<String> = probe(mode, browser, input).into_iter().collect();
        all.join(" ")
    };
    crate::keys::set_keyboard_only(true);
    for browser in [false, true] {
        for mode in [Mode::Action, Mode::Rpg, Mode::Fps] {
            let at = format!("{mode:?}, browser {browser}");
            for arrow in [ArrowUp, ArrowDown, ArrowLeft, ArrowRight] {
                assert_eq!(did(mode, browser, K(arrow)), "", "{at}: {arrow:?}");
            }
            assert_eq!(did(mode, browser, K(KeyW)), "Forward", "{at}");
            assert_eq!(did(mode, browser, K(Digit1)), "Attack", "{at}");
            // (The scope is toggled by a press, which is the app's: `game_key_press`.)
            let two = if mode == Mode::Fps { "" } else { "Second" };
            assert_eq!(did(mode, browser, K(Digit2)), two, "{at}");
            for button in [Lmb, Rmb] {
                assert_eq!(did(mode, browser, M(button)), "", "{at}: {button:?}");
            }
        }
    }
    let mut i = Input::default();
    i.keys.extend([ArrowLeft, ArrowDown]);
    assert_eq!(i.arrows(), (-1.0, 1.0));
    crate::keys::set_keyboard_only(false);
    assert_eq!(did(Mode::Action, false, K(ArrowUp)), "Forward");
    assert_eq!(did(Mode::Action, false, M(Lmb)), "Attack");
}
