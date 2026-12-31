//! The pad and the typing on the PS4 (MODES.md 18, docs/PS4.md 9): the console's own pad library
//! (libScePad, through `gm-ps4`) read once a frame into the `State` every backend fills, and the
//! console's keyboard on the screen (its IME dialog) answering the hook of typing. What a reading
//! means (the buttons' bits, the sticks' bytes, the quit's hold) is here as plain functions, which
//! the desktop's tests check; the calls into the console are `cfg(target_vendor = "sony")`.

use super::{Control, State};

/// The library's buttons' bits (OpenOrbis's `orbis/_types/pad.h`, the values `gm_ps4::pad::button`
/// has) and the controls they are. Share and PS are the system's and are never reported.
const BITS: [(u32, Control); 16] = [
    (0x0002, Control::L3),
    (0x0004, Control::R3),
    (0x0008, Control::Options),
    (0x0010, Control::Up),
    (0x0020, Control::Right),
    (0x0040, Control::Down),
    (0x0080, Control::Left),
    (0x0100, Control::L2),
    (0x0200, Control::R2),
    (0x0400, Control::L1),
    (0x0800, Control::R1),
    (0x1000, Control::Triangle),
    (0x2000, Control::Circle),
    (0x4000, Control::Cross),
    (0x8000, Control::Square),
    (0x0010_0000, Control::Touchpad),
];

/// What the library read, as it says it: the buttons' bits, the sticks 0 to 255 with 128 at
/// rest and y growing downward, the triggers 0 to 255.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Reading {
    pub buttons: u32,
    pub left: (u8, u8),
    pub right: (u8, u8),
    pub l2: u8,
    pub r2: u8,
    pub connected: bool,
}

/// A stick's byte as −1 to 1 (128 is rest; 0 is −1 after the clamp, 255 is 1).
fn stick(v: u8) -> f32 {
    ((f32::from(v) - 128.0) / 127.0).clamp(-1.0, 1.0)
}

/// The state every backend fills (`pad::State`), from a reading: nothing but `connected: false`
/// when no pad is there.
pub fn state_of(r: &Reading) -> State {
    if !r.connected {
        return State::default();
    }
    let mut s = State {
        connected: true,
        left: (stick(r.left.0), stick(r.left.1)),
        right: (stick(r.right.0), stick(r.right.1)),
        l2: f32::from(r.l2) / 255.0,
        r2: f32::from(r.r2) / 255.0,
        ..State::default()
    };
    for (bit, control) in BITS {
        s.set(control, r.buttons & bit != 0);
    }
    s
}

/// The pad's way to end the client (the PS button's "Close application" is the system's, and
/// always works): Options, L3 and R3 held together this long. Nothing of the game is bound to
/// the three at once.
pub const QUIT_SECS: f32 = 2.0;

/// The quit's hold, watched over the frames.
#[derive(Debug, Default)]
pub struct QuitHold {
    since: Option<f32>,
}

impl QuitHold {
    /// The state at `now` (seconds from anything): whether the hold has lasted `QUIT_SECS`.
    pub fn held(&mut self, s: &State, now: f32) -> bool {
        let all = [Control::Options, Control::L3, Control::R3]
            .into_iter()
            .all(|c| s.held(c));
        if !all {
            self.since = None;
            return false;
        }
        let since = *self.since.get_or_insert(now);
        now - since >= QUIT_SECS
    }
}

#[cfg(target_vendor = "sony")]
pub use console::{Console, ScreenKeyboard, dialog_up, quit_asked};

#[cfg(target_vendor = "sony")]
mod console {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Instant;

    use super::super::{Backend, State, TextAsk, Typing};
    use super::{QuitHold, Reading, state_of};

    /// How many characters the keyboard on the screen takes: more than any field of the game
    /// holds (the field keeps what fits, as with a paste: `ui::fields`).
    const TYPING_MOST: u32 = 256;

    /// The keyboard's kind for a field, by its id: an email's keys for the account's name.
    fn email_field(id: &str) -> bool {
        id.contains("account") || id.contains("email")
    }

    /// The pad asked for the client's end (`QuitHold`): the console's loop reads it.
    static QUIT: AtomicBool = AtomicBool::new(false);
    /// The keyboard on the screen is up: the system has the pad, and what it reads meanwhile is
    /// the dialog's, not the game's.
    static TYPING: AtomicBool = AtomicBool::new(false);

    pub fn quit_asked() -> bool {
        QUIT.load(Ordering::Relaxed)
    }

    /// The keyboard on the screen is up (a USB keyboard's keys are the dialog's meanwhile).
    pub fn dialog_up() -> bool {
        TYPING.load(Ordering::Relaxed)
    }

    /// A pad that cannot be opened is tried again this often.
    const RETRY_SECS: f32 = 1.0;
    /// The light bar while the game has the pad: the HUD's warm lamp colour.
    const LIGHT: [u8; 3] = [255, 150, 40];

    /// The console's pad: the first user's, opened at once and again a second after a failure.
    pub struct Console {
        pad: Option<gm_ps4::pad::Pad>,
        user: Option<i32>,
        tried: Option<Instant>,
        failed: Option<gm_ps4::Error>,
        quit: QuitHold,
        started: Instant,
    }

    impl Console {
        pub fn new() -> Console {
            let mut c = Console {
                pad: None,
                user: None,
                tried: None,
                failed: None,
                quit: QuitHold::default(),
                started: Instant::now(),
            };
            c.open();
            c
        }

        fn open(&mut self) {
            self.tried = Some(Instant::now());
            let opened = gm_ps4::system::initial_user().and_then(|user| {
                self.user = Some(user);
                gm_ps4::pad::Pad::open(user)
            });
            match opened {
                Ok(pad) => {
                    if let Err(e) = pad.set_light(LIGHT) {
                        log::info!("pad: the light bar: {e}");
                    }
                    log::info!("pad: the console's pad opened for user {:?}", self.user);
                    self.pad = Some(pad);
                    self.failed = None;
                }
                // Said once, not every second.
                Err(e) if self.failed != Some(e) => {
                    log::warn!("pad: {e}; tried again every second");
                    self.failed = Some(e);
                }
                Err(_) => {}
            }
        }
    }

    impl Backend for Console {
        fn poll(&mut self) -> State {
            if self.pad.is_none()
                && self
                    .tried
                    .is_none_or(|t| t.elapsed().as_secs_f32() >= RETRY_SECS)
            {
                self.open();
            }
            let Some(pad) = &self.pad else {
                return State::default();
            };
            let s = match pad.read() {
                Ok(r) => state_of(&Reading {
                    buttons: r.buttons,
                    left: r.left,
                    right: r.right,
                    l2: r.l2,
                    r2: r.r2,
                    connected: r.connected,
                }),
                Err(e) => {
                    if self.failed != Some(e) {
                        log::warn!("pad: {e}");
                        self.failed = Some(e);
                    }
                    State::default()
                }
            };
            if self.quit.held(&s, self.started.elapsed().as_secs_f32()) {
                QUIT.store(true, Ordering::Relaxed);
            }
            // While the keyboard on the screen is up its presses are the dialog's: the game
            // sees the pad there and at rest.
            if TYPING.load(Ordering::Relaxed) {
                return State {
                    connected: s.connected,
                    ..State::default()
                };
            }
            s
        }

        fn name(&self) -> String {
            format!("the console's pad (user {:?})", self.user.unwrap_or(-1))
        }
    }

    /// The hook of typing on the console (CLIENT.md 3): the system's keyboard on the screen comes
    /// up when a field takes the keyboard, and what is typed there takes the field's text when
    /// the player confirms it. A cancel leaves the field as it was.
    #[derive(Default)]
    pub struct ScreenKeyboard {
        dialog: Option<gm_ps4::ime::Dialog>,
        field: String,
    }

    impl ScreenKeyboard {
        fn close(&mut self) {
            if let Some(mut d) = self.dialog.take()
                && d.is_up()
            {
                log::info!(
                    "keyboard: closing the dialog of {} (waits {} ms at most)",
                    self.field,
                    gm_ps4::ime::CLOSE_WAIT.as_millis()
                );
                if let Err(e) = d.close() {
                    log::warn!("keyboard: {e}");
                }
            }
            TYPING.store(false, Ordering::Relaxed);
        }
    }

    impl Typing for ScreenKeyboard {
        fn wants(&mut self, ask: &TextAsk) {
            self.close();
            // For a pad's hands: a keyboard that was used last types itself (a USB one, a
            // UI script's `type`).
            if !ask.pad {
                log::debug!(
                    "keyboard: {} wants text; the keyboard was used last",
                    ask.id
                );
                return;
            }
            let kind = if email_field(&ask.id) {
                gm_ps4::ime::Kind::Email
            } else {
                gm_ps4::ime::Kind::Text
            };
            let opened = gm_ps4::system::initial_user().and_then(|user| {
                gm_ps4::ime::Dialog::open(
                    user,
                    &ask.label,
                    &ask.text,
                    TYPING_MOST,
                    ask.secret,
                    kind,
                )
            });
            match opened {
                Ok(d) => {
                    log::info!("keyboard: the dialog is up for {} ({kind:?})", ask.id);
                    self.dialog = Some(d);
                    self.field = ask.id.clone();
                    TYPING.store(true, Ordering::Relaxed);
                }
                Err(e) => log::warn!("keyboard: {e}: {} cannot be typed into", ask.id),
            }
        }

        fn done(&mut self) {
            self.close();
        }

        fn typed(&mut self) -> Option<String> {
            let d = self.dialog.as_mut()?;
            let polled = d.poll();
            if !d.is_up() {
                TYPING.store(false, Ordering::Relaxed);
            }
            match polled {
                Ok(gm_ps4::ime::Polled::Running) => None,
                Ok(gm_ps4::ime::Polled::Typed(text)) => {
                    log::info!(
                        "keyboard: {} typed ({} characters)",
                        self.field,
                        text.chars().count()
                    );
                    self.dialog = None;
                    Some(text)
                }
                Ok(gm_ps4::ime::Polled::Cancelled) => {
                    log::info!("keyboard: {} left as it was", self.field);
                    self.dialog = None;
                    None
                }
                Err(e) => {
                    log::warn!("keyboard: {e}");
                    self.close();
                    None
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// docs/PS4.md 9: a reading of the console's library is the state every backend fills: each
    /// bit its control (checked against the toolchain's header), the sticks' bytes −1 to 1 with
    /// y down as read, the triggers' bytes 0 to 1; a pad that is not there is nothing at all.
    #[test]
    fn a_reading_of_the_console_s_pad_is_the_state_every_backend_fills() {
        assert_eq!(state_of(&Reading::default()), State::default());
        let rest = state_of(&Reading {
            left: (128, 128),
            right: (128, 128),
            connected: true,
            ..Reading::default()
        });
        assert!(rest.connected);
        assert_eq!(
            (rest.left, rest.right, rest.buttons),
            ((0.0, 0.0), (0.0, 0.0), 0)
        );
        for (bit, control) in BITS {
            let s = state_of(&Reading {
                buttons: bit,
                connected: true,
                ..Reading::default()
            });
            assert_eq!(s.buttons, control.bit(), "{control:?}");
        }
        let all = BITS.iter().fold(0, |b, (bit, _)| b | bit);
        let s = state_of(&Reading {
            buttons: all,
            left: (0, 255),
            right: (255, 0),
            l2: 255,
            r2: 51,
            connected: true,
        });
        assert!(
            !s.held(Control::Share) && !s.held(Control::Ps),
            "the system's two"
        );
        assert_eq!(s.buttons.count_ones(), 16);
        assert_eq!(s.left, (-1.0, 1.0), "left and down");
        assert_eq!(s.right, (1.0, -1.0), "right and up");
        assert_eq!((s.l2, s.r2), (1.0, 0.2));
    }

    /// The pad's quit: Options, L3 and R3 held two seconds, and only all three: let one go and
    /// the hold begins again.
    #[test]
    fn options_l3_and_r3_held_two_seconds_end_the_client() {
        let mut q = QuitHold::default();
        let mut s = State {
            connected: true,
            ..State::default()
        };
        s.set(Control::Options, true);
        s.set(Control::L3, true);
        assert!(!q.held(&s, 0.0) && !q.held(&s, 5.0), "two of the three");
        s.set(Control::R3, true);
        assert!(!q.held(&s, 10.0));
        assert!(!q.held(&s, 11.9));
        s.set(Control::L3, false);
        assert!(!q.held(&s, 12.1), "one let go");
        s.set(Control::L3, true);
        assert!(!q.held(&s, 12.2));
        assert!(q.held(&s, 12.2 + QUIT_SECS));
    }
}
