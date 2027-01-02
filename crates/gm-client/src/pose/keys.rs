//! The keyboard between the window and the bench: which keys a number's field takes while it
//! is written in, and which leave it and are done once it is left. Nothing that is pressed is
//! lost: what comes in the same frame as the key that leaves the field waits for the field.

use winit::keyboard::KeyCode;

use crate::ui::Key;

/// A key pressed for the bench itself, with what was held then.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Press {
    pub code: KeyCode,
    pub repeat: bool,
    pub shift: bool,
    pub ctrl: bool,
}

/// Whom a pressed key is for.
#[derive(Clone, Debug, PartialEq)]
pub enum For {
    Bench(Press),
    /// The field: an editing key, or the letters it gives.
    Field(Key),
    Letters,
    /// Done already, or waiting for the field to be left.
    Nobody,
}

#[derive(Default)]
pub struct Keys {
    pub shift: bool,
    pub ctrl: bool,
    /// The key that shows the rows as they were saved is held.
    pub compares: bool,
    /// What is done as soon as the field is left.
    later: Vec<Press>,
}

impl Keys {
    /// A key goes down. `writes`: a field is written in; `leaves`: it is about to be left.
    pub fn down(&mut self, code: KeyCode, repeat: bool, writes: bool, leaves: &mut bool) -> For {
        let press = Press {
            code,
            repeat,
            shift: self.shift,
            ctrl: self.ctrl,
        };
        if !writes {
            self.compares |= code == KeyCode::KeyX && !self.ctrl;
            return For::Bench(press);
        }
        // (The keys that say nothing to one line of text: they are the bench's there too.)
        let goes_on = match code {
            KeyCode::ArrowUp | KeyCode::ArrowDown | KeyCode::PageUp | KeyCode::PageDown => true,
            KeyCode::KeyS | KeyCode::KeyZ | KeyCode::KeyY => self.ctrl,
            _ => false,
        };
        if *leaves || goes_on {
            *leaves = true;
            self.later.push(press);
            return For::Nobody;
        }
        match crate::app::toolkit_key(Some(code), self.shift, self.ctrl) {
            Some(Key::Enter | Key::Escape | Key::Tab | Key::BackTab) => *leaves = true,
            Some(key) => return For::Field(key),
            None if self.ctrl && code == KeyCode::KeyA => return For::Field(Key::PickAll),
            None if self.ctrl => {}
            None => return For::Letters,
        }
        For::Nobody
    }

    /// A key is let go, wherever the letters go.
    pub fn up(&mut self, code: KeyCode) {
        self.compares &= code != KeyCode::KeyX;
    }

    /// The window lost the keyboard: nothing is held any more.
    pub fn let_go(&mut self) {
        (self.compares, self.shift, self.ctrl) = (false, false, false);
    }

    /// What waited for the field, now that the frame has left it.
    pub fn waited(&mut self) -> Vec<Press> {
        std::mem::take(&mut self.later)
    }
}
