//! The stage (CLIENT.md 4.2): what the screens before the game share. A body stands in the
//! middle of the frame, over the scene behind the screens; left of it a card on paper
//! says who it is, right of it a panel on wood says what it is made of; a strip at the
//! top says where one is, a strip at the bottom holds the row to pick from and the button
//! that leads on. Creation's first step and the account's characters are this one layout.
//! (It took the place of `showcase.rs`'s selector on 2026-12-24.)

use gm_core::build::{BodyDef, ContentPack, Slot};
use gm_core::vocab::{ArchetypeFrame, Mode};
use gm_hub_proto::protocol::PLACES;
use gm_model::manifest::Manifest;
use gm_words::{W, find, say, w};

use crate::ui::{self, Canvas, Ground, IconState, Id, Ink, Rect, Seen, SeenKind, Style, Ui};

/// The frame's margin and the gap between its parts, in dots.
pub const MARGIN: f32 = 8.0;
pub const GAP: f32 = 6.0;
/// The strip at the top, in dots.
const TOP_H: f32 = 24.0;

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
        let m = self.0?;
        m.avatar_of(body, gm_model::rig::frame_index(frame))
            .and_then(|a| m.portrait(&a.key))
            .or_else(|| m.portrait(gm_model::rig::frame_name(frame)))
            .map(str::to_string)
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
    let top = Rect::new(m, 6.0 * s, w - 2.0 * m, TOP_H * s);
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

/// The button that leads on (Log in, Next, Begin, Play): one a screen. Off for a reason,
/// it says the reason. (The kit has no lead button yet: `progress/toolkit-asks.md`,
/// 2026-12-24. When it has, this is the one line to change.)
pub fn lead<C: Canvas>(
    ui: &mut Ui<'_, C>,
    id: Id,
    r: Rect,
    words: &str,
    off: Option<&str>,
) -> bool {
    ui.button_or(id, r, words, off)
}

/// A paragraph in a style and an ink, wrapped at words into the width of `r`; returns its
/// height. (The kit's own paragraph takes a colour: `progress/toolkit-asks.md`.)
pub fn para<C: Canvas>(ui: &mut Ui<'_, C>, style: Style, ink: Ink, r: Rect, text: &str) -> f32 {
    let line = ui.line_of(style);
    let lines = ui::wrap_measured(text, r.w, |t| ui.measure(style, t));
    for (i, l) in lines.iter().enumerate() {
        ui.text(style, ink, r.x, r.y + i as f32 * line, l);
    }
    lines.len() as f32 * line
}

/// A line of text in the middle of `r`'s width, at its top.
pub fn centred<C: Canvas>(ui: &mut Ui<'_, C>, style: Style, ink: Ink, r: Rect, text: &str) {
    let tw = ui.measure(style, text);
    ui.text(style, ink, (r.x + (r.w - tw) * 0.5).round(), r.y, text);
}

/// A hairline across `r`'s width at `y`, in the colour of the ground's own lines.
pub fn rule<C: Canvas>(ui: &mut Ui<'_, C>, r: Rect, y: f32, ground: Ground) {
    let color = match ground {
        Ground::Paper => [0.47, 0.38, 0.22, 0.6],
        Ground::Wood => ui::EDGE,
    };
    ui.canvas.layer(ui::LAYER_PLATES);
    ui.canvas.rect(r.x, y.round(), r.w, ui.scale, color);
    ui.canvas.layer(ui::LAYER_INK);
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
    let mut used = para(ui, Style::Text, Ink::Bone, room, name);
    if let Some(line) = line.filter(|l| !l.is_empty()) {
        let under = Rect::new(room.x, room.y + used, room.w, 0.0);
        used += para(ui, Style::Small, Ink::Dim, under, line);
    }
    used.max(side) + 3.0 * s
}

/// The steps of creation across the strip at the top, on a plate: done, here, to come.
pub fn steps<C: Canvas>(ui: &mut Ui<'_, C>, top: Rect, at: usize) {
    let s = ui.scale;
    let words = [
        w(W::UiCreateBodyTitle),
        w(W::UiCreateStyleTitle),
        w(W::UiCreateNameStep),
    ];
    let (chip, gap, link) = (16.0 * s, 6.0 * s, 22.0 * s);
    let widths: Vec<f32> = words.iter().map(|t| ui.measure(Style::Text, t)).collect();
    let total: f32 =
        widths.iter().map(|tw| chip + gap + tw).sum::<f32>() + 2.0 * (link + 2.0 * gap);
    let plate = Rect::new(
        (top.x + (top.w - total) * 0.5 - 8.0 * s).round(),
        top.y,
        total + 16.0 * s,
        top.h,
    );
    ui.plate(plate);
    let mut x = plate.x + 8.0 * s;
    let cy = plate.y + (plate.h - chip) * 0.5;
    let ty = plate.y + (plate.h - ui.line_of(Style::Text)) * 0.5 + 2.0 * s;
    for (i, text) in words.iter().enumerate() {
        let r = Rect::new(x.round(), cy.round(), chip, chip);
        step_chip(ui, r, i, at);
        x += chip + gap;
        let ink = if i == at { Ink::Bone } else { Ink::Dim };
        x += ui.text(Style::Text, ink, x.round(), ty.round(), text);
        if i + 1 < words.len() {
            let y = plate.y + plate.h * 0.5;
            rule(ui, Rect::new(x + gap, y, link, s), y, Ground::Wood);
            x += link + 2.0 * gap;
        }
    }
}

/// One step's chip: its number, lit when it is the one being taken, ticked when it is done.
fn step_chip<C: Canvas>(ui: &mut Ui<'_, C>, r: Rect, i: usize, at: usize) {
    let s = ui.scale;
    let (piece, flat, ground) = match i.cmp(&at) {
        std::cmp::Ordering::Less => ("step_done", ui::WELL, Ground::Wood),
        std::cmp::Ordering::Equal => ("step_on", ui::FOCUS, Ground::Paper),
        std::cmp::Ordering::Greater => ("step", ui::WELL, Ground::Wood),
    };
    ui.canvas.layer(ui::LAYER_PLATES);
    if !ui.canvas.frame(r.x, r.y, r.w, r.h, piece, s, [1.0; 4]) {
        ui.canvas.rect(r.x, r.y, r.w, r.h, flat);
    }
    ui.canvas.layer(ui::LAYER_INK);
    let done = i < at;
    let mark = Rect::new(r.x + 2.0 * s, r.y + 2.0 * s, 12.0 * s, 12.0 * s);
    if done
        && ui
            .canvas
            .image(mark.x, mark.y, mark.w, mark.h, "mark_done", [1.0; 4])
    {
        ui.saw(Seen {
            kind: SeenKind::Image,
            text: "mark_done".into(),
            rect: mark,
            ..Seen::default()
        });
        return;
    }
    // The number stands on its chip: the lit one is gold, and carries ink.
    let was = ui.set_ground(ground);
    let n = (i + 1).to_string();
    let tw = ui.measure(Style::Small, &n);
    let ink = if i == at { Ink::Bone } else { Ink::Dim };
    ui.text(
        Style::Small,
        ink,
        (r.x + (r.w - tw) * 0.5).round(),
        r.y + 4.0 * s,
        &n,
    );
    ui.set_ground(was);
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
    /// shoots (a staff is: the bolts are cast with one). Without the bundle, whether the
    /// ability of the weapon's own name shoots.
    pub fn shoots(&self, pack: &ContentPack, template: &str) -> bool {
        let Some(m) = self.0 else {
            return pack
                .abilities
                .iter()
                .any(|a| a.key == template && a.ability.shoots());
        };
        let model = m
            .template(template)
            .and_then(|t| t.model.as_deref())
            .unwrap_or(template);
        pack.abilities.iter().any(|a| {
            let shooter =
                a.ability.firearm.is_some() || (a.slot == Slot::Primary && a.ability.shoots());
            shooter && m.ability(&a.key).and_then(|e| e.prop.as_deref()) == Some(model)
        })
    }
}
