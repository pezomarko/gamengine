//! The action map (CLIENT.md 6.1): what the hands can do in the game (`Action`), and one
//! table of the key, mouse button or finger's control that does it in each control style
//! (MODES.md 2) on each platform. The input code asks it what a key is, the hotbar and the
//! Keys page ask it what to print on a key cap; nothing else in the client names a key of
//! the game. A player's own bindings are not built: they would be rows laid over `TABLE`
//! behind `binds`, which every question here goes through.

use std::cell::Cell;

use gm_core::vocab::Mode;
use winit::event::MouseButton;
use winit::keyboard::KeyCode;

#[cfg(not(target_arch = "wasm32"))]
use crate::pad::Control;
use crate::touch::Button;
use crate::ui::Key;

/// The control style: the mode of the character played (MODES.md 2).
pub use gm_core::vocab::Mode as Style;

/// What the hands are on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform {
    /// A keyboard and a mouse, the program's own window.
    Native,
    /// A keyboard and a mouse in a browser's tab, which keeps Ctrl+W (WEB.md 3.4).
    Browser,
    /// Fingers on the glass (MODES.md 5.6), in a browser or not.
    Touch,
    /// A game pad (MODES.md 18): the DualShock 4's controls, natively.
    #[cfg(not(target_arch = "wasm32"))]
    Pad,
}

impl Platform {
    /// The keyboard of this build.
    pub const HERE: Platform = if cfg!(target_arch = "wasm32") {
        Platform::Browser
    } else {
        Platform::Native
    };
}

/// Something a player does with a key, a button or a finger. Numbers are 1-based.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    Forward,
    Back,
    Left,
    Right,
    /// Turn the view: the aim, or the RPG style's orbit camera.
    Look,
    /// The orbit camera's distance (MODES.md 5.5).
    Zoom,
    /// The RPG style's click: a body to target, the target to strike, the ground to walk to.
    Pick,
    Jump,
    /// The dash on the jump's key while it is ready (MODES.md 4.6).
    Dodge,
    Crouch,
    /// The FPS style's walk at half speed (MODES.md 3.7).
    Walk,
    /// Sit down to rest, or stand up (SKILLS.md 2).
    Sit,
    /// The weapon's blow, or its shot.
    Attack,
    /// The weapon's second move.
    Second,
    /// The scope of a firearm that has one (MODES.md 3.2).
    Scope,
    Guard,
    /// The first skill again, held under the little finger (the action style's Shift).
    QuickSkill,
    /// A skill's cell of the hotbar, 1 to 4.
    Skill(u8),
    /// An item's cell of the hotbar (LOOK.md 3.2), 1 to 4.
    Item(u8),
    /// The FPS style's hands (MODES.md 3.7): 1 the long gun, 2 the pistol, 3 the knife.
    Weapon(u8),
    Reload,
    /// The next enemy in sight (MODES.md 5.2).
    NextTarget,
    /// The action style's lock on the enemy in front, and off it again (MODES.md 16).
    Lock,
    /// The thing in reach: a stall, the smith, the forge, a shrine.
    Use,
    /// "My character" (leads/ui.md Q4): who I am and my build.
    OpenCharacter,
    /// What I wear.
    OpenGear,
    /// My skills.
    OpenSkills,
    OpenBag,
    /// The journey map.
    OpenJourney,
    OpenPeople,
    /// The game master's page (GM.md 4), for whom the zone granted it. A browser has
    /// neither the page nor the action (the browser diet, 2026-12-23).
    #[cfg(not(target_arch = "wasm32"))]
    OpenGm,
    Menu,
    /// The menu's page of the keys: where a player looks for help.
    Controls,
    Chat,
    /// Report the player looked at (ANTICHEAT.md 5).
    Report,
    StallOpen,
    StallClose,
    /// A developer's: travel to the zone named on the command line.
    Travel,
    /// The arena's: one of the pack's builds, 1 to 4, worn at the next respawn there and for
    /// that visit; nowhere else (`App::respec_hotkeys`).
    Preset(u8),
    /// A developer's: the other viewport, outside a zone.
    Viewport,
}

/// A physical control.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    Key(KeyCode),
    Mouse(MouseButton),
    /// The mouse moved with the pointer held.
    Move,
    /// A drag with a mouse button held.
    Drag(MouseButton),
    Wheel,
    /// A finger's stick, on the left of the frame.
    Stick,
    /// A finger's drag.
    Swipe,
    Tap,
    LongPress,
    /// Two fingers moving apart or together.
    Pinch,
    /// A control drawn on the HUD for a finger (never `Button::Hot`: that is `Cell`).
    Button(Button),
    /// The action's own cell of the hotbar, under a finger.
    Cell,
    /// A control of a pad (MODES.md 18), and the same with `pad::SECOND` (R1) held: the
    /// second set.
    #[cfg(not(target_arch = "wasm32"))]
    Pad(Control),
    #[cfg(not(target_arch = "wasm32"))]
    PadSecond(Control),
}

/// One row of the table: `input` does `action` in these styles on these platforms.
#[derive(Clone, Copy, Debug)]
pub struct Bind {
    pub action: Action,
    /// The styles, as bits (`style_bit`).
    pub styles: u8,
    /// The platforms, as bits (`platform_bit`).
    pub platforms: u8,
    pub input: Input,
}

/// Style bits: action, RPG, FPS, every one.
const A: u8 = 1;
const R: u8 = 2;
const F: u8 = 4;
const ALL: u8 = A | R | F;
/// Platform bits: native, a browser, both keyboards, fingers, a pad.
const N: u8 = 1;
const B: u8 = 2;
const KB: u8 = N | B;
const T: u8 = 4;
#[cfg(not(target_arch = "wasm32"))]
const P: u8 = 8;

pub const fn style_bit(style: Style) -> u8 {
    match style {
        Mode::Action => A,
        Mode::Rpg => R,
        Mode::Fps => F,
    }
}

pub const fn platform_bit(platform: Platform) -> u8 {
    match platform {
        Platform::Native => N,
        Platform::Browser => B,
        Platform::Touch => T,
        #[cfg(not(target_arch = "wasm32"))]
        Platform::Pad => P,
    }
}

const fn key(action: Action, styles: u8, platforms: u8, code: KeyCode) -> Bind {
    bind(action, styles, platforms, Input::Key(code))
}

const fn bind(action: Action, styles: u8, platforms: u8, input: Input) -> Bind {
    Bind {
        action,
        styles,
        platforms,
        input,
    }
}

/// The table. Of an action's rows that hold for a style and platform the first is the
/// one a key cap shows (`cap`) and the one a finger on the action's cell holds.
///
/// Shift and Ctrl trade places in a browser (WEB.md 3.4): a tab keeps Ctrl+W, so there
/// Shift crouches and Ctrl does Shift's part.
pub const TABLE: &[Bind] = &[
    // Moving.
    key(Action::Forward, ALL, KB, KeyCode::KeyW),
    key(Action::Forward, ALL, KB, KeyCode::ArrowUp),
    key(Action::Left, ALL, KB, KeyCode::KeyA),
    key(Action::Left, ALL, KB, KeyCode::ArrowLeft),
    key(Action::Back, ALL, KB, KeyCode::KeyS),
    key(Action::Back, ALL, KB, KeyCode::ArrowDown),
    key(Action::Right, ALL, KB, KeyCode::KeyD),
    key(Action::Right, ALL, KB, KeyCode::ArrowRight),
    bind(Action::Forward, A | F, T, Input::Stick),
    bind(Action::Left, A | F, T, Input::Stick),
    bind(Action::Back, A | F, T, Input::Stick),
    bind(Action::Right, A | F, T, Input::Stick),
    bind(Action::Pick, R, KB, Input::Mouse(MouseButton::Left)),
    bind(Action::Pick, R, T, Input::Tap),
    bind(Action::Look, A | F, KB, Input::Move),
    bind(Action::Look, R, KB, Input::Drag(MouseButton::Right)),
    bind(Action::Look, ALL, T, Input::Swipe),
    bind(Action::Zoom, R, KB, Input::Wheel),
    bind(Action::Zoom, R, T, Input::Pinch),
    key(Action::Jump, ALL, KB, KeyCode::Space),
    bind(Action::Jump, A | F, T, Input::Button(Button::Jump)),
    key(Action::Dodge, A, KB, KeyCode::Space),
    bind(Action::Dodge, A, T, Input::Button(Button::Jump)),
    key(Action::Crouch, ALL, N, KeyCode::ControlLeft),
    key(Action::Crouch, ALL, N, KeyCode::ControlRight),
    key(Action::Crouch, ALL, B, KeyCode::ShiftLeft),
    key(Action::Crouch, ALL, B, KeyCode::ShiftRight),
    key(Action::Crouch, F, KB, KeyCode::KeyX),
    key(Action::Walk, F, N, KeyCode::ShiftLeft),
    key(Action::Walk, F, N, KeyCode::ShiftRight),
    key(Action::Walk, F, B, KeyCode::ControlLeft),
    key(Action::Walk, F, B, KeyCode::ControlRight),
    key(Action::Sit, ALL, KB, KeyCode::KeyZ),
    key(Action::Sit, ALL, KB, KeyCode::Insert),
    bind(Action::Sit, ALL, T, Input::Button(Button::Sit)),
    // Fighting.
    bind(Action::Attack, A | F, KB, Input::Mouse(MouseButton::Left)),
    key(Action::Attack, R, KB, KeyCode::Digit1),
    bind(Action::Attack, A | F, T, Input::Tap),
    bind(Action::Attack, A | R, T, Input::Cell),
    bind(Action::Second, A, KB, Input::Mouse(MouseButton::Right)),
    key(Action::Second, R, KB, KeyCode::Digit2),
    bind(Action::Second, R, KB, Input::Mouse(MouseButton::Right)),
    bind(Action::Second, A | R, T, Input::Button(Button::Secondary)),
    bind(Action::Second, R, T, Input::LongPress),
    bind(Action::Second, A | R, T, Input::Cell),
    bind(Action::Scope, F, KB, Input::Mouse(MouseButton::Right)),
    bind(Action::Scope, F, T, Input::Button(Button::Secondary)),
    key(Action::Guard, A, KB, KeyCode::KeyX),
    key(Action::Guard, R, N, KeyCode::ShiftLeft),
    key(Action::Guard, R, N, KeyCode::ShiftRight),
    key(Action::Guard, R, B, KeyCode::ControlLeft),
    key(Action::Guard, R, B, KeyCode::ControlRight),
    bind(Action::Guard, A | R, T, Input::Cell),
    key(Action::Weapon(1), F, KB, KeyCode::Digit1),
    key(Action::Weapon(2), F, KB, KeyCode::Digit2),
    key(Action::Weapon(3), F, KB, KeyCode::Digit3),
    bind(Action::Weapon(1), F, T, Input::Cell),
    bind(Action::Weapon(2), F, T, Input::Cell),
    bind(Action::Weapon(3), F, T, Input::Cell),
    key(Action::Skill(1), A, KB, KeyCode::Digit1),
    key(Action::Skill(2), A, KB, KeyCode::Digit2),
    key(Action::Skill(3), A, KB, KeyCode::Digit3),
    key(Action::Skill(4), A, KB, KeyCode::Digit4),
    key(Action::Skill(1), R, KB, KeyCode::Digit3),
    key(Action::Skill(2), R, KB, KeyCode::Digit4),
    key(Action::Skill(3), R, KB, KeyCode::Digit5),
    key(Action::Skill(4), R, KB, KeyCode::Digit6),
    key(Action::Skill(1), F, KB, KeyCode::Digit4),
    key(Action::Skill(2), F, KB, KeyCode::Digit5),
    key(Action::Skill(3), F, KB, KeyCode::Digit6),
    key(Action::Skill(4), F, KB, KeyCode::Digit7),
    bind(Action::Skill(1), ALL, T, Input::Cell),
    bind(Action::Skill(2), ALL, T, Input::Cell),
    bind(Action::Skill(3), ALL, T, Input::Cell),
    bind(Action::Skill(4), ALL, T, Input::Cell),
    key(Action::QuickSkill, A, N, KeyCode::ShiftLeft),
    key(Action::QuickSkill, A, N, KeyCode::ShiftRight),
    key(Action::QuickSkill, A, B, KeyCode::ControlLeft),
    key(Action::QuickSkill, A, B, KeyCode::ControlRight),
    key(Action::Reload, A | F, KB, KeyCode::KeyR),
    key(Action::NextTarget, R, KB, KeyCode::Tab),
    key(Action::Lock, A, KB, KeyCode::Tab),
    key(Action::Item(1), ALL, KB, KeyCode::KeyF),
    key(Action::Item(2), ALL, KB, KeyCode::Digit8),
    key(Action::Item(3), ALL, KB, KeyCode::Digit9),
    key(Action::Item(4), ALL, KB, KeyCode::Digit0),
    bind(Action::Item(1), ALL, T, Input::Cell),
    bind(Action::Item(2), ALL, T, Input::Cell),
    bind(Action::Item(3), ALL, T, Input::Cell),
    bind(Action::Item(4), ALL, T, Input::Cell),
    key(Action::Use, ALL, KB, KeyCode::KeyE),
    bind(Action::Use, ALL, T, Input::Button(Button::Use)),
    // Windows (leads/ui.md Q4).
    key(Action::OpenCharacter, ALL, KB, KeyCode::KeyC),
    key(Action::OpenGear, ALL, KB, KeyCode::KeyO),
    key(Action::OpenSkills, ALL, KB, KeyCode::KeyK),
    key(Action::OpenBag, ALL, KB, KeyCode::KeyI),
    key(Action::OpenJourney, ALL, KB, KeyCode::KeyJ),
    bind(Action::OpenJourney, ALL, T, Input::Button(Button::Journey)),
    key(Action::OpenPeople, ALL, KB, KeyCode::KeyP),
    #[cfg(not(target_arch = "wasm32"))]
    key(Action::OpenGm, ALL, N, KeyCode::KeyG),
    key(Action::Menu, ALL, KB, KeyCode::Escape),
    bind(Action::Menu, ALL, T, Input::Button(Button::Menu)),
    key(Action::Controls, ALL, KB, KeyCode::F1),
    // People.
    key(Action::Chat, ALL, KB, KeyCode::Enter),
    key(Action::Chat, ALL, KB, KeyCode::NumpadEnter),
    key(Action::Report, ALL, KB, KeyCode::F9),
    key(Action::StallOpen, ALL, KB, KeyCode::KeyB),
    key(Action::StallClose, ALL, KB, KeyCode::KeyN),
    // A developer's.
    key(Action::Travel, ALL, KB, KeyCode::KeyT),
    // (The first was F1's until 2026-12-25: F1 is the controls everywhere.)
    key(Action::Preset(1), ALL, KB, KeyCode::F5),
    key(Action::Preset(2), ALL, KB, KeyCode::F2),
    key(Action::Preset(3), ALL, KB, KeyCode::F3),
    key(Action::Preset(4), ALL, KB, KeyCode::F4),
    key(Action::Viewport, ALL, KB, KeyCode::KeyV),
];

/// The rows that hold for a style on a platform, in the table's order. Every question
/// goes through here: a player's own bindings would be laid over the table in this one
/// place.
pub fn binds(style: Style, platform: Platform) -> impl Iterator<Item = &'static Bind> {
    let (s, p) = (style_bit(style), platform_bit(platform));
    let alone = keyboard_only() && matches!(platform, Platform::Native | Platform::Browser);
    let here = move |b: &&'static Bind| b.styles & s != 0 && b.platforms & p != 0;
    TABLE
        .iter()
        .chain(PAD)
        .filter(here)
        .filter(move |b| !alone || !gives_way(b, s))
        .chain(ALONE.iter().filter(move |_| alone).filter(here))
}

/// A pad's rows (MODES.md 18): the DualShock 4's controls in the three styles. Moving, the
/// look and the fight are under the hands as the docs' two styles have them under the
/// mouse and the keyboard (MODES.md 4.6, 5.5): the weapon's two moves on the triggers, the
/// guard on L1, the jump on Cross; the four skills are the face buttons with R1 held (the
/// second set), the items the d-pad. The windows that are rows of the menu are reached there
/// (Options); the journey's map is the touch pad, the inventory the touch pad with R1.
#[cfg(not(target_arch = "wasm32"))]
pub const PAD: &[Bind] = {
    use crate::pad::Control::*;
    const fn pad(action: Action, styles: u8, c: Control) -> Bind {
        bind(action, styles, P, Input::Pad(c))
    }
    const fn second(action: Action, styles: u8, c: Control) -> Bind {
        bind(action, styles, P, Input::PadSecond(c))
    }
    &[
        // Moving.
        pad(Action::Forward, ALL, LeftStick),
        pad(Action::Left, ALL, LeftStick),
        pad(Action::Back, ALL, LeftStick),
        pad(Action::Right, ALL, LeftStick),
        pad(Action::Look, ALL, RightStick),
        second(Action::Zoom, R, RightStick),
        pad(Action::Jump, ALL, Cross),
        pad(Action::Dodge, A, Cross),
        pad(Action::Crouch, ALL, Circle),
        pad(Action::Walk, F, L3),
        pad(Action::Sit, ALL, Triangle),
        // Fighting.
        pad(Action::Attack, ALL, R2),
        pad(Action::Second, A | R, L2),
        pad(Action::Scope, F, L2),
        pad(Action::Guard, A | R, L1),
        pad(Action::Reload, F, L1),
        second(Action::Weapon(1), F, Up),
        second(Action::Weapon(2), F, Right),
        second(Action::Weapon(3), F, Down),
        second(Action::Skill(1), ALL, Square),
        second(Action::Skill(2), ALL, Triangle),
        second(Action::Skill(3), ALL, Circle),
        second(Action::Skill(4), ALL, Cross),
        pad(Action::NextTarget, R, R3),
        pad(Action::Lock, A, R3),
        pad(Action::Item(1), ALL, Up),
        pad(Action::Item(2), ALL, Right),
        pad(Action::Item(3), ALL, Down),
        pad(Action::Item(4), ALL, Left),
        pad(Action::Use, ALL, Square),
        // Windows.
        second(Action::OpenBag, ALL, Touchpad),
        pad(Action::OpenJourney, ALL, Touchpad),
        pad(Action::Menu, ALL, Options),
        second(Action::Controls, ALL, Options),
        // People.
        second(Action::Chat, ALL, Left),
        second(Action::Report, ALL, R3),
        second(Action::StallOpen, ALL, L1),
        second(Action::StallClose, ALL, L2),
        // A developer's.
        second(Action::Travel, ALL, R2),
        second(Action::Viewport, ALL, L3),
    ]
};

/// A browser has no pad's rows (MODES.md 18: none is read there).
#[cfg(target_arch = "wasm32")]
const PAD: &[Bind] = &[];

thread_local! {
    /// The player's switch (`Settings::keyboard_only`): the keyboard is alone.
    static IS_ALONE: Cell<bool> = const { Cell::new(false) };
}

/// Tells the table whether the keyboard is alone: the frame says it from the settings.
pub fn set_keyboard_only(on: bool) {
    IS_ALONE.set(on);
}

pub fn keyboard_only() -> bool {
    IS_ALONE.get()
}

/// The keyboard alone (MODES.md 13.1), for who has no mouse: the rows that take the place
/// of the mouse's. The arrows turn the view and walk nowhere; 1 and 2 are the mouse's two
/// buttons, and what stood on those digits moves up past them. First person has more on
/// its digits than there are digits, so two of its items go to letters.
pub const ALONE: &[Bind] = &[
    key(Action::Look, ALL, KB, KeyCode::ArrowLeft),
    key(Action::Look, ALL, KB, KeyCode::ArrowRight),
    key(Action::Look, ALL, KB, KeyCode::ArrowUp),
    key(Action::Look, ALL, KB, KeyCode::ArrowDown),
    key(Action::Attack, A | F, KB, KeyCode::Digit1),
    key(Action::Second, A, KB, KeyCode::Digit2),
    key(Action::Scope, F, KB, KeyCode::Digit2),
    key(Action::Skill(1), A, KB, KeyCode::Digit3),
    key(Action::Skill(2), A, KB, KeyCode::Digit4),
    key(Action::Skill(3), A, KB, KeyCode::Digit5),
    key(Action::Skill(4), A, KB, KeyCode::Digit6),
    key(Action::Weapon(1), F, KB, KeyCode::Digit3),
    key(Action::Weapon(2), F, KB, KeyCode::Digit4),
    key(Action::Weapon(3), F, KB, KeyCode::Digit5),
    key(Action::Skill(1), F, KB, KeyCode::Digit6),
    key(Action::Skill(2), F, KB, KeyCode::Digit7),
    key(Action::Skill(3), F, KB, KeyCode::Digit8),
    key(Action::Skill(4), F, KB, KeyCode::Digit9),
    key(Action::Item(2), F, KB, KeyCode::Digit0),
    key(Action::Item(3), F, KB, KeyCode::KeyH),
    key(Action::Item(4), F, KB, KeyCode::KeyL),
];

/// Whether a row of `TABLE` gives way when the keyboard is alone: a mouse's row, an arrow
/// that walks, and every row of an action that `ALONE` binds anew in this style.
fn gives_way(b: &Bind, styles: u8) -> bool {
    let mouse = matches!(
        b.input,
        Input::Mouse(_) | Input::Move | Input::Drag(_) | Input::Wheel
    );
    mouse
        || is_arrow(b.input)
        || ALONE
            .iter()
            .any(|a| a.action == b.action && a.styles & styles != 0)
}

fn is_arrow(input: Input) -> bool {
    use KeyCode::{ArrowDown, ArrowLeft, ArrowRight, ArrowUp};
    matches!(
        input,
        Input::Key(ArrowUp | ArrowDown | ArrowLeft | ArrowRight)
    )
}

/// The controls that do `action`, the one a key cap shows first.
pub fn inputs(action: Action, style: Style, platform: Platform) -> impl Iterator<Item = Input> {
    binds(style, platform)
        .filter(move |b| b.action == action)
        .map(|b| b.input)
}

/// The control a key cap shows for `action`; `None` where nothing does it.
pub fn first(action: Action, style: Style, platform: Platform) -> Option<Input> {
    inputs(action, style, platform).next()
}

/// What `input` does: the lookup of the input code. More than one where the game tells
/// them apart itself (Space jumps, and dodges while the dash is ready).
pub fn actions(input: Input, style: Style, platform: Platform) -> impl Iterator<Item = Action> {
    binds(style, platform)
        .filter(move |b| b.input == input)
        .map(|b| b.action)
}

/// Whether `input` does `action`.
pub fn does(input: Input, action: Action, style: Style, platform: Platform) -> bool {
    inputs(action, style, platform).any(|i| i == input)
}

/// The short label a key cap shows for `action` ("Shift", "LMB", "F"); empty where
/// nothing does it, and **under fingers always**: a phone has no keys, and `bar` or `second`
/// drawn as one is a word that says nothing (PLAY-C, C-22, C-26). What a finger does is a
/// sentence's to say (`ui.fingers`, a row's `text_touch`).
pub fn cap(action: Action, style: Style, platform: Platform) -> &'static str {
    match platform {
        Platform::Touch => "",
        _ => caps(action, style, platform).next().unwrap_or(""),
    }
}

/// The labels of the controls that do `action`, in the table's order: the four arrows are one,
/// said four times, where all of them do it.
pub fn caps(
    action: Action,
    style: Style,
    platform: Platform,
) -> impl Iterator<Item = &'static str> {
    let arrows = inputs(action, style, platform).filter(|i| is_arrow(*i));
    let all = arrows.count() == 4;
    inputs(action, style, platform).map(move |input| match all && is_arrow(input) {
        true => gm_words::w(gm_words::W::UiControlsArrows),
        false => cap_in(input, style),
    })
}

/// Whether a move is a dodge, which the action style has on the jump's key while it is ready
/// (`Action::Dodge`): a dash one cannot be hit in (MODES.md 4.4).
pub fn dodges(ability: &gm_core::vocab::Ability) -> bool {
    use gm_core::vocab::{MoveKind, Verb};
    matches!(
        ability.steps.first().map(|s| &s.verb),
        Some(Verb::MoveSelf(m)) if matches!(m.kind, MoveKind::Dash { .. }) && m.iframes > 0
    )
}

/// The label of one control in a style: the second button on the glass is the sights of
/// First Person, whose second move it is not.
pub fn cap_in(input: Input, style: Style) -> &'static str {
    match (input, style) {
        (Input::Button(Button::Secondary), Style::Fps) => "sights",
        _ => cap_of(input),
    }
}

/// The label of one control. Every cap the game prints is in this one table; the names of a
/// finger's controls are the log's and docs/MODES.md 13's, never a screen's (`cap`).
pub fn cap_of(input: Input) -> &'static str {
    match input {
        Input::Key(code) => key_cap(code),
        Input::Mouse(MouseButton::Left) => "LMB",
        Input::Mouse(MouseButton::Right) => "RMB",
        Input::Mouse(_) => "mouse button",
        Input::Move => "Mouse",
        Input::Drag(MouseButton::Right) => "Right drag",
        Input::Drag(_) => "drag",
        Input::Wheel => "Wheel",
        Input::Stick => "stick",
        Input::Swipe => "drag",
        Input::Tap => "tap",
        Input::LongPress => "hold",
        Input::Pinch => "pinch",
        // The words on the buttons themselves (MODES.md 5.6).
        Input::Button(Button::Menu) => "menu",
        Input::Button(Button::Jump) => "jump",
        Input::Button(Button::Sit) => "sit",
        Input::Button(Button::Secondary) => "second",
        Input::Button(Button::Use) => "use",
        // (The objective's paper: its foot says "Journey".)
        Input::Button(Button::Journey) => "journey",
        Input::Button(Button::Hot(_)) | Input::Cell => "bar",
        #[cfg(not(target_arch = "wasm32"))]
        Input::Pad(c) => c.cap(),
        #[cfg(not(target_arch = "wasm32"))]
        Input::PadSecond(c) => second_cap(c),
    }
}

/// The cap of a control of the pad's second set: R1 and the control.
#[cfg(not(target_arch = "wasm32"))]
const fn second_cap(c: Control) -> &'static str {
    match c {
        Control::Cross => "R1+\u{2715}",
        Control::Circle => "R1+\u{25cb}",
        Control::Square => "R1+\u{25a1}",
        Control::Triangle => "R1+\u{25b3}",
        Control::L1 => "R1+L1",
        Control::R1 => "R1",
        Control::L2 => "R1+L2",
        Control::R2 => "R1+R2",
        Control::L3 => "R1+L3",
        Control::R3 => "R1+R3",
        Control::Options => "R1+Options",
        Control::Share => "R1+Share",
        Control::Ps => "R1+PS",
        Control::Touchpad => "R1+Touch pad",
        Control::Up => "R1+\u{25b2}",
        Control::Down => "R1+\u{25bc}",
        Control::Left => "R1+\u{25c0}",
        Control::Right => "R1+\u{25b6}",
        Control::LeftStick => "R1+L stick",
        Control::RightStick => "R1+R stick",
    }
}

/// A cap as a sentence says it: a pad's pictures by their names ("R1+Square"), where the
/// sentence is plain text and no cap is drawn (a toast), and on the frame's record. Any
/// other cap as it is.
pub fn spelled(cap: &str) -> String {
    #[cfg(not(target_arch = "wasm32"))]
    {
        use crate::pad::Control as C;
        let pictures = [
            C::Cross,
            C::Circle,
            C::Square,
            C::Triangle,
            C::Up,
            C::Down,
            C::Left,
            C::Right,
        ];
        let mut out = String::with_capacity(cap.len() + 8);
        let mut after_one = false;
        for ch in cap.chars() {
            match pictures.iter().find(|c| c.cap().starts_with(ch)) {
                Some(c) => {
                    if after_one {
                        out.push(' ');
                    }
                    out.push_str(c.name());
                    after_one = true;
                }
                None => {
                    out.push(ch);
                    after_one = false;
                }
            }
        }
        out
    }
    #[cfg(target_arch = "wasm32")]
    cap.to_string()
}

/// A pad's caps of a line of the Controls page that are one hand's in one cap: the four
/// skills R1 and the face buttons, the items the d-pad, First Person's three weapons R1
/// and the d-pad. (Four caps of "R1+" each were wider than the page.)
#[cfg(not(target_arch = "wasm32"))]
pub fn joined(caps: &[&str]) -> Option<&'static str> {
    const JOINED: [(&[&str], &str); 3] = [
        (
            &["R1+\u{25a1}", "R1+\u{25b3}", "R1+\u{25cb}", "R1+\u{2715}"],
            "R1+\u{25a1}\u{25b3}\u{25cb}\u{2715}",
        ),
        (
            &["\u{25b2}", "\u{25b6}", "\u{25bc}", "\u{25c0}"],
            "\u{25b2}\u{25b6}\u{25bc}\u{25c0}",
        ),
        (
            &["R1+\u{25b2}", "R1+\u{25b6}", "R1+\u{25bc}"],
            "R1+\u{25b2}\u{25b6}\u{25bc}",
        ),
    ];
    JOINED
        .iter()
        .find(|(parts, _)| *parts == caps)
        .map(|(_, one)| *one)
}

const LETTERS: [KeyCode; 26] = [
    KeyCode::KeyA,
    KeyCode::KeyB,
    KeyCode::KeyC,
    KeyCode::KeyD,
    KeyCode::KeyE,
    KeyCode::KeyF,
    KeyCode::KeyG,
    KeyCode::KeyH,
    KeyCode::KeyI,
    KeyCode::KeyJ,
    KeyCode::KeyK,
    KeyCode::KeyL,
    KeyCode::KeyM,
    KeyCode::KeyN,
    KeyCode::KeyO,
    KeyCode::KeyP,
    KeyCode::KeyQ,
    KeyCode::KeyR,
    KeyCode::KeyS,
    KeyCode::KeyT,
    KeyCode::KeyU,
    KeyCode::KeyV,
    KeyCode::KeyW,
    KeyCode::KeyX,
    KeyCode::KeyY,
    KeyCode::KeyZ,
];

thread_local! {
    static LAYOUT: Cell<[Option<&'static str>; 26]> = const { Cell::new([None; 26]) };
}

#[cfg(any(test, target_arch = "wasm32"))]
pub fn set_layout(letters: &str) {
    const PRINTED: &str = "!\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`{|}~";
    let mut layout = [None; 26];
    for (place, c) in layout.iter_mut().zip(letters.chars()) {
        *place = PRINTED
            .find(c.to_ascii_uppercase())
            .map(|i| &PRINTED[i..i + 1]);
    }
    LAYOUT.set(layout);
}

fn key_cap(code: KeyCode) -> &'static str {
    let place = LETTERS.iter().position(|c| *c == code);
    place.and_then(|i| LAYOUT.get()[i]).unwrap_or(us_cap(code))
}

const fn us_cap(code: KeyCode) -> &'static str {
    match code {
        KeyCode::KeyA => "A",
        KeyCode::KeyB => "B",
        KeyCode::KeyC => "C",
        KeyCode::KeyD => "D",
        KeyCode::KeyE => "E",
        KeyCode::KeyF => "F",
        KeyCode::KeyG => "G",
        KeyCode::KeyI => "I",
        KeyCode::KeyJ => "J",
        KeyCode::KeyK => "K",
        KeyCode::KeyN => "N",
        KeyCode::KeyO => "O",
        KeyCode::KeyP => "P",
        KeyCode::KeyR => "R",
        KeyCode::KeyS => "S",
        KeyCode::KeyT => "T",
        KeyCode::KeyV => "V",
        KeyCode::KeyW => "W",
        KeyCode::KeyX => "X",
        KeyCode::KeyZ => "Z",
        KeyCode::Digit0 => "0",
        KeyCode::Digit1 => "1",
        KeyCode::Digit2 => "2",
        KeyCode::Digit3 => "3",
        KeyCode::Digit4 => "4",
        KeyCode::Digit5 => "5",
        KeyCode::Digit6 => "6",
        KeyCode::Digit7 => "7",
        KeyCode::Digit8 => "8",
        KeyCode::Digit9 => "9",
        KeyCode::F1 => "F1",
        KeyCode::F2 => "F2",
        KeyCode::F3 => "F3",
        KeyCode::F4 => "F4",
        KeyCode::F5 => "F5",
        KeyCode::F9 => "F9",
        KeyCode::ShiftLeft | KeyCode::ShiftRight => "Shift",
        KeyCode::ControlLeft | KeyCode::ControlRight => "Ctrl",
        KeyCode::Space => "Space",
        KeyCode::Tab => "Tab",
        KeyCode::Enter | KeyCode::NumpadEnter => "Enter",
        KeyCode::Escape => "Esc",
        KeyCode::Insert => "Insert",
        KeyCode::ArrowUp => "Up",
        KeyCode::ArrowDown => "Down",
        KeyCode::ArrowLeft => "Left",
        KeyCode::ArrowRight => "Right",
        _ => "?",
    }
}

/// The caps of the two keys every screen answers to: the screens' own, not the game's.
pub const ENTER: &str = us_cap(KeyCode::Enter);
pub const ESCAPE: &str = us_cap(KeyCode::Escape);

/// The name on the cap of a key a hand pressed: the letter or digit it types, where it types
/// one (what is printed on it, whatever the layout: a German keyboard's Z is the Y's place
/// here), else by its place. `None` for Shift and Ctrl alone, which are held for another key,
/// and for a key no cap of the game names.
pub fn pressed_cap(code: Option<KeyCode>, typed: Option<&str>) -> Option<String> {
    let mut typed = typed.unwrap_or_default().chars();
    if let (Some(c), None) = (typed.next(), typed.next())
        && c.is_ascii_alphanumeric()
    {
        return Some(c.to_ascii_uppercase().to_string());
    }
    match code? {
        KeyCode::ShiftLeft | KeyCode::ShiftRight => None,
        KeyCode::ControlLeft | KeyCode::ControlRight => None,
        code => Some(key_cap(code).to_string()).filter(|cap| cap != "?"),
    }
}

/// The key of the screens (`ui::Key`) an action presses when its key is pressed in the
/// game: what it opens.
pub const fn screen_key(action: Action) -> Option<Key> {
    match action {
        Action::Menu => Some(Key::Escape),
        Action::Controls => Some(Key::Controls),
        Action::Chat => Some(Key::Enter),
        Action::Use => Some(Key::Use),
        Action::NextTarget => Some(Key::Tab),
        // `C`, `O`, `K`: my character's window on its build, its gear, its skills.
        Action::OpenCharacter => Some(Key::Sheet),
        Action::OpenGear => Some(Key::Equipment),
        Action::OpenSkills => Some(Key::Character),
        Action::OpenBag => Some(Key::Inventory),
        Action::OpenPeople => Some(Key::People),
        #[cfg(not(target_arch = "wasm32"))]
        Action::OpenGm => Some(Key::Gm),
        Action::OpenJourney => Some(Key::Journey),
        _ => None,
    }
}

/// Every action with the name a teaching line's `{key:name}` will call it by (leads/ui.md
/// 3.3: not built; until it is, the tests and the table of MODES.md 13 read this).
#[cfg_attr(not(test), allow(dead_code))]
pub const ACTIONS: &[(Action, &str)] = &[
    (Action::Forward, "forward"),
    (Action::Back, "back"),
    (Action::Left, "left"),
    (Action::Right, "right"),
    (Action::Look, "look"),
    (Action::Zoom, "zoom"),
    (Action::Pick, "pick"),
    (Action::Jump, "jump"),
    (Action::Dodge, "dodge"),
    (Action::Crouch, "crouch"),
    (Action::Walk, "walk"),
    (Action::Sit, "sit"),
    (Action::Attack, "attack"),
    (Action::Second, "second"),
    (Action::Scope, "scope"),
    (Action::Guard, "guard"),
    (Action::QuickSkill, "quick_skill"),
    (Action::Skill(1), "skill1"),
    (Action::Skill(2), "skill2"),
    (Action::Skill(3), "skill3"),
    (Action::Skill(4), "skill4"),
    (Action::Item(1), "item1"),
    (Action::Item(2), "item2"),
    (Action::Item(3), "item3"),
    (Action::Item(4), "item4"),
    (Action::Weapon(1), "weapon1"),
    (Action::Weapon(2), "weapon2"),
    (Action::Weapon(3), "weapon3"),
    (Action::Reload, "reload"),
    (Action::NextTarget, "next_target"),
    (Action::Lock, "lock"),
    (Action::Use, "use"),
    (Action::OpenCharacter, "character"),
    (Action::OpenGear, "gear"),
    (Action::OpenSkills, "skills"),
    (Action::OpenBag, "bag"),
    (Action::OpenJourney, "journey"),
    (Action::OpenPeople, "people"),
    #[cfg(not(target_arch = "wasm32"))]
    (Action::OpenGm, "gm"),
    (Action::Menu, "menu"),
    (Action::Controls, "controls"),
    (Action::Chat, "chat"),
    (Action::Report, "report"),
    (Action::StallOpen, "stall_open"),
    (Action::StallClose, "stall_close"),
    (Action::Travel, "travel"),
    (Action::Preset(1), "preset1"),
    (Action::Preset(2), "preset2"),
    (Action::Preset(3), "preset3"),
    (Action::Preset(4), "preset4"),
    (Action::Viewport, "viewport"),
];

#[cfg_attr(not(test), allow(dead_code))]
impl Action {
    /// The action a name of `ACTIONS` is.
    pub fn named(name: &str) -> Option<Action> {
        ACTIONS.iter().find(|(_, n)| *n == name).map(|(a, _)| *a)
    }

    /// Its name in `ACTIONS`.
    pub fn name(self) -> &'static str {
        ACTIONS
            .iter()
            .find(|(a, _)| *a == self)
            .map_or("", |(_, n)| n)
    }
}

/// The groups of the Keys page, in its order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Move,
    Fight,
    Windows,
    People,
}

impl Group {
    pub const fn name(self) -> &'static str {
        match self {
            Group::Move => "move",
            Group::Fight => "fight",
            Group::Windows => "windows",
            Group::People => "people",
        }
    }
}

/// A row of the Keys page: what the keys of these actions do, in words, in the styles
/// it is said of. One action: every key of it is named; several: the first of each.
pub struct Row {
    pub group: Group,
    pub styles: u8,
    pub actions: &'static [Action],
    pub does: &'static str,
}

const fn row(group: Group, styles: u8, actions: &'static [Action], does: &'static str) -> Row {
    Row {
        group,
        styles,
        actions,
        does,
    }
}

/// The Keys page, every style's: `page` keeps the rows of one. The developer's keys are
/// in no row.
pub const PAGE: &[Row] = &[
    row(
        Group::Move,
        ALL,
        &[Action::Forward, Action::Left, Action::Back, Action::Right],
        "walk",
    ),
    row(Group::Move, R, &[Action::Pick], "walk there, pick a target"),
    row(Group::Move, A | F, &[Action::Look], "look and aim"),
    row(Group::Move, R, &[Action::Look], "turn the camera"),
    row(Group::Move, R, &[Action::Zoom], "camera nearer or farther"),
    // (One key is one line: what the action style's Space does is the body's to say.)
    row(
        Group::Move,
        A,
        &[Action::Jump, Action::Dodge],
        "jump, or dodge with the dash ready",
    ),
    row(Group::Move, R | F, &[Action::Jump], "jump"),
    row(
        Group::Move,
        ALL,
        &[Action::Crouch],
        "crouch, and the crouch-jump",
    ),
    row(
        Group::Move,
        F,
        &[Action::Walk],
        "walk softly, at half speed",
    ),
    row(
        Group::Move,
        ALL,
        &[Action::Sit],
        "sit to rest; again to stand",
    ),
    row(Group::Fight, A | R, &[Action::Attack], "attack"),
    row(Group::Fight, F, &[Action::Attack], "fire"),
    row(Group::Fight, A | R, &[Action::Second], "the second move"),
    row(Group::Fight, F, &[Action::Scope], "the gun's scope"),
    row(Group::Fight, A | R, &[Action::Guard], "guard, while held"),
    row(
        Group::Fight,
        F,
        &[Action::Weapon(1), Action::Weapon(2), Action::Weapon(3)],
        "long gun, pistol, knife",
    ),
    row(
        Group::Fight,
        ALL,
        &[
            Action::Skill(1),
            Action::Skill(2),
            Action::Skill(3),
            Action::Skill(4),
        ],
        "your skills",
    ),
    row(
        Group::Fight,
        A,
        &[Action::QuickSkill],
        "your first skill, too",
    ),
    row(Group::Fight, F, &[Action::Reload], "reload"),
    row(
        Group::Fight,
        R,
        &[Action::NextTarget],
        "the next enemy in sight",
    ),
    row(
        Group::Fight,
        A,
        &[Action::Lock],
        "lock on the enemy in front, where switched on",
    ),
    row(
        Group::Fight,
        ALL,
        &[
            Action::Item(1),
            Action::Item(2),
            Action::Item(3),
            Action::Item(4),
        ],
        "quick items from the bag",
    ),
    row(Group::Fight, ALL, &[Action::Use], "use what you stand at"),
    row(
        Group::Windows,
        ALL,
        &[Action::OpenCharacter],
        "the character sheet",
    ),
    row(Group::Windows, ALL, &[Action::OpenGear], "the equipment"),
    row(
        Group::Windows,
        ALL,
        &[Action::OpenSkills],
        "your points and your kit",
    ),
    row(Group::Windows, ALL, &[Action::OpenBag], "the inventory"),
    row(
        Group::Windows,
        ALL,
        &[Action::OpenJourney],
        "the journey map",
    ),
    row(
        Group::Windows,
        ALL,
        &[Action::OpenPeople],
        "people, the party, a trade",
    ),
    #[cfg(not(target_arch = "wasm32"))]
    row(
        Group::Windows,
        ALL,
        &[Action::OpenGm],
        "the game master's page",
    ),
    row(Group::Windows, ALL, &[Action::Menu], "this menu"),
    row(Group::Windows, ALL, &[Action::Controls], "this page"),
    row(Group::People, ALL, &[Action::Chat], "say something"),
    row(
        Group::People,
        ALL,
        &[Action::Report],
        "report who you look at",
    ),
    row(
        Group::People,
        ALL,
        &[Action::StallOpen, Action::StallClose],
        "open, close a market stall",
    ),
];

/// A line of the Keys page as it is shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub group: Group,
    /// The caps: "W A S D", "Z or Insert".
    pub keys: String,
    pub does: &'static str,
}

/// The Keys page of a style on a platform: nothing that cannot be pressed there is in
/// it, a window that is not built is not, and the game master's key is for a game master.
pub fn page(style: Style, platform: Platform, gm: bool) -> Vec<Line> {
    let mut lines = Vec::new();
    for row in PAGE {
        let unbuilt =
            row.group == Group::Windows && row.actions.iter().all(|a| screen_key(*a).is_none());
        #[cfg(not(target_arch = "wasm32"))]
        let hidden = !gm && row.actions.contains(&Action::OpenGm);
        // (A browser's table has no game master's row to hide.)
        #[cfg(target_arch = "wasm32")]
        let hidden = {
            let _ = gm;
            false
        };
        if row.styles & style_bit(style) == 0 || unbuilt || hidden {
            continue;
        }
        // One action: all its keys. Several: the first key of each.
        let several = row.actions.len() > 1;
        let mut caps: Vec<&'static str> = Vec::new();
        for action in row.actions {
            let take = if several { 1 } else { usize::MAX };
            for cap in self::caps(*action, style, platform).take(take) {
                if !caps.contains(&cap) {
                    caps.push(cap);
                }
            }
        }
        if caps.is_empty() {
            continue;
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(one) = joined(&caps).filter(|_| platform == Platform::Pad) {
            caps = vec![one];
        }
        lines.push(Line {
            group: row.group,
            keys: caps.join(if several { " " } else { " or " }),
            does: row.does,
        });
    }
    lines
}

#[cfg(test)]
mod tests;
