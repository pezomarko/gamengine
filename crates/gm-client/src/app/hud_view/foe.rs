use super::*;
use gm_core::matrix::Element;
use gm_words::{W, find, say, w};

/// An element's picture in the skin, and its name.
fn element_words(e: Element) -> (String, &'static str) {
    (
        format!("elem_{}", e.name()),
        find("element", e.name(), "name").unwrap_or(""),
    )
}

/// The side of the face on the plate of the one fought, in dots, and what it takes of the
/// plate's width with its margins.
const FACE: f32 = 36.0;

/// Whether the plate has the face (a wide frame), and where its words begin and end.
fn target_words(t: &TargetFacts, layout: &HudPlaces) -> (bool, f32, f32) {
    let (s, at) = (layout.scale, layout.target);
    let face = !layout.narrow && t.portrait.is_some();
    let left = at.x + if face { 5.0 + FACE + 6.0 } else { 7.0 } * s;
    (face, left, at.x + at.w - 7.0 * s)
}

/// What one that is no foe is, in lines of small print under its name.
fn target_lines<C: ui::Canvas>(
    ui: &Ui<'_, C>,
    t: &TargetFacts,
    (left, right): (f32, f32),
) -> Vec<String> {
    t.line.as_ref().map_or_else(Vec::new, |line| {
        ui::wrap_measured(line, right - left, |t| ui.measure(Style::Small, t))
    })
}

/// What ails a foe, in rows of small print under its health (LOOK.md 3.4; the owner,
/// 2026-12-26: "on or below or above his health bar, with duration and quick
/// description"): per status its name and the time left, then what it does, wrapped to
/// two rows at the most. Each row with how much of its beginning is the name and the time.
/// None under fingers, where the banner hangs under the plate.
fn harm_rows<C: ui::Canvas>(
    ui: &Ui<'_, C>,
    t: &TargetFacts,
    (left, right): (f32, f32),
) -> Vec<(String, usize)> {
    if ui.touch {
        return Vec::new();
    }
    let mut rows = Vec::new();
    for harm in &t.harms {
        let head = match &harm.left {
            Some(left) => format!("{} {left}", harm.name),
            None => harm.name.clone(),
        };
        let all = match harm.line.is_empty() {
            true => head.clone(),
            false => format!("{head}{}{}", w(W::RulesJoin), harm.line),
        };
        let wrapped = ui::wrap_measured(&all, right - left, |t| ui.measure(Style::Small, t));
        for (n, row) in wrapped.into_iter().take(2).enumerate() {
            // (A row that does not begin with the whole of them is all theirs.)
            let named = match (n, row.starts_with(&head)) {
                (0, true) => head.len(),
                (0, false) => row.len(),
                _ => 0,
            };
            rows.push((row, named));
        }
    }
    rows
}

/// The plate of the one fought this frame: as high as what is known of it.
pub(super) fn target_plate<C: ui::Canvas>(
    ui: &Ui<'_, C>,
    t: &TargetFacts,
    layout: &HudPlaces,
) -> Rect {
    let s = ui.scale;
    let (face, left, right) = target_words(t, layout);
    let mut h = 16.0 * s;
    if t.health.is_some() {
        h += 11.0 * s;
    }
    h += harm_rows(ui, t, (left, right)).len() as f32 * ui.line_of(Style::Small);
    h += target_lines(ui, t, (left, right)).len() as f32 * ui.line_of(Style::Small);
    if matchup(t) {
        h += 18.0 * s;
    }
    let h = h.max(if face { FACE * s } else { 0.0 }) + 10.0 * s;
    Rect::new(layout.target.x, layout.target.y, layout.target.w, h)
}

/// Whether the plate tells the elements: of a foe, whom one chooses the blow for.
fn matchup(t: &TargetFacts) -> bool {
    t.side == BodySide::Foe && !t.elements.is_empty()
}

/// The one fought or chosen, top middle (LOOK.md 3.4): its face (a wide frame) in a frame
/// of its side's colour, its name, its health as numbers beside the name and a bar under
/// it; of a foe its elements by picture and name, what it is weak to and (a wide frame)
/// what it shrugs off, as pictures; of anybody else what it is, in words.
/// `plate`: where (`target_plate`).
pub(super) fn hud_target<C: HudCanvas>(
    ui: &mut Ui<'_, C>,
    t: &TargetFacts,
    layout: &HudPlaces,
    plate: Rect,
) {
    let s = ui.scale;
    ui.plate(plate);
    let (face, x, right) = target_words(t, layout);
    if face {
        let at = Rect::new(plate.x + 5.0 * s, plate.y + 5.0 * s, FACE * s, FACE * s);
        portrait(ui, at, t.portrait.as_deref(), &t.name, t.side);
    }
    let mut y = plate.y + 5.0 * s;
    // The name, and the numbers after it on the plate: never on the fill.
    let numbers = t.health.map(|(have, max)| {
        say(
            W::UiHudTargetHealth,
            &[("n", have.into()), ("max", max.into())],
        )
    });
    let nw = numbers
        .as_ref()
        .map_or(0.0, |n| ui.measure(Style::Small, n) + 6.0 * s);
    let styles = [Style::Head, Style::Text, Style::Small];
    let (style, name) = name_in(ui, &styles, right - x - nw, &t.name);
    text_mid(ui, style, Ink::Bone, x, (y, 16.0 * s), &name);
    if let Some(numbers) = &numbers {
        let tw = ui.measure(Style::Small, numbers);
        text_mid(
            ui,
            Style::Small,
            Ink::Bone,
            right - tw,
            (y, 16.0 * s),
            numbers,
        );
    }
    y += 17.0 * s;
    if let Some((have, max)) = t.health {
        let part = have as f32 / max.max(1) as f32;
        ui.meter(
            Rect::new(x, y, right - x, 9.0 * s),
            "",
            part,
            "",
            t.side.health_ink(),
            None,
        );
        y += 11.0 * s;
    }
    // What ails it: the name and the time, and what it does dimmer. (Not in the ink of
    // harm: red is 3.8 to 1 on this plate over the brightest sky.)
    for (row, named) in harm_rows(ui, t, (x, right)) {
        let (head, rest) = row.split_at(named);
        let at = x + ui.text(Style::Small, Ink::Bone, x, y, head);
        ui.text(Style::Small, Ink::Dim, at, y, rest);
        y += ui.line_of(Style::Small);
    }
    for line in target_lines(ui, t, (x, right)) {
        ui.text(Style::Small, Ink::Dim, x, y, &line);
        y += ui.line_of(Style::Small);
    }
    if matchup(t) {
        target_matchup(ui, t, Rect::new(x, y, right - x, 16.0 * s), !layout.narrow);
    }
    saw(ui, Id::lit("hud.target"), &t.name, plate);
}

/// The row of elements: what it is, what hurts it more, what it shrugs off. What has no
/// room is left out whole (a picture is never cut).
fn target_matchup<C: ui::Canvas>(ui: &mut Ui<'_, C>, t: &TargetFacts, row: Rect, wide: bool) {
    let s = ui.scale;
    let icon = 16.0 * s;
    let right = row.x + row.w;
    let mut x = row.x;
    let picture = |ui: &mut Ui<'_, C>, x: f32, e: Element| {
        let (key, _) = element_words(e);
        ui.icon(
            Rect::new(x, row.y, icon, icon),
            Some(&key),
            "spell",
            ui::IconState::Ready,
        );
    };
    for e in &t.elements {
        picture(ui, x, *e);
        x += icon + 3.0 * s;
    }
    if let [only] = t.elements[..] {
        let name = element_words(only).1;
        if x + ui.measure(Style::Small, name) <= right {
            x += text_mid(ui, Style::Small, Ink::Dim, x, (row.y, row.h), name) + 5.0 * s;
        }
    }
    let groups = [
        (w(W::UiHudWeakTo), &t.weak, Ink::Bone, true),
        (w(W::UiHudShrugsOff), &t.shrugs, Ink::Dim, wide),
    ];
    for (words, elements, ink, shown) in groups {
        let need =
            ui.measure(Style::Small, words) + 4.0 * s + elements.len() as f32 * (icon + 2.0 * s);
        if !shown || elements.is_empty() || x + need > right {
            continue;
        }
        x += text_mid(ui, Style::Small, ink, x, (row.y, row.h), words) + 4.0 * s;
        for e in elements {
            picture(ui, x, *e);
            x += icon + 2.0 * s;
        }
        x += 4.0 * s;
    }
}
