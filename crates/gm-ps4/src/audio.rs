//! The sound's output through libSceAudioOut: the main port (the TV's speakers, or what the
//! console sends its sound to), 16-bit stereo at 48 kHz, fed a grain at a time. `output` waits
//! for the port to take the grain: the port's own clock paces whoever feeds it.

use std::sync::OnceLock;

use crate::{Error, check};

#[link(name = "SceAudioOut")]
unsafe extern "C" {
    fn sceAudioOutInit() -> i32;
    fn sceAudioOutOpen(user: i32, kind: i32, index: i32, len: u32, freq: u32, param: u32) -> i32;
    fn sceAudioOutOutput(handle: i32, buf: *const i16) -> i32;
    fn sceAudioOutClose(handle: i32) -> i32;
}

/// `sceAudioOutInit` answers this when it was called before.
const ALREADY_INITIALIZED: i32 = 0x8026_000e_u32 as i32;
/// The system user (SCE_USER_SERVICE_USER_ID_SYSTEM): the main port is the console's, not a
/// player's (the kit's Godot port opens it so).
const USER_SYSTEM: i32 = 0xff;
/// SCE_AUDIO_OUT_PORT_TYPE_MAIN.
const PORT_MAIN: i32 = 0;
/// SCE_AUDIO_OUT_PARAM_FORMAT_S16_STEREO.
const FORMAT_S16_STEREO: u32 = 1;

/// An open port, closed when dropped (after the grain it holds has played).
pub struct Port {
    handle: i32,
    frames: usize,
}

impl Port {
    /// The rate the port plays at.
    pub const RATE: u32 = 48_000;

    /// The main port, `frames` a grain (256 to 2048, a multiple of 256: 256 is 5.3 ms).
    pub fn open(frames: u32) -> Result<Port, Error> {
        static INIT: OnceLock<i32> = OnceLock::new();
        // SAFETY: no input; a second call answers ALREADY_INITIALIZED (and is not made).
        let init = *INIT.get_or_init(|| unsafe { sceAudioOutInit() });
        if init != ALREADY_INITIALIZED {
            check("sceAudioOutInit", init)?;
        }
        // SAFETY: numbers only: the system user, the main port, its first index, the grain, the
        // rate, the sample format.
        let handle = unsafe {
            sceAudioOutOpen(
                USER_SYSTEM,
                PORT_MAIN,
                0,
                frames,
                Self::RATE,
                FORMAT_S16_STEREO,
            )
        };
        let handle = check("sceAudioOutOpen", handle)?;
        Ok(Port {
            handle,
            frames: frames as usize,
        })
    }

    /// Frames a grain: `output` takes twice as many samples (left, right).
    pub fn frames(&self) -> usize {
        self.frames
    }

    /// One grain played: waits until the port has room for it (about a grain's time).
    pub fn output(&self, samples: &[i16]) -> Result<(), Error> {
        assert_eq!(samples.len(), 2 * self.frames, "a grain of stereo frames");
        // SAFETY: the port reads exactly a grain of 16-bit stereo frames from the pointer,
        // which `samples` holds (checked above) and keeps alive through the call.
        check("sceAudioOutOutput", unsafe {
            sceAudioOutOutput(self.handle, samples.as_ptr())
        })
        .map(drop)
    }
}

impl Drop for Port {
    fn drop(&mut self) {
        // SAFETY: null asks the port to play out what it holds; the handle is ours and is not
        // used again.
        unsafe {
            sceAudioOutOutput(self.handle, std::ptr::null());
            sceAudioOutClose(self.handle);
        }
    }
}
