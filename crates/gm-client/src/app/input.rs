use super::*;
use gm_core::sim::ItemRefusal;
use gm_words::W;

pub(super) struct Input {
    pub(super) keys: HashSet<KeyCode>,
    /// Keys pressed since the last simulation tick (consumed by the next tick).
    pub(super) just_pressed: HashSet<KeyCode>,
    pub(super) use_asked: Option<u8>,
    pub(super) mouse: HashSet<MouseButton>,
    pub(super) mouse_dx: f32,
    pub(super) mouse_dy: f32,
    /// A finger's stick (MODES.md 5.6): forward and side, while one holds it; the keys
    /// are taken first.
    pub(super) stick: Option<(f32, f32)>,
    /// The gun mode (MODES.md 3.7): the weapon in hand (0 the gun, 1 the pistol, 2 the
    /// knife) and whether the scope is up (the secondary button toggles it).
    pub(super) held: u8,
    pub(super) scoped: bool,
    /// The keyboard is a browser's (`keys::Platform::Browser`: there Shift crouches and
    /// Ctrl does Shift's part, WEB.md 3.4); a field so that a test can hold a browser's
    /// keys natively.
    pub(super) shift_crouches: bool,
    /// What a pad holds of the game (MODES.md 18): its actions, beside the keys.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) pad: PadHeld,
}

/// A pad's part of the game's input: the actions its controls hold (by the action map, not
/// by a key standing in for them), those pressed since the last tick, and its left stick.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Debug, Default)]
pub(super) struct PadHeld {
    pub(super) held: HashSet<keys::Action>,
    pub(super) pressed: HashSet<keys::Action>,
    /// The left stick, forward and side, while it is off rest (`pad::shaped`).
    pub(super) stick: Option<(f32, f32)>,
}

impl Default for Input {
    fn default() -> Self {
        Self {
            keys: HashSet::new(),
            just_pressed: HashSet::new(),
            use_asked: None,
            mouse: HashSet::new(),
            mouse_dx: 0.0,
            mouse_dy: 0.0,
            stick: None,
            held: 0,
            scoped: false,
            shift_crouches: matches!(Platform::HERE, Platform::Browser),
            #[cfg(not(target_arch = "wasm32"))]
            pad: PadHeld::default(),
        }
    }
}

impl Input {
    /// The keyboard whose rows of the action map (`keys.rs`) these keys are read by.
    pub(super) fn platform(&self) -> Platform {
        if self.shift_crouches {
            Platform::Browser
        } else {
            Platform::Native
        }
    }

    /// How many of the keys and mouse buttons of `action` are held, a pad's hold of it
    /// counted as one more.
    fn count(&self, style: Style, action: keys::Action) -> usize {
        let keys = keys::inputs(action, style, self.platform())
            .filter(|input| match input {
                keys::Input::Key(code) => self.keys.contains(code),
                keys::Input::Mouse(button) => self.mouse.contains(button),
                _ => false,
            })
            .count();
        #[cfg(not(target_arch = "wasm32"))]
        let keys = keys + usize::from(self.pad.held.contains(&action));
        keys
    }

    /// Whether a key or a mouse button of `action` is held, or a pad holds it.
    pub(super) fn holds(&self, style: Style, action: keys::Action) -> bool {
        self.count(style, action) > 0
    }

    /// Whether a key of `action` was pressed since the last tick, or a pad's control.
    pub(super) fn pressed(&self, style: Style, action: keys::Action) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        if self.pad.pressed.contains(&action) {
            return true;
        }
        keys::inputs(action, style, self.platform()).any(
            |input| matches!(input, keys::Input::Key(code) if self.just_pressed.contains(&code)),
        )
    }

    /// As `pressed`, and the press is taken: the next asking does not see it.
    pub(super) fn take(&mut self, style: Style, action: keys::Action) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        let mut any = self.pad.pressed.remove(&action);
        #[cfg(target_arch = "wasm32")]
        let mut any = false;
        for input in keys::inputs(action, style, self.platform()) {
            if let keys::Input::Key(code) = input {
                any |= self.just_pressed.remove(&code);
            }
        }
        any
    }

    /// The presses since the last tick are read (a step of the game took them).
    pub(super) fn presses_read(&mut self) {
        self.just_pressed.clear();
        #[cfg(not(target_arch = "wasm32"))]
        self.pad.pressed.clear();
    }

    pub(super) fn let_go(&mut self) {
        self.keys.clear();
        self.just_pressed.clear();
        self.mouse.clear();
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.pad = PadHeld::default();
        }
    }

    /// The arrows as a turn of the view, right and down positive: what the keyboard alone
    /// turns with (`Settings::keyboard_only`, MODES.md 13.1).
    pub(super) fn arrows(&self) -> (f32, f32) {
        let held = |code: KeyCode| f32::from(u8::from(self.keys.contains(&code)));
        (
            held(KeyCode::ArrowRight) - held(KeyCode::ArrowLeft),
            held(KeyCode::ArrowDown) - held(KeyCode::ArrowUp),
        )
    }

    /// Forward and side. The walk's keys are every style's (the letters and the arrows:
    /// one of each held together count twice, as they always did); a finger's stick, then
    /// a pad's, where no key walks.
    pub(super) fn axes(&self) -> (f32, f32) {
        use keys::Action::{Back, Forward, Left, Right};
        let n = |action| self.count(Style::default(), action) as f32;
        let keys = (n(Forward) - n(Back), n(Right) - n(Left));
        #[cfg(not(target_arch = "wasm32"))]
        let stick = self.stick.or(self.pad.stick);
        #[cfg(target_arch = "wasm32")]
        let stick = self.stick;
        match stick {
            Some(stick) if keys == (0.0, 0.0) => stick,
            _ => keys,
        }
    }

    pub(super) fn move_input(&self, yaw: f32) -> MoveInput {
        let (forward, side) = self.axes();
        MoveInput {
            yaw,
            forward,
            side,
            jump: self.holds(Style::default(), keys::Action::Jump),
        }
    }

    /// The frame's input, the keys read through the action map (`keys.rs`, MODES.md 13)
    /// for the style: the FPS one with `gun`, the RPG one with `rpg` (its frame, which
    /// brings the walk and the target-actions, MODES.md 5.5), else the action one.
    /// `yaw` is the aim; `walk` the yaw the keys walk along, the camera's (the action mode
    /// re-aims the frame through the crosshair, MODES.md 4.1). `dodge` is the active slot
    /// (1-based) the dodge's key plays instead of a jump (MODES.md 4.6): the kit's dash,
    /// while it is ready. In the FPS style (MODES.md 3.7) the weapons' keys take the gun,
    /// the pistol and the knife in hand and the scope stays up while toggled.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn sim_input(
        &mut self,
        yaw: f32,
        walk: f32,
        pitch: f32,
        dodge: Option<u8>,
        gun: bool,
        rpg: Option<crate::rpg::RpgFrame>,
    ) -> SimInput {
        use keys::Action;
        let style = match (rpg.is_some(), gun) {
            (true, _) => Style::Rpg,
            (false, true) => Style::Fps,
            (false, false) => Style::Action,
        };
        // The item bar's keys (LOOK.md 3.2, MODES.md 11.3) use a cell in every style.
        let asked = self.use_asked.take();
        let use_slot = (1..=gm_core::sim::BAR_CELLS as u8)
            .find(|n| self.pressed(style, Action::Item(*n)))
            .or(asked)
            .unwrap_or(0);
        let mut b = if use_slot > 0 { buttons::USE } else { 0 };
        // What is held in every style that binds it: the crouch (MODES.md 12), the sit
        // (SKILLS.md 2), the guard (the FPS style has none).
        let crouch = self.holds(style, Action::Crouch);
        for (action, bit) in [
            (Action::Crouch, buttons::CROUCH),
            (Action::Sit, buttons::SIT),
            (Action::Guard, buttons::GUARD),
        ] {
            if self.holds(style, action) {
                b |= bit;
            }
        }
        // A crouching body jumps rather than dodging (MODES.md 12): the crouch's key then
        // the jump's is the action mode's crouch-jump, the dash ready or not.
        let dodge = dodge.filter(|_| !crouch && style == Style::Action);
        if self.holds(style, Action::Jump) && dodge.is_none() {
            b |= buttons::JUMP;
        }
        if let Some(r) = rpg {
            self.presses_read();
            // What a fight's blow held up (MODES.md 5.3): an item's key is used after it,
            // and the guard comes up after it.
            let use_slot = if use_slot > 0 { use_slot } else { r.use_slot };
            if use_slot > 0 {
                b |= buttons::USE;
            }
            if r.guard_waits {
                b &= !buttons::GUARD;
            }
            return SimInput {
                buttons: b | r.buttons,
                yaw,
                pitch,
                forward: r.forward,
                side: r.side,
                ability: r.ability,
                held: 0,
                target: r.target,
                use_slot,
            };
        }
        let (mut forward, mut side) = self.axes();
        let dodged = dodge.is_some() && self.pressed(style, Action::Dodge);
        if self.pressed(style, Action::Reload) {
            b |= buttons::RELOAD;
        }
        for (action, bit) in [
            (Action::Attack, buttons::PRIMARY),
            (Action::Second, buttons::SECONDARY),
            (Action::QuickSkill, buttons::ABILITY1),
        ] {
            if self.holds(style, action) {
                b |= bit;
            }
        }
        // A weapon taken in hand drops the scope.
        for n in 1..=3 {
            if self.pressed(style, Action::Weapon(n)) {
                self.held = n - 1;
                self.scoped = false;
            }
        }
        let mut ability = (1..=4)
            .find(|n| self.pressed(style, Action::Skill(*n)))
            .unwrap_or(0);
        if self.holds(style, Action::Walk) {
            forward *= 0.5;
            side *= 0.5;
        }
        if gun && self.scoped {
            b |= buttons::SCOPE;
        }
        if dodged && let Some(d) = dodge {
            ability = d;
        }
        // The keys walk along the camera, the frame's yaw being the aim: re-aimed through
        // the crosshair it bends toward a near wall (24 u to the right of the body where
        // the camera's ray meets it), and a walk straight at a crawl hole went into the
        // wall beside it (MODES.md 12). The axes are turned by the difference.
        let (sin, cos) = (walk - yaw).to_radians().sin_cos();
        let (forward, side) = (forward * cos + side * sin, side * cos - forward * sin);
        self.presses_read();
        SimInput {
            buttons: b,
            yaw,
            pitch,
            forward,
            side,
            ability,
            use_slot,
            held: if gun { self.held } else { 0 },
            target: 0,
        }
    }
}

/// How long the report says why a press of an item key used nothing (MODES.md 11.3).
pub(super) const KIT_NOTE_SECS: f32 = 1.0;

/// A press of an item's key that used nothing (MODES.md 11.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct NotUsed {
    pub(super) at: Instant,
    pub(super) why: Why,
    /// The template set on that key, if one is.
    pub(super) stack: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Why {
    Dead,
    FullHealth,
    Body(ItemRefusal),
}

impl Why {
    pub(super) fn of(
        m: &gm_core::sim::Mover,
        alive: bool,
        full: bool,
        cell: usize,
        now: u32,
    ) -> Option<Self> {
        if !alive {
            return Some(Why::Dead);
        }
        let staggered = m.statuses.staggered() || m.statuses.downed();
        gm_core::sim::item_refusal(m, cell, now, staggered)
            .map(Why::Body)
            .or(full.then_some(Why::FullHealth))
    }
}

impl NotUsed {
    /// For the log and the report.
    pub(super) fn word(&self) -> &'static str {
        match self.why {
            Why::Dead => "dead",
            Why::FullHealth => "at full health",
            Why::Body(why) => why.word(),
        }
    }

    /// For the player: what is in the way, and when to press again (WORDS.md 3.7).
    pub(super) fn said(&self) -> String {
        gm_words::w(match (self.why, &self.stack) {
            (Why::Dead, _) => W::UiMeDead,
            (Why::FullHealth, _) => W::SaidItemFullHealthText,
            (Why::Body(ItemRefusal::Empty), Some(stack)) => {
                let item = crate::words::item_name(stack);
                return gm_words::say(W::SaidItemNoneText, &[("item", (&item).into())]);
            }
            (Why::Body(ItemRefusal::Empty), None) => W::SaidItemNoStackText,
            (Why::Body(ItemRefusal::InTheAir), _) => W::SaidItemAirText,
            (Why::Body(ItemRefusal::Moving), _) => W::SaidItemMovingText,
            (Why::Body(ItemRefusal::Reloading), _) => W::SaidItemReloadingText,
            (Why::Body(ItemRefusal::Using), _) => W::SaidItemUsingText,
            (Why::Body(ItemRefusal::Staggered), _) => W::SaidItemStaggeredText,
        })
        .to_string()
    }
}

/// The item cells' names in the bag (LOOK.md 3.2): the caps of the action map's keys for
/// them (`keys::Action::Item`), which a test holds them to.
pub(crate) const BAR_KEYS: [&str; gm_core::sim::BAR_CELLS] = ["F", "8", "9", "0"];

/// The item cells' keys as they were before the action map, for the tests that pin them.
#[cfg(test)]
pub(super) const BAR_KEY_CODES: [KeyCode; gm_core::sim::BAR_CELLS] = [
    KeyCode::KeyF,
    KeyCode::Digit8,
    KeyCode::Digit9,
    KeyCode::Digit0,
];

/// The key the screens act on (CLIENT.md 6) that a physical key is. These are the
/// toolkit's own (a field's editing keys, the focus, Enter and Escape of a screen), not
/// actions of the game: the action map has no row for them.
pub(super) fn toolkit_key(code: Option<KeyCode>, shift: bool, command: bool) -> Option<Key> {
    match code {
        // (With Ctrl an editing key takes a word where alone it takes a letter.)
        Some(KeyCode::Backspace) if command => Some(Key::WordBack),
        Some(KeyCode::Delete) if command => Some(Key::WordOn),
        Some(KeyCode::ArrowLeft) if command => Some(Key::WordLeft),
        Some(KeyCode::ArrowRight) if command => Some(Key::WordRight),
        Some(KeyCode::F1) => Some(Key::Controls),
        Some(KeyCode::Enter | KeyCode::NumpadEnter) => Some(Key::Enter),
        Some(KeyCode::Escape) => Some(Key::Escape),
        Some(KeyCode::Tab) if shift => Some(Key::BackTab),
        Some(KeyCode::Tab) => Some(Key::Tab),
        Some(KeyCode::Backspace) => Some(Key::Backspace),
        Some(KeyCode::Delete) => Some(Key::Delete),
        Some(KeyCode::ArrowLeft) => Some(Key::Left),
        Some(KeyCode::ArrowRight) => Some(Key::Right),
        Some(KeyCode::ArrowUp) => Some(Key::Up),
        Some(KeyCode::ArrowDown) => Some(Key::Down),
        Some(KeyCode::Home) => Some(Key::Home),
        Some(KeyCode::End) => Some(Key::End),
        Some(KeyCode::PageUp) => Some(Key::PageUp),
        Some(KeyCode::PageDown) => Some(Key::PageDown),
        _ => None,
    }
}

/// The keys of the screens that a key pressed in the game is, by the action map: the
/// pages it opens, the menu, the chat line, the thing in reach, the RPG style's next
/// target.
pub(super) fn screen_keys(
    code: KeyCode,
    style: Style,
    platform: Platform,
) -> impl Iterator<Item = Key> {
    keys::actions(keys::Input::Key(code), style, platform).filter_map(keys::screen_key)
}

/// Whether an id of the frame's record is the HUD's: what is under a window is on the
/// record too, and takes no press there.
fn on_the_hud(id: &ui::Id) -> bool {
    id.as_str().starts_with("hud.")
}

/// The refusal the report carries (MODES.md 11.3): the last press's word, within
/// `KIT_NOTE_SECS` of it.
pub(super) fn kit_note_of(note: Option<&NotUsed>) -> Option<&'static str> {
    note.filter(|n| n.at.elapsed().as_secs_f32() < KIT_NOTE_SECS)
        .map(NotUsed::word)
}

impl App {
    /// The control style: the mode of the character played, the action one with none.
    pub(super) fn style(&self) -> Style {
        self.online
            .as_ref()
            .and_then(|o| o.client.as_ref())
            .map_or(Style::default(), |c| c.sheet.kit.mode)
    }

    /// Keys held when the toolkit takes the keyboard are not held for the game any more,
    /// nor what a pad's controls held.
    pub(super) fn release_keys(&mut self) {
        self.input.let_go();
        #[cfg(not(target_arch = "wasm32"))]
        self.pad.hands.forget();
    }

    /// A left click in the RPG mode (MODES.md 5.2, 5.5): a target, the primary at the
    /// target, or a walk; on the objective's paper, the journey's map.
    pub(super) fn rpg_click(&mut self, finger: bool) {
        if self.screens.moments.watching() {
            return self.scene_press(self.pointer.cursor);
        }
        if self.on_tracker(self.pointer.cursor) {
            self.open_journey_map(None);
            return;
        }
        if self.on_prompt(self.pointer.cursor) {
            self.open_use();
            return;
        }
        if let Some(row) = mate_row_at(&self.hud_kept.ui.seen, self.pointer.cursor) {
            self.press_mate(row);
            return;
        }
        let Some((vp, size)) = self.view.last_vp else {
            return;
        };
        let Some((from, dir)) = crate::rpg::Rpg::ray(vp, size, self.pointer.cursor) else {
            return;
        };
        let on = self.rpg_on(self.pointer.cursor, finger);
        self.rpg.press_on(&solid!(self), from, dir, on.as_ref());
    }

    /// A press on a row of the squad's plate is one on the companion it tells of (a cast that
    /// waits goes to it), when it is alive and in sight; and never one on the ground that
    /// happens to lie behind the plate, where the body would walk off to.
    fn press_mate(&mut self, row: MateRow) {
        let MateRow::Companion(n) = row else { return };
        let id = self.online.as_ref().and_then(|o| Some(o.squad.get(n)?.id));
        let on = self.rpg_bodies().into_iter().find(|b| Some(b.id) == id);
        if on.is_some() {
            // (On a body a press asks nothing of its ray.)
            let ray = (Vec3::ZERO, Vec3::X);
            self.rpg.press_on(&solid!(self), ray.0, ray.1, on.as_ref());
        }
    }

    /// The body a press at a pixel is on: the one under it, or under a finger the enemy
    /// it landed beside (`Rpg::near`).
    fn rpg_on(&self, at: (f32, f32), finger: bool) -> Option<crate::rpg::Body> {
        self.rpg_under(at).or_else(|| {
            let (vp, size) = self.view.last_vp.filter(|_| finger)?;
            let glass = (vp, size, self.ui_scale());
            crate::rpg::Rpg::near(&solid!(self), glass, at, &self.rpg_bodies())
        })
    }

    /// The body under a pixel in the RPG mode, by the last frame's view.
    pub(super) fn rpg_under(&self, cursor: (f32, f32)) -> Option<crate::rpg::Body> {
        let (vp, size) = self.view.last_vp?;
        let (from, dir) = crate::rpg::Rpg::ray(vp, size, cursor)?;
        crate::rpg::Rpg::pick(&solid!(self), from, dir, &self.rpg_bodies())
    }

    /// The right button let go in the RPG mode: a tap on the target (no drag of the
    /// orbit, quick) is the secondary at it (MODES.md 5.5); a drag was the camera's.
    pub(super) fn rpg_right_release(&mut self) {
        let Some((at, cursor, yaw, pitch)) = self.pointer.rpg_right.take() else {
            return;
        };
        let quick = at.elapsed().as_secs_f32() < DOUBLE_CLICK_SECS;
        let turned = (self.sim.yaw - yaw).abs() > 1.0 || (self.sim.pitch - pitch).abs() > 1.0;
        if quick && !turned {
            self.second_at(self.rpg_under(cursor));
        }
    }

    /// The second move at the target, when that is the body pressed (MODES.md 5.5).
    fn second_at(&mut self, on: Option<crate::rpg::Body>) {
        if self.rpg.cast.is_none() && on.is_some_and(|b| self.rpg.target == Some(b.id)) {
            self.rpg.ask(crate::rpg::Act::Secondary);
        }
    }

    /// What a finger landing at `at` is for (MODES.md 5.6): the pointer while a screen
    /// is up; a control it lands on; the world in the RPG mode; else the stick on the
    /// left of the frame and the look on the right.
    pub(super) fn touch_zone(&self, at: (f32, f32)) -> Zone {
        if self.screen_up() {
            return Zone::Ui;
        }
        // The chat's line and the two buttons beside it, while it is open over the game.
        let on_the_line = |s: &ui::Seen| {
            s.id.as_ref()
                .is_some_and(|id| id.as_str().starts_with("chat."))
                && s.rect.contains(at)
        };
        if self.screens.chat.open && self.screens.ui.seen.iter().any(on_the_line) {
            return Zone::Ui;
        }
        if let Some((b, _)) = self
            .pointer
            .touch_buttons
            .iter()
            .find(|(_, r)| r.contains(at))
        {
            return Zone::Button(*b);
        }
        if self.rpg_mode() {
            return Zone::World;
        }
        let w = self.active.as_ref().map_or(0.0, |a| a.config.width as f32);
        if at.0 < w * touch::STICK_SHARE {
            Zone::Stick
        } else {
            Zone::Look
        }
    }

    /// A mouse button pressed in the game with the pointer held: the scope's button
    /// toggles the scope of a scoped firearm (MODES.md 3.2). (The FPS style's button,
    /// whatever is played: it is a firearm in hand that has the scope.)
    pub(super) fn press_in_game(&mut self, button: MouseButton) {
        let scope = keys::does(
            keys::Input::Mouse(button),
            keys::Action::Scope,
            Style::Fps,
            self.input.platform(),
        );
        if !self.input.mouse.insert(button) {
            return;
        }
        if scope && self.gun_scope() > 1 {
            self.input.scoped = !self.input.scoped;
        }
        self.locked_press(keys::Input::Mouse(button));
    }

    /// A press of a cell that is not earned yet says where it is, over the bar, once a
    /// press. Whether it was one.
    fn locked_press(&mut self, input: keys::Input) -> bool {
        let (style, platform) = (self.style(), self.input.platform());
        let actions: Vec<_> = keys::actions(input, style, platform).collect();
        self.locked_actions(&actions)
    }

    /// The same for a press of these actions (a key's, a pad's control's).
    pub(super) fn locked_actions(&mut self, actions: &[keys::Action]) -> bool {
        let Some(o) = &self.online else { return false };
        let said = shown_cells(o)
            .iter()
            .find(|c| c.locked() && actions.contains(&c.action))
            .map(HotbarCell::why_locked);
        let pressed = said.is_some();
        if let Some(said) = said {
            log::info!("pressed: {said}");
            self.screens.notices.answer_press(said);
        }
        pressed
    }

    /// A key newly down in the game. (That of a locked cell is answered and is no press: in
    /// the Classic style it would wait for a click, and that click do nothing either.)
    fn key_down(&mut self, code: KeyCode) {
        if self.input.keys.insert(code) && !self.locked_press(keys::Input::Key(code)) {
            self.input.just_pressed.insert(code);
        }
    }

    /// A key held by a finger (a control, a cell of the hotbar).
    pub(super) fn hold_key(&mut self, code: KeyCode, down: bool) {
        if down {
            self.key_down(code);
        } else {
            self.input.keys.remove(&code);
        }
    }

    /// A key or a button of the game held or let go by a UI script (CLIENT.md 9, `hold`):
    /// what the keyboard and the mouse would have done with the pointer the game's. (A
    /// person's first click only takes the pointer; a script has no use for that.)
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn script_hold(&mut self, held: crate::script::stage::Held, down: bool) {
        use crate::script::stage::Held;
        match held {
            Held::Key(code) => self.hold_key(code, down),
            Held::Mouse(button) if !down => self.mouse_release(button),
            Held::Mouse(_) if self.screen_up() => {}
            Held::Mouse(button) if self.rpg_mode() => self.mouse_press(button),
            Held::Mouse(button) => self.press_in_game(button),
        }
    }

    /// What a finger does by a control, as the keyboard and the mouse of this platform
    /// do it: a key of the screens is pressed, the first key or button of the action is
    /// held while the finger is down.
    fn hold_action(&mut self, action: keys::Action, down: bool) {
        if let Some(key) = keys::screen_key(action) {
            if down {
                self.ui_key(key);
            }
            return;
        }
        match keys::first(action, self.style(), self.input.platform()) {
            Some(keys::Input::Key(code)) => self.hold_key(code, down),
            Some(keys::Input::Mouse(button)) if down => self.press_in_game(button),
            Some(keys::Input::Mouse(button)) => {
                self.input.mouse.remove(&button);
            }
            _ => {}
        }
    }

    /// A control pressed or let go by a finger (MODES.md 5.6): what the action map says
    /// it does, a cell of the hotbar what the cell does.
    pub(super) fn touch_button(&mut self, button: TouchButton, down: bool) {
        let style = self.style();
        // A cell not earned yet does nothing under a finger but say where it is.
        let cell = self.online.as_ref().and_then(|o| match button {
            TouchButton::Hot(i) => shown_cells(o).get(i as usize).cloned(),
            TouchButton::Secondary => {
                let mut cells = shown_cells(o).into_iter();
                cells.find(|c| c.locked() && c.opened_by == gm_core::build::opens::SECOND)
            }
            _ => None,
        });
        if let Some(cell) = cell.as_ref().filter(|c| c.locked()) {
            if down {
                self.screens.notices.answer_press(cell.why_locked());
            }
        } else if let TouchButton::Hot(_) = button {
            if let Some(cell) = cell {
                self.hold_action(cell.action, down);
            }
        } else if button == TouchButton::Secondary && style == Style::Rpg {
            // At the target, and never a cast that waits for its click, as the key is.
            if down {
                self.rpg.ask(crate::rpg::Act::Secondary);
            }
        } else {
            for action in keys::actions(keys::Input::Button(button), style, Platform::Touch) {
                self.hold_action(action, down);
            }
        }
    }

    /// Where a finger that landed at `at` on a screen presses: on the thing to press that
    /// is nearest, where it landed beside one (`touch::aimed`), by what the last frame drew.
    fn finger_on(&self, at: (f32, f32)) -> (f32, f32) {
        let things: Vec<ui::Rect> = self
            .screens
            .ui
            .seen
            .iter()
            .filter(|s| s.off || !matches!(s.kind, ui::SeenKind::Label | ui::SeenKind::Image))
            .filter(|s| s.id.as_ref().is_some_and(|i| !on_the_hud(i)))
            .map(|s| s.rect)
            .collect();
        touch::aimed(at, &things, touch::REACH_DOTS * self.ui_scale())
    }

    /// Where the finger on a screen is now: where its press counts, until it has moved
    /// further than a tap moves; a drag is where the finger is.
    fn finger_at(&mut self, at: (f32, f32)) -> (f32, f32) {
        let slop = touch::SLOP_DOTS * self.ui_scale();
        match self.pointer.aimed {
            Some((landed, on))
                if (at.0 - landed.0).abs() <= slop && (at.1 - landed.1).abs() <= slop =>
            {
                on
            }
            _ => {
                self.pointer.aimed = None;
                at
            }
        }
    }

    /// The frame after a finger lifted from a screen: nothing is under it any more, so no
    /// tip stays over what stands beside, nor over the HUD when the tap closed the screen.
    /// On a thing of the screen that is off it stays until the next touch: the tip there is
    /// why (CLIENT.md 3).
    fn lift_pointer(&mut self) {
        if !std::mem::take(&mut self.pointer.lifted) {
            return;
        }
        let at = self.pointer.cursor;
        let off = |s: &ui::Seen| {
            s.off && s.rect.contains(at) && s.id.as_ref().is_some_and(|i| !on_the_hud(i))
        };
        if !self.screens.ui.seen.iter().any(off) {
            self.pointer.cursor = (-1.0e6, -1.0e6);
        }
    }

    /// What the fingers did since the last frame (MODES.md 5.6), as the mouse and the
    /// keys would have done it: before the look, which turns by a finger's drag.
    pub(super) fn fingers_frame(&mut self, up: bool) {
        if let Some(at) = self.pointer.tap_fire
            && at.elapsed().as_secs_f32() > touch::TAP_HOLD_SECS
        {
            self.pointer.tap_fire = None;
            self.input.mouse.remove(&MouseButton::Left);
        }
        if !self.pointer.fingers.seen {
            return;
        }
        let dpr = self
            .active
            .as_ref()
            .map_or(1.0, |a| a.window.scale_factor() as f32)
            .max(0.5);
        self.lift_pointer();
        let reach = touch::STICK_DOTS * self.ui_scale();
        self.input.stick = self.pointer.fingers.stick(reach);
        for event in self.pointer.fingers.drain() {
            match event {
                TouchEvent::Press(Zone::Ui, at) => {
                    let now = Instant::now();
                    let double = self.pointer.last_press.is_some_and(|(when, where_)| {
                        now.duration_since(when).as_secs_f32() < DOUBLE_CLICK_SECS
                            && (where_.0 - at.0).abs() < DOUBLE_CLICK_PIXELS * dpr
                            && (where_.1 - at.1).abs() < DOUBLE_CLICK_PIXELS * dpr
                    });
                    self.pointer.last_press = (!double).then_some((now, at));
                    let on = self.finger_on(at);
                    self.pointer.aimed = Some((at, on));
                    self.pointer.lifted = false;
                    self.ui_press(on, double);
                }
                TouchEvent::Move(Zone::Ui, at) => self.pointer.cursor = self.finger_at(at),
                TouchEvent::Release(Zone::Ui, at) => {
                    self.pointer.cursor = self.finger_at(at);
                    self.pointer.aimed = None;
                    self.pointer.lifted = true;
                    if self.screens.ui_input.down {
                        self.ui_release();
                    }
                }
                TouchEvent::Press(Zone::Button(b), _) => self.touch_button(b, true),
                TouchEvent::Release(Zone::Button(b), _) => self.touch_button(b, false),
                TouchEvent::Press(..) | TouchEvent::Move(..) | TouchEvent::Release(..) => {}
                TouchEvent::Tap(Zone::World, at) if !up => {
                    self.pointer.cursor = at;
                    self.rpg_click(true);
                }
                TouchEvent::Tap(Zone::Look, at) if !up && self.on_prompt(at) => self.open_use(),
                TouchEvent::Tap(Zone::Look, _) if !up => {
                    self.input.mouse.insert(MouseButton::Left);
                    self.pointer.tap_fire = Some(Instant::now());
                }
                TouchEvent::Tap(..) => {}
                TouchEvent::LongPress(Zone::World, at) if !up => {
                    self.second_at(self.rpg_on(at, true));
                }
                TouchEvent::LongPress(..) => {}
                TouchEvent::Drag(dx, dy) => {
                    self.camera_dragged(dx / dpr, dy / dpr);
                    let gain = touch::LOOK_GAIN / dpr;
                    self.input.mouse_dx += dx * gain;
                    self.input.mouse_dy += dy * gain;
                    self.pointer.dragged = true;
                }
                TouchEvent::Pinch(ratio) => {
                    if self.rpg_mode() && ratio > 0.0 {
                        self.screens.lessons.looked();
                        self.rpg.dist = (self.rpg.dist / ratio)
                            .clamp(crate::rpg::DIST_MIN, crate::rpg::DIST_MAX);
                    }
                }
            }
        }
    }

    /// The cursor the pointer shows (MODES.md 5.5): in the RPG mode with the pointer
    /// free, a crosshair over the target (a click attacks), a hand over another body (a
    /// click targets), the cast's cell while a key waits for its click (MODES.md 5.3),
    /// the arrow elsewhere; the arrow everywhere else.
    pub(super) fn show_cursor(&mut self) {
        let want = if self.rpg_mode() && !self.pointer.grabbed && !self.screen_up() {
            if self.on_tracker(self.pointer.cursor) || self.on_prompt(self.pointer.cursor) {
                return self.set_cursor(CursorIcon::Pointer);
            }
            match self.rpg.hover(self.rpg_under(self.pointer.cursor).as_ref()) {
                crate::rpg::Hover::Cast => CursorIcon::Cell,
                crate::rpg::Hover::Attack => CursorIcon::Crosshair,
                crate::rpg::Hover::Body => CursorIcon::Pointer,
                crate::rpg::Hover::Ground => CursorIcon::Default,
            }
        } else {
            CursorIcon::Default
        };
        self.set_cursor(want);
    }

    fn set_cursor(&mut self, want: CursorIcon) {
        if want != self.pointer.cursor_icon {
            self.pointer.cursor_icon = want;
            if let Some(a) = self.active.as_ref() {
                a.window.set_cursor(want);
            }
        }
    }

    /// Tab in the RPG mode (MODES.md 5.2): the nearest enemy in sight not yet cycled.
    pub(super) fn rpg_cycle(&mut self) {
        // With the lock switched on (MODES.md 16), Tab lets the picked one go; the next
        // Tab picks the next.
        if self.settings.target_lock && self.rpg.target.is_some() {
            self.rpg.clear_target();
            return;
        }
        let Some(c) = self.online.as_ref().and_then(|o| o.client.as_ref()) else {
            return;
        };
        let bodies = self.rpg_bodies();
        let candidates = crate::rpg::enemies_in_sight(&solid!(self), &c.mover, &bodies);
        self.rpg.cycle(&candidates);
        if !candidates.is_empty() {
            self.screens.lessons.chose();
        }
    }

    /// The scope of the firearm in hand (MODES.md 3.2): its zoom, 0 without one.
    pub(super) fn gun_scope(&self) -> u8 {
        let Some(c) = self.online.as_ref().and_then(|o| o.client.as_ref()) else {
            return 0;
        };
        if self.input.held > 1 {
            return 0;
        }
        c.mover
            .in_hand(&c.sheet.kit)
            .and_then(|i| c.sheet.kit.abilities[i as usize].firearm.as_ref())
            .map_or(0, |f| f.scope)
    }

    /// Whether the right button asks for the closer look of a weapon that shoots and has no
    /// sights of its own (a bow, a crossbow, a staff in the First Person style: MODES.md 3.8);
    /// `None` with any other in hand. (A firearm has its scope, or as the root nothing.)
    pub(super) fn looks_closer(&self) -> Option<bool> {
        let c = self.online.as_ref()?.client.as_ref()?;
        let kit = &c.sheet.kit;
        let bow = kit.mode == gm_core::vocab::Mode::Fps
            && c.mover
                .in_hand(kit)
                .and_then(|i| kit.abilities.get(i as usize))
                .is_some_and(|a| a.shoots() && a.firearm.is_none());
        bow.then(|| self.input.holds(Style::Fps, keys::Action::Scope))
    }

    /// An event of the window's (CLIENT.md 3): the keys, the mouse, the fingers, the focus.
    pub(super) fn window_event(&mut self, event_loop: &ActiveEventLoop, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(_) => self.configure_surface(),
            WindowEvent::Focused(false) => {
                self.input.keys.clear();
                self.input.mouse.clear();
                self.pointer.fingers.clear();
                self.set_grab(false);
            }
            WindowEvent::ModifiersChanged(held) => {
                let held = held.state();
                self.pointer.shift = held.shift_key();
                self.pointer.command = (held.control_key() || held.super_key()) && !held.alt_key();
            }
            WindowEvent::Focused(true) => {
                if cfg!(not(target_arch = "wasm32")) && self.wants_pointer() {
                    self.set_grab(true);
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                #[cfg(not(target_arch = "wasm32"))]
                self.hands_on_keys();
                self.pointer.cursor = (position.x as f32, position.y as f32);
            }
            WindowEvent::Touch(t) => {
                let at = (t.location.x as f32, t.location.y as f32);
                let phase = match t.phase {
                    TouchPhase::Started => touch::Phase::Started,
                    TouchPhase::Moved => touch::Phase::Moved,
                    TouchPhase::Ended => touch::Phase::Ended,
                    TouchPhase::Cancelled => touch::Phase::Cancelled,
                };
                let zone = self.touch_zone(at);
                let slop = touch::SLOP_DOTS * self.ui_scale();
                self.pointer
                    .fingers
                    .touch(t.id, phase, at, Instant::now(), slop, |_| zone);
            }
            WindowEvent::MouseWheel { delta, .. } => self.wheel(match delta {
                MouseScrollDelta::LineDelta(_, y) => y,
                MouseScrollDelta::PixelDelta(p) => p.y as f32 / 40.0,
            }),
            WindowEvent::MouseInput { state, button, .. } => match state {
                ElementState::Pressed => self.mouse_press(button),
                ElementState::Released => self.mouse_release(button),
            },
            WindowEvent::KeyboardInput { event, .. } => self.key_event(event),
            WindowEvent::RedrawRequested => {
                self.show_cursor();
                self.frame(event_loop);
            }
            _ => {}
        }
    }

    /// The wheel turned by `turn` notches (up is more): a screen scrolls, the Classic camera
    /// comes nearer.
    pub(super) fn wheel(&mut self, turn: f32) {
        #[cfg(not(target_arch = "wasm32"))]
        self.hands_on_keys();
        if self.screen_up() {
            self.screens.ui_input.wheel += turn;
        } else if self.rpg_mode() {
            // The orbit camera's distance (MODES.md 5.5). (Turned is turned, though a wall
            // holds the camera where it is.)
            self.screens.lessons.looked();
            self.rpg.dist =
                (self.rpg.dist - turn * 20.0).clamp(crate::rpg::DIST_MIN, crate::rpg::DIST_MAX);
        }
    }

    /// A mouse button pressed: a screen's click (CLIENT.md 3), the RPG mode's pick or
    /// orbit (MODES.md 5.5), the click that grabs the pointer, or the game's button.
    pub(super) fn mouse_press(&mut self, button: MouseButton) {
        #[cfg(not(target_arch = "wasm32"))]
        self.hands_on_keys();
        if self.screen_up() {
            // The pointer is the screen's (CLIENT.md 3): a click is a widget's.
            if button == MouseButton::Left {
                self.press_on_screen();
            }
        } else if self.rpg_mode() {
            // The RPG mode (MODES.md 5.5): the left button picks a body or a place on
            // the ground, the right one held turns the camera.
            let platform = self.input.platform();
            let is = |input, action| keys::does(input, action, Style::Rpg, platform);
            if is(keys::Input::Mouse(button), keys::Action::Pick) {
                self.rpg_click(false);
            } else if is(keys::Input::Drag(button), keys::Action::Look) {
                self.pointer.rpg_right = Some((
                    Instant::now(),
                    self.pointer.cursor,
                    self.sim.yaw,
                    self.sim.pitch,
                ));
                self.input.mouse.insert(button);
                self.set_grab(true);
            }
        } else if !self.pointer.grabbed && self.opts.bench_frames.is_none() {
            self.set_grab(true);
        } else {
            self.press_in_game(button);
        }
    }

    /// The left button down where the pointer is, on a screen: a press of the widget there,
    /// the second of a double click when the last was as near in time and place. (A pad's
    /// Cross is this button where its pointer is.)
    pub(super) fn press_on_screen(&mut self) {
        let now = Instant::now();
        let double = self.pointer.last_press.is_some_and(|(at, where_)| {
            now.duration_since(at).as_secs_f32() < DOUBLE_CLICK_SECS
                && (where_.0 - self.pointer.cursor.0).abs() < DOUBLE_CLICK_PIXELS
                && (where_.1 - self.pointer.cursor.1).abs() < DOUBLE_CLICK_PIXELS
        });
        self.pointer.last_press = (!double).then_some((now, self.pointer.cursor));
        self.ui_press(self.pointer.cursor, double);
    }

    /// A mouse button let go.
    pub(super) fn mouse_release(&mut self, button: MouseButton) {
        self.input.mouse.remove(&button);
        if button == MouseButton::Left && self.screens.ui_input.down {
            self.ui_release();
        }
        let camera = keys::does(
            keys::Input::Drag(button),
            keys::Action::Look,
            Style::Rpg,
            self.input.platform(),
        );
        if camera && self.rpg_mode() && self.pointer.grabbed {
            self.set_grab(false);
            self.rpg_right_release();
        }
    }

    /// A key of winit's: the client's own `KeyIn`.
    fn key_event(&mut self, event: winit::event::KeyEvent) {
        self.key_input(KeyIn::of(&event));
    }

    /// A key: the screens' while the toolkit has the keyboard (CLIENT.md 6), else the
    /// game's. (winit's natively, the console's keyboard on the PS4: docs/PS4.md 9.)
    pub(super) fn key_input(&mut self, event: KeyIn) {
        #[cfg(not(target_arch = "wasm32"))]
        if event.pressed {
            self.hands_on_keys();
        }
        let code = event.code;
        // The keys the screens act on (CLIENT.md 6).
        let key = toolkit_key(code, self.pointer.shift, self.pointer.command);
        if self.capturing() {
            self.screen_key(&event, code, key);
            return;
        }
        let Some(code) = code else { return };
        match event.pressed {
            true => self.game_key_press(&event, code),
            false => {
                self.input.keys.remove(&code);
            }
        }
    }

    /// The toolkit has the keyboard: the game gets nothing. Ctrl+V and Shift+Insert
    /// paste and Ctrl+A picks all of a field (the key that types the letter, whatever the
    /// layout; its place where the layout has no such letter).
    fn screen_key(&mut self, event: &KeyIn, code: Option<KeyCode>, key: Option<Key>) {
        if !event.pressed {
            return;
        }
        let is = |letter: &str, place: KeyCode| match event.letter.as_deref() {
            Some(c) if c.is_ascii() => c.eq_ignore_ascii_case(letter),
            _ => code == Some(place),
        };
        #[cfg(not(target_arch = "wasm32"))]
        if (self.pointer.command && is("v", KeyCode::KeyV))
            || (self.pointer.shift && code == Some(KeyCode::Insert))
        {
            self.paste();
            return;
        }
        if self.pointer.command && is("a", KeyCode::KeyA) {
            self.ui_key(Key::PickAll);
            return;
        }
        match (key, &event.text) {
            // A key held down does not press Enter or Escape again: the line it opened
            // would close, the login it sent be sent again.
            (Some(Key::Enter | Key::Escape), _) if event.repeat => {}
            (Some(key), _) => self.ui_key(key),
            // With Ctrl held a key is a shortcut, not a letter (and a key that has no
            // place on this keyboard's map still has its text: a program that types for
            // a person sends such).
            (None, _) if self.pointer.command => {}
            (None, text) => self.screen_letter(code, text.as_deref(), event.repeat),
        }
    }

    /// A key that is none of the toolkit's own, with a screen up: a letter of the text field
    /// that has the keyboard; else the press of whatever has that key drawn on it (CLIENT.md
    /// 3, "A key's picture is a promise"): a window's own keys, then the screen's things.
    fn screen_letter(&mut self, code: Option<KeyCode>, typed: Option<&str>, repeat: bool) {
        if !self.typing()
            && !repeat
            && let Some(cap) = keys::pressed_cap(code, typed)
        {
            if let Some(key) = self.window_key(&cap) {
                self.ui_key(key);
                return;
            }
            self.screens.ui_input.caps.push(cap);
        }
        // (The text goes along: a field that takes the keyboard in this very frame has it.)
        if let Some(text) = typed {
            self.ui_text(text);
        }
    }

    /// Letters are being written: into the chat's line, or a field of the screen that is up.
    pub(super) fn typing(&self) -> bool {
        self.screens.chat.open || self.screens.ui.typing_in().is_some()
    }

    /// The key pressed with the inventory, my character's window or the journey's map up
    /// (CLIENT.md 4.5): the windows' own keys turn from one to another and put them away
    /// there. Not under the menu or a card: those have the keyboard to themselves.
    fn window_key(&self, cap: &str) -> Option<Key> {
        let up = &self.screens;
        let inventory = up
            .bag
            .as_ref()
            .is_some_and(|bag| bag.page == crate::bag::Page::Inventory);
        let windows = inventory || up.character_page.is_some() || up.journey.is_some();
        let bag = up.bag.as_ref();
        if !windows && bag.is_none() || up.menu.is_some() || self.card_up() {
            return None;
        }
        let (style, platform) = (self.style(), self.input.platform());
        use keys::Action::{OpenBag, OpenCharacter, OpenGear, OpenJourney, OpenSkills};
        [OpenBag, OpenGear, OpenCharacter, OpenSkills, OpenJourney]
            .into_iter()
            .find(|a| cap == keys::cap(*a, style, platform))
            .and_then(keys::screen_key)
            .filter(|key| windows || bag.is_some_and(|b| b.hears(*key)))
    }

    /// A key pressed in the game: held for the input, and the keys that open things (the
    /// chat line, the menu, the pages, the thing the body stands at: `screen_keys`) act
    /// once; the viewport's key switches it outside a zone only (the fitting room, a
    /// replay): in one the character's mode is the camera (MODES.md 2).
    fn game_key_press(&mut self, event: &KeyIn, code: KeyCode) {
        self.key_down(code);
        if event.repeat {
            return;
        }
        // While a scene is watched, Space leaves it as Escape does (docs/SCENES.md 5).
        if code == KeyCode::Space && self.screens.moments.watching() {
            self.scene_leave();
        }
        let (style, platform) = (self.style(), self.input.platform());
        // The scope's key, where it has one (the keyboard alone, MODES.md 13.1), toggles the
        // scope as the scope's button does (`press_in_game`).
        let scope = keys::does(
            keys::Input::Key(code),
            keys::Action::Scope,
            Style::Fps,
            platform,
        );
        if scope && self.gun_scope() > 1 {
            self.input.scoped = !self.input.scoped;
        }
        // The lock's key (MODES.md 16).
        if keys::does(keys::Input::Key(code), keys::Action::Lock, style, platform) {
            self.lock_toggle();
        }
        for key in screen_keys(code, style, platform) {
            self.ui_key(key);
        }
        let viewport = keys::does(
            keys::Input::Key(code),
            keys::Action::Viewport,
            style,
            platform,
        );
        if viewport && self.online.is_none() {
            self.view.viewport = match self.view.viewport {
                Viewport::First => Viewport::Third,
                Viewport::Third => Viewport::First,
            };
            log::info!("viewport: {:?}", self.view.viewport);
        }
    }

    /// The mouse moved while the pointer is held: the look turns.
    pub(super) fn device_event(&mut self, event: DeviceEvent) {
        if let DeviceEvent::MouseMotion { delta } = event
            && self.pointer.grabbed
        {
            #[cfg(not(target_arch = "wasm32"))]
            self.hands_on_keys();
            self.input.mouse_dx += delta.0 as f32;
            self.input.mouse_dy += delta.1 as f32;
            self.camera_dragged(delta.0 as f32, delta.1 as f32);
        }
    }

    /// The Classic camera was dragged by hand, whether or not there was room for it to turn.
    fn camera_dragged(&mut self, dx: f32, dy: f32) {
        if self.rpg_mode() {
            self.screens.lessons.dragged(dx.hypot(dy));
        }
    }
}

/// A key as the client takes it (CLIENT.md 6): winit's event natively, the console's keyboard
/// on the PS4 (docs/PS4.md 9), which winit's event cannot be made of.
pub(super) struct KeyIn {
    /// Where the key is (its place, whatever the layout says it is).
    pub(super) code: Option<KeyCode>,
    pub(super) pressed: bool,
    /// Held down: the system's (or the console loop's) repeat.
    pub(super) repeat: bool,
    /// What it types, with the layout and the modifiers.
    pub(super) text: Option<String>,
    /// The layout's character on the key (winit's logical key), for a shortcut's letter.
    pub(super) letter: Option<String>,
}

impl KeyIn {
    fn of(event: &winit::event::KeyEvent) -> KeyIn {
        KeyIn {
            code: match event.physical_key {
                PhysicalKey::Code(code) => Some(code),
                PhysicalKey::Unidentified(_) => None,
            },
            pressed: event.state == ElementState::Pressed,
            repeat: event.repeat,
            text: event.text.as_ref().map(|t| t.to_string()),
            letter: match event.logical_key.as_ref() {
                winit::keyboard::Key::Character(c) => Some(c.to_string()),
                _ => None,
            },
        }
    }
}
