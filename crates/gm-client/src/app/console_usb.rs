//! A USB keyboard and mouse on the PS4 (docs/PS4.md 9, CLIENT.md 2.2): read once a frame by the
//! console's loop and handed to the client's own steps, the ones winit's events reach on the
//! desktop (winit's key, wheel and button events cannot be made outside winit): a key through
//! `App::key_input` (so it does what the same key does on the desktop: the action table, the
//! screens, the caps going back to the keyboard's), the mouse's buttons through `mouse_press` and
//! `mouse_release`, its move as the look (`device_event`) while the pointer is held and as the
//! pointer the pad's stick moves while it is free, its wheel through `wheel`. Text typed goes into
//! the field that has the keyboard as typed (the keyboard on the screen comes up for a pad's hands
//! only). Nothing else waits for these: with no keyboard or mouse plugged in, each is looked for
//! at most every `LOOK_EVERY` (one short call each), a failed open said once.

use winit::event::DeviceEvent;

use super::*;
use crate::hid::{Held, Mods};

/// A device that could not be opened is looked for again this often.
const LOOK_EVERY: f32 = 5.0;

/// The keyboard and the mouse, as far as they are open.
pub(super) struct Usb {
    started: Instant,
    keyboard: Device<gm_ps4::usb::Keyboard>,
    mouse: Device<gm_ps4::usb::Mouse>,
    held: Held,
    mods: Mods,
    /// What each last said: plugged in or not (said when it changes).
    keys_seen: bool,
    mouse_seen: bool,
    /// The mouse's buttons held at the last frame.
    buttons: u32,
}

/// A device: open, or when it was last tried and what that said.
struct Device<T> {
    open: Option<T>,
    tried: Option<Instant>,
    failed: Option<gm_ps4::Error>,
}

impl<T> Device<T> {
    fn new() -> Device<T> {
        Device {
            open: None,
            tried: None,
            failed: None,
        }
    }

    /// Open, trying again only after `LOOK_EVERY`; a failure said once.
    fn get(
        &mut self,
        what: &str,
        open: impl FnOnce(i32) -> Result<T, gm_ps4::Error>,
    ) -> Option<&mut T> {
        let due = self
            .tried
            .is_none_or(|t| t.elapsed().as_secs_f32() >= LOOK_EVERY);
        if self.open.is_none() && due {
            self.tried = Some(Instant::now());
            match gm_ps4::system::initial_user().and_then(open) {
                Ok(d) => {
                    log::info!("console: the USB {what} is opened");
                    self.open = Some(d);
                }
                Err(e) if self.failed != Some(e) => {
                    log::info!("console: no USB {what} ({e}); looked for every {LOOK_EVERY} s");
                    self.failed = Some(e);
                }
                Err(_) => {}
            }
        }
        self.open.as_mut()
    }

    /// A read that failed: said once, and the device closed (looked for again later).
    fn failed(&mut self, what: &str, e: gm_ps4::Error) {
        if self.failed != Some(e) {
            log::info!("console: the USB {what}: {e}");
            self.failed = Some(e);
        }
        self.open = None;
    }
}

impl Usb {
    pub(super) fn new() -> Usb {
        Usb {
            started: Instant::now(),
            keyboard: Device::new(),
            mouse: Device::new(),
            held: Held::default(),
            mods: Mods::default(),
            keys_seen: false,
            mouse_seen: false,
            buttons: 0,
        }
    }

    /// What the keyboard and the mouse did since the last frame, done.
    pub(super) fn frame(&mut self, app: &mut App) {
        self.keys(app);
        self.mouse(app);
    }

    fn keys(&mut self, app: &mut App) {
        let Some(k) = self.keyboard.get("keyboard", gm_ps4::usb::Keyboard::open) else {
            return;
        };
        let keys = match k.read() {
            Ok(keys) => keys,
            Err(e) => {
                self.keyboard.failed("keyboard", e);
                return self.let_go(app);
            }
        };
        // While the keyboard on the screen is up, its keys are the dialog's.
        if crate::pad::ps4::dialog_up() {
            return self.let_go(app);
        }
        if !keys.held.is_empty() && !std::mem::replace(&mut self.keys_seen, true) {
            log::info!("console: the USB keyboard's first key");
        }
        let mods = Mods {
            bits: keys.mods as u8,
            caps_lock: keys.locks & gm_ps4::usb::bits::CAPS_LOCK != 0,
        };
        if mods.bits != self.mods.bits {
            // As winit's ModifiersChanged (`window_event`).
            app.pointer.shift = mods.shift();
            app.pointer.command = (mods.ctrl() || mods.meta()) && !mods.alt();
        }
        self.mods = mods;
        // The modifiers are keys of the game too (the Classic style's Shift): held as keys.
        let mut held: Vec<u16> = keys.held.clone();
        held.extend(mods.usages().filter(|u| !keys.held.contains(u)));
        let now = self.started.elapsed().as_secs_f32();
        for s in self.held.update(&held, now) {
            app.key_input(key_in(s, mods));
        }
    }

    /// Every key let go (the keyboard went, or the dialog took it).
    fn let_go(&mut self, app: &mut App) {
        for s in self.held.release_all() {
            app.key_input(key_in(s, self.mods));
        }
        if self.mods.bits != 0 {
            self.mods = Mods::default();
            app.pointer.shift = false;
            app.pointer.command = false;
        }
    }

    fn mouse(&mut self, app: &mut App) {
        let Some(m) = self.mouse.get("mouse", gm_ps4::usb::Mouse::open) else {
            return;
        };
        let moves = match m.read() {
            Ok(moves) => moves,
            Err(e) => return self.mouse.failed("mouse", e),
        };
        if moves.connected != self.mouse_seen {
            self.mouse_seen = moves.connected;
            log::info!(
                "console: the USB mouse is {}",
                if moves.connected { "there" } else { "gone" }
            );
        }
        // The move first, so that a click lands where the pointer went.
        if moves.dx != 0 || moves.dy != 0 {
            let (dx, dy) = (moves.dx as f32, moves.dy as f32);
            if app.pointer.grabbed {
                app.device_event(DeviceEvent::MouseMotion {
                    delta: (f64::from(dx), f64::from(dy)),
                });
            } else {
                app.hands_on_keys();
                let (w, h) = app.active.as_ref().map_or((1920.0, 1080.0), |a| {
                    (a.config.width as f32, a.config.height as f32)
                });
                // The pointer starts in the middle of the frame (it was nowhere).
                if !std::mem::replace(&mut app.pointer.mouse_drawn, true) {
                    app.pointer.cursor = (w * 0.5, h * 0.5);
                }
                let (x, y) = app.pointer.cursor;
                app.pointer.cursor = ((x + dx).clamp(0.0, w - 1.0), (y + dy).clamp(0.0, h - 1.0));
            }
        }
        use gm_ps4::usb::button;
        for (bit, b) in [
            (button::LEFT, MouseButton::Left),
            (button::RIGHT, MouseButton::Right),
            (button::MIDDLE, MouseButton::Middle),
        ] {
            match (moves.buttons & bit != 0, self.buttons & bit != 0) {
                (true, false) => app.mouse_press(b),
                (false, true) => app.mouse_release(b),
                _ => {}
            }
        }
        self.buttons = moves.buttons;
        if moves.wheel != 0 {
            app.wheel(moves.wheel as f32);
        }
    }
}

/// A stroke of the console's keyboard as the client's key.
fn key_in(s: crate::hid::Stroke, mods: Mods) -> KeyIn {
    let typed = crate::hid::typed(s.usage, mods);
    KeyIn {
        code: crate::hid::key_code(s.usage),
        pressed: s.pressed,
        repeat: s.repeat,
        text: typed.filter(|_| s.pressed).map(String::from),
        letter: crate::hid::typed(s.usage, Mods::default()).map(String::from),
    }
}
