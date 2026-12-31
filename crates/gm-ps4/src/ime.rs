//! The keyboard on the screen: libSceImeDialog, the system's dialog that types a line for the
//! app (a title, the text so far, the console's keyboard over the game). The app opens it, asks
//! its state once a frame and takes the line when it is finished; the system draws it and has the
//! pad meanwhile. One dialog at a time on the whole console.

use std::ffi::c_void;
use std::sync::OnceLock;

use crate::system::{load_module, load_module_internal};
use crate::{Error, check};

#[link(name = "SceImeDialog")]
unsafe extern "C" {
    fn sceImeDialogInit(param: *const Param, extended: *const c_void) -> i32;
    fn sceImeDialogGetStatus() -> i32;
    fn sceImeDialogGetResult(result: *mut Result0) -> i32;
    fn sceImeDialogAbort() -> i32;
    fn sceImeDialogTerm() -> i32;
}

#[link(name = "SceCommonDialog")]
unsafe extern "C" {
    fn sceCommonDialogInitialize() -> i32;
}

/// The modules: the keyboard dialog's by its public id, the common dialogs' by the system's
/// internal one (as Apollo, a PS4 save tool, loads them before its first keyboard).
const MODULE_IME_DIALOG: u16 = 0x0096;
const MODULE_COMMON_DIALOG: u32 = 0x8000_0018;
/// `sceCommonDialogInitialize` answers this when it was called before.
const COMMON_DIALOG_ALREADY_INITIALIZED: i32 = 0x80b8_0002_u32 as i32;

/// SceImeDialogParam (96 bytes; OpenOrbis's `OrbisImeDialogSetting`, shadPS4's
/// `OrbisImeDialogParam`). wchar_t is 16 bits on the console: the texts are UTF-16.
#[repr(C)]
struct Param {
    user_id: i32,
    kind: u32,
    supported_languages: u64,
    enter_label: u32,
    input_method: u32,
    filter: *const c_void,
    option: u32,
    max_text_length: u32,
    input_text_buffer: *mut u16,
    posx: f32,
    posy: f32,
    horizontal_alignment: u32,
    vertical_alignment: u32,
    placeholder: *const u16,
    title: *const u16,
    reserved: [u8; 16],
}

const _: () = assert!(std::mem::size_of::<Param>() == 96);

/// SceImeDialogResult: how it ended, then room.
#[repr(C)]
struct Result0 {
    end_status: i32,
    reserved: [u8; 12],
}

/// SCE_IME_DIALOG_STATUS_*: none, running, finished.
const STATUS_RUNNING: i32 = 1;
const STATUS_FINISHED: i32 = 2;
/// SCE_IME_DIALOG_END_STATUS_OK (1 is the player's cancel, 2 an abort).
const END_OK: i32 = 0;
/// SCE_IME_OPTION_PASSWORD: the line shown as dots.
const OPTION_PASSWORD: u32 = 0x4;
/// The longest line the dialog takes.
pub const MOST: u32 = 2048;

/// What kind of line is typed: the keyboard's layout follows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// SCE_IME_TYPE_DEFAULT.
    Text,
    /// SCE_IME_TYPE_MAIL: an email's keys.
    Email,
    /// SCE_IME_TYPE_NUMBER: digits.
    Number,
}

impl Kind {
    fn code(self) -> u32 {
        match self {
            Kind::Text => 0,
            Kind::Email => 3,
            Kind::Number => 4,
        }
    }
}

/// How a dialog stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Polled {
    /// It is up: the player types.
    Running,
    /// The player took the line: here it is, all of it.
    Typed(String),
    /// The player cancelled it, or it was closed.
    Cancelled,
}

/// The dialog, up until it finishes or is dropped (then it is closed). Holds the texts the
/// system reads and the buffer it writes the line into, for as long as it is up.
pub struct Dialog {
    param: Box<Param>,
    buffer: Box<[u16]>,
    _title: Box<[u16]>,
    up: bool,
}

/// The modules and the common dialogs, made ready once; the first error is kept.
fn ready() -> Result<(), Error> {
    static READY: OnceLock<Result<(), Error>> = OnceLock::new();
    *READY.get_or_init(|| {
        load_module(MODULE_IME_DIALOG)?;
        load_module_internal(MODULE_COMMON_DIALOG)?;
        // SAFETY: no input; the module is loaded (above).
        let init = unsafe { sceCommonDialogInitialize() };
        if init != COMMON_DIALOG_ALREADY_INITIALIZED {
            check("sceCommonDialogInitialize", init)?;
        }
        Ok(())
    })
}

/// A text as UTF-16 with its terminating zero, at most `most` units of it.
fn utf16(text: &str, most: usize) -> Vec<u16> {
    let mut v: Vec<u16> = text.encode_utf16().take(most).collect();
    v.push(0);
    v
}

impl Dialog {
    /// The keyboard on the screen for `user` (`system::initial_user`): `title` over the line,
    /// `text` in it to begin with, at most `most` characters (1 to `MOST`), shown as dots when
    /// `secret`.
    pub fn open(
        user: i32,
        title: &str,
        text: &str,
        most: u32,
        secret: bool,
        kind: Kind,
    ) -> Result<Dialog, Error> {
        ready()?;
        let most = most.clamp(1, MOST);
        // The line's buffer: `most` units and the zero after them.
        let mut buffer = vec![0u16; most as usize + 1].into_boxed_slice();
        let start = utf16(text, most as usize);
        buffer[..start.len()].copy_from_slice(&start);
        let title = utf16(title, 127).into_boxed_slice();
        let mut d = Dialog {
            param: Box::new(Param {
                user_id: user,
                kind: kind.code(),
                supported_languages: 0,
                enter_label: 0,
                input_method: 0,
                filter: std::ptr::null(),
                option: if secret { OPTION_PASSWORD } else { 0 },
                max_text_length: most,
                input_text_buffer: std::ptr::null_mut(),
                // The middle of the 1920x1080 frame.
                posx: 960.0,
                posy: 540.0,
                horizontal_alignment: 1,
                vertical_alignment: 1,
                placeholder: std::ptr::null(),
                title: title.as_ptr(),
                reserved: [0; 16],
            }),
            buffer,
            _title: title,
            up: false,
        };
        d.param.input_text_buffer = d.buffer.as_mut_ptr();
        // SAFETY: the parameters, the title and the buffer (`most` + 1 units, as the system
        // writes at most `max_text_length` and a zero) are boxed in `d` and stay where they are
        // for as long as the dialog is up: `d` closes it before they go (`Drop`). No extended
        // parameters (null).
        check("sceImeDialogInit", unsafe {
            sceImeDialogInit(&*d.param, std::ptr::null())
        })?;
        d.up = true;
        Ok(d)
    }

    /// How it stands now (never waits). Once it answers `Typed` or `Cancelled` it is closed.
    pub fn poll(&mut self) -> Result<Polled, Error> {
        if !self.up {
            return Ok(Polled::Cancelled);
        }
        // SAFETY: no input.
        let status = unsafe { sceImeDialogGetStatus() };
        match status {
            STATUS_RUNNING => return Ok(Polled::Running),
            STATUS_FINISHED => {}
            other => {
                check("sceImeDialogGetStatus", other)?;
                return Ok(Polled::Running);
            }
        }
        let mut result = Result0 {
            end_status: -1,
            reserved: [0; 12],
        };
        // SAFETY: `result` is the system's structure and lives through the call.
        let got = check("sceImeDialogGetResult", unsafe {
            sceImeDialogGetResult(&mut result)
        });
        // (Finished: nothing to wait for.)
        let closed = self.close();
        got?;
        closed?;
        if result.end_status != END_OK {
            return Ok(Polled::Cancelled);
        }
        let end = self
            .buffer
            .iter()
            .position(|&u| u == 0)
            .unwrap_or(self.buffer.len());
        Ok(Polled::Typed(String::from_utf16_lossy(&self.buffer[..end])))
    }

    /// Whether it is still up.
    pub fn is_up(&self) -> bool {
        self.up
    }

    /// Closed: aborted if the player is still at it (then waited for, `CLOSE_WAIT` at most:
    /// the system ends a dialog on its own time), and its resources given back. The error is
    /// Term's: a dialog that could not be ended in time stays the system's.
    pub fn close(&mut self) -> Result<(), Error> {
        if !std::mem::take(&mut self.up) {
            return Ok(());
        }
        // SAFETY: no input; the dialog is ours.
        if unsafe { sceImeDialogGetStatus() } == STATUS_RUNNING {
            // SAFETY: no input: a running dialog of ours ends as aborted.
            unsafe { sceImeDialogAbort() };
            let since = std::time::Instant::now();
            // SAFETY: no input.
            while unsafe { sceImeDialogGetStatus() } == STATUS_RUNNING
                && since.elapsed() < CLOSE_WAIT
            {
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
        }
        // SAFETY: no input: the dialog's resources given back (refused while it still runs).
        check("sceImeDialogTerm", unsafe { sceImeDialogTerm() }).map(drop)
    }
}

/// How long `close` waits for an aborted dialog to end.
pub const CLOSE_WAIT: std::time::Duration = std::time::Duration::from_millis(250);

impl Drop for Dialog {
    fn drop(&mut self) {
        let _ = self.close();
    }
}
