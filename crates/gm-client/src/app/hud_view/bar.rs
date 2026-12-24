use super::*;

/// The hotbar, bottom centre (LOOK.md 3.2): a cell per ability of the kit, its icon or
/// its glyph, its key, and its state from the predicted mover; the item cells after
/// them; why the last item key used nothing; the own statuses above it.
pub(super) fn hud_hotbar(
    hud: &mut Hud,
    o: &Online,
    c: &ClientState,
    s: f32,
    cap: f32,
    line: f32,
    manifest: Option<&gm_model::manifest::Manifest>,
) {
    let (w, h) = hud.size;
    let cells = hotbar(o);
    let items = cells.iter().filter(|c| c.count.is_some()).count();
    let rects = hotbar_rects((w, h), s, cells.len(), items);
    let side = 40.0 * s;
    let (x0, y0) = rects.first().map_or((0.0, h - 16.0 - side), |r| (r.x, r.y));
    // The cells without a picture show their ability's name (LOOK.md 3.4), all in one
    // face: the small one, a word a line, when any of them is wider than a cell.
    let name_room = side - 8.0 * s;
    let name_face = if cells.iter().all(|c| hud.width(s, &c.ability) <= name_room) {
        hud.words()
    } else {
        hud.small()
    };
    let small = hud.small();
    let (_, small_cap) = hud.metrics(small);
    for (i, cell) in cells.iter().enumerate() {
        let x = rects.get(i).map_or(x0, |r| r.x);
        hud.frame(x, y0, side, side, "cell", s, hud::PLAIN);
        if cell.count.is_some() {
            hud_item_cell(hud, cell, manifest, x, y0, side, s);
        } else {
            hud_ability_cell(hud, cell, manifest, x, y0, side, s, cap, name_face);
        }
        // The key, drawn as a key, on the cell's upper left corner: ink on its paper.
        let kw = (hud.width_in(small, s, cell.key) + 8.0 * s).max(16.0 * s);
        let (kx, ky) = (x - 4.0 * s, y0 - 5.0 * s);
        hud.frame(kx, ky, kw, 16.0 * s, "keycap", s, hud::PLAIN);
        hud.text_in(
            small,
            kx + (kw - hud.width_in(small, s, cell.key)) * 0.5,
            ky + ((14.0 - small_cap) * 0.5).round() * s,
            s,
            ui::palette::INK,
            cell.key,
        );
    }
    // Why the last press of an item key used nothing (MODES.md 11.3): in yellow over
    // the item cells for a second.
    if let Some(why) = kit_note_of(o.kit_note)
        && let Some(first) = rects.get(cells.len().saturating_sub(items))
    {
        let last = rects.last().unwrap_or(first);
        let mid = (first.x + last.x + last.w) * 0.5;
        let tw = hud.width(s, why);
        hud.label(
            (mid - tw * 0.5).round(),
            y0 - (cap + 4.0) * s - line,
            s,
            hud::YELLOW,
            why,
        );
    }
    hud_statuses(hud, c, manifest, s, cap, x0, y0 - 30.0 * s);
}

/// A name in a cell without a picture: in the middle, a word a line (a key's `_` parts
/// as words), each line cut to the cell.
fn cell_words(
    hud: &mut Hud,
    face: hud::FaceId,
    at: (f32, f32),
    side: f32,
    s: f32,
    ink: [f32; 4],
    name: &str,
) {
    let room = side - 6.0 * s;
    let (line, cap) = hud.metrics(face);
    let mut lines: Vec<String> = Vec::new();
    for word in name.split(['_', ' ']).filter(|w| !w.is_empty()) {
        match lines.last_mut() {
            Some(last) if hud.width_in(face, s, &format!("{last} {word}")) <= room => {
                last.push(' ');
                last.push_str(word);
            }
            _ => lines.push(word.to_string()),
        }
    }
    lines.truncate(((side - 6.0 * s) / (line * s)).floor().max(1.0) as usize);
    let top = at.1 + (side - (lines.len() as f32 - 1.0) * line * s - cap * s) * 0.5;
    for (i, l) in lines.iter().enumerate() {
        let shown = fit_in(hud, face, s, l, room);
        let tw = hud.width_in(face, s, &shown);
        hud.text_in(
            face,
            at.0 + (side - tw) * 0.5,
            (top + i as f32 * line * s).round(),
            s,
            ink,
            &shown,
        );
    }
}

/// An item cell (LOOK.md 3.2): its stack's icon or name and the count; bare when
/// nothing is set on it or none is carried, and the sweep while it is used.
pub(super) fn hud_item_cell(
    hud: &mut Hud,
    cell: &HotbarCell,
    manifest: Option<&gm_model::manifest::Manifest>,
    x: f32,
    y0: f32,
    side: f32,
    s: f32,
) {
    let Some(count) = cell.count else { return };
    if cell.state == "empty" {
        return;
    }
    let icon = manifest
        .and_then(|m| m.template(&cell.ability))
        .and_then(|t| t.icon.clone());
    let inner = side - 8.0 * s;
    let drawn = icon
        .as_deref()
        .is_some_and(|k| hud.icon(x + 4.0 * s, y0 + 4.0 * s, inner, k, hud::PLAIN));
    let small = hud.small();
    if !drawn {
        cell_words(
            hud,
            small,
            (x, y0 - 3.0 * s),
            side,
            s,
            hud::WHITE,
            &cell.ability,
        );
    }
    let n = format!("×{count}");
    let (_, small_cap) = hud.metrics(small);
    let tw = hud.width_in(small, s, &n);
    let (nx, ny) = (x + side - tw - 4.0 * s, y0 + side - (small_cap + 4.0) * s);
    hud.text_in(small, nx + s, ny + s, s, ui::palette::OAK_DEEP, &n);
    hud.text_in(small, nx, ny, s, hud::WHITE, &n);
    if cell.state == "using" {
        let centre = Vec2::new(x + side * 0.5, y0 + side * 0.5);
        hud.wedge(centre, side * 0.72, cell.ready, 1.0, ui::SHADE);
    }
}

/// An ability's cell: its icon or its name, dim when it cannot be afforded or is
/// silenced; the cooldown's sweep with the seconds, the silence's bar, the active's
/// rim; a chain's stage (MODES.md 4.3) bottom right.
#[allow(clippy::too_many_arguments)]
pub(super) fn hud_ability_cell(
    hud: &mut Hud,
    cell: &HotbarCell,
    manifest: Option<&gm_model::manifest::Manifest>,
    x: f32,
    y0: f32,
    side: f32,
    s: f32,
    cap: f32,
    name_face: hud::FaceId,
) {
    let icon = manifest
        .and_then(|m| m.ability(&cell.ability))
        .and_then(|a| a.icon.clone());
    let inner = side - 8.0 * s;
    let tint = match cell.state {
        "unaffordable" | "silenced" => [0.45, 0.45, 0.5, 1.0],
        _ => hud::PLAIN,
    };
    let drawn = icon
        .as_deref()
        .is_some_and(|k| hud.icon(x + 4.0 * s, y0 + 4.0 * s, inner, k, tint));
    if !drawn {
        let ink = if tint == hud::PLAIN {
            hud::WHITE
        } else {
            hud::DIM
        };
        cell_words(hud, name_face, (x, y0), side, s, ink, &cell.ability);
    }
    match cell.state {
        "cooling" => {
            // The dark sweep, clockwise from twelve, over what is left; the seconds
            // when more than one.
            let centre = Vec2::new(x + side * 0.5, y0 + side * 0.5);
            hud.wedge(centre, side * 0.72, cell.ready, 1.0, ui::SHADE);
            if cell.left_secs >= 1.0 {
                let t = format!("{:.0}", cell.left_secs.ceil());
                let tw = hud.width(s, &t);
                hud.print(
                    x + (side - tw) * 0.5,
                    y0 + (side - cap * s) * 0.5,
                    s,
                    hud::WHITE,
                    &t,
                );
            }
        }
        "silenced" => {
            hud.rect(
                x + 4.0 * s,
                y0 + side * 0.5 - s,
                side - 8.0 * s,
                2.0 * s,
                hud::RED,
            );
        }
        "active" => {
            let rim = hud::YELLOW;
            hud.rect(x, y0, side, s, rim);
            hud.rect(x, y0 + side - s, side, s, rim);
            hud.rect(x, y0, s, side, rim);
            hud.rect(x + side - s, y0, s, side, rim);
        }
        _ => {}
    }
    if cell.stage >= 2 {
        let numeral = ["", "I", "II", "III", "IV", "V"]
            .get(cell.stage as usize)
            .copied()
            .unwrap_or("V+");
        let tw = hud.width(s, numeral);
        hud.print(
            x + side - tw - 3.0 * s,
            y0 + side - (cap + 2.0) * s,
            s,
            hud::YELLOW,
            numeral,
        );
    }
}
