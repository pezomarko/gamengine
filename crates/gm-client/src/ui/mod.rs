//! The toolkit the screens are made of (CLIENT.md 3, LOOK.md 2). Immediate mode: a screen is
//! a function that runs every frame, lays its widgets out and learns at once what was
//! clicked. Nothing is kept between frames but the focus, the carets, the scroll positions,
//! a drag and what the last frame showed. Everything is drawn with a few primitives (a
//! rectangle, a line of text, a piece of the skin, an icon, a wedge), each with a plain
//! fallback, so the toolkit runs against the HUD with or without a bundle and, in tests,
//! against a recorder.

use std::collections::HashMap;

use winit::keyboard::KeyCode;

use crate::font::{self, GLYPH_H};
pub use crate::hud::FaceId;
use crate::keys;

mod id;
pub use id::Id;
mod layout;
pub use layout::*;
mod record;
pub use record::*;
mod theme;
pub use theme::*;
mod text;
pub use text::*;
mod fields;
#[cfg(not(target_arch = "wasm32"))]
mod gallery;
#[cfg(not(target_arch = "wasm32"))]
pub use gallery::gallery;
mod grid;
mod kit;
// The kit's types (`IconState`, `CellView`, `Window`): the screens' packages are its users.
#[allow(unused_imports)]
pub use kit::*;
mod lists;
mod measure;
pub use measure::Reach;
mod tips;
pub use tips::Side;
mod widgets;

/// What the toolkit draws with. The pictures are optional: a canvas without them (the
/// test recorder, a client without a bundle) answers `false` and the toolkit draws the
/// plain thing instead (LOOK.md 1.2).
pub trait Canvas {
    /// The frame's size in pixels.
    fn size(&self) -> (f32, f32);
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: [f32; 4]);
    /// Text in the small face, its top left at `(x, y)`.
    fn text(&mut self, x: f32, y: f32, scale: f32, color: [f32; 4], text: &str);
    /// Text in `face`, the top of its line at `(x, y)`.
    fn text_in(&mut self, face: FaceId, x: f32, y: f32, scale: f32, color: [f32; 4], text: &str) {
        let _ = face;
        self.text(x, y, scale, color, text);
    }
    fn width_in(&self, face: FaceId, scale: f32, text: &str) -> f32 {
        let _ = face;
        font::text_width(scale, text)
    }
    /// A face's line height and ascent in dots.
    fn metrics(&self, face: FaceId) -> (f32, f32) {
        let _ = face;
        (GLYPH_H + 2.0, GLYPH_H)
    }
    fn has_face(&self, face: FaceId) -> bool {
        face == FaceId::Small
    }
    /// A piece of the skin stretched to the rectangle; `false` when there is none.
    fn image(&mut self, x: f32, y: f32, w: f32, h: f32, piece: &str, color: [f32; 4]) -> bool {
        let _ = (x, y, w, h, piece, color);
        false
    }
    /// A nine-slice of the skin; `false` when there is none.
    #[allow(clippy::too_many_arguments)]
    fn frame(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        piece: &str,
        scale: f32,
        color: [f32; 4],
    ) -> bool {
        let _ = (x, y, w, h, piece, scale, color);
        false
    }
    /// An icon by key, `side` pixels square; `false` when there is none.
    fn icon(&mut self, x: f32, y: f32, side: f32, key: &str, color: [f32; 4]) -> bool {
        let _ = (x, y, side, key, color);
        false
    }
    /// Everything after this goes to layer `n` (LOOK.md 2.1).
    fn layer(&mut self, n: usize) {
        let _ = n;
    }
    /// Everything after this is cut to `r` (`None`: to nothing). `Ui::clipped` is its user.
    fn clip(&mut self, r: Option<Rect>) {
        let _ = r;
    }
    /// A dry run begins (`true`) or ends (`false`): between the two the canvas draws
    /// nothing and keeps how far right and down it was asked to draw (a `measure::Reach`
    /// does it: a rect, a picture and a piece reach their far corner, a text its width
    /// and its face's line; every picture and piece counts as there). Ending gives that
    /// reach. `Ui::dry_run` is its user.
    fn measure(&mut self, on: bool) -> (f32, f32);
}

/// The layers (LOOK.md 2.1): plates, bodies drawn into the screen, ink, what is over it
/// all (a tooltip, a dragged icon); the fifth is the cursor's, for when one is drawn.
pub const LAYER_PLATES: usize = 0;
pub const LAYER_INK: usize = 2;
pub const LAYER_OVER: usize = 3;

/// Lines of a tooltip: text and colour.
pub type TipLines = Vec<(String, [f32; 4])>;

/// A drag of this many units across the paperdoll turns the body once around.
pub const TURN_DOTS: f32 = 240.0;

/// The tallest panel any screen draws, in units (the trade window with its three grids;
/// the inventory with its grid and equip panel is 335, the new character's 283).
pub const PANEL_HIGH: f32 = 360.0;
/// A row of people (`Ui::row_faces`) in dots: a head of 16, half the picture's own size, and
/// a dot over it. (The tavern has six such rows and the least room: at 18 a row its window
/// was two dots taller than the 352 every window fits.)
const FACE_ROW: f32 = 17.0;

/// A key the screens act on (text arrives as characters, not as keys).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Enter,
    Escape,
    Tab,
    BackTab,
    Backspace,
    Delete,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    PageUp,
    PageDown,
    /// What an editor's hands do in a field with Ctrl held: all of it picked (`Ctrl+A`); a
    /// word taken off before the caret or after it; the caret a word on.
    PickAll,
    WordBack,
    WordOn,
    WordLeft,
    WordRight,
    /// `F1`, where a player looks for help: the menu's page that lists the keys.
    Controls,
    /// The game's own two keys that open a screen (ITEMS.md 6): `I`, the inventory, and
    /// `E`, the stall the body stands at. They are keys only in the game: while a screen
    /// has the keyboard the same keys are letters.
    Inventory,
    Use,
    /// And `P`: the people here and of the party (PARTY.md 8).
    People,
    /// And `K`: the character's page (MATRIX.md 9.1): the points and the kit.
    Character,
    /// And `O`: the equipment (EQUIPMENT.md 4): what the body wears, beside the bag.
    Equipment,
    /// And `C`: the character sheet (EQUIPMENT.md 4.6, since 2026-10-22): the equipment
    /// with every stat beside it. (`X` took over what `C` held: the guard, the crouch.)
    Sheet,
    /// And `J`: the journey's map (CLIENT.md 4.5.2).
    Journey,
    /// And `G`: the game master's page (GM.md 4), for whom the zone granted it; a browser
    /// has neither.
    #[cfg(not(target_arch = "wasm32"))]
    Gm,
    /// And `F`: the kit (MODES.md 11.3), the one key of the game itself a script presses.
    Kit,
}

impl Key {
    /// The name a UI script uses (CLIENT.md 9).
    pub fn parse(name: &str) -> Option<Key> {
        Some(match name {
            "Enter" => Key::Enter,
            "Escape" => Key::Escape,
            "Tab" => Key::Tab,
            "BackTab" => Key::BackTab,
            "Backspace" => Key::Backspace,
            "Delete" => Key::Delete,
            "Left" => Key::Left,
            "Right" => Key::Right,
            "Up" => Key::Up,
            "Down" => Key::Down,
            "Home" => Key::Home,
            "End" => Key::End,
            "PageUp" => Key::PageUp,
            "PageDown" => Key::PageDown,
            "Ctrl+A" => Key::PickAll,
            "Ctrl+Backspace" => Key::WordBack,
            "Ctrl+Delete" => Key::WordOn,
            "Ctrl+Left" => Key::WordLeft,
            "Ctrl+Right" => Key::WordRight,
            "F1" => Key::Controls,
            "I" => Key::Inventory,
            "E" => Key::Use,
            "P" => Key::People,
            "K" => Key::Character,
            "O" => Key::Equipment,
            "C" => Key::Sheet,
            "J" => Key::Journey,
            #[cfg(not(target_arch = "wasm32"))]
            "G" => Key::Gm,
            "F" => Key::Kit,
            _ => return None,
        })
    }

    /// The name this key has on a key cap (`keys::cap_of`): what a thing with that cap on it
    /// is pressed by.
    pub fn cap(self) -> &'static str {
        let code = match self {
            Key::Enter => KeyCode::Enter,
            Key::Escape => KeyCode::Escape,
            Key::Controls => KeyCode::F1,
            Key::Inventory => KeyCode::KeyI,
            Key::Use => KeyCode::KeyE,
            Key::People => KeyCode::KeyP,
            Key::Character => KeyCode::KeyK,
            Key::Equipment => KeyCode::KeyO,
            Key::Sheet => KeyCode::KeyC,
            Key::Journey => KeyCode::KeyJ,
            #[cfg(not(target_arch = "wasm32"))]
            Key::Gm => KeyCode::KeyG,
            Key::Kit => KeyCode::KeyF,
            // (No thing of a screen has these drawn on it: they move about in it.)
            _ => return "",
        };
        keys::cap_of(keys::Input::Key(code))
    }
}

/// What happened since the last frame, as a screen needs it.
#[derive(Clone, Debug, Default)]
pub struct UiInput {
    pub cursor: (f32, f32),
    /// Where the pointer was last frame (a drag across the paperdoll turns it).
    pub last_cursor: (f32, f32),
    /// The left button went down, came up, is down.
    pub pressed: bool,
    pub released: bool,
    pub down: bool,
    /// The press was the second of a double click.
    pub double: bool,
    pub wheel: f32,
    /// Keys pressed, repeats included, in order.
    pub keys: Vec<Key>,
    /// Characters typed, in order.
    pub text: String,
    /// The same presses by the names the keys have on their caps ("J", "4", "F1"), as long
    /// as no text field had the keyboard: what has that cap drawn on it is pressed
    /// (`Ui::cap_pressed`). Enter and Escape are `keys`.
    pub caps: Vec<String>,
    /// Seconds since the client started: the caret blinks by it.
    pub time: f32,
    /// The arrows came from a pad's d-pad (MODES.md 18): one that no widget takes moves the
    /// focus to the nearest thing that way (`Ui::roam`). A keyboard's arrows never do.
    pub roam: bool,
}

/// What the toolkit keeps between frames.
#[derive(Default)]
pub struct UiState {
    /// The screen drawn last frame: the focus does not survive a change of screen.
    pub screen: String,
    /// The widget that has the keyboard, by its id.
    focus: Option<String>,
    /// The label of the text field that has the keyboard, if one has it.
    typing: Option<String>,
    /// Ids that more than one widget of the last frame had: a test asks that there are none.
    pub duplicate_ids: Vec<String>,
    /// Caret positions of text fields, in characters.
    carets: HashMap<String, usize>,
    /// The field all of whose text is picked (Ctrl+A, a double click): the next letter or
    /// Backspace takes its place.
    all_of: Option<String>,
    /// The key caps the last frame drew, and who hears each.
    pub caps: Vec<CapSeen>,
    /// First visible row of lists.
    scrolls: HashMap<String, usize>,
    /// The widget the button went down on: a click is a press and a release on the same.
    pressed_on: Option<String>,
    /// Focusable widgets in the order the last frame drew them.
    order: Vec<String>,
    /// The row of a list the last press picked: a double click activates a row only when
    /// both of its presses were on it (the first may have been on a button that put the
    /// list under the pointer).
    last_row: Option<(String, usize)>,
    /// The row each list showed as selected last frame: a selection changed from outside
    /// is scrolled into view.
    selections: HashMap<String, usize>,
    /// Everything the last frame showed.
    pub seen: Vec<Seen>,
    /// The windows of the last frame: what of the HUD would stick out under one's edge
    /// steps back (`HudView::windows`).
    pub windows: Vec<Rect>,
    /// Texts the last frame had no room to draw whole (a label cut, a paragraph with
    /// lines left over), titles and list cells apart: a test asks that there are none.
    pub clipped: Vec<String>,
    /// Cells of lists the last frame cut to their column. Some lists may (a long name in
    /// the characters' list); a screen whose cells are prices and numbers asks that there
    /// are none.
    pub cut_cells: Vec<String>,
    /// Buttons pressed since this was last taken (SOUND.md 3: a click is heard).
    pub presses: u32,
    /// A drag in progress (LOOK.md 2.4): the slot it started on (grid name, thing id,
    /// icon key, the thing's name), and where the press was.
    drag: Option<Drag>,
    /// The drag that was let go this frame: the widgets look at it to see whether it
    /// landed on them (`Ui::dropped`).
    drag_ended: Option<Drag>,
    /// What is hovered and since when (seconds): the tooltip's clock.
    hover: Option<(String, f32)>,
    /// A button that is off was pressed (a tap on a phone), and when: it says why it is
    /// off for a moment after (`button_or`).
    explained: Option<(String, f32)>,
    /// Bodies the screen wants drawn into it this frame (LOOK.md 5), for the app.
    pub paperdolls: Vec<Paperdoll>,
    /// The paperdoll's turn, by a drag across it, in turns.
    pub paperdoll_turn: f32,
}

/// A thing being dragged from a slot.
#[derive(Clone, Debug, PartialEq)]
pub struct Drag {
    pub grid: String,
    pub id: i64,
    pub icon: Option<String>,
    pub name: String,
    pub from: (f32, f32),
    /// The press has moved far enough to be a drag (four dots).
    pub live: bool,
}

/// A body drawn into a rectangle of the screen (LOOK.md 5).
#[derive(Clone, Debug, PartialEq)]
pub struct Paperdoll {
    pub rect: Rect,
    /// Turned this many turns from facing the viewer.
    pub turn: f32,
    /// Drawn in the open, over whatever is behind the screen (the selector of CLIENT.md
    /// 4.2): no well under it.
    pub open: bool,
}

/// How a text field behaves.
#[derive(Clone, Copy, Debug)]
pub struct Field {
    /// Shown as dots.
    pub secret: bool,
    pub max_chars: usize,
    /// The hub counts some things in bytes (a name is at most 24).
    pub max_bytes: usize,
    /// Spaces are refused (an email; a password is free to have them).
    pub no_spaces: bool,
    /// Whatever the keyboard gives is taken, drawable by the font or not (a password).
    pub any: bool,
    /// Only the ten digits are taken (an amount).
    pub digits: bool,
}

impl Field {
    pub const fn text(max_chars: usize) -> Field {
        Field {
            secret: false,
            max_chars,
            max_bytes: usize::MAX,
            no_spaces: false,
            any: false,
            digits: false,
        }
    }

    pub const fn number(max_digits: usize) -> Field {
        Field {
            digits: true,
            ..Field::text(max_digits)
        }
    }

    #[cfg(test)]
    pub const fn secret(max_chars: usize) -> Field {
        Field {
            secret: true,
            ..Field::text(max_chars)
        }
    }
}

/// A list's selection when no row is picked: none is lit, the arrow keys start from an
/// end, and nothing can be activated. (What was picked is gone: nothing takes its place by
/// standing in its row.)
pub const NONE: usize = usize::MAX;

/// How a row of a list is drawn (`Ui::list_marked`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowMark {
    Plain,
    /// It calls for a second look.
    Marked,
    /// It is gone: shown for what it was.
    Struck,
    /// It is in (one of several that may be): lit like the row picked.
    Picked,
    /// It cannot be taken as things stand (CLIENT.md 4.6): drawn faint, a click on it
    /// picks nothing; the cursor still finds it, so a line can say why.
    Off,
}

/// A thing in a slot of a grid (LOOK.md 2.4).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SlotThing {
    /// What it is picked by (an item's id, a listing's id).
    pub id: i64,
    /// What the cell's id ends in (`bag.item.<key>`: an item's template); the cell's
    /// number when empty.
    pub key: String,
    pub name: String,
    /// What a script finds the cell by (ITEMS.md 6: the row's words, `sword  slash
    /// +2.0%  worn`); the name alone when empty.
    pub said: String,
    /// Its icon's key in the atlas.
    pub icon: Option<String>,
    pub worn: bool,
    /// Drawn dim: it cannot be acted on now.
    pub off: bool,
    /// Drawn with the warning's rim (EQUIPMENT.md 2): a weapon these hands are not for.
    pub bad: bool,
    /// It cannot be dragged (a listing at another's stall is bought, not moved).
    pub fixed: bool,
    pub mark: Option<SlotMark>,
    pub count: Option<u32>,
    /// A line under the cell (a price), and its colour.
    pub under: String,
    pub under_colour: [f32; 4],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotMark {
    Worn,
    New,
    Taken,
}

/// What a list was asked to do this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListEvent {
    None,
    /// Another row was selected.
    Picked,
    /// The selected row was double clicked, or Enter was pressed on it.
    Activated,
}

/// One frame of a screen.
pub struct Ui<'a, C: Canvas> {
    pub canvas: &'a mut C,
    state: &'a mut UiState,
    input: &'a UiInput,
    /// Which of `input.keys` a widget has used, and of `input.caps`.
    used: Vec<bool>,
    caps_used: Vec<bool>,
    /// The key caps drawn this frame.
    caps: Vec<CapSeen>,
    text_used: bool,
    text_dropped: bool,
    pub scale: f32,
    /// The face the screen's words are in (the text face when the bundle's atlas has it,
    /// else the small one) and the face of titles.
    pub face: FaceId,
    pub title_face: FaceId,
    /// The face's line height and ascent in dots.
    line_dots: f32,
    ascent_dots: f32,
    order: Vec<String>,
    seen: Vec<Seen>,
    clipped: Vec<String>,
    cut: Vec<String>,
    /// A row of a list was pressed this frame.
    row_pressed: bool,
    /// The row of a list the cursor is over this frame: the list's name and the row.
    row_over: Option<(String, usize)>,
    /// The tooltip to draw at the end of the frame (over everything), if a slot was
    /// hovered long enough.
    tooltip: Option<(Rect, TipLines)>,
    /// What a drag that ended this frame was dropped on (`Ui::drop_target`).
    dropped: Option<(String, String)>,
    /// A slot or grid was hovered this frame (the tooltip's clock runs while one is).
    hovered: Option<String>,
    /// What the words being drawn stand on.
    ground: Ground,
    /// The ids the frame's widgets took, in the order drawn.
    ids: Vec<String>,
    /// The frame's text fields: id and label.
    fields: Vec<(String, String)>,
    /// The keys of the next list's rows (`Ui::row_keys`), and their faces (`Ui::row_faces`).
    keys: Vec<String>,
    faces: Vec<Option<String>>,
    /// The tip to draw beside its subject at the end of the frame (`Ui::tip_for`).
    tip: Option<(Rect, Side, TipLines)>,
    /// What is drawn is cut to this and the pointer counts only inside it (`Ui::clipped`).
    clip: Option<Rect>,
    /// The windows the frame drew, and whether a card or the menu dimmed what is behind it
    /// (`Ui::free_of_windows`).
    windows: Vec<Rect>,
    dimmed: bool,
    /// A touch device (WEB.md 3.5): `Style::Small` is drawn in the text face there, a
    /// finger's distance being a shorter one than a desk's. The app says so after `begin`.
    pub touch: bool,
    /// A pad is the hands' last device (MODES.md 18): the caps on things to press name what
    /// the pad presses them with (`Ui::drawn_cap`). The app says so after `begin`.
    pub pad: bool,
}

impl<'a, C: Canvas> Ui<'a, C> {
    /// Start a frame of the screen called `screen`, whose widest panel is `need` units.
    #[cfg(test)]
    pub fn begin(
        canvas: &'a mut C,
        state: &'a mut UiState,
        input: &'a UiInput,
        screen: &str,
        need: f32,
    ) -> Ui<'a, C> {
        Ui::begin_at(canvas, state, input, screen, need, 0)
    }

    /// The same at a scale somebody chose (1 to 4; 0: what the frame's size gives). A
    /// chosen scale still gives way where the panel would not fit.
    pub fn begin_at(
        canvas: &'a mut C,
        state: &'a mut UiState,
        input: &'a UiInput,
        screen: &str,
        need: f32,
        chosen: u8,
    ) -> Ui<'a, C> {
        if state.screen != screen {
            state.screen = screen.to_string();
            state.focus = None;
            state.typing = None;
            state.pressed_on = None;
            state.carets.clear();
            state.all_of = None;
            state.scrolls.clear();
            state.selections.clear();
            state.last_row = None;
        }
        let scale = scale_for(canvas.size(), need, chosen);
        Ui::at_scale(canvas, state, input, scale)
    }

    /// A frame at a scale already decided (a dry run measures at its screen's scale).
    fn at_scale(
        canvas: &'a mut C,
        state: &'a mut UiState,
        input: &'a UiInput,
        scale: f32,
    ) -> Ui<'a, C> {
        let face = if canvas.has_face(FaceId::Text) {
            FaceId::Text
        } else {
            FaceId::Small
        };
        let title_face = if canvas.has_face(FaceId::Title) {
            FaceId::Title
        } else {
            face
        };
        let (line_dots, ascent_dots) = canvas.metrics(face);
        // A drag that was let go lands this frame: the widgets say where (`dropped`).
        if input.released && state.drag.is_some() && !input.down {
            state.drag_ended = state.drag.take();
        }
        Ui {
            canvas,
            used: vec![false; input.keys.len()],
            caps_used: vec![false; input.caps.len()],
            caps: Vec::new(),
            state,
            input,
            text_used: false,
            text_dropped: false,
            scale,
            face,
            title_face,
            line_dots,
            ascent_dots,
            order: Vec::new(),
            seen: Vec::new(),
            clipped: Vec::new(),
            cut: Vec::new(),
            row_pressed: false,
            row_over: None,
            tooltip: None,
            dropped: None,
            hovered: None,
            ground: Ground::Wood,
            ids: Vec::new(),
            fields: Vec::new(),
            keys: Vec::new(),
            faces: Vec::new(),
            tip: None,
            clip: None,
            windows: Vec::new(),
            dimmed: false,
            touch: false,
            pad: false,
        }
    }

    pub fn size(&self) -> (f32, f32) {
        self.canvas.size()
    }

    /// A drag in progress (LOOK.md 2.4): the grid or slot it came from and the id of
    /// what is dragged, once the press has moved far enough to be one.
    pub fn dragging(&self) -> Option<(&str, i64)> {
        self.state
            .drag
            .as_ref()
            .filter(|d| d.live)
            .map(|d| (d.grid.as_str(), d.id))
    }

    /// The height of a line of text, a button and a field at this scale.
    pub fn line(&self) -> f32 {
        (self.line_dots + 3.0) * self.scale
    }

    /// The height of the face's capitals at this scale: what a line of text occupies
    /// above its baseline (the small face's 7; the text face's 9).
    pub fn ascent(&self) -> f32 {
        self.ascent_dots * self.scale
    }

    /// Under fingers a button is seven dots higher: with what a finger reaches beside it
    /// (`touch::REACH_DOTS`) that is a finger's width.
    pub fn button_height(&self) -> f32 {
        let more = if self.touch { 15.0 } else { 8.0 };
        (self.line_dots + more) * self.scale
    }

    /// The height of a list that shows `rows` rows.
    pub fn list_height(&self, rows: usize) -> f32 {
        rows as f32 * (self.line() + 2.0 * self.scale) + 2.0 * self.scale
    }

    /// The height of a list of people that shows `rows` rows, each with a face.
    pub fn face_list_height(&self, rows: usize) -> f32 {
        rows as f32 * self.face_row() + 2.0 * self.scale
    }

    /// The height of a row that begins with a face (`row_faces`).
    fn face_row(&self) -> f32 {
        (self.line() + 2.0 * self.scale).max(FACE_ROW * self.scale)
    }

    /// The height of a panel whose inside is `inner` high (see `panel`).
    pub fn panel_height(&self, inner: f32, titled: bool) -> f32 {
        let pad = 8.0 * self.scale;
        // What `panel` takes over the room inside: its title in the title face, which
        // is taller than a line of text where the bundle has one.
        let top = if titled {
            pad * 0.75 + self.title_line() + pad * 0.75
        } else {
            pad
        };
        top + inner + pad
    }

    /// A row of buttons across `area`, each as wide as its text needs and all of them
    /// sharing what room is left; too little room is shared out as well.
    pub fn buttons(&self, area: Rect, labels: &[&str]) -> Vec<Rect> {
        let s = self.scale;
        let gap = 6.0 * s;
        let need: Vec<f32> = labels
            .iter()
            .map(|l| self.text_width(l) + 12.0 * s)
            .collect();
        let room = area.w - gap * labels.len().saturating_sub(1) as f32;
        let total: f32 = need.iter().sum();
        let spare = (room - total) / labels.len().max(1) as f32;
        let squeeze = if total > room && total > 0.0 {
            room / total
        } else {
            1.0
        };
        let mut x = area.x;
        need.iter()
            .map(|n| {
                let w = if squeeze < 1.0 {
                    n * squeeze
                } else {
                    n + spare
                };
                let r = Rect::new(x.round(), area.y, w.floor(), area.h);
                x += w + gap;
                r
            })
            .collect()
    }

    /// A key press no widget has used yet: the screen's own (Enter, Escape).
    pub fn key(&mut self, key: Key) -> bool {
        match (0..self.input.keys.len()).find(|&i| !self.used[i] && self.input.keys[i] == key) {
            Some(i) => {
                self.used[i] = true;
                true
            }
            None => false,
        }
    }

    /// The key drawn as `cap` was pressed, and nobody has taken the press yet. Enter is a
    /// focused button's own first: Tab went to it, and its line says that Enter is its.
    fn cap_pressed(&mut self, id: &Id, cap: &str) -> bool {
        if cap == keys::ENTER {
            let own = self.state.focus.as_deref() == Some(id.as_str());
            let free = self.state.focus.is_none() || self.state.typing.is_some();
            return (own || free) && self.key(Key::Enter);
        }
        if cap == keys::ESCAPE {
            return self.key(Key::Escape);
        }
        let caps = &self.input.caps;
        match (0..caps.len()).find(|&i| !self.caps_used[i] && caps[i] == cap) {
            Some(i) => {
                self.caps_used[i] = true;
                true
            }
            None => false,
        }
    }

    /// Whether a screen can hear the key of this cap now: a letter goes to the text field
    /// that has the keyboard, and then no thing has it drawn on it. (A pad's picture is no
    /// letter: `Ui::drawn_cap`.)
    fn hears(&self, cap: &str) -> bool {
        let picture = |c: char| ('\u{2500}'..='\u{27ff}').contains(&c);
        self.state.typing.is_none() || cap.chars().count() > 1 || cap.chars().all(picture)
    }

    fn outline(&mut self, r: Rect, color: [f32; 4]) {
        let t = self.scale;
        self.canvas.rect(r.x, r.y, r.w, t, color);
        self.canvas.rect(r.x, r.y + r.h - t, r.w, t, color);
        self.canvas.rect(r.x, r.y, t, r.h, color);
        self.canvas.rect(r.x + r.w - t, r.y, t, r.h, color);
    }

    /// A text or a picture the frame drew, with no id.
    fn note(&mut self, kind: SeenKind, text: &str, rect: Rect) {
        self.note_in(kind, text, rect, Style::Text);
    }

    /// The same in a style of its own (a title, small print).
    fn note_in(&mut self, kind: SeenKind, text: &str, rect: Rect, style: Style) {
        let Some(rect) = self.shown(rect) else {
            return;
        };
        self.seen.push(Seen {
            kind,
            text: text.to_string(),
            rect,
            style,
            ground: self.ground,
            ..Seen::default()
        });
    }

    /// A widget the frame drew: its id, its words, whether it is off and whether it is the
    /// one picked.
    fn note_widget(
        &mut self,
        kind: SeenKind,
        id: &Id,
        text: &str,
        rect: Rect,
        off: bool,
        picked: bool,
    ) {
        let Some(rect) = self.shown(rect) else {
            return;
        };
        self.seen.push(Seen {
            kind,
            id: Some(id.clone()),
            text: text.to_string(),
            rect,
            style: Style::Text,
            ground: self.ground,
            off,
            picked,
        });
    }

    /// What of `rect` can be seen: all of it, or its part inside the clip (`Ui::clipped`);
    /// `None` when it is scrolled out of sight (the record then does not hold it: a script
    /// cannot click what a player cannot see).
    fn shown(&self, rect: Rect) -> Option<Rect> {
        match self.clip {
            Some(clip) => clip.meet(rect),
            None => Some(rect),
        }
    }

    /// The pointer is over `r`, and inside what is shown of it.
    pub(super) fn over(&self, r: Rect) -> bool {
        r.contains(self.input.cursor) && self.clip.is_none_or(|c| c.contains(self.input.cursor))
    }

    /// Draw `draw` cut to `r`: nothing of it shows outside, the pointer does not reach
    /// what is cut away, and the record holds only what can be seen. Inside another
    /// clip it is cut to both.
    #[allow(dead_code)]
    pub fn clipped(&mut self, r: Rect, draw: impl FnOnce(&mut Self)) {
        let was = self.clip;
        let now = match was {
            Some(outer) => outer.meet(r).unwrap_or(Rect::new(r.x, r.y, 0.0, 0.0)),
            None => r,
        };
        self.clip = Some(now);
        self.canvas.clip(Some(now));
        draw(self);
        self.clip = was;
        self.canvas.clip(was);
    }

    /// What the windows drawn so far leave of `room`: all of it; what is under their foot,
    /// or else left of them; `None` where neither is `least` wide and high, and where the
    /// frame is dimmed. (A layer draws all its plates and then all its ink: words under a
    /// window would be read through its plate.)
    pub fn free_of_windows(&self, room: Rect, least: (f32, f32)) -> Option<Rect> {
        if self.dimmed {
            return None;
        }
        let gap = 4.0 * self.scale;
        let mut left = room;
        for window in &self.windows {
            if window.meet(left).is_none() {
                continue;
            }
            let top = (window.y + window.h + gap).max(left.y);
            let under = Rect::new(left.x, top, left.w, left.y + left.h - top);
            let beside = Rect::new(left.x, left.y, window.x - gap - left.x, left.h);
            left = [under, beside]
                .into_iter()
                .find(|r| r.w >= least.0 && r.h >= least.1)?;
        }
        Some(left)
    }

    /// Make room for a window of `need_w` by `need_h` dots: the frame's scale steps down
    /// until it fits (a 620-dot window in a 1024 by 768 frame is drawn at one pixel a
    /// dot). The first call of a screen, before anything is measured or drawn; returns
    /// the scale. `scale_for` knows only one width for every screen, and no height but
    /// the tallest panel's.
    #[allow(dead_code)]
    pub fn fit_window(&mut self, need_w: f32, need_h: f32) -> f32 {
        let (w, h) = self.size();
        while self.scale > 1.0 && (need_w * self.scale > w || need_h * self.scale > h) {
            self.scale -= 1.0;
        }
        self.scale
    }

    /// What the rows of the next list are, in its order: a row's id is then
    /// `<list>.<key>` (`travel.row.town`) and stays the row's own when others come and go;
    /// without keys it is `<list>.<n>`.
    pub fn row_keys<'k>(&mut self, keys: impl IntoIterator<Item = &'k str>) {
        self.keys = keys.into_iter().map(str::to_string).collect();
    }

    /// Whose faces the rows of the next list begin with, in its order (the icons' keys; the
    /// first letter of a row's name where there is none): people are told apart by their
    /// faces. Such a list is `face_list_height` high.
    pub fn row_faces(&mut self, faces: impl IntoIterator<Item = Option<String>>) {
        self.faces = faces.into_iter().collect();
    }

    /// The ids of `len` things under `base`: by key where there is one, else by number.
    /// The second thing of one key is `<base>.<key>.2`, the third `.3`.
    fn ids_of<'k>(base: &Id, len: usize, key: impl Fn(usize) -> &'k str) -> Vec<Id> {
        let mut out: Vec<Id> = Vec::with_capacity(len);
        let mut times: HashMap<Id, usize> = HashMap::new();
        for i in 0..len {
            let key = key(i);
            if key.is_empty() {
                out.push(Id::n(base, i));
                continue;
            }
            let id = Id::of(base, key);
            let n = times.entry(id.clone()).or_insert(0);
            *n += 1;
            out.push(if *n > 1 { Id::n(&id, *n) } else { id });
        }
        out
    }

    /// Say of something drawn by hand (a cell of the HUD, a mark on a map) what a widget
    /// says of itself: scripts, tests and the words' lint then find it by its id.
    #[allow(dead_code)]
    pub fn saw(&mut self, seen: Seen) {
        if let Some(id) = &seen.id {
            self.ids.push(id.as_str().to_string());
        }
        let Some(rect) = self.shown(seen.rect) else {
            return;
        };
        self.seen.push(Seen { rect, ..seen });
    }

    /// A widget takes its id for this frame: two that take the same one are told of at the
    /// frame's end (`UiState::duplicate_ids`).
    fn claim(&mut self, id: &Id) {
        self.ids.push(id.as_str().to_string());
    }

    fn focusable(&mut self, id: &str) -> bool {
        self.order.push(id.to_string());
        self.state.focus.as_deref() == Some(id)
    }

    /// Give the keyboard to a widget if nothing has it (a screen's first field).
    pub fn focus_default(&mut self, id: &Id) {
        if self.state.focus.is_none() {
            self.state.focus = Some(id.as_str().to_string());
        }
    }

    /// Give the keyboard to a widget.
    pub fn focus(&mut self, id: &Id) {
        self.state.focus = Some(id.as_str().to_string());
    }

    /// What the words drawn from here on stand on (`Ui::paper` and `Ui::plate` set it; a
    /// panel is wood). Returns what it was. (The screens' packages are its users.)
    #[allow(dead_code)]
    pub fn set_ground(&mut self, ground: Ground) -> Ground {
        std::mem::replace(&mut self.ground, ground)
    }

    /// Press-and-release on `r`: the mouse half of every clickable widget.
    fn clicked(&mut self, id: &str, r: Rect) -> (bool, bool, bool) {
        let hot = self.over(r);
        if self.input.pressed && hot {
            self.state.pressed_on = Some(id.to_string());
            self.state.focus = Some(id.to_string());
        }
        let held = self.state.pressed_on.as_deref() == Some(id);
        let click = self.input.released && held && hot;
        (hot, held && self.input.down, click)
    }

    /// The focus to the nearest thing that takes it, the way of `way` (a pad's arrow that no
    /// widget took, `UiInput::roam`): of the things that lie that way (in the same row or
    /// column, or within 45 degrees of the way, middle to middle), the nearest by the gap
    /// between their edges, a step across counted twice a step along. Nothing that way: the
    /// focus stays (L1 and R1 go on in the order drawn). With nothing focused the first thing
    /// drawn takes it, as Tab gives it.
    #[cfg(not(target_arch = "wasm32"))]
    fn roam(&mut self, way: (f32, f32)) {
        // A thing's place: its own record, or its rows' (a list is recorded by its rows).
        let place = |id: &str| -> Option<Rect> {
            let rows = format!("{id}.");
            self.seen
                .iter()
                .filter(|s| {
                    s.id.as_ref()
                        .is_some_and(|i| i.as_str() == id || i.as_str().starts_with(&rows))
                })
                .map(|s| s.rect)
                .reduce(|a, b| {
                    let (x, y) = (a.x.min(b.x), a.y.min(b.y));
                    let right = (a.x + a.w).max(b.x + b.w);
                    let foot = (a.y + a.h).max(b.y + b.h);
                    Rect::new(x, y, right - x, foot - y)
                })
        };
        let focus = self.state.focus.clone();
        let Some(here) = focus.as_deref().and_then(place) else {
            self.state.focus = self.order.first().cloned();
            return;
        };
        let (hx, hy) = here.centre();
        let mut best: Option<(f32, String)> = None;
        for id in &self.order {
            if Some(id.as_str()) == focus.as_deref() {
                continue;
            }
            let Some(r) = place(id) else { continue };
            let (dx, dy) = (r.centre().0 - hx, r.centre().1 - hy);
            let ahead = dx * way.0 + dy * way.1;
            if ahead < 1.0 {
                continue;
            }
            // The gap between two spans, nothing where they meet.
            let gap = |a: f32, a_len: f32, b: f32, b_len: f32| {
                (b - (a + a_len)).max(a - (b + b_len)).max(0.0)
            };
            let (along, across) = match way.0 != 0.0 {
                true => (gap(here.x, here.w, r.x, r.w), gap(here.y, here.h, r.y, r.h)),
                false => (gap(here.y, here.h, r.y, r.h), gap(here.x, here.w, r.x, r.w)),
            };
            let aside = (dx * way.1 - dy * way.0).abs();
            if across > 0.0 && aside > ahead {
                continue;
            }
            let score = along + 2.0 * across;
            if best.as_ref().is_none_or(|(b, _)| score < *b) {
                best = Some((score, id.clone()));
            }
        }
        if let Some((_, id)) = best {
            self.state.focus = Some(id);
        }
    }

    /// End the frame: Tab moves the focus through what was drawn, and what was drawn is
    /// kept for scripts and tests.
    pub fn end(mut self) {
        self.state.windows = std::mem::take(&mut self.windows);
        // The drag: live once the press has moved four dots; drawn over everything.
        let mut shown_drag: Option<Drag> = None;
        if let Some(d) = &mut self.state.drag {
            if !self.input.down {
                self.state.drag = None;
            } else {
                let moved =
                    (self.input.cursor.0 - d.from.0).abs() + (self.input.cursor.1 - d.from.1).abs();
                if moved >= 4.0 * self.scale {
                    d.live = true;
                }
                if d.live {
                    shown_drag = Some(d.clone());
                }
            }
        }
        if let Some(d) = shown_drag {
            let side = 32.0 * self.scale;
            let (x, y) = (
                self.input.cursor.0 - side * 0.5,
                self.input.cursor.1 - side * 0.5,
            );
            self.canvas.layer(LAYER_OVER);
            let drawn = d
                .icon
                .as_deref()
                .is_some_and(|k| self.canvas.icon(x, y, side, k, [1.0, 1.0, 1.0, 0.85]));
            if !drawn {
                self.canvas.rect(x, y, side, side, PICKED);
                self.canvas.text_in(
                    self.face,
                    x + 2.0 * self.scale,
                    y + 2.0 * self.scale,
                    self.scale,
                    TEXT,
                    &d.name,
                );
            }
            self.note(
                SeenKind::Label,
                &format!("dragging {}", d.name),
                Rect::new(x, y, side, side),
            );
        }
        if self.hovered.is_none() {
            self.state.hover = None;
        }
        // The tooltip, beside the pointer and inside the frame.
        if let Some((at, lines)) = self.tooltip.take() {
            let s = self.scale;
            let pad = 6.0 * s;
            let line = self.line();
            let w = lines
                .iter()
                .map(|(t, _)| self.text_width(t))
                .fold(0.0, f32::max)
                + 2.0 * pad;
            let h = line * lines.len() as f32 + 2.0 * pad;
            let (fw, fh) = self.size();
            let x = (at.x + 16.0 * s).min(fw - w).max(0.0).round();
            let y = (at.y + 16.0 * s).min(fh - h).max(0.0).round();
            self.canvas.layer(LAYER_OVER);
            if !self.canvas.frame(x, y, w, h, "tooltip", s, [1.0; 4]) {
                self.canvas.rect(x, y, w, h, [0.04, 0.03, 0.03, 0.94]);
                self.outline(Rect::new(x, y, w, h), EDGE);
            }
            for (i, (t, c)) in lines.iter().enumerate() {
                self.canvas
                    .text_in(self.face, x + pad, y + pad + line * i as f32, s, *c, t);
            }
            self.ground = Ground::Wood;
            let whole: Vec<String> = lines.iter().map(|(t, _)| t.clone()).collect();
            self.note(
                SeenKind::Label,
                &format!("tooltip: {}", whole.join(" / ")),
                Rect::new(x, y, w, h),
            );
        }
        self.draw_tip();
        self.canvas.layer(LAYER_INK);
        self.state.drag_ended = None;
        #[cfg(not(target_arch = "wasm32"))]
        if self.input.roam {
            for i in 0..self.input.keys.len() {
                let way = match self.input.keys[i] {
                    Key::Up => (0.0, -1.0),
                    Key::Down => (0.0, 1.0),
                    Key::Left => (-1.0, 0.0),
                    Key::Right => (1.0, 0.0),
                    _ => continue,
                };
                if !self.used[i] {
                    self.used[i] = true;
                    self.roam(way);
                }
            }
        }
        let step = if self.key(Key::Tab) {
            1
        } else if self.key(Key::BackTab) {
            -1
        } else {
            0
        };
        if step != 0 && !self.order.is_empty() {
            let n = self.order.len() as i64;
            let at = self
                .state
                .focus
                .as_ref()
                .and_then(|f| self.order.iter().position(|o| o == f));
            let next = match at {
                Some(i) => (i as i64 + step).rem_euclid(n),
                None if step > 0 => 0,
                None => n - 1,
            };
            self.state.focus = Some(self.order[next as usize].clone());
        }
        // A focus on something this frame did not draw is nobody's.
        if self
            .state
            .focus
            .as_ref()
            .is_some_and(|f| !self.order.contains(f))
        {
            self.state.focus = None;
        }
        if self.input.released {
            self.state.pressed_on = None;
        }
        // A press that was not on a row ends what a double click could finish.
        if self.input.pressed && !self.row_pressed {
            self.state.last_row = None;
        }
        // The field that has the keyboard, by its label; ids that two widgets took.
        self.state.typing = self
            .state
            .focus
            .as_ref()
            .and_then(|f| self.fields.iter().find(|(id, _)| id == f))
            .map(|(_, label)| label.clone());
        let mut ids = std::mem::take(&mut self.ids);
        ids.sort();
        let mut twice: Vec<String> = ids
            .windows(2)
            .filter(|w| w[0] == w[1])
            .map(|w| w[0].clone())
            .collect();
        twice.dedup();
        self.state.duplicate_ids = twice;
        self.state.caps = std::mem::take(&mut self.caps);
        self.state.order = std::mem::take(&mut self.order);
        self.state.seen = std::mem::take(&mut self.seen);
        self.state.clipped = std::mem::take(&mut self.clipped);
        self.state.cut_cells = std::mem::take(&mut self.cut);
    }
}

#[cfg(test)]
pub mod tests;
#[cfg(test)]
pub mod words_net;
