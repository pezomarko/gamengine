use super::*;

/// The creature being fought, top middle; messages under it.
pub(super) fn hud_target_and_messages(
    hud: &mut Hud,
    o: &Online,
    target: Option<&(String, u16, u16)>,
    s: f32,
    line: f32,
    w: f32,
) {
    let mut y = 16.0;
    if let Some(next) = next_step(o) {
        let shown = fit(hud, s, &next, w - 40.0);
        let tw = hud.width(s, &shown);
        hud.label((w - tw) * 0.5, y, s, [0.92, 0.92, 0.88, 0.7], &shown);
        y += line;
    }
    if let Some((name, health, max)) = target {
        let tw = hud.width(s, name);
        hud.label((w - tw) * 0.5, y, s, hud::WHITE, name);
        y += line;
        let bw = (w * 0.34).min(520.0);
        hud.bar(
            (w - bw) * 0.5,
            y,
            bw,
            5.0 * s,
            *health as f32 / (*max).max(1) as f32,
            hud::RED,
        );
        let count = format!("{health}/{max}");
        let small = (s * 0.5).max(1.0);
        hud.print(
            (w - hud.width(small, &count)) * 0.5,
            y + 0.75 * s,
            small,
            hud::WHITE,
            &count,
        );
        y += 5.0 * s + 10.0;
    }
    for (at, text, colour) in &o.messages {
        if at.elapsed().as_secs_f32() > MESSAGE_SECS {
            continue;
        }
        // A long line is cut to the screen: the log has the whole of it.
        let shown = fit(hud, s, text, w - 40.0);
        let tw = hud.width(s, &shown);
        hud.label((w - tw) * 0.5, y, s, *colour, &shown);
        y += line;
    }
}
