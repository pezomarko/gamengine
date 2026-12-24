use super::*;
use crate::id;

/// A canvas that remembers what was drawn on it.
#[derive(Default)]
pub struct Recorder {
    pub size: (f32, f32),
    pub rects: Vec<(Rect, [f32; 4])>,
    pub texts: Vec<(f32, f32, String)>,
}

impl Recorder {
    pub fn new(w: f32, h: f32) -> Recorder {
        Recorder {
            size: (w, h),
            ..Default::default()
        }
    }
}

/// The frame sizes a screen must be whole in: a small laptop, the common ones, 4K,
/// and the gate's own small window.
pub const SIZES: [(f32, f32); 5] = [
    (640.0, 360.0),
    (1024.0, 600.0),
    (1366.0, 768.0),
    (1920.0, 1080.0),
    (3840.0, 2160.0),
];

/// What a string comparison cannot see: everything a screen showed lies inside its
/// panel (the first plate drawn) and inside the frame, a button's text fits its
/// button, and no two things one can click overlap.
pub fn tidy(canvas: &Recorder, state: &UiState, need: f32) {
    tidy_in(canvas, state, need, false);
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
    let scale = scale_for(canvas.size, need, 0);
    let (w, h) = canvas.size;
    // The panels: every plate drawn in the panel's colour (the inventory draws two
    // side by side, EQUIPMENT.md 4); the first rect at least.
    let panels: Vec<Rect> = if whole {
        vec![Rect::new(0.0, 0.0, w, h)]
    } else {
        let plates: Vec<Rect> = canvas
            .rects
            .iter()
            .filter(|(_, c)| *c == PLATE)
            .map(|(r, _)| *r)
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
            let tw = font::text_width(scale, &seen.text);
            assert!(
                tw <= seen.rect.w - 2.0 * scale,
                "{} at {w}x{h}: the button {:?} is {} wide and its text {tw}",
                state.screen,
                seen.text,
                seen.rect.w
            );
        }
    }
    let clickable: Vec<&Seen> = state
        .seen
        .iter()
        .filter(|s| s.kind != SeenKind::Label && s.kind != SeenKind::Off)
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

impl Canvas for Recorder {
    fn size(&self) -> (f32, f32) {
        self.size
    }
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: [f32; 4]) {
        self.rects.push((Rect::new(x, y, w, h), color));
    }
    fn text(&mut self, x: f32, y: f32, _scale: f32, _color: [f32; 4], text: &str) {
        self.texts.push((x, y, text.to_string()));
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
