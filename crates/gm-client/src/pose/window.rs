//! The bench's window: the client's renderer and toolkit with nothing of the game about
//! them. A frame takes what was done since the last, solves the three bodies anew, and
//! draws them: a number that is dragged is seen in the frame it is dragged in.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use glam::{Mat4, Vec3, Vec4};
use winit::application::ApplicationHandler;
use winit::event::{ElementState, KeyEvent, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};

use super::acted::Mark;
use super::bodies::{Body, Drawn};
use super::desk::{Begun, Desk};
use super::film;
use super::keys::{For, Keys, Press};
use super::panel::{self, Panel};
use super::posing::NEAR;
use super::table::Table;
use super::verdict::Build;
use super::view::{Camera, View};
use super::{NAME, NO_CLIPS, moves};
use crate::characters::{CharacterDraw, Veil};
use crate::content::Content;
use crate::render::{EntityDraw, Gpu, Renderer};
use crate::script::{Event, UiScript, stage};
use crate::ui::{self, Key, Rect, UiInput, UiState};
use crate::{Error, Options};

/// The bodies the bench opens with: a large one, a slight one, a small one.
const FIRST: [&str; 3] = ["brute", "sorceress", "whelp"];
/// Seconds of a frame that the time line's marks may take.
const LOOK: f32 = 0.004;
/// The most frames a second.
const FRAMES: f32 = 120.0;
/// The colours of the keys before and after the cursor, and the share of them that is drawn.
const GHOSTS: [[f32; 3]; 2] = [[0.35, 0.65, 1.5], [1.5, 0.85, 0.3]];
const DIM: f32 = 0.35;
/// And of the body as he was filmed, behind the corrected one.
const FILMED: [f32; 3] = [0.75, 1.5, 0.85];
const FILMED_DIM: f32 = 0.6;

struct Drawing {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    gpu: Gpu,
    renderer: Renderer,
    desk: Desk,
    film: film::Screen,
}

/// What the hand does to the camera.
#[derive(Clone, Copy, PartialEq)]
enum Pulls {
    Nothing,
    Turns,
    Shifts,
    /// A point of the body is in the hand.
    Joint,
}

pub struct Bench {
    opts: Options,
    grips: PathBuf,
    content: Content,
    drawing: Option<Drawing>,
    camera: Camera,
    panel: Panel,
    ui: UiState,
    input: UiInput,
    script: Option<UiScript>,
    shot: Option<String>,
    drawn_once: bool,
    pulls: Pulls,
    keys: Keys,
    free: Rect,
    /// The button went down and up between two frames: it is let go in the next.
    late: bool,
    last_press: Option<Instant>,
    began: Instant,
    last: Instant,
    frames: u64,
    /// Milliseconds spent on solving the bodies: all of them, and the longest frame's.
    solved: (f32, f32),
    /// The frames while the build was asked, their milliseconds, and the longest one's; and of
    /// the others.
    paces: [(u32, f32, f32); 2],
    failed: Option<String>,
}

pub fn run(opts: Options, grips: PathBuf) -> Result<(), Error> {
    let script = opts.ui_script.as_deref().map(UiScript::parse).transpose()?;
    let assets = crate::install_root().join(&opts.assets);
    crate::art::set_root(&assets);
    let now = Instant::now();
    let mut bench = Bench {
        content: Content::load(&assets),
        opts,
        grips,
        drawing: None,
        camera: Camera::new(),
        panel: Panel::default(),
        ui: UiState::default(),
        input: UiInput::default(),
        script,
        shot: None,
        drawn_once: false,
        pulls: Pulls::Nothing,
        keys: Keys::default(),
        free: Rect::new(0.0, 0.0, 1.0, 1.0),
        late: false,
        last_press: None,
        began: now,
        last: now,
        frames: 0,
        solved: (0.0, 0.0),
        paces: Default::default(),
        failed: None,
    };
    let event_loop = EventLoop::new()?;
    event_loop.set_control_flow(ControlFlow::Poll);
    crate::app::run_loop(event_loop, &mut bench)?;
    log::info!(
        "pose bench: {} frames, the three bodies solved in {:.2} ms a frame, {:.2} ms at the most",
        bench.frames,
        bench.solved.0 / bench.frames.max(1) as f32,
        bench.solved.1
    );
    for (when, (n, all, most)) in ["", " while the build was asked"].iter().zip(bench.paces) {
        let each = all / n.max(1) as f32;
        log::info!("pose bench: {n} frames of {each:.1} ms{when}, {most:.0} ms at the most");
    }
    let cost = bench.drawing.as_ref().and_then(|d| d.desk.film_cost());
    if let Some((n, all, most)) = cost {
        let each = all / n.max(1) as f32;
        log::info!(
            "pose bench: {n} frames of the film read, {each:.1} ms each, {most:.1} ms at the most"
        );
    }
    match bench.failed {
        Some(e) => Err(e.into()),
        None => Ok(()),
    }
}

/// The bodies a person can be, on the GPU: those of the bundle with a look of their own,
/// and what stands in for a frame.
fn bodies(
    content: &mut Content,
    gpu: &Gpu,
    renderer: &mut Renderer,
    opts: &Options,
) -> Result<Vec<Body>, Error> {
    let bsp = crate::land::bare_map(Vec::new());
    let characters = &mut renderer.characters;
    let mut avatars = crate::avatars::Avatars::new(gpu, characters, opts, &bsp, None, None)?;
    let mut out: Vec<Body> = Vec::new();
    for (_, key, body, stands_in) in content.avatar_entries() {
        if body.is_none() && !stands_in {
            continue;
        }
        let name = body.unwrap_or_else(|| key.clone());
        let slot = content.avatar_by_key(&key, gpu, characters, &mut avatars);
        let known = out.iter().any(|b| b.key == name);
        if let (Some(slot), false) = (slot, known)
            && let Some(info) = characters.info(slot)
        {
            out.push(Body::new(&name, slot, info));
        }
    }
    Ok(out)
}

impl Bench {
    fn open(&mut self, event_loop: &ActiveEventLoop) -> Result<Drawing, Error> {
        let size = winit::dpi::PhysicalSize::new(self.opts.width, self.opts.height);
        // (As large as the screen has room for, unless a size was asked for: at the least
        // size the screen has a pixel a dot.)
        let asked = std::env::args().any(|a| a == "--size");
        let window = Window::default_attributes()
            .with_title(NAME)
            .with_inner_size(size)
            .with_maximized(!asked)
            .with_min_inner_size(winit::dpi::PhysicalSize::new(1280, 720));
        let window = Arc::new(event_loop.create_window(window)?);
        let instance =
            wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
        let surface = instance.create_surface(window.clone())?;
        let gpu = Gpu::new(
            &instance,
            Some(&surface),
            self.opts.software,
            self.opts.texture_format,
        )?;
        let config = self.configure(&window, &surface, &gpu)?;
        // (A map of nothing: the renderer's world.)
        let bsp = crate::land::bare_map(Vec::new());
        let palette = crate::world::load_palette(&self.opts.palette);
        let mesh = crate::world::build(&bsp, &palette);
        let at = (config.width, config.height);
        let mut renderer = Renderer::new(&gpu, config.format, &mesh, at);
        renderer.air.sky = Some(([0.05, 0.06, 0.08], [0.11, 0.12, 0.14]));
        self.content.prefer(gpu.wanted);
        let bodies = bodies(&mut self.content, &gpu, &mut renderer, &self.opts)?;
        let set = self.content.take_clips();
        let set = set.ok_or(NO_CLIPS)?;
        let assets = crate::install_root().join(&self.opts.assets);
        let content = assets.join("content");
        let table = Table::open(&self.grips, self.opts.pose.anims.as_deref(), &content)?;
        // (Their meshes too: a hand is held against its weapon's own.)
        let mut meshes = BTreeMap::new();
        for key in table.of().values().flatten() {
            self.content.prop(key, |model| {
                meshes.insert(key.clone(), model.clone());
                Some(renderer.characters.add_model(&gpu, model))
            });
        }
        let begun = Begun {
            game_s: table.is_the_game_s(&content),
            table,
            set,
            abilities: moves::read(&content)?,
            bodies,
            meshes,
            hands: moves::hands(&content),
            build: Build::of(&content, &assets.join(crate::content::DIR)),
        };
        let mut desk = Desk::new(begun, FIRST)?;
        desk.posing.always = true;
        let film = film::Screen::new(&gpu, config.format);
        Ok(Drawing {
            film,
            window,
            surface,
            config,
            gpu,
            renderer,
            desk,
        })
    }

    /// The surface in sRGB, presented as the client presents (`App::configure`).
    fn configure(
        &self,
        window: &Window,
        surface: &wgpu::Surface<'static>,
        gpu: &Gpu,
    ) -> Result<wgpu::SurfaceConfiguration, Error> {
        let size = window.inner_size();
        let caps = surface.get_capabilities(&gpu.adapter);
        let mut config = surface
            .get_default_config(&gpu.adapter, size.width.max(1), size.height.max(1))
            .ok_or("the surface is not supported by the adapter")?;
        let srgb = caps.formats.iter().copied().find(|f| f.is_srgb());
        config.format = srgb.ok_or("the surface has no sRGB format")?;
        let wanted = self.opts.present.filter(|m| caps.present_modes.contains(m));
        let mailbox = wgpu::PresentMode::Mailbox;
        config.present_mode = match (wanted, caps.present_modes.contains(&mailbox)) {
            (Some(mode), _) => mode,
            (None, true) => mailbox,
            (None, false) => wgpu::PresentMode::AutoVsync,
        };
        if self.opts.shots.is_some() {
            if !caps.usages.contains(wgpu::TextureUsages::COPY_SRC)
                || !crate::shot::readable(config.format)
            {
                return Err(
                    "--shots: this surface cannot be read back: run with --software".into(),
                );
            }
            config.usage |= wgpu::TextureUsages::COPY_SRC;
        }
        config.desired_maximum_frame_latency = 2;
        surface.configure(&gpu.device, &config);
        Ok(config)
    }

    fn resized(&mut self) {
        let Some(d) = &mut self.drawing else { return };
        let size = d.window.inner_size();
        if size.width == 0 || size.height == 0 {
            return;
        }
        (d.config.width, d.config.height) = (size.width, size.height);
        d.surface.configure(&d.gpu.device, &d.config);
        d.renderer.resize(&d.gpu, (size.width, size.height));
    }

    fn fail(&mut self, event_loop: &ActiveEventLoop, why: String) {
        self.failed = Some(why);
        event_loop.exit();
    }

    fn close(&mut self, event_loop: &ActiveEventLoop) {
        if let Some(d) = &mut self.drawing
            && !d.desk.closes()
        {
            return;
        }
        event_loop.exit();
    }
}

/// The place that a letter the bench listens to has on the keyboard it is named after.
fn letter(c: &str) -> Option<KeyCode> {
    const LETTERS: [(&str, KeyCode); 18] = [
        ("a", KeyCode::KeyA),
        ("c", KeyCode::KeyC),
        ("f", KeyCode::KeyF),
        ("g", KeyCode::KeyG),
        ("h", KeyCode::KeyH),
        ("i", KeyCode::KeyI),
        ("m", KeyCode::KeyM),
        ("n", KeyCode::KeyN),
        ("o", KeyCode::KeyO),
        ("q", KeyCode::KeyQ),
        ("r", KeyCode::KeyR),
        ("s", KeyCode::KeyS),
        ("t", KeyCode::KeyT),
        ("v", KeyCode::KeyV),
        ("w", KeyCode::KeyW),
        ("x", KeyCode::KeyX),
        ("y", KeyCode::KeyY),
        ("z", KeyCode::KeyZ),
    ];
    let known = LETTERS.iter().find(|(l, _)| c.eq_ignore_ascii_case(l));
    known.map(|(_, code)| *code)
}

/// What a key can do while a take of his whole body is on the bench: it is looked at and cut to
/// its length, and no row is set.
fn of_a_whole_take(code: KeyCode) -> bool {
    use KeyCode as K;
    matches!(
        code,
        K::ArrowLeft
            | K::ArrowRight
            | K::Space
            | K::Digit2
            | K::KeyW
            | K::KeyF
            | K::KeyS
            | K::KeyQ
            | K::KeyT
            | K::KeyH
            | K::KeyG
            | K::KeyC
            | K::KeyI
            | K::KeyO
            | K::Escape
    )
}

/// What the hands do.
impl Bench {
    /// Letters are being written into a number's field.
    fn writes(&self) -> bool {
        self.ui.typing_in().is_some()
    }

    /// The pointer is over the bodies and over nothing that takes a press.
    fn in_the_open(&self) -> bool {
        let at = self.input.cursor;
        let on = |s: &ui::Seen| s.id.is_some() && s.rect.contains(at);
        self.panel.list.is_none() && self.free.contains(at) && !self.ui.seen.iter().any(on)
    }

    /// The pointer is over the sheet of all the bodies, where a press picks one.
    fn on_a_sheet(&self) -> bool {
        let sheet = self.drawing.as_ref().is_some_and(|d| d.desk.sheet());
        sheet && self.panel.list.is_none() && self.free.contains(self.input.cursor)
    }

    /// A point of the body under the pointer is taken; whether there was one.
    fn takes_a_point(&mut self) -> bool {
        let (at, free) = (self.input.cursor, self.free);
        let Some(d) = &mut self.drawing else {
            return false;
        };
        let near = NEAR
            * f32::from(panel::scale_of((
                d.config.width as f32,
                d.config.height as f32,
            )));
        self.panel.list.is_none() && free.contains(at) && d.desk.grab(at, near)
    }

    fn press(&mut self, button: MouseButton) {
        if let Some(d) = &mut self.drawing {
            d.desk.goes_on();
        }
        match button {
            MouseButton::Left => {
                let twice = (self.last_press).is_some_and(|at| at.elapsed().as_secs_f32() < 0.35);
                self.left(twice);
            }
            MouseButton::Right if self.pulls == Pulls::Joint => {
                self.puts_back();
            }
            MouseButton::Right if self.in_the_open() || self.on_a_sheet() => {
                self.pulls = Pulls::Turns;
            }
            MouseButton::Middle if self.in_the_open() => self.pulls = Pulls::Shifts,
            _ => {}
        }
    }

    fn left(&mut self, twice: bool) {
        self.last_press = (!twice).then(Instant::now);
        self.input.pressed = true;
        self.input.down = true;
        self.input.double = twice;
        if self.takes_a_point() {
            self.pulls = Pulls::Joint;
            self.panel.leaves = true;
        } else if self.in_the_open() {
            self.pulls = Pulls::Turns;
            self.panel.leaves = true;
        }
    }

    /// The point in the hand goes back to where it was taken; whether there was one.
    fn puts_back(&mut self) -> bool {
        self.pulls = Pulls::Nothing;
        let desk = self.drawing.as_mut().map(|d| &mut d.desk);
        desk.is_some_and(Desk::put_point_back)
    }

    fn release(&mut self) {
        self.pulls = Pulls::Nothing;
        if let Some(d) = &mut self.drawing {
            d.desk.drop_point();
        }
        if self.input.pressed {
            // (A slider is set by a button that is down: the press has its frame first.)
            self.late = true;
        } else if self.input.down {
            (self.input.down, self.input.released) = (false, true);
        }
    }

    fn moved(&mut self, to: (f32, f32)) {
        let from = std::mem::replace(&mut self.input.cursor, to);
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        match self.pulls {
            Pulls::Turns => self.camera.drag(dx, dy),
            Pulls::Shifts => self.camera.pull(dx, dy, self.free.h),
            Pulls::Joint => {
                if let Some(d) = &mut self.drawing {
                    d.desk.pull((dx, dy), self.keys.shift, self.keys.ctrl);
                }
            }
            Pulls::Nothing => {}
        }
    }

    /// A key of the keyboard: a letter by what is written on it (where another layout has
    /// its Z in the place of the Y, it is still the Z), the rest by their place.
    fn key(&mut self, event: &KeyEvent) {
        let PhysicalKey::Code(place) = event.physical_key else {
            return;
        };
        let code = match event.logical_key.as_ref() {
            winit::keyboard::Key::Character(c) => letter(c).unwrap_or(place),
            _ => place,
        };
        match event.state {
            ElementState::Pressed => {
                let text = event.text.as_deref().unwrap_or("");
                self.down(code, event.repeat, text);
            }
            ElementState::Released => self.keys.up(code),
        }
    }

    /// A key goes down, a person's or a script's: the bench's, or the field's that is
    /// written in.
    fn down(&mut self, code: KeyCode, repeat: bool, text: &str) {
        if self
            .panel
            .listens(code, self.keys.shift, self.keys.ctrl, text, &mut self.input)
        {
            return;
        }
        let writes = self.writes();
        match (self.keys).down(code, repeat, writes, &mut self.panel.leaves) {
            For::Bench(press) => self.act(press),
            For::Field(key) => self.input.keys.push(key),
            For::Letters => self.input.text += text,
            For::Nobody => {}
        }
    }

    /// An editing key of a script's.
    fn toolkit(&mut self, key: Key) {
        let code = match key {
            Key::Left => KeyCode::ArrowLeft,
            Key::Right => KeyCode::ArrowRight,
            Key::Up => KeyCode::ArrowUp,
            Key::Down => KeyCode::ArrowDown,
            Key::PageUp => KeyCode::PageUp,
            Key::PageDown => KeyCode::PageDown,
            Key::Delete => KeyCode::Delete,
            Key::Enter => KeyCode::Enter,
            Key::Escape => KeyCode::Escape,
            Key::Tab => KeyCode::Tab,
            key if self.writes() || self.panel.list.is_some() => return self.input.keys.push(key),
            _ => return,
        };
        self.down(code, false, "");
    }

    /// What a key does on the bench.
    fn act(&mut self, press: Press) {
        // (With a point in the hand nothing else is done; Escape puts it back.)
        if self.pulls == Pulls::Joint {
            if press.code == KeyCode::Escape {
                self.puts_back();
            }
            return;
        }
        let Some(d) = &mut self.drawing else { return };
        let desk = &mut d.desk;
        let Press {
            code,
            repeat,
            shift,
            ctrl,
        } = press;
        let (one, by) = if shift { (-1, 10.0) } else { (1, 1.0) };
        if ctrl {
            if desk.alone() && matches!(code, KeyCode::KeyZ | KeyCode::KeyY) {
                return desk.say(
                    "Undo is of your tables, and a take of your whole body is on the bench: close \
                     the take first",
                    true,
                );
            }
            match code {
                KeyCode::KeyZ => desk.undo(shift),
                KeyCode::KeyY => desk.undo(true),
                KeyCode::KeyS if !repeat => desk.save(),
                KeyCode::KeyC if desk.poses() => desk.copy_pose(),
                KeyCode::KeyV if desk.poses() && !repeat => desk.paste_pose(),
                _ => {}
            }
            return;
        }
        if desk.alone() && !of_a_whole_take(code) {
            return desk.say(
                "That key sets a table's row, and a take of your whole body is on the bench: close \
                 the take first",
                true,
            );
        }
        match code {
            KeyCode::KeyO if desk.poses() && !repeat => {
                desk.posing.ghosts = Some(!desk.sees_keys_beside());
            }
            KeyCode::KeyM if desk.poses() && !repeat => desk.mirror_pose(),
            KeyCode::KeyI | KeyCode::KeyO => {
                let which = [Mark::Start, Mark::End][usize::from(code == KeyCode::KeyO)];
                if let Some(t) = desk.acted().map(|a| a.t) {
                    desk.mark(which, t);
                    desk.keep_marks();
                }
            }
            KeyCode::ArrowLeft if shift => desk.jump(-1),
            KeyCode::ArrowRight if shift => desk.jump(1),
            KeyCode::ArrowLeft => desk.step(-1),
            KeyCode::ArrowRight => desk.step(1),
            KeyCode::ArrowUp => desk.nudge(desk.param, by),
            KeyCode::ArrowDown => desk.nudge(desk.param, -by),
            KeyCode::PageUp => desk.next_param(-1),
            KeyCode::PageDown => desk.next_param(1),
            _ if repeat => {}
            KeyCode::Space => desk.play(),
            KeyCode::KeyN => desk.add(),
            KeyCode::Delete | KeyCode::Backspace => desk.remove(),
            KeyCode::Digit1 => desk.next_body(0, one),
            KeyCode::Digit2 => desk.next_body(1, one),
            KeyCode::Digit3 => desk.next_body(2, one),
            KeyCode::KeyW => desk.next_weapon(one),
            KeyCode::KeyR => desk.run_or_say(),
            KeyCode::KeyF => self.camera.take(View::Front),
            KeyCode::KeyS => self.camera.take(View::Side),
            KeyCode::KeyQ => self.camera.take(View::Quarter),
            KeyCode::KeyT => self.camera.take(View::Top),
            KeyCode::KeyH => self.camera.take(View::Hand),
            KeyCode::KeyG if desk.poses() => desk.sees_the_game(),
            KeyCode::KeyG => desk.compares(!desk.is_against()),
            KeyCode::KeyC if desk.film_size().is_some() => desk.turn_as_filmed(),
            KeyCode::Escape => (desk.said, desk.gives) = (Default::default(), None),
            _ => {}
        }
    }

    /// A script's hand (CLIENT.md 9): the same doors a person's go through.
    fn run_script(&mut self, event_loop: &ActiveEventLoop) {
        let Some(script) = &mut self.script else {
            return;
        };
        if !std::mem::take(&mut self.drawn_once) {
            return;
        }
        let window = self
            .drawing
            .as_ref()
            .map(|d| (d.config.width, d.config.height));
        let game = stage::Game {
            reads: self.frames,
            window: window.unwrap_or_default(),
            ..Default::default()
        };
        let events = match script.run(&self.ui, &game, Instant::now(), self.shot.is_some()) {
            Ok(events) => events,
            Err(e) => return self.fail(event_loop, e),
        };
        for event in events {
            match event {
                Event::Press { at, double } => {
                    self.moved(at);
                    self.left(double);
                }
                Event::Release => self.release(),
                Event::Move(at) => self.moved(at),
                Event::Text(text) => self.input.text += &text,
                Event::Key(key) => self.toolkit(key),
                Event::Say(text) => println!("ui-script: {text}"),
                Event::Look(turn, over) => (self.camera.turn, self.camera.over) = (turn, over),
                Event::Hold(stage::Held::Key(code), false)
                    if !matches!(code, KeyCode::ShiftLeft | KeyCode::ControlLeft) =>
                {
                    self.keys.up(code);
                }
                Event::Hold(stage::Held::Key(KeyCode::ShiftLeft), down) => self.keys.shift = down,
                Event::Hold(stage::Held::Key(KeyCode::ControlLeft), down) => self.keys.ctrl = down,
                Event::Hold(stage::Held::Key(code), true) => self.down(code, false, ""),
                Event::Shot(name) if self.opts.shots.is_some() => self.shot = Some(name),
                Event::Shot(_) | Event::Burst(..) => {
                    let why = "a picture needs --shots DIR, and the bench takes one at a time";
                    return self.fail(event_loop, why.into());
                }
                Event::Hold(..) | Event::Fixture(..) => {}
                Event::Quit => {
                    println!("ui-script: ok");
                    event_loop.exit();
                }
            }
        }
    }
}

/// The frame.
impl Bench {
    fn frame(&mut self, event_loop: &ActiveEventLoop) {
        self.run_script(event_loop);
        let least = Duration::from_secs_f32(1.0 / FRAMES);
        std::thread::sleep(least.saturating_sub(self.last.elapsed()));
        let now = Instant::now();
        let took = (now - self.last).as_secs_f32();
        let dt = took.min(0.1);
        self.last = now;
        let Some(d) = &mut self.drawing else { return };
        let pace = &mut self.paces[usize::from(d.desk.asks_the_build())];
        *pace = (pace.0 + 1, pace.1 + took * 1e3, pace.2.max(took * 1e3));
        let frame = match d.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame) => frame,
            wgpu::CurrentSurfaceTexture::Suboptimal(frame) => {
                d.gpu.queue.present(frame);
                return self.resized();
            }
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                return self.resized();
            }
            _ => return,
        };
        let size = (d.config.width as f32, d.config.height as f32);
        let scale = panel::scale_of(size);
        self.content.want_atlas(scale);
        if let Some(atlas) = self.content.take_atlas() {
            d.renderer.hud.set_atlas(&d.gpu, atlas);
        }
        d.desk.tick(dt);
        // The panel first: what it changes is in this very picture.
        let free = panel::free_of(size, f32::from(scale), d.desk.has_strip());
        self.free = panel::bodies_of(free, f32::from(scale), d.desk.film_size());
        d.renderer.hud.begin((d.config.width, d.config.height));
        self.input.time = self.began.elapsed().as_secs_f32();
        if self.free.contains(self.input.cursor) && self.panel.list.is_none() {
            self.camera.wheel(self.input.wheel);
        }
        d.desk
            .look_for_points(&self.camera, self.free, self.input.cursor, size);
        let mut input = std::mem::take(&mut self.input);
        let writes = self.writes() && self.panel.list.is_none() && !self.panel.finds();
        let Some(d) = &mut self.drawing else { return };
        if writes {
            Panel::letters(&mut input.text, &mut d.desk);
        }
        let mut ui = panel::begin(&mut d.renderer.hud, &mut self.ui, &input);
        self.panel.frame(
            &mut ui,
            &input,
            &mut d.desk,
            &mut self.camera,
            self.keys.compares,
        );
        ui.end();
        // (What was pressed to leave a field is done once the field's number is taken.)
        for press in self.keys.waited() {
            self.act(press);
        }
        let Some(d) = &mut self.drawing else { return };
        self.input = UiInput {
            cursor: input.cursor,
            last_cursor: input.cursor,
            down: input.down && !self.late,
            released: std::mem::take(&mut self.late),
            ..Default::default()
        };
        let free = panel::free_of(size, f32::from(scale), d.desk.has_strip());
        // (A take may have been opened or closed by this very frame. The game's own movement is
        // laid with it, before anything is drawn or framed.)
        let seen = d.desk.film();
        self.free = panel::bodies_of(free, f32::from(scale), d.desk.film_size());
        let solving = Instant::now();
        let drawn = d.desk.drawn(self.keys.compares);
        let took = solving.elapsed().as_secs_f32() * 1000.0;
        self.solved = (self.solved.0 + took, self.solved.1.max(took));
        d.desk.look(LOOK);
        self.camera.frames(&d.desk, self.free);
        let (vp, draws, floor) = match d.desk.sheet() {
            true => {
                let free = panel::sheet_of(free, f32::from(scale));
                let cells = super::sheet::cells(free, f32::from(scale), d.desk.bodies.len());
                let cells: Vec<ui::Rect> = cells.into_iter().map(|c| c.0).collect();
                let (camera, places) = self.camera.sheet(free, &cells);
                let draws = d.on_all(&mut self.content, &places);
                (camera.sees(size, free), draws, Vec::new())
            }
            false => {
                let before = self.camera.before_all(size, self.free);
                let draws = d.bodies(&mut self.content, &self.camera, &drawn, before);
                let floor = d.floor(&self.camera);
                (self.camera.sees(size, self.free), draws, floor)
            }
        };
        let view = frame.texture.create_view(&Default::default());
        d.renderer.render(&d.gpu, &view, vp, &floor, &draws);
        // (Under an open list there is no film: the list has the place.)
        let at = panel::film_of(free, f32::from(scale), d.desk.film_size());
        if let Some(at) = at.filter(|_| self.panel.list.is_none())
            && let Some((_, Ok(picture))) = seen
        {
            d.film.draw(&d.gpu, &view, &picture, at);
        }
        // (A picture is of a time line that has caught up with the numbers.)
        let grab = match &self.shot {
            Some(_) if d.desk.marks.settled() && d.desk.every.settled() => {
                Some(crate::shot::grab(&d.gpu, &frame.texture))
            }
            _ => None,
        };
        d.window.pre_present_notify();
        d.gpu.queue.present(frame);
        self.frames += 1;
        self.drawn_once = true;
        if let (Some(grab), Some(dir)) = (grab, &self.opts.shots)
            && let Some(name) = self.shot.take()
        {
            match grab.write(&d.gpu, &dir.join(format!("{name}.png"))) {
                Ok(()) => println!("ui-script: shot {name}"),
                Err(e) => self.fail(event_loop, format!("shot {name}: {e}")),
            }
        }
        let over =
            self.opts.seconds > 0.0 && self.began.elapsed().as_secs_f32() > self.opts.seconds;
        if over {
            event_loop.exit();
        }
    }
}

impl Drawing {
    /// Every body with what it holds, each at its place.
    fn on_all(&mut self, content: &mut Content, places: &[Mat4]) -> Vec<CharacterDraw> {
        let characters = &mut self.renderer.characters;
        let gpu = &self.gpu;
        let mut slot = |key: &str| content.prop(key, |m| Some(characters.add_model(gpu, m)));
        let right = slot(&self.desk.arms.right);
        let off = self.desk.arms.off.as_deref().and_then(&mut slot);
        let drawn = self.desk.drawn_on_all();
        let mut out = Vec::new();
        for ((world, body), d) in places.iter().zip(&self.desk.bodies).zip(&drawn) {
            let things = [right.map(|s| (s, d.right)), off.zip(d.off)];
            let things = things.into_iter().flatten();
            let things = things.map(|(slot, at)| (slot, Default::default(), Some(at)));
            for (slot, pose, attach) in std::iter::once((body.slot, d.pose, None)).chain(things) {
                out.push(CharacterDraw {
                    slot,
                    world: *world,
                    pose,
                    tint: [1.0; 3],
                    light: [1.15; 3],
                    glow: [0.0; 3],
                    attach,
                    hide: 0,
                    veil: Veil::NONE,
                    ground: Vec4::ZERO,
                });
            }
            let fx = &mut self.renderer.fx;
            let at = world.transform_point3(Vec3::Z * 0.15);
            fx.disc(at, Vec3::Z, 11.0, [0.0, 0.0, 0.0, 0.35]);
        }
        out
    }

    /// The bodies and what they hold, for the renderer.
    fn bodies(
        &mut self,
        content: &mut Content,
        camera: &Camera,
        drawn: &[Drawn; 3],
        before: Mat4,
    ) -> Vec<CharacterDraw> {
        let characters = &mut self.renderer.characters;
        let gpu = &self.gpu;
        let mut slot = |key: &str| content.prop(key, |m| Some(characters.add_model(gpu, m)));
        let right = slot(&self.desk.arms.right);
        let off = self.desk.arms.off.as_deref().and_then(&mut slot);
        let mut out = Vec::new();
        let shown = self.desk.shown();
        let alone = self.desk.single();
        // (The body itself is before the keys beside it, wherever they are: they are seen round it.)
        let ghosts = self.desk.ghosts();
        let companion = self.desk.companion();
        let nearer = match ghosts.iter().chain([&companion]).any(Option::is_some) {
            true => before,
            false => Mat4::IDENTITY,
        };
        let all = camera.stands(drawn).into_iter().zip(shown).zip(drawn);
        for (_, ((world, body), d)) in all.enumerate().filter(|(i, _)| !alone || *i == 1) {
            let draw = |slot: usize, pose, attach: Option<Mat4>| CharacterDraw {
                slot,
                world: nearer * world,
                pose,
                tint: [1.0; 3],
                light: [1.15; 3],
                glow: [0.0; 3],
                attach,
                hide: 0,
                veil: Veil::NONE,
                ground: Vec4::ZERO,
            };
            out.push(draw(body.slot, d.pose, None));
            for (slot, at) in [(right, Some(d.right)), (off, d.off)] {
                if let (Some(slot), Some(at)) = (slot, at) {
                    out.push(draw(slot, Default::default(), Some(at)));
                }
            }
        }
        // (The keys on either side of the cursor, dim: the one before blue, the one after amber.)
        let (body, there) = (shown[1], camera.stands(drawn)[1]);
        let mut all: Vec<_> = (ghosts.into_iter().zip(GHOSTS))
            .filter_map(|(ghost, tint)| Some((ghost?, tint, there, DIM)))
            .collect();
        // (And who is seen with it: dim in its place, or whole at its left.)
        if let Some(d) = companion {
            all.push(match self.desk.stands_beside() {
                true => {
                    let at = camera.stands(&[d.clone(), drawn[1].clone(), drawn[2].clone()])[0];
                    (d, [1.0; 3], at, 1.0)
                }
                false => (d, FILMED, there, FILMED_DIM),
            });
        }
        for (d, tint, world, share) in all {
            let thing = |slot: usize, at: Mat4| (slot, Default::default(), Some(at));
            let things = [
                right.map(|slot| thing(slot, d.right)),
                off.zip(d.off).map(|(slot, at)| thing(slot, at)),
            ];
            let all = [Some((body.slot, d.pose, None))].into_iter().chain(things);
            out.extend(all.flatten().map(|(slot, pose, attach)| CharacterDraw {
                slot,
                world,
                pose,
                tint,
                light: if share < 1.0 { [1.0; 3] } else { [1.15; 3] },
                glow: [0.0; 3],
                attach,
                hide: 0,
                veil: Veil {
                    drawn: share,
                    near: 0.0,
                },
                ground: Vec4::ZERO,
            }));
        }
        out
    }

    /// The bare floor: a slab, and under each body its shadow and a line the way it faces.
    fn floor(&mut self, camera: &Camera) -> Vec<EntityDraw> {
        if camera.hands {
            return Vec::new();
        }
        let (sin, cos) = camera.turn.to_radians().sin_cos();
        let ahead = Vec3::new(cos, sin, 0.0);
        let alone = self.desk.single();
        for i in [-1.0, 0.0, 1.0].into_iter().filter(|i| !alone || *i == 0.0) {
            let at = camera.place(i) + Vec3::Z * 0.15;
            let fx = &mut self.renderer.fx;
            fx.disc(at, Vec3::Z, 11.0, [0.0, 0.0, 0.0, 0.35]);
            fx.line(
                at + ahead * 12.0,
                at + ahead * 26.0,
                1.0,
                [0.8, 0.8, 0.7, 0.8],
            );
        }
        vec![EntityDraw {
            mins: Vec3::new(-60.0, -120.0, -2.0),
            maxs: Vec3::new(60.0, 120.0, 0.0),
            color: [0.13, 0.13, 0.14, 1.0],
        }]
    }
}

impl ApplicationHandler for Bench {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.drawing.is_some() {
            return;
        }
        match self.open(event_loop) {
            Ok(drawing) => {
                log::info!("the pose bench on {}", self.grips.display());
                self.drawing = Some(drawing);
            }
            Err(e) => self.fail(event_loop, e.to_string()),
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => self.close(event_loop),
            WindowEvent::Resized(_) => self.resized(),
            WindowEvent::Focused(false) => {
                self.release();
                self.keys.let_go();
            }
            WindowEvent::ModifiersChanged(held) => {
                self.keys.shift = held.state().shift_key();
                self.keys.ctrl = held.state().control_key();
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.moved((position.x as f32, position.y as f32));
            }
            WindowEvent::MouseWheel { delta, .. } => {
                self.input.wheel += match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 / 40.0,
                };
            }
            WindowEvent::MouseInput { state, button, .. } => match state {
                ElementState::Pressed => self.press(button),
                ElementState::Released => self.release(),
            },
            WindowEvent::KeyboardInput { event, .. } => self.key(&event),
            WindowEvent::RedrawRequested => self.frame(event_loop),
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _: &ActiveEventLoop) {
        if let Some(d) = &self.drawing {
            d.window.request_redraw();
        }
    }
}
