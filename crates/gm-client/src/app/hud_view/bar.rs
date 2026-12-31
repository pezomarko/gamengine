use super::*;
use gm_words::{W, w};

/// The id of a cell of the bar: an ability's by its place, counted from one
/// (`hud.cell.2`); an item's by its key's cap (`hud.item.f`).
pub(crate) fn cell_id(cell: &HotbarCell, place: usize, style: keys::Style) -> Id {
    match cell.count {
        // By the keyboard's cap, whatever the cell shows (a pad's control, MODES.md 18).
        Some(_) => Id::of("hud.item", keys::cap(cell.action, style, Platform::HERE)),
        None => Id::n("hud.cell", place + 1),
    }
}

/// The room a cell's plate has for a line of its name, in dots: the kit's own (the box
/// and six dots either side, less two each side).
pub(super) const NAME_ROOM: f32 = CELL + 8.0;

/// Whether `name` goes whole under a cell in this frame's small print: two lines at
/// most, no word wider than the plate (the kit cuts such a word where it stops fitting).
pub(super) fn name_is_whole<C: ui::Canvas>(ui: &Ui<'_, C>, name: &str) -> bool {
    let room = NAME_ROOM * ui.scale;
    let lines = ui::wrap_measured(name, room, |t| ui.measure(Style::Small, t));
    lines.len() <= 2 && lines.join(" ") == name
}

/// The words on the foot of a cell not earned yet: where it is earned (`The Yard`), the
/// place without its article where that does not fit the box, nothing where neither does
/// (the padlock stands alone, and the tip says it); "Locked" where no stage earns it.
pub(super) fn cell_note<C: ui::Canvas>(ui: &Ui<'_, C>, cell: &HotbarCell) -> String {
    if !cell.locked() {
        return String::new();
    }
    let Some(stage) = &cell.earned_at else {
        return w(W::CellstateLocked).to_string();
    };
    let place = gm_words::capital(&stage_place(stage));
    let bare = place.split_once(' ').map_or("", |(_, rest)| rest);
    [place.as_str(), bare]
        .into_iter()
        .find(|words| ui.cell_note_fits(CELL * ui.scale, words))
        .unwrap_or("")
        .to_string()
}

/// The hotbar, bottom centre (LOOK.md 3.2): every cell of the kit with its picture (the
/// kind's glyph until it has one), the cap of its key, its name whole under it; a cell
/// not earned yet in its place, dark under a padlock with where it is earned, and named as
/// any other: the ability that will sit in it where that is known, the cell's own name
/// where it is not; the next one to earn lit; the item cells that hold something after them. (Why an item's key used nothing
/// is a toast: `App::hud_frame` says it.)
pub(super) fn hud_hotbar<C: HudCanvas>(ui: &mut Ui<'_, C>, facts: &HudFacts, layout: &HudPlaces) {
    let s = ui.scale;
    let side = CELL * s;
    // Under a finger small print is the text face; where a name of this bar would be cut
    // in it, the bar's names are all in small print's own face: no name is ever cut.
    let was_touch = ui.touch;
    if was_touch && !facts.cells.iter().all(|c| name_is_whole(ui, &c.name)) {
        ui.touch = false;
    }
    for (i, (cell, r)) in facts.cells.iter().zip(&layout.cells).enumerate() {
        let id = cell_id(cell, i, facts.style);
        let fresh = cell.opened_by != 0 && facts.fresh & cell.opened_by != 0;
        let state = match cell.state {
            "locked" => ui::IconState::Locked,
            _ if fresh => ui::IconState::New,
            "unaffordable" | "silenced" | "empty" => ui::IconState::Off,
            _ => ui::IconState::Ready,
        };
        let secs = if cell.left_secs >= 1.0 {
            format!("{:.0}", cell.left_secs.ceil())
        } else {
            String::new()
        };
        let cooling = match cell.state {
            "cooling" | "using" => Some((1.0 - cell.ready, secs.as_str())),
            _ => None,
        };
        let note = cell_note(ui, cell);
        ui.cell(
            &id,
            r.x,
            r.y,
            side,
            &ui::CellView {
                icon: cell.icon.as_deref(),
                kind: cell.kind,
                cap: if layout.touch { "" } else { cell.key },
                name: &cell.name,
                note: &note,
                state,
                next: cell.next,
                cooling,
                count: cell.count.map(u32::from),
            },
        );
        cell_marks(ui, cell, *r, !layout.touch);
        if let Some((at, lines)) = &facts.tip
            && *at == i
        {
            ui.tip_on(&id, *r, ui::Side::Above, || lines.clone());
        }
    }
    ui.touch = was_touch;
}

/// What a cell's state adds over its picture: the rim of one in use, the bar across a
/// silenced one, a chain's stage (MODES.md 4.3) bottom right.
fn cell_marks<C: ui::Canvas>(ui: &mut Ui<'_, C>, cell: &HotbarCell, r: Rect, cap: bool) {
    let s = ui.scale;
    match cell.state {
        "active" => {
            // Round the box, but not over the key's cap on its corner.
            let rim = ui::FOCUS;
            let (cx, cy) = if cap {
                let cw = ui.cap_width(cell.key);
                ((cw - 4.0 * s).min(r.w), 11.0 * s)
            } else {
                (0.0, 0.0)
            };
            ui.canvas.rect(r.x + cx, r.y, r.w - cx, s, rim);
            ui.canvas.rect(r.x, r.y + r.h - s, r.w, s, rim);
            ui.canvas.rect(r.x, r.y + cy, s, r.h - cy, rim);
            ui.canvas.rect(r.x + r.w - s, r.y, s, r.h, rim);
        }
        "silenced" => {
            ui.canvas.rect(
                r.x + 4.0 * s,
                r.y + r.h * 0.5 - s,
                r.w - 8.0 * s,
                2.0 * s,
                ui::WARN,
            );
        }
        _ => {}
    }
    if cell.stage >= 2 {
        let numeral = ["", "I", "II", "III", "IV", "V"]
            .get(cell.stage as usize)
            .copied()
            .unwrap_or("V+");
        let tw = ui.measure(Style::Small, numeral);
        let was = ui.set_ground(ui::Ground::Wood);
        ui.text(
            Style::Small,
            Ink::Gold,
            r.x + r.w - tw - 4.0 * s,
            r.y + r.h - 4.0 * s - ascent(ui, Style::Small),
            numeral,
        );
        ui.set_ground(was);
    }
}
