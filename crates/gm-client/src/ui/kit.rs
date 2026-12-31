//! The pieces the redesigned screens are made of (CLIENT.md 3, since 2026-12-23): a window
//! with tabs, key caps, icons with their states, the hotbar's cell, a stepper, a segmented
//! choice, pips, a meter, rows of one's own, a scrolled offset, the dimming behind a card and
//! a dotted line. Each draws with the skin's piece of its name and, where the bundle has no
//! such piece yet, with the nearest of today's, else flat.

// The kit's API (CLIENT.md 3): the screens' packages are its users.
#![allow(dead_code)]

use super::*;

/// How an icon is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconState {
    Ready,
    /// It cannot be used now: dimmed.
    Off,
    /// Not earned yet: dark, under a padlock.
    Locked,
    /// Just earned: in a gold rim.
    New,
}

/// What `Ui::window` hands back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Window {
    /// The room inside, under the bar.
    pub inner: Rect,
    /// The close button or Escape was pressed.
    pub closed: bool,
    /// It was Escape (a window inside another goes back on Escape and closes on ×).
    pub escaped: bool,
}

/// What the pointer and the keyboard do to a thing a screen draws itself (`Ui::spot`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Spot {
    /// The pointer is on it.
    pub hot: bool,
    /// A click, a tap, or Enter with the keyboard on it.
    pub pressed: bool,
    /// It has the keyboard.
    pub focused: bool,
}

/// What a cell of the hotbar shows (`Ui::cell`).
#[derive(Clone, Copy, Debug)]
pub struct CellView<'v> {
    /// The picture's key in the atlas, if the ability has one.
    pub icon: Option<&'v str>,
    /// The kind of thing (`attack`, `second`, `guard`, `skill`, `spell`, `signature`,
    /// `item`): its glyph stands in for a missing picture.
    pub kind: &'v str,
    /// The key that fires it, as its cap says (empty: none drawn, as on a touch screen).
    pub cap: &'v str,
    pub name: &'v str,
    /// A few words on the box's foot, under the padlock (where a locked one is earned).
    /// Whoever calls sees to it that they fit the box (`Ui::cell_note_fits`).
    pub note: &'v str,
    pub state: IconState,
    /// It is the next to be earned: lit.
    pub next: bool,
    /// Cooling down: the part still to wait (0 to 1) and the seconds left as words.
    pub cooling: Option<(f32, &'v str)>,
    pub count: Option<u32>,
}

/// What a face takes of a window's bar (`Ui::window_of`), in dots: the bar's height.
const BAR_FACE: f32 = 28.0;

/// The band under a cell's note: dark enough for small print over any picture.
const NOTE: [f32; 4] = [0.011, 0.007, 0.005, 0.92];

/// What a kit button looks like, and its pieces by state (at rest, hot, down, off).
#[derive(Clone, Copy)]
enum Look {
    Lead,
    Plain,
}
const LEAD: [&str; 4] = [
    "button_lead",
    "button_lead_hot",
    "button_lead_down",
    "button_lead_off",
];
const PLAIN: [&str; 4] = ["button", "button_hot", "button_down", "button_off"];

/// What is inside a kit button.
#[derive(Clone, Copy)]
enum Inside<'i> {
    /// Its words, in the middle.
    Words,
    /// Its words and a key cap after them, together in the middle.
    Cap(&'i str),
    /// Its words at the left and a key cap at the right (empty: none).
    Row(&'i str),
    /// A stepper's marks, drawn as bars.
    Minus,
    Plus,
}

impl<'a, C: Canvas> Ui<'a, C> {
    /// The first of `pieces` the skin has, as a nine-slice over `r`; else flat. Returns
    /// the ground the words on it stand on: the piece's own (a key cap is paper wherever it
    /// stands: `theme::ground_on`), else the ground around; a flat plate is wood.
    fn piece(
        &mut self,
        r: Rect,
        pieces: &[&str],
        flat: [f32; 4],
        edge: Option<[f32; 4]>,
    ) -> Ground {
        let s = self.scale;
        for p in pieces {
            if self.canvas.frame(r.x, r.y, r.w, r.h, p, s, [1.0; 4]) {
                return theme::ground_on(p).unwrap_or(self.ground);
            }
        }
        self.canvas.rect(r.x, r.y, r.w, r.h, flat);
        if let Some(edge) = edge {
            self.outline(r, edge);
        }
        Ground::Wood
    }

    /// Words in a style, in the middle of `r` (off the record: the widget says them).
    fn put(&mut self, style: Style, ink: Ink, r: Rect, text: &str) {
        let (face, scale) = self.face_of(style);
        let (_, ascent) = self.canvas.metrics(face);
        let w = self.canvas.width_in(face, scale, text);
        let color = theme::ink_of(ink, self.ground);
        self.canvas.text_in(
            face,
            (r.x + (r.w - w) * 0.5).round(),
            (r.y + (r.h - ascent * scale) * 0.5).round(),
            scale,
            color,
            text,
        );
    }

    /// The mouse and keyboard half of a widget of one's own: whether the pointer is on
    /// it, the button is down on it, it was pressed (a click, or Enter with the keyboard
    /// on it), and it has the keyboard.
    fn press(&mut self, id: &Id, r: Rect) -> (bool, bool, bool, bool) {
        self.claim(id);
        let key = id.as_str().to_string();
        let focused = self.focusable(&key);
        let (hot, down, click) = self.clicked(&key, r);
        let pressed = click || (focused && self.key(Key::Enter));
        if pressed {
            self.state.presses += 1;
        }
        (hot, down, pressed, focused)
    }

    /// The pressing half of a thing a screen draws itself (a medallion of the journey's
    /// map): nothing is drawn; `r` is pressed by the pointer, a finger, and Enter once Tab
    /// has come to it, and is on the record under `id` with `words`, picked or not. Draw
    /// the thing after it, by what it says.
    pub fn spot(&mut self, id: &Id, r: Rect, words: &str, picked: bool) -> Spot {
        let (hot, _, pressed, focused) = self.press(id, r);
        self.note_widget(SeenKind::Cell, id, words, r, false, picked);
        Spot {
            hot,
            pressed,
            focused,
        }
    }

    /// A window: its frame, a bar with its title, tabs (`(key, words)`: a tab's id is
    /// `<id>.tab.<key>`) and a close button (`<id>.close`); Escape closes it too. What is
    /// drawn after it stands on wood.
    pub fn window(
        &mut self,
        id: &Id,
        r: Rect,
        title: (Style, &str),
        tabs: &[(&str, &str)],
        tab: &mut usize,
    ) -> Window {
        self.window_of(id, r, None, title, tabs, tab)
    }

    /// A window about somebody (whose stall it is, whom one trades with): their face stands
    /// in the bar before the title. Without a picture the bar is as any window's.
    pub fn window_of(
        &mut self,
        id: &Id,
        r: Rect,
        face: Option<&str>,
        title: (Style, &str),
        tabs: &[(&str, &str)],
        tab: &mut usize,
    ) -> Window {
        let s = self.scale;
        self.windows.push(r);
        self.ground = Ground::Wood;
        self.canvas.layer(LAYER_PLATES);
        self.piece(r, &["window"], PLATE, Some(EDGE));
        let bar = Rect::new(r.x + 3.0 * s, r.y + 3.0 * s, r.w - 6.0 * s, 28.0 * s);
        self.piece(bar, &["window_bar"], WELL, None);
        self.canvas.layer(LAYER_INK);
        let mut pad = 10.0 * s;
        if let Some(face) = face {
            let side = (BAR_FACE - 4.0) * s;
            let at = Rect::new(bar.x + 3.0 * s, bar.y + (bar.h - side) * 0.5, side, side);
            self.portrait(at, Some(face), title.1);
            pad = BAR_FACE * s + 4.0 * s;
        }
        let tw = self.measure(title.0, title.1);
        let at = Rect::new(bar.x + pad, bar.y, tw, bar.h);
        self.put(title.0, Ink::Gold, at, title.1);
        self.note_in(SeenKind::Label, title.1, at, title.0);
        let side = 22.0 * s;
        let close = Rect::new(
            bar.x + bar.w - side - 3.0 * s,
            (bar.y + (bar.h - side) * 0.5).round(),
            side,
            side,
        );
        if !tabs.is_empty() {
            let x = at.x + tw + 12.0 * s;
            let room = Rect::new(x, bar.y + 4.0 * s, close.x - 6.0 * s - x, bar.h - 4.0 * s);
            self.tabs(&Id::of(id, "tab"), room, tabs, tab);
        }
        let crossed = self.button(Id::of(id, "close"), close, "×");
        let escaped = self.key(Key::Escape);
        let closed = crossed || escaped;
        let top = bar.y + bar.h + 9.0 * s;
        Window {
            inner: Rect::new(
                r.x + 12.0 * s,
                top,
                (r.w - 24.0 * s).max(0.0),
                (r.y + r.h - 12.0 * s - top).max(0.0),
            ),
            closed,
            escaped,
        }
    }

    /// The window, in the middle of the frame, whose room inside is `inner` (width and
    /// height in pixels): what a window sized by its content is drawn in. (The frame and
    /// the bar take 24 dots across and 52 down.)
    pub fn window_rect(&self, inner: (f32, f32)) -> Rect {
        let s = self.scale;
        Rect::centred(self.size(), inner.0 + 24.0 * s, inner.1 + 52.0 * s)
    }

    /// Tabs from the left of `r`, each as wide as its words (`(key, words)`; a tab's id is
    /// `<id>.<key>`); the open one is lit. Returns whether another was opened.
    pub fn tabs(&mut self, id: &Id, r: Rect, tabs: &[(&str, &str)], picked: &mut usize) -> bool {
        let s = self.scale;
        let before = *picked;
        let mut x = r.x;
        for (i, (key, words)) in tabs.iter().enumerate() {
            let w = self.measure(Style::Text, words) + 16.0 * s;
            let at = Rect::new(x.round(), r.y, w.min((r.x + r.w - x).max(0.0)), r.h);
            x += w + 2.0 * s;
            let tab_id = Id::of(id, key);
            let (hot, _, pressed, focused) = self.press(&tab_id, at);
            if pressed {
                *picked = i;
            }
            let on = i == *picked;
            self.canvas.layer(LAYER_PLATES);
            let (pieces, flat): (&[&str], _) = match (on, hot) {
                (true, _) => (&["tab_on", "button_down"], PICKED),
                (false, true) => (&["tab", "button_hot"], BUTTON_HOT),
                _ => (&["tab", "button"], BUTTON),
            };
            let ground = self.piece(at, pieces, flat, Some(EDGE));
            if focused {
                self.outline(at, FOCUS);
            }
            self.canvas.layer(LAYER_INK);
            // The open tab is paper wherever it stands: its words are ink.
            let was = self.set_ground(ground);
            self.put(
                Style::Text,
                if on { Ink::Bone } else { Ink::Dim },
                at,
                words,
            );
            self.note_widget(SeenKind::Check, &tab_id, words, at, false, on);
            self.ground = was;
        }
        *picked != before
    }

    /// A sunken part of a window or a card; returns the room inside. (On paper it is the
    /// skin's `paper_inset`.)
    pub fn inset(&mut self, r: Rect) -> Rect {
        self.canvas.layer(LAYER_PLATES);
        let pieces: &[&str] = match self.ground {
            Ground::Paper => &["paper_inset", "well"],
            Ground::Wood => &["well"],
        };
        self.piece(r, pieces, WELL, Some(EDGE));
        self.canvas.layer(LAYER_INK);
        r.inset(6.0 * self.scale)
    }

    /// A key drawn on a thing of one's own (a row, a cell of a window), its top left at
    /// `(x, y)`, 16 dots high; `id` is the thing's. **Drawn and heard in one place**: returns
    /// its width and whether the key was pressed, which is then the thing's to answer. While
    /// a text field takes the letters it is neither. (The kit's buttons do this by
    /// themselves: `button_key`, `button_lead_key`, `button_row`.)
    pub fn keycap_on(&mut self, id: &Id, x: f32, y: f32, cap: &str) -> (f32, bool) {
        if cap.is_empty() || self.touch {
            return (0.0, false);
        }
        if !self.hears(cap) {
            return (self.cap_width(cap), false);
        }
        let drawn = self.drawn_cap(cap);
        let w = match drawn.is_empty() {
            true => 0.0,
            false => self.cap_at(x, y, drawn, LAYER_PLATES, Heard::Here),
        };
        (w, self.cap_pressed(id, cap))
    }

    /// The cap drawn for a key's `cap` on a thing to press: the key's own; while a pad is the
    /// hands' last (`Ui::pad`, MODES.md 18) the pad's control that presses it: Cross for
    /// Enter and Circle for Escape (a pad on the screens is those keys, `pad::Hands::screens`),
    /// and none for a letter, a digit or a function key, which no control of the pad's is (the
    /// pad reaches the thing by the focus and Cross). The press is still heard by the key's
    /// own cap: a keyboard beside the pad keeps its promise.
    fn drawn_cap<'c>(&self, cap: &'c str) -> &'c str {
        #[cfg(not(target_arch = "wasm32"))]
        if self.pad {
            return match cap {
                c if c == crate::keys::ENTER => crate::pad::Control::Cross.cap(),
                c if c == crate::keys::ESCAPE => crate::pad::Control::Circle.cap(),
                _ => "",
            };
        }
        cap
    }

    /// A key named in a sentence or in a list of keys: it tells what the key does elsewhere
    /// and **nothing here hears it**. Not for a thing that is pressed: a test fails on one
    /// that has it (`tests::tidy`).
    pub fn keycap_told(&mut self, x: f32, y: f32, cap: &str) -> f32 {
        self.cap_at(x, y, cap, LAYER_PLATES, Heard::Nobody)
    }

    /// A key of the game's, on what the HUD draws by itself (a prompt, a lesson, a banner, the
    /// corner): the game hears it, which has the keys while such a thing is on the screen.
    pub fn keycap_in_game(&mut self, x: f32, y: f32, cap: &str) -> f32 {
        self.cap_at(x, y, cap, LAYER_PLATES, Heard::InGame)
    }

    /// A key of the game's that would be refused now, dimmed to `ink` of itself.
    pub fn keycap_refused(&mut self, x: f32, y: f32, cap: &str, ink: f32) -> f32 {
        let w = self.cap_width(cap);
        let r = Rect::new(x.round(), y.round(), w, 16.0 * self.scale);
        self.canvas.layer(LAYER_PLATES);
        let tint = [1.0, 1.0, 1.0, ink];
        if !(self.canvas).frame(r.x, r.y, r.w, r.h, "keycap", self.scale, tint) {
            self.outline(r, EDGE);
        }
        self.canvas.layer(LAYER_INK);
        let was = self.set_ground(Ground::Paper);
        self.put_cap(Ink::Dim, r, cap);
        // (On the record a pad's picture is its name: what a script and the lint read.)
        self.note_in(SeenKind::Label, &crate::keys::spelled(cap), r, Style::Small);
        self.set_ground(was);
        w
    }

    /// How wide the cap of a key is drawn.
    pub fn cap_width(&self, cap: &str) -> f32 {
        let s = self.scale;
        (self.cap_measure(cap) + 8.0 * s).max(16.0 * s)
    }

    /// How wide a cap is: in a browser, which reads no pad, its words alone.
    #[cfg(target_arch = "wasm32")]
    fn cap_measure(&self, cap: &str) -> f32 {
        self.measure(Style::Small, cap)
    }

    /// A cap across the middle of `r`, in `ink` on the ground: in a browser, words alone.
    #[cfg(target_arch = "wasm32")]
    fn put_cap(&mut self, ink: Ink, r: Rect, cap: &str) {
        self.put(Style::Small, ink, r, cap)
    }

    /// How wide a cap's words and pictures are (`picture`): a picture's dots, a dot between
    /// a picture and what stands beside it.
    #[cfg(not(target_arch = "wasm32"))]
    fn cap_measure(&self, cap: &str) -> f32 {
        let s = self.scale;
        let runs = cap_runs(cap);
        let gaps = runs.len().saturating_sub(1) as f32 * s;
        let wide: f32 = runs
            .iter()
            .map(|run| match run {
                CapRun::Words(words) => self.measure(Style::Small, words),
                CapRun::Picture(dots, _) => f32::from(*dots) * s,
            })
            .sum();
        wide + gaps
    }

    /// A cap's words and pictures across the middle of `r`, in `ink` on the ground.
    #[cfg(not(target_arch = "wasm32"))]
    fn put_cap(&mut self, ink: Ink, r: Rect, cap: &str) {
        let runs = cap_runs(cap);
        if let [CapRun::Words(_)] | [] = runs.as_slice() {
            return self.put(Style::Small, ink, r, cap);
        }
        let s = self.scale;
        let (face, scale) = self.face_of(Style::Small);
        let (_, ascent) = self.canvas.metrics(face);
        let color = theme::ink_of(ink, self.ground);
        let mut x = (r.x + (r.w - self.cap_measure(cap)) * 0.5).round();
        for run in runs {
            match run {
                CapRun::Words(words) => {
                    let ty = (r.y + (r.h - ascent * scale) * 0.5).round();
                    self.canvas.text_in(face, x, ty, scale, color, words);
                    x += self.canvas.width_in(face, scale, words) + s;
                }
                CapRun::Picture(dots, rows) => {
                    let top = (r.y + (r.h - 7.0 * s) * 0.5).round();
                    for (i, row) in rows.iter().enumerate() {
                        let mut col = 0;
                        while col < dots {
                            let on = |c: u8| row >> (dots - 1 - c) & 1 == 1;
                            if !on(col) {
                                col += 1;
                                continue;
                            }
                            let from = col;
                            while col < dots && on(col) {
                                col += 1;
                            }
                            let (dx, long) = (f32::from(from) * s, f32::from(col - from) * s);
                            self.canvas.rect(x + dx, top + i as f32 * s, long, s, color);
                        }
                    }
                    x += f32::from(dots) * s + s;
                }
            }
        }
    }

    /// The key cap with its plate on a layer of one's choosing (over a cell's icon).
    fn cap_at(&mut self, x: f32, y: f32, cap: &str, layer: usize, heard: Heard) -> f32 {
        let s = self.scale;
        let w = self.cap_width(cap);
        let r = Rect::new(x.round(), y.round(), w, 16.0 * s);
        if let Some(rect) = self.shown(r) {
            let cap = cap.to_string();
            self.caps.push(CapSeen { cap, rect, heard });
        }
        self.canvas.layer(layer);
        let pieces: &[&str] = match self.ground {
            Ground::Paper => &["keycap_dark"],
            Ground::Wood => &["keycap"],
        };
        // A cap is paper on wood and wood on paper: its letter stands on the cap.
        let ground = self.piece(r, pieces, BUTTON, Some(EDGE));
        self.canvas.layer(layer.max(LAYER_INK));
        let was = self.set_ground(ground);
        self.put_cap(Ink::Bone, r, cap);
        self.canvas.layer(LAYER_INK);
        self.note_in(SeenKind::Label, &crate::keys::spelled(cap), r, Style::Small);
        self.ground = was;
        w
    }

    /// The key cap of what does `action` in the game, in a control style on a platform (the
    /// action map's own word for it): for the HUD, whose keys the game hears. Returns its
    /// width; nothing is drawn where nothing does it.
    pub fn keycap_for(
        &mut self,
        x: f32,
        y: f32,
        action: crate::keys::Action,
        style: crate::keys::Style,
        platform: crate::keys::Platform,
    ) -> f32 {
        let cap = crate::keys::cap(action, style, platform);
        if cap.is_empty() {
            return 0.0;
        }
        self.cap_at(x, y, cap, LAYER_PLATES, Heard::InGame)
    }

    /// An icon square in `r`: the picture `key` if the atlas has it, else the glyph of its
    /// `kind` (the atlas's `kind/<kind>`), else a flat mark; never its name as text.
    pub fn icon(&mut self, r: Rect, key: Option<&str>, kind: &str, state: IconState) {
        let s = self.scale;
        let side = r.w.min(r.h);
        // A locked picture is dark enough for the padlock to read over it.
        let tint = match state {
            IconState::Ready | IconState::New => [1.0; 4],
            IconState::Off => [0.5, 0.5, 0.5, 1.0],
            IconState::Locked => [0.22, 0.22, 0.22, 1.0],
        };
        // A kind's glyph is a bone mark on nothing: on paper it is drawn in ink, and a
        // locked one is not drawn at all (the padlock alone says it, and reads).
        let mark = match (self.ground, state) {
            (Ground::Wood, _) => tint,
            (Ground::Paper, IconState::Off) => theme::ink_of(Ink::Off, Ground::Paper),
            (Ground::Paper, _) => theme::ink_of(Ink::Bone, Ground::Paper),
        };
        self.canvas.layer(LAYER_INK);
        let glyph = format!("kind/{kind}");
        let mut pictured = true;
        let shown = match key {
            Some(k) if self.canvas.icon(r.x, r.y, side, k, tint) => k.to_string(),
            _ if state == IconState::Locked => {
                pictured = false;
                glyph
            }
            _ => {
                if !self.canvas.icon(r.x, r.y, side, &glyph, mark) {
                    self.canvas.rect(r.x, r.y, side, side, WELL);
                    let m = (side * 0.3).round();
                    let mark = [0.45 * tint[0], 0.40 * tint[1], 0.34 * tint[2], 1.0];
                    self.canvas
                        .rect(r.x + m, r.y + m, side - 2.0 * m, side - 2.0 * m, mark);
                }
                glyph
            }
        };
        self.note(SeenKind::Image, &shown, Rect::new(r.x, r.y, side, side));
        if state == IconState::Locked {
            // The skin's padlock is 16 dots: at its own size where the icon has the room.
            let l = (16.0 * s).min(side);
            let at = Rect::new(
                (r.x + (side - l) * 0.5).round(),
                (r.y + (side - l) * 0.5).round(),
                l,
                l,
            );
            // The padlock is the off ink of wood: right over a darkened picture anywhere;
            // alone on paper it takes the paper's ink.
            let lock = match (self.ground, pictured) {
                (Ground::Paper, false) => theme::ink_of(Ink::Dim, Ground::Paper),
                _ => [1.0; 4],
            };
            if !self.canvas.image(at.x, at.y, at.w, at.h, "lock", lock) {
                // A padlock in two strokes: the body, and the shackle over it.
                let body = Rect::new(at.x, at.y + l * 0.45, l, l * 0.55);
                self.canvas.rect(body.x, body.y, body.w, body.h, FAINT);
                self.outline(Rect::new(at.x + l * 0.2, at.y, l * 0.6, l * 0.6), FAINT);
            }
        }
        if state == IconState::New {
            let rim = Rect::new(r.x, r.y, side, side);
            self.outline(rim, FOCUS);
            self.outline(rim.inset(s), FOCUS);
        }
    }

    /// The height of a cell with its name plate under it (`Ui::cell`): the box and two
    /// lines of small print.
    pub fn cell_height(&self, side: f32) -> f32 {
        side + 4.0 * self.scale + 2.0 * self.line_of(Style::Small)
    }

    /// A cell of the hotbar: a box `side` square at `(x, y)` with the icon, the key's cap
    /// on its corner, the count, the cooldown, the note on its foot, and under it the name on
    /// a plate (two lines at most, never cut inside a word). Returns whether it was pressed (a
    /// click, a tap, Enter); a locked or off one is not.
    pub fn cell(&mut self, id: &Id, x: f32, y: f32, side: f32, v: &CellView<'_>) -> bool {
        let s = self.scale;
        let r = Rect::new(x.round(), y.round(), side, side);
        let (_, down, pressed, focused) = self.press(id, r);
        let off = matches!(v.state, IconState::Locked | IconState::Off);
        // A cell and its name plate are wood wherever the bar stands.
        let was = self.set_ground(Ground::Wood);
        self.canvas.layer(LAYER_PLATES);
        let pieces: &[&str] = match (v.state, v.next) {
            (IconState::New, _) => &["cell_new", "cell"],
            (_, true) => &["cell_next", "cell"],
            (IconState::Locked, _) => &["cell_locked", "cell"],
            _ => &["cell"],
        };
        self.piece(r, pieces, WELL, Some(EDGE));
        if v.next || focused || down {
            self.outline(r, FOCUS);
        }
        self.icon(r.inset(3.0 * s), v.icon, v.kind, v.state);
        if let Some((part, secs)) = v.cooling {
            let inner = r.inset(3.0 * s);
            let h = (inner.h * part.clamp(0.0, 1.0)).round();
            self.canvas
                .rect(inner.x, inner.y, inner.w, h, [0.04, 0.03, 0.02, 0.72]);
            self.put(Style::Head, Ink::Bone, r, secs);
        }
        if let Some(n) = v.count.filter(|n| *n > 1) {
            let words = format!("×{n}");
            let w = self.measure(Style::Small, &words);
            let at = Rect::new(r.x + r.w - w - 3.0 * s, r.y + r.h - 11.0 * s, w, 9.0 * s);
            self.put(Style::Small, Ink::Bone, at, &words);
        }
        if !v.cap.is_empty() {
            let (x, y) = (r.x - 4.0 * s, r.y - 5.0 * s);
            self.cap_at(x, y, v.cap, LAYER_OVER, Heard::InGame);
        }
        if !v.note.is_empty() {
            self.cell_note(r, v);
        }
        // The name, whole: two lines at most, on a plate of its own under the box.
        let line = self.line_of(Style::Small);
        let wide = side + 12.0 * s;
        let mut lines = wrap_measured(v.name, wide - 4.0 * s, |t| self.measure(Style::Small, t));
        lines.truncate(2);
        // A dot of the plate's own above and below the words.
        let plate = Rect::new(
            r.x - 6.0 * s,
            r.y + r.h + 2.0 * s,
            wide,
            line * lines.len() as f32 + 2.0 * s,
        );
        self.canvas.layer(LAYER_PLATES);
        self.piece(plate, &["plate"], PLATE, None);
        self.canvas.layer(LAYER_INK);
        let ink = if off { Ink::Dim } else { Ink::Bone };
        for (i, l) in lines.iter().enumerate() {
            let at = Rect::new(plate.x, plate.y + s + line * i as f32, plate.w, line);
            self.put(Style::Small, ink, at, l);
            // The name is on the record where it is drawn (the contrast probe reads the
            // picture there), the box below as the thing pressed.
            self.note_in(SeenKind::Label, l, at, Style::Small);
        }
        // (An off cell's box has no words of its own for a script to find it by.)
        let kind = if off { SeenKind::Off } else { SeenKind::Cell };
        self.note_widget(kind, id, v.name, r, off, false);
        self.ground = was;
        pressed && !off
    }

    /// Whether `words` fit a cell of `side` as its note: in small print's own face, a
    /// finger's frame too (the box is what it is).
    pub fn cell_note_fits(&self, side: f32, words: &str) -> bool {
        let has_text = self.canvas.has_face(crate::ui::FaceId::Text);
        let (face, part) = theme::face_of(Style::Small, has_text, has_text);
        let wide = self
            .canvas
            .width_in(face, (self.scale * part).max(1.0), words);
        wide <= side - 6.0 * self.scale
    }

    /// A cell's note on a dark band along the foot of its box `r`, clear of the padlock.
    fn cell_note(&mut self, r: Rect, v: &CellView<'_>) {
        let s = self.scale;
        let finger = std::mem::replace(&mut self.touch, false);
        let h = 11.0 * s;
        let at = Rect::new(r.x + 3.0 * s, r.y + r.h - 3.0 * s - h, r.w - 6.0 * s, h);
        self.canvas.layer(LAYER_INK);
        self.canvas.rect(at.x, at.y, at.w, at.h, NOTE);
        let ink = if v.next { Ink::Gold } else { Ink::Dim };
        self.put(Style::Small, ink, at, v.note);
        self.note_in(SeenKind::Label, v.note, at, Style::Small);
        self.touch = finger;
    }

    /// A value between a minus and a plus (`<id>.minus`, `<id>.plus`), each off for a
    /// reason or on. Returns -1, 0 or +1.
    pub fn stepper(
        &mut self,
        id: &Id,
        r: Rect,
        value: &str,
        minus_off: Option<&str>,
        plus_off: Option<&str>,
    ) -> i32 {
        let side = r.h;
        let minus = Rect::new(r.x, r.y, side, side);
        let plus = Rect::new(r.x + r.w - side, r.y, side, side);
        let mid = Rect::new(r.x + side, r.y, (r.w - 2.0 * side).max(0.0), r.h);
        let mut step = 0;
        // The marks are bars, not glyphs: a minus sign of the text face is eight pixels.
        let (less, more) = (Id::of(id, "minus"), Id::of(id, "plus"));
        if self.pressed_button(&less, minus, "−", Inside::Minus, minus_off, Look::Plain) {
            step -= 1;
        }
        if self.pressed_button(&more, plus, "+", Inside::Plus, plus_off, Look::Plain) {
            step += 1;
        }
        self.canvas.layer(LAYER_INK);
        self.put(Style::Head, Ink::Bone, mid, value);
        self.claim(id);
        self.note_widget(SeenKind::Label, id, value, mid, false, false);
        step
    }

    /// One of a few, side by side in equal parts (`(key, words)`; an option's id is
    /// `<id>.<key>`). Returns whether another was picked.
    pub fn segmented(
        &mut self,
        id: &Id,
        r: Rect,
        options: &[(&str, &str)],
        picked: &mut usize,
    ) -> bool {
        let before = *picked;
        let cells = Row::new(r, 0.0).split(options.len());
        for (i, ((key, words), at)) in options.iter().zip(cells).enumerate() {
            let option = Id::of(id, key);
            let (hot, down, pressed, focused) = self.press(&option, at);
            if pressed {
                *picked = i;
            }
            let on = i == *picked;
            self.canvas.layer(LAYER_PLATES);
            // The picked one stands out from its ground: paper on wood, wood on paper.
            let (pieces, flat): (&[&str], _) = match (self.ground, on, down, hot) {
                (Ground::Wood, true, ..) => (&["seg_on"], PICKED),
                (Ground::Paper, true, ..) => (&["seg_on_paper", "seg_on"], PICKED),
                (Ground::Paper, false, ..) => (&["seg_paper", "seg"], BUTTON),
                (Ground::Wood, false, true, _) => (&["seg"], BUTTON_DOWN),
                (Ground::Wood, false, false, true) => (&["seg"], BUTTON_HOT),
                _ => (&["seg"], BUTTON),
            };
            let ground = self.piece(at, pieces, flat, Some(EDGE));
            if focused {
                self.outline(at, FOCUS);
            }
            self.canvas.layer(LAYER_INK);
            let was = self.set_ground(ground);
            self.put(Style::Text, Ink::Bone, at, words);
            self.note_widget(SeenKind::Check, &option, words, at, false, on);
            self.ground = was;
        }
        *picked != before
    }

    /// A press anywhere on `r`, which somebody else drew (a card that picks what its head
    /// says): nothing is drawn here and the keyboard does not stop at it. `words` is what
    /// the record says of it.
    pub fn pressed_on(&mut self, id: &Id, r: Rect, words: &str) -> bool {
        self.claim(id);
        let (_, _, click) = self.clicked(id.as_str(), r);
        if click {
            self.state.presses += 1;
        }
        self.note_widget(SeenKind::Row, id, words, r, false, false);
        click
    }

    /// `n` of `of` pips lit, from the left of `r` (a pip is 14 by 7 dots, 2 apart: the
    /// skin's picture at its own size).
    pub fn pips(&mut self, r: Rect, n: usize, of: usize) {
        let s = self.scale;
        let (w, h) = (14.0 * s, 7.0 * s);
        let y = (r.y + (r.h - h) * 0.5).round();
        self.canvas.layer(LAYER_PLATES);
        for i in 0..of {
            let on = i < n;
            let x = r.x + i as f32 * (w + 2.0 * s);
            let piece = if on { "pip_on" } else { "pip" };
            if !self.canvas.image(x, y, w, h, piece, [1.0; 4]) {
                self.canvas.rect(x, y, w, h, if on { FOCUS } else { WELL });
                self.outline(Rect::new(x, y, w, h), EDGE);
            }
        }
        self.canvas.layer(LAYER_INK);
        self.note(SeenKind::Image, &format!("pips/{n}/{of}"), r);
    }

    /// A bar with its label to the left and its value to the right, both on the ground and
    /// not on the fill (`label` 17 dots wide when there is one); `tick` marks a point on
    /// the track (the body's base on a points bar).
    pub fn meter(
        &mut self,
        r: Rect,
        label: &str,
        part: f32,
        value: &str,
        fill: [f32; 4],
        tick: Option<f32>,
    ) {
        let s = self.scale;
        let mut room = r;
        let (face, scale) = self.face_of(Style::Small);
        let (_, ascent) = self.canvas.metrics(face);
        let ty = (r.y + (r.h - ascent * scale) * 0.5).round();
        if !label.is_empty() {
            let at = room.cut_left(17.0 * s);
            self.text(Style::Small, Ink::Dim, at.x, ty, label);
        }
        if !value.is_empty() {
            let w = self.measure(Style::Small, value);
            let at = room.cut_right(w + 4.0 * s);
            self.text(Style::Small, Ink::Bone, at.x + 4.0 * s, ty, value);
        }
        let h = (9.0 * s).min(room.h);
        let track = Rect::new(room.x, (room.y + (room.h - h) * 0.5).round(), room.w, h);
        self.canvas.layer(LAYER_PLATES);
        let pieces: &[&str] = match self.ground {
            Ground::Paper => &["bar_track_paper", "bar_track"],
            Ground::Wood => &["bar_track"],
        };
        self.piece(track, pieces, [0.0, 0.0, 0.0, 0.55], None);
        let inner = track.inset(s);
        let w = (inner.w * part.clamp(0.0, 1.0)).round();
        if w > 0.0
            && !self
                .canvas
                .image(inner.x, inner.y, w, inner.h, "bar_fill", fill)
        {
            self.canvas.rect(inner.x, inner.y, w, inner.h, fill);
        }
        if w > 0.0 {
            // The fill's lit upper edge, as every bar of the skin has it.
            self.canvas.rect(inner.x, inner.y, w, 2.0 * s, theme::SHINE);
        }
        if let Some(t) = tick {
            // The skin's tick at its own size (1 by 4 dots), on the track's upper edge.
            let x = (inner.x + inner.w * t.clamp(0.0, 1.0)).round();
            if !self
                .canvas
                .image(x, track.y - s, s, 4.0 * s, "bar_tick", [1.0; 4])
            {
                self.canvas.rect(x, track.y - s, s, track.h + 2.0 * s, TEXT);
            }
        }
        self.canvas.layer(LAYER_INK);
    }

    /// Rows of one's own drawing: `n` rows each `row_h` high in `r`, scrolled by the wheel
    /// and kept in view when the selection moves; a press picks, the arrows move the
    /// selection while the list has the keyboard, Enter activates. Hands back the rows in
    /// view (index and rectangle) to draw into; a row's id is `<id>.<n>`.
    pub fn rows(
        &mut self,
        id: &Id,
        r: Rect,
        n: usize,
        row_h: f32,
        selected: &mut usize,
    ) -> (Vec<(usize, Rect)>, ListEvent) {
        self.claim(id);
        // By key where `row_keys` gave them (`travel.row.town`), else by number.
        let keys = std::mem::take(&mut self.keys);
        let ids = Self::ids_of(id, n, |i| keys.get(i).map_or("", String::as_str));
        let key = id.as_str().to_string();
        let focused = self.focusable(&key);
        let room = ((r.h / row_h.max(1.0)).floor() as usize).max(1);
        let mut first = *self.state.scrolls.get(&key).unwrap_or(&0);
        let mut event = ListEvent::None;
        let before = *selected;
        let hot = self.over(r);
        if hot && self.input.pressed {
            self.state.focus = Some(key.clone());
        }
        if focused && n > 0 {
            while self.key(Key::Up) {
                *selected = if *selected == NONE {
                    n - 1
                } else {
                    selected.saturating_sub(1)
                };
            }
            while self.key(Key::Down) {
                *selected = if *selected == NONE {
                    0
                } else {
                    (*selected + 1).min(n - 1)
                };
            }
            if *selected != NONE && self.key(Key::Enter) {
                event = ListEvent::Activated;
            }
        }
        if hot && self.input.wheel != 0.0 {
            let turn = -self.input.wheel.round() as i64;
            first = (first as i64 + turn).clamp(0, n.saturating_sub(room) as i64) as usize;
        }
        if *selected != before && *selected != NONE {
            if *selected < first {
                first = *selected;
            } else if *selected >= first + room {
                first = *selected + 1 - room;
            }
        }
        first = first.min(n.saturating_sub(room));
        let mut out = Vec::new();
        for (i, row_id) in ids.iter().enumerate().take(first + room).skip(first) {
            let at = Rect::new(r.x, r.y + (i - first) as f32 * row_h, r.w, row_h);
            if self.input.pressed && self.over(at) {
                *selected = i;
            }
            let on = *selected == i;
            if on {
                self.canvas.layer(LAYER_PLATES);
                let pieces: &[&str] = match self.ground {
                    Ground::Paper => &["row_on_paper", "row_on"],
                    Ground::Wood => &["row_on"],
                };
                self.piece(at, pieces, PICKED, None);
                if focused {
                    self.outline(at, FOCUS);
                }
                self.canvas.layer(LAYER_INK);
            }
            self.note_widget(SeenKind::Row, row_id, "", at, false, on);
            out.push((i, at));
        }
        self.state.scrolls.insert(key, first);
        if *selected != before && event == ListEvent::None {
            event = ListEvent::Picked;
        }
        (out, event)
    }

    /// How far the content of `r`, `content_h` high, is scrolled down, in pixels: moved by
    /// the wheel over `r`, kept under the id, shown by a bar at the right edge when the
    /// content is taller. It cuts nothing by itself: `Ui::scrolled` does both, `Ui::rows`
    /// hands out whole rows only.
    pub fn scroll(&mut self, id: &Id, r: Rect, content_h: f32) -> f32 {
        let s = self.scale;
        self.claim(id);
        let key = id.as_str().to_string();
        let most = (content_h - r.h).max(0.0);
        let mut at = *self.state.scrolls.get(&key).unwrap_or(&0) as f32;
        if self.over(r) && self.input.wheel != 0.0 {
            at -= self.input.wheel * 3.0 * self.line();
        }
        at = at.clamp(0.0, most).round();
        self.state.scrolls.insert(key, at as usize);
        if most > 0.0 {
            let rail = Rect::new(r.x + r.w - 5.0 * s, r.y, 4.0 * s, r.h);
            let knob_h = (r.h * r.h / content_h).max(8.0 * s);
            let knob = Rect::new(rail.x, r.y + (r.h - knob_h) * at / most, rail.w, knob_h);
            self.canvas.layer(LAYER_INK);
            let (rails, knobs): (&[&str], &[&str]) = match self.ground {
                Ground::Paper => (
                    &["scroll_rail_paper", "scroll_rail"],
                    &["scroll_knob_paper", "scroll_knob"],
                ),
                Ground::Wood => (&["scroll_rail"], &["scroll_knob"]),
            };
            self.piece(rail, rails, WELL, None);
            self.piece(knob, knobs, EDGE, None);
        }
        at
    }

    /// Content taller than its place: scrolled by the wheel over `r` (`Ui::scroll`) and cut
    /// to `r`. `draw` gets where the content now lies in the frame (its top above `r`'s
    /// when scrolled down; narrower than `r` by the bar when there is one): draw all of
    /// it from there, what is out of sight is not shown, not pressed and not on the record.
    pub fn scrolled(
        &mut self,
        id: &Id,
        r: Rect,
        content_h: f32,
        draw: impl FnOnce(&mut Self, Rect),
    ) {
        let off = self.scroll(id, r, content_h);
        let bar = if content_h > r.h {
            6.0 * self.scale
        } else {
            0.0
        };
        let view = Rect::new(r.x, r.y, r.w - bar, r.h);
        self.clipped(view, |ui| {
            draw(ui, Rect::new(view.x, view.y - off, view.w, content_h))
        });
    }

    /// The lead button of a screen (Log in, Next, Begin, Play: one a screen): gold, its
    /// words in `Style::Head` and in ink, an inner line when it has the keyboard. `off`
    /// is why it cannot be pressed now, said beside it (`tip_on`: rest, hold or focus).
    /// 30 dots high in the mockups.
    pub fn button_lead(&mut self, id: &Id, r: Rect, words: &str, off: Option<&str>) -> bool {
        self.pressed_button(id, r, words, Inside::Words, off, Look::Lead)
    }

    /// The lead button with the key that presses it after its words ("Go [Enter]"):
    /// `cap` is the action map's word (`keys::cap(action, style, platform)`).
    pub fn button_lead_key(
        &mut self,
        id: &Id,
        r: Rect,
        words: &str,
        cap: &str,
        off: Option<&str>,
    ) -> bool {
        self.pressed_button(id, r, words, Inside::Cap(cap), off, Look::Lead)
    }

    /// A plain button with the key that presses it after its words ("Close [Esc]").
    pub fn button_key(
        &mut self,
        id: &Id,
        r: Rect,
        words: &str,
        cap: &str,
        off: Option<&str>,
    ) -> bool {
        self.pressed_button(id, r, words, Inside::Cap(cap), off, Look::Plain)
    }

    /// A row of a menu: its words at the left, the key that does the same at the right
    /// (`None`: no cap).
    pub fn button_row(
        &mut self,
        id: &Id,
        r: Rect,
        words: &str,
        cap: Option<&str>,
        off: Option<&str>,
    ) -> bool {
        let inside = Inside::Row(cap.unwrap_or(""));
        self.pressed_button(id, r, words, inside, off, Look::Plain)
    }

    /// One button for all of the above: the piece by its look and state, what is inside
    /// laid out, the reason beside it when off, the record. **The key drawn inside it presses
    /// it**: no screen has to listen for it, and none can forget to.
    fn pressed_button(
        &mut self,
        id: &Id,
        r: Rect,
        words: &str,
        inside: Inside<'_>,
        off: Option<&str>,
        look: Look,
    ) -> bool {
        let s = self.scale;
        // (A finger has no keys: what does the same under one is a word, and no cap.)
        let inside = match inside {
            Inside::Cap(_) if self.touch => Inside::Words,
            Inside::Row(_) if self.touch => Inside::Row(""),
            inside => inside,
        };
        let (mut pressed, mut focused, mut state) = (false, false, 3);
        if off.is_none() {
            let (hot, down, press, focus) = self.press(id, r);
            (pressed, focused) = (press, focus);
            if let Inside::Cap(cap) | Inside::Row(cap) = inside
                && !pressed
                && !cap.is_empty()
                && self.hears(cap)
                && self.cap_pressed(id, cap)
            {
                self.state.presses += 1;
                pressed = true;
            }
            state = match (down, hot) {
                (true, _) => 2,
                (false, true) => 1,
                _ => 0,
            };
        } else {
            self.claim(id);
        }
        // What is drawn of the cap: the key's, or the pad's control that presses it (the
        // press above was heard by the key's own).
        let inside = match inside {
            Inside::Cap(cap) => Inside::Cap(self.drawn_cap(cap)),
            Inside::Row(cap) => Inside::Row(self.drawn_cap(cap)),
            inside => inside,
        };
        let (piece, style, flat) = match look {
            Look::Lead => (LEAD[state], Style::Head, BUTTON),
            Look::Plain => (
                PLAIN[state],
                Style::Text,
                [BUTTON, BUTTON_HOT, BUTTON_DOWN, BUTTON][state],
            ),
        };
        self.canvas.layer(LAYER_PLATES);
        let ground = self.piece(r, &[piece], flat, Some(EDGE));
        let was = self.set_ground(ground);
        if focused {
            // Gold on gold would not show: on the lead button the line is the words' ink,
            // two dots in.
            match look {
                Look::Lead => self.outline(r.inset(2.0 * s), theme::ink_of(Ink::Bone, ground)),
                Look::Plain => self.outline(r, FOCUS),
            }
        }
        self.canvas.layer(LAYER_INK);
        // The lead's off piece is dull gold: its words stay in ink (the off ink is 2 to 1
        // on it). A plain button that is off writes in the off ink.
        let ink = match (look, off) {
            (Look::Plain, Some(_)) => Ink::Off,
            _ => Ink::Bone,
        };
        self.button_inside(r, words, inside, style, ink);
        self.ground = was;
        match off {
            None => self.note_widget(SeenKind::Button, id, words, r, false, false),
            Some(why) if !why.is_empty() => {
                self.tip_on(id, r, Side::Above, || vec![(why.to_string(), TEXT)]);
                let said = format!("{words} (off: {why})");
                self.note_widget(SeenKind::Label, id, &said, r, true, false);
            }
            Some(_) => self.note_widget(SeenKind::Off, id, words, r, true, false),
        }
        pressed
    }

    /// What a kit button holds, laid out in `r` on the ground already set.
    fn button_inside(&mut self, r: Rect, words: &str, inside: Inside<'_>, style: Style, ink: Ink) {
        let s = self.scale;
        let cap_y = r.y + (r.h - 16.0 * s) * 0.5;
        match inside {
            // (No key does it here: under fingers none has a cap.)
            Inside::Words | Inside::Cap("") => self.put(style, ink, r, words),
            Inside::Minus | Inside::Plus => {
                let color = theme::ink_of(ink, self.ground);
                let (cx, cy) = r.centre();
                let (long, thick) = (8.0 * s, 2.0 * s);
                let (x, y) = ((cx - long * 0.5).round(), (cy - thick * 0.5).round());
                self.canvas.rect(x, y, long, thick, color);
                if matches!(inside, Inside::Plus) {
                    let (x, y) = ((cx - thick * 0.5).round(), (cy - long * 0.5).round());
                    self.canvas.rect(x, y, thick, long, color);
                }
            }
            Inside::Cap(cap) => {
                // Words and cap together in the middle, the cap after the words.
                let (gap, cw) = (5.0 * s, self.cap_width(cap));
                let ww = self.measure(style, words);
                let x = (r.x + (r.w - ww - gap - cw) * 0.5).round();
                self.put(style, ink, Rect::new(x, r.y, ww, r.h), words);
                self.cap_inside(x + ww + gap, cap_y, cap);
            }
            Inside::Row(cap) => {
                let (face, scale) = self.face_of(style);
                let (_, ascent) = self.canvas.metrics(face);
                let y = (r.y + (r.h - ascent * scale) * 0.5).round();
                let color = theme::ink_of(ink, self.ground);
                self.canvas
                    .text_in(face, r.x + 8.0 * s, y, scale, color, words);
                if !cap.is_empty() {
                    let cw = self.cap_width(cap);
                    self.cap_inside(r.x + r.w - 6.0 * s - cw, cap_y, cap);
                }
            }
        }
    }

    /// The cap in a button, which hears it (`pressed_button`); its place stays empty while a
    /// text field takes the letters.
    fn cap_inside(&mut self, x: f32, y: f32, cap: &str) {
        if self.hears(cap) {
            self.cap_at(x, y, cap, LAYER_PLATES, Heard::Here);
        }
    }

    /// A chip: a few words on a small plate of their own, lined green or red (a status
    /// that helps or harms, a mark on a row: "your next stage"). At `(x, y)`, 13 dots
    /// high; returns its width.
    pub fn chip(&mut self, x: f32, y: f32, words: &str, good: bool) -> f32 {
        let s = self.scale;
        let w = self.measure(Style::Small, words) + 8.0 * s;
        let r = Rect::new(x.round(), y.round(), w, 13.0 * s);
        self.canvas.layer(LAYER_PLATES);
        let piece = if good { "chip_good" } else { "chip_bad" };
        let edge = if good { GOOD } else { WARN };
        let ground = self.piece(r, &[piece], PLATE, Some(edge));
        self.canvas.layer(LAYER_INK);
        let was = self.set_ground(ground);
        self.put(Style::Small, Ink::Bone, r, words);
        self.note_in(SeenKind::Label, words, r, Style::Small);
        self.ground = was;
        w
    }

    /// Words in a style and an ink, wrapped at words into `r`: a sentence on a card, a
    /// description. Each line is on the record; a line that does not fit `r`'s height is
    /// not drawn and the text counts as cut (`UiState::clipped`: a layout test fails on
    /// it). Returns the height used. `r.h` of 0: as tall as it needs.
    pub fn words(&mut self, style: Style, ink: Ink, r: Rect, text: &str) -> f32 {
        let lines = wrap_measured(text, r.w, |t| self.measure(style, t));
        let line = self.line_of(style);
        for (i, l) in lines.iter().enumerate() {
            let y = r.y + line * i as f32;
            if r.h > 0.0 && y + line > r.y + r.h + 0.5 {
                self.clipped.push(text.to_string());
                return line * i as f32;
            }
            self.text(style, ink, r.x, y, l);
        }
        line * lines.len() as f32
    }

    /// A hairline between the parts of a window or a card, in the ground's own line
    /// colour: along the top of `r` when it is wider than tall, else down its left.
    pub fn rule(&mut self, r: Rect) {
        let s = self.scale;
        let color = match self.ground {
            Ground::Wood => EDGE,
            Ground::Paper => theme::palette::PAPER_EDGE,
        };
        self.canvas.layer(LAYER_PLATES);
        if r.w >= r.h {
            self.canvas.rect(r.x, r.y, r.w, s, color);
        } else {
            self.canvas.rect(r.x, r.y, s, r.h, color);
        }
        self.canvas.layer(LAYER_INK);
    }

    /// The steps of a thing done in order (creation's three), across `r`: those before
    /// `at` done, `at` lit, the rest to come. A done one is a button that leads back to it
    /// (returned: which); one to come has no frame and is in the off ink. Each is on the
    /// record as `<id>.<n>`, the lit one picked. (Until 2026-12-25 none was pressed, though
    /// the done ones looked it: a player went back to take another body, and had not.)
    pub fn steps(&mut self, id: &Id, r: Rect, steps: &[&str], at: usize) -> Option<usize> {
        self.claim(id);
        let s = self.scale;
        // Each step as wide as its words ask, the room shared out by that; words wider
        // than their share count as cut (a layout test fails on it).
        let said: Vec<String> = steps
            .iter()
            .enumerate()
            .map(|(i, words)| format!("{} {words}", i + 1))
            .collect();
        let needs: Vec<f32> = said
            .iter()
            .map(|w| self.measure(Style::Text, w) + 12.0 * s)
            .collect();
        let parts = Row::new(r, 2.0 * s).weights(&needs);
        let mut back = None;
        for (i, (words, part)) in said.iter().zip(parts).enumerate() {
            if needs[i] - 8.0 * s > part.w {
                self.clipped.push(words.clone());
            }
            let step = id.n_of(i);
            // The lit step is gold and carries ink; the others are wood.
            let (piece, ground, ink) = match i.cmp(&at) {
                std::cmp::Ordering::Less => ("step_done", Ground::Wood, Ink::Bone),
                std::cmp::Ordering::Equal => ("step_on", Ground::Paper, Ink::Bone),
                std::cmp::Ordering::Greater => ("step", Ground::Wood, Ink::Off),
            };
            let mut lit = i == at;
            if i < at {
                let (hot, _, pressed, focused) = self.press(&step, part);
                lit = hot || focused;
                back = pressed.then_some(i).or(back);
            } else {
                self.ids.push(step.as_str().to_string());
            }
            self.canvas.layer(LAYER_PLATES);
            let skinned = self
                .canvas
                .frame(part.x, part.y, part.w, part.h, piece, s, [1.0; 4]);
            if !skinned {
                self.canvas.rect(part.x, part.y, part.w, part.h, WELL);
            }
            if !skinned || (lit && i < at) {
                self.outline(part, if lit { FOCUS } else { EDGE });
            }
            self.canvas.layer(LAYER_INK);
            let was = self.set_ground(if skinned { ground } else { Ground::Wood });
            self.put(Style::Text, ink, part, words);
            let kind = if i < at {
                SeenKind::Button
            } else {
                SeenKind::Label
            };
            self.note_widget(kind, &step, words, part, i > at, i == at);
            self.ground = was;
        }
        back
    }

    /// Dim what is behind a card: draw it before the card.
    pub fn dim(&mut self) {
        let (w, h) = self.size();
        self.dimmed = true;
        self.canvas.layer(LAYER_PLATES);
        self.canvas.rect(0.0, 0.0, w, h, [0.05, 0.03, 0.02, 0.45]);
        self.canvas.layer(LAYER_INK);
    }

    /// A dotted line from `a` to `b`: a dot of two dots a side every `step` pixels (the
    /// journey map's path).
    pub fn dots(&mut self, a: (f32, f32), b: (f32, f32), step: f32, color: [f32; 4]) {
        let d = 2.0 * self.scale;
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len = (dx * dx + dy * dy).sqrt();
        let n = (len / step.max(1.0)).floor() as usize;
        self.canvas.layer(LAYER_PLATES);
        for i in 0..=n {
            let t = if len > 0.0 {
                i as f32 * step / len
            } else {
                0.0
            };
            let (x, y) = (a.0 + dx * t, a.1 + dy * t);
            self.canvas
                .rect((x - d * 0.5).round(), (y - d * 0.5).round(), d, d, color);
        }
        self.canvas.layer(LAYER_INK);
    }
}

/// A piece of a cap: its words, or a picture of a pad's control (`picture`).
#[cfg(not(target_arch = "wasm32"))]
enum CapRun<'c> {
    Words(&'c str),
    Picture(u8, [u8; 7]),
}

/// A cap cut into its words and its pictures: "R1+\u{25a1}" is the words `R1+` and a square.
#[cfg(not(target_arch = "wasm32"))]
fn cap_runs(cap: &str) -> Vec<CapRun<'_>> {
    let mut runs = Vec::new();
    let mut from = 0;
    for (i, c) in cap.char_indices() {
        if let Some((dots, rows)) = picture(c) {
            if from < i {
                runs.push(CapRun::Words(&cap[from..i]));
            }
            runs.push(CapRun::Picture(dots, rows));
            from = i + c.len_utf8();
        }
    }
    if from < cap.len() {
        runs.push(CapRun::Words(&cap[from..]));
    }
    runs
}

/// The pictures of a pad's face buttons and d-pad (MODES.md 18), which no face of the
/// bundle holds: how many dots wide, and seven rows of dots, the high bit the left one.
/// Cross, Circle, Square, Triangle; up, down, left, right.
#[cfg(not(target_arch = "wasm32"))]
fn picture(c: char) -> Option<(u8, [u8; 7])> {
    Some(match c {
        '\u{2715}' => (
            7,
            [
                0b1000001, 0b0100010, 0b0010100, 0b0001000, 0b0010100, 0b0100010, 0b1000001,
            ],
        ),
        '\u{25cb}' => (
            7,
            [
                0b0011100, 0b0100010, 0b1000001, 0b1000001, 0b1000001, 0b0100010, 0b0011100,
            ],
        ),
        '\u{25a1}' => (
            7,
            [
                0b1111111, 0b1000001, 0b1000001, 0b1000001, 0b1000001, 0b1000001, 0b1111111,
            ],
        ),
        '\u{25b3}' => (
            7,
            [
                0b0001000, 0b0010100, 0b0010100, 0b0100010, 0b0100010, 0b1000001, 0b1111111,
            ],
        ),
        '\u{25b2}' => (7, [0, 0, 0b0001000, 0b0011100, 0b0111110, 0b1111111, 0]),
        '\u{25bc}' => (7, [0, 0, 0b1111111, 0b0111110, 0b0011100, 0b0001000, 0]),
        '\u{25c0}' => (4, [0b0001, 0b0011, 0b0111, 0b1111, 0b0111, 0b0011, 0b0001]),
        '\u{25b6}' => (4, [0b1000, 0b1100, 0b1110, 0b1111, 0b1110, 0b1100, 0b1000]),
        _ => return None,
    })
}
