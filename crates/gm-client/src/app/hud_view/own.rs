use super::*;
use gm_words::{W, say, w};

/// The height of a style's capitals at this frame's scale: what a line of it occupies
/// under the `y` it is drawn at (a finger's small print is the text face's).
pub(super) fn ascent<C: ui::Canvas>(ui: &Ui<'_, C>, style: Style) -> f32 {
    let style = if ui.touch && style == Style::Small {
        Style::Text
    } else {
        style
    };
    let (face, part) = ui::face_of(
        style,
        ui.canvas.has_face(FaceId::Text),
        ui.canvas.has_face(FaceId::Title),
    );
    ui.canvas.metrics(face).1 * (ui.scale * part).max(1.0)
}

/// A line of `style` with its capitals in the middle of a row from `y`, `h` high.
pub(super) fn text_mid<C: ui::Canvas>(
    ui: &mut Ui<'_, C>,
    style: Style,
    ink: Ink,
    x: f32,
    (y, h): (f32, f32),
    text: &str,
) -> f32 {
    let ty = (y + (h - ascent(ui, style)) * 0.5).round();
    ui.text(style, ink, x, ty, text)
}

/// A face in its frame, red round a foe's and bronze round anybody else's: the portrait
/// where the bundle has it, the frame alone where not.
pub(super) fn portrait<C: ui::Canvas>(
    ui: &mut Ui<'_, C>,
    r: Rect,
    key: Option<&str>,
    side: BodySide,
) {
    let s = ui.scale;
    let piece = match side {
        BodySide::Foe => "portrait_foe",
        BodySide::Friend | BodySide::Neutral => "portrait_frame",
    };
    if !ui.canvas.frame(r.x, r.y, r.w, r.h, piece, s, [1.0; 4]) {
        ui.canvas.rect(r.x, r.y, r.w, r.h, ui::WELL);
    }
    if let Some(key) = key {
        ui.canvas
            .icon(r.x + 3.0 * s, r.y + 3.0 * s, r.w - 6.0 * s, key, [1.0; 4]);
    }
}

/// The own body, top left (LOOK.md 3.1): one plate with the portrait, the name, the
/// body, whether the build is bound, and each pool as a bar with its label before it and
/// its numbers after it, never on the fill.
pub(super) fn hud_own<C: HudCanvas>(ui: &mut Ui<'_, C>, own: &OwnFacts, layout: &HudPlaces) {
    let s = ui.scale;
    let r = layout.own;
    ui.plate(r);
    let side = 52.0 * s;
    let at = Rect::new(
        r.x + 5.0 * s,
        r.y + ((r.h - side) * 0.5).round(),
        side,
        side,
    );
    portrait(ui, at, own.portrait.as_deref(), BodySide::Friend);
    let col = Rect::new(
        at.x + side + 6.0 * s,
        r.y + 5.0 * s,
        r.x + r.w - 7.0 * s - (at.x + side + 6.0 * s),
        r.h - 10.0 * s,
    );
    own_name_row(ui, own, Rect::new(col.x, col.y, col.w, 16.0 * s));
    // Every row's numbers stand in one column, as wide as the widest: the tracks are
    // all of one length.
    let words: Vec<String> = own
        .pools
        .iter()
        .map(|(have, max)| {
            say(
                W::UiHudTargetHealth,
                &[
                    ("n", (have.round() as i64).into()),
                    ("max", (max.round() as i64).into()),
                ],
            )
        })
        .collect();
    let numbers = words
        .iter()
        .map(|t| ui.measure(Style::Small, t))
        .fold(34.0 * s, f32::max);
    let rows = [
        ("hud.hp", w(W::PoolHp), ui::HEALTH),
        ("hud.st", w(W::PoolSt), ui::STAMINA),
        ("hud.mp", w(W::PoolMp), ui::MANA),
    ];
    let row_h = 13.0 * s;
    let top = col.y + 19.0 * s;
    for (i, ((id, label, fill), value)) in rows.into_iter().zip(&words).enumerate() {
        let (have, max) = own.pools[i];
        let row = Rect::new(col.x, top + i as f32 * row_h, col.w, row_h);
        let bar = Rect::new(row.x, row.y, row.w - numbers - 4.0 * s, row.h);
        ui.meter(bar, label, have / max.max(1.0), "", fill, None);
        let tw = ui.measure(Style::Small, value);
        text_mid(
            ui,
            Style::Small,
            Ink::Bone,
            row.x + row.w - tw,
            (row.y, row.h),
            value,
        );
        saw(ui, Id::lit(id), value, bar);
    }
}

/// The name in the largest of head, text and small print that leaves the binding's mark
/// its room; the body's name after it where there is room for that too.
fn own_name_row<C: ui::Canvas>(ui: &mut Ui<'_, C>, own: &OwnFacts, row: Rect) {
    let s = ui.scale;
    // (While he holds something of the rack, that it is practice stands in its place.)
    let (mark, gold) = match (own.practice, own.bound) {
        (true, _) => (w(W::PracticeMark), true),
        (_, Some(true)) => (w(W::BindingBound), false),
        (_, Some(false)) => (w(W::BindingUnbound), true),
        (_, None) => ("", false),
    };
    let mark_w = if mark.is_empty() {
        0.0
    } else {
        ui.measure(Style::Small, mark) + 8.0 * s
    };
    let room = row.w - mark_w - if mark.is_empty() { 0.0 } else { 4.0 * s };
    let style = [Style::Head, Style::Text, Style::Small]
        .into_iter()
        .find(|style| ui.measure(*style, &own.name) <= room)
        .unwrap_or(Style::Small);
    let nw = text_mid(ui, style, Ink::Bone, row.x, (row.y, row.h), &own.name);
    if !own.body.is_empty() && nw + 4.0 * s + ui.measure(Style::Small, &own.body) <= room {
        // On the name's own line: the two stand on one foot.
        let foot = row.y + ((row.h + ascent(ui, style)) * 0.5).round();
        let y = foot - ascent(ui, Style::Small);
        ui.text(Style::Small, Ink::Dim, row.x + nw + 4.0 * s, y, &own.body);
    }
    if mark.is_empty() {
        return;
    }
    let at = Rect::new(
        row.x + row.w - mark_w,
        row.y + 2.0 * s,
        mark_w,
        row.h - 4.0 * s,
    );
    saw(ui, Id::lit("hud.mark"), mark, at);
    if gold {
        // Unbound is a mark in gold, and so is practice: ink on it, as on paper.
        ui.canvas.rect(at.x, at.y, at.w, at.h, ui::FOCUS);
        let was = ui.set_ground(ui::Ground::Paper);
        text_mid(
            ui,
            Style::Small,
            Ink::Bone,
            at.x + 4.0 * s,
            (at.y, at.h),
            mark,
        );
        ui.set_ground(was);
    } else {
        text_mid(
            ui,
            Style::Small,
            Ink::Dim,
            at.x + 4.0 * s,
            (at.y, at.h),
            mark,
        );
    }
}

/// How high a row of the squad's plate is, in dots: one line and the bar in a narrow
/// frame, else two lines beside the face (a finger's small print is taller).
fn mate_row_dots(layout: &HudPlaces) -> f32 {
    match (layout.narrow, layout.touch) {
        (true, _) => 23.0,
        (false, false) => 30.0,
        (false, true) => 34.0,
    }
}

/// The squad's plate this frame, under the own one; none with nobody in it.
pub(super) fn squad_plate(rows: usize, layout: &HudPlaces) -> Option<Rect> {
    let h = (mate_row_dots(layout) * rows as f32 + 8.0) * layout.scale;
    (rows > 0).then(|| Rect::new(layout.squad.x, layout.squad.y, layout.squad.w, h))
}

/// The squad and the party, under the own plate (LOOK.md 3.1): a row each in words, its
/// name and what it is, what it does now, and its health as a thin bar where the wire has
/// it. No digit stands before a name: a number there read as a key.
pub(super) fn hud_squad<C: HudCanvas>(ui: &mut Ui<'_, C>, mates: &[MateFacts], layout: &HudPlaces) {
    let Some(plate) = squad_plate(mates.len(), layout) else {
        return;
    };
    let s = ui.scale;
    let faces = !layout.narrow;
    let row_h = mate_row_dots(layout) * s;
    ui.plate(plate);
    for (i, mate) in mates.iter().enumerate() {
        let row = Rect::new(
            plate.x + 5.0 * s,
            plate.y + 4.0 * s + i as f32 * row_h,
            plate.w - 12.0 * s,
            row_h,
        );
        mate_row(ui, mate, row, faces);
    }
}

/// A row of the squad's plate a point of the frame is on, by what the last frame drew.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MateRow {
    /// A companion, by its place in the squad.
    Companion(usize),
    /// Somebody else of the party.
    Person,
}

pub(crate) fn mate_row_at(seen: &[ui::Seen], at: (f32, f32)) -> Option<MateRow> {
    let on = seen.iter().filter(|s| s.rect.contains(at));
    on.filter_map(|s| s.id.as_ref()).find_map(|id| {
        let id = id.as_str();
        match id.strip_prefix("hud.squad.") {
            Some(n) => n
                .parse::<usize>()
                .ok()?
                .checked_sub(1)
                .map(MateRow::Companion),
            None => id.starts_with("hud.party.").then_some(MateRow::Person),
        }
    })
}

fn mate_row<C: ui::Canvas>(ui: &mut Ui<'_, C>, mate: &MateFacts, row: Rect, faces: bool) {
    let s = ui.scale;
    let mut x = row.x;
    if faces {
        let side = 28.0 * s;
        let at = Rect::new(x, row.y + ((row.h - side) * 0.5).round(), side, side);
        portrait(ui, at, mate.portrait.as_deref(), BodySide::Friend);
        x += side + 4.0 * s;
    }
    let right = row.x + row.w;
    let (state, ink) = match &mate.state {
        MateState::Here(does) => (does.as_str(), Ink::Dim),
        MateState::Down => (w(W::UiHudDown), Ink::Bad),
        MateState::Away => (w(W::UiHudAway), Ink::Dim),
    };
    // Beside a face there is the height for two lines: what it does stands under the name
    // and has the row's width. Without one it is at the row's end.
    let sw = ui.measure(Style::Small, state);
    let words_h = row.h - 9.0 * s;
    let line = (words_h * 0.52).round();
    let (name_h, room) = match faces {
        true => (line, right - x),
        false => (words_h, right - x - sw - 6.0 * s),
    };
    let name_at = (row.y + s, name_h);
    let (state_x, state_at) = match faces {
        true => (x, (row.y + s + line, words_h - line)),
        false => (right - sw, name_at),
    };
    // The name whole, in the text face where it fits there and in small print where not.
    let style = if ui.measure(Style::Text, &mate.name) <= room {
        Style::Text
    } else {
        Style::Small
    };
    let name_ink = if mate.state == MateState::Down {
        Ink::Dim
    } else {
        Ink::Bone
    };
    let nw = text_mid(ui, style, name_ink, x, name_at, &mate.name);
    if !mate.role.is_empty() && nw + 4.0 * s + ui.measure(Style::Small, &mate.role) <= room {
        text_mid(
            ui,
            Style::Small,
            Ink::Dim,
            x + nw + 4.0 * s,
            name_at,
            &mate.role,
        );
    }
    if !state.is_empty() {
        text_mid(ui, Style::Small, ink, state_x, state_at, state);
    }
    if let Some(part) = mate.health {
        let bar = Rect::new(x, row.y + row.h - 7.0 * s, right - x, 5.0 * s);
        ui.meter(bar, "", part, "", ui::HEALTH, None);
    }
    let said = match (&mate.state, mate.role.is_empty()) {
        (MateState::Down, _) => say(W::SquadDown, &[("name", mate.name.as_str().into())]),
        (MateState::Away, _) => say(W::SquadAway, &[("name", mate.name.as_str().into())]),
        (MateState::Here(does), role) if role || does.is_empty() => mate.name.clone(),
        (MateState::Here(does), _) => say(
            W::SquadRow,
            &[
                ("name", mate.name.as_str().into()),
                ("role", mate.role.as_str().into()),
                ("order", does.as_str().into()),
            ],
        ),
    };
    saw(ui, mate.id.clone(), &said, row);
}

/// The statuses (LOOK.md 3.3), over the bar's left end: a chip each with its picture,
/// its name and how long it lasts; a harm's in the red line and a boon's in the green.
/// A row that would pass the bar's right end goes on above.
pub(super) fn hud_statuses<C: HudCanvas>(
    ui: &mut Ui<'_, C>,
    statuses: &[StatusFacts],
    layout: &HudPlaces,
) {
    let s = ui.scale;
    let (x0, mut y) = layout.statuses;
    let right = layout
        .cells
        .last()
        .map_or(layout.size.0 - MARGIN * s, |r| r.x + r.w + 4.0 * s);
    let h = 22.0 * s;
    let mut x = x0;
    for status in statuses {
        let stacks = if status.stacks > 1 {
            gm_words::num::times(status.stacks as u32)
        } else {
            String::new()
        };
        let mut w = (2.0 + 18.0 + 4.0) * s + ui.measure(Style::Small, &status.name);
        w += 4.0 * s + ui.measure(Style::Small, &status.left) + 5.0 * s;
        if !stacks.is_empty() {
            w += ui.measure(Style::Small, &stacks) + 4.0 * s;
        }
        if x > x0 && x + w > right {
            x = x0;
            y -= h + 3.0 * s;
        }
        let chip = Rect::new(x.round(), y.round(), w.round(), h);
        let piece = if status.harm { "chip_bad" } else { "chip_good" };
        if !ui
            .canvas
            .frame(chip.x, chip.y, chip.w, chip.h, piece, s, [1.0; 4])
        {
            ui.plate(chip);
        }
        ui.set_ground(ui::Ground::Wood);
        ui.icon(
            Rect::new(chip.x + 2.0 * s, chip.y + 2.0 * s, 18.0 * s, 18.0 * s),
            status.icon.as_deref(),
            "skill",
            ui::IconState::Ready,
        );
        let mut tx = chip.x + 24.0 * s;
        tx += text_mid(
            ui,
            Style::Small,
            Ink::Bone,
            tx,
            (chip.y, chip.h),
            &status.name,
        ) + 4.0 * s;
        tx += text_mid(
            ui,
            Style::Small,
            Ink::Dim,
            tx,
            (chip.y, chip.h),
            &status.left,
        ) + 4.0 * s;
        if !stacks.is_empty() {
            text_mid(ui, Style::Small, Ink::Gold, tx, (chip.y, chip.h), &stacks);
        }
        saw(ui, Id::of("hud.status", status.key), &status.name, chip);
        x += w + 3.0 * s;
    }
}

/// The line that says how a squad is commanded, while it is: on a plate in the statuses'
/// row, which goes on above it (and the lesson's strip with it).
pub(super) fn hud_command<C: HudCanvas>(ui: &mut Ui<'_, C>, layout: &mut HudPlaces) {
    let s = ui.scale;
    let words = w(W::UiHudCommand);
    let h = 22.0 * s;
    let (x, y) = layout.statuses;
    let room = layout.size.0 - x - MARGIN * s - 12.0 * s;
    let style = if ui.measure(Style::Small, words) <= room {
        Style::Small
    } else {
        return;
    };
    let plate = Rect::new(x.round(), y.round(), ui.measure(style, words) + 12.0 * s, h);
    ui.plate(plate);
    text_mid(
        ui,
        style,
        Ink::Gold,
        plate.x + 6.0 * s,
        (plate.y, plate.h),
        words,
    );
    layout.statuses.1 -= h + 3.0 * s;
    layout.teaching.1 -= h + 3.0 * s;
}
