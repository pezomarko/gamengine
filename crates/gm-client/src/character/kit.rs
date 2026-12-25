use super::shared::*;

/// The kit's lists side by side under its budget: the weapons; the secondaries over
/// the guards (or none); the actives, in two lists where there is room. A click puts
/// a row in or takes it out; a row that cannot go in as the draft stands is off
/// (`why_not`). Returns the ability under the cursor and, if it is off, why.
pub(super) fn kit_columns<C: Canvas>(
    ui: &mut Ui<'_, C>,
    area: Rect,
    pack: &ContentPack,
    b: &mut Build,
) -> (Option<u16>, Option<String>) {
    let s = ui.scale;
    let gap = 5.0 * s;
    let line = ui.line();
    let split = area.w >= SPLIT_ACTIVES_AT * s;
    let of = |slot: Slot| -> Vec<(u16, String, String)> {
        pack.abilities
            .iter()
            .enumerate()
            .filter(|(_, d)| d.slot == slot && !d.creature)
            .map(|(i, d)| (i as u16, d.ability.name.clone(), String::new()))
            .collect()
    };
    let (primaries, secondaries, guards, actives) = (
        of(Slot::Primary),
        of(Slot::Secondary),
        of(Slot::Guard),
        of(Slot::Active),
    );
    // With a body (BODIES.md 3.4) the hands are the gear's: one column says so and
    // names the body skill, the actives take the rest; without one, the weapon, the
    // secondary and the guard are lists of their own.
    let bodied = b.body.is_some();
    let first_active = if bodied { 1 } else { 2 };
    let most = if bodied { MAX_ACTIVES - 1 } else { MAX_ACTIVES };
    let cols = columns(area, first_active + if split { 2 } else { 1 }, gap);
    // The labels, and the budget over the actives.
    let head_y = area.y;
    if bodied {
        let head = w(W::UiGmHands);
        ui.label(cols[0].x, head_y, cols[0].w, ui::FAINT, head);
    } else {
        let heads = [w(W::CellPrimaryName), w(W::CellSecondaryName)];
        ui.label(cols[0].x, head_y, cols[0].w, ui::FAINT, heads[0]);
        ui.label(cols[1].x, head_y, cols[1].w, ui::FAINT, heads[1]);
    }
    // Over the actives, which are the kit's choice (nothing is priced, MATRIX.md 20).
    let budget = say(W::UiGmSkills, &[("n", (most as u32).into())]);
    let budget_w = area.x + area.w - cols[first_active].x;
    ui.label(cols[first_active].x, head_y, budget_w, ui::FOCUS, &budget);
    // The lists: as many rows as the column has room for, the column's own count at most.
    let lists_y = area.y + line + gap;
    let room = area.y + area.h - lists_y;
    let row_h = line + 2.0 * s;
    let fits = ((room - 2.0 * s) / row_h).floor().max(1.0) as usize;
    let row_height = |rows: usize| rows as f32 * row_h + 2.0 * s;
    let list_rect =
        move |c: Rect, rows: usize| Rect::new(c.x, lists_y, c.w, row_height(rows.min(fits).max(1)));
    // The name; the second column is empty since nothing is priced (MATRIX.md 20).
    const COLS: [f32; 2] = [0.0, 0.86];
    let rows_of = |list: &[(u16, String, String)], none: bool| -> Vec<Vec<String>> {
        let mut rows: Vec<Vec<String>> = list
            .iter()
            .map(|(_, n, c)| vec![n.clone(), c.clone()])
            .collect();
        if none {
            rows.push(vec![w(W::UiGmNone).to_string(), String::new()]);
        }
        rows
    };
    let keys_of = |list: &[(u16, String, String)]| {
        let at: Vec<usize> = list.iter().map(|(i, ..)| *i as usize).collect();
        at.into_iter()
            .map(|i| pack.abilities.get(i).map_or("", |a| a.key.as_str()))
    };
    let mut over: Option<u16> = None;
    let mut why: Option<String> = None;
    // A list of one slot: the rows that cannot be taken are off, and the cursor over
    // one reads why.
    let mut pick = |ui: &mut Ui<'_, C>,
                    r: Rect,
                    name: &str,
                    slot: Slot,
                    list: &[(u16, String, String)],
                    current: Option<u16>,
                    none: bool,
                    b: &Build|
     -> Option<Option<u16>> {
        let rows = rows_of(list, none);
        let reasons: Vec<Option<String>> = list
            .iter()
            .map(|(i, ..)| why_not(pack, b, slot, *i))
            .collect();
        let marks: Vec<RowMark> = reasons
            .iter()
            .map(|r| {
                if r.is_some() {
                    RowMark::Off
                } else {
                    RowMark::Plain
                }
            })
            .collect();
        let mut at = match current {
            Some(c) => list.iter().position(|(i, ..)| *i == c).unwrap_or(ui::NONE),
            None if none => rows.len() - 1,
            None => ui::NONE,
        };
        ui.row_keys(keys_of(list).chain(none.then_some("none")));
        let event = ui.list_marked(Id::of("build.kit", name), r, &COLS, &rows, &marks, &mut at);
        if let Some(i) = ui.row_over(&Id::of("build.kit", name)) {
            over = list.get(i).map(|(i, ..)| *i);
            why = reasons.get(i).cloned().flatten();
        }
        match event {
            ListEvent::Picked | ListEvent::Activated => Some(list.get(at).map(|(i, ..)| *i)),
            ListEvent::None => None,
        }
    };
    if b.body_skill(pack).is_some() {
        // What the hands bring (GEAR.md 2), in words. (What the body does is said over
        // the two columns.)
        let bare: Vec<String> = [Some(b.primary), Some(b.secondary), b.guard]
            .into_iter()
            .flatten()
            .map(|i| name_of(pack, i))
            .collect();
        let text = say(W::UiGmHandsDo, &[("list", bare.join(", ").as_str().into())]);
        let r = Rect::new(cols[0].x, lists_y, cols[0].w, room);
        ui.paragraph(r, ui::TEXT, &text);
    } else {
        if let Some(Some(i)) = pick(
            ui,
            list_rect(cols[0], primaries.len()),
            "primary",
            Slot::Primary,
            &primaries,
            Some(b.primary),
            false,
            b,
        ) {
            b.primary = i;
        }
        // The middle column: the secondaries, then the guards under their own label.
        let sec = list_rect(cols[1], secondaries.len());
        if let Some(Some(i)) = pick(
            ui,
            sec,
            "secondary",
            Slot::Secondary,
            &secondaries,
            Some(b.secondary),
            false,
            b,
        ) {
            b.secondary = i;
        }
        let guard_label_y = sec.y + sec.h + gap;
        let head = w(W::CellGuardName);
        ui.label(cols[1].x, guard_label_y, cols[1].w, ui::FAINT, head);
        let guard_rows = guards.len() + 1;
        let guard_room = area.y + area.h - (guard_label_y + line + gap);
        let guard_fits = ((guard_room - 2.0 * s) / row_h).floor().max(1.0) as usize;
        let guard = Rect::new(
            cols[1].x,
            guard_label_y + line + gap,
            cols[1].w,
            row_height(guard_rows.min(guard_fits)),
        );
        if let Some(g) = pick(ui, guard, "guard", Slot::Guard, &guards, b.guard, true, b) {
            b.guard = g;
        }
    }
    // Actives: the ones in the build are lit; a click toggles the row and the list goes
    // back to nothing selected, so the next click on the same row toggles it again.
    let halves: Vec<&[(u16, String, String)]> = if split {
        let (a, z) = actives.split_at(actives.len().div_ceil(2));
        vec![a, z]
    } else {
        vec![&actives[..]]
    };
    for (n, part) in halves.iter().enumerate() {
        let rows: Vec<Vec<String>> = part
            .iter()
            .map(|(_, name, cost)| vec![name.clone(), cost.clone()])
            .collect();
        let reasons: Vec<Option<String>> = part
            .iter()
            .map(|(i, ..)| why_not(pack, b, Slot::Active, *i))
            .collect();
        let marks: Vec<RowMark> = part
            .iter()
            .zip(&reasons)
            .map(|((i, ..), why)| {
                if b.actives.contains(i) {
                    RowMark::Picked
                } else if why.is_some() {
                    RowMark::Off
                } else {
                    RowMark::Plain
                }
            })
            .collect();
        let name = if n == 0 { "actives" } else { "actives b" };
        let mut at = ui::NONE;
        let r = list_rect(cols[first_active + n], part.len());
        ui.row_keys(keys_of(part));
        if ui.list_marked(Id::of("build.kit", name), r, &COLS, &rows, &marks, &mut at)
            != ListEvent::None
            && let Some((i, ..)) = part.get(at)
        {
            if b.actives.contains(i) {
                b.actives.retain(|a| a != i);
            } else if b.actives.len() < most && b.body_skill(pack) != Some(*i) {
                b.actives.push(*i);
            }
        }
        if let Some(i) = ui.row_over(&Id::of("build.kit", name)) {
            over = part.get(i).map(|(i, ..)| *i);
            why = reasons.get(i).cloned().flatten();
        }
    }
    (over, why)
}
