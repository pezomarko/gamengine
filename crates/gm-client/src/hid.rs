//! A USB keyboard as the PS4 reports it (docs/PS4.md 9, CLIENT.md 2.2): the keys held, by their
//! USB HID usage codes (page 7: 4 is A, 40 Enter), and the modifiers as bits. Here is what a usage
//! is as the client's key (winit's `KeyCode`, which the action table and the screens read, so a
//! key of a USB keyboard does on the console what the same key does on the desktop), what it types
//! (a US layout: the console's own layout is not asked), and the presses, releases and repeats
//! that a held state makes from one frame to the next (the console reports what is held; a
//! desktop's system sends the strokes). Plain functions, tested on the desktop; the console's
//! loop reads the device (`app/console_usb.rs`).

use winit::keyboard::KeyCode;

/// The usage of a key as the client's key, by its place (`None`: a key the client has no name
/// for).
pub fn key_code(usage: u16) -> Option<KeyCode> {
    use KeyCode as K;
    const LETTERS: [KeyCode; 26] = [
        K::KeyA,
        K::KeyB,
        K::KeyC,
        K::KeyD,
        K::KeyE,
        K::KeyF,
        K::KeyG,
        K::KeyH,
        K::KeyI,
        K::KeyJ,
        K::KeyK,
        K::KeyL,
        K::KeyM,
        K::KeyN,
        K::KeyO,
        K::KeyP,
        K::KeyQ,
        K::KeyR,
        K::KeyS,
        K::KeyT,
        K::KeyU,
        K::KeyV,
        K::KeyW,
        K::KeyX,
        K::KeyY,
        K::KeyZ,
    ];
    const DIGITS: [KeyCode; 10] = [
        K::Digit1,
        K::Digit2,
        K::Digit3,
        K::Digit4,
        K::Digit5,
        K::Digit6,
        K::Digit7,
        K::Digit8,
        K::Digit9,
        K::Digit0,
    ];
    const F: [KeyCode; 12] = [
        K::F1,
        K::F2,
        K::F3,
        K::F4,
        K::F5,
        K::F6,
        K::F7,
        K::F8,
        K::F9,
        K::F10,
        K::F11,
        K::F12,
    ];
    const PAD: [KeyCode; 10] = [
        K::Numpad1,
        K::Numpad2,
        K::Numpad3,
        K::Numpad4,
        K::Numpad5,
        K::Numpad6,
        K::Numpad7,
        K::Numpad8,
        K::Numpad9,
        K::Numpad0,
    ];
    let u = usage as usize;
    Some(match usage {
        0x04..=0x1d => LETTERS[u - 0x04],
        0x1e..=0x27 => DIGITS[u - 0x1e],
        0x28 => K::Enter,
        0x29 => K::Escape,
        0x2a => K::Backspace,
        0x2b => K::Tab,
        0x2c => K::Space,
        0x2d => K::Minus,
        0x2e => K::Equal,
        0x2f => K::BracketLeft,
        0x30 => K::BracketRight,
        // (0x32 is a non-US keyboard's key beside Enter, where a US one has the backslash.)
        0x31 | 0x32 => K::Backslash,
        0x33 => K::Semicolon,
        0x34 => K::Quote,
        0x35 => K::Backquote,
        0x36 => K::Comma,
        0x37 => K::Period,
        0x38 => K::Slash,
        0x39 => K::CapsLock,
        0x3a..=0x45 => F[u - 0x3a],
        0x46 => K::PrintScreen,
        0x47 => K::ScrollLock,
        0x48 => K::Pause,
        0x49 => K::Insert,
        0x4a => K::Home,
        0x4b => K::PageUp,
        0x4c => K::Delete,
        0x4d => K::End,
        0x4e => K::PageDown,
        0x4f => K::ArrowRight,
        0x50 => K::ArrowLeft,
        0x51 => K::ArrowDown,
        0x52 => K::ArrowUp,
        0x53 => K::NumLock,
        0x54 => K::NumpadDivide,
        0x55 => K::NumpadMultiply,
        0x56 => K::NumpadSubtract,
        0x57 => K::NumpadAdd,
        0x58 => K::NumpadEnter,
        0x59..=0x62 => PAD[u - 0x59],
        0x63 => K::NumpadDecimal,
        0x64 => K::IntlBackslash,
        0x65 => K::ContextMenu,
        0xe0 => K::ControlLeft,
        0xe1 => K::ShiftLeft,
        0xe2 => K::AltLeft,
        0xe3 => K::SuperLeft,
        0xe4 => K::ControlRight,
        0xe5 => K::ShiftRight,
        0xe6 => K::AltRight,
        0xe7 => K::SuperRight,
        _ => return None,
    })
}

/// The modifiers as the console reports them (left Ctrl, Shift, Alt, Meta in bits 0 to 3, the
/// right ones in 4 to 7) and the Caps Lock.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mods {
    pub bits: u8,
    pub caps_lock: bool,
}

impl Mods {
    pub fn shift(self) -> bool {
        self.bits & 0x22 != 0
    }

    pub fn ctrl(self) -> bool {
        self.bits & 0x11 != 0
    }

    pub fn alt(self) -> bool {
        self.bits & 0x44 != 0
    }

    pub fn meta(self) -> bool {
        self.bits & 0x88 != 0
    }

    /// The modifier keys held, as usages (0xE0 to 0xE7: the bits' order), for a held state that
    /// names them only as bits.
    pub fn usages(self) -> impl Iterator<Item = u16> {
        (0..8u16)
            .filter(move |i| self.bits & (1 << i) != 0)
            .map(|i| 0xe0 + i)
    }
}

/// What a key types on a US layout with these modifiers (`None`: it types nothing; Enter, Tab and
/// Backspace are the toolkit's keys, not text).
pub fn typed(usage: u16, mods: Mods) -> Option<char> {
    const DIGITS: &[u8; 10] = b"1234567890";
    const DIGITS_SHIFT: &[u8; 10] = b"!@#$%^&*()";
    // From 0x2c: space, then - = [ ] \ (non-US #) ; ' ` , . /
    const PUNCT: &[u8; 13] = b" -=[]\\\\;'`,./";
    const PUNCT_SHIFT: &[u8; 13] = b" _+{}||:\"~<>?";
    let shift = mods.shift();
    let u = usage as usize;
    let byte = match usage {
        0x04..=0x1d => {
            let c = b'a' + (u - 0x04) as u8;
            if shift != mods.caps_lock {
                c.to_ascii_uppercase()
            } else {
                c
            }
        }
        0x1e..=0x27 if shift => DIGITS_SHIFT[u - 0x1e],
        0x1e..=0x27 => DIGITS[u - 0x1e],
        0x2c..=0x38 if shift => PUNCT_SHIFT[u - 0x2c],
        0x2c..=0x38 => PUNCT[u - 0x2c],
        0x54 => b'/',
        0x55 => b'*',
        0x56 => b'-',
        0x57 => b'+',
        0x59..=0x62 => DIGITS[u - 0x59],
        0x63 => b'.',
        0x64 if shift => b'|',
        0x64 => b'\\',
        _ => return None,
    };
    Some(byte as char)
}

/// A key's stroke: down, up, or held long enough to come again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stroke {
    pub usage: u16,
    pub pressed: bool,
    pub repeat: bool,
}

/// A key held this long comes again (as a desktop's system repeats it), every `REPEAT_EVERY`.
pub const REPEAT_AFTER: f32 = 0.5;
pub const REPEAT_EVERY: f32 = 1.0 / 30.0;

/// The keys held at the last look, and the one that repeats (the last pressed, while it is held).
#[derive(Debug, Default)]
pub struct Held {
    down: Vec<u16>,
    repeat: Option<(u16, f32)>,
}

impl Held {
    /// The strokes between the last look and this one at `now` (seconds from anything): the keys
    /// let go first, then those put down in the order reported, then the repeat if it is due.
    pub fn update(&mut self, held: &[u16], now: f32) -> Vec<Stroke> {
        let mut out = Vec::new();
        for &usage in self.down.iter().filter(|u| !held.contains(u)) {
            out.push(Stroke {
                usage,
                pressed: false,
                repeat: false,
            });
        }
        self.down.retain(|u| held.contains(u));
        if self.repeat.is_some_and(|(u, _)| !held.contains(&u)) {
            self.repeat = None;
        }
        for &usage in held {
            if usage == 0 || self.down.contains(&usage) {
                continue;
            }
            self.down.push(usage);
            out.push(Stroke {
                usage,
                pressed: true,
                repeat: false,
            });
            // A modifier repeats nothing.
            if !(0xe0..=0xe7).contains(&usage) {
                self.repeat = Some((usage, now + REPEAT_AFTER));
            }
        }
        if let Some((usage, due)) = self.repeat
            && now >= due
        {
            out.push(Stroke {
                usage,
                pressed: true,
                repeat: true,
            });
            // Never more than one a look: a slow frame does not type a burst.
            self.repeat = Some((usage, (due + REPEAT_EVERY).max(now)));
        }
        out
    }

    /// Everything let go (the keyboard went, or the system took the keys).
    pub fn release_all(&mut self) -> Vec<Stroke> {
        self.repeat = None;
        std::mem::take(&mut self.down)
            .into_iter()
            .map(|usage| Stroke {
                usage,
                pressed: false,
                repeat: false,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// docs/PS4.md 9: a USB keyboard's usages are the client's keys by their place, so the action
    /// table and the screens read the console's keys as the desktop's: the letters, the digits,
    /// Enter, Escape, the arrows, the function keys, the keypad, the modifiers.
    #[test]
    fn a_usb_keyboard_s_usages_are_the_client_s_keys() {
        assert_eq!(key_code(0x04), Some(KeyCode::KeyA));
        assert_eq!(key_code(0x1a), Some(KeyCode::KeyW));
        assert_eq!(key_code(0x1d), Some(KeyCode::KeyZ));
        assert_eq!(key_code(0x1e), Some(KeyCode::Digit1));
        assert_eq!(key_code(0x27), Some(KeyCode::Digit0));
        assert_eq!(key_code(0x28), Some(KeyCode::Enter));
        assert_eq!(key_code(0x29), Some(KeyCode::Escape));
        assert_eq!(key_code(0x2c), Some(KeyCode::Space));
        assert_eq!(key_code(0x3a), Some(KeyCode::F1));
        assert_eq!(key_code(0x45), Some(KeyCode::F12));
        assert_eq!(key_code(0x52), Some(KeyCode::ArrowUp));
        assert_eq!(key_code(0x58), Some(KeyCode::NumpadEnter));
        assert_eq!(key_code(0x62), Some(KeyCode::Numpad0));
        assert_eq!(key_code(0xe1), Some(KeyCode::ShiftLeft));
        assert_eq!(key_code(0xe4), Some(KeyCode::ControlRight));
        assert_eq!(key_code(0x00), None);
        assert_eq!(key_code(0x03), None);
        assert_eq!(key_code(0xff), None);
        // Each name once: no two places are one key (but the backslash's two).
        let mut seen = std::collections::HashSet::new();
        for u in 0..=0xffu16 {
            if let Some(k) = key_code(u)
                && u != 0x32
            {
                assert!(seen.insert(k), "{u:#x} {k:?}");
            }
        }
        // The game's keys of the action table are all on it.
        for k in [
            KeyCode::KeyE,
            KeyCode::Tab,
            KeyCode::ShiftLeft,
            KeyCode::ControlLeft,
        ] {
            assert!((0..=0xffu16).any(|u| key_code(u) == Some(k)), "{k:?}");
        }
    }

    /// The console's keys go through the desktop's action table (CLIENT.md 6.1): every key the
    /// table gives an action of the native platform is a USB usage, and that usage is the key.
    #[test]
    fn every_key_of_the_action_table_is_a_usb_usage() {
        use crate::keys::{self, Action, Input, Platform, Style};
        let usage_of = |k: KeyCode| (0..=0xffu16).find(|&u| key_code(u) == Some(k));
        let w = usage_of(KeyCode::KeyW).unwrap();
        assert!(keys::does(
            Input::Key(key_code(w).unwrap()),
            Action::Forward,
            Style::Action,
            Platform::Native
        ));
        for style in [Style::Action, Style::Rpg, Style::Fps] {
            for &(action, _) in keys::ACTIONS {
                for input in keys::inputs(action, style, Platform::Native) {
                    if let Input::Key(k) = input {
                        assert!(usage_of(k).is_some(), "{action:?} {style:?}: {k:?}");
                    }
                }
            }
        }
    }

    /// What a key types: lower case, upper with Shift or Caps Lock (and lower with both), the
    /// shifted digits and punctuation of a US layout, the keypad, nothing for Enter or an arrow.
    #[test]
    fn a_usb_keyboard_types_a_us_layout() {
        let none = Mods::default();
        let shift = Mods {
            bits: 0x02,
            caps_lock: false,
        };
        let caps = Mods {
            bits: 0,
            caps_lock: true,
        };
        let right_shift_caps = Mods {
            bits: 0x20,
            caps_lock: true,
        };
        assert_eq!(typed(0x04, none), Some('a'));
        assert_eq!(typed(0x04, shift), Some('A'));
        assert_eq!(typed(0x04, caps), Some('A'));
        assert_eq!(typed(0x04, right_shift_caps), Some('a'));
        assert_eq!(typed(0x1f, none), Some('2'));
        assert_eq!(typed(0x1f, shift), Some('@'));
        assert_eq!(typed(0x2c, shift), Some(' '));
        assert_eq!(typed(0x2d, shift), Some('_'));
        assert_eq!(typed(0x31, none), Some('\\'));
        assert_eq!(typed(0x34, shift), Some('"'));
        assert_eq!(typed(0x38, shift), Some('?'));
        assert_eq!(typed(0x59, shift), Some('1'), "the keypad is not shifted");
        for u in [0x28, 0x29, 0x2a, 0x2b, 0x4f, 0x3a, 0xe1] {
            assert_eq!(typed(u, none), None, "{u:#x}");
        }
        assert!(shift.shift() && !shift.ctrl());
        let all = Mods {
            bits: 0xff,
            caps_lock: false,
        };
        assert!(all.ctrl() && all.alt() && all.meta());
        assert_eq!(
            all.usages().collect::<Vec<_>>(),
            (0xe0..=0xe7).collect::<Vec<_>>()
        );
    }

    /// The strokes of held states: a key down once, up once; the last pressed repeats from half a
    /// second on, once a look at most, until it is let go; a modifier never repeats; letting all
    /// go lets go of what was held.
    #[test]
    fn a_held_state_makes_the_strokes_a_desktop_sends() {
        let down = |usage| Stroke {
            usage,
            pressed: true,
            repeat: false,
        };
        let up = |usage| Stroke {
            usage,
            pressed: false,
            repeat: false,
        };
        let again = |usage| Stroke {
            usage,
            pressed: true,
            repeat: true,
        };
        let mut h = Held::default();
        assert_eq!(h.update(&[], 0.0), []);
        assert_eq!(h.update(&[0x04], 0.0), [down(0x04)]);
        assert_eq!(h.update(&[0x04], 0.4), []);
        assert_eq!(h.update(&[0x04], 0.5), [again(0x04)]);
        assert_eq!(h.update(&[0x04], 0.51), []);
        // A slow look: one repeat, not a burst.
        assert_eq!(h.update(&[0x04], 2.0), [again(0x04)]);
        assert_eq!(h.update(&[0x04, 0x05], 2.01), [down(0x05)]);
        // The newest repeats; the older let go stops nothing.
        assert_eq!(h.update(&[0x05], 2.02), [up(0x04)]);
        assert_eq!(h.update(&[0x05], 2.6), [again(0x05)]);
        assert_eq!(h.update(&[], 2.61), [up(0x05)]);
        assert_eq!(h.update(&[], 5.0), []);
        // Shift held long repeats nothing; a letter under it does.
        assert_eq!(h.update(&[0xe1], 6.0), [down(0xe1)]);
        assert_eq!(h.update(&[0xe1], 7.0), []);
        assert_eq!(h.update(&[0xe1, 0x04], 7.0), [down(0x04)]);
        assert_eq!(h.update(&[0xe1, 0x04], 7.5), [again(0x04)]);
        let mut gone = h.release_all();
        gone.sort_by_key(|s| s.usage);
        assert_eq!(gone, [up(0x04), up(0xe1)]);
        assert_eq!(h.update(&[], 8.0), []);
    }
}
