//! Every piece of the kit in every state, on wood and on paper: a page to look at
//! (`GM_UI_GALLERY=1` on the screen a client without a hub starts on), not a screen of the
//! game.

use super::*;
use crate::id;

/// Draw the gallery over the whole frame.
pub fn gallery<C: Canvas>(ui: &mut Ui<'_, C>) {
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
        &[("me", "Me"), ("gear", "Gear"), ("skills", "Skills")],
        &mut tab,
    );
    page(ui, win.inner, "wood");
    let inner = ui.paper(right);
    ui.text(Style::Title, Ink::Bone, inner.x, inner.y, "On paper");
    let mut room = inner;
    room.cut_top(24.0 * s);
    page(ui, room, "paper");
}

fn page<C: Canvas>(ui: &mut Ui<'_, C>, r: Rect, ground: &str) {
    let s = ui.scale;
    let base = Id::of("gallery", ground);
    let mut col = Column::new(r, 6.0 * s);
    // The six styles, and the inks.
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
        x += ui.text(style, Ink::Bone, x, line.y, words) + 8.0 * s;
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
    // Key caps.
    let line = col.take(18.0 * s);
    let mut x = line.x;
    for cap in ["E", "Shift", "Esc", "Enter", "Left click", "1"] {
        x += ui.keycap(x, line.y, cap) + 4.0 * s;
    }
    x += 8.0 * s;
    ui.keycap_for(
        x,
        line.y,
        crate::keys::Action::Menu,
        crate::keys::Style::Action,
        crate::keys::Platform::Desktop,
    );
    // Buttons, a stepper, a segmented choice, tabs.
    let mut row = Row::new(col.take(ui.button_height()), 6.0 * s);
    ui.button(Id::of(&base, "go"), row.take(60.0 * s), "Go");
    ui.button_or(
        Id::of(&base, "sell"),
        row.take(60.0 * s),
        "Sell",
        Some("no stall of your own"),
    );
    ui.stepper(
        &Id::of(&base, "points"),
        row.take(84.0 * s),
        "14",
        None,
        Some("every point is placed"),
    );
    let mut which = 1;
    ui.segmented(
        &Id::of(&base, "style"),
        row.take(190.0 * s),
        &[
            ("action", "Action"),
            ("classic", "Classic"),
            ("first", "First person"),
        ],
        &mut which,
    );
    let mut tab = 0;
    ui.tabs(
        &Id::of(&base, "tabs"),
        col.take(22.0 * s),
        &[("bag", "Bag"), ("storage", "Storage"), ("stall", "Stall")],
        &mut tab,
    );
    // Meters and pips.
    let m = col.take(14.0 * s);
    let meters = Row::new(m, 10.0 * s).split(3);
    ui.meter(
        meters[0],
        "HP",
        0.63,
        "54 / 86",
        [0.79, 0.22, 0.17, 1.0],
        None,
    );
    ui.meter(
        meters[1],
        "ST",
        0.6,
        "6 / 10",
        [0.88, 0.72, 0.23, 1.0],
        None,
    );
    ui.meter(
        meters[2],
        "",
        0.56,
        "14",
        [0.88, 0.72, 0.23, 1.0],
        Some(0.24),
    );
    let p = col.take(8.0 * s);
    let pips = Row::new(p, 12.0 * s).split(4);
    ui.pips(pips[0], 1, 5);
    ui.pips(pips[1], 3, 5);
    ui.pips(pips[2], 5, 5);
    // Icons in their states, then cells of the hotbar.
    let line = col.take(34.0 * s);
    for (i, state) in [
        IconState::Ready,
        IconState::Off,
        IconState::Locked,
        IconState::New,
    ]
    .into_iter()
    .enumerate()
    {
        let at = Rect::new(line.x + i as f32 * 40.0 * s, line.y, 32.0 * s, 32.0 * s);
        ui.icon(at, Some("elem_fire"), "spell", state);
        let at = Rect::new(at.x + 170.0 * s, line.y, 32.0 * s, 32.0 * s);
        ui.icon(at, None, "attack", state);
    }
    let side = 44.0 * s;
    let line = col.take(ui.cell_height(side) + 6.0 * s);
    let cells = [
        CellView {
            icon: Some("elem_fire"),
            kind: "attack",
            cap: "1",
            name: "Staff",
            note: "",
            state: IconState::Ready,
            next: false,
            cooling: None,
            count: None,
        },
        CellView {
            icon: None,
            kind: "second",
            cap: "2",
            name: "Sweep",
            note: "the Yard",
            state: IconState::Locked,
            next: true,
            cooling: None,
            count: None,
        },
        CellView {
            icon: Some("elem_water"),
            kind: "skill",
            cap: "3",
            name: "Purify",
            note: "",
            state: IconState::Ready,
            next: false,
            cooling: Some((0.6, "7")),
            count: None,
        },
        CellView {
            icon: Some("elem_electric"),
            kind: "signature",
            cap: "5",
            name: "Seal of Silence",
            note: "",
            state: IconState::New,
            next: false,
            cooling: None,
            count: None,
        },
        CellView {
            icon: None,
            kind: "item",
            cap: "F",
            name: "Healing kit",
            note: "",
            state: IconState::Ready,
            next: false,
            cooling: None,
            count: Some(3),
        },
        CellView {
            icon: Some("elem_ground"),
            kind: "spell",
            cap: "",
            name: "Earthshaker",
            note: "",
            state: IconState::Off,
            next: false,
            cooling: None,
            count: None,
        },
    ];
    for (i, v) in cells.iter().enumerate() {
        let x = line.x + 8.0 * s + i as f32 * 62.0 * s;
        ui.cell(&Id::of(&base, "cell").n_of(i), x, line.y + 6.0 * s, side, v);
    }
    // An inset with rows, a scroll bar, a dotted path, and a tip beside its subject.
    let mut rest = col.rest();
    let well = rest.cut_left((rest.w * 0.5).floor());
    let inner = ui.inset(well);
    let mut picked = 1;
    let (rows, _) = ui.rows(&Id::of(&base, "rows"), inner, 3, 18.0 * s, &mut picked);
    for (i, at) in rows {
        let words = ["The Yard", "The Gate", "The Hall"][i];
        ui.text(
            Style::Text,
            if i == 2 { Ink::Off } else { Ink::Bone },
            at.x + 4.0 * s,
            at.y + 3.0 * s,
            words,
        );
    }
    ui.scroll(&Id::of(&base, "scroll"), well, well.h * 2.0);
    rest.cut_left(12.0 * s);
    let a = (rest.x + 6.0 * s, rest.y + 8.0 * s);
    ui.dots(a, (a.0 + 90.0 * s, a.1 + 30.0 * s), 6.0 * s, FOCUS);
    if ground == "wood" {
        let subject = Rect::new(rest.x, rest.y + 46.0 * s, 60.0 * s, ui.button_height());
        ui.button(Id::of(&base, "subject"), subject, "Wear");
        ui.tip_for(
            subject,
            Side::Right,
            vec![
                ("Wear".to_string(), TEXT),
                ("Put the picked thing on.".to_string(), FAINT),
            ],
        );
    }
}
