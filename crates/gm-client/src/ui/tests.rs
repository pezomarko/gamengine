use super::*;
use crate::id;

/// A canvas that remembers what was drawn on it.
#[derive(Default)]
pub struct Recorder {
    pub size: (f32, f32),
    pub rects: Vec<(Rect, [f32; 4])>,
    pub texts: Vec<(f32, f32, String)>,
    /// Every text with its colour and how many rects were drawn before it: what it stands
    /// on is worked out from those (`contrasts`).
    pub inks: Vec<(usize, f32, f32, [f32; 4], String)>,
    /// The bundle's faces (`with_bundle`): the real metrics, not the built-in face's.
    pub faces: Option<gm_model::atlas::Atlas>,
    /// The skin's grounds drawn (`with_bundle`): windows, cards, plates. `tidy`'s panels.
    pub grounds: Vec<Rect>,
    /// What is drawn is cut to this (`Canvas::clip`): what lies outside is not recorded.
    pub clip: Option<Rect>,
    /// A dry run: while it is on nothing is recorded (`Canvas::measure`).
    pub reach: Reach,
}

impl Recorder {
    /// What of `r` is inside the clip.
    fn cut(&self, r: Rect) -> Option<Rect> {
        match self.clip {
            Some(c) => c.meet(r),
            None => Some(r),
        }
    }

    pub fn new(w: f32, h: f32) -> Recorder {
        Recorder {
            size: (w, h),
            ..Default::default()
        }
    }
}

/// The frame sizes a screen must be whole in: a small laptop, the common ones, 4K,
/// and the gate's own small window.
pub const SIZES: [(f32, f32); 8] = [
    (640.0, 360.0),
    (1024.0, 600.0),
    // 1280×720: 640×360 dots at scale 2, the smallest frame the redesign is drawn for.
    (1280.0, 720.0),
    // A phone at touch scale 3 is 780×360 dots; at scale 2 that is this frame.
    (1560.0, 720.0),
    (1366.0, 768.0),
    (1920.0, 1080.0),
    // The owner's own screens: 853×480 dots at scale 3, between the two above it.
    (2560.0, 1440.0),
    (3840.0, 2160.0),
];

/// What a string comparison cannot see: everything a screen showed lies inside its
/// panel (the first plate drawn) and inside the frame, a button's text fits its
/// button, and no two things one can click overlap.
pub fn tidy(canvas: &Recorder, state: &UiState, need: f32) {
    tidy_in(canvas, state, need, false);
}

/// The keys a frame has drawn on a thing that is pressed there and that nobody hears: `(the
/// thing's id, the cap)`. A cap in a sentence or in a list of keys is on no such thing. On a
/// screen the game's own keys are not heard (it has the keyboard); on the HUD they are.
pub fn dead_caps(state: &UiState) -> Vec<(String, String)> {
    // The cards of the three styles are pressed as a whole, and list the keys of a style
    // under their names: a legend, as the page of the controls is.
    let legend = |id: &str| id.starts_with("create.card.");
    // Not keys: what a mouse does is done to the thing itself, and Shift is held for another.
    let hands = [
        "LMB",
        "RMB",
        "Shift",
        "Ctrl",
        "Mouse",
        "Wheel",
        "Right drag",
    ];
    let hud = |id: &str| {
        let of = ["hud.", "notice.", "gallery.", "t.cell"];
        of.iter().any(|of| id.starts_with(of))
    };
    let mut dead = Vec::new();
    for cap in &state.caps {
        if cap.heard == Heard::Here || hands.contains(&cap.cap.as_str()) {
            continue;
        }
        let (_, cy) = cap.rect.centre();
        // On it, or stuck to it: a cap beside a button reads as the button's.
        let on = state.seen.iter().find(|w| {
            let near = 4.0;
            let r = w.rect;
            let pressed = !matches!(w.kind, SeenKind::Label | SeenKind::Image | SeenKind::Off);
            pressed
                && w.id.is_some()
                && !w.off
                && (r.y..=r.y + r.h).contains(&cy)
                && cap.rect.x <= r.x + r.w + near
                && cap.rect.x + cap.rect.w >= r.x - near
        });
        if let Some(id) = on.and_then(|w| w.id.as_ref()).map(Id::as_str)
            && !legend(id)
            && !(hud(id) && cap.heard == Heard::InGame)
        {
            dead.push((id.to_string(), cap.cap.clone()));
        }
    }
    dead
}

/// As `tidy`; `whole` for a screen laid out across the frame (the selector,
/// CLIENT.md 4.2): then the frame is its panel and the height rule is the frame's.
pub fn tidy_in(canvas: &Recorder, state: &UiState, need: f32, whole: bool) {
    // The words of what was drawn (WORDS.md 6): judged in a file of its own.
    super::words_net::judge(state);
    assert!(
        state.duplicate_ids.is_empty(),
        "{}: more than one widget has the id {:?}",
        state.screen,
        state.duplicate_ids
    );
    let dead = dead_caps(state);
    assert!(
        dead.is_empty(),
        "{}: a key is drawn on a thing that does not hear it (Ui::keycap_on, button_key): {dead:?}",
        state.screen
    );
    let scale = scale_for(canvas.size, need, 0);
    let (w, h) = canvas.size;
    // The panels: every plate drawn in the panel's colour (the inventory draws two
    // side by side, EQUIPMENT.md 4); the first rect at least.
    let panels: Vec<Rect> = if whole {
        vec![Rect::new(0.0, 0.0, w, h)]
    } else {
        // Without the skin a panel is a rect in the plate's colour; with it (`with_bundle`),
        // a window, a card or a plate.
        let plates: Vec<Rect> = canvas
            .rects
            .iter()
            .filter(|(_, c)| *c == PLATE)
            .map(|(r, _)| *r)
            .chain(canvas.grounds.iter().copied())
            .collect();
        if plates.is_empty() {
            vec![canvas.rects.first().expect("a panel was drawn").0]
        } else {
            plates
        }
    };
    for panel in &panels {
        assert!(
            whole || panel.h <= PANEL_HIGH * scale + 0.5,
            "{}: a panel of {} units is taller than the scale rule knows of",
            state.screen,
            panel.h / scale
        );
        assert!(
            panel.x >= 0.0 && panel.y >= 0.0 && panel.x + panel.w <= w && panel.y + panel.h <= h,
            "{}: the panel {panel:?} is not inside a frame of {w}x{h}",
            state.screen
        );
    }
    let inside = |r: &Rect| {
        panels.iter().any(|panel| {
            r.x >= panel.x - 0.5
                && r.y >= panel.y - 0.5
                && r.x + r.w <= panel.x + panel.w + 0.5
                && r.y + r.h <= panel.y + panel.h + 0.5
        })
    };
    for seen in &state.seen {
        assert!(
            inside(&seen.rect),
            "{} at {w}x{h}: {:?} at {:?} is outside the panels {panels:?}",
            state.screen,
            seen.text,
            seen.rect
        );
        if seen.kind == SeenKind::Button {
            // With the bundle, the real face's width; else the built-in face's.
            let tw = match &canvas.faces {
                Some(_) => canvas.width_in(FaceId::Text, scale, &seen.text),
                None => font::text_width(scale, &seen.text),
            };
            assert!(
                tw <= seen.rect.w - 2.0 * scale,
                "{} at {w}x{h}: the button {:?} is {} wide and its text {tw}",
                state.screen,
                seen.text,
                seen.rect.w
            );
        }
    }
    // On the skin (`Recorder::with_bundle`) every text is held to its ground: 4.5 to 1
    // against what is really under it. Without it the grounds are flat stand-ins and
    // the measure would mean nothing.
    if canvas.faces.is_some() {
        assert_contrast(canvas, &state.screen, 4.5, &[]);
    }
    // (A picture is never the thing clicked: it lies inside one, a cell's icon in its cell.)
    let clickable: Vec<&Seen> = state
        .seen
        .iter()
        .filter(|s| !matches!(s.kind, SeenKind::Label | SeenKind::Off | SeenKind::Image))
        .collect();
    for (i, a) in clickable.iter().enumerate() {
        for b in &clickable[..i] {
            let apart = a.rect.x + a.rect.w <= b.rect.x
                || b.rect.x + b.rect.w <= a.rect.x
                || a.rect.y + a.rect.h <= b.rect.y
                || b.rect.y + b.rect.h <= a.rect.y;
            assert!(
                apart,
                "{} at {w}x{h}: {:?} and {:?} overlap",
                state.screen, a.text, b.text
            );
        }
    }
}

/// No line of text runs into another. `tidy` holds the things one can press apart and a
/// button's words inside it; plain words laid out for a desk's small print met each other on
/// a phone, whose small print is the text face (WEB.md 3.8). `what`: which screen, for the
/// failure.
pub fn words_apart(state: &UiState, what: &str) {
    let lines: Vec<&Seen> = state
        .seen
        .iter()
        .filter(|s| s.kind == SeenKind::Label && s.id.is_none())
        .filter(|s| !s.text.trim().is_empty() && !s.text.starts_with("tooltip: "))
        // (The body on its stage is on the record by this word, and is a picture.)
        .filter(|s| s.text != "paperdoll")
        .collect();
    // (A paragraph is on the record whole and line by line.)
    let same = |a: &Seen, b: &Seen| a.text.contains(&b.text) || b.text.contains(&a.text);
    for (i, a) in lines.iter().enumerate() {
        for b in lines[..i].iter().filter(|b| !same(a, b)) {
            let met = a.rect.meet(b.rect).filter(|m| m.w > 2.0 && m.h > 2.0);
            assert!(
                met.is_none(),
                "{what}: {:?} at {:?} runs into {:?} at {:?}",
                a.text,
                a.rect,
                b.text,
                b.rect
            );
        }
    }
}

impl Canvas for Recorder {
    fn size(&self) -> (f32, f32) {
        self.size
    }
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: [f32; 4]) {
        if self.reach.on() {
            return self.reach.grow(x + w, y + h);
        }
        if let Some(r) = self.cut(Rect::new(x, y, w, h)) {
            self.rects.push((r, color));
        }
    }
    fn clip(&mut self, r: Option<Rect>) {
        if self.reach.on() {
            return self.reach.clip(r);
        }
        self.clip = r;
    }
    fn measure(&mut self, on: bool) -> (f32, f32) {
        self.reach.measure(on)
    }
    fn text_in(&mut self, face: FaceId, x: f32, y: f32, scale: f32, color: [f32; 4], text: &str) {
        if self.reach.on() {
            let (line, _) = self.metrics(face);
            let w = self.width_in(face, scale, text);
            return self.reach.grow(x + w, y + line * scale);
        }
        self.text(x, y, scale, color, text);
    }
    /// With the bundle, a piece of the skin is there: what the words on it stand on is
    /// its middle texel (in linear light, as the canvas samples it), tinted.
    fn frame(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        piece: &str,
        _scale: f32,
        color: [f32; 4],
    ) -> bool {
        if self.reach.on() {
            self.reach.grow(x + w, y + h);
            return true;
        }
        let Some(fill) = self.faces.as_ref().and_then(|a| {
            let cell = a.piece(piece)?.cell;
            let (tx, ty) = (cell.x + cell.w / 2, cell.y + cell.h / 2);
            let at = (ty as usize * a.w as usize + tx as usize) * 4;
            let t = a.texels.get(at..at + 4)?;
            let linear = |v: u8| {
                let v = v as f32 / 255.0;
                if v <= 0.04045 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            Some([
                linear(t[0]) * color[0],
                linear(t[1]) * color[1],
                linear(t[2]) * color[2],
                t[3] as f32 / 255.0 * color[3],
            ])
        }) else {
            return false;
        };
        if let Some(r) = self.cut(Rect::new(x, y, w, h)) {
            self.rects.push((r, fill));
            if matches!(piece, "window" | "paper" | "plate" | "tooltip" | "toast") {
                self.grounds.push(r);
            }
        }
        true
    }
    fn image(&mut self, x: f32, y: f32, w: f32, h: f32, piece: &str, _c: [f32; 4]) -> bool {
        if self.reach.on() {
            self.reach.grow(x + w, y + h);
            return true;
        }
        self.faces
            .as_ref()
            .is_some_and(|a| a.piece(piece).is_some())
    }
    fn icon(&mut self, x: f32, y: f32, side: f32, key: &str, _c: [f32; 4]) -> bool {
        if self.reach.on() {
            self.reach.grow(x + side, y + side);
            return true;
        }
        self.faces.as_ref().is_some_and(|a| a.icon(key).is_some())
    }
    fn text(&mut self, x: f32, y: f32, scale: f32, color: [f32; 4], text: &str) {
        if self.reach.on() {
            return self.text_in(FaceId::Small, x, y, scale, color, text);
        }
        if self.clip.is_some_and(|c| !c.contains((x, y))) {
            return;
        }
        self.texts.push((x, y, text.to_string()));
        self.inks
            .push((self.rects.len(), x, y, color, text.to_string()));
    }
    fn has_face(&self, face: FaceId) -> bool {
        match &self.faces {
            Some(a) => a.faces.contains_key(&(face as u8)),
            None => face == FaceId::Small,
        }
    }
    fn metrics(&self, face: FaceId) -> (f32, f32) {
        match self.faces.as_ref().and_then(|a| a.faces.get(&(face as u8))) {
            Some(f) => (f.line_height as f32, f.ascent as f32),
            None => (GLYPH_H + 2.0, GLYPH_H),
        }
    }
    fn width_in(&self, face: FaceId, scale: f32, text: &str) -> f32 {
        match self.faces.as_ref().and_then(|a| a.faces.get(&(face as u8))) {
            Some(f) => {
                let unknown = f.glyphs.get(&'?');
                let parts: u32 = text
                    .chars()
                    .map(|c| f.glyphs.get(&c).or(unknown).map_or(0, |g| g.advance as u32))
                    .sum();
                parts as f32 * scale / gm_model::atlas::ADVANCE_PARTS
            }
            None => font::text_width(scale, text),
        }
    }
}

impl Recorder {
    /// A recorder with the faces of the committed bundle (`assets/built/content/ui.gma`):
    /// widths and line heights are then the ones a player's client lays out with.
    pub fn with_bundle(w: f32, h: f32) -> Recorder {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/built/content/ui.gma"
        );
        let bytes = std::fs::read(path).expect("the committed atlas");
        Recorder {
            faces: Some(gm_model::atlas::Atlas::decode(&bytes).expect("the atlas reads")),
            ..Recorder::new(w, h)
        }
    }
}

/// The contrast of two opaque colours (WCAG's ratio, 1 to 21).
pub fn contrast(a: [f32; 3], b: [f32; 3]) -> f32 {
    // The interface's colours are in linear light already (the palette's, the canvas's):
    // the luminance is their weighted sum, with no curve to undo.
    let lum = |c: [f32; 3]| 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
    let (la, lb) = (lum(a), lum(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// The brightest sky the game has, in linear light: what shows through a plate that is
/// not opaque.
pub const SKY: [f32; 3] = [0.25, 0.72, 0.92];

/// Every text a frame drew with its contrast against what it stood on: the rects drawn
/// before it that hold its top left corner, laid over the sky in their order. (Pieces of
/// the skin are not in a recorder: the fallback's flat plates stand in for them.)
pub fn contrasts(canvas: &Recorder) -> Vec<(String, f32)> {
    canvas
        .inks
        .iter()
        .map(|(before, x, y, color, text)| {
            let mut under = SKY;
            for (r, c) in &canvas.rects[..*before] {
                if r.contains((*x, *y)) {
                    for i in 0..3 {
                        under[i] = c[i] * c[3] + under[i] * (1.0 - c[3]);
                    }
                }
            }
            let ink = [0, 1, 2].map(|i| color[i] * color[3] + under[i] * (1.0 - color[3]));
            (text.clone(), contrast(ink, under))
        })
        .collect()
}

/// No text of the frame, but those `but` names, is under `least` in contrast (4.5 is the
/// rule for the redesigned screens; a screen in today's colours does not pass yet where
/// it writes in `OFF`).
pub fn assert_contrast(canvas: &Recorder, screen: &str, least: f32, but: &[&str]) {
    for (text, ratio) in contrasts(canvas) {
        assert!(
            ratio >= least || but.contains(&text.as_str()),
            "{screen}: {text:?} has a contrast of {ratio:.2}, under {least}"
        );
    }
}

/// One frame of a small screen: a field, a secret field, a list and two buttons.
struct Form {
    name: String,
    secret: String,
    picked: usize,
    ok: u32,
    cancel: u32,
    event: ListEvent,
}

fn rows() -> Vec<Vec<String>> {
    (0..20)
        .map(|i| vec![format!("row {i}"), format!("{i}")])
        .collect()
}

fn frame(form: &mut Form, state: &mut UiState, input: &UiInput) {
    let mut canvas = Recorder::new(1280.0, 720.0);
    let mut ui = Ui::begin(&mut canvas, state, input, "form", 200.0);
    ui.focus_default(&id!("t.name"));
    ui.text_field(
        id!("t.name"),
        Rect::new(100.0, 100.0, 200.0, 60.0),
        "name",
        &mut form.name,
        Field::text(8),
    );
    ui.text_field(
        id!("t.password"),
        Rect::new(100.0, 170.0, 200.0, 60.0),
        "password",
        &mut form.secret,
        Field::secret(64),
    );
    form.event = ui.list(
        id!("t.rows"),
        Rect::new(100.0, 240.0, 300.0, 5.0 * (ui.line() + 4.0) + 4.0),
        &[0.0, 0.8],
        &rows(),
        &mut form.picked,
    );
    if ui.button(id!("t.ok"), Rect::new(100.0, 500.0, 90.0, 34.0), "OK") {
        form.ok += 1;
    }
    if ui.button(
        id!("t.cancel"),
        Rect::new(200.0, 500.0, 90.0, 34.0),
        "Cancel",
    ) {
        form.cancel += 1;
    }
    ui.end();
}

fn form() -> (Form, UiState) {
    (
        Form {
            name: String::new(),
            secret: String::new(),
            picked: 0,
            ok: 0,
            cancel: 0,
            event: ListEvent::None,
        },
        UiState::default(),
    )
}

fn click(at: (f32, f32)) -> [UiInput; 2] {
    [
        UiInput {
            cursor: at,
            pressed: true,
            down: true,
            ..Default::default()
        },
        UiInput {
            cursor: at,
            released: true,
            ..Default::default()
        },
    ]
}

fn typed(text: &str) -> UiInput {
    UiInput {
        text: text.into(),
        ..Default::default()
    }
}

fn keys(keys: &[Key]) -> UiInput {
    UiInput {
        keys: keys.to_vec(),
        ..Default::default()
    }
}

#[test]
fn a_drag_across_the_paperdoll_turns_it_by_how_far_it_moved() {
    let mut canvas = Recorder::new(1920.0, 1080.0);
    let mut st = UiState::default();
    let r = Rect::new(600.0, 100.0, 700.0, 800.0);
    let mut input = UiInput {
        cursor: (900.0, 500.0),
        last_cursor: (0.0, 0.0),
        pressed: true,
        down: true,
        ..Default::default()
    };
    let s = scale_for(canvas.size(), 100.0, 0);
    let show = |canvas: &mut Recorder, st: &mut UiState, input: &UiInput| {
        let mut ui = Ui::begin(canvas, st, input, "equip", 100.0);
        ui.paperdoll_in(r, true);
        ui.end();
    };
    show(&mut canvas, &mut st, &input);
    assert_eq!(st.paperdoll_turn, 0.0, "the press itself turns nothing");
    input.pressed = false;
    input.last_cursor = input.cursor;
    input.cursor = (900.0 + TURN_DOTS * s * 0.5, 500.0);
    show(&mut canvas, &mut st, &input);
    assert!(
        (st.paperdoll_turn - 0.5).abs() < 1e-5,
        "half a turn: {}",
        st.paperdoll_turn
    );
    // The frame after, with the pointer still: no more turning.
    input.last_cursor = input.cursor;
    show(&mut canvas, &mut st, &input);
    assert!((st.paperdoll_turn - 0.5).abs() < 1e-5);
    input.down = false;
    input.released = true;
    input.cursor = (100.0, 100.0);
    show(&mut canvas, &mut st, &input);
    assert!(
        (st.paperdoll_turn - 0.5).abs() < 1e-5,
        "let go: the body stays"
    );
}

#[test]
fn a_click_inside_a_button_presses_it_and_one_outside_does_not() {
    let (mut f, mut st) = form();
    for input in click((145.0, 517.0)) {
        frame(&mut f, &mut st, &input);
    }
    assert_eq!((f.ok, f.cancel), (1, 0));
    // Just outside its right edge, in the gap between the two buttons.
    for input in click((195.0, 517.0)) {
        frame(&mut f, &mut st, &input);
    }
    assert_eq!((f.ok, f.cancel), (1, 0));
    // Pressed on one button and released on the other: nobody's click.
    let [press, _] = click((145.0, 517.0));
    frame(&mut f, &mut st, &press);
    let [_, release] = click((245.0, 517.0));
    frame(&mut f, &mut st, &release);
    assert_eq!((f.ok, f.cancel), (1, 0));
    for input in click((245.0, 517.0)) {
        frame(&mut f, &mut st, &input);
    }
    assert_eq!((f.ok, f.cancel), (1, 1));
}

#[test]
fn a_text_field_takes_characters_up_to_its_length_and_edits_in_the_middle() {
    let (mut f, mut st) = form();
    frame(&mut f, &mut st, &UiInput::default());
    assert_eq!(
        st.focus(),
        Some("t.name"),
        "the first field has the keyboard"
    );
    assert!(st.typing());
    frame(&mut f, &mut st, &typed("Aldric the Bold"));
    assert_eq!(f.name, "Aldric t", "eight characters and no more");
    frame(&mut f, &mut st, &keys(&[Key::Backspace, Key::Backspace]));
    assert_eq!(f.name, "Aldric");
    frame(&mut f, &mut st, &keys(&[Key::Home, Key::Right]));
    frame(&mut f, &mut st, &typed("x"));
    assert_eq!(f.name, "Axldric");
    frame(
        &mut f,
        &mut st,
        &keys(&[Key::Delete, Key::Left, Key::Backspace]),
    );
    assert_eq!(
        f.name, "xdric",
        "delete took the l, backspace the A before the caret"
    );
    frame(&mut f, &mut st, &keys(&[Key::End]));
    frame(&mut f, &mut st, &typed("čé\u{7}"));
    assert_eq!(
        f.name, "xdricč",
        "what the font cannot draw cannot be typed"
    );
}

#[test]
fn a_secret_is_shown_as_dots_and_not_told_to_scripts() {
    let (mut f, mut st) = form();
    frame(&mut f, &mut st, &keys(&[Key::Tab]));
    assert_eq!(st.focus(), Some("t.password"));
    let mut canvas = Recorder::new(1280.0, 720.0);
    let input = typed("hunter22");
    let mut ui = Ui::begin(&mut canvas, &mut st, &input, "form", 200.0);
    ui.text_field(
        id!("t.password"),
        Rect::new(100.0, 170.0, 200.0, 60.0),
        "password",
        &mut f.secret,
        Field::secret(64),
    );
    ui.end();
    assert_eq!(f.secret, "hunter22");
    assert!(canvas.texts.iter().any(|t| t.2 == "********"));
    assert!(canvas.texts.iter().all(|t| !t.2.contains("hunter")));
    assert!(st.seen.iter().all(|s| !s.text.contains("hunter")));
    assert!(st.shows("password"));
}

#[test]
fn tab_walks_the_focus_in_the_order_drawn_and_enter_presses_the_focused_button() {
    let (mut f, mut st) = form();
    frame(&mut f, &mut st, &UiInput::default());
    let mut order = Vec::new();
    for _ in 0..5 {
        frame(&mut f, &mut st, &keys(&[Key::Tab]));
        order.push(st.focus().unwrap().to_string());
    }
    assert_eq!(
        order,
        ["t.password", "t.rows", "t.ok", "t.cancel", "t.name"]
    );
    frame(&mut f, &mut st, &keys(&[Key::BackTab, Key::BackTab]));
    assert_eq!(st.focus(), Some("t.cancel"), "one step back per frame");
    frame(&mut f, &mut st, &keys(&[Key::BackTab]));
    assert_eq!(st.focus(), Some("t.ok"));
    frame(&mut f, &mut st, &keys(&[Key::Enter]));
    assert_eq!((f.ok, f.cancel), (1, 0));
}

/// MODES.md 18, CLIENT.md 3: a pad's arrows (`UiInput::roam`) move the focus to the
/// nearest thing that way where no widget takes them: a list keeps its Up and Down, a field
/// its Left and Right; a keyboard's arrows never move the focus.
#[test]
fn a_pad_s_arrows_take_the_focus_to_the_nearest_thing_that_way() {
    let (mut f, mut st) = form();
    frame(&mut f, &mut st, &UiInput::default());
    assert_eq!(st.focus(), Some("t.name"));
    let roam = |keys: &[Key]| UiInput {
        keys: keys.to_vec(),
        roam: true,
        ..Default::default()
    };
    frame(&mut f, &mut st, &keys(&[Key::Down]));
    assert_eq!(
        st.focus(),
        Some("t.name"),
        "a keyboard's arrow moves no focus"
    );
    frame(&mut f, &mut st, &roam(&[Key::Down]));
    assert_eq!(st.focus(), Some("t.password"));
    frame(&mut f, &mut st, &roam(&[Key::Down]));
    assert_eq!(st.focus(), Some("t.rows"));
    frame(&mut f, &mut st, &roam(&[Key::Down]));
    assert_eq!(
        (st.focus(), f.picked),
        (Some("t.rows"), 1),
        "the list's own"
    );
    frame(&mut f, &mut st, &roam(&[Key::Left]));
    assert_eq!(st.focus(), Some("t.rows"), "nothing to its left: it stays");
    frame(&mut f, &mut st, &roam(&[Key::Up]));
    assert_eq!((st.focus(), f.picked), (Some("t.rows"), 0));
    frame(&mut f, &mut st, &roam(&[Key::Up]));
    assert_eq!(st.focus(), Some("t.password"), "out of the list at its top");
    f.picked = 19;
    frame(&mut f, &mut st, &roam(&[Key::Down]));
    frame(&mut f, &mut st, &roam(&[Key::Down]));
    assert_eq!(
        st.focus(),
        Some("t.ok"),
        "out at its foot, to what is under it"
    );
    frame(&mut f, &mut st, &roam(&[Key::Right]));
    assert_eq!(st.focus(), Some("t.cancel"));
    frame(&mut f, &mut st, &roam(&[Key::Right]));
    assert_eq!(st.focus(), Some("t.cancel"), "nothing further: it stays");
    frame(&mut f, &mut st, &roam(&[Key::Up]));
    assert_eq!(
        st.focus(),
        Some("t.rows"),
        "the list stands over the buttons"
    );
    frame(&mut f, &mut st, &roam(&[Key::Down]));
    frame(&mut f, &mut st, &roam(&[Key::Enter]));
    assert_eq!((f.ok, st.focus()), (1, Some("t.ok")), "Enter on the focus");
    // A field keeps its caret's arrows.
    let mut st = UiState::default();
    let mut f = form().0;
    f.name = "abc".into();
    frame(&mut f, &mut st, &UiInput::default());
    frame(&mut f, &mut st, &roam(&[Key::Left]));
    assert_eq!(st.focus(), Some("t.name"));
}

/// CLIENT.md 3, the hook of typing: the record says which field has the keyboard, its
/// label, what it holds, and whether it is a secret (whose value it never holds).
#[test]
fn the_field_with_the_keyboard_is_told_with_what_it_holds_but_a_secret() {
    let (mut f, mut st) = form();
    f.name = "Vesna".into();
    f.secret = "hunter2".into();
    frame(&mut f, &mut st, &UiInput::default());
    assert_eq!(
        st.typing_field(),
        Some(("t.name".into(), "name".into(), false))
    );
    assert_eq!(st.field_text("t.name").as_deref(), Some("Vesna"));
    frame(&mut f, &mut st, &keys(&[Key::Tab]));
    assert_eq!(
        st.typing_field(),
        Some(("t.password".into(), "password".into(), true))
    );
    assert_eq!(
        st.field_text("t.password"),
        None,
        "a secret's value is never told"
    );
    frame(&mut f, &mut st, &keys(&[Key::Tab]));
    assert_eq!(st.typing_field(), None, "a list has the keyboard: no field");
}

#[test]
fn a_list_selects_scrolls_and_activates() {
    let (mut f, mut st) = form();
    frame(&mut f, &mut st, &keys(&[Key::Tab]));
    frame(&mut f, &mut st, &keys(&[Key::Tab]));
    assert_eq!(st.focus(), Some("t.rows"));
    frame(&mut f, &mut st, &keys(&[Key::Down, Key::Down]));
    assert_eq!((f.picked, f.event), (2, ListEvent::Picked));
    // Past the five rows that fit: the window follows the selection.
    frame(&mut f, &mut st, &keys(&[Key::PageDown]));
    assert_eq!(f.picked, 7);
    assert!(st.shows("row 7") && !st.shows("row 0"));
    frame(&mut f, &mut st, &keys(&[Key::End]));
    assert_eq!(f.picked, 19);
    assert!(st.shows("row 19") && st.shows("row 15") && !st.shows("row 14"));
    frame(&mut f, &mut st, &keys(&[Key::Enter]));
    assert_eq!(f.event, ListEvent::Activated);
    // The wheel moves the window, not the selection.
    let wheel = UiInput {
        cursor: (150.0, 260.0),
        wheel: 3.0,
        ..Default::default()
    };
    frame(&mut f, &mut st, &wheel);
    assert_eq!(f.picked, 19);
    assert!(st.shows("row 12") && !st.shows("row 19"));
    // A click picks the row under it; a double click activates it.
    let row = st.find("row 13").unwrap().rect.centre();
    let [press, release] = click(row);
    frame(&mut f, &mut st, &press);
    assert_eq!((f.picked, f.event), (13, ListEvent::Picked));
    frame(&mut f, &mut st, &release);
    let double = UiInput {
        double: true,
        ..press.clone()
    };
    frame(&mut f, &mut st, &double);
    assert_eq!((f.picked, f.event), (13, ListEvent::Activated));
}

#[test]
fn a_double_click_is_two_presses_on_one_row() {
    let (mut f, mut st) = form();
    frame(&mut f, &mut st, &UiInput::default());
    // The first press was on a button (the one that put the list under the pointer,
    // say), the second lands on a row: the row is picked, and that is all.
    for input in click((145.0, 517.0)) {
        frame(&mut f, &mut st, &input);
    }
    let row = st.find("row 3").unwrap().rect.centre();
    let second = UiInput {
        cursor: row,
        pressed: true,
        down: true,
        double: true,
        ..Default::default()
    };
    frame(&mut f, &mut st, &second);
    assert_eq!((f.picked, f.event), (3, ListEvent::Picked));
    // One press on a row and the next on another: picked, not activated.
    let other = UiInput {
        cursor: st.find("row 1").unwrap().rect.centre(),
        ..second.clone()
    };
    frame(&mut f, &mut st, &other);
    assert_eq!((f.picked, f.event), (1, ListEvent::Picked));
    // Twice on the same: that is a double click.
    frame(&mut f, &mut st, &other);
    assert_eq!((f.picked, f.event), (1, ListEvent::Activated));
}

#[test]
fn a_selection_made_elsewhere_is_scrolled_into_view() {
    let (mut f, mut st) = form();
    frame(&mut f, &mut st, &UiInput::default());
    assert!(st.shows("row 0") && !st.shows("row 17"));
    // The screen picked a row by itself (the character played last, the one just
    // made): the list shows it.
    f.picked = 17;
    frame(&mut f, &mut st, &UiInput::default());
    assert!(st.shows("row 17"), "{:?}", st.seen.last());
    // The wheel may still look elsewhere without the selection pulling it back.
    let wheel = UiInput {
        cursor: (150.0, 260.0),
        wheel: 8.0,
        ..Default::default()
    };
    frame(&mut f, &mut st, &wheel);
    frame(&mut f, &mut st, &UiInput::default());
    assert!(!st.shows("row 17") && st.shows("row 5"));
}

#[test]
fn what_is_clicked_is_found_by_its_name_not_by_a_part_of_it() {
    let mut st = UiState::default();
    let mut picked = 0usize;
    let (mut on, mut size) = (false, 2usize);
    let mut canvas = Recorder::new(1280.0, 720.0);
    let input = UiInput::default();
    let mut ui = Ui::begin(&mut canvas, &mut st, &input, "characters", 340.0);
    let rows = vec![
        vec!["Player One".to_string(), "blade".to_string()],
        vec!["Aldric".to_string(), "frostweaver".to_string()],
    ];
    ui.list(
        id!("t.characters"),
        Rect::new(10.0, 10.0, 400.0, 80.0),
        &[0.0, 0.5],
        &rows,
        &mut picked,
    );
    ui.button_if(
        id!("t.play"),
        Rect::new(10.0, 100.0, 80.0, 30.0),
        "Play",
        false,
    );
    ui.button(
        id!("t.log_out"),
        Rect::new(100.0, 100.0, 120.0, 30.0),
        "Log out",
    );
    ui.checkbox(
        id!("t.show_the_password"),
        Rect::new(10.0, 140.0, 300.0, 30.0),
        "show the password",
        &mut on,
    );
    ui.choice(
        id!("t.size_of_text"),
        Rect::new(10.0, 180.0, 400.0, 60.0),
        "size of text",
        &["by the window", "1", "2", "3", "4"],
        &mut size,
    );
    ui.end();
    // Play is off: nothing answers to it, least of all the row of Player One.
    assert!(st.find("Play").is_none());
    assert_eq!(st.find("Player One").map(|s| s.kind), Some(SeenKind::Row));
    assert_eq!(
        st.find("Aldric  frostweaver").map(|s| s.kind),
        Some(SeenKind::Row)
    );
    assert!(
        st.find("Aldric  frost").is_none(),
        "a part of a cell is not its name"
    );
    assert_eq!(
        st.find("show the password").map(|s| s.kind),
        Some(SeenKind::Check)
    );
    assert!(st.find("show").is_none());
    assert!(st.find("Log out").is_some() && st.find("Log").is_none());
    // One of a few: each is found by the label and its own word; the lit one says so.
    assert!(st.shows("size of text 2: on") && !st.shows("size of text 3: on"));
    let three = st.find("size of text 3").expect("the option").rect.centre();
    for input in click(three) {
        let mut canvas = Recorder::new(1280.0, 720.0);
        let mut ui = Ui::begin(&mut canvas, &mut st, &input, "characters", 340.0);
        ui.choice(
            id!("t.size_of_text"),
            Rect::new(10.0, 180.0, 400.0, 60.0),
            "size of text",
            &["by the window", "1", "2", "3", "4"],
            &mut size,
        );
        ui.end();
    }
    assert_eq!(size, 3);
}

#[test]
fn text_that_did_not_fit_is_known_of() {
    let mut st = UiState::default();
    let mut canvas = Recorder::new(1280.0, 720.0);
    let input = UiInput::default();
    let mut ui = Ui::begin(&mut canvas, &mut st, &input, "notes", 340.0);
    let line = ui.line();
    // Room for two lines, words for three; and a label cut at its width.
    ui.paragraph(
        Rect::new(10.0, 10.0, 120.0, 2.0 * line),
        TEXT,
        "one two three four five six seven eight",
    );
    ui.paragraph(Rect::new(10.0, 100.0, 400.0, 2.0 * line), TEXT, "this fits");
    ui.label(10.0, 200.0, 60.0, TEXT, "a label too long for it");
    ui.label(10.0, 230.0, 0.0, TEXT, "a label as long as it likes");
    ui.end();
    assert_eq!(
        st.clipped,
        [
            "one two three four five six seven eight",
            "a label too long for it"
        ]
    );
}

#[test]
fn the_focus_does_not_survive_a_change_of_screen() {
    let (mut f, mut st) = form();
    frame(&mut f, &mut st, &keys(&[Key::Tab]));
    assert!(st.focus().is_some());
    let mut canvas = Recorder::new(1280.0, 720.0);
    let input = UiInput::default();
    let mut ui = Ui::begin(&mut canvas, &mut st, &input, "other", 200.0);
    assert!(!ui.button(id!("t.back"), Rect::new(0.0, 0.0, 50.0, 20.0), "Back"));
    ui.end();
    assert_eq!(st.focus(), None);
    assert_eq!(st.screen, "other");
    assert!(st.shows("Back") && !st.shows("OK"));
}

#[test]
fn checkboxes_and_sliders_change_by_mouse_and_keys() {
    let mut st = UiState::default();
    let (mut on, mut v) = (false, 1.0f32);
    let run = |st: &mut UiState, input: &UiInput, on: &mut bool, v: &mut f32| {
        let mut canvas = Recorder::new(1280.0, 720.0);
        let mut ui = Ui::begin(&mut canvas, st, input, "settings", 200.0);
        ui.checkbox(
            id!("t.invert"),
            Rect::new(10.0, 10.0, 200.0, 30.0),
            "invert",
            on,
        );
        ui.slider(
            id!("t.speed"),
            Rect::new(10.0, 50.0, 200.0, 50.0),
            "speed",
            v,
            (0.0, 2.0),
            "middling",
        );
        ui.end();
    };
    for input in click((20.0, 25.0)) {
        run(&mut st, &input, &mut on, &mut v);
    }
    assert!(on);
    assert!(st.shows("invert: on"));
    // A press at three quarters of the track.
    let [press, release] = click((160.0, 85.0));
    run(&mut st, &press, &mut on, &mut v);
    assert!((v - 1.5).abs() < 0.01, "{v}");
    run(&mut st, &release, &mut on, &mut v);
    run(&mut st, &keys(&[Key::Left]), &mut on, &mut v);
    assert!((v - 1.4).abs() < 0.01, "{v}");
}

#[test]
fn text_wraps_at_words() {
    assert_eq!(wrap("a wall of iron", 6), ["a wall", "of", "iron"]);
    assert_eq!(wrap("unbreakable", 4), ["unbr", "eaka", "ble"]);
    assert_eq!(wrap("one\ntwo", 10), ["one", "two"]);
    assert_eq!(wrap("", 10), [""]);
}

#[test]
fn the_scale_grows_with_the_frame_and_keeps_a_panel_inside_it() {
    // A phone (2.625 at 2340 by 1080 lines) asks for 3 and gets it in fullscreen; a
    // tablet at 2 gets 2; a desktop's 1 is still 2, a finger being wide.
    assert_eq!(touch_scale(2.625), 3);
    assert_eq!(touch_scale(2.0), 2);
    assert_eq!(touch_scale(1.0), 2);
    assert_eq!(touch_scale(4.5), 4);
    // Before the game a tablet's frame (1024 by 768 at 2) has room for 3; a phone's has not.
    assert_eq!(front_scale((2048.0, 1536.0), 2), 3);
    assert_eq!(front_scale((1536.0, 2048.0), 2), 2);
    assert_eq!(front_scale((2340.0, 1080.0), 3), 3);
    assert_eq!(front_scale((2796.0, 1290.0), 3), 3);
    assert_eq!(scale_for((2340.0, 1080.0), 340.0, touch_scale(2.625)), 3.0);
    assert_eq!(scale_for((2340.0, 980.0), 340.0, touch_scale(2.625)), 2.0);
    assert_eq!(scale_for((640.0, 360.0), 300.0, 0), 1.0);
    assert_eq!(scale_for((1280.0, 720.0), 300.0, 0), 2.0);
    assert_eq!(scale_for((1920.0, 1080.0), 300.0, 0), 2.0);
    assert_eq!(scale_for((3840.0, 2160.0), 300.0, 0), 4.0);
    // Too low for the tallest panel (340 units since the inventory grew its grid and
    // equip panel, LOOK.md 4) at the scale its height would give: one less.
    assert_eq!(scale_for((960.0, 540.0), 300.0, 0), 1.0);
    assert_eq!(scale_for((1024.0, 600.0), 300.0, 0), 1.0);
    assert_eq!(scale_for((1024.0, 760.0), 300.0, 0), 2.0);
    // A scale somebody chose gives way the same, in both directions.
    assert_eq!(scale_for((1920.0, 1080.0), 340.0, 1), 1.0);
    assert_eq!(scale_for((1920.0, 1080.0), 340.0, 4), 3.0);
    assert_eq!(scale_for((1280.0, 720.0), 340.0, 4), 2.0);
    assert_eq!(scale_for((640.0, 360.0), 340.0, 3), 1.0);
    // A tall narrow window: the panel must still fit.
    assert_eq!(scale_for((700.0, 1200.0), 300.0, 0), 2.0);
    assert_eq!(scale_for((250.0, 1200.0), 300.0, 0), 1.0);
}

/// One frame of a screen made of what `draw` draws, at 1280×720.
fn one_frame(state: &mut UiState, input: &UiInput, draw: impl FnOnce(&mut Ui<'_, Recorder>)) {
    let mut canvas = Recorder::new(1280.0, 720.0);
    let mut ui = Ui::begin(&mut canvas, state, input, "ids", 300.0);
    draw(&mut ui);
    ui.end();
}

#[test]
fn an_id_is_made_of_lower_case_parts_and_composes() {
    assert_eq!(id!("login.submit").as_str(), "login.submit");
    assert_eq!(Id::of("create.body", "Elder").as_str(), "create.body.elder");
    assert_eq!(Id::of("bag.quick", "bar F").as_str(), "bag.quick.bar_f");
    assert_eq!(Id::n("hud.cell", 2).as_str(), "hud.cell.2");
    assert_eq!(Id::of("chat", "").as_str(), "chat._");
    for good in ["a", "menu.back", "hud.cell.2", "bag.item.great_helm"] {
        assert!(Id::well_formed(good), "{good}");
    }
    for bad in [
        "",
        "Menu.back",
        "menu..back",
        "menu.",
        "menu back",
        "menu:back",
    ] {
        assert!(!Id::well_formed(bad), "{bad}");
    }
}

#[test]
fn two_widgets_with_one_id_in_a_frame_are_told_of() {
    let mut state = UiState::default();
    let input = UiInput::default();
    one_frame(&mut state, &input, |ui| {
        ui.button(id!("t.go"), Rect::new(10.0, 10.0, 80.0, 30.0), "Go");
        ui.button(id!("t.go"), Rect::new(10.0, 50.0, 80.0, 30.0), "Go on");
        ui.button(id!("t.back"), Rect::new(10.0, 90.0, 80.0, 30.0), "Back");
    });
    assert_eq!(state.duplicate_ids, ["t.go"]);
    one_frame(&mut state, &input, |ui| {
        ui.button(id!("t.go"), Rect::new(10.0, 10.0, 80.0, 30.0), "Go");
        ui.button(id!("t.back"), Rect::new(10.0, 90.0, 80.0, 30.0), "Go");
    });
    assert!(
        state.duplicate_ids.is_empty(),
        "the same words are not the same widget"
    );
}

#[test]
fn a_widget_keeps_its_focus_and_its_address_when_its_words_change() {
    let mut state = UiState::default();
    let at = Rect::new(10.0, 10.0, 120.0, 30.0);
    one_frame(&mut state, &keys(&[Key::Tab]), |ui| {
        ui.button(id!("t.go"), at, "Go");
    });
    assert_eq!(state.focus(), Some("t.go"));
    // Another language, a rename: the same widget.
    let mut pressed = false;
    one_frame(&mut state, &keys(&[Key::Enter]), |ui| {
        pressed = ui.button(id!("t.go"), at, "Kreni");
    });
    assert!(pressed, "Enter presses the widget that had the keyboard");
    assert_eq!(state.focus(), Some("t.go"));
    assert_eq!(state.find("#t.go").map(|s| s.text.as_str()), Some("Kreni"));
    assert!(state.find("Go").is_none() && state.find("Kreni").is_some());
}

#[test]
fn the_record_says_id_words_style_ground_and_state() {
    let mut state = UiState::default();
    let input = UiInput::default();
    let mut ticked = true;
    let mut which = 1;
    one_frame(&mut state, &input, |ui| {
        let inside = ui.panel(Rect::new(0.0, 0.0, 600.0, 400.0), "Things");
        ui.button_or(
            id!("t.sell"),
            Rect::new(inside.x, 60.0, 100.0, 30.0),
            "Sell",
            Some("no stall"),
        );
        ui.button_if(
            id!("t.wear"),
            Rect::new(inside.x, 100.0, 100.0, 30.0),
            "Wear",
            false,
        );
        ui.checkbox(
            id!("t.mute"),
            Rect::new(inside.x, 140.0, 200.0, 30.0),
            "no sound",
            &mut ticked,
        );
        ui.choice(
            id!("t.style"),
            Rect::new(inside.x, 180.0, 400.0, 60.0),
            "style",
            &["Action", "Classic"],
            &mut which,
        );
        ui.text(Style::Head, Ink::Gold, inside.x, 250.0, "Vesna");
        let page = ui.paper(Rect::new(inside.x, 280.0, 300.0, 100.0));
        ui.text(Style::Small, Ink::Dim, page.x, page.y, "stage 2 of 6");
    });
    let sell = state
        .find_id("t.sell")
        .expect("an off button is in the record");
    assert!(sell.off && sell.text == "Sell (off: no stall)");
    assert!(
        state.find("#t.sell").is_none(),
        "what is off is not clicked"
    );
    let wear = state.find_id("t.wear").expect("a silent off button too");
    assert_eq!((wear.kind, wear.off), (SeenKind::Off, true));
    assert!(
        !state.shows("Wear"),
        "found by its id only, as before it was not there"
    );
    assert!(state.shows("#t.wear off") && !state.shows("#t.wear on"));
    assert!(state.shows("#t.mute picked") && state.shows("#t.mute says \"no sound\""));
    assert!(state.shows("#t.style.classic picked") && !state.shows("#t.style.action picked"));
    assert!(state.shows("no #t.gone") && !state.shows("no #t.mute") && !state.shows("#t.gone"));
    let title = state.seen.iter().find(|s| s.text == "Things").unwrap();
    assert_eq!((title.style, title.ground), (Style::Title, Ground::Wood));
    let name = state.seen.iter().find(|s| s.text == "Vesna").unwrap();
    assert_eq!(
        (name.style, name.ground, name.id.clone()),
        (Style::Head, Ground::Wood, None)
    );
    let small = state
        .seen
        .iter()
        .find(|s| s.text == "stage 2 of 6")
        .unwrap();
    assert_eq!((small.style, small.ground), (Style::Small, Ground::Paper));
    let dump = state.dump();
    assert!(
        dump.contains("#t.sell Label off \"Sell (off: no stall)\""),
        "{dump}"
    );
    assert!(dump.contains("#t.style.classic Check picked"), "{dump}");
    assert!(state.duplicate_ids.is_empty());
}

// ---- the kit (CLIENT.md 3, UI-01b) ----

fn press_at(at: (f32, f32)) -> UiInput {
    UiInput {
        cursor: at,
        last_cursor: at,
        pressed: true,
        released: true,
        ..Default::default()
    }
}

#[test]
fn rows_grids_and_cuts_hand_out_what_they_were_given() {
    let area = Rect::new(10.0, 20.0, 300.0, 40.0);
    let mut row = Row::new(area, 10.0);
    assert_eq!(row.take(50.0), Rect::new(10.0, 20.0, 50.0, 40.0));
    assert_eq!(row.take_right(40.0), Rect::new(270.0, 20.0, 40.0, 40.0));
    assert_eq!(row.rest(), Rect::new(70.0, 20.0, 190.0, 40.0));
    let parts = row.weights(&[2.0, 1.0]);
    assert_eq!(
        (parts[0].x, parts[0].w, parts[1].x, parts[1].w),
        (70.0, 120.0, 200.0, 60.0)
    );
    assert_eq!(Row::new(area, 0.0).split(3).len(), 3);
    let grid = Grid::new(area, 3, (36.0, 36.0), 2.0);
    assert_eq!(grid.cell(4), Rect::new(48.0, 58.0, 36.0, 36.0));
    assert_eq!(grid.height(7), 3.0 * 36.0 + 2.0 * 2.0);
    let mut r = area;
    assert_eq!(r.cut_top(10.0), Rect::new(10.0, 20.0, 300.0, 10.0));
    assert_eq!(r.cut_bottom(5.0), Rect::new(10.0, 55.0, 300.0, 5.0));
    assert_eq!(r.cut_left(100.0).w, 100.0);
    assert_eq!(r, Rect::new(110.0, 30.0, 200.0, 25.0));
    assert_eq!(
        area.centre_in(100.0, 20.0),
        Rect::new(110.0, 30.0, 100.0, 20.0)
    );
    let mut col = Column::new(area, 2.0);
    assert_eq!(col.take_bottom(10.0), Rect::new(10.0, 50.0, 300.0, 10.0));
    assert_eq!(col.rows(2, 8.0)[1], Rect::new(10.0, 30.0, 300.0, 8.0));
}

#[test]
fn a_dry_run_measures_what_would_be_drawn_and_leaves_no_trace() {
    let mut state = UiState::default();
    let input = press_at((20.0, 20.0));
    let mut pressed_dry = true;
    let mut reach = (0.0, 0.0);
    one_frame(&mut state, &input, |ui| {
        reach = ui.dry_run(|dry| {
            pressed_dry = dry.button(id!("t.dry"), Rect::new(0.0, 0.0, 120.0, 40.0), "Go");
            dry.text(Style::Head, Ink::Bone, 0.0, 60.0, "a line under it");
        });
    });
    assert!(!pressed_dry, "no input reaches a dry run");
    assert!(reach.0 >= 120.0 && reach.1 > 60.0, "{reach:?}");
    assert!(state.find_id("t.dry").is_none() && !state.shows("a line under it"));
}

#[test]
fn a_window_has_tabs_a_close_button_and_takes_escape() {
    let mut state = UiState::default();
    let r = Rect::new(100.0, 60.0, 800.0, 500.0);
    let tabs = [("me", "Me"), ("gear", "Gear")];
    let mut tab = 0;
    let mut out = None;
    one_frame(&mut state, &UiInput::default(), |ui| {
        out = Some(ui.window(&id!("t.win"), r, (Style::Head, "Vesna"), &tabs, &mut tab));
    });
    let win = out.unwrap();
    assert!(!win.closed && win.inner.y > r.y && win.inner.h > 0.0);
    assert!(state.shows("#t.win.tab.me picked") && state.shows("#t.win.close on"));
    let gear = state.find("#t.win.tab.gear").unwrap().rect.centre();
    one_frame(&mut state, &press_at(gear), |ui| {
        ui.window(&id!("t.win"), r, (Style::Head, "Vesna"), &tabs, &mut tab);
    });
    assert_eq!(tab, 1);
    one_frame(&mut state, &keys(&[Key::Escape]), |ui| {
        out = Some(ui.window(&id!("t.win"), r, (Style::Head, "Vesna"), &tabs, &mut tab));
    });
    assert!(out.unwrap().closed);
}

#[test]
fn a_stepper_steps_and_a_segmented_choice_picks_by_mouse_and_keys() {
    let mut state = UiState::default();
    let at = Rect::new(40.0, 40.0, 160.0, 44.0);
    let seg = Rect::new(40.0, 120.0, 400.0, 44.0);
    let options = [
        ("action", "Action"),
        ("classic", "Classic"),
        ("first", "First person"),
    ];
    let mut step = 0;
    let mut which = 0;
    let draw = |state: &mut UiState, input: &UiInput, step: &mut i32, which: &mut usize| {
        one_frame(state, input, |ui| {
            *step = ui.stepper(&id!("t.pts"), at, "14", None, Some("every point is placed"));
            ui.segmented(&id!("t.style"), seg, &options, which);
        });
    };
    draw(&mut state, &UiInput::default(), &mut step, &mut which);
    assert!(state.shows("#t.pts.plus off") && state.shows("#t.pts says \"14\""));
    let minus = state.find("#t.pts.minus").unwrap().rect.centre();
    draw(&mut state, &press_at(minus), &mut step, &mut which);
    assert_eq!(step, -1);
    let classic = state.find("#t.style.classic").unwrap().rect.centre();
    draw(&mut state, &press_at(classic), &mut step, &mut which);
    assert_eq!((step, which), (0, 1));
    // By the keyboard: the focus is on Classic after the click; Tab goes on, Enter picks.
    draw(&mut state, &keys(&[Key::Tab]), &mut step, &mut which);
    assert_eq!(state.focus(), Some("t.style.first"));
    draw(&mut state, &keys(&[Key::Enter]), &mut step, &mut which);
    assert_eq!(which, 2);
    assert!(state.shows("#t.style.first picked") && state.duplicate_ids.is_empty());
}

/// The skin's rule (LOOK.md 2): the words on a piece stand on the piece. A key cap is
/// paper on wood, so its letter is ink; on a card the cap is the dark one and the letter
/// bone. And a finger's device reads small print in the text face.
#[test]
fn a_key_cap_carries_its_own_ink_and_small_print_is_text_on_touch() {
    let mut canvas = Recorder::with_bundle(1920.0, 1080.0);
    let mut state = UiState::default();
    let input = UiInput::default();
    let mut ui = Ui::begin(&mut canvas, &mut state, &input, "caps", 200.0);
    ui.keycap_told(100.0, 100.0, "E");
    let on_paper = ui.paper(Rect::new(300.0, 100.0, 300.0, 200.0));
    ui.keycap_told(on_paper.x, on_paper.y, "Q");
    let (small, text) = (
        ui.measure(Style::Small, "Guard"),
        ui.measure(Style::Text, "Guard"),
    );
    assert!(small < text, "small print is smaller at a desk");
    ui.touch = true;
    assert_eq!(ui.measure(Style::Small, "Guard"), text);
    assert_eq!(ui.line_of(Style::Small), ui.line_of(Style::Text));
    ui.end();
    let ink = |cap: &str| canvas.inks.iter().find(|i| i.4 == cap).expect("the cap").3;
    assert_eq!(ink("E"), theme::ink_of(Ink::Bone, Ground::Paper));
    assert_eq!(ink("Q"), theme::ink_of(Ink::Bone, Ground::Wood));
    assert_contrast(&canvas, "caps", 4.5, &[]);
    let least = contrasts(&canvas).iter().map(|c| c.1).fold(21.0, f32::min);
    assert!(
        least > 4.5 && least < 21.0,
        "the caps were measured: {least}"
    );
}

#[test]
fn a_cell_says_its_name_whole_and_a_locked_one_is_not_pressed() {
    let mut state = UiState::default();
    let ready = CellView {
        icon: None,
        kind: "signature",
        cap: "5",
        name: "Seal of Silence",
        note: "",
        state: IconState::Ready,
        next: false,
        cooling: None,
        count: None,
    };
    let locked = CellView {
        name: "Sweep",
        note: "the Yard",
        state: IconState::Locked,
        next: true,
        ..ready
    };
    let (mut a, mut b) = (false, false);
    let draw = |state: &mut UiState, input: &UiInput, a: &mut bool, b: &mut bool| {
        one_frame(state, input, |ui| {
            *a = ui.cell(&id!("t.cell.0"), 100.0, 100.0, 88.0, &ready);
            *b = ui.cell(&id!("t.cell.1"), 220.0, 100.0, 88.0, &locked);
        });
    };
    draw(&mut state, &press_at((140.0, 140.0)), &mut a, &mut b);
    assert!(a && !b);
    draw(&mut state, &press_at((260.0, 140.0)), &mut a, &mut b);
    assert!(!a && !b, "a locked cell takes no press");
    assert!(state.shows("#t.cell.1 off") && state.shows("the Yard"));
    assert!(
        state.shows_image("kind/signature"),
        "no picture: the kind's glyph, not the name"
    );
    assert!(state.clipped.is_empty());
}

#[test]
fn a_tip_stands_beside_its_subject_and_is_raised_by_rest_and_by_focus() {
    let mut state = UiState::default();
    let subject = Rect::new(1100.0, 600.0, 120.0, 40.0);
    let lines = || {
        vec![
            ("Sell".to_string(), TEXT),
            ("You sell from your own stall.".to_string(), FAINT),
        ]
    };
    let draw = |state: &mut UiState, input: &UiInput| {
        one_frame(state, input, |ui| {
            ui.button(id!("t.sell"), subject, "Sell");
            ui.tip_on(&id!("t.sell"), subject, Side::Right, lines);
        });
    };
    let over = |time: f32| UiInput {
        cursor: subject.centre(),
        last_cursor: subject.centre(),
        time,
        ..Default::default()
    };
    draw(&mut state, &over(1.0));
    assert!(
        !state.shows("tooltip:"),
        "not before the pointer has rested"
    );
    draw(&mut state, &over(1.2));
    let tip = state
        .seen
        .iter()
        .find(|s| s.text.starts_with("tooltip: Sell"))
        .expect("a tip")
        .rect;
    // No room to the right of a subject at the frame's edge: it goes to the other side,
    // inside the frame, and never over what it explains.
    assert!(
        tip.x + tip.w <= subject.x && tip.x >= 0.0 && tip.y + tip.h <= 720.0,
        "{tip:?}"
    );
    // Away, then with the keyboard on it.
    draw(&mut state, &UiInput::default());
    assert!(!state.shows("tooltip:"));
    draw(&mut state, &keys(&[Key::Tab]));
    draw(&mut state, &UiInput::default());
    assert!(state.shows("tooltip: Sell"), "the focus raises it too");
}

#[test]
fn the_keyboard_reaches_pictures_grids_and_slots() {
    let mut state = UiState::default();
    let things: Vec<SlotThing> = (0..5)
        .map(|i| SlotThing {
            id: 10 + i,
            name: format!("thing {i}"),
            key: format!("k{i}"),
            ..Default::default()
        })
        .collect();
    let mut picked: Option<i64> = None;
    let mut fire = false;
    let mut event = ListEvent::None;
    let tip = |_: &SlotThing| -> TipLines { vec![("a thing".to_string(), TEXT)] };
    let draw = |state: &mut UiState,
                input: &UiInput,
                picked: &mut Option<i64>,
                fire: &mut bool,
                event: &mut ListEvent| {
        one_frame(state, input, |ui| {
            if ui.picture_box(
                id!("t.fire"),
                Rect::new(20.0, 20.0, 80.0, 110.0),
                "elem_fire",
                "Fire",
                *fire,
                None,
                &Vec::new,
            ) {
                *fire = !*fire;
            }
            *event = ui.grid(
                id!("t.item"),
                Rect::new(20.0, 160.0, 240.0, 160.0),
                "things",
                3,
                6,
                &things,
                picked,
                0.0,
                &tip,
            );
            ui.drop_slot(
                id!("t.slot"),
                Rect::new(320.0, 160.0, 72.0, 72.0),
                "weapon",
                things.first(),
                &tip,
            );
        });
    };
    draw(
        &mut state,
        &keys(&[Key::Tab]),
        &mut picked,
        &mut fire,
        &mut event,
    );
    assert_eq!(state.focus(), Some("t.fire"));
    draw(
        &mut state,
        &keys(&[Key::Enter]),
        &mut picked,
        &mut fire,
        &mut event,
    );
    assert!(fire, "Enter picks the picture that has the keyboard");
    draw(
        &mut state,
        &keys(&[Key::Tab]),
        &mut picked,
        &mut fire,
        &mut event,
    );
    assert_eq!(state.focus(), Some("t.item"));
    draw(
        &mut state,
        &keys(&[Key::Right]),
        &mut picked,
        &mut fire,
        &mut event,
    );
    assert_eq!(picked, Some(10), "the first arrow picks the first thing");
    draw(
        &mut state,
        &keys(&[Key::Right, Key::Down]),
        &mut picked,
        &mut fire,
        &mut event,
    );
    assert_eq!(
        picked,
        Some(14),
        "right to the second, down a row of three to the fifth"
    );
    draw(
        &mut state,
        &keys(&[Key::Up, Key::Enter]),
        &mut picked,
        &mut fire,
        &mut event,
    );
    assert_eq!((picked, event), (Some(11), ListEvent::Activated));
    for (at, double, want) in [
        ((40.0, 180.0), false, (Some(10), ListEvent::Picked)),
        ((40.0, 180.0), true, (Some(10), ListEvent::Activated)),
        ((40.0, 180.0), false, (Some(10), ListEvent::None)),
        ((110.0, 180.0), true, (Some(11), ListEvent::Picked)),
    ] {
        let press = UiInput {
            cursor: at,
            pressed: true,
            double,
            ..Default::default()
        };
        draw(&mut state, &press, &mut picked, &mut fire, &mut event);
        assert_eq!((picked, event), want, "{at:?} double {double}");
    }
    draw(
        &mut state,
        &keys(&[Key::Tab]),
        &mut picked,
        &mut fire,
        &mut event,
    );
    assert_eq!(state.focus(), Some("t.slot"));
    draw(
        &mut state,
        &UiInput::default(),
        &mut picked,
        &mut fire,
        &mut event,
    );
    assert!(
        state.shows("tooltip: a thing"),
        "a slot with the keyboard says what is in it"
    );
}

#[test]
fn rows_of_ones_own_pick_scroll_and_activate() {
    let mut state = UiState::default();
    let r = Rect::new(20.0, 20.0, 300.0, 90.0);
    let mut selected = NONE;
    let mut out = (Vec::new(), ListEvent::None);
    let draw = |state: &mut UiState,
                input: &UiInput,
                selected: &mut usize,
                out: &mut (Vec<(usize, Rect)>, ListEvent)| {
        one_frame(state, input, |ui| {
            *out = ui.rows(&id!("t.stage"), r, 6, 30.0, selected);
        });
    };
    draw(&mut state, &press_at((40.0, 55.0)), &mut selected, &mut out);
    assert_eq!((selected, out.0.len(), out.1), (1, 3, ListEvent::Picked));
    draw(
        &mut state,
        &keys(&[Key::Down, Key::Down, Key::Down]),
        &mut selected,
        &mut out,
    );
    assert_eq!(selected, 4);
    assert_eq!(
        out.0.first().map(|(i, _)| *i),
        Some(2),
        "the pick is kept in view"
    );
    draw(&mut state, &keys(&[Key::Enter]), &mut selected, &mut out);
    assert_eq!(out.1, ListEvent::Activated);
    assert!(state.shows("#t.stage.4 picked"));
}

/// Every piece in every state, on both grounds, at every size: inside the frame, no id
/// twice, nothing cut, and the words legible by the rule of the redesign (4.5) with the
/// bundle's real faces. What is written in the ink `Off` waits for the skin's colours.
#[test]
fn the_gallery_is_whole_and_legible_at_every_size() {
    for (w, h) in SIZES {
        if h < 700.0 {
            continue; // the gallery is a page for 640×360 dots and up at scale 2
        }
        for which in [1, 2] {
            let mut canvas = Recorder::with_bundle(w, h);
            let mut state = UiState::default();
            let input = UiInput::default();
            let mut ui = Ui::begin(&mut canvas, &mut state, &input, "gallery", 600.0);
            gallery(&mut ui, which);
            ui.end();
            assert!(
                state.duplicate_ids.is_empty(),
                "{w}x{h}: {:?}",
                state.duplicate_ids
            );
            assert!(state.clipped.is_empty(), "{w}x{h}: {:?}", state.clipped);
            for seen in &state.seen {
                let r = seen.rect;
                assert!(
                    r.x >= -0.5 && r.y >= -0.5 && r.x + r.w <= w + 0.5 && r.y + r.h <= h + 0.5,
                    "{w}x{h}: {:?} at {r:?} is outside the frame",
                    seen.text
                );
            }
            assert_contrast(&canvas, "gallery", 4.5, &[]);
        }
    }
}

#[test]
fn the_record_as_a_table_has_a_line_a_thing_and_the_text_last() {
    let mut state = UiState::default();
    one_frame(&mut state, &UiInput::default(), |ui| {
        ui.button(id!("t.go"), Rect::new(100.0, 100.0, 80.0, 40.0), "Go");
        ui.text(Style::Head, Ink::Dim, 100.0, 200.0, "two\twords");
    });
    let table = state.table();
    let lines: Vec<&str> = table.lines().collect();
    assert_eq!(lines[0].split('\t').count(), 11);
    assert_eq!(
        lines[1],
        "Button\tt.go\t100\t100\t80\t40\tText\tWood\t0\t0\tGo"
    );
    assert!(lines[2].starts_with("Label\t\t100\t200\t"));
    assert!(lines[2].ends_with("\tHead\tWood\t0\t0\ttwo words"));
}

#[test]
fn what_is_scrolled_out_of_sight_is_not_drawn_pressed_or_on_the_record() {
    let mut state = UiState::default();
    let r = Rect::new(100.0, 100.0, 300.0, 100.0);
    let mut pressed = [false; 6];
    let frame = |state: &mut UiState, input: &UiInput, pressed: &mut [bool; 6]| -> Vec<Rect> {
        let mut canvas = Recorder::new(1280.0, 720.0);
        let mut ui = Ui::begin(&mut canvas, state, input, "scroll", 300.0);
        ui.scrolled(&id!("t.list"), r, 6.0 * 40.0, |ui, view| {
            for (i, hit) in pressed.iter_mut().enumerate() {
                let at = Rect::new(view.x, view.y + 40.0 * i as f32, view.w, 36.0);
                *hit = ui.button(Id::n("t.b", i), at, "Go");
            }
        });
        ui.end();
        canvas.rects.iter().map(|(r, _)| *r).collect()
    };
    let rects = frame(&mut state, &UiInput::default(), &mut pressed);
    for drawn in &rects {
        assert!(
            drawn.x >= r.x - 0.5
                && drawn.y >= r.y - 0.5
                && drawn.x + drawn.w <= r.x + r.w + 0.5
                && drawn.y + drawn.h <= r.y + r.h + 0.5,
            "{drawn:?} is drawn outside {r:?}"
        );
    }
    // Three buttons are in sight, the third cut at the place's lower edge; the rest are
    // not on the record.
    assert!(state.shows("#t.b.0") && state.shows("#t.b.2") && !state.shows("#t.b.3"));
    let third = state.find_id("t.b.2").expect("the third").rect;
    assert_eq!(third.y + third.h, r.y + r.h);
    // A press where the fourth would be, under the place, presses nothing; one on the
    // first presses it.
    frame(&mut state, &press_at((150.0, 235.0)), &mut pressed);
    assert_eq!(pressed, [false; 6]);
    frame(&mut state, &press_at((150.0, 110.0)), &mut pressed);
    assert!(pressed[0]);
    // The wheel over the place brings the rest into sight.
    let wheel = UiInput {
        cursor: (150.0, 150.0),
        wheel: -10.0,
        ..Default::default()
    };
    frame(&mut state, &wheel, &mut pressed);
    assert!(state.shows("#t.b.5") && !state.shows("#t.b.0"));
}

#[test]
fn a_window_too_large_for_the_frame_steps_the_scale_down() {
    let scale_at = |w: f32, h: f32| {
        let mut canvas = Recorder::new(w, h);
        let mut state = UiState::default();
        let input = UiInput::default();
        let mut ui = Ui::begin(&mut canvas, &mut state, &input, "fit", 340.0);
        let before = ui.scale;
        (before, ui.fit_window(620.0, 352.0))
    };
    assert_eq!(scale_at(1920.0, 1080.0), (2.0, 2.0));
    assert_eq!(scale_at(1280.0, 720.0), (2.0, 2.0));
    // Four to three: the old panels fit at two pixels a dot, the window does not.
    assert_eq!(scale_at(1024.0, 768.0), (2.0, 1.0));
    assert_eq!(scale_at(3840.0, 2160.0), (4.0, 4.0));
}

/// A screen on the skin, as the screens' packages test theirs: a window, a card, a cell
/// whose name is wider than its box. `tidy` takes the window and the card for its panels
/// and holds every text to its ground.
fn skinned(canvas: &mut Recorder, state: &mut UiState, wrong_ink: bool) {
    let input = UiInput::default();
    let mut ui = Ui::begin(canvas, state, &input, "skinned", 620.0);
    let s = ui.scale;
    let mut tab = 0;
    let frame = Rect::centred(ui.size(), 600.0 * s, 300.0 * s);
    let w = ui.window(&id!("t.win"), frame, (Style::Head, "Gear"), &[], &mut tab);
    ui.button(
        id!("t.go"),
        Rect::new(w.inner.x, w.inner.y, 60.0 * s, 19.0 * s),
        "Go",
    );
    let cell = CellView {
        icon: None,
        kind: "signature",
        cap: "5",
        name: "Seal of Silence",
        note: "",
        state: IconState::Ready,
        next: false,
        cooling: None,
        count: None,
    };
    ui.cell(
        &id!("t.cell"),
        w.inner.x + 20.0 * s,
        w.inner.y + 40.0 * s,
        44.0 * s,
        &cell,
    );
    let card = Rect::new(
        w.inner.x + 200.0 * s,
        w.inner.y + 30.0 * s,
        200.0 * s,
        100.0 * s,
    );
    let inner = ui.paper(card);
    if wrong_ink {
        ui.set_ground(Ground::Wood);
    }
    ui.text(Style::Text, Ink::Bone, inner.x, inner.y, "The Yard");
    ui.end();
}

#[test]
fn tidy_knows_a_skinned_screen_and_holds_it_to_contrast() {
    for (w, h) in [(1280.0, 720.0), (1920.0, 1080.0)] {
        let mut canvas = Recorder::with_bundle(w, h);
        let mut state = UiState::default();
        skinned(&mut canvas, &mut state, false);
        tidy(&canvas, &state, 620.0);
    }
}

#[test]
#[should_panic(expected = "contrast")]
fn tidy_fails_bone_words_on_paper() {
    let mut canvas = Recorder::with_bundle(1920.0, 1080.0);
    let mut state = UiState::default();
    skinned(&mut canvas, &mut state, true);
    tidy(&canvas, &state, 620.0);
}

/// The kit's second asks (the menus' builder): a row with its key at the right, a button
/// with its key after its words, a chip, a slider that says its value as a player reads
/// it, on both grounds and held to contrast by `tidy`.
#[test]
fn rows_caps_chips_and_a_slider_that_says_its_value() {
    for paper in [false, true] {
        let mut canvas = Recorder::with_bundle(1920.0, 1080.0);
        let mut state = UiState::default();
        let input = UiInput::default();
        let mut ui = Ui::begin(&mut canvas, &mut state, &input, "asks", 620.0);
        let s = ui.scale;
        let frame = Rect::centred(ui.size(), 400.0 * s, 200.0 * s);
        let inner = if paper {
            ui.paper(frame)
        } else {
            let mut tab = 0;
            ui.window(&id!("t.win"), frame, (Style::Head, "Menu"), &[], &mut tab)
                .inner
        };
        let mut col = Column::new(inner, 6.0 * s);
        let row = col.take(19.0 * s);
        ui.button_row(&id!("t.settings"), row, "Settings", Some("O"), None);
        let line = Row::new(col.take(30.0 * s), 8.0 * s).split(2);
        ui.button_key(&id!("t.close"), line[0], "Close", "Esc", None);
        ui.button_lead_key(&id!("t.go"), line[1], "Go", "Enter", None);
        let at = col.take(13.0 * s);
        let w = ui.chip(at.x, at.y, "Regen", true);
        ui.chip(at.x + w + 4.0 * s, at.y, "Bleeding", false);
        let mut volume = 0.7;
        let slide = col.take(26.0 * s);
        ui.slider(
            id!("t.volume"),
            slide,
            "Volume",
            &mut volume,
            (0.0, 1.0),
            "70%",
        );
        let mut picked = 1;
        let seg = col.take(19.0 * s);
        ui.segmented(
            &id!("t.style"),
            seg,
            &[("action", "Action"), ("classic", "Classic")],
            &mut picked,
        );
        ui.end();
        // The row's words are at its left and its cap at its right.
        let words = canvas.texts.iter().find(|t| t.2 == "Settings").unwrap();
        assert_eq!(words.0, row.x + 8.0 * s);
        let cap = state.seen.iter().find(|x| x.text == "O").expect("the cap");
        assert!(cap.rect.x > row.x + row.w * 0.8 && cap.rect.x + cap.rect.w <= row.x + row.w);
        // A cap stands after its button's words, both inside the button.
        let esc = state.seen.iter().find(|x| x.text == "Esc").unwrap().rect;
        let close = canvas.texts.iter().find(|t| t.2 == "Close").unwrap();
        assert!(close.0 >= line[0].x && esc.x > close.0 && esc.x + esc.w <= line[0].x + line[0].w);
        assert!(state.shows("#t.close") && state.shows("#t.go") && state.shows("#t.settings"));
        // The slider says what a player reads, not what is stored.
        assert_eq!(state.find_id("t.volume").unwrap().text, "Volume: 70%");
        assert!(!canvas.texts.iter().any(|t| t.2.contains("0.7")));
        tidy(&canvas, &state, 620.0);
    }
}

#[test]
fn a_stepper_s_marks_are_bars_and_an_off_cell_s_name_is_on_the_record_where_it_is_drawn() {
    let mut canvas = Recorder::new(1280.0, 720.0);
    let mut state = UiState::default();
    let input = UiInput::default();
    let mut ui = Ui::begin(&mut canvas, &mut state, &input, "marks", 300.0);
    ui.stepper(
        &id!("t.points"),
        Rect::new(100.0, 100.0, 200.0, 40.0),
        "14",
        None,
        None,
    );
    let off = CellView {
        icon: None,
        kind: "spell",
        cap: "",
        name: "Earthshaker",
        note: "",
        state: IconState::Off,
        next: false,
        cooling: None,
        count: None,
    };
    ui.cell(&id!("t.cell"), 100.0, 200.0, 88.0, &off);
    ui.end();
    // On the record the marks are still a minus and a plus; on the canvas they are bars.
    assert_eq!(state.find_id("t.points.minus").unwrap().text, "−");
    assert_eq!(state.find_id("t.points.plus").unwrap().text, "+");
    assert!(!canvas.texts.iter().any(|t| t.2 == "−" || t.2 == "+"));
    // The cell's box has no words to be found by; its name is a label under the box.
    let boxed = state.find_id("t.cell").unwrap();
    assert_eq!((boxed.kind, boxed.off), (SeenKind::Off, true));
    let name = state
        .seen
        .iter()
        .find(|x| x.kind == SeenKind::Label && x.text == "Earthshaker")
        .expect("the name's line");
    assert!(name.rect.y >= 200.0 + 88.0);
}

#[test]
fn rows_of_ones_own_take_their_ids_from_the_keys_given() {
    let mut state = UiState::default();
    let mut selected = NONE;
    one_frame(&mut state, &UiInput::default(), |ui| {
        ui.row_keys(["arena", "dungeon", "town"]);
        let r = Rect::new(20.0, 20.0, 300.0, 120.0);
        ui.rows(&id!("t.place"), r, 3, 30.0, &mut selected);
        // The keys are for that list alone: the next one numbers its rows.
        let r = Rect::new(20.0, 200.0, 300.0, 60.0);
        ui.rows(&id!("t.other"), r, 2, 30.0, &mut selected);
    });
    assert!(state.shows("#t.place.arena") && state.shows("#t.place.town"));
    assert!(!state.shows("#t.place.0"));
    assert!(state.shows("#t.other.0") && state.shows("#t.other.1"));
}

/// The press of the key that has this name on its cap.
pub fn cap(name: &str) -> UiInput {
    let key = match name {
        "Enter" => vec![Key::Enter],
        "Esc" => vec![Key::Escape],
        _ => Vec::new(),
    };
    let caps = if key.is_empty() {
        vec![name.to_string()]
    } else {
        Vec::new()
    };
    UiInput {
        keys: key,
        caps,
        ..Default::default()
    }
}

/// CLIENT.md 3, "A key's picture is a promise": what has a key drawn on it is pressed by it,
/// whoever drew it and without a word of the screen's own; not while it is off, and one press
/// is one thing's.
#[test]
fn the_key_drawn_on_a_button_presses_it() {
    type Draw = fn(&mut Ui<'_, Recorder>, &Id, Rect, &str, Option<&str>) -> bool;
    let kinds: [(&str, Draw); 3] = [
        ("a button", |ui, id, r, cap, off| {
            ui.button_key(id, r, "Journey", cap, off)
        }),
        ("a lead button", |ui, id, r, cap, off| {
            ui.button_lead_key(id, r, "Go", cap, off)
        }),
        ("a menu's row", |ui, id, r, cap, off| {
            ui.button_row(id, r, "Inventory", Some(cap), off)
        }),
    ];
    let (one, two) = (
        Rect::new(100.0, 100.0, 300.0, 60.0),
        Rect::new(100.0, 200.0, 300.0, 60.0),
    );
    for (what, draw) in kinds {
        for name in ["J", "4", "F1", "Enter", "Esc"] {
            let ask = |input: &UiInput, off: Option<&str>| {
                let mut st = UiState::default();
                let mut got = (false, false);
                one_frame(&mut st, input, |ui| {
                    got.0 = draw(ui, &id!("t.one"), one, name, off);
                    got.1 = draw(ui, &id!("t.two"), two, name, None);
                });
                assert!(dead_caps(&st).is_empty(), "{what} {name}");
                (got, st.presses)
            };
            assert_eq!(ask(&UiInput::default(), None), ((false, false), 0));
            // The first that has it; the press is then taken, and heard as a click.
            assert_eq!(ask(&cap(name), None), ((true, false), 1), "{what} {name}");
            let off = ask(&cap(name), Some("Not yet."));
            assert_eq!(off, ((false, true), 1), "{what} {name}, off");
            assert_eq!(ask(&cap("X"), None), ((false, false), 0), "{what} {name}");
        }
    }
}

/// MODES.md 18 (the PS4, stage 3): while a pad is the hands' last the caps on things to press
/// name the pad's controls that press them: Cross for Enter, Circle for Escape, none for a
/// letter or a function key (the pad goes to it by the focus); Enter and Escape still press
/// what had them, and a keyboard's letter still presses its button. No pad: the keys' caps.
#[test]
fn a_pad_s_hands_see_the_pad_s_caps_on_the_screens() {
    let run = |pad: bool, input: &UiInput| {
        let mut st = UiState::default();
        let mut got = [false; 4];
        one_frame(&mut st, input, |ui| {
            ui.pad = pad;
            let r = |y: f32| Rect::new(100.0, y, 300.0, 40.0);
            got[0] = ui.button_lead_key(&id!("t.go"), r(100.0), "Go", "Enter", None);
            got[1] = ui.button_key(&id!("t.shut"), r(160.0), "Close", "Esc", None);
            got[2] = ui.button_row(&id!("t.map"), r(220.0), "Journey", Some("J"), None);
            got[3] = ui.keycap_on(&id!("t.keys"), 100.0, 280.0, "F1").1;
        });
        assert!(dead_caps(&st).is_empty());
        let drawn: Vec<String> = st.caps.iter().map(|c| c.cap.clone()).collect();
        (got, drawn)
    };
    let pictures = |caps: &[String]| {
        caps.iter()
            .map(|c| crate::keys::spelled(c))
            .collect::<Vec<_>>()
    };
    let (_, keys) = run(false, &UiInput::default());
    assert_eq!(keys, ["Enter", "Esc", "J", "F1"]);
    let (_, pad) = run(true, &UiInput::default());
    assert_eq!(pictures(&pad), ["Cross", "Circle"]);
    assert_eq!(run(true, &cap("Enter")).0, [true, false, false, false]);
    assert_eq!(run(true, &cap("Esc")).0, [false, true, false, false]);
    assert_eq!(run(true, &cap("J")).0, [false, false, true, false]);
    assert_eq!(run(true, &cap("F1")).0, [false, false, false, true]);
}

/// Enter is the button's that Tab went to, whatever the lead has drawn on it.
#[test]
fn enter_is_the_focused_buttons_first() {
    let mut st = UiState::default();
    let mut got = (false, false);
    let mut frame = |st: &mut UiState, input: &UiInput| {
        one_frame(st, input, |ui| {
            let lead = Rect::new(100.0, 100.0, 300.0, 60.0);
            got.0 = ui.button_lead_key(&id!("t.go"), lead, "Go", "Enter", None);
            let back = Rect::new(100.0, 200.0, 300.0, 40.0);
            got.1 = ui.button(id!("t.back"), back, "Back");
            ui.focus_default(&id!("t.go"));
        });
        got
    };
    frame(&mut st, &UiInput::default());
    assert_eq!(frame(&mut st, &cap("Enter")), (true, false));
    frame(&mut st, &keys(&[Key::Tab]));
    assert_eq!(st.focus(), Some("t.back"));
    assert_eq!(frame(&mut st, &cap("Enter")), (false, true));
}

/// Letters go to the field that has the keyboard: then no button has one drawn on it. A key
/// that is no letter works all the same.
#[test]
fn a_letter_is_a_fields_while_one_is_written_in() {
    let mut st = UiState::default();
    let mut name = String::new();
    let mut pressed = (false, false);
    let mut frame = |st: &mut UiState, input: &UiInput, focus: &str| {
        one_frame(st, input, |ui| {
            let field = Rect::new(100.0, 100.0, 300.0, 60.0);
            ui.text_field(id!("t.name"), field, "Name", &mut name, Field::text(20));
            let r = Rect::new(100.0, 200.0, 300.0, 60.0);
            pressed.0 = ui.button_key(&id!("t.map"), r, "Journey", "J", None);
            let r = Rect::new(100.0, 300.0, 300.0, 60.0);
            pressed.1 = ui.button_key(&id!("t.shut"), r, "Close", "Esc", None);
            ui.focus(&Id::of("t", focus));
        });
        (pressed, name.clone())
    };
    let drawn = |st: &UiState| -> Vec<String> { st.caps.iter().map(|c| c.cap.clone()).collect() };
    frame(&mut st, &UiInput::default(), "name");
    let j = UiInput {
        text: "j".into(),
        ..cap("J")
    };
    let (got, written) = frame(&mut st, &j, "name");
    assert_eq!((got, written.as_str()), ((false, false), "j"));
    assert_eq!(drawn(&st), ["Esc"]);
    assert!(frame(&mut st, &cap("Esc"), "map").0.1);
    // The keyboard goes from the field: the letter is on the button again, and presses it.
    assert!(frame(&mut st, &cap("J"), "map").0.0);
    assert_eq!(drawn(&st), ["J", "Esc"]);
}

/// The check every screen's test makes finds what it is there to find: J drawn on the button
/// of the result's card as main had it (a picture and nothing more), and one stuck beside a
/// button; a key named in a sentence is no promise.
#[test]
fn a_key_drawn_and_not_heard_is_found() {
    let mut st = UiState::default();
    let r = Rect::new(100.0, 100.0, 300.0, 60.0);
    one_frame(&mut st, &UiInput::default(), |ui| {
        ui.button(id!("t.map"), r, "Journey");
        ui.keycap_told(350.0, 110.0, "J");
        ui.button(id!("t.gear"), Rect::new(100.0, 200.0, 100.0, 60.0), "Gear");
        ui.keycap_in_game(202.0, 210.0, "O");
        ui.keycap_told(500.0, 500.0, "F");
        let (_, pressed) = ui.keycap_on(&id!("t.map"), 110.0, 110.0, "K");
        assert!(!pressed);
    });
    let dead = [("t.map", "J"), ("t.gear", "O")].map(|(a, b)| (a.to_string(), b.to_string()));
    assert_eq!(dead_caps(&st), dead);
}

/// What an editor's hands do in a field (A-7): Ctrl+A, and the next key replaces it all.
#[test]
fn all_of_a_field_is_picked_and_replaced() {
    let start = || {
        let (mut f, mut st) = form();
        frame(&mut f, &mut st, &UiInput::default());
        frame(&mut f, &mut st, &typed("Aldric"));
        frame(&mut f, &mut st, &keys(&[Key::PickAll]));
        assert_eq!(f.name, "Aldric", "picking changes nothing");
        assert!(st.find_id("t.name").is_some_and(|s| s.picked));
        (f, st)
    };
    for (key, want) in [
        (Key::Backspace, ""),
        (Key::Delete, ""),
        (Key::WordBack, ""),
        (Key::WordOn, ""),
        (Key::Left, "xAldric"),
        (Key::Home, "xAldric"),
        (Key::Right, "Aldricx"),
        (Key::End, "Aldricx"),
    ] {
        let (mut f, mut st) = start();
        frame(&mut f, &mut st, &keys(&[key]));
        assert!(st.find_id("t.name").is_some_and(|s| !s.picked), "{key:?}");
        if want.is_empty() {
            assert_eq!(f.name, "", "{key:?}");
            continue;
        }
        frame(&mut f, &mut st, &typed("x"));
        assert_eq!(f.name, want, "{key:?}");
    }
    let (mut f, mut st) = start();
    frame(&mut f, &mut st, &typed("Vesna"));
    assert_eq!(f.name, "Vesna", "what is typed or pasted takes its place");
    // What cannot stand in the field replaces nothing; another field, and it is let go.
    let (mut f, mut st) = start();
    frame(&mut f, &mut st, &typed("\u{7}"));
    assert_eq!(f.name, "Aldric");
    frame(&mut f, &mut st, &keys(&[Key::Tab]));
    frame(&mut f, &mut st, &UiInput::default());
    assert!(st.find_id("t.name").is_some_and(|s| !s.picked));
    // An empty field has nothing to pick.
    let (mut f, mut st) = form();
    frame(&mut f, &mut st, &UiInput::default());
    frame(&mut f, &mut st, &keys(&[Key::PickAll]));
    assert!(st.find_id("t.name").is_some_and(|s| !s.picked));
}

/// A word at a time with Ctrl held, as every editor has it; a password has no words to see.
#[test]
fn a_field_goes_by_words() {
    let mut text = String::from("the old  mill");
    let mut st = UiState::default();
    let mut step = |keys_: &[Key], write: &str, secret: bool| {
        let input = UiInput {
            text: write.into(),
            ..keys(keys_)
        };
        one_frame(&mut st, &input, |ui| {
            let how = Field {
                secret,
                ..Field::text(40)
            };
            let r = Rect::new(100.0, 100.0, 400.0, 60.0);
            ui.text_field(id!("t.line"), r, "Line", &mut text, how);
            ui.focus(&id!("t.line"));
        });
        text.clone()
    };
    step(&[], "", false);
    assert_eq!(step(&[Key::WordBack], "", false), "the old  ");
    assert_eq!(step(&[Key::WordBack], "", false), "the ");
    assert_eq!(step(&[], "new inn", false), "the new inn");
    assert_eq!(
        step(&[Key::WordLeft, Key::WordLeft], "very ", false),
        "the very new inn"
    );
    assert_eq!(step(&[Key::WordOn], "", false), "the very inn");
    assert_eq!(step(&[Key::WordRight], "s", false), "the very inns");
    assert_eq!(
        step(&[Key::WordBack], "", true),
        "",
        "a password goes whole"
    );
}

#[test]
fn a_dump_says_a_button_s_words_its_key_and_why_it_is_off() {
    let mut state = UiState::default();
    one_frame(&mut state, &UiInput::default(), |ui| {
        let row = Rect::new(100.0, 100.0, 400.0, 40.0);
        ui.button_row(&id!("t.settings"), row, "Settings", Some("O"), None);
        let go = Rect::new(100.0, 160.0, 200.0, 60.0);
        ui.button_lead_key(
            &id!("t.go"),
            go,
            "Go",
            "Enter",
            Some("Opens after the Warden."),
        );
        ui.button(id!("t.plain"), Rect::new(100.0, 240.0, 200.0, 40.0), "Back");
    });
    let dump = state.dump();
    assert!(
        dump.contains("#t.settings Button \"Settings\" key \"O\""),
        "{dump}"
    );
    assert!(
        dump.contains("#t.go Label off \"Go (off: Opens after the Warden.)\" key \"Enter\""),
        "{dump}"
    );
    assert!(dump.ends_with("#t.plain Button \"Back\""), "{dump}");
}

#[test]
fn an_empty_slot_draws_the_ghost_it_is_told_and_says_its_own_words() {
    // On the skin the ghost is there and the word is not written into the box; the
    // record still says the slot by its words.
    let mut canvas = Recorder::with_bundle(1920.0, 1080.0);
    let mut state = UiState::default();
    let input = UiInput::default();
    let mut ui = Ui::begin(&mut canvas, &mut state, &input, "slots", 300.0);
    let none = |_: &SlotThing| TipLines::new();
    let at = Rect::new(100.0, 100.0, 72.0, 72.0);
    ui.drop_slot_ghost(id!("t.gem"), at, ("Gem 2", "gem"), None, &none);
    let at = Rect::new(200.0, 100.0, 72.0, 72.0);
    ui.drop_slot_ghost(id!("t.odd"), at, ("Odd", "no_such_ghost"), None, &none);
    ui.end();
    assert!(
        !canvas.texts.iter().any(|t| t.2 == "Gem 2"),
        "the ghost stands for the word"
    );
    assert!(
        canvas.texts.iter().any(|t| t.2 == "Odd"),
        "without a ghost, the word"
    );
    assert!(state.find_id("t.gem").unwrap().text.contains("Gem 2"));
}
