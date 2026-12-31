//! gamengine on the PS4 (docs/PS4.md 9): the console's own libraries that the client's console
//! platform needs, each behind a safe face. The pad (`pad`: libScePad), the sound's output
//! (`audio`: libSceAudioOut), the keyboard on the screen (`ime`: libSceImeDialog), the system's
//! state, its user and the screen's handles (`system`: libSceSystemService, libSceUserService,
//! the kit's surface), a USB keyboard and mouse (`usb`: libSceKeyboard, libSceMouse).
//!
//! The whole crate is `cfg(target_vendor = "sony")`: on every other target it is empty, so the
//! workspace's desktop and browser builds, their clippy and their tests compile nothing of it.
//! The client (`gm-client`, `forbid(unsafe_code)`) calls only what this crate makes safe; every
//! `unsafe` block of the port's Rust is here, each with what makes it sound.
//!
//! The libraries are the console's system modules, linked against OpenOrbis's stubs (`-lScePad`,
//! ...; `ps4/gpu/ld-kit.sh` hands rustc's `-lSce*` to the kit's link). The kit's runtime loads the
//! pad's, the user service's, the audio output's, the video output's and the system service's
//! modules before `main` (`runtime/ps4_modules.cpp`); the keyboard dialog's and the common
//! dialogs' are loaded here at their first use. A call into a module that is not loaded ends the
//! app without a word (the kit's note), so nothing here calls one before that.
#![cfg(target_vendor = "sony")]
#![deny(unsafe_op_in_unsafe_fn)]

pub mod audio;
pub mod ime;
pub mod pad;
pub mod system;
pub mod usb;

/// A call of the console's that answered with an error: its name and its code (Sony's codes
/// are negative 32-bit numbers, said as `0x8...`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Error {
    pub call: &'static str,
    pub code: i32,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: 0x{:08x}", self.call, self.code as u32)
    }
}

impl std::error::Error for Error {}

/// A call's answer: an error when it is negative, as every one of the console's libraries says it.
fn check(call: &'static str, code: i32) -> Result<i32, Error> {
    if code < 0 {
        Err(Error { call, code })
    } else {
        Ok(code)
    }
}
