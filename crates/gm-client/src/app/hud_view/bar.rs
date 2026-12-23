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
    // The cells without a picture show their ability's name (LOOK.md 3.4), whole and
    // all in one size: small print when any of them is wider than a cell.
    let name_room = side - 8.0 * s;
    let name_print = if cells.iter().all(|c| hud.width(s, &c.name) <= name_room) {
        s
    } else {
        (s * 0.5).max(1.0)
    };
    for (i, cell) in cells.iter().enumerate() {
        let x = rects.get(i).map_or(x0, |r| r.x);
        hud.frame(x, y0, side, side, "hotbar_cell", s, hud::PLAIN);
        if cell.count.is_some() {
            hud_item_cell(hud, cell, manifest, x, y0, side, s, cap);
        } else {
            hud_ability_cell(hud, cell, manifest, x, y0, side, s, cap, name_print);
        }
        // The key, in its tab at the top left of the cell.
        let kw = hud.width(s, cell.key) + 4.0 * s;
        hud.frame(
            x - s,
            y0 - 4.0 * s,
            kw,
            (cap + 4.0) * s,
            "hotbar_key",
            s,
            hud::PLAIN,
        );
        hud.print(x + s, y0 - 2.0 * s, s, hud::WHITE, cell.key);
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

/// An item cell (LOOK.md 3.2): its stack's icon or name and the count; bare when
/// nothing is set on it or none is carried, and the sweep while it is used.
#[allow(clippy::too_many_arguments)]
pub(super) fn hud_item_cell(
    hud: &mut Hud,
    cell: &HotbarCell,
    manifest: Option<&gm_model::manifest::Manifest>,
    x: f32,
    y0: f32,
    side: f32,
    s: f32,
    cap: f32,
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
    if !drawn {
        let print = (s * 0.5).max(1.0);
        let mut short = cell.name.clone();
        while hud.width(print, &short) > inner && short.pop().is_some() {}
        let tw = hud.width(print, &short);
        hud.print(
            x + (side - tw) * 0.5,
            y0 + (side - cap * print) * 0.5 - 3.0 * s,
            print,
            hud::WHITE,
            &short,
        );
    }
    let n = format!("×{count}");
    let tw = hud.width(s, &n);
    hud.print(
        x + side - tw - 3.0 * s + 1.0,
        y0 + side - (cap + 2.0) * s + 1.0,
        s,
        hud::SHADE,
        &n,
    );
    hud.print(
        x + side - tw - 3.0 * s,
        y0 + side - (cap + 2.0) * s,
        s,
        hud::WHITE,
        &n,
    );
    if cell.state == "using" {
        let centre = Vec2::new(x + side * 0.5, y0 + side * 0.5);
        hud.wedge(centre, side * 0.72, cell.ready, 1.0, [0.0, 0.0, 0.0, 0.62]);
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
    name_print: f32,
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
        // A name of two words stands on two lines before a letter of it is cut
        // (WORDS.md 3.3: a hotbar label wraps at the space).
        let print = name_print;
        let lines = name_lines(&cell.name, |text| hud.width(print, text) <= inner);
        let step = (cap + 2.0) * print;
        let top = y0 + (side - step * lines.len() as f32) * 0.5;
        let ink = if tint == hud::PLAIN {
            hud::WHITE
        } else {
            hud::DIM
        };
        for (i, text) in lines.iter().enumerate() {
            let mut short = text.clone();
            while hud.width(print, &short) > inner && short.pop().is_some() {}
            let tw = hud.width(print, &short);
            hud.print(
                x + (side - tw) * 0.5,
                top + step * i as f32,
                print,
                ink,
                &short,
            );
        }
    }
    match cell.state {
        "cooling" => {
            // The dark sweep, clockwise from twelve, over what is left; the seconds
            // when more than one.
            let centre = Vec2::new(x + side * 0.5, y0 + side * 0.5);
            hud.wedge(centre, side * 0.72, cell.ready, 1.0, [0.0, 0.0, 0.0, 0.62]);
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
            let rim = [1.0, 0.85, 0.3, 1.0];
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
            [1.0, 0.85, 0.3, 1.0],
            numeral,
        );
    }
}

/// A cell's name as the lines it is printed on: whole on one where it fits, else broken
/// at the space that leaves the two halves most alike ("Seal of" / "Silence").
pub(super) fn name_lines(name: &str, fits: impl Fn(&str) -> bool) -> Vec<String> {
    if fits(name) || !name.contains(' ') {
        return vec![name.to_string()];
    }
    let spaces = name.match_indices(' ').map(|(i, _)| i);
    let at = spaces
        .min_by_key(|i| (*i as isize - (name.len() - i - 1) as isize).abs())
        .unwrap_or(0);
    vec![name[..at].to_string(), name[at + 1..].to_string()]
}
