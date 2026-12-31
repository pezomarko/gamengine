//! What a frame showed (CLIENT.md 3 and 9): the one record a UI script, a test and the
//! words' lint read.

use super::*;

/// One thing a frame drew: a widget with its id, or a text.
#[derive(Clone, Debug, PartialEq)]
pub struct Seen {
    pub kind: SeenKind,
    /// The widget's id; `None` for a plain text or picture.
    pub id: Option<Id>,
    /// The words as drawn (a field's with its value, a row's cells two spaces apart).
    pub text: String,
    pub rect: Rect,
    /// The role the words were drawn in.
    pub style: Style,
    /// What they were drawn on.
    pub ground: Ground,
    /// The widget is off: drawn, but it takes no click.
    pub off: bool,
    /// It is the one picked: a ticked box, the lit option, the selected row.
    pub picked: bool,
}

impl Default for Seen {
    fn default() -> Seen {
        Seen {
            kind: SeenKind::Label,
            id: None,
            text: String::new(),
            rect: Rect::default(),
            style: Style::Text,
            ground: Ground::Wood,
            off: false,
            picked: false,
        }
    }
}

/// A key cap a frame drew: its word, where, and who hears the key while it is on the
/// screen. (A cap on a thing that is pressed and that nobody hears is a promise broken: J on
/// the result's card did nothing until 2026-12-25. `tests::tidy` holds every screen to it.)
#[derive(Clone, Debug, PartialEq)]
pub struct CapSeen {
    pub cap: String,
    pub rect: Rect,
    pub heard: Heard,
}

/// Who hears the key of a cap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heard {
    /// The thing it is drawn on, in the place that drew it (`Ui::keycap_on`, the kit's buttons).
    Here,
    /// The game: a cap of the HUD's (`Ui::keycap_for`, `Ui::cell`), by the action map.
    InGame,
    /// Nobody: a key named in a sentence or a list of keys (`Ui::keycap_told`).
    Nobody,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeenKind {
    Label,
    Button,
    Field,
    Row,
    Check,
    Slider,
    /// A picture: its text is the icon's or the piece's key.
    Image,
    /// A cell of a bar (`Ui::cell`): pressed as a button is, its name under it on a plate
    /// of its own (so a layout test does not hold the name to the box's width).
    Cell,
    /// A widget that is off and gives no reason: found by its id only, never by its text.
    Off,
}

impl UiState {
    /// Whether a text field has the keyboard.
    #[cfg(test)]
    pub fn typing(&self) -> bool {
        self.typing_in().is_some()
    }

    /// The label of the text field that has the keyboard, if one has it (a page tells its
    /// browser, which has the phone's keyboard, WEB.md 3.6).
    #[cfg_attr(not(any(test, target_arch = "wasm32")), allow(dead_code))]
    pub fn typing_in(&self) -> Option<&str> {
        self.typing.as_deref()
    }

    /// The id of the widget that has the keyboard.
    #[cfg(test)]
    pub fn focus(&self) -> Option<&str> {
        self.focus.as_deref()
    }

    /// The text field that has the keyboard (the hook of typing, `pad::Typing`): its id, its
    /// label, and whether it is a secret (the record holds no value for one).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn typing_field(&self) -> Option<(String, String, bool)> {
        let label = self.typing.as_ref()?;
        let id = self.focus.clone()?;
        let secret = self.find_id(&id).is_some_and(|s| s.text == *label);
        Some((id, label.clone(), secret))
    }

    /// What a field holds, as the last frame drew it (nothing of a secret).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn field_text(&self, id: &str) -> Option<String> {
        let seen = self.find_id(id)?;
        let (_, value) = seen.text.split_once(": ")?;
        Some(value.to_string())
    }

    /// Something on the screen to click. `#id` is the widget of that id, if it is on.
    /// Otherwise what is called `text`: a button of that name; a field, a box or a slider
    /// with that label; a row whose first cells are that. (Not anything that merely
    /// contains it: `Play` is not the row of a character called Player while the button is
    /// off.)
    pub fn find(&self, text: &str) -> Option<&Seen> {
        if let Some(id) = text.strip_prefix('#') {
            return self.find_id(id).filter(|s| !s.off);
        }
        let clickable = || {
            self.seen
                .iter()
                .filter(|s| s.kind != SeenKind::Label && s.kind != SeenKind::Off)
        };
        clickable().find(|s| s.text == text).or_else(|| {
            clickable().find(|s| {
                s.text
                    .strip_prefix(text)
                    .is_some_and(|rest| rest.starts_with("  ") || rest.starts_with(':'))
            })
        })
    }

    /// The widget of this id, on or off, if the last frame drew it.
    pub fn find_id(&self, id: &str) -> Option<&Seen> {
        self.seen
            .iter()
            .find(|s| s.id.as_ref().is_some_and(|i| i.as_str() == id))
    }

    /// Some text on the screen contains `text`; or, for a script's `expect`, one of the id
    /// forms holds: `#id` (drawn), `#id on`, `#id off`, `#id picked`, `#id says "words"`
    /// (its text contains them), `no #id` (not drawn).
    pub fn shows(&self, text: &str) -> bool {
        if let Some(id) = text.strip_prefix("no #") {
            return self.find_id(id.trim()).is_none();
        }
        if let Some(rest) = text.strip_prefix('#') {
            let (id, what) = rest.split_once(' ').unwrap_or((rest, ""));
            let Some(seen) = self.find_id(id) else {
                return false;
            };
            let what = what.trim();
            return match what {
                "" => true,
                "on" => !seen.off,
                "off" => seen.off,
                "picked" => seen.picked,
                _ => what.strip_prefix("says").is_some_and(|words| {
                    let words = words.trim();
                    let words = words
                        .strip_prefix('"')
                        .and_then(|w| w.strip_suffix('"'))
                        .unwrap_or(words);
                    seen.text.contains(words)
                }),
            };
        }
        self.seen
            .iter()
            .any(|s| s.kind != SeenKind::Off && s.text.contains(text))
    }

    /// A picture by its key was drawn last frame (an icon in a slot, a portrait).
    pub fn shows_image(&self, key: &str) -> bool {
        self.seen
            .iter()
            .any(|s| s.kind == SeenKind::Image && s.text == key)
    }

    /// The whole record of the last frame as a table, a line a thing drawn, tabs between:
    /// `kind id x y w h style ground off picked text` (pixels; the text last, its tabs and
    /// line ends as spaces). A `shot NAME` keeps it beside the picture as `NAME.seen.tsv`:
    /// what `scripts/dev/contrast-probe.py` reads the picture by.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn table(&self) -> String {
        let mut out = String::from("kind\tid\tx\ty\tw\th\tstyle\tground\toff\tpicked\ttext\n");
        for s in &self.seen {
            let text: String = s
                .text
                .chars()
                .map(|c| {
                    if c == '\t' || c == '\n' || c == '\r' {
                        ' '
                    } else {
                        c
                    }
                })
                .collect();
            out.push_str(&format!(
                "{:?}\t{}\t{}\t{}\t{}\t{}\t{:?}\t{:?}\t{}\t{}\t{}\n",
                s.kind,
                s.id.as_ref().map_or("", |i| i.as_str()),
                s.rect.x,
                s.rect.y,
                s.rect.w,
                s.rect.h,
                s.style,
                s.ground,
                s.off as u8,
                s.picked as u8,
                text
            ));
        }
        out
    }

    /// Every widget the last frame drew, a line each: `#id kind state "words"`, and
    /// `key "Esc"` after it where a key cap stands inside the widget (a script's `dump`,
    /// a gate's failure message). A widget that is off says so, with its reason in its
    /// words where it gives one (`"Go (off: Opens after the Warden.)"`).
    pub fn dump(&self) -> String {
        let mut out = format!("screen {:?}", self.screen);
        for s in self.seen.iter().filter(|s| s.id.is_some()) {
            let id = s.id.as_ref().map_or("", |i| i.as_str());
            let state = match (s.off, s.picked) {
                (true, _) => " off",
                (false, true) => " picked",
                _ => "",
            };
            out.push_str(&format!("\n#{id} {:?}{state} {:?}", s.kind, s.text));
            // The caps drawn inside it: small print without an id of its own, in its
            // rectangle, that is not its words.
            for cap in self.seen.iter().filter(|c| {
                c.id.is_none()
                    && c.kind == SeenKind::Label
                    && c.style == Style::Small
                    && c.text != s.text
                    && (s.kind != SeenKind::Label || s.off)
                    && s.rect.meet(c.rect) == Some(c.rect)
            }) {
                out.push_str(&format!(" key {:?}", cap.text));
            }
        }
        out
    }
}
