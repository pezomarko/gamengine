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
    let (kit, read, read_lines) = editor_columns(ui, area, pack, b);
    let (over, why) = kit_columns(ui, kit, pack, b);
    read_ability(ui, read, read_lines, pack, rate, over, why);
}

/// The top row (a body's control style, or the presets) and the body's column. Returns where
/// the kit's lists go, and where the lines to read in do and how many there are.
fn editor_columns<C: Canvas>(
    ui: &mut Ui<'_, C>,
    area: Rect,
    pack: &ContentPack,
    b: &mut Build,
) -> (Rect, Rect, usize) {
    let s = ui.scale;
    let gap = 5.0 * s;
    let (h, line) = (ui.button_height(), ui.line());
    let fh = ui.field_height();
    let mut col = Column::new(area, gap);
    if let Some(body) = b.body_def(pack) {
        // A body is for keeps (BODIES.md 3.5): the row says it, with its skill, and offers
        // the control style the character plays (MODES.md 2). The row is a field's height:
        // the label over its three buttons.
        let row = col.take(fh);
        let skill = name_of(pack, body.skill);
        let said = say(
            W::UiGmWho,
            &[
                ("body", (&body.name).into()),
                ("ability", skill.as_str().into()),
            ],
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
            w(W::UiMeStyle),
            &MODES.map(|m| gm_words::find("style", m.name(), "name").unwrap_or("")),
            &mut mode,
        ) {
            b.mode = MODES[mode];
        }
    } else {
        // A preset to start from: a row of them, the one the draft is lit, "custom" when
        // it is none; a word before them where the row is wide.
        let names: Vec<&str> = pack.builds.iter().map(|nb| nb.name.as_str()).collect();
        let preset = pack
            .builds
            .iter()
            .position(|nb| &nb.build == b)
            .unwrap_or(names.len());
        let mut keys = names.clone();
        keys.push("custom");
        let mut options: Vec<&str> = names
            .iter()
            .map(|key| gm_words::find("companion", key, "name").unwrap_or(key))
            .collect();
        options.push(w(W::UiGmCustom));
        let start = w(W::UiGmStartFrom);
        let row = col.take(h);
        let buttons = if area.w >= PRESET_LABEL_AT * s {
            let label_w = ui.text_width(start) + 2.0 * gap;
            ui.label(
                row.x,
                row.y + (row.h - line) * 0.5,
                label_w,
                ui::FAINT,
                start,
            );
            Rect::new(row.x + label_w, row.y, row.w - label_w, row.h)
        } else {
            row
        };
        for (i, r) in ui.buttons(buttons, &options).into_iter().enumerate() {
            if ui.button(Id::of("build.preset", keys[i]), r, options[i])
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
    body_column(ui, body, pack, b);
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
            let name = crate::words::ability_name(&def.key, &def.ability.name);
            let rules = crate::describe::rules_line(def, rate);
            let text = match &why {
                Some(why) => format!("{name}: {why} {rules}"),
                None => format!("{name}: {rules}"),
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
        None => ui.label(read.x, read.y, read.w, ui::FAINT, w(W::UiGmPick)),
    }
}

/// The hitbox's kind (a preset's own; a body has its body's, BODIES.md 3.2), the elements,
/// and the attributes: a name, `-`, the value, `+`, and what the points buy, a row each
/// (MATRIX.md 6).
pub(super) fn body_column<C: Canvas>(
    ui: &mut Ui<'_, C>,
    area: Rect,
    pack: &ContentPack,
    b: &mut Build,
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
    if b.body.is_none() {
        let mut frame = FRAMES.iter().position(|f| *f == b.frame).unwrap_or(0);
        if ui.choice(
            id!("build.frame"),
            col.take(fh),
            w(W::UiGmTabBody),
            &FRAMES.map(crate::front::frame_name),
            &mut frame,
        ) {
            b.frame = FRAMES[frame];
        }
    }
    aspect_boxes(ui, col.take(fh), b);
    // The attributes (thirty points to spend above the floors, the body's or five each,
    // all on one if the player likes: no cap since 2026-10-19) under their budget.
    let spent = b.points_spent(pack);
    let head = col.take(line);
    // (A draft from elsewhere may be over the points: said so, in the warning's colour.)
    let (budget, ink) = match Attributes::FREE_POINTS.checked_sub(spent) {
        Some(0) => (
            say(W::BuildPointsDone, &[("n", Attributes::FREE_POINTS.into())]),
            ui::FOCUS,
        ),
        Some(left) => (count(P::BuildPointsLeft, left.into(), &[]), ui::FOCUS),
        None => {
            let over = spent - Attributes::FREE_POINTS;
            (
                count(P::SaidBuildPointsOverText, over.into(), &[]),
                ui::WARN,
            )
        }
    };
    ui.label(head.x, head.y, head.w, ink, &budget);
    const NAMES: [&str; 5] = ["STR", "AGI", "CON", "INT", "SPR"];
    let mut attrs = b.attributes.as_array();
    let d = b.derived_in(pack);
    // What each buys, as my character's window says it (`describe::build_rows`).
    let rows = crate::describe::build_rows(&d);
    let bought = |stat: W| {
        rows.iter()
            .find(|row| row.name == w(stat))
            .map_or_else(String::new, |row| format!("{} {}", row.name, row.value))
    };
    let buys = [
        W::StatWeaponDamageName,
        W::StatSpeedName,
        W::StatHealthName,
        W::StatSpellDamageName,
        W::StatSpellDefenceName,
    ]
    .map(bought);
    // A row a line and a little, less the little where the column is short (the game
    // master's page has a row of tabs over the editor).
    let short = col.rest().h - 4.0 * ATTR_GAP * s;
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
            (attrs[i] <= floors[i]).then_some(w(W::UiGmLeast)),
        ) {
            attrs[i] -= 1;
        }
        let no_plus = if attrs[i] >= Attributes::MAX {
            Some(w(W::UiGmMost))
        } else if spent >= Attributes::FREE_POINTS {
            Some(w(W::BuildNoPoints))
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
            let base = u32::from(floors[i]);
            say(
                W::UiGmBase,
                &[("n", base.into()), ("text", (&buys[i]).into())],
            )
        } else {
            buys[i].clone()
        };
        ui.label(words_x, text_y, row.x + row.w - words_x, ui::FAINT, &words);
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

/// The six aspects as check boxes in a row (the K page and the game master's): one or
/// two of six, the second at a cost.
pub(super) fn aspect_boxes<C: Canvas>(ui: &mut Ui<'_, C>, row: Rect, b: &mut Build) {
    let s = ui.scale;
    let line = ui.line();
    ui.label(row.x, row.y, row.w, ui::FAINT, w(W::UiGmElements));
    // Each box as wide as its word needs, the spare shared between them.
    let boxes = Rect::new(row.x, row.y + line, row.w, row.h - line);
    let names: Vec<&str> = Element::ALL
        .iter()
        .map(|e| gm_words::find("element", e.name(), "name").unwrap_or(""))
        .collect();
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
            Id::of("build.aspect", e.name()),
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
