use super::*;
use gm_words::{W, say, w};

/// A sign's words are read from this near: 20 m.
pub(crate) const SIGN_UNITS: f32 = 640.0;
/// The name over the practice ground's racks reads from across the ground (30 m), and stands
/// this high over them, in units.
const RACK_UNITS: f32 = 960.0;
const RACK_HIGH: f32 = 112.0;

/// Hurt: the frame's edge goes red for a moment (LOOK.md 13): three thin bands, the
/// widest a twenty-fifth of the frame's height, each fainter.
pub(super) fn hud_hurt<C: HudCanvas>(ui: &mut Ui<'_, C>, hurt: f32) {
    if hurt <= 0.0 {
        return;
    }
    let (w, h) = ui.size();
    // Thin, and under the HUD's plates (drawn before them): it says "hurt" at the frame's
    // edge and covers nothing one reads while hurt (thick bands lay over the squad's rows
    // until 2026-12-24).
    for (k, part) in [0.008_f32, 0.02, 0.04].into_iter().enumerate() {
        let (tx, ty) = (h * part, h * part);
        let red = [0.85, 0.05, 0.03, 0.26 * hurt / (k as f32 + 1.0)];
        ui.canvas.rect(0.0, 0.0, w, ty, red);
        ui.canvas.rect(0.0, h - ty, w, ty, red);
        ui.canvas.rect(0.0, ty, tx, h - 2.0 * ty, red);
        ui.canvas.rect(w - tx, ty, tx, h - 2.0 * ty, red);
    }
}

/// A tag laid out: its plate, and what it is of.
pub(super) struct Placed<'t> {
    pub(super) tag: &'t Tag,
    words: String,
    pub(super) plate: Rect,
    /// A sign's arm: the skin's chevron of the way it points.
    arrow: Option<&'static str>,
    /// A giver's name with his mark at its left end (`asks_of`).
    asks: bool,
}

/// A giver of questions with one not heard here (`HudFacts::asks`) has his mark on his own
/// name, at its left end (START.md 5): it moves with the name when the names are set clear
/// of each other, and never stands under another's (TB-294).
fn asks_of(tag: &Tag, asks: &[(u32, Vec3)]) -> bool {
    let giver = |id| asks.iter().any(|a| a.0 == id);
    matches!(tag.side, TagSide::Body(_)) && tag.of.is_some_and(giver)
}

/// The names over the bodies and the boards (LOOK.md 13), under everything else of the
/// HUD: small print on a plate of its own (nothing is read off the world behind it),
/// the element's picture before a name that has one, the health under it where it is
/// known. No two plates cross: the nearest stands where its head is and one that would
/// lie on it is lifted over it, so a row of stalls reads as a stack and not a smear; and
/// none lies on the way's mark (`way`). Nor under a plate that stands still (`still`,
/// LOOK.md 3.7): a name whose head is behind one stops at its edge, and one far behind it
/// is not drawn.
///
/// A phone's frame (`phone`) has room for a few: there the one picked has its name and the few that are near (`few_tags`), in the small face and
/// without the element's picture (the plate of the one fought tells it).
///
/// A giver of questions who waits (`asks`) has his mark on his name; where his name is not
/// drawn (too far for one: the court sees brother Toma from 96 m) it stands alone over his
/// head, but only a plate's height clear of every name and plate, so that it is read as
/// nobody else's (START.md 5, TB-294).
pub(super) fn hud_tags<C: HudCanvas>(
    ui: &mut Ui<'_, C>,
    vp: glam::Mat4,
    (tags, picked, stand): (&[Tag], Option<u32>, Vec3),
    asks: &[(u32, Vec3)],
    way: &[Rect],
    still: &[Rect],
) {
    let few = phone(ui);
    let shown = if few {
        few_tags(tags, picked, stand)
    } else {
        tags.iter().collect()
    };
    // (The small face as it is: under fingers small print is in the text's.)
    let fingers = ui.touch;
    ui.touch = fingers && !few;
    let placed = place_tags(ui, vp, shown, few, asks, way, still);
    // The farthest first: a nearer plate lies over a farther one's health.
    for p in placed.iter().rev() {
        draw_tag(ui, p, few);
    }
    ui.touch = fingers;
    let (s, (fw, fh)) = (ui.scale, ui.size());
    let named = |id| placed.iter().any(|p| p.asks && p.tag.of == Some(id));
    for &(id, at) in asks.iter().filter(|a| !named(a.0)) {
        let Some((x, y)) = project(vp, (fw, fh), at) else {
            continue;
        };
        let side = 20.0 * s;
        let (mx, my) = ((x - side * 0.5).round(), (y - side - 28.0 * s).round());
        let r = Rect::new(mx, my, side, side);
        let mut near = placed
            .iter()
            .map(|p| p.plate)
            .chain(way.iter().chain(still).copied());
        let inside = mx >= 0.0 && my >= 0.0 && mx + side <= fw && my + side <= fh;
        if inside && !near.any(|q| cross(r, q, side)) {
            ui.canvas.image(mx, my, side, side, "mark_new", [1.0; 4]);
            saw(ui, Id::n("hud.asks", id as usize), "", r);
        }
    }
}

/// How near, in units (8 m), a body or a board has its name in a phone's frame, and how
/// many have beside the one picked.
const FEW_UNITS: f32 = 256.0;
const FEW: usize = 3;

/// The names a phone's frame has room for: the one picked, wherever it is, with what is said
/// over it (that the next tap strikes), and the few nearest to where the own body stands
/// (`stand`; the Classic style's camera is as far behind it as these are before it). (Ten plates at once, each five times as wide as the dummy it named, were the
/// playtest's picture of the Yard, 2026-12-25.)
pub(super) fn few_tags(tags: &[Tag], picked: Option<u32>, stand: Vec3) -> Vec<&Tag> {
    let far = |t: &Tag| (t.at - stand).length();
    let is_picked = |t: &&Tag| t.of.is_some() && t.of == picked;
    let mut near: Vec<&Tag> = tags
        .iter()
        .filter(|t| far(t) < FEW_UNITS && !is_picked(t))
        .collect();
    near.sort_by(|a, b| far(a).total_cmp(&far(b)));
    near.truncate(FEW);
    // The one picked first: it has the room over its head before a nearer one has.
    tags.iter().filter(is_picked).chain(near).collect()
}

/// The tags' plates where `hud_tags` draws them, the nearest first; a phone's `few` in the
/// order they come in (`few_tags`).
pub(super) fn place_tags<'t, C: ui::Canvas>(
    ui: &Ui<'_, C>,
    vp: glam::Mat4,
    mut order: Vec<&'t Tag>,
    few: bool,
    asks: &[(u32, Vec3)],
    way: &[Rect],
    still: &[Rect],
) -> Vec<Placed<'t>> {
    let s = ui.scale;
    let (fw, fh) = ui.size();
    let h = ascent(ui, Style::Small) + 6.0 * s;
    if !few {
        order.sort_by(|a, b| a.dist.total_cmp(&b.dist));
    }
    let mut placed: Vec<Placed<'t>> = Vec::new();
    // Where nothing more may stand: the way's mark and its words, then every plate placed.
    let mut taken: Vec<Rect> = way.to_vec();
    for tag in order {
        let Some((x, y)) = project(vp, (fw, fh), tag.at) else {
            continue;
        };
        if x < 0.0 || x > fw || y < 0.0 || y > fh {
            continue;
        }
        let words = tag.name.clone();
        // The way a sign's arm points, as the frame sees it: left, right, away or back.
        let arrow = tag.points.and_then(|way| {
            let (tx, ty) = project(vp, (fw, fh), tag.at + way * 48.0)?;
            let (dx, dy) = (tx - x, ty - y);
            Some(if dx.abs() >= dy.abs() {
                if dx >= 0.0 {
                    "edge_arrow"
                } else {
                    "edge_arrow_left"
                }
            } else if dy < 0.0 {
                "edge_arrow_up"
            } else {
                "edge_arrow_down"
            })
        });
        let element = tag.element.is_some() && !few;
        let marked = tag.side == TagSide::Seller || arrow.is_some();
        let icon = match (element, marked) {
            (true, _) => element_side(ui) + ELEMENT_GAP * s,
            (_, true) => 15.0 * s,
            _ => 0.0,
        };
        // A giver's mark is as tall as his plate, at its left end.
        let mark = asks_of(tag, asks);
        let w = ui.measure(Style::Small, &words) + icon + if mark { h } else { 0.0 } + 10.0 * s;
        let over_head = Rect::new(
            (x - w * 0.5).round().clamp(0.0, (fw - w).max(0.0)),
            (y - h - 4.0 * s).round(),
            w,
            h,
        );
        let Some(mut plate) = tag_clear(over_head, still, &[], s, (fw, fh)) else {
            continue;
        };
        // Over whatever nearer plate it would cross (and the way's mark and words),
        // until it crosses none.
        let mut moved = true;
        while moved {
            moved = false;
            for o in &taken {
                let apart = plate.x + plate.w + s <= o.x
                    || o.x + o.w + s <= plate.x
                    || plate.y + plate.h + 4.0 * s <= o.y
                    || o.y + o.h + 4.0 * s <= plate.y;
                if !apart {
                    plate.y = o.y - plate.h - 4.0 * s;
                    moved = true;
                }
            }
        }
        // Lifted under a plate that stands still, or out of the frame: beside them all
        // instead, if there is room near its head.
        if plate.y < 0.0 || still.iter().any(|p| cross(plate, *p, 0.0)) {
            match tag_clear(over_head, still, &taken, s, (fw, fh)) {
                Some(free) => plate = free,
                None => continue,
            }
        }
        // In a phone's frame a name that found no room over its head is left out: beside it
        // or under it, it lies on the body it names or on another's.
        // (The first, the one picked, may stand over the way's mark, and what is said of it over
        // its name.)
        let told = tag.side == TagSide::Sign && tag.of.is_some();
        let lifted = if told || placed.is_empty() {
            2.0 * LIFTED
        } else {
            LIFTED
        };
        let off = plate.y - over_head.y;
        if few && !(-lifted * s..=1.0).contains(&off) {
            continue;
        }
        taken.push(plate);
        placed.push(Placed {
            tag,
            words,
            plate,
            arrow,
            asks: mark,
        });
    }
    placed
}

/// How far over its head, in dots, a name may be lifted in a phone's frame.
const LIFTED: f32 = 40.0;

/// Between an element and the name after it, in dots.
const ELEMENT_GAP: f32 = 3.0;

/// How large an element is beside a name over a head: a dot more than the name's capitals,
/// so that it stands on the name's line inside the plate's rim. (12 dots until 2027-01-01,
/// which in a plate of the capitals and six dots lay over the rim.)
pub(super) fn element_side<C: ui::Canvas>(ui: &Ui<'_, C>) -> f32 {
    (ascent(ui, Style::Small) + ui.scale).round()
}

fn draw_tag<C: HudCanvas>(ui: &mut Ui<'_, C>, p: &Placed<'_>, few: bool) {
    let s = ui.scale;
    let r = p.plate;
    let piece = match p.tag.side {
        TagSide::Body(BodySide::Friend) => "tag_ally",
        TagSide::Body(BodySide::Foe) => "tag_foe",
        _ => "tag",
    };
    if !ui.canvas.frame(r.x, r.y, r.w, r.h, piece, s, [1.0; 4]) {
        ui.canvas.rect(r.x, r.y, r.w, r.h, ui::PLATE);
    }
    ui.set_ground(ui::Ground::Wood);
    let mut x = r.x + 5.0 * s;
    if let (true, Some(of)) = (p.asks, p.tag.of) {
        // The giver's mark, as tall as the plate, first on it (START.md 5).
        let mark = Rect::new(x - 3.0 * s, r.y, r.h, r.h);
        ui.canvas
            .image(mark.x, mark.y, mark.w, mark.h, "mark_new", [1.0; 4]);
        saw(ui, Id::n("hud.asks", of as usize), "", mark);
        x += r.h;
    }
    if let Some(e) = p.tag.element.filter(|_| !few) {
        let side = element_side(ui);
        let key = format!("elem_{}", e.name());
        let y = (r.y + (r.h - side) * 0.5).round();
        ui.canvas.icon(x, y, side, &key, [1.0; 4]);
        x += side + ELEMENT_GAP * s;
    }
    if let Some(piece) = p.arrow {
        // The skin's chevron is 16 dots: at 12, as the coin and an element are.
        let side = 12.0 * s;
        ui.canvas.image(
            x - s,
            (r.y + (r.h - side) * 0.5).round(),
            side,
            side,
            piece,
            [1.0; 4],
        );
        x += 15.0 * s;
    }
    if p.tag.side == TagSide::Seller {
        // A stall's mark is a coin: it sells.
        let side = 12.0 * s;
        ui.canvas.image(
            x,
            (r.y + (r.h - side) * 0.5).round(),
            side,
            side,
            "coin_silver",
            [1.0; 4],
        );
        x += 15.0 * s;
    }
    let ink = match p.tag.side {
        TagSide::Sign => Ink::Gold,
        _ => Ink::Bone,
    };
    text_mid(ui, Style::Small, ink, x, (r.y, r.h), &p.words);
    if let Some(part) = p.tag.health {
        let fill = match p.tag.side {
            TagSide::Body(side) => side.health_ink(),
            _ => ui::GOOD,
        };
        let bar = Rect::new(r.x, r.y + r.h, r.w, 3.0 * s);
        ui.canvas.rect(bar.x, bar.y, bar.w, bar.h, ui::WELL);
        ui.canvas.rect(
            bar.x + s,
            bar.y,
            ((bar.w - 2.0 * s) * part.clamp(0.0, 1.0)).round(),
            bar.h - s,
            fill,
        );
    }
}

/// The numbers (LOOK.md 13.8): over the wound they belong to, what the own hand dealt in
/// the big face with "Weak!" or "Resisted" after it where the element met its match,
/// what the own body took in the head face, what others dealt and healed and a block in
/// the text face (13.13); each floats up as it fades, a dark line round it. The own
/// hurts in the first person have no head in the frame: they fall from under the aim.
pub(super) fn hud_pops<C: HudCanvas>(
    ui: &mut Ui<'_, C>,
    vp: glam::Mat4,
    pops: &[crate::fx::Pop],
    first_person: bool,
) {
    use crate::fx::Blow;
    let s = ui.scale;
    let (w_px, h_px) = ui.size();
    for pop in pops {
        let own = matches!(pop.blow, Blow::Taken | Blow::Healed | Blow::Word(_));
        let (x, y) = if own && first_person {
            (w_px * 0.5, h_px * 0.5 + 100.0 * s - pop.lift * 40.0 * s)
        } else {
            let Some((x, y)) = project(vp, (w_px, h_px), pop.at) else {
                continue;
            };
            (x, y - pop.lift * 44.0 * s)
        };
        let style = match pop.blow {
            Blow::Dealt | Blow::Mended => Style::Big,
            Blow::Taken | Blow::Healed | Blow::Word(_) => Style::Head,
            Blow::Blocked | Blow::Seen | Blow::SeenHealed => Style::Text,
        };
        let tw = ui.measure(style, &pop.text);
        let (tx, ty) = ((x - tw * 0.5).round(), (y - ascent(ui, style)).round());
        // (A word has a dark ground of its own: it rises over what the Yard's teacher says, which
        // is on paper, and no line round it is read there.)
        if matches!(pop.blow, Blow::Word(_)) {
            let line = ui.line_of(style);
            let ink = [0.011, 0.007, 0.005, 0.85 * pop.ink[3]];
            let (x, y) = (tx - 4.0 * s, ty - s);
            ui.canvas.rect(x, y, tw + 8.0 * s, line + 2.0 * s, ink);
        }
        outlined(ui, style, (tx, ty), pop.ink, &pop.text);
        let tag = match pop.matchup {
            Some(true) => w(W::UiHudWeak),
            Some(false) => w(W::UiHudResisted),
            None => continue,
        };
        // After the number, on its foot.
        let foot = ty + ascent(ui, style);
        let at = (tx + tw + 3.0 * s, foot - ascent(ui, Style::Small));
        outlined(ui, Style::Small, at, pop.ink, tag);
    }
}

/// Words with a dark line round them, as far as a dot: read over a bright wall and a
/// dark one. (By the canvas and not the record: a number in the air is no widget.)
fn outlined<C: ui::Canvas>(
    ui: &mut Ui<'_, C>,
    style: Style,
    (x, y): (f32, f32),
    ink: [f32; 4],
    text: &str,
) {
    let s = ui.scale;
    let style = if ui.touch && style == Style::Small {
        Style::Text
    } else {
        style
    };
    let (face, part) = ui::face_of(
        style,
        ui.canvas.has_face(FaceId::Text),
        ui.canvas.has_face(FaceId::Title),
    );
    let scale = (s * part).max(1.0);
    let shade = [0.011, 0.007, 0.005, 0.9 * ink[3]];
    for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0), (0.0, 2.0)] {
        ui.canvas
            .text_in(face, x + dx * s, y + dy * s, scale, shade, text);
    }
    ui.canvas.text_in(face, x, y, scale, ink, text);
}

/// The combo counter (MODES.md 4.6), right of the aim (`hud_sight`): two hits or more within
/// two seconds of each other, fading over the two seconds after the last.
pub(super) fn hud_aim<C: HudCanvas>(ui: &mut Ui<'_, C>, combo: (u32, f32)) {
    let s = ui.scale;
    let (w, h) = ui.size();
    if combo.0 >= 2 && combo.1 < COMBO_SECS {
        let fade = 1.0 - combo.1 / COMBO_SECS;
        let text = gm_words::count(gm_words::P::UiHudCombo, combo.0 as i64, &[]);
        let gold = ui::FOCUS;
        outlined(
            ui,
            Style::Head,
            (w * 0.5 + 18.0 * s, h * 0.5 - 10.0 * s),
            [gold[0], gold[1], gold[2], fade],
            &text,
        );
    }
}

/// The gun style (MODES.md 3.8): the scope's mask and its lines; the magazine over the
/// reserve bottom right, in red below half a magazine, and the word while the hands reload.
/// (Its sight is every weapon's: `hud_sight`.)
pub(super) fn hud_gun<C: HudCanvas>(
    ui: &mut Ui<'_, C>,
    g: &GunFacts,
    zoom: f32,
    layout: &HudPlaces,
) {
    let s = ui.scale;
    let (fw, h) = ui.size();
    let (cx, cy) = (fw * 0.5, h * 0.5);
    if zoom > 1.0 {
        let r = h * 0.42;
        let mask = [0.0, 0.0, 0.0, 0.92];
        ui.canvas.rect(0.0, 0.0, fw, cy - r, mask);
        ui.canvas.rect(0.0, cy + r, fw, h - cy - r, mask);
        ui.canvas.rect(0.0, cy - r, cx - r, 2.0 * r, mask);
        ui.canvas.rect(cx + r, cy - r, fw - cx - r, 2.0 * r, mask);
        ui.canvas
            .rect(cx - r, cy - s * 0.5, 2.0 * r, s, [0.0, 0.0, 0.0, 0.6]);
        ui.canvas
            .rect(cx - s * 0.5, cy - r, s, 2.0 * r, [0.0, 0.0, 0.0, 0.6]);
    }
    let (plate, text, word) = ammo_plate(ui, g, layout);
    ui.plate(plate);
    let ink = if g.low { Ink::Bad } else { Ink::Bone };
    let x = plate.x + 6.0 * s;
    let tw = text_mid(ui, Style::Head, ink, x, (plate.y, plate.h), &text);
    if !word.is_empty() {
        text_mid(
            ui,
            Style::Small,
            Ink::Gold,
            x + tw + 6.0 * s,
            (plate.y, plate.h),
            word,
        );
    }
    saw(ui, Id::lit("hud.ammo"), &text, plate);
}

/// The magazine and the reserve: on a plate of their own, bottom right, over the
/// corner's plate where there is one and over the bar's line where the bar reaches
/// under it. (Under fingers that corner is the buttons': it stands at the end of the row
/// over the bar.) The plate, the numbers, and the word while the hands reload.
pub(super) fn ammo_plate<C: ui::Canvas>(
    ui: &Ui<'_, C>,
    g: &GunFacts,
    layout: &HudPlaces,
) -> (Rect, String, &'static str) {
    let s = ui.scale;
    let (fw, h) = ui.size();
    let text = say(
        W::UiHudAmmo,
        &[("n", g.magazine.into()), ("max", g.reserve.into())],
    );
    let word = if g.reloading {
        w(W::UiHudReloading)
    } else {
        ""
    };
    let tw = ui.measure(Style::Head, &text);
    let ww = if word.is_empty() {
        0.0
    } else {
        ui.measure(Style::Small, word) + 6.0 * s
    };
    let plate_w = tw + ww + 12.0 * s;
    let plate_h = 20.0 * s;
    let m = MARGIN * s;
    let bar_right = layout.cells.last().map_or(0.0, |r| r.x + r.w + 8.0 * s);
    let bottom = if bar_right > fw - m - plate_w {
        layout.cells.first().map_or(h - m, |r| r.y) - 8.0 * s
    } else if layout.corner.is_some() {
        h - m - 26.0 * s
    } else {
        h - m
    };
    let mut plate = Rect::new(fw - m - plate_w, bottom - plate_h, plate_w, plate_h);
    if let Some(last) = layout.cells.last().filter(|_| ui.touch) {
        // (Two buttons of 60 dots and the gap between them, `touch_controls`.)
        let buttons = fw - m - 134.0 * s;
        plate.x = (last.x + last.w).min(buttons) - plate_w;
        plate.y = layout.statuses.1 + s;
    }
    (plate, text, word)
}

/// A sign's words: a board names a line of the table (`place.smithy.name`), never its
/// own text; one that names nothing the table has says nothing.
fn sign_words(key: &str) -> Option<&'static str> {
    let (family, rest) = key.split_once('.')?;
    let (row, field) = rest.rsplit_once('.')?;
    gm_words::find(family, row, field)
}

/// The tags of the map's own things, added to the bodies' (LOOK.md 13): each board of
/// a signpost within sight and twenty metres says its place, with the way its arm
/// points; the practice ground's racks say what they are; each stall says who keeps it under a coin, in place of the name over a
/// keeper who stands at it. Returns how many of `tags` are the bodies' own (the first
/// ones): the frame's tags are cut back to that once they are drawn.
pub(crate) fn mark_tags(
    world: &dyn CollisionWorld,
    marks: &HudMarks,
    online: Option<&Online>,
    camera: Vec3,
    tags: &mut Vec<Tag>,
) -> usize {
    // In sight: nothing in the way but what stands within a pace of the thing itself (a
    // board's own post).
    let in_sight = |at: Vec3, reach: f32| {
        let dist = (at - camera).length();
        if dist >= reach {
            return None;
        }
        let free = world.trace(Hull::Point, camera, at).fraction * dist;
        (free >= dist - 40.0).then_some(dist)
    };
    let stalls = online.map_or(&[][..], |o| &o.stalls);
    for stall in stalls {
        let at = Vec3::from(stall.pos);
        tags.retain(|t| !(t.name == stall.owner && (t.at - at).truncate().length() < 64.0));
    }
    let own = tags.len();
    for sign in &marks.signs {
        let Some(name) = sign_words(&sign.text) else {
            continue;
        };
        let (forward, _) = gm_core::movement::yaw_vectors(sign.yaw);
        let at = sign.origin + Vec3::Z * 72.0;
        if let Some(dist) = in_sight(at, SIGN_UNITS) {
            tags.push(Tag {
                of: None,
                at,
                name: name.to_string(),
                side: TagSide::Sign,
                dist,
                element: None,
                health: None,
                points: Some(forward),
            });
        }
    }
    // A rack full of weapons is a thing to use, and its name says so from afar (C-36,
    // 2026-12-25: walked past three times and taken for scenery).
    for rack in &marks.racks {
        let at = *rack + Vec3::Z * RACK_HIGH;
        if let Some(dist) = in_sight(at, RACK_UNITS) {
            tags.push(Tag {
                of: None,
                at,
                name: crate::words::place("rack").0.to_string(),
                side: TagSide::Sign,
                dist,
                element: None,
                health: None,
                points: None,
            });
        }
    }
    for stall in stalls {
        let at = Vec3::from(stall.pos) + Vec3::Z * 88.0;
        if let Some(dist) = in_sight(at, 900.0) {
            tags.push(Tag {
                of: None,
                at,
                name: stall.owner.clone(),
                side: TagSide::Seller,
                dist,
                element: None,
                health: None,
                points: None,
            });
        }
    }
    own
}
