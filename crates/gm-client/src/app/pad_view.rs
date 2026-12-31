//! The game pad in the app (MODES.md 18, CLIENT.md 3 and 6): read once a frame, before the
//! look; in the game its controls hold the actions the map gives them, the same the keys
//! and the mouse hold, and its sticks walk and turn the view; on a screen it moves the focus
//! and a pointer of its own, and Cross clicks. A run with no pad does none of it.

use super::*;
use crate::pad::{Act, Control, Frame, Hands, Pad, TextAsk, Tuning, Typing};

/// The pointer a pad moves on a screen crosses the frame's height in this long at the
/// whole push (it goes slower at a smaller one: `pad::curved`).
const POINTER_HEIGHTS_PER_S: f32 = 1.1;
/// The right stick scrolls a screen this many of the wheel's notches a second.
const SCROLL_NOTCHES_PER_S: f32 = 12.0;
/// The Classic camera's distance at R1 and the right stick, units a second.
const ZOOM_UNITS_PER_S: f32 = 240.0;

/// The pad's part of the app.
pub(super) struct PadView {
    pub(super) pad: Pad,
    pub(super) hands: Hands,
    /// What answers a text field that wants input (CLIENT.md 3): the keyboard on the desktop,
    /// the keyboard on the screen on the PS4.
    typing: Box<dyn Typing>,
    /// The field that was told it has the keyboard, by its id (`"chat"` for the chat line).
    asked: Option<String>,
    /// The pad drew its pointer last frame (and the system's is hidden).
    pub(super) pointer: bool,
}

impl PadView {
    /// The machine's pads are read by a run somebody plays, and by one that asks for them
    /// (`--pad`); a benchmark, a script and a gate read none of them (a pad left on the
    /// desk would play in a gate's run). A UI script may plug in one of its own.
    pub(super) fn new(opts: &Options) -> PadView {
        let pad = match reads_the_machine_s(opts) {
            true => Pad::new(crate::pad::machine()),
            false => Pad::none(),
        };
        PadView {
            pad,
            hands: Hands::default(),
            typing: crate::pad::typing(),
            asked: None,
            pointer: false,
        }
    }
}

/// Whether a run reads the machine's pads: one somebody plays, or one started with `--pad`.
fn reads_the_machine_s(opts: &Options) -> bool {
    let played = !opts.headless
        && opts.bench_frames.is_none()
        && opts.seconds == 0.0
        && opts.script.is_none()
        && opts.replay.is_none()
        && opts.ui_script.is_none();
    played || opts.pad
}

impl App {
    /// How the player wants the sticks (CLIENT.md 8).
    fn pad_tuning(&self) -> Tuning {
        Tuning {
            dead_zone: f32::from(self.settings.pad_dead_zone.min(40)) / 100.0,
            look: self.settings.pad_look,
            invert: self.settings.pad_invert,
        }
    }

    /// The pad's frame: read, and done. Before the look, so that a stick turns the view in
    /// the frame it was pushed in.
    pub(super) fn pad_frame(&mut self, frame_dt: f32, up: bool, bench: bool) {
        self.pad_typing();
        let tuning = self.pad_tuning();
        let f = self.pad.pad.poll(&tuning);
        if f.changed {
            match f.connected {
                true => log::info!("pad: {} plugged in", self.pad.pad.name()),
                false => log::info!("pad: pulled out"),
            }
        }
        if (!f.connected && !f.changed) || bench {
            return;
        }
        if self.capturing() {
            self.input.pad.stick = None;
            let acts = self.pad.hands.screens(&f, frame_dt);
            self.pad_screens(&f, frame_dt, acts);
        } else {
            self.pad_play(&f, frame_dt, up, &tuning);
        }
        // The pad's pointer stands in for the system's while it moves one on a screen.
        if f.touched() || (self.pad.pointer && !self.capturing()) {
            self.pad_hides_the_mouse(f.touched());
        }
    }

    /// The game: the actions of the controls pressed and let go, the walk of the left
    /// stick, the turn of the right one.
    fn pad_play(&mut self, f: &Frame, dt: f32, up: bool, tuning: &Tuning) {
        let acts = self.pad.hands.play(f, self.style());
        for act in acts {
            match act {
                Act::Action(action, down) => self.pad_action(action, down),
                Act::Click(false) if self.screens.ui_input.down => self.ui_release(),
                _ => {}
            }
        }
        // Up on the stick is forward (it reports y down).
        self.input.pad.stick = (f.left != (0.0, 0.0)).then_some((-f.left.1, f.left.0));
        let (right, down) = f.right;
        let held = self.view.lock.on.is_some();
        if up || held || (right, down) == (0.0, 0.0) {
            return;
        }
        let rate = crate::pad::look_rate(tuning.look);
        let turn = rate * dt / self.view.zoom.max(1.0);
        let tilt = if tuning.invert { -turn } else { turn };
        // R1 and the right stick: the Classic camera nearer and farther (the wheel's).
        let zooms = self.rpg_mode() && f.holds(crate::pad::SECOND);
        if zooms {
            self.screens.lessons.looked();
            self.rpg.dist = (self.rpg.dist + down * ZOOM_UNITS_PER_S * dt)
                .clamp(crate::rpg::DIST_MIN, crate::rpg::DIST_MAX);
            return;
        }
        self.sim.yaw -= right * turn;
        let (low, high) = if self.rpg_mode() {
            (crate::rpg::PITCH_MIN, crate::rpg::PITCH_MAX)
        } else {
            (-89.0, 89.0)
        };
        self.sim.pitch = (self.sim.pitch + down * tilt).clamp(low, high);
        self.screens
            .lessons
            .turned((right.abs() + down.abs()) * turn.abs());
        if down != 0.0 {
            self.view.tilt_to = None;
        }
    }

    /// An action of the game put down or let go by the pad, as its key would: what opens a
    /// screen opens it, the lock and the scope switch, a cell not earned yet says where it
    /// is, the rest is held for the next tick to read (`Input::holds`, `pressed`).
    fn pad_action(&mut self, action: keys::Action, down: bool) {
        if !down {
            self.input.pad.held.remove(&action);
            return;
        }
        // While a scene is watched the jump leaves it, as Space does (docs/SCENES.md 5).
        if action == keys::Action::Jump && self.screens.moments.watching() {
            self.scene_leave();
        }
        if let Some(key) = keys::screen_key(action) {
            self.ui_key(key);
            return;
        }
        match action {
            keys::Action::Lock => self.lock_toggle(),
            keys::Action::Scope if self.gun_scope() > 1 => {
                self.input.scoped = !self.input.scoped;
            }
            keys::Action::Viewport if self.online.is_none() => {
                self.view.viewport = match self.view.viewport {
                    Viewport::First => Viewport::Third,
                    Viewport::Third => Viewport::First,
                };
                log::info!("viewport: {:?}", self.view.viewport);
            }
            _ => {}
        }
        if self.locked_actions(&[action]) {
            return;
        }
        self.input.pad.held.insert(action);
        self.input.pad.pressed.insert(action);
    }

    /// A screen: the keys its controls press, the click, the pointer by the left stick, the
    /// scroll by the right one.
    fn pad_screens(&mut self, f: &Frame, dt: f32, acts: Vec<Act>) {
        for act in acts {
            match act {
                Act::Key(key) => {
                    // An arrow no widget takes moves the focus that way (`UiInput::roam`).
                    if matches!(key, Key::Up | Key::Down | Key::Left | Key::Right) {
                        self.screens.ui_input.roam = true;
                    }
                    self.ui_key(key);
                }
                Act::Click(true) => self.press_on_screen(),
                Act::Click(false) => {
                    if self.screens.ui_input.down {
                        self.ui_release();
                    }
                }
                Act::Action(..) => {}
            }
        }
        let (w, h) = self.active.as_ref().map_or((1280.0, 720.0), |a| {
            (a.config.width as f32, a.config.height as f32)
        });
        if f.left != (0.0, 0.0) {
            let speed = POINTER_HEIGHTS_PER_S * h * dt;
            let (x, y) = self.pointer.cursor;
            let curved = crate::pad::curved(f.left);
            self.pointer.cursor = (
                (x + curved.0 * speed).clamp(0.0, w - 1.0),
                (y + curved.1 * speed).clamp(0.0, h - 1.0),
            );
        }
        if f.right.1 != 0.0 {
            self.screens.ui_input.wheel -= f.right.1 * SCROLL_NOTCHES_PER_S * dt;
        }
    }

    /// The system's pointer is hidden while the pad moves one of its own on a screen (two
    /// pointers would be one too many), and shown again for the mouse.
    pub(super) fn pad_hides_the_mouse(&mut self, hide: bool) {
        let drawn = hide && self.pad.hands.pointing && self.capturing();
        if drawn == self.pad.pointer {
            return;
        }
        self.pad.pointer = drawn;
        if let Some(a) = &self.active
            && !self.pointer.grabbed
        {
            a.window.set_cursor_visible(!drawn);
        }
    }

    /// The keyboard or the mouse was used: the words name its keys again, and the pad's
    /// pointer gives way to the system's.
    pub(super) fn hands_on_keys(&mut self) {
        self.pad.pad.last = false;
        self.pad.hands.pointing = false;
        self.pad_hides_the_mouse(false);
    }

    /// The hook of typing (CLIENT.md 3): told when a text field takes the keyboard and when
    /// none has it; what it hands back takes the field's text.
    fn pad_typing(&mut self) {
        let field = match self.screens.chat.open {
            true => Some(("chat".to_string(), String::new(), false)),
            false => self.screens.ui.typing_field(),
        };
        let id = field.as_ref().map(|(id, _, _)| id.clone());
        if id != self.pad.asked {
            match &field {
                Some((id, label, secret)) => {
                    let text = match secret {
                        true => String::new(),
                        false => self.screens.ui.field_text(id).unwrap_or_default(),
                    };
                    self.pad.typing.wants(&TextAsk {
                        id: id.clone(),
                        label: label.clone(),
                        text,
                        secret: *secret,
                        pad: self.pad.pad.named(),
                    });
                }
                None => self.pad.typing.done(),
            }
            self.pad.asked = id;
        }
        if field.is_some()
            && let Some(text) = self.pad.typing.typed()
        {
            self.ui_key(Key::PickAll);
            self.ui_text(&text);
        }
    }

    /// The pad's pointer over the screens, where it moves one (a pointer is the system's
    /// elsewhere; the PS4 has none, and draws this one).
    pub(super) fn pad_pointer<C: ui::Canvas>(&self, ui: &mut Ui<'_, C>) {
        // (On the PS4 a USB mouse moves the same pointer: there is no system's to show.)
        #[cfg(target_vendor = "sony")]
        let drawn = self.pad.pointer || (self.pointer.mouse_drawn && self.capturing());
        #[cfg(not(target_vendor = "sony"))]
        let drawn = self.pad.pointer;
        if !drawn {
            return;
        }
        let s = ui.scale;
        let (x, y) = self.pointer.cursor;
        // An arrow of rows, each a dot longer, its tip at the pointer, inked over a darker
        // edge so that it reads on wood and on the world alike.
        const ROWS: [(f32, f32); 11] = [
            (0.0, 1.0),
            (0.0, 2.0),
            (0.0, 3.0),
            (0.0, 4.0),
            (0.0, 5.0),
            (0.0, 6.0),
            (0.0, 7.0),
            (0.0, 4.0),
            (2.0, 2.0),
            (3.0, 2.0),
            (4.0, 2.0),
        ];
        ui.canvas.layer(ui::LAYER_OVER);
        for (i, (from, long)) in ROWS.iter().enumerate() {
            let y = y + i as f32 * s;
            ui.canvas.rect(
                x + (from - 1.0) * s,
                y - s,
                (long + 2.0) * s,
                3.0 * s,
                ui::EDGE,
            );
        }
        for (i, (from, long)) in ROWS.iter().enumerate() {
            let y = y + i as f32 * s;
            ui.canvas
                .rect(x + from * s, y, long * s, s, [0.96, 0.92, 0.82, 1.0]);
        }
        ui.canvas.layer(ui::LAYER_INK);
    }

    /// The pad's part of the menu (the Controls page's lines and its settings).
    pub(super) fn pad_offer(&self) -> Option<bool> {
        self.pad.pad.connected().then(|| self.pad.pad.named())
    }

    /// A script's pad (CLIENT.md 9.1): plugged in or pulled out, a button down or up, a
    /// stick or a trigger moved. It stands in for the machine's from `pad plug` on.
    pub(super) fn script_pad(&mut self, what: crate::script::stage::PadLine) {
        use crate::script::stage::PadLine;
        let pad = self.pad.pad.scripted.get_or_insert_with(Default::default);
        let s = &mut pad.state;
        match what {
            PadLine::Plug(on) => {
                *s = crate::pad::State {
                    connected: on,
                    ..Default::default()
                };
            }
            PadLine::Button(c, down) => s.set(c, down),
            PadLine::Stick(Control::RightStick, at) => s.right = at,
            PadLine::Stick(_, at) => s.left = at,
            PadLine::Trigger(Control::L2, v) => s.l2 = v,
            PadLine::Trigger(_, v) => s.r2 = v,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame_of(input: &mut Input, dodge: Option<u8>) -> SimInput {
        input.sim_input(0.0, 0.0, 0.0, dodge, false, None)
    }

    /// MODES.md 18: what a pad holds is the game's input beside what the keys hold, and the
    /// frame for the zone is the one a key would have made: the keyboard and the pad used
    /// together and in turn, neither letting go of the other's; a pad's press read once.
    #[test]
    fn the_pad_and_the_keys_make_one_input() {
        use keys::Action as A;
        let mut input = Input::default();
        input.pad.held.insert(A::Attack);
        input.keys.insert(KeyCode::KeyW);
        let f = frame_of(&mut input, None);
        assert!(f.buttons & buttons::PRIMARY != 0, "the pad's R2 strikes");
        assert_eq!((f.forward, f.side), (1.0, 0.0), "the key walks");
        // The pad's stick where no key walks; a key over it where one does.
        input.keys.clear();
        input.pad.stick = Some((0.5, -0.25));
        let f = frame_of(&mut input, None);
        assert_eq!(
            (f.forward, f.side),
            (0.5, -0.25),
            "half the push, half the walk"
        );
        input.keys.insert(KeyCode::KeyS);
        assert_eq!(frame_of(&mut input, None).forward, -1.0);
        input.keys.clear();
        // A skill's press is one press: the next frame has none.
        input.pad.pressed.insert(A::Skill(2));
        assert_eq!(frame_of(&mut input, None).ability, 2);
        assert_eq!(frame_of(&mut input, None).ability, 0);
        // Space and Cross hold the jump each: the pad letting go keeps the key's.
        input.keys.insert(KeyCode::Space);
        input.pad.held.insert(A::Jump);
        assert!(frame_of(&mut input, None).buttons & buttons::JUMP != 0);
        input.pad.held.remove(&A::Jump);
        assert!(
            frame_of(&mut input, None).buttons & buttons::JUMP != 0,
            "the key's"
        );
        input.keys.clear();
        // Cross in the action style is Space there: with the dash ready, a dodge.
        input.pad.held.extend([A::Jump, A::Dodge]);
        input.pad.pressed.extend([A::Jump, A::Dodge]);
        let f = frame_of(&mut input, Some(3));
        assert_eq!(f.ability, 3);
        assert_eq!(f.buttons & buttons::JUMP, 0);
        // The guard and the crouch held by the pad.
        input.pad.held.clear();
        input.pad.held.extend([A::Guard, A::Crouch]);
        let f = frame_of(&mut input, None);
        assert!(f.buttons & buttons::GUARD != 0 && f.buttons & buttons::CROUCH != 0);
        // A screen came up: everything is let go, the pad's too.
        input.let_go();
        let f = frame_of(&mut input, None);
        assert_eq!((f.buttons, f.forward), (0, 0.0));
        assert!(input.pad.held.is_empty() && input.pad.stick.is_none());
    }

    /// Only a run somebody plays reads the machine's pads (MODES.md 18): a benchmark, a UI
    /// script or a scripted walk reads none, unless it asks with `--pad`.
    #[test]
    fn a_run_nobody_plays_reads_no_pad_of_the_machine_s() {
        assert!(reads_the_machine_s(&Options::default()), "a person's run");
        let offline = Options {
            offline: true,
            ..Options::default()
        };
        assert!(reads_the_machine_s(&offline), "a person's walk");
        for nobody in [
            Options {
                ui_script: Some("quit".into()),
                ..Options::default()
            },
            Options {
                bench_frames: Some(10),
                ..Options::default()
            },
            Options {
                seconds: 5.0,
                ..Options::default()
            },
            Options {
                script: Some("fight".into()),
                ..Options::default()
            },
        ] {
            assert!(!reads_the_machine_s(&nobody));
            let asked = Options {
                pad: true,
                ..nobody
            };
            assert!(reads_the_machine_s(&asked), "--pad");
        }
    }
}
