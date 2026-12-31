//! The system: the console's first user, the system's state (its menu over the game), its
//! confirm button, the CPU's clock, the modules loaded late, Mesa's shader cache, and the screen
//! the kit's surface is made on.

use std::ffi::c_void;
use std::sync::OnceLock;

use raw_window_handle::{
    DisplayHandle, DrmDisplayHandle, DrmWindowHandle, HandleError, HasDisplayHandle,
    HasWindowHandle, RawDisplayHandle, RawWindowHandle, WindowHandle,
};

use crate::{Error, check};

#[link(name = "SceUserService")]
unsafe extern "C" {
    fn sceUserServiceInitialize(params: *const c_void) -> i32;
    fn sceUserServiceGetInitialUser(user: *mut i32) -> i32;
}

#[link(name = "SceSystemService")]
unsafe extern "C" {
    fn sceSystemServiceGetStatus(status: *mut Status0) -> i32;
    fn sceSystemServiceParamGetInt(id: i32, value: *mut i32) -> i32;
}

#[link(name = "SceSysmodule")]
unsafe extern "C" {
    fn sceSysmoduleLoadModule(id: u16) -> i32;
    fn sceSysmoduleLoadModuleInternal(id: u32) -> i32;
}

// The kit's runtime (linked into every kit program: `runtime/ps4_runtime.cpp`).
unsafe extern "C" {
    fn ps4_kit_cpu_mhz() -> u32;
}

/// `sceUserServiceInitialize` answers this when it was called before (by the kit, or by us).
const USER_ALREADY_INITIALIZED: i32 = 0x8096_0003_u32 as i32;

/// The console's first user: the one the pad, the sound and the dialogs are opened for. Asked
/// once, kept.
pub fn initial_user() -> Result<i32, Error> {
    static USER: OnceLock<Result<i32, Error>> = OnceLock::new();
    *USER.get_or_init(|| {
        // SAFETY: the parameter may be null (the defaults); the call has no other input.
        let init = unsafe { sceUserServiceInitialize(std::ptr::null()) };
        if init != USER_ALREADY_INITIALIZED {
            check("sceUserServiceInitialize", init)?;
        }
        let mut user = -1;
        // SAFETY: `user` is a live i32 the call writes.
        check("sceUserServiceGetInitialUser", unsafe {
            sceUserServiceGetInitialUser(&mut user)
        })?;
        Ok(user)
    })
}

/// SceSystemServiceStatus: a count and five flags, then room the system keeps (134 bytes; more
/// is given, zeroed).
#[repr(C)]
struct Status0 {
    event_num: i32,
    is_system_ui_overlaid: u8,
    is_in_background_execution: u8,
    is_cpu_mode7_cpu_normal: u8,
    is_game_live_streaming_on_air: u8,
    is_out_of_vr_play_area: u8,
    reserved: [u8; 251],
}

/// What the system says of the app now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Status {
    /// Events waiting for the app (none is read here).
    pub events: i32,
    /// The system's menu (the PS button's, a dialog of the system's) is over the game: the pad's
    /// presses are the system's meanwhile.
    pub overlaid: bool,
    /// The app runs behind the home screen.
    pub background: bool,
}

/// The system's state, asked now (cheap: once a frame is fine).
pub fn status() -> Result<Status, Error> {
    let mut s = Status0 {
        event_num: 0,
        is_system_ui_overlaid: 0,
        is_in_background_execution: 0,
        is_cpu_mode7_cpu_normal: 0,
        is_game_live_streaming_on_air: 0,
        is_out_of_vr_play_area: 0,
        reserved: [0; 251],
    };
    // SAFETY: `s` is larger than the system's structure and lives through the call.
    check("sceSystemServiceGetStatus", unsafe {
        sceSystemServiceGetStatus(&mut s)
    })?;
    Ok(Status {
        events: s.event_num,
        overlaid: s.is_system_ui_overlaid != 0,
        background: s.is_in_background_execution != 0,
    })
}

/// SCE_SYSTEM_SERVICE_PARAM_ID_ENTER_BUTTON_ASSIGN: 1 when Cross confirms (Europe, America), 0
/// when Circle does (Japan's consoles).
const PARAM_ENTER_BUTTON_ASSIGN: i32 = 1000;

/// Whether Cross is the console's confirm button (`None`: the system did not say).
pub fn cross_confirms() -> Option<bool> {
    let mut v = -1;
    // SAFETY: `v` is a live i32 the call writes.
    let r = unsafe { sceSystemServiceParamGetInt(PARAM_ENTER_BUTTON_ASSIGN, &mut v) };
    (r == 0).then_some(v == 1)
}

/// The CPU cores' clock in MHz, as the kit measured it at its first call (about 10 ms): ~1600 on
/// a PS4, ~2130 on a PS4 Pro in Boost Mode.
pub fn cpu_mhz() -> u32 {
    // SAFETY: no input; the kit measures once and keeps the answer.
    unsafe { ps4_kit_cpu_mhz() }
}

/// A system module by its public id (`sceSysmoduleLoadModule`), loaded once: the keyboard
/// dialog's (0x96). Loading it again is the system's no-op.
pub(crate) fn load_module(id: u16) -> Result<(), Error> {
    // SAFETY: an id; an unknown one is refused with an error code.
    check("sceSysmoduleLoadModule", unsafe {
        sceSysmoduleLoadModule(id)
    })
    .map(drop)
}

/// The same by the system's internal id (`sceSysmoduleLoadModuleInternal`, as the kit loads the
/// pad's): the common dialogs' (0x80000018).
pub(crate) fn load_module_internal(id: u32) -> Result<(), Error> {
    // SAFETY: an id; an unknown one is refused with an error code.
    check("sceSysmoduleLoadModuleInternal", unsafe {
        sceSysmoduleLoadModuleInternal(id)
    })
    .map(drop)
}

/// Mesa's shader cache in `dir` (the kit's RADV reads `MESA_SHADER_CACHE_DIR` with getenv, its
/// patch 0025; the console starts a program with no environment, so without this the cache is
/// off and every start compiles the pipelines again). The folder is made. To be called first
/// thing in `main`, before any thread of ours reads the environment and before the GPU is
/// opened.
pub fn shader_cache(dir: &str) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    // SAFETY: called at the start of `main`, before the program's own threads exist; the kit's
    // runtime threads (its allocator's, its watchdogs) never read the environment.
    unsafe { std::env::set_var("MESA_SHADER_CACHE_DIR", dir) };
    Ok(())
}

/// The screen: the TV's one plane, which the kit's presenter (VideoOut) shows, 1920x1080. It has
/// no window system: wgpu makes the kit's headless surface from this DRM handle pair (stage 2's
/// wgpu-hal patch, docs/PS4.md 8), so `wgpu::Instance::create_surface(Screen)` is the console's
/// surface.
#[derive(Clone, Copy, Debug, Default)]
pub struct Screen;

impl Screen {
    /// The TV's frame, in pixels: what the kit's swapchain has, whatever is asked.
    pub const SIZE: (u32, u32) = (1920, 1080);
}

impl HasWindowHandle for Screen {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        let raw = RawWindowHandle::Drm(DrmWindowHandle::new(0));
        // SAFETY: the handle names a plane number, no object whose life could end: the patched
        // wgpu-hal turns the pair into the kit's headless surface and keeps nothing of it.
        Ok(unsafe { WindowHandle::borrow_raw(raw) })
    }
}

impl HasDisplayHandle for Screen {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        let raw = RawDisplayHandle::Drm(DrmDisplayHandle::new(-1));
        // SAFETY: as above: a number (no file is behind -1), read and dropped by wgpu-hal.
        Ok(unsafe { DisplayHandle::borrow_raw(raw) })
    }
}
