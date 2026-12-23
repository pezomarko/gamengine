use super::*;

/// The hotbar's cells (LOOK.md 3.2): `n` squares of 40 dots, 3 apart, bottom centre, the
/// last `items` of them (the item cells) a wider gap after the abilities.
pub(crate) fn hotbar_rects(size: (f32, f32), s: f32, n: usize, items: usize) -> Vec<ui::Rect> {
    let side = 40.0 * s;
    let gap = 3.0 * s;
    let wide = 14.0 * s;
    let abilities = n.saturating_sub(items);
    let mut total = n as f32 * (side + gap) - gap;
    if abilities > 0 && items > 0 {
        total += wide;
    }
    let x0 = ((size.0 - total) * 0.5).round();
    let y0 = size.1 - 16.0 - side;
    (0..n)
        .map(|i| {
            let shift = if i >= abilities && abilities > 0 {
                wide
            } else {
                0.0
            };
            ui::Rect::new(x0 + i as f32 * (side + gap) + shift, y0, side, side)
        })
        .collect()
}

/// The controls a finger may land on (MODES.md 5.6): the menu top right; in the action
/// and gun modes the jump and the secondary bottom right, over the hotbar's line; and
/// the hotbar's cells while a kit is played; and `E` above them while something is in
/// reach to use (`use_in_reach`). Nothing without a finger seen.
pub(crate) fn touch_controls(
    size: (f32, f32),
    s: f32,
    online: Option<&Online>,
    rpg: bool,
    use_in_reach: bool,
) -> Vec<(TouchButton, ui::Rect)> {
    let (w, h) = size;
    let mut out = Vec::new();
    let menu = 36.0 * s;
    out.push((
        TouchButton::Menu,
        ui::Rect::new(w - 16.0 - menu, 16.0, menu, menu),
    ));
    out.push((
        TouchButton::Sit,
        ui::Rect::new(w - 16.0 - menu, 16.0 + menu + 12.0 * s, menu, menu),
    ));
    let side = 60.0 * s;
    let gap = 12.0 * s;
    let y = h - 16.0 - side;
    if rpg {
        out.push((
            TouchButton::Secondary,
            ui::Rect::new(w - 16.0 - side, y, side, side),
        ));
    } else {
        out.push((
            TouchButton::Jump,
            ui::Rect::new(w - 16.0 - side, y, side, side),
        ));
        out.push((
            TouchButton::Secondary,
            ui::Rect::new(w - 16.0 - side - gap - side, y, side, side),
        ));
    }
    if use_in_reach {
        out.push((
            TouchButton::Use,
            ui::Rect::new(w - 16.0 - side, y - gap - side, side, side),
        ));
    }
    if let Some(o) = online {
        let cells = hotbar(o);
        let items = cells.iter().filter(|c| c.count.is_some()).count();
        for (i, r) in hotbar_rects(size, s, cells.len(), items)
            .into_iter()
            .enumerate()
        {
            out.push((TouchButton::Hot(i as u8), r));
        }
    }
    out
}
