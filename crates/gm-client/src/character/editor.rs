use super::shared::*;

/// `n` columns across `r` with `gap` between them.
#[cfg(not(target_arch = "wasm32"))]
pub fn columns(r: Rect, n: usize, gap: f32) -> Vec<Rect> {
    let w = (r.w - gap * (n as f32 - 1.0)) / n as f32;
    (0..n)
        .map(|i| Rect::new(r.x + i as f32 * (w + gap), r.y, w, r.h))
        .collect()
}

pub fn panel_width<C: Canvas>(ui: &Ui<'_, C>) -> f32 {
    (EDITOR_WIDE * ui.scale).min(ui.size().0 - 16.0 * ui.scale)
}

/// What the body's column takes under the presets: frame, armour, aspects, the
/// attributes' header and five rows.
pub(super) fn body_height<C: Canvas>(ui: &Ui<'_, C>) -> f32 {
    let s = ui.scale;
    let gap = 5.0 * s;
    let (fh, line) = (ui.field_height(), ui.line());
    3.0 * (fh + gap) + (line + gap) + 5.0 * (line + ATTR_ROW_EXTRA * s) + 4.0 * ATTR_GAP * s
}

/// Rows the kit's tallest list would show with nothing hidden.
pub(super) fn kit_rows(pack: &ContentPack, split: bool) -> usize {
    let count = |slot: Slot| {
        pack.abilities
            .iter()
            .filter(|d| d.slot == slot && !d.creature)
            .count()
    };
    let actives = count(Slot::Active);
    let actives = if split { actives.div_ceil(2) } else { actives };
    let middle = count(Slot::Secondary) + count(Slot::Guard) + 1;
    // The middle column stacks two lists with a label between: counted in rows.
    count(Slot::Primary).max(actives).max(middle + 2)
}

/// What the editor takes of a panel `w` wide when every list shows all its rows: the
/// presets' row, the taller of its two columns, and two lines that read an ability.
pub fn editor_height<C: Canvas>(ui: &Ui<'_, C>, pack: &ContentPack, w: f32) -> f32 {
    let s = ui.scale;
    let gap = 5.0 * s;
    let (h, line) = (ui.button_height(), ui.line());
    let split = w - BODY_WIDE * s - 2.0 * gap >= SPLIT_ACTIVES_AT * s;
    let kit = (line + gap) + ui.list_height(kit_rows(pack, split));
    let _ = h;
    (ui.field_height() + gap) + body_height(ui).max(kit) + gap + 2.0 * line
}

/// The build editor across `area`: a preset to start from over both columns; the body
/// on the left (frame, armour, aspects, the five attributes with what each buys); the
/// kit on the right (every list whole where the room allows); and under them a line
/// that reads the ability under the cursor. `b` is the draft; what the caller does
/// with it is the caller's business. The game master's page is the one that has it, so the
/// browser builds do not (WEB.md 9).
#[cfg(not(target_arch = "wasm32"))]
pub fn build_editor<C: Canvas>(
    ui: &mut Ui<'_, C>,
    area: Rect,
    pack: &ContentPack,
    rate: TickRate,
    b: &mut Build,
) {
    let (kit, read, read_lines) = editor_columns(ui, area, pack, b, true);
    let (over, why) = kit_columns(ui, kit, pack, b, &Worn::NONE);
    read_ability(ui, read, read_lines, pack, rate, over, why);
}

/// The creation screen's editor (BODIES.md 6.7): the body's attributes with the thirty
/// points to place, the element wheel and the mode; no lists of the hands (the gear's)
/// and no spells (the weapons'). (Creation stopped asking for points and elements on
/// 2026-12-24, START.md 3: nothing calls this until the character window's own page takes
/// its column, or deletes it.)
#[allow(dead_code)]
pub fn creation_editor<C: Canvas>(
    ui: &mut Ui<'_, C>,
    area: Rect,
    pack: &ContentPack,
    b: &mut Build,
) {
    let (kit, read, _) = editor_columns(ui, area, pack, b, false);
    creation_column(ui, kit, pack, b);
    ui.label(
        read.x,
        read.y,
        read.w,
        ui::FAINT,
        "point at an element to read what it does, what it allows and what it is weak to",
    );
}

/// What the two editors share: the top row (a body's mode, or the presets) and the body's
/// column. Returns where the right column goes (the kit's lists with `spells`, the element
/// wheel of the creation screen without), and where the lines to read in do and how many
/// there are.
fn editor_columns<C: Canvas>(
    ui: &mut Ui<'_, C>,
    area: Rect,
    pack: &ContentPack,
    b: &mut Build,
    spells: bool,
) -> (Rect, Rect, usize) {
    let s = ui.scale;
    let gap = 5.0 * s;
    let (h, line) = (ui.button_height(), ui.line());
    let fh = ui.field_height();
    let mut col = Column::new(area, gap);
    if let Some(body) = b.body_def(pack) {
        // A body is for keeps (BODIES.md 3.5): the row says it, with its frame and its
        // skill, and offers the mode the character plays (MODES.md 2). The row is a
        // field's height: the mode's label over its three buttons.
        let row = col.take(fh);
        let skill = name_of(pack, body.skill);
        let said = format!(
            "{}  |  {}  |  body skill: {skill}",
            body.name,
            crate::front::frame_name(body.frame)
        );
        let label_w = (ui.text_width(&said) + 2.0 * gap).min(row.w * 0.6);
        ui.label(
            row.x,
            row.y + line + (h - line) * 0.5,
            label_w,
            ui::TEXT,
            &said,
        );
        const MODES: [Mode; 3] = [Mode::Action, Mode::Rpg, Mode::Fps];
        let mut mode = MODES.iter().position(|m| *m == b.mode).unwrap_or(0);
        let modes = Rect::new(row.x + label_w, row.y, row.w - label_w, row.h);
        if ui.choice(
            id!("build.mode"),
            modes,
            "mode",
            &["action", "rpg", "fps"],
            &mut mode,
        ) {
            b.mode = MODES[mode];
        }
        // The bare hands follow the group and the element (BODIES.md 7) while the build
        // is drafted; a worn build's stand as created.
        if !spells {
            let (primary, secondary, guard) = b.bare_hands(pack);
            b.primary = primary;
            b.secondary = secondary;
            b.guard = guard;
        }
    } else if cfg!(not(target_arch = "wasm32")) {
        // A preset to start from: a row of them, the one the draft is lit, "custom" when
        // it is none; a word before them where the row is wide.
        let names: Vec<&str> = pack.builds.iter().map(|nb| nb.name.as_str()).collect();
        let preset = pack
            .builds
            .iter()
            .position(|nb| &nb.build == b)
            .unwrap_or(names.len());
        let mut options = names.clone();
        options.push("custom");
        let row = col.take(h);
        let buttons = if area.w >= PRESET_LABEL_AT * s {
            let label_w = ui.text_width("start from") + 2.0 * gap;
            ui.label(
                row.x,
                row.y + (row.h - line) * 0.5,
                label_w,
                ui::FAINT,
                "start from",
            );
            Rect::new(row.x + label_w, row.y, row.w - label_w, row.h)
        } else {
            row
        };
        for (i, r) in ui.buttons(buttons, &options).into_iter().enumerate() {
            if ui.button(Id::of("build.preset", options[i]), r, options[i])
                && let Some(nb) = pack.builds.get(i)
            {
                *b = nb.build.clone();
            }
            if i == preset {
                ui.mark(r);
            }
        }
    }
    // The two columns, and under them what room is left (a line or two) to read an
    // ability in.
    let rest = col.rest();
    let kit_h = (line + gap)
        + ui.list_height(kit_rows(
            pack,
            rest.w - BODY_WIDE * s - 2.0 * gap >= SPLIT_ACTIVES_AT * s,
        ));
    let columns_h = body_height(ui).max(kit_h).min(rest.h - gap - line);
    let read_lines = (((rest.h - columns_h - gap) / line).floor() as usize).clamp(1, 2);
    let both = Rect::new(rest.x, rest.y, rest.w, columns_h);
    let read = Rect::new(
        rest.x,
        rest.y + rest.h - line * read_lines as f32,
        rest.w,
        line * read_lines as f32,
    );
    let body = Rect::new(both.x, both.y, BODY_WIDE * s, both.h);
    let kit = Rect::new(
        both.x + body.w + 2.0 * gap,
        both.y,
        both.w - body.w - 2.0 * gap,
        both.h,
    );
    body_column(ui, body, pack, b, !spells);
    (kit, read, read_lines)
}

/// What the ability under the cursor does, in the lines there are (the last cut if it must
/// be), after why it cannot be taken where it cannot; else what the lines are for.
#[cfg(not(target_arch = "wasm32"))]
fn read_ability<C: Canvas>(
    ui: &mut Ui<'_, C>,
    read: Rect,
    read_lines: usize,
    pack: &ContentPack,
    rate: TickRate,
    over: Option<u16>,
    why: Option<String>,
) {
    let line = ui.line();
    match over.and_then(|i| pack.abilities.get(i as usize)) {
        Some(def) => {
            let words = words_of(def, rate);
            let text = match &why {
                // `words_of` opens with the name: the reason goes between.
                Some(why) => {
                    let head = format!("{}: ", def.ability.name);
                    let rest = words.strip_prefix(&head).unwrap_or(&words);
                    format!("{head}{why}. {rest}")
                }
                None => words,
            };
            let lines = ui::wrap_measured(&text, read.w, |t| ui.text_width(t));
            for (n, l) in lines.iter().take(read_lines).enumerate() {
                let shown = if n + 1 == read_lines && lines.len() > read_lines {
                    ui.fit_text(read.w, &format!("{l} ..."))
                } else {
                    l.clone()
                };
                let ink = if why.is_some() { ui::WARN } else { ui::TEXT };
                ui.label(read.x, read.y + line * n as f32, 0.0, ink, &shown);
            }
        }
        None => ui.label(
            read.x,
            read.y,
            read.w,
            ui::FAINT,
            "point at an ability to read what it does",
        ),
    }
}

/// The frame and the armour, the aspects, and the attributes: a name, `-`, the value,
/// `+`, and what the points buy, a row each (MATRIX.md 6).
pub(super) fn body_column<C: Canvas>(
    ui: &mut Ui<'_, C>,
    area: Rect,
    pack: &ContentPack,
    b: &mut Build,
    creation: bool,
) {
    let s = ui.scale;
    let gap = 5.0 * s;
    let (fh, line) = (ui.field_height(), ui.line());
    let mut col = Column::new(area, gap);
    const FRAMES: [ArchetypeFrame; 4] = [
        ArchetypeFrame::Colossus,
        ArchetypeFrame::Striker,
        ArchetypeFrame::Caster,
        ArchetypeFrame::Infiltrator,
    ];
    let floors = b.floors(pack).as_array();
    if b.body.is_some() {
        // The frame is the body's (BODIES.md 3.2): said, not chosen.
        let row = col.take(fh);
        ui.label(
            row.x,
            row.y + (row.h - line) * 0.5,
            row.w,
            ui::FAINT,
            &format!("frame  {}  (the body's)", crate::front::frame_name(b.frame)),
        );
    } else {
        let mut frame = FRAMES.iter().position(|f| *f == b.frame).unwrap_or(0);
        if ui.choice(
            id!("build.frame"),
            col.take(fh),
            "frame",
            &["colossus", "striker", "caster", "infiltrator"],
            &mut frame,
        ) {
            b.frame = FRAMES[frame];
        }
    }
    // Aspects: one or two of six (the second costs 10); on the creation screen they
    // are the wheel's (`creation_column`).
    if !creation {
        aspect_boxes(ui, col.take(fh), b);
    }
    // The attributes (thirty points to spend above the floors, the body's or five each,
    // all on one if the player likes: no cap since 2026-10-19) under their budget.
    let spent = b.points_spent(pack);
    let head = col.take(line);
    // (A draft from elsewhere may be over the points: said so, in the warning's colour.)
    let (budget, ink) = match Attributes::FREE_POINTS.checked_sub(spent) {
        Some(left) => (
            format!(
                "attributes   {left} of {} points to place",
                Attributes::FREE_POINTS
            ),
            ui::FOCUS,
        ),
        None => (
            format!("attributes   {spent} of {} points", Attributes::FREE_POINTS),
            ui::WARN,
        ),
    };
    ui.label(head.x, head.y, head.w, ink, &budget);
    const NAMES: [&str; 5] = ["STR", "AGI", "CON", "INT", "SPR"];
    let mut attrs = b.attributes.as_array();
    let d = b.derived_in(pack);
    let buys = [
        format!("blows x{:.2}", d.physical_mult),
        format!("speed {:.0} u/s", d.max_speed),
        format!("HP {} DEF {:.0}%", d.health, d.armour * 100.0),
        format!("spells x{:.2}", d.elemental_mult),
        format!("ward {:.0}%", d.ward * 100.0),
    ];
    // A row a line and a little, less the little where the column is short (the game
    // master's page has a row of tabs over the editor). On the creation screen a row
    // of two buttons under them: a suggested spread, and back to the floors.
    let buttons_h = if creation { fh + gap } else { 0.0 };
    let short = col.rest().h - buttons_h - 4.0 * ATTR_GAP * s;
    let row_h = (line + ATTR_ROW_EXTRA * s).min(short / 5.0).max(line);
    let (name_w, button_w, value_w) = (34.0 * s, 20.0 * s, 26.0 * s);
    let rows = col.take(5.0 * row_h + 4.0 * ATTR_GAP * s);
    for i in 0..5 {
        let row = Rect::new(
            rows.x,
            rows.y + i as f32 * (row_h + ATTR_GAP * s),
            rows.w,
            row_h,
        );
        let text_y = row.y + (row.h - line) * 0.5;
        ui.label(row.x, text_y, name_w, ui::TEXT, NAMES[i]);
        let minus = Rect::new(row.x + name_w, row.y, button_w, row.h);
        let plus = Rect::new(minus.x + button_w + value_w, row.y, button_w, row.h);
        if ui.button_or(
            Id::of(Id::of("build.points", NAMES[i]), "minus"),
            minus,
            "-",
            (attrs[i] <= floors[i]).then_some("the body's floor"),
        ) {
            attrs[i] -= 1;
        }
        let no_plus = if attrs[i] >= Attributes::MAX {
            Some("the most there is")
        } else if spent >= Attributes::FREE_POINTS {
            Some("every point is placed: take one off another first")
        } else {
            None
        };
        if ui.button_or(
            Id::of(Id::of("build.points", NAMES[i]), "plus"),
            plus,
            "+",
            no_plus,
        ) {
            attrs[i] += 1;
        }
        let value = attrs[i].to_string();
        let vw = ui.text_width(&value);
        ui.label(
            minus.x + button_w + (value_w - vw) * 0.5,
            text_y,
            value_w,
            ui::TEXT,
            &value,
        );
        let words_x = plus.x + button_w + 2.0 * gap;
        // What the points buy; with a body, the floor first where the row has room.
        let words = if b.body.is_some() && row.w >= 260.0 * s {
            format!("floor {}   {}", floors[i], buys[i])
        } else {
            buys[i].clone()
        };
        ui.label(words_x, text_y, row.x + row.w - words_x, ui::FAINT, &words);
    }
    if creation {
        let row = col.take(fh);
        let under = Rect::new(row.x, row.y + line, row.w, row.h - line);
        ui.label(row.x, row.y, row.w, ui::FAINT, "or take");
        let buttons = ui.buttons(under, &["Suggested spread", "Back to the floors"]);
        if ui.button(id!("build.suggest"), buttons[0], "Suggested spread") {
            attrs = suggested_spread(floors);
        }
        if ui.button_if(
            id!("build.reset"),
            buttons[1],
            "Back to the floors",
            spent > 0,
        ) {
            attrs = floors;
        }
    }
    let [str_, agi, con, int, spr] = attrs;
    b.attributes = Attributes {
        str_,
        agi,
        con,
        int,
        spr,
    };
}

/// Thirty points laid along the body's floors (BODIES.md 6.7): each attribute gets its
/// share of the floors' sum, the remainder to the highest floors, nothing past the cap.
pub(super) fn suggested_spread(floors: [u8; 5]) -> [u8; 5] {
    let total: u32 = floors.iter().map(|&f| f as u32).sum::<u32>().max(1);
    let mut out = floors;
    let mut given = 0;
    for (o, &f) in out.iter_mut().zip(&floors) {
        let add = ((Attributes::FREE_POINTS * f as u32 / total) as u8).min(Attributes::MAX - f);
        *o = f + add;
        given += add as u32;
    }
    let mut order: Vec<usize> = (0..5).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(floors[i]));
    let mut left = Attributes::FREE_POINTS.saturating_sub(given);
    while left > 0 {
        let before = left;
        for &i in &order {
            if left > 0 && out[i] < Attributes::MAX {
                out[i] += 1;
                left -= 1;
            }
        }
        if left == before {
            break;
        }
    }
    out
}

/// The six aspects as check boxes in a row (the K page and the game master's): one or
/// two of six, the second at a cost.
pub(super) fn aspect_boxes<C: Canvas>(ui: &mut Ui<'_, C>, row: Rect, b: &mut Build) {
    let s = ui.scale;
    let line = ui.line();
    ui.label(
        row.x,
        row.y,
        row.w,
        ui::FAINT,
        "aspects  (none is neutral; the second costs 10)",
    );
    // Each box as wide as its word needs, the spare shared between them.
    let boxes = Rect::new(row.x, row.y + line, row.w, row.h - line);
    let names: Vec<&str> = Element::ALL.iter().map(|e| e.name()).collect();
    let side = ui.ascent() + 4.0 * s;
    let needs: Vec<f32> = names
        .iter()
        .map(|n| side + 6.0 * s + ui.text_width(n))
        .collect();
    let spare = ((boxes.w - needs.iter().sum::<f32>()) / (names.len() - 1) as f32).max(0.0);
    let mut x = boxes.x;
    let cells: Vec<Rect> = needs
        .iter()
        .map(|w| {
            let r = Rect::new(x.round(), boxes.y, w.ceil(), boxes.h);
            x += w + spare;
            r
        })
        .collect();
    for (e, r) in Element::ALL.iter().zip(cells) {
        let mut on = b.aspects.contains(*e);
        if ui.checkbox(
            Id::of("build.aspect", names[*e as usize]),
            r,
            names[*e as usize],
            &mut on,
        ) {
            let bit = Aspects::one(*e).0;
            b.aspects = Aspects(if on {
                b.aspects.0 | bit
            } else {
                b.aspects.0 & !bit
            });
        }
    }
}

/// The creation screen's right column (BODIES.md 6.7): the element wheel, and beside
/// it what the hands bring and where the spells are.
pub(super) fn creation_column<C: Canvas>(
    ui: &mut Ui<'_, C>,
    area: Rect,
    pack: &ContentPack,
    b: &mut Build,
) {
    let s = ui.scale;
    let gap = 6.0 * s;
    let line = ui.line();
    // The wheel takes a square as tall as the column, on the left, a little under the
    // mode's row; the words the rest.
    let side = (area.h - gap).min(area.w * 0.62).max(0.0);
    let wheel = Rect::new(area.x, area.y + gap, side.round(), side.round());
    element_wheel(ui, wheel, pack, b);
    let words = Rect::new(
        wheel.x + wheel.w + 2.0 * gap,
        area.y,
        (area.w - wheel.w - 2.0 * gap).max(0.0),
        area.h,
    );
    ui.label(words.x, words.y, words.w, ui::FAINT, "hands and body");
    let hands = match b.guard {
        Some(g) => format!(
            "{}, {} and {}",
            name_of(pack, b.primary),
            name_of(pack, b.secondary),
            name_of(pack, g)
        ),
        None => format!(
            "{} and {}",
            name_of(pack, b.primary),
            name_of(pack, b.secondary)
        ),
    };
    let skill = b
        .body_skill(pack)
        .map(|i| name_of(pack, i))
        .unwrap_or_default();
    let group = b.group(pack);
    let fights = match group {
        gm_core::build::Group::Melee => "fists until a weapon is in hand",
        gm_core::build::Group::Magic => {
            "a weak bolt of your element until a staff or a wand is in hand, which casts it harder"
        }
        gm_core::build::Group::Ranged => {
            "the knife until a bow or a gun is in hand, and again when the gun is empty"
        }
    };
    let text = format!(
        "You fight {}: {fights}. Empty-handed: {hands}. A weapon in the right hand brings \
         its blow and its second move; a shield or a focus in the left brings the guard.\n\n\
         Body skill: {skill}, free, always on the first key.\n\nSpells come with the weapons \
         that carry them: the element picked here is what a staff casts, and what you resist.",
        group.name()
    );
    let r = Rect::new(
        words.x,
        words.y + line + gap,
        words.w,
        (words.h - line - gap).max(0.0),
    );
    ui.paragraph(r, ui::TEXT, &text);
}

/// The six elements on a wheel (BODIES.md 6.7): a picture each, the one or two picked
/// lit, what the picks come to in the middle; the pointer on one reads what it does,
/// what it allows and what it is strong and weak against. A click takes an element or
/// lets it go; a third is refused in words. None is neutral.
pub(super) fn element_wheel<C: Canvas>(
    ui: &mut Ui<'_, C>,
    area: Rect,
    pack: &ContentPack,
    b: &mut Build,
) {
    let s = ui.scale;
    let line = ui.line();
    // A cell is a picture and its word; the ring's radius leaves the cells inside the
    // square with a little air.
    let cell = (area.w.min(area.h) * 0.23).max(24.0 * s).round();
    let cell_h = cell + line;
    let radius = ((area.w.min(area.h) - cell_h) * 0.5 - 2.0 * s).max(0.0);
    let (cx, cy) = (
        area.x + area.w * 0.5,
        area.y + (area.h - line) * 0.5 + line * 0.5,
    );
    let picked = b.aspects;
    let full = picked.count() >= 2;
    for (i, e) in Element::ALL.iter().enumerate() {
        let angle = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::FRAC_PI_3;
        let x = (cx + radius * angle.cos() - cell * 0.5).round();
        let y = (cy + radius * angle.sin() - cell_h * 0.5).round();
        let r = Rect::new(x, y, cell, cell_h);
        let on = picked.contains(*e);
        let off = (!on && full).then_some("two at most: let one go first");
        let name = crate::front::capitalised(e.name());
        let icon = format!("elem_{}", e.name());
        let tip = || element_words(pack, *e);
        if ui.picture_box(
            Id::of("build.element", &name),
            r,
            &icon,
            &name,
            on,
            off,
            &tip,
        ) {
            let bit = Aspects::one(*e).0;
            b.aspects = Aspects(if on {
                b.aspects.0 & !bit
            } else {
                b.aspects.0 | bit
            });
        }
    }
    // The middle: what is picked, and what it costs.
    let mut names: Vec<String> = b
        .aspects
        .iter()
        .map(|e| crate::front::capitalised(e.name()))
        .collect();
    // (Short words: the middle is a cell and a half wide.)
    let (head, under, ink) = match names.len() {
        0 => ("neutral".to_string(), "none picked", ui::FAINT),
        1 => (names.remove(0), "free", ui::FOCUS),
        _ => (names.join(" + "), "+10 points", ui::FOCUS),
    };
    let room = (2.0 * radius - cell).max(cell);
    let head = ui.fit_text(room, &head);
    let hw = ui.text_width(&head);
    ui.label((cx - hw * 0.5).round(), cy - line, hw + s, ink, &head);
    let under = ui.fit_text(room, under);
    let uw = ui.text_width(&under);
    ui.label(
        (cx - uw * 0.5).round(),
        cy + 2.0 * s,
        uw + s,
        ui::FAINT,
        &under,
    );
}
