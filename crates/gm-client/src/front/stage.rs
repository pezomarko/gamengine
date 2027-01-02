//! The stage (CLIENT.md 4.2): what the screens before the game share. A body stands in the
//! middle of the frame, over the scene behind the screens; left of it a card on paper
//! says who it is, right of it a panel on wood says what it is made of; a strip at the
//! top says where one is, a strip at the bottom holds the row to pick from and the button
//! that leads on. Creation's first step and the account's characters are this one layout.
//! (It took the place of `showcase.rs`'s selector on 2026-12-24.)

use gm_core::build::{AbilityDef, BodyDef, ContentPack, Slot};
use gm_core::vocab::{ArchetypeFrame, Mode};
use gm_hub_proto::protocol::PLACES;
use gm_model::manifest::{HELD_TWO, Manifest};
use gm_words::{W, find, say, w};

use super::CreateStep;
use crate::ui::{Canvas, IconState, Ink, Rect, Style, Ui};

/// The frame's margin and the gap between its parts, in dots.
pub const MARGIN: f32 = 8.0;
pub const GAP: f32 = 6.0;
/// The strip at the top, in dots; under fingers, whose buttons are higher.
const TOP_H: f32 = 24.0;
const TOP_H_TOUCH: f32 = 30.0;

/// Where an icon comes from: the bundle's manifest, when it has loaded.
#[derive(Clone, Copy, Default)]
pub struct Looks<'a>(pub Option<&'a Manifest>);

impl Looks<'_> {
    /// An item's picture, by its template.
    pub fn item(&self, template: &str) -> Option<String> {
        self.0?.template(template)?.icon.clone()
    }

    /// An ability's picture.
    pub fn ability(&self, key: &str) -> Option<String> {
        self.0?.ability(key)?.icon.clone()
    }

    /// The face of the look a body of a frame is drawn in: its body's, else its frame's.
    pub fn portrait(&self, body: Option<&str>, frame: ArchetypeFrame) -> Option<String> {
        let who = gm_model::manifest::Who {
            body,
            frame: Some(gm_model::rig::frame_index(frame)),
            ..Default::default()
        };
        self.0?.face(who).map(str::to_string)
    }
}

/// The rectangles of a frame laid out as a stage.
#[derive(Clone, Copy, Debug)]
pub struct Stage {
    /// The strip at the top, to put a plate in.
    pub top: Rect,
    /// The room left and right of the body: a card and a panel as tall as their content.
    pub left: Rect,
    pub right: Rect,
    /// The body.
    pub body: Rect,
    /// The strip at the bottom: its plate is drawn, this is the room inside.
    pub foot: Rect,
}

/// Lay the frame out and draw the plate of the strip at the bottom, `foot_h` pixels high
/// inside.
pub fn stage<C: Canvas>(ui: &mut Ui<'_, C>, foot_h: f32) -> Stage {
    let s = ui.scale;
    let (w, h) = ui.size();
    let (m, gap) = (MARGIN * s, GAP * s);
    let top_h = if ui.touch { TOP_H_TOUCH } else { TOP_H };
    let top = Rect::new(m, 6.0 * s, w - 2.0 * m, top_h * s);
    let pad = 4.0 * s;
    let plate = Rect::new(
        m,
        h - m - foot_h - 2.0 * pad,
        w - 2.0 * m,
        foot_h + 2.0 * pad,
    );
    ui.plate(plate);
    let foot = Rect::new(plate.x + 6.0 * s, plate.y + pad, plate.w - 12.0 * s, foot_h);
    let y = top.y + top.h + gap;
    let mid_h = (plate.y - gap - y).max(0.0);
    let side = (w * 0.27).clamp(200.0 * s, 258.0 * s).floor();
    let left = Rect::new(m, y, side, mid_h);
    let right = Rect::new(w - m - side, y, side, mid_h);
    let body = Rect::new(
        left.x + left.w + gap,
        y,
        (right.x - gap - (left.x + left.w + gap)).max(0.0),
        mid_h,
    );
    Stage {
        top,
        left,
        right,
        body,
        foot,
    }
}

/// The most of `0..=most` details that fit a room `room_h` high, and how high that is:
/// a card or a panel is drawn with as much as fits (second lines are the first to go),
/// measured by a dry run before it is drawn. `high_at` says how high it is at a detail.
pub fn most_that_fits(most: u8, room_h: f32, mut high_at: impl FnMut(u8) -> f32) -> (u8, f32) {
    let mut last = (0, 0.0);
    for detail in (0..=most).rev() {
        last = (detail, high_at(detail));
        if last.1 <= room_h {
            break;
        }
    }
    last
}

/// A row of pictures to pick one from, in the middle of `r`: a cell for each of `widths`
/// (a face with its name under it: as wide as the wider of the two), `high` tall.
pub fn row_of(r: Rect, widths: &[f32], high: f32, gap: f32) -> Vec<Rect> {
    let total: f32 = widths.iter().sum::<f32>() + widths.len().saturating_sub(1) as f32 * gap;
    let mut x = (r.x + (r.w - total) * 0.5).round();
    widths
        .iter()
        .map(|w| {
            let cell = Rect::new(x, r.y, *w, high);
            x += w + gap;
            cell
        })
        .collect()
}

/// The body in its rectangle, in the open, and the word about turning it until somebody
/// has (LOOK.md 5), on a plate of its own at the body's feet.
pub fn body<C: Canvas>(ui: &mut Ui<'_, C>, r: Rect) {
    let s = ui.scale;
    ui.paperdoll_open(r);
    if ui.paperdoll_turned() || r.w < 60.0 * s {
        return;
    }
    let hint = w(W::UiCreateBodyDrag);
    let tw = ui.measure(Style::Small, hint);
    let line = ui.line_of(Style::Small);
    let plate = Rect::new(
        (r.x + (r.w - tw) * 0.5 - 5.0 * s).round(),
        r.y + r.h - line - 4.0 * s,
        tw + 10.0 * s,
        line + 3.0 * s,
    );
    ui.plate(plate);
    ui.text(
        Style::Small,
        Ink::Dim,
        plate.x + 5.0 * s,
        plate.y + 2.0 * s,
        hint,
    );
}

/// The height of the button that leads on (Log in, Next, Begin, Play), in dots, and how
/// wide its words ask it to be.
pub const LEAD_H: f32 = 30.0;
pub fn lead_width<C: Canvas>(ui: &Ui<'_, C>, words: &str) -> f32 {
    ui.measure(Style::Head, words) + 48.0 * ui.scale
}

/// A paragraph in a style and an ink, wrapped at words into the width of `r` and as tall
/// as it needs; returns its height.
pub fn para<C: Canvas>(ui: &mut Ui<'_, C>, style: Style, ink: Ink, r: Rect, text: &str) -> f32 {
    ui.words(style, ink, Rect { h: 0.0, ..r }, text)
}

/// A line of text in the middle of `r`'s width, at its top.
pub fn centred<C: Canvas>(ui: &mut Ui<'_, C>, style: Style, ink: Ink, r: Rect, text: &str) {
    let tw = ui.measure(style, text);
    ui.text(style, ink, (r.x + (r.w - tw) * 0.5).round(), r.y, text);
}

/// A hairline across `r`'s width at `y`, in the colour of the ground's own lines.
pub fn rule<C: Canvas>(ui: &mut Ui<'_, C>, r: Rect, y: f32) {
    ui.rule(Rect::new(r.x, y.round(), r.w, ui.scale));
}

/// A picture with a name beside it and, where there is room, a line under the name:
/// what a body holds, a skill, an element. Returns the row's height.
pub fn thing<C: Canvas>(
    ui: &mut Ui<'_, C>,
    r: Rect,
    (icon, kind): (Option<&str>, &str),
    name: &str,
    line: Option<&str>,
) -> f32 {
    let s = ui.scale;
    let side = 20.0 * s;
    ui.icon(
        Rect::new(r.x, r.y, side, side),
        icon,
        kind,
        IconState::Ready,
    );
    let x = r.x + side + 6.0 * s;
    let room = Rect::new(x, r.y, (r.x + r.w - x).max(0.0), r.h);
    let line = line.filter(|l| !l.is_empty());
    // A name alone stands in the middle of its picture's height.
    let alone = line.is_none() && ui.measure(Style::Text, name) <= room.w;
    let drop = if alone {
        crate::notice::drop_in(ui, Style::Text, side)
    } else {
        0.0
    };
    let y = room.y + drop;
    let mut used = drop + para(ui, Style::Text, Ink::Bone, Rect { y, ..room }, name);
    if let Some(line) = line {
        let under = Rect::new(room.x, room.y + used, room.w, 0.0);
        used += para(ui, Style::Small, Ink::Dim, under, line);
    }
    used.max(side) + 3.0 * s
}

/// The mark at the end of a row that answers when it is pressed: a question in a box; the
/// box alone lit while the answer is out.
pub fn question<C: Canvas>(ui: &mut Ui<'_, C>, r: Rect, open: bool) {
    let s = ui.scale;
    let words = w(W::UiCreateBodyAbout);
    ui.canvas.layer(crate::ui::LAYER_PLATES);
    let edge = if open {
        crate::ui::palette::INK_RED
    } else {
        crate::ui::palette::PAPER_EDGE
    };
    for line in [
        Rect::new(r.x, r.y, r.w, s),
        Rect::new(r.x, r.y + r.h - s, r.w, s),
        Rect::new(r.x, r.y, s, r.h),
        Rect::new(r.x + r.w - s, r.y, s, r.h),
    ] {
        ui.canvas.rect(line.x, line.y, line.w, line.h, edge);
    }
    ui.canvas.layer(crate::ui::LAYER_INK);
    let x = r.x + (r.w - ui.measure(Style::Text, words)) * 0.5;
    let y = r.y + (r.h - ui.line_of(Style::Text)) * 0.5 + 2.0 * s;
    let ink = if open { Ink::Gold } else { Ink::Dim };
    ui.text(Style::Text, ink, x.round(), y.round(), words);
}

/// A sum of coin as a row of `thing`s is laid out: the skin's coin (12 dots, at its own
/// size, in the middle of the picture's place) and the words beside it. Without the
/// skin, the picture of an item's kind. Returns the row's height.
pub fn coin<C: Canvas>(ui: &mut Ui<'_, C>, r: Rect, piece: &str, words: &str) -> f32 {
    let s = ui.scale;
    let (side, own) = (20.0 * s, 12.0 * s);
    let at = Rect::new(r.x + (side - own) * 0.5, r.y + (side - own) * 0.5, own, own);
    ui.canvas.layer(crate::ui::LAYER_INK);
    if ui.canvas.image(at.x, at.y, at.w, at.h, piece, [1.0; 4]) {
        ui.saw(crate::ui::Seen {
            kind: crate::ui::SeenKind::Image,
            text: piece.into(),
            rect: at,
            ..crate::ui::Seen::default()
        });
    } else {
        ui.icon(
            Rect::new(r.x, r.y, side, side),
            None,
            "item",
            IconState::Ready,
        );
    }
    let x = r.x + side + 6.0 * s;
    let drop = crate::notice::drop_in(ui, Style::Text, side);
    let room = Rect::new(x, r.y + drop, (r.x + r.w - x).max(0.0), 0.0);
    (drop + para(ui, Style::Text, Ink::Bone, room, words)).max(side) + 3.0 * s
}

/// The steps of creation in the middle of the strip at the top: done, here, to come.
/// Returns the done one that was pressed: the way back to it.
pub fn steps<C: Canvas>(ui: &mut Ui<'_, C>, top: Rect, at: usize) -> Option<CreateStep> {
    let s = ui.scale;
    let words = [
        w(W::UiCreateBodyTitle),
        w(W::UiCreateStyleTitle),
        w(W::UiCreateNameStep),
    ];
    // As wide as the three ask (the kit's own measure: a number, the words, six dots
    // each side), where the strip has the room.
    let need: f32 = words
        .iter()
        .enumerate()
        .map(|(i, t)| ui.measure(Style::Text, &format!("{} {t}", i + 1)) + 12.0 * s)
        .sum::<f32>()
        + 2.0 * 2.0 * s;
    let wide = need.min(top.w);
    let at_rect = Rect::new((top.x + (top.w - wide) * 0.5).round(), top.y, wide, top.h);
    ui.steps(&crate::id!("create.steps"), at_rect, &words, at)
        .map(|step| [CreateStep::Body, CreateStep::Style, CreateStep::Name][step])
}

/// How many of five pips a body's floor lights (leads/ui.md 3.3): 3 is one, 4 two, 5 and
/// 6 three, 7 and 8 four, 9 five.
pub fn pips_of(floor: u8) -> usize {
    match floor {
        0..=3 => 1,
        4 => 2,
        5 | 6 => 3,
        7 | 8 => 4,
        _ => 5,
    }
}

/// The word for so many pips.
pub fn level(pips: usize) -> &'static str {
    match pips {
        0 | 1 => w(W::UiCreateBodyLevels0),
        2 => w(W::UiCreateBodyLevels1),
        3 => w(W::UiCreateBodyLevels2),
        4 => w(W::UiCreateBodyLevels3),
        _ => w(W::UiCreateBodyLevels4),
    }
}

/// A style's name as a player reads it (WORDS.md 2.8): Action, Classic, First Person.
pub fn style_name(mode: Mode) -> &'static str {
    find("style", mode.name(), "name").unwrap_or("")
}

/// What a new character of a body arrives with in a style (START.md 4), read from the
/// pack as the hub's grant reads it (`gm-hub/src/starter.rs`): the body's own things in
/// its hands, the bandages and the purse; in First Person a firearm and its shot besides,
/// in the hand when the body's own weapon is none that shoots.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Arrival {
    /// The templates in the right hand and in the left; empty for nothing.
    pub hand: String,
    pub off: String,
    /// What is carried and not held: the weapon the style's hands do not take, or the
    /// firearm beside a weapon they do.
    pub carried: Vec<String>,
    /// The healing kits: the template and how many.
    pub kits: Option<(String, u32)>,
    /// The firearm's shot: the template and how many.
    pub shot: Option<(String, u32)>,
    /// Silver.
    pub purse: u32,
}

impl Arrival {
    pub fn of(pack: &ContentPack, body: &BodyDef, mode: Mode, looks: Looks<'_>) -> Arrival {
        let start = &pack.start;
        let mut out = Arrival {
            hand: body.start.weapon.clone(),
            off: body.start.off.clone(),
            purse: start.purse,
            ..Arrival::default()
        };
        if start.kits > 0 {
            out.kits = Some((KIT.into(), start.kits as u32));
        }
        if mode == Mode::Fps && !start.fps_weapon.is_empty() {
            if looks.shoots(pack, &out.hand) {
                out.carried.push(start.fps_weapon.clone());
            } else {
                let own = std::mem::replace(&mut out.hand, start.fps_weapon.clone());
                out.carried.extend(Some(own).filter(|t| !t.is_empty()));
            }
            if start.fps_rounds > 0 && !start.fps_ammo.is_empty() {
                out.shot = Some((start.fps_ammo.clone(), start.fps_rounds as u32));
            }
        }
        out
    }

    /// What the body on the stage wears, by place (`PLACE_NAMES`): its hands, and its
    /// body's own clothes where the content names any.
    pub fn worn(&self, body: &BodyDef) -> [String; PLACES] {
        let s = &body.start;
        [
            self.hand.clone(),
            self.off.clone(),
            s.chest.clone(),
            s.head.clone(),
            s.legs.clone(),
            String::new(),
        ]
    }

    /// "In hand: Sword and Shield.", by the names of the table.
    pub fn in_hand(&self, one: W, two: W) -> String {
        let hand = crate::words::item_name(&self.hand);
        if self.off.is_empty() {
            say(one, &[("item", hand.as_str().into())])
        } else {
            let off = crate::words::item_name(&self.off);
            say(
                two,
                &[("a", hand.as_str().into()), ("b", off.as_str().into())],
            )
        }
    }

    /// A stack as it is written: "Bandage ×3".
    pub fn stack((template, n): &(String, u32)) -> String {
        let name = crate::words::item_name(template);
        say(
            W::UiCreateNameStack,
            &[("item", name.as_str().into()), ("n", (*n).into())],
        )
    }
}

/// The healing kit's template, as the hub's grant names it.
const KIT: &str = "kit";

impl Looks<'_> {
    /// Whether a weapon is one the hands of First Person take (GEAR.md 5.1), as the hub
    /// judges it (`economy::fits`): its model is one a firearm holds, or a blow that
    /// shoots (a staff is: the bolts are cast with one).
    pub fn shoots(&self, pack: &ContentPack, template: &str) -> bool {
        self.holds(pack, template, |a| {
            a.ability.firearm.is_some() || (a.slot == Slot::Primary && a.ability.shoots())
        })
    }

    /// Whether a weapon has a scope to look through (MODES.md 3.2): a gun, and not every one.
    pub fn scoped(&self, pack: &ContentPack, template: &str) -> bool {
        self.holds(pack, template, |a| {
            a.ability.firearm.as_ref().is_some_and(|f| f.scope > 1)
        })
    }

    pub fn left_beside<'t>(
        &self,
        pack: Option<&ContentPack>,
        mode: Mode,
        hand: &str,
        off: &'t str,
    ) -> &'t str {
        let two = self
            .0
            .and_then(|m| m.template(hand))
            .is_some_and(|t| t.held == HELD_TWO);
        let gun = |pack: &ContentPack| {
            let of = |template, slot| {
                self.holds(pack, template, |a| {
                    a.slot == slot && a.ability.firearm.is_some()
                })
            };
            of(hand, Slot::Primary) || (!hand.is_empty() && of(off, Slot::Secondary))
        };
        if mode == Mode::Fps && (two || pack.is_none_or(gun)) {
            ""
        } else {
            off
        }
    }

    /// Whether a weapon's model holds an ability that `is`. Without the bundle, whether the
    /// ability of the weapon's own name is one.
    fn holds(&self, pack: &ContentPack, template: &str, is: impl Fn(&AbilityDef) -> bool) -> bool {
        let Some(m) = self.0 else {
            return pack.abilities.iter().any(|a| a.key == template && is(a));
        };
        let model = m
            .template(template)
            .and_then(|t| t.model.as_deref())
            .unwrap_or(template);
        pack.abilities
            .iter()
            .any(|a| is(a) && m.ability(&a.key).and_then(|e| e.prop.as_deref()) == Some(model))
    }
}
