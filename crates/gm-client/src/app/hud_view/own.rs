use super::*;

/// The own plate's width in dots: the padding, the portrait, a gap, a bar's label, its
/// track and its numbers, the padding. What stands in the top middle keeps right of it.
pub(super) const OWN_PLATE_DOTS: f32 = 5.0 + 48.0 + 6.0 + 17.0 + 80.0 + 40.0 + 5.0;

/// The own body, top left (LOOK.md 3.1): a portrait in its frame, the name, the three
/// bars; without a skin, the bars alone as before, bottom left. Returns where the
/// squad's lines begin under it.
#[allow(clippy::too_many_arguments)]
pub(super) fn hud_own(
    hud: &mut Hud,
    o: &Online,
    c: &ClientState,
    s: f32,
    cap: f32,
    line: f32,
    skinned: bool,
    manifest: Option<&gm_model::manifest::Manifest>,
    own_name: &str,
) -> f32 {
    let (_, h) = hud.size;
    let max_health = c.sheet.derived.health.max(1) as f32;
    let mut rows: Vec<(&str, f32, f32, [f32; 4])> = vec![
        ("HP", c.own_health.max(0) as f32, max_health, ui::HEALTH),
        (
            "ST",
            c.mover.stamina,
            c.sheet.derived.stamina.max(1.0),
            ui::STAMINA,
        ),
    ];
    // MP shows from the second move on: the first thing that spends it (SKILLS.md 5).
    if o.worn.locked & gm_core::build::locked::SECOND == 0 {
        rows.push((
            "MP",
            c.mover.focus,
            c.sheet.derived.focus.max(1.0),
            ui::MANA,
        ));
    }
    let mut y = if skinned {
        16.0
    } else {
        h - 16.0 - line * rows.len() as f32
    };
    if c.mover.commanding(c.tick) {
        let at = if skinned {
            h - 16.0 - 60.0 * s
        } else {
            y - line
        };
        hud.label(16.0, at, s, hud::YELLOW, "command stance");
    }
    if !skinned {
        for (name, have, max, colour) in rows {
            hud.label(16.0, y, s, hud::WHITE, name);
            let x = 16.0 + hud.width(s, "HP ") + 4.0 * s;
            hud.bar(x, y + s, 180.0, cap * s - 2.0 * s, have / max, colour);
            hud.label(
                x + 188.0,
                y,
                s,
                hud::DIM,
                &format!("{:.0}/{:.0}", have, max),
            );
            y += line;
        }
        return 16.0;
    }
    // One plate holds it all (LOOK.md 3.1): the portrait, the name, and each bar with its
    // label before it and its numbers after it, never on the fill.
    let side = 48.0 * s;
    let pad = 5.0 * s;
    let (label_w, track_w, count_w) = (17.0 * s, 80.0 * s, 40.0 * s);
    let name_face = if hud.has_face(hud::FaceId::Head) {
        hud::FaceId::Head
    } else {
        hud.words()
    };
    let small = hud.small();
    let (name_line, _) = hud.metrics(name_face);
    let (_, small_cap) = hud.metrics(small);
    let row = 13.0 * s;
    let inner_h = side.max(name_line * s + 2.0 * s + row * rows.len() as f32);
    let plate_w = OWN_PLATE_DOTS * s;
    hud.frame(
        16.0,
        y,
        plate_w,
        inner_h + 2.0 * pad,
        "plate",
        s,
        hud::PLAIN,
    );
    y += pad;
    // The face of the look the own body is drawn in (CONTENT.md 5.3).
    let portrait = manifest.and_then(|m| portrait_key(m, o.pack.as_ref(), &c.sheet.build));
    hud.frame(16.0 + pad, y, side, side, "portrait_frame", s, hud::PLAIN);
    if let Some(key) = portrait {
        hud.icon(
            16.0 + pad + 3.0 * s,
            y + 3.0 * s,
            side - 6.0 * s,
            key,
            hud::PLAIN,
        );
    }
    let x = 16.0 + pad + side + 6.0 * s;
    // The name the zone announced the own body by, else what the command line said.
    let name = o
        .names
        .get(&c.my_id)
        .map(|n| n.0.as_str())
        .filter(|n| !n.is_empty())
        .unwrap_or(own_name);
    let name = fit_in(hud, name_face, s, name, label_w + track_w + count_w);
    hud.text_in(name_face, x, y, s, hud::WHITE, &name);
    let mut by = y + name_line * s + 2.0 * s;
    let bh = 9.0 * s;
    for (label, have, max, colour) in rows {
        let ty = (by + (row - small_cap * s) * 0.5).round();
        hud.text_in(small, x, ty, s, hud::DIM, label);
        let (tx, track_y) = (x + label_w, (by + (row - bh) * 0.5).round());
        hud.frame(tx, track_y, track_w, bh, "bar_track", s, hud::PLAIN);
        let fill_w = ((track_w - 2.0 * s) * (have / max).clamp(0.0, 1.0)).round();
        if fill_w > 0.0 {
            hud.image(
                tx + s,
                track_y + s,
                fill_w,
                bh - 2.0 * s,
                "bar_fill",
                colour,
            );
            hud.rect(tx + s, track_y + s, fill_w, 2.0 * s, ui::SHINE);
        }
        let text = format!("{:.0} / {:.0}", have, max);
        let tw = hud.width_in(small, s, &text);
        hud.text_in(small, tx + track_w + count_w - tw, ty, s, hud::WHITE, &text);
        by += row;
    }
    16.0 + inner_h + 2.0 * pad + 4.0 * s
}

/// The statuses (LOOK.md 3.3), above the hotbar: an icon or the status's name, a ring
/// of the time left as a wedge, the stacks.
pub(super) fn hud_statuses(
    hud: &mut Hud,
    c: &ClientState,
    manifest: Option<&gm_model::manifest::Manifest>,
    s: f32,
    cap: f32,
    x0: f32,
    sy: f32,
) {
    let now = c.tick;
    let mut sx = x0;
    for slot in c.mover.statuses.active() {
        let Some(status) = slot.status else { continue };
        let left = gm_core::sim::tick_delta(slot.until, now).max(0) as f32;
        let side = 24.0 * s;
        let harmful = !status.is_boon();
        hud.rect(
            sx,
            sy,
            side,
            side,
            if harmful {
                [0.35, 0.08, 0.06, 0.85]
            } else {
                [0.08, 0.3, 0.1, 0.85]
            },
        );
        let icon = manifest.and_then(|m| m.status_icon(status.name()).map(str::to_string));
        let drawn = icon
            .as_deref()
            .is_some_and(|k| hud.icon(sx + 2.0 * s, sy + 2.0 * s, side - 4.0 * s, k, hud::PLAIN));
        if !drawn {
            let short = fit(hud, s, status.name(), side - 4.0 * s);
            hud.print(sx + 2.0 * s, sy + 2.0 * s, s, hud::WHITE, &short);
        }
        // The time left, as a sweep that empties: a status of 5 s is nearly whole at 4.
        let frac = (left / 320.0).clamp(0.0, 1.0);
        hud.wedge(
            Vec2::new(sx + side * 0.5, sy + side * 0.5),
            side * 0.6,
            frac,
            1.0,
            [0.0, 0.0, 0.0, 0.5],
        );
        if slot.stacks > 1 {
            let t = slot.stacks.to_string();
            let tw = hud.width(s, &t);
            hud.print(
                sx + side - tw - s,
                sy + side - cap * s - s,
                s,
                hud::YELLOW,
                &t,
            );
        }
        sx += side + 3.0 * s;
    }
}

/// The squad, top left under the own body: slot, name, role, order, and its health.
/// Returns where the next line goes.
pub(super) fn hud_squad(
    hud: &mut Hud,
    o: &Online,
    squad_view: &[(Option<u16>, bool)],
    s: f32,
    line: f32,
    mut y: f32,
) -> f32 {
    for (i, m) in o.squad.iter().enumerate() {
        let (health, alive) = squad_view.get(i).copied().unwrap_or((None, false));
        let colour = if alive { hud::WHITE } else { hud::RED };
        let text = format!(
            "{} {}  {}  {}",
            i + 1,
            m.name,
            role_name(m.role),
            if alive { order_name(&m.order) } else { "down" }
        );
        hud.label(16.0, y, s, colour, &text);
        y += line;
        let frac = health.map_or(0.0, |v| v as f32 / m.max_health.max(1) as f32);
        hud.bar(16.0, y - 2.0 * s, 150.0, 3.0 * s, frac, hud::GREEN);
        y += 6.0 * s;
    }
    y
}

/// The party, under the squad (PARTY.md 8.2, LOOK.md 3.1): each member's health when
/// the wire carries it (its body is here, in sight, and of the party in this fight), its
/// name alone when its body is here and the wire does not, `away` when it is not here;
/// with a skin, each in a small frame with a bar.
pub(super) fn hud_party(
    hud: &mut Hud,
    party: &[(String, Option<Option<u16>>)],
    s: f32,
    line: f32,
    skinned: bool,
    mut y: f32,
) {
    for (name, here) in party {
        let (text, colour) = match here {
            Some(Some(0)) => (format!("{name}  down"), hud::RED),
            Some(Some(health)) => (format!("{name}  {health}"), hud::WHITE),
            Some(None) => (name.clone(), hud::WHITE),
            None => (format!("{name}  away"), hud::DIM),
        };
        if skinned {
            let fw = 150.0 * s;
            let fh = 22.0 * s;
            hud.frame(16.0, y, fw, fh, "plate", s, hud::PLAIN);
            if let Some(Some(health)) = here {
                let max = 400.0f32;
                let frac = (*health as f32 / max).clamp(0.0, 1.0);
                hud.image(
                    16.0 + 3.0 * s,
                    y + fh - 7.0 * s,
                    (fw - 6.0 * s) * frac,
                    4.0 * s,
                    "bar_fill",
                    hud::GREEN,
                );
            }
            hud.print(16.0 + 4.0 * s, y + 3.0 * s, s, colour, &text);
            y += fh + 3.0 * s;
        } else {
            hud.label(16.0, y, s, colour, &text);
            y += line;
        }
    }
}
