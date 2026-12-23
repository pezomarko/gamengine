use super::*;

/// What the page asked for in a frame.
#[derive(Clone, Debug, PartialEq)]
pub enum CharacterAction {
    None,
    Close,
}

/// What the page is shown each frame.
pub struct CharacterView<'a> {
    pub pack: &'a ContentPack,
    /// The build worn now.
    pub own: &'a Build,
    /// What the hands bring now (GEAR.md 2).
    pub worn: &'a Worn,
    /// The zone's tick rate: the abilities' ticks read in seconds.
    pub rate: TickRate,
}

/// The character's page: the build as it is (MATRIX.md 20: set at creation, never
/// edited in play), the sheet it comes to, and what the hands bring.
#[derive(Default)]
pub struct CharacterPage;

impl CharacterPage {
    /// The name a UI script waits for (CLIENT.md 9).
    pub fn name(&self) -> &'static str {
        "character"
    }

    pub fn frame<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        v: &CharacterView<'_>,
    ) -> CharacterAction {
        if ui.key(Key::Escape) {
            return CharacterAction::Close;
        }
        let s = ui.scale;
        let gap = 5.0 * s;
        let h = ui.button_height();
        let line = ui.line();
        let w = panel_width(ui);
        let want = sheet_height(ui) + gap + h;
        let most = ui::PANEL_HIGH * s - ui.panel_height(0.0, true);
        let inner = want.min(most);
        let panel = Rect::centred(ui.size(), w, ui.panel_height(inner, true));
        let inner = ui.panel(panel, "character");
        let rest = Rect::new(inner.x, inner.y, inner.w, inner.h - gap - h);
        let body = Rect::new(rest.x, rest.y, BODY_WIDE * s, rest.h);
        let hands = Rect::new(
            rest.x + body.w + 2.0 * gap,
            rest.y,
            rest.w - body.w - 2.0 * gap,
            rest.h,
        );
        sheet_column(ui, body, v.pack, v.own);
        hands_column(ui, hands, v.pack, v.own, v.worn, v.rate);
        let row = Rect::new(rest.x, rest.y + rest.h + gap, rest.w, h);
        let (_, words) = verdict(v.pack, v.own);
        ui.label(
            row.x + row.w * 0.42,
            row.y + (row.h - line) * 0.5,
            row.w * 0.58,
            ui::FAINT,
            &words,
        );
        let buttons = ui.buttons(Rect::new(row.x, row.y, row.w * 0.4, row.h), &["Close"]);
        if ui.button(id!("sheet.close"), buttons[0], "Close") {
            return CharacterAction::Close;
        }
        CharacterAction::None
    }
}

/// The character sheet's rows (EQUIPMENT.md 4.6): the five attributes, then everything
/// the body comes to with its gear on (MATRIX.md 6 and 23), name and value. `d` is the
/// sheet as the zone computed it, the worn pieces in it.
pub fn stat_rows(b: &Build, d: &gm_core::matrix::Derived) -> Vec<(String, String)> {
    const NAMES: [&str; 5] = ["STR", "AGI", "CON", "INT", "SPR"];
    let attrs = b.attributes.as_array();
    let mut rows: Vec<(String, String)> = NAMES
        .iter()
        .zip(attrs)
        .map(|(n, v)| (n.to_string(), v.to_string()))
        .collect();
    let pct = |v: f32| format!("{:.0}%", v * 100.0);
    rows.extend(
        [
            ("HP", d.health.to_string()),
            ("ST", format!("{:.0}  +{:.1}/s", d.stamina, d.stamina_regen)),
            ("MP", format!("{:.0}", d.focus)),
            ("rest HP", format!("+{:.1}/s", d.rest_health)),
            ("rest ST", format!("+{:.1}/s", d.rest_stamina)),
            ("rest MP", format!("+{:.1}/s", d.rest_focus)),
            ("DEF", pct(d.armour)),
            ("ward", pct(d.ward)),
            ("evasion", pct(d.evasion)),
            ("blows", format!("x{:.2}", d.physical_mult)),
            ("spells", format!("x{:.2}", d.elemental_mult)),
            ("speed", format!("{:.0} u/s", d.max_speed)),
            ("stagger at", format!("{:.0}", d.stagger_threshold)),
            ("knockback in", format!("x{:.2}", d.knockback_taken)),
            ("knockback out", format!("x{:.2}", d.knockback_dealt)),
            ("status time", format!("x{:.2}", d.status_duration)),
        ]
        .into_iter()
        .map(|(n, v)| (n.to_string(), v)),
    );
    rows
}

/// What the sheet's column takes: the body's line, the elements' line, the attributes'
/// header and five rows.
pub(super) fn sheet_height<C: Canvas>(ui: &Ui<'_, C>) -> f32 {
    let s = ui.scale;
    let gap = 5.0 * s;
    let line = ui.line();
    3.0 * (line + gap) + 5.0 * (line + ATTR_ROW_EXTRA * s) + 4.0 * ATTR_GAP * s
}

/// The build, read: who the body is, its mode, its elements, and the five attributes
/// with their floors and what they buy (MATRIX.md 6).
pub(super) fn sheet_column<C: Canvas>(
    ui: &mut Ui<'_, C>,
    area: Rect,
    pack: &ContentPack,
    b: &Build,
) {
    let s = ui.scale;
    let gap = 5.0 * s;
    let line = ui.line();
    let mut col = Column::new(area, gap);
    let who = match b.body_def(pack) {
        Some(body) => format!(
            "{}  |  {}  |  {}  |  {} mode",
            body.name,
            crate::front::frame_name(body.frame),
            b.group(pack).name(),
            b.mode.name()
        ),
        None => format!(
            "{}  |  {}  |  {} mode",
            crate::front::frame_name(b.frame),
            b.group(pack).name(),
            b.mode.name()
        ),
    };
    let r = col.take(line);
    ui.label(r.x, r.y, r.w, ui::TEXT, &who);
    let elements: Vec<&str> = Element::ALL
        .iter()
        .filter(|e| b.aspects.contains(**e))
        .map(|e| e.name())
        .collect();
    let elements = if elements.is_empty() {
        "no element".to_string()
    } else {
        elements.join(" + ")
    };
    let r = col.take(line);
    ui.label(r.x, r.y, r.w, ui::FAINT, &elements);
    let spent = b.points_spent(pack);
    let r = col.take(line);
    ui.label(
        r.x,
        r.y,
        r.w,
        ui::FOCUS,
        &format!("attributes   {spent} of {} points", Attributes::FREE_POINTS),
    );
    const NAMES: [&str; 5] = ["STR", "AGI", "CON", "INT", "SPR"];
    let attrs = b.attributes.as_array();
    let floors = b.floors(pack).as_array();
    let d = b.derived_in(pack);
    let buys = [
        format!("blows x{:.2}", d.physical_mult),
        format!("speed {:.0} u/s", d.max_speed),
        format!("health {}", d.health),
        format!("spells x{:.2}", d.elemental_mult),
        format!("ward {:.0}%", d.ward * 100.0),
    ];
    let row_h = line + ATTR_ROW_EXTRA * s;
    let (name_w, value_w) = (34.0 * s, 26.0 * s);
    let rows = col.take(5.0 * row_h + 4.0 * ATTR_GAP * s);
    for i in 0..5 {
        let y = rows.y + i as f32 * (row_h + ATTR_GAP * s) + (row_h - line) * 0.5;
        ui.label(rows.x, y, name_w, ui::TEXT, NAMES[i]);
        ui.label(rows.x + name_w, y, value_w, ui::TEXT, &attrs[i].to_string());
        let words_x = rows.x + name_w + value_w + 2.0 * gap;
        let words = if b.body.is_some() && rows.w >= 260.0 * s {
            format!("floor {}   {}", floors[i], buys[i])
        } else {
            buys[i].clone()
        };
        ui.label(words_x, y, rows.x + rows.w - words_x, ui::FAINT, &words);
    }
}

/// What the hands bring and what the body does (GEAR.md 2, BODIES.md 3.4): the kit as
/// it plays now, a line a slot, where each comes from and when it is back.
pub(super) fn hands_column<C: Canvas>(
    ui: &mut Ui<'_, C>,
    area: Rect,
    pack: &ContentPack,
    b: &Build,
    worn: &Worn,
    rate: TickRate,
) {
    let gap = 5.0 * ui.scale;
    let line = ui.line();
    ui.label(area.x, area.y, area.w, ui::FAINT, "in hand and in the body");
    let mut y = area.y + line + gap;
    for (i, slot) in b.kit_slots_in(worn, pack) {
        let Some(def) = pack.abilities.get(i as usize) else {
            continue;
        };
        if y + line > area.y + area.h {
            break;
        }
        let from = match slot {
            Slot::Primary if worn.primary.is_some() => "the weapon",
            Slot::Primary => "empty hands",
            Slot::Secondary if worn.secondary.is_some() => "the hands' second move",
            Slot::Secondary => "the kick",
            Slot::Guard if worn.guard.is_some() => "the off hand",
            Slot::Guard => "the empty off hand",
            Slot::Active if b.body_skill(pack) == Some(i) => "the body",
            Slot::Active if worn.spell == Some(i) => "the weapon's spell",
            Slot::Active => "the build",
            Slot::Extra => continue,
        };
        let back = if def.ability.cooldown.ticks > 0 {
            format!(", {}", secs(rate, def.ability.cooldown.ticks))
        } else {
            String::new()
        };
        let text = ui.fit_text(area.w, &format!("{from}: {}{back}", def.ability.name));
        ui.label(area.x, y, area.w, ui::TEXT, &text);
        y += line + gap;
    }
}
