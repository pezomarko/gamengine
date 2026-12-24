//! Every piece of the kit in every state, on wood and on paper: a page to look at
//! (`GM_UI_GALLERY=1` on the screen a client without a hub starts on), not a screen of the
//! game.

use super::*;
use crate::id;

/// Draw a page of the gallery over the whole frame: 1 the words and the controls, 2 the
/// pictures (icons, cells, rows, a path, a tip). Each fits 640×360 dots.
pub fn gallery<C: Canvas>(ui: &mut Ui<'_, C>, which: u8) {
    let s = ui.scale;
    let (w, h) = ui.size();
    ui.dim();
    let half = ((w - 30.0 * s) * 0.5).floor();
    let left = Rect::new(10.0 * s, 8.0 * s, half, h - 16.0 * s);
    let right = Rect::new(left.x + half + 10.0 * s, left.y, half, left.h);
    let mut tab = 1;
    let win = ui.window(
        &id!("gallery.wood"),
        left,
        (Style::Head, "On wood"),
        &[("me", "Me"), ("gear", "Gear")],
        &mut tab,
    );
    page(ui, win.inner, "wood", which);
    let inner = ui.paper(right);
    ui.text(Style::Title, Ink::Bone, inner.x, inner.y, "On paper");
    let mut room = inner;
    room.cut_top(24.0 * s);
    page(ui, room, "paper", which);
}

fn page<C: Canvas>(ui: &mut Ui<'_, C>, r: Rect, ground: &str, which: u8) {
    let base = Id::of("gallery", ground);
    if which == 2 {
        pictures(ui, r, &base, ground == "wood");
    } else {
        controls(ui, r, &base);
    }
}

fn controls<C: Canvas>(ui: &mut Ui<'_, C>, r: Rect, base: &Id) {
    let s = ui.scale;
    let mut col = Column::new(r, 5.0 * s);
    let line = col.take(20.0 * s);
    let mut x = line.x;
    for (style, words) in [
        (Style::Small, "Small"),
        (Style::Text, "Text"),
        (Style::Head, "Head"),
        (Style::Big, "Big"),
        (Style::Title, "Title"),
        (Style::Display, "Display"),
    ] {
        x += ui.text(style, Ink::Bone, x, line.y, words) + 6.0 * s;
    }
    let line = col.take(ui.line_of(Style::Text));
    let mut x = line.x;
    for (ink, words) in [
        (Ink::Bone, "Bone"),
        (Ink::Dim, "Dim"),
        (Ink::Off, "Off"),
        (Ink::Gold, "Gold"),
        (Ink::Good, "Good"),
        (Ink::Bad, "Bad"),
    ] {
        x += ui.text(Style::Text, ink, x, line.y, words) + 8.0 * s;
    }
    let line = col.take(18.0 * s);
    let mut x = line.x;
    for cap in ["E", "Shift", "Enter", "Left click", "1"] {
        x += ui.keycap(x, line.y, cap) + 4.0 * s;
    }
    ui.keycap_for(
        x + 8.0 * s,
        line.y,
        crate::keys::Action::Menu,
        crate::keys::Style::Action,
        crate::keys::Platform::Native,
    );
    let mut row = Row::new(col.take(ui.button_height()), 6.0 * s);
    ui.button(Id::of(base, "go"), row.take(56.0 * s), "Go");
    ui.button_or(
        Id::of(base, "sell"),
        row.take(56.0 * s),
        "Sell",
        Some("no stall of your own"),
    );
    ui.stepper(
        &Id::of(base, "points"),
        row.take(84.0 * s),
        "14",
        None,
        Some("every point is placed"),
    );
    let mut which = 1;
    ui.segmented(
        &Id::of(base, "style"),
        col.take(ui.button_height()),
        &[
            ("action", "Action"),
            ("classic", "Classic"),
            ("first", "First person"),
        ],
        &mut which,
    );
    let mut tab = 0;
    ui.tabs(
        &Id::of(base, "tabs"),
        col.take(22.0 * s),
        &[
            ("inventory", "Inventory"),
            ("storage", "Storage"),
            ("stall", "Stall"),
        ],
        &mut tab,
    );
    let meters = Row::new(col.take(14.0 * s), 10.0 * s).split(2);
    ui.meter(meters[0], "HP", 0.63, "54 / 86", theme::HEALTH, None);
    ui.meter(meters[1], "ST", 0.6, "6 / 10", theme::STAMINA, None);
    let line = Row::new(col.take(14.0 * s), 10.0 * s).split(3);
    ui.meter(line[0], "", 0.56, "14", theme::STAMINA, Some(0.24));
    ui.pips(line[1].centre_in(line[1].w, 7.0 * s), 2, 5);
    ui.pips(line[2].centre_in(line[2].w, 7.0 * s), 5, 5);
    ui.steps(
        &Id::of(base, "steps"),
        col.take(18.0 * s),
        &["Who are you?", "How do you play?", "Name"],
        1,
    );
    let lead = Row::new(col.take(30.0 * s), 8.0 * s).split(3);
    ui.button_lead(&Id::of(base, "next"), lead[0], "Next", None);
    ui.button_lead(
        &Id::of(base, "begin"),
        lead[1],
        "Begin",
        Some("Give your character a name first."),
    );
    // Content taller than its place, cut to it: the wheel moves it.
    let list = ui.inset(lead[2]);
    let places = [
        "The Yard",
        "The Gate",
        "The Hall",
        "The Antechamber",
        "The Warden",
        "The Rite",
    ];
    let row = 14.0 * s;
    ui.scrolled(
        &Id::of(base, "scrolled"),
        list,
        row * places.len() as f32,
        |ui, view| {
            for (i, place) in places.iter().enumerate() {
                let y = view.y + row * i as f32 + s;
                ui.text(Style::Text, Ink::Bone, view.x + 4.0 * s, y, place);
            }
        },
    );
    ui.rule(col.take(3.0 * s));
    let para = col.take(28.0 * s);
    ui.words(
        Style::Text,
        Ink::Dim,
        Rect::new(para.x, para.y, 240.0 * s, para.h),
        "Your body and your name are for good; everything else stays free until the rite.",
    );
}

fn pictures<C: Canvas>(ui: &mut Ui<'_, C>, r: Rect, base: &Id, tip: bool) {
    let s = ui.scale;
    let mut col = Column::new(r, 5.0 * s);
    let line = col.take(30.0 * s);
    for (i, state) in [
        IconState::Ready,
        IconState::Off,
        IconState::Locked,
        IconState::New,
    ]
    .into_iter()
    .enumerate()
    {
        let at = Rect::new(line.x + i as f32 * 32.0 * s, line.y, 28.0 * s, 28.0 * s);
        ui.icon(at, Some("elem_fire"), "spell", state);
        let at = Rect::new(at.x + 136.0 * s, line.y, 28.0 * s, 28.0 * s);
        ui.icon(at, None, "attack", state);
    }
    let side = 44.0 * s;
    let ready = CellView {
        icon: Some("elem_fire"),
        kind: "attack",
        cap: "1",
        name: "Staff",
        note: "",
        state: IconState::Ready,
        next: false,
        cooling: None,
        count: None,
    };
    let cells = [
        ready,
        CellView {
            icon: None,
            kind: "second",
            cap: "2",
            name: "Sweep",
            note: "the Yard",
            state: IconState::Locked,
            next: true,
            ..ready
        },
        CellView {
            icon: Some("elem_water"),
            kind: "skill",
            cap: "3",
            name: "Purify",
            cooling: Some((0.6, "7")),
            ..ready
        },
        CellView {
            icon: Some("elem_electric"),
            kind: "signature",
            cap: "5",
            name: "Seal of Silence",
            state: IconState::New,
            ..ready
        },
        CellView {
            icon: None,
            kind: "item",
            cap: "F",
            name: "Healing kit",
            count: Some(3),
            ..ready
        },
        CellView {
            icon: Some("elem_ground"),
            kind: "spell",
            cap: "",
            name: "Earthshaker",
            state: IconState::Off,
            ..ready
        },
    ];
    for (n, chunk) in cells.chunks(4).enumerate() {
        let line = col.take(ui.cell_height(side) + 6.0 * s);
        for (i, v) in chunk.iter().enumerate() {
            let x = line.x + 8.0 * s + i as f32 * 62.0 * s;
            ui.cell(
                &Id::of(base, "cell").n_of(n * 4 + i),
                x,
                line.y + 6.0 * s,
                side,
                v,
            );
        }
    }
    let mut rest = col.rest();
    let well = rest.cut_left((rest.w * 0.5).floor());
    let inner = ui.inset(well);
    let mut picked = 1;
    let (rows, _) = ui.rows(&Id::of(base, "rows"), inner, 3, 18.0 * s, &mut picked);
    for (i, at) in rows {
        let words = ["The Yard", "The Gate", "The Hall"][i];
        let ink = if i == 2 { Ink::Off } else { Ink::Bone };
        ui.text(Style::Text, ink, at.x + 4.0 * s, at.y + 3.0 * s, words);
    }
    ui.scroll(&Id::of(base, "scroll"), well, well.h * 2.0);
    rest.cut_left(12.0 * s);
    let a = (rest.x + 2.0 * s, rest.y + 3.0 * s);
    ui.dots(a, (a.0 + 40.0 * s, a.1 + 10.0 * s), 6.0 * s, FOCUS);
    let w = ui.chip(rest.x + 50.0 * s, rest.y + 2.0 * s, "Regen", true);
    ui.chip(rest.x + 54.0 * s + w, rest.y + 2.0 * s, "Bleeding", false);
    let line = Rect::new(rest.x, rest.y + 20.0 * s, rest.w, ui.button_height());
    let subject = Rect::new(line.x, line.y, 44.0 * s, line.h);
    ui.button(Id::of(base, "subject"), subject, "Wear");
    if tip {
        ui.tip_for(
            subject,
            Side::Right,
            vec![
                ("Wear".to_string(), TEXT),
                ("Put the picked thing on.".to_string(), FAINT),
            ],
        );
    }
    // A slider that says its value in a player's words, not as it is stored.
    let mut volume = 0.7;
    let slide = Rect::new(line.x + 52.0 * s, line.y - 4.0 * s, 78.0 * s, 26.0 * s);
    ui.slider_said(
        Id::of(base, "volume"),
        slide,
        "Volume",
        &mut volume,
        (0.0, 1.0),
        "70%",
    );
    let row = Rect::new(rest.x, rest.y + 46.0 * s, 130.0 * s, ui.button_height());
    ui.button_row(&Id::of(base, "row"), row, "Settings", Some("O"), None);
    let last = Rect::new(rest.x, rest.y + 68.0 * s, 62.0 * s, ui.button_height());
    ui.button_key(&Id::of(base, "shut"), last, "Close", "Esc", None);
    let go = Rect::new(last.x + 66.0 * s, last.y, 64.0 * s, last.h);
    ui.button_lead_key(&Id::of(base, "go"), go, "Go", "Enter", None);
}
