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

/// The side of a status's indicator on the plate, what stands between two of them, and
/// between two rows, in dots.
const INDICATOR: f32 = 18.0;
const INDICATOR_GAP: (f32, f32) = (3.0, 2.0);

/// The indicators of the statuses on the one fought (LOOK.md 3.4), one after another from
/// the words' left edge under `y` and on in a next row where the plate ends, and how high
/// they are together. A row with a time in it is a line of small print higher, and each of
/// its places with it: the seconds stand under their indicator.
fn indicators<C: ui::Canvas>(
    ui: &Ui<'_, C>,
    t: &TargetFacts,
    (left, right): (f32, f32),
    y: f32,
) -> (Vec<Rect>, f32) {
    let s = ui.scale;
    let (side, pitch) = (INDICATOR * s, (INDICATOR + INDICATOR_GAP.0) * s);
    let a_row = (((right - left - side) / pitch).floor().max(0.0)) as usize + 1;
    let mut out = Vec::with_capacity(t.statuses.len());
    let mut top = y;
    for row in t.statuses.chunks(a_row) {
        let timed = row.iter().any(|status| status.left.is_some());
        let h = side + if timed { ui.line_of(Style::Small) } else { 0.0 };
        out.extend((0..row.len()).map(|n| {
            let x = left + n as f32 * pitch;
            Rect::new(x.round(), top.round(), side, h)
        }));
        top += h + INDICATOR_GAP.1 * s;
    }
    (out, top - y)
}

/// The statuses on the one fought: a picture each (its own red or green rim says whether it
/// harms), the seconds left under it where they are known; what it is and does is a tip's,
/// under a pointer that rests on it. Returns how high they are.
fn target_statuses<C: ui::Canvas>(
    ui: &mut Ui<'_, C>,
    t: &TargetFacts,
    words: (f32, f32),
    y: f32,
) -> f32 {
    let (places, h) = indicators(ui, t, words, y);
    for (status, place) in t.statuses.iter().zip(places) {
        let r = Rect::new(place.x, place.y, place.w, place.w);
        ui.icon(r, status.icon.as_deref(), "skill", ui::IconState::Ready);
        if let Some(left) = status.left {
            let secs = left.to_string();
            let x = r.x + (r.w - ui.measure(Style::Small, &secs)) * 0.5;
            let under = r.y + r.h + ui.scale;
            ui.text(Style::Small, Ink::Bone, x.round(), under, &secs);
        }
        let id = Id::of("hud.target.status", status.key);
        saw(ui, id.clone(), &status.name, r);
        // (Under the row's seconds: it covers no other's.)
        ui.tip_on(&id, place, ui::Side::Below, || status.tip());
    }
    h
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
    h += indicators(ui, t, (left, right), 0.0).1;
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
/// what it shrugs off, as pictures; of anybody else what it is, in words. Under that,
/// friend or foe, every status on it as a small indicator.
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
            &[("n", (have.round() as i64).into()), ("max", max.into())],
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
        let part = have / max.max(1) as f32;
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
    for line in target_lines(ui, t, (x, right)) {
        ui.text(Style::Small, Ink::Dim, x, y, &line);
        y += ui.line_of(Style::Small);
    }
    y += target_statuses(ui, t, (x, right), y);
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
