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

/// The one fought, top middle (LOOK.md 3.4): its face (a wide frame), its name, its
/// health as numbers beside the name and a bar under it, its elements by picture and
/// name, what it is weak to and (a wide frame) what it shrugs off, as pictures.
pub(super) fn hud_target<C: HudCanvas>(ui: &mut Ui<'_, C>, t: &TargetFacts, layout: &HudPlaces) {
    let s = ui.scale;
    let matchup = !t.elements.is_empty();
    let face = !layout.narrow && t.portrait.is_some();
    let inner_h: f32 =
        16.0 + if t.health.is_some() { 11.0 } else { 0.0 } + if matchup { 18.0 } else { 0.0 };
    let h = (inner_h.max(if face { 36.0 } else { 0.0 }) + 10.0) * s;
    let plate = Rect::new(layout.target.x, layout.target.y, layout.target.w, h);
    ui.plate(plate);
    let mut x = plate.x + 5.0 * s;
    if face {
        let side = 36.0 * s;
        portrait(
            ui,
            Rect::new(x, plate.y + 5.0 * s, side, side),
            t.portrait.as_deref(),
            t.foe,
        );
        x += side + 6.0 * s;
    }
    let right = plate.x + plate.w - 7.0 * s;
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
    let style = [Style::Head, Style::Text, Style::Small]
        .into_iter()
        .find(|style| ui.measure(*style, &t.name) <= right - x - nw)
        .unwrap_or(Style::Small);
    text_mid(ui, style, Ink::Bone, x, (y, 16.0 * s), &t.name);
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
            ui::HEALTH,
            None,
        );
        y += 11.0 * s;
    }
    if matchup {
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
