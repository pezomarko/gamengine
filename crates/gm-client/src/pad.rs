//! The game pad (docs/MODES.md 18): one state every backend fills, the controls by the
//! DualShock 4's names, and what a frame makes of them. A backend is polled once a frame and
//! never blocks: the kernel's input devices on Linux (`linux.rs`), a script's or a test's
//! hand (`Fake`), the console's pad library on the PS4 (`ps4.rs`, which fills the same
//! `State`). Which control does what is the action map's (`keys::PAD`); this module only
//! knows when a control went down and up, and how far a stick is pushed.

use crate::keys::{self, Action, Input, Platform, Style};
use crate::ui::Key;

#[cfg(target_os = "linux")]
pub mod linux;
#[cfg(any(test, target_vendor = "sony"))]
pub mod ps4;

/// A control of a pad, by the DualShock 4's names. A DualSense's and a generic pad's are
/// read into the same places: the four face buttons by where they sit (Cross the lowest).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Control {
    Cross,
    Circle,
    Square,
    Triangle,
    L1,
    R1,
    L2,
    R2,
    /// The sticks pressed in.
    L3,
    R3,
    Options,
    /// The DualShock's Share (a DualSense's Create): read, and bound to nothing, since the
    /// PS4 keeps it for itself.
    Share,
    /// The PS button: the system's, bound to nothing.
    Ps,
    /// The touch pad pressed down (a click; where a finger lies on it is not read).
    Touchpad,
    Up,
    Down,
    Left,
    Right,
    /// The sticks as a whole: what their push does (walking, the look).
    LeftStick,
    RightStick,
}

impl Control {
    /// Every button, in the order a frame tells of them.
    pub const BUTTONS: [Control; 18] = [
        Control::Cross,
        Control::Circle,
        Control::Square,
        Control::Triangle,
        Control::L1,
        Control::R1,
        Control::L2,
        Control::R2,
        Control::L3,
        Control::R3,
        Control::Options,
        Control::Share,
        Control::Ps,
        Control::Touchpad,
        Control::Up,
        Control::Down,
        Control::Left,
        Control::Right,
    ];

    /// Its bit in `State::buttons`.
    pub const fn bit(self) -> u32 {
        1 << self as u32
    }

    /// The name on its cap, as `keys::cap_of` draws it: the face buttons and the d-pad are
    /// pictures (`ui::kit` draws these seven characters as shapes in a cap); `name` spells
    /// them for a sentence.
    pub const fn cap(self) -> &'static str {
        match self {
            Control::Cross => "\u{2715}",
            Control::Circle => "\u{25cb}",
            Control::Square => "\u{25a1}",
            Control::Triangle => "\u{25b3}",
            Control::L1 => "L1",
            Control::R1 => "R1",
            Control::L2 => "L2",
            Control::R2 => "R2",
            Control::L3 => "L3",
            Control::R3 => "R3",
            Control::Options => "Options",
            Control::Share => "Share",
            Control::Ps => "PS",
            Control::Touchpad => "Touch pad",
            Control::Up => "\u{25b2}",
            Control::Down => "\u{25bc}",
            Control::Left => "\u{25c0}",
            Control::Right => "\u{25b6}",
            Control::LeftStick => "L stick",
            Control::RightStick => "R stick",
        }
    }

    /// The control's name in a sentence, where no picture can be drawn.
    pub const fn name(self) -> &'static str {
        match self {
            Control::Cross => "Cross",
            Control::Circle => "Circle",
            Control::Square => "Square",
            Control::Triangle => "Triangle",
            Control::Up => "D-pad up",
            Control::Down => "D-pad down",
            Control::Left => "D-pad left",
            Control::Right => "D-pad right",
            other => other.cap(),
        }
    }

    /// A UI script's name for it (CLIENT.md 9.1): `cross`, `l2`, `touchpad`, `up`.
    pub fn parse(name: &str) -> Option<Control> {
        Control::BUTTONS.into_iter().find(|c| c.word() == name)
    }

    pub const fn word(self) -> &'static str {
        match self {
            Control::Cross => "cross",
            Control::Circle => "circle",
            Control::Square => "square",
            Control::Triangle => "triangle",
            Control::L1 => "l1",
            Control::R1 => "r1",
            Control::L2 => "l2",
            Control::R2 => "r2",
            Control::L3 => "l3",
            Control::R3 => "r3",
            Control::Options => "options",
            Control::Share => "share",
            Control::Ps => "ps",
            Control::Touchpad => "touchpad",
            Control::Up => "up",
            Control::Down => "down",
            Control::Left => "left",
            Control::Right => "right",
            Control::LeftStick => "lstick",
            Control::RightStick => "rstick",
        }
    }
}

/// What a pad is doing now: what every backend fills.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct State {
    /// A pad is there. Everything else is at rest while none is.
    pub connected: bool,
    /// The buttons held, a bit a `Control` (`Control::bit`). L2 and R2 are also their
    /// triggers' travel: a backend sets either or both.
    pub buttons: u32,
    /// The sticks, −1 to 1 each way: x to the right, y **down** (as the DualShock and the
    /// PS4's library report them).
    pub left: (f32, f32),
    pub right: (f32, f32),
    /// The triggers, 0 at rest to 1 pressed home.
    pub l2: f32,
    pub r2: f32,
}

impl State {
    /// (What a backend and a test ask of the state; a frame asks `Frame::holds`.)
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn held(&self, c: Control) -> bool {
        self.buttons & c.bit() != 0
    }

    pub fn set(&mut self, c: Control, down: bool) {
        if down {
            self.buttons |= c.bit();
        } else {
            self.buttons &= !c.bit();
        }
    }
}

/// Where a pad's state comes from. Asked once a frame; it never blocks, and a pad that is
/// pulled out reads as `connected: false` until one is plugged in again.
pub trait Backend {
    fn poll(&mut self) -> State;
    /// What it reads, for the log ("DualShock 4, USB").
    fn name(&self) -> String {
        String::new()
    }
}

/// No pad, ever: a browser (none is read there yet) and a run nobody plays.
pub struct Absent;

impl Backend for Absent {
    fn poll(&mut self) -> State {
        State::default()
    }
}

/// A pad held by a test's or a script's hand: whatever `state` says.
#[derive(Clone, Debug, Default)]
pub struct Fake {
    pub state: State,
}

impl Backend for Fake {
    fn poll(&mut self) -> State {
        self.state
    }

    fn name(&self) -> String {
        "a script's pad".into()
    }
}

/// The machine's own pads: the kernel's on Linux, the console's library on the PS4 (`ps4.rs`),
/// none elsewhere yet.
pub fn machine() -> Box<dyn Backend> {
    #[cfg(target_os = "linux")]
    return Box::new(linux::Evdev::new());
    #[cfg(target_vendor = "sony")]
    return Box::new(ps4::Console::new());
    #[cfg(not(any(target_os = "linux", target_vendor = "sony")))]
    Box::new(Absent)
}

/// What answers a text field that wants input: the keyboard on the desktop, the console's
/// keyboard on the screen on the PS4 (`ps4::ScreenKeyboard`).
pub fn typing() -> Box<dyn Typing> {
    #[cfg(target_vendor = "sony")]
    return Box::new(ps4::ScreenKeyboard::default());
    #[cfg(not(target_vendor = "sony"))]
    Box::new(KeyboardTypes)
}

/// How the player wants the sticks (`Settings::pad_*`, CLIENT.md 8).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tuning {
    /// Of a stick's travel, what is read as rest (0 to 0.4).
    pub dead_zone: f32,
    /// The look's speed, 1 to 10 (`look_rate`).
    pub look: u8,
    /// The look's up and down the other way round.
    pub invert: bool,
}

impl Default for Tuning {
    fn default() -> Tuning {
        Tuning {
            dead_zone: DEAD_ZONE,
            look: LOOK_STEP,
            invert: false,
        }
    }
}

/// A stick's travel read as rest, to begin with: a DualShock's sticks come back to within a
/// few hundredths of the middle, worn ones to a tenth.
pub const DEAD_ZONE: f32 = 0.12;
/// The look's step to begin with.
pub const LOOK_STEP: u8 = 5;
/// The last few hundredths of a stick's travel read as the whole: few sticks reach 1 at
/// every angle.
const OUTER: f32 = 0.05;
/// The look's curve: the push to this power, so a small push aims finely and the whole push
/// turns fast.
pub const LOOK_CURVE: f32 = 2.0;
/// A trigger is down from this far, and up again under `TRIGGER_OFF` (it does not chatter
/// at the line).
const TRIGGER_ON: f32 = 0.35;
const TRIGGER_OFF: f32 = 0.25;

/// Degrees a second the whole push of the look turns at a step (1 to 10): 60 to 330, 180 at
/// the step to begin with.
pub fn look_rate(step: u8) -> f32 {
    60.0 + 30.0 * (step.clamp(1, 10) - 1) as f32
}

/// A stick as it is read: nothing inside the dead zone, the rest of the way stretched to the
/// whole (so the first step past it is a small one), and never more than 1. Radial: a stick
/// pushed along a diagonal is as far as one pushed straight.
pub fn shaped(raw: (f32, f32), dead: f32) -> (f32, f32) {
    let dead = dead.clamp(0.0, 0.9);
    let len = raw.0.hypot(raw.1);
    if !len.is_finite() || len <= dead {
        return (0.0, 0.0);
    }
    let out = ((len - dead) / (1.0 - dead - OUTER).max(0.05)).min(1.0);
    (raw.0 / len * out, raw.1 / len * out)
}

/// The look's curve over a shaped stick: its length to `LOOK_CURVE`, its way kept.
pub fn curved(v: (f32, f32)) -> (f32, f32) {
    let len = v.0.hypot(v.1);
    if len <= 0.0 {
        return (0.0, 0.0);
    }
    let k = len.powf(LOOK_CURVE) / len;
    (v.0 * k, v.1 * k)
}

/// What one frame read of the pad.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Frame {
    pub connected: bool,
    /// A pad came or went since the last frame.
    pub changed: bool,
    /// Buttons that went down and up since the last frame, in `Control::BUTTONS`' order.
    pub pressed: Vec<Control>,
    pub released: Vec<Control>,
    /// The buttons held now (L2 and R2 by their triggers too).
    pub held: u32,
    /// The left stick shaped (`shaped`), for a walk; the right one shaped and curved, for
    /// the look. Both x right, y down.
    pub left: (f32, f32),
    pub right: (f32, f32),
}

impl Frame {
    pub fn holds(&self, c: Control) -> bool {
        self.held & c.bit() != 0
    }

    /// Whether the hands did anything with the pad: a press, a release, a stick off rest.
    pub fn touched(&self) -> bool {
        !self.pressed.is_empty()
            || !self.released.is_empty()
            || self.left != (0.0, 0.0)
            || self.right != (0.0, 0.0)
    }
}

/// The client's pad: its backend (or a script's own in its place), what it read last, and
/// whether it was the hands' last device.
pub struct Pad {
    backend: Box<dyn Backend>,
    /// A script's pad (CLIENT.md 9.1, `pad plug`): read in place of the backend while set.
    pub scripted: Option<Fake>,
    was: u32,
    connected: bool,
    triggers: (bool, bool),
    /// The pad was what the hands used last (a press, a stick): the game's caps and words
    /// name its controls. A key or the mouse takes it back.
    pub last: bool,
}

impl Pad {
    pub fn new(backend: Box<dyn Backend>) -> Pad {
        Pad {
            backend,
            scripted: None,
            was: 0,
            connected: false,
            triggers: (false, false),
            last: false,
        }
    }

    /// No pad is read (`Absent`).
    pub fn none() -> Pad {
        Pad::new(Box::new(Absent))
    }

    pub fn connected(&self) -> bool {
        self.connected
    }

    /// Whether the game's words should name the pad's controls now.
    pub fn named(&self) -> bool {
        self.last && self.connected
    }

    pub fn name(&self) -> String {
        match &self.scripted {
            Some(f) => f.name(),
            None => self.backend.name(),
        }
    }

    /// Read the pad once: what went down and up since the last read, and the sticks.
    pub fn poll(&mut self, t: &Tuning) -> Frame {
        let state = match &mut self.scripted {
            Some(f) => f.poll(),
            None => self.backend.poll(),
        };
        let changed = state.connected != self.connected;
        self.connected = state.connected;
        if !state.connected {
            // Pulled out: everything that was held goes up.
            let released = held_list(self.was);
            self.was = 0;
            self.triggers = (false, false);
            self.last &= !changed;
            return Frame {
                changed,
                released,
                ..Frame::default()
            };
        }
        let mut held = state.buttons;
        // A trigger is down by its bit or by its travel, with a margin each way.
        let trigger = |on: bool, travel: f32| match on {
            false => travel >= TRIGGER_ON,
            true => travel > TRIGGER_OFF,
        };
        self.triggers = (
            trigger(self.triggers.0, state.l2),
            trigger(self.triggers.1, state.r2),
        );
        for (c, travel) in [
            (Control::L2, self.triggers.0),
            (Control::R2, self.triggers.1),
        ] {
            if travel {
                held |= c.bit();
            }
        }
        let went = held ^ self.was;
        let pressed = held_list(went & held);
        let released = held_list(went & self.was);
        self.was = held;
        let frame = Frame {
            connected: true,
            changed,
            pressed,
            released,
            held,
            left: shaped(state.left, t.dead_zone),
            right: curved(shaped(state.right, t.dead_zone)),
        };
        if frame.touched() {
            self.last = true;
        }
        frame
    }
}

fn held_list(bits: u32) -> Vec<Control> {
    Control::BUTTONS
        .into_iter()
        .filter(|c| bits & c.bit() != 0)
        .collect()
}

/// What a frame of the pad asks of the client (`App::pad_frame` does it): the same as a
/// key, a mouse button or a screen's key would.
#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    /// An action of the game goes down (held from now on) or up.
    Action(Action, bool),
    /// A key of the screens is pressed (a screen is up, or the chat's line is open).
    Key(Key),
    /// The pointer's button goes down or up where the pointer is (a screen's click).
    Click(bool),
}

/// The second set of the pad's controls is under this button: held, the face buttons and
/// the rest do another thing each (MODES.md 18).
pub const SECOND: Control = Control::R1;

/// How long a d-pad direction is held on a screen before it repeats, and how often then.
const REPEAT_AFTER: f32 = 0.4;
const REPEAT_EVERY: f32 = 0.08;

/// What the pad's controls do, frame after frame: in the game by the action map, on a
/// screen by the focus and the pointer (CLIENT.md 3, "A pad on the screens").
#[derive(Debug, Default)]
pub struct Hands {
    /// What each control's press did in the game: let go with the control, whatever is
    /// held by then (a control pressed with R1 is the second set's until it comes up).
    held: Vec<(Control, Vec<Action>)>,
    /// On a screen the pointer was moved last: Cross is the left button where it is.
    /// Else the focus was (the d-pad, L1, R1): Cross is Enter.
    pub pointing: bool,
    /// Cross went down as the pointer's button: its release is the button's.
    clicking: bool,
    /// The d-pad's direction held on a screen, and the seconds until it repeats.
    repeat: Option<(Control, f32)>,
}

impl Hands {
    /// A frame in the game: each control pressed does the actions the map gives it in the
    /// style played (the second set's while R1 is held), each released lets go of what its
    /// press did.
    pub fn play(&mut self, f: &Frame, style: Style) -> Vec<Act> {
        self.repeat = None;
        let mut acts = self.ups(&f.released);
        // A screen went away under Cross held as the pointer's button: the button comes up.
        if std::mem::take(&mut self.clicking) {
            acts.push(Act::Click(false));
        }
        let second = f.holds(SECOND);
        for c in &f.pressed {
            if *c == SECOND {
                continue;
            }
            let input = match second {
                true => Input::PadSecond(*c),
                false => Input::Pad(*c),
            };
            let actions: Vec<Action> = keys::actions(input, style, Platform::Pad).collect();
            acts.extend(actions.iter().map(|a| Act::Action(*a, true)));
            self.held.retain(|(held, _)| held != c);
            self.held.push((*c, actions));
        }
        acts
    }

    /// What was held goes up as its controls do.
    fn ups(&mut self, released: &[Control]) -> Vec<Act> {
        let mut acts = Vec::new();
        for c in released {
            if let Some(i) = self.held.iter().position(|(held, _)| held == c) {
                let (_, actions) = self.held.remove(i);
                acts.extend(actions.into_iter().map(|a| Act::Action(a, false)));
            }
        }
        acts
    }

    /// The game's keys were let go elsewhere (a screen came up): nothing is held any more,
    /// and nothing is let go twice.
    pub fn forget(&mut self) {
        self.held.clear();
    }

    /// A frame on a screen: Cross is the click where the pointer is (or Enter, where the
    /// focus was moved last), Circle and Options are Escape, the d-pad the arrows (a held
    /// one repeats), L1 and R1 the focus back and on, the touch pad the journey's key.
    /// The left stick moves the pointer and the right one scrolls: the app does those, from
    /// the frame's sticks. `dt`: the frame's seconds.
    pub fn screens(&mut self, f: &Frame, dt: f32) -> Vec<Act> {
        // What the game held is let go when a screen comes up (`App::release_keys`).
        self.held.clear();
        let mut acts = Vec::new();
        if f.left != (0.0, 0.0) {
            self.pointing = true;
        }
        for c in &f.released {
            if *c == Control::Cross && std::mem::take(&mut self.clicking) {
                acts.push(Act::Click(false));
            }
            if self.repeat.is_some_and(|(held, _)| held == *c) {
                self.repeat = None;
            }
        }
        for c in &f.pressed {
            let key = match c {
                Control::Cross if self.pointing => {
                    self.clicking = true;
                    acts.push(Act::Click(true));
                    continue;
                }
                Control::Cross => Key::Enter,
                Control::Circle | Control::Options => Key::Escape,
                Control::Touchpad => Key::Journey,
                Control::L1 => Key::BackTab,
                Control::R1 => Key::Tab,
                Control::Up | Control::Down | Control::Left | Control::Right => {
                    self.repeat = Some((*c, REPEAT_AFTER));
                    arrow(*c)
                }
                _ => continue,
            };
            // The focus moved: Cross is Enter on it again.
            if !matches!(key, Key::Enter | Key::Escape | Key::Journey) {
                self.pointing = false;
            }
            acts.push(Act::Key(key));
        }
        // A direction held repeats, as a held key does.
        if let Some((c, left)) = &mut self.repeat
            && !f.pressed.contains(c)
        {
            *left -= dt;
            if *left <= 0.0 {
                *left += REPEAT_EVERY;
                acts.push(Act::Key(arrow(*c)));
            }
        }
        acts
    }
}

fn arrow(c: Control) -> Key {
    match c {
        Control::Up => Key::Up,
        Control::Down => Key::Down,
        Control::Left => Key::Left,
        _ => Key::Right,
    }
}

/// What a text field asks of whatever types into it (`Typing`): the field's id and label,
/// what it holds now (nothing for a secret), and whether it is a secret.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextAsk {
    pub id: String,
    pub label: String,
    pub text: String,
    pub secret: bool,
    /// The pad was the hands' last: whoever answers may want to (a console's keyboard on
    /// the screen comes up for a pad, not for a keyboard that is there).
    pub pad: bool,
}

/// The one hook of typing (CLIENT.md 3): a text field (a screen's, or the chat's line) took
/// the keyboard, or gave it up. On the desktop the keyboard types and nothing answers; the
/// PS4 backend answers with the console's keyboard on the screen, and hands back what was
/// typed, which takes the field's place (`typed`).
pub trait Typing {
    fn wants(&mut self, ask: &TextAsk);
    fn done(&mut self);
    /// What was typed for the field that wants it, all of it: it replaces what the field held.
    fn typed(&mut self) -> Option<String>;
}

/// The desktop's: the keyboard types, and the hook is told nothing back.
#[derive(Default)]
#[cfg_attr(target_vendor = "sony", allow(dead_code))]
pub struct KeyboardTypes;

impl Typing for KeyboardTypes {
    fn wants(&mut self, ask: &TextAsk) {
        log::debug!("pad: the field {} wants text: the keyboard's", ask.id);
    }

    fn done(&mut self) {}

    fn typed(&mut self) -> Option<String> {
        None
    }
}

#[cfg(test)]
mod tests;
