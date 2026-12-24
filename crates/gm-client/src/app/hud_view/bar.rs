use super::*;
use gm_words::{W, w};

/// The id of a cell of the bar: an ability's by its place, counted from one
/// (`hud.cell.2`); an item's by its key's cap (`hud.item.f`).
pub(crate) fn cell_id(cell: &HotbarCell, place: usize) -> Id {
    match cell.count {
        Some(_) => Id::of("hud.item", cell.key),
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

/// The words under a cell: the ability's name. A cell not earned yet has one line for
/// them beside the stage that opens it: the ability's name where that is one line, else
/// the cell's own (`Signature`), else the table's "Locked"; the tip has the name.
pub(super) fn cell_words<'c, C: ui::Canvas>(ui: &Ui<'_, C>, cell: &'c HotbarCell) -> &'c str {
    let room = NAME_ROOM * ui.scale;
    if !cell.locked() || ui.measure(Style::Small, &cell.name) <= room {
        return &cell.name;
    }
    let own = cell_name(cell.kind);
    if !own.is_empty() && ui.measure(Style::Small, own) <= room {
        own
    } else {
        w(W::CellstateLocked)
    }
}

/// The hotbar, bottom centre (LOOK.md 3.2): every cell of the kit with its picture (the
/// kind's glyph until it has one), the cap of its key, its name whole under it; a cell
/// not earned yet in its place under a padlock, with where it is earned, the next one
/// lit; the item cells that hold something after them; why the last item key used
/// nothing.
pub(super) fn hud_hotbar<C: HudCanvas>(ui: &mut Ui<'_, C>, facts: &HudFacts, layout: &HudPlaces) {
    let s = ui.scale;
    let side = CELL * s;
    let mut first_item: Option<Rect> = None;
    // Under a finger small print is the text face; where a name of this bar would be cut
    // in it, the bar's names are all in small print's own face: no name is ever cut.
    let was_touch = ui.touch;
    if was_touch
        && !facts
            .cells
            .iter()
            .all(|c| name_is_whole(ui, cell_words(ui, c)))
    {
        ui.touch = false;
    }
    for (i, (cell, r)) in facts.cells.iter().zip(&layout.cells).enumerate() {
        let id = cell_id(cell, i);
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
        let note = match (&cell.earned_at, cell.locked()) {
            (Some(stage), true) => stage_place(stage),
            (None, true) => w(W::CellstateLocked).to_string(),
            _ => String::new(),
        };
        ui.cell(
            &id,
            r.x,
            r.y,
            side,
            &ui::CellView {
                icon: cell.icon.as_deref(),
                kind: cell.kind,
                cap: if layout.touch { "" } else { cell.key },
                name: cell_words(ui, cell),
                note: &note,
                state,
                next: cell.next,
                cooling,
                count: cell.count.map(u32::from),
            },
        );
        cell_marks(ui, cell, *r, !layout.touch);
        if cell.count.is_some() && first_item.is_none() {
            first_item = Some(*r);
        }
        if let Some((at, lines)) = &facts.tip
            && *at == i
        {
            ui.tip_on(&id, *r, ui::Side::Above, || lines.clone());
        }
    }
    ui.touch = was_touch;
    // Why the last press of an item key used nothing (MODES.md 11.3): over the item
    // cells for a second.
    if let (Some(why), Some(first)) = (&facts.kit_note, first_item) {
        let tw = ui.measure(Style::Small, why);
        let h = 14.0 * s;
        let x = (first.x - 4.0 * s).min(layout.size.0 - MARGIN * s - tw - 8.0 * s);
        let plate = Rect::new(x.round(), first.y - 7.0 * s - h, tw + 8.0 * s, h);
        ui.plate(plate);
        text_mid(
            ui,
            Style::Small,
            Ink::Gold,
            plate.x + 4.0 * s,
            (plate.y, plate.h),
            why,
        );
    }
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
                let cw = (ui.measure(Style::Small, cell.key) + 8.0 * s).max(16.0 * s);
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
