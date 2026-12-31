//! The DualShock 4 through libScePad: opened for a user, its newest state read when asked
//! (`scePadReadState` never waits), its light bar and its motors set.

use std::sync::OnceLock;

use crate::{Error, check};

#[link(name = "ScePad")]
unsafe extern "C" {
    fn scePadInit() -> i32;
    fn scePadOpen(user: i32, kind: i32, index: i32, param: *const u8) -> i32;
    fn scePadGetHandle(user: i32, kind: i32, index: i32) -> i32;
    fn scePadClose(handle: i32) -> i32;
    fn scePadReadState(handle: i32, data: *mut Raw) -> i32;
    fn scePadSetLightBar(handle: i32, color: *const [u8; 4]) -> i32;
    fn scePadResetLightBar(handle: i32) -> i32;
    fn scePadSetVibration(handle: i32, motors: *const [u8; 2]) -> i32;
}

/// The buttons' bits in `Reading::buttons` (OpenOrbis's `orbis/_types/pad.h`, the SDK's
/// values). Share and the PS button are the system's: they are never reported.
pub mod button {
    pub const L3: u32 = 0x0002;
    pub const R3: u32 = 0x0004;
    pub const OPTIONS: u32 = 0x0008;
    pub const UP: u32 = 0x0010;
    pub const RIGHT: u32 = 0x0020;
    pub const DOWN: u32 = 0x0040;
    pub const LEFT: u32 = 0x0080;
    pub const L2: u32 = 0x0100;
    pub const R2: u32 = 0x0200;
    pub const L1: u32 = 0x0400;
    pub const R1: u32 = 0x0800;
    pub const TRIANGLE: u32 = 0x1000;
    pub const CIRCLE: u32 = 0x2000;
    pub const CROSS: u32 = 0x4000;
    pub const SQUARE: u32 = 0x8000;
    pub const TOUCH_PAD: u32 = 0x0010_0000;
}

/// ScePadData (120 bytes: the buttons at 0, the sticks at 4 to 7, the triggers at 8 and 9, the
/// motion sensors, the touch data, `connected` at 76, the time stamp at 80, the connections'
/// count at 104), read into more room than it needs, aligned as the system's is.
#[repr(C, align(16))]
struct Raw([u8; 128]);

/// What the pad is doing, as the library reports it: the sticks 0 to 255 with 128 at rest and
/// y growing downward, the triggers 0 to 255.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Reading {
    pub buttons: u32,
    pub left: (u8, u8),
    pub right: (u8, u8),
    pub l2: u8,
    pub r2: u8,
    pub connected: bool,
    /// How many times a pad was connected to this handle (it grows when one is plugged in
    /// again).
    pub connections: u8,
}

/// `scePadOpen` answers this when the user's pad is open already: the handle is asked for then.
const ALREADY_OPENED: i32 = 0x8092_0004_u32 as i32;

/// An open pad, closed when dropped.
pub struct Pad {
    handle: i32,
}

impl Pad {
    /// The standard pad of `user` (`system::initial_user`). The library is initialised once.
    pub fn open(user: i32) -> Result<Pad, Error> {
        static INIT: OnceLock<i32> = OnceLock::new();
        // SAFETY: no input; a second call is the library's no-op (and is not made).
        let init = *INIT.get_or_init(|| unsafe { scePadInit() });
        check("scePadInit", init)?;
        // SAFETY: the user, the standard port (0) and its first index; no parameters (null).
        let handle = match unsafe { scePadOpen(user, 0, 0, std::ptr::null()) } {
            // SAFETY: the same three numbers, asked for the handle already opened.
            ALREADY_OPENED => unsafe { scePadGetHandle(user, 0, 0) },
            h => h,
        };
        let handle = check("scePadOpen", handle)?;
        Ok(Pad { handle })
    }

    /// The pad's newest state (never waits).
    pub fn read(&self) -> Result<Reading, Error> {
        let mut raw = Raw([0; 128]);
        // SAFETY: `raw` is larger than ScePadData (120 bytes), aligned to 16, and lives through
        // the call; the handle is ours.
        check("scePadReadState", unsafe {
            scePadReadState(self.handle, &mut raw)
        })?;
        let b = &raw.0;
        Ok(Reading {
            buttons: u32::from_le_bytes([b[0], b[1], b[2], b[3]]),
            left: (b[4], b[5]),
            right: (b[6], b[7]),
            l2: b[8],
            r2: b[9],
            connected: b[76] != 0,
            connections: b[104],
        })
    }

    /// The light bar's colour.
    pub fn set_light(&self, rgb: [u8; 3]) -> Result<(), Error> {
        let color = [rgb[0], rgb[1], rgb[2], 0];
        // SAFETY: four bytes (r, g, b, a) that live through the call.
        check("scePadSetLightBar", unsafe {
            scePadSetLightBar(self.handle, &color)
        })
        .map(drop)
    }

    /// The light bar back to the system's colour for the user.
    pub fn reset_light(&self) {
        // SAFETY: the handle is ours.
        unsafe { scePadResetLightBar(self.handle) };
    }

    /// The motors: the large (strong, slow) one and the small (light, quick) one, 0 to 255. The
    /// pad keeps them going until told otherwise.
    pub fn rumble(&self, large: u8, small: u8) -> Result<(), Error> {
        let motors = [large, small];
        // SAFETY: two bytes (large, small) that live through the call.
        check("scePadSetVibration", unsafe {
            scePadSetVibration(self.handle, &motors)
        })
        .map(drop)
    }
}

impl Drop for Pad {
    fn drop(&mut self) {
        let _ = self.rumble(0, 0);
        self.reset_light();
        // SAFETY: the handle is ours and not used again.
        unsafe { scePadClose(self.handle) };
    }
}
