//! A USB keyboard and mouse: libSceKeyboard and libSceMouse. Both are opened for a user once and
//! read when asked, never waiting: the keyboard's held keys (USB HID usage codes, as the device
//! reports them) and its modifiers, the mouse's reports since the last read (its moves, buttons
//! and wheel). Neither module is loaded by the kit: each is loaded at its first open.

use std::sync::OnceLock;

use crate::system::{load_module, load_module_internal};
use crate::{Error, check};

#[link(name = "SceKeyboard")]
unsafe extern "C" {
    fn sceKeyboardInit() -> i32;
    fn sceKeyboardOpen(user: i32, kind: i32, index: i32, param: *const u8) -> i32;
    fn sceKeyboardClose(handle: i32) -> i32;
    fn sceKeyboardReadState(handle: i32, data: *mut KeyboardData) -> i32;
}

#[link(name = "SceMouse")]
unsafe extern "C" {
    fn sceMouseInit() -> i32;
    fn sceMouseOpen(user: i32, kind: i32, index: i32, param: *const MouseOpenParam) -> i32;
    fn sceMouseClose(handle: i32) -> i32;
    fn sceMouseRead(handle: i32, data: *mut MouseData, count: i32) -> i32;
}

/// The keyboard's module by the system's internal id, the mouse's by its public one
/// (OpenOrbis's `orbis/_types/sysmodule.h`).
const MODULE_KEYBOARD: u32 = 0x8000_0008;
const MODULE_MOUSE: u16 = 0x00a9;

/// SceKeyboardData (96 bytes: a time stamp and room to 16, then always 1, the keys held, the
/// locks, the modifiers, and up to 32 keys' usage codes; OpenOrbis's header and shadPS4's agree on
/// these offsets).
#[repr(C)]
struct KeyboardData {
    timestamp: u64,
    padding: [u8; 8],
    connected: u32,
    keys: u32,
    locks: u32,
    mods: u32,
    codes: [u16; 32],
}

const _: () = assert!(std::mem::size_of::<KeyboardData>() == 96);

/// The modifiers' bits in `Keys::mods` (left Ctrl 1, Shift 2, Alt 4, Meta 8; the right ones the
/// same shifted by 4) and the locks' (Num 1, Caps 2, Scroll 4).
pub mod bits {
    pub const CTRL: u32 = 0x01 | 0x10;
    pub const SHIFT: u32 = 0x02 | 0x20;
    pub const ALT: u32 = 0x04 | 0x40;
    pub const META: u32 = 0x08 | 0x80;
    pub const CAPS_LOCK: u32 = 0x02;
}

/// What a keyboard holds now.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Keys {
    pub connected: bool,
    /// The usage codes of the keys held (USB HID, page 7: 4 is A, 40 Enter).
    pub held: Vec<u16>,
    pub mods: u32,
    pub locks: u32,
}

/// An open keyboard, closed when dropped.
pub struct Keyboard {
    handle: i32,
}

impl Keyboard {
    /// The standard keyboard of `user` (the module is loaded and the library initialised once).
    pub fn open(user: i32) -> Result<Keyboard, Error> {
        static READY: OnceLock<Result<(), Error>> = OnceLock::new();
        (*READY.get_or_init(|| {
            load_module_internal(MODULE_KEYBOARD)?;
            // SAFETY: no input; the module is loaded (above).
            check("sceKeyboardInit", unsafe { sceKeyboardInit() }).map(drop)
        }))?;
        // SAFETY: the user, the standard port (0) and its first index; no parameters (null).
        let handle = check("sceKeyboardOpen", unsafe {
            sceKeyboardOpen(user, 0, 0, std::ptr::null())
        })?;
        Ok(Keyboard { handle })
    }

    /// The keys held now (never waits).
    pub fn read(&self) -> Result<Keys, Error> {
        let mut d = KeyboardData {
            timestamp: 0,
            padding: [0; 8],
            connected: 0,
            keys: 0,
            locks: 0,
            mods: 0,
            codes: [0; 32],
        };
        // SAFETY: `d` is the library's structure and lives through the call; the handle is ours.
        check("sceKeyboardReadState", unsafe {
            sceKeyboardReadState(self.handle, &mut d)
        })?;
        let n = (d.keys as usize).min(d.codes.len());
        Ok(Keys {
            connected: d.connected != 0,
            held: d.codes[..n].iter().copied().filter(|&c| c != 0).collect(),
            mods: d.mods,
            locks: d.locks,
        })
    }
}

impl Drop for Keyboard {
    fn drop(&mut self) {
        // SAFETY: the handle is ours and not used again.
        unsafe { sceKeyboardClose(self.handle) };
    }
}

/// SceMouseOpenParam: one byte of behaviour (0: this mouse alone) and room.
#[repr(C)]
struct MouseOpenParam {
    behaviour: u8,
    reserve: [u8; 7],
}

/// SceMouseData (40 bytes: a time stamp, connected, the buttons, the move, the wheel, the tilt;
/// shadPS4's `mouse.h`).
#[repr(C)]
#[derive(Clone, Copy)]
struct MouseData {
    timestamp: u64,
    connected: u8,
    buttons: u32,
    x: i32,
    y: i32,
    wheel: i32,
    tilt: i32,
    reserve: [u8; 8],
}

const _: () = assert!(std::mem::size_of::<MouseData>() == 40);

/// The mouse's buttons' bits: left 1, right 2, middle 4, back 8, forward 16.
pub mod button {
    pub const LEFT: u32 = 0x01;
    pub const RIGHT: u32 = 0x02;
    pub const MIDDLE: u32 = 0x04;
}

/// What a mouse did since the last read: its moves added up, its buttons now, the wheel's notches.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Moves {
    pub connected: bool,
    pub buttons: u32,
    pub dx: i32,
    pub dy: i32,
    pub wheel: i32,
    /// Reports read (0: nothing came).
    pub reports: usize,
}

/// An open mouse, closed when dropped.
pub struct Mouse {
    handle: i32,
    buttons: u32,
    connected: bool,
}

impl Mouse {
    /// The first mouse of `user` (the module is loaded and the library initialised once).
    pub fn open(user: i32) -> Result<Mouse, Error> {
        static READY: OnceLock<Result<(), Error>> = OnceLock::new();
        (*READY.get_or_init(|| {
            load_module(MODULE_MOUSE)?;
            // SAFETY: no input; the module is loaded (above).
            check("sceMouseInit", unsafe { sceMouseInit() }).map(drop)
        }))?;
        let param = MouseOpenParam {
            behaviour: 0,
            reserve: [0; 7],
        };
        // SAFETY: the user, the standard port (0) and its first index; the parameters live
        // through the call.
        let handle = check("sceMouseOpen", unsafe { sceMouseOpen(user, 0, 0, &param) })?;
        Ok(Mouse {
            handle,
            buttons: 0,
            connected: false,
        })
    }

    /// The reports since the last read, added up (never waits; at most 64 a read, the library's
    /// limit).
    pub fn read(&mut self) -> Result<Moves, Error> {
        const MOST: usize = 64;
        let mut d = [MouseData {
            timestamp: 0,
            connected: 0,
            buttons: 0,
            x: 0,
            y: 0,
            wheel: 0,
            tilt: 0,
            reserve: [0; 8],
        }; MOST];
        // SAFETY: room for MOST reports, which the call is told; they live through it.
        let n = check("sceMouseRead", unsafe {
            sceMouseRead(self.handle, d.as_mut_ptr(), MOST as i32)
        })? as usize;
        let mut m = Moves {
            connected: self.connected,
            buttons: self.buttons,
            reports: n.min(MOST),
            ..Moves::default()
        };
        for r in &d[..m.reports] {
            m.connected = r.connected != 0;
            m.buttons = r.buttons;
            m.dx += r.x;
            m.dy += r.y;
            m.wheel += r.wheel;
        }
        (self.connected, self.buttons) = (m.connected, m.buttons);
        Ok(m)
    }
}

impl Drop for Mouse {
    fn drop(&mut self) {
        // SAFETY: the handle is ours and not used again.
        unsafe { sceMouseClose(self.handle) };
    }
}
