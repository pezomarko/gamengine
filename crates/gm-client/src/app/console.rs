//! The PS4's platform (docs/PS4.md 9, CLIENT.md 2.2): the client's frame loop without winit's
//! back end. winit's types (its events, keys and mouse buttons, cursors) compile for the console,
//! whose system is FreeBSD's, but its event loop would look for X11 or Wayland: there is no window
//! system on the console, only the TV's one plane that the kit's presenter shows. So the console
//! has its own `ActiveEventLoop` and `Window`, with the few methods the client calls on winit's
//! (`app/mod.rs` takes these in their place), and a loop that feeds the client the events it
//! already understands: the frame (`RedrawRequested`), the system's menu coming over the game and
//! going (`Focused`), and the end (`CloseRequested`, from the pad's quit: `pad::ps4`); a USB
//! keyboard's and mouse's input goes to the client's own steps (`console_usb.rs`). The frames
//! are paced by the presenter: a person's run presents by Mailbox, which the kit flips at the
//! TV's refresh as Fifo does; a benchmark's by Immediate (CLIENT.md 2, `configure`).

use std::cell::Cell;
use std::sync::atomic::{AtomicBool, Ordering};

use winit::dpi::PhysicalSize;
use winit::window::Fullscreen;

use super::*;

/// The loop's side the client sees: whether it was asked to end.
#[derive(Default)]
pub(super) struct ActiveEventLoop {
    exiting: Cell<bool>,
}

impl ActiveEventLoop {
    pub(super) fn exit(&self) {
        self.exiting.set(true);
    }

    fn exiting(&self) -> bool {
        self.exiting.get()
    }
}

/// The TV, as the client asks a window: 1920x1080 at one pixel a pixel, always full, the
/// game's unless the system's menu is over it. It has no pointer: the pad draws its own
/// (`App::pad_pointer`), so the cursor's calls do nothing.
pub(super) struct Window {
    focused: AtomicBool,
}

impl Window {
    fn new() -> Window {
        Window {
            focused: AtomicBool::new(true),
        }
    }

    pub(super) fn inner_size(&self) -> PhysicalSize<u32> {
        let (w, h) = gm_ps4::system::Screen::SIZE;
        PhysicalSize::new(w, h)
    }

    pub(super) fn scale_factor(&self) -> f64 {
        1.0
    }

    pub(super) fn has_focus(&self) -> bool {
        self.focused.load(Ordering::Relaxed)
    }

    pub(super) fn request_redraw(&self) {}

    pub(super) fn pre_present_notify(&self) {}

    pub(super) fn set_title(&self, _: &str) {}

    pub(super) fn set_cursor(&self, _: CursorIcon) {}

    pub(super) fn set_cursor_visible(&self, _: bool) {}

    /// The console has no cursor to hold: nothing to refuse either.
    pub(super) fn set_cursor_grab(
        &self,
        _: CursorGrabMode,
    ) -> Result<(), std::convert::Infallible> {
        Ok(())
    }

    pub(super) fn fullscreen(&self) -> Option<Fullscreen> {
        Some(Fullscreen::Borderless(None))
    }

    pub(super) fn set_fullscreen(&self, _: Option<Fullscreen>) {}
}

/// The system is asked how it stands this often (frames): the PS button's menu over the game.
const STATUS_EVERY: u64 = 15;

impl App {
    /// The window and the renderer on it (winit's `resumed`): the kit's surface on the screen.
    fn console_resumed(&mut self, event_loop: &ActiveEventLoop) {
        let window = Arc::new(Window::new());
        self.window = Some(window.clone());
        log::info!(
            "console: the TV, {}x{}; the CPU at {} MHz; Cross confirms: {}",
            window.inner_size().width,
            window.inner_size().height,
            gm_ps4::system::cpu_mhz(),
            match gm_ps4::system::cross_confirms() {
                Some(true) => "yes",
                Some(false) => "no (Circle does: the pad's screens still take Cross)",
                None => "not said",
            }
        );
        let instance =
            wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
        let result = instance
            .create_surface(gm_ps4::system::Screen)
            .map_err(Error::from)
            .and_then(|surface| {
                let gpu = Gpu::new(
                    &instance,
                    Some(&surface),
                    self.opts.software,
                    self.opts.texture_format,
                )?;
                self.activate(window, surface, gpu)
            });
        if let Err(e) = result {
            self.fail(event_loop, &format!("renderer setup failed: {e}"));
        }
    }

    /// The system's menu came over the game or went: the client hears it as a window's focus.
    fn console_status(&mut self, event_loop: &ActiveEventLoop, frame: u64) {
        if !frame.is_multiple_of(STATUS_EVERY) {
            return;
        }
        let Some(window) = self.window.clone() else {
            return;
        };
        let focused = match gm_ps4::system::status() {
            Ok(s) => !s.overlaid && !s.background,
            Err(e) => {
                if frame == 0 {
                    log::warn!("console: {e}");
                }
                return;
            }
        };
        if focused != window.focused.swap(focused, Ordering::Relaxed) {
            log::info!(
                "console: {}",
                match focused {
                    true => "the game has the pad again",
                    false => "the system's menu is over the game",
                }
            );
            self.window_event(event_loop, WindowEvent::Focused(focused));
        }
    }
}

/// The client's loop on the console, until something ends it (`ActiveEventLoop::exit`).
pub(super) fn run(app: &mut App) {
    let event_loop = ActiveEventLoop::default();
    app.console_resumed(&event_loop);
    let mut frame = 0u64;
    // A USB keyboard and mouse, looked for from the second frame on (nothing waits for them).
    let mut usb = super::console_usb::Usb::new();
    while !event_loop.exiting() {
        app.console_status(&event_loop, frame);
        if frame > 0 {
            usb.frame(app);
        }
        if crate::pad::ps4::quit_asked() {
            log::info!("console: the pad's quit (Options, L3 and R3 held): the client ends");
            app.window_event(&event_loop, WindowEvent::CloseRequested);
            break;
        }
        app.window_event(&event_loop, WindowEvent::RedrawRequested);
        frame += 1;
        // Where the start's time went (`marks`, WEB.md 9.1), told once the first frame is on the
        // TV: the shader cache's worth is read here, a start with an empty cache against one
        // with a full one.
        if frame == 1 {
            crate::marks::mark("first_frame");
            log::info!("console: the first frame; marks {}", crate::marks::line());
        }
    }
}
