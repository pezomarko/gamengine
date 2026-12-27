//! Creation, step 2 (CLIENT.md 4.3, mockup 03): how do you play? Three cards side by
//! side under one choice of three, the body's suggested style picked as it opens: a
//! sentence each, what the hands do with their keys as keys (the action map's, so a
//! browser's own keys show by themselves), and what this body starts with in that style.

use gm_core::build::BodyDef;

use super::stage::{self, Arrival};
use super::*;
use crate::keys::{self, Action as Does, Platform};

/// What this body's hands do in a style, a row a line: the actions whose keys are shown, and
/// the words beside them. What differs by body is read from it: whether the jump's key is a
/// dash too, what the number keys hold with the weapon it has in hand, whether that has a
/// scope, and its own skill's name.
fn rows(view: &Cards<'_>, mode: Mode, hand: &str) -> [(&'static [Does], String); 4] {
    const WALK: &[Does] = &[
        Does::Forward,
        Does::Left,
        Does::Back,
        Does::Right,
        Does::Look,
    ];
    const SKILLS: &[Does] = &[
        Does::Skill(1),
        Does::Skill(2),
        Does::Skill(3),
        Does::Skill(4),
    ];
    const PICK: &[Does] = &[
        Does::Forward,
        Does::Left,
        Does::Back,
        Does::Right,
        Does::NextTarget,
        Does::Attack,
    ];
    let (pick, turn) = match keys::keyboard_only() {
        true => (PICK, W::UiCreateStyleTurnOnly),
        false => (&[Does::Pick][..], W::UiCreateStyleRowsRpg3),
    };
    let skill = view.pack.abilities.get(view.body.skill as usize);
    let skills = |key: W| {
        let name = skill.map_or_else(String::new, |def| {
            crate::words::ability_name(&def.key, &def.ability.name)
        });
        say(key, &[("body_skill", name.as_str().into())])
    };
    match mode {
        Mode::Action => {
            let guard = match skill.is_some_and(|def| keys::dodges(&def.ability)) {
                true => W::UiCreateStyleGuardDash,
                false => W::UiCreateStyleRowsAction2,
            };
            [
                (WALK, w(W::UiCreateStyleRowsAction0).into()),
                (
                    &[Does::Attack, Does::Second],
                    w(W::UiCreateStyleRowsAction1).into(),
                ),
                (&[Does::Guard, Does::Jump], w(guard).into()),
                (SKILLS, skills(W::UiCreateStyleRowsAction3)),
            ]
        }
        Mode::Rpg => [
            (pick, w(W::UiCreateStyleRowsRpg0).into()),
            (
                &[Does::Attack, Does::Second, Does::Guard],
                w(W::UiCreateStyleRowsRpg1).into(),
            ),
            (SKILLS, skills(W::UiCreateStyleRowsRpg2)),
            (&[Does::Look, Does::Zoom], w(turn).into()),
        ],
        Mode::Fps => {
            let item = crate::words::item_name(hand);
            // (The right button is a gun's scope, and a closer look with what has none: MODES.md
            // 15.4.)
            let shoot = match view.looks.scoped(view.pack, hand) {
                true => W::UiCreateStyleRowsFps1,
                false => W::UiCreateStyleNoScope,
            };
            [
                (WALK, w(W::UiCreateStyleRowsFps0).into()),
                (&[Does::Attack, Does::Scope], w(shoot).into()),
                (
                    &[Does::Weapon(1), Does::Weapon(2), Does::Weapon(3)],
                    say(W::UiCreateStyleRowsFps2, &[("item", item.as_str().into())]),
                ),
                (SKILLS, skills(W::UiCreateStyleRowsFps3)),
            ]
        }
    }
}

/// What a finger does in a style, a sentence a row: a phone has no key to draw a cap of, and
/// the cells of a bar nobody has seen yet are no names of keys.
fn fingers(mode: Mode) -> &'static [W] {
    match mode {
        Mode::Action => &[
            W::UiCreateStyleTouchAction0,
            W::UiCreateStyleTouchAction1,
            W::UiCreateStyleTouchAction2,
            W::UiCreateStyleTouchAction3,
        ],
        Mode::Rpg => &[
            W::UiCreateStyleTouchRpg0,
            W::UiCreateStyleTouchRpg1,
            W::UiCreateStyleTouchRpg2,
            W::UiCreateStyleTouchRpg3,
        ],
        Mode::Fps => &[
            W::UiCreateStyleTouchFps0,
            W::UiCreateStyleTouchFps1,
            W::UiCreateStyleTouchFps2,
        ],
    }
}

impl Front {
    /// The three styles in the order offered: Classic first where fingers play
    /// (START.md 4), as the keyboard's players know them otherwise.
    pub(super) fn styles(&self) -> [Mode; 3] {
        if self.touch {
            [Mode::Rpg, Mode::Action, Mode::Fps]
        } else {
            [Mode::Action, Mode::Rpg, Mode::Fps]
        }
    }

    pub(super) fn create_style<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        looks: Looks<'_>,
    ) -> Action {
        self.ask_content();
        self.dress(looks);
        let s = ui.scale;
        let (m, gap) = (stage::MARGIN * s, stage::GAP * s);
        let (fw, fh) = ui.size();
        let top = Rect::new(m, 6.0 * s, fw - 2.0 * m, 24.0 * s);
        let step = stage::steps(ui, top, 1);
        // The strip at the bottom: Back, the word about switching, Next.
        let plate = Rect::new(m, fh - m - 38.0 * s, fw - 2.0 * m, 38.0 * s);
        ui.plate(plate);
        let foot = plate.inset(4.0 * s);
        let styles = self.styles();
        let now = self.style_now();
        let mut at = styles.iter().position(|m| *m == now).unwrap_or(0);
        let area = Rect::new(
            m,
            top.y + top.h + gap,
            fw - 2.0 * m,
            plate.y - gap - (top.y + top.h + gap),
        );
        let mut changed = false;
        if let Some(pack) = self.content.as_ref()
            && let Some(body) = pack.bodies.get(self.body)
        {
            who(ui, top, body, looks);
            let view = Cards {
                pack,
                body,
                looks,
                touch: self.touch,
            };
            let (picked, used) = cards(ui, area, &view, styles, &mut at);
            changed = picked;
            // Under the cards, where the frame has the room: the body, with what it
            // holds in the style picked, so that a click on a card is seen in its hands.
            let under = Rect::new(area.x, area.y + used + gap, area.w, area.h - used - gap);
            if under.h >= 110.0 * s {
                stage::body(ui, under);
            }
        }
        let back = w(W::UiCreateStyleBack);
        let bh = ui.button_height();
        let bw = ui.measure(Style::Text, back) + 20.0 * s;
        let back_at = Rect::new(foot.x, foot.y + (foot.h - bh) * 0.5, bw, bh);
        let leave = ui.button(id!("create.back"), back_at, back) || ui.key(Key::Escape);
        let next = w(W::UiCreateStyleNext);
        let lw = stage::lead_width(ui, next);
        let lead_at = Rect::new(foot.x + foot.w - lw, foot.y, lw, foot.h);
        ui.focus_default(&id!("create.next"));
        let mut go = ui.button_lead(&id!("create.next"), lead_at, next, None);
        // The word about switching, between the two buttons, in the middle of both ways.
        let room = (lead_at.x - 2.0 * gap - (back_at.x + bw + 2.0 * gap)).max(0.0);
        let words = w(W::UiCreateStyleNotSure);
        let lines = ui::wrap_measured(words, room, |t| ui.measure(Style::Small, t));
        let small = ui.line_of(Style::Small);
        let mut y = foot.y + ((foot.h - lines.len() as f32 * small) * 0.5).max(0.0) + 1.0 * s;
        for l in &lines {
            let at = Rect::new(back_at.x + bw + 2.0 * gap, y.round(), room, small);
            stage::centred(ui, Style::Small, Ink::Dim, at, l);
            y += small;
        }
        go |= ui.key(Key::Enter);
        // The arrows no widget took go from style to style.
        if ui.key(Key::Left) {
            at = at.saturating_sub(1);
            changed = true;
        }
        if ui.key(Key::Right) {
            at = (at + 1).min(2);
            changed = true;
        }
        if changed {
            self.style = Some(styles[at]);
        }
        if leave {
            self.screen = Screen::Create(CreateStep::Body);
        } else if let Some(step) = step {
            self.screen = Screen::Create(step);
        } else if go {
            self.screen = Screen::Create(CreateStep::Name);
        }
        Action::None
    }
}

/// What the cards read.
struct Cards<'a> {
    pack: &'a ContentPack,
    body: &'a BodyDef,
    looks: Looks<'a>,
    touch: bool,
}

/// Whose style it is: the picked body's face and name, at the left of the strip at the top.
fn who<C: Canvas>(ui: &mut Ui<'_, C>, top: Rect, body: &BodyDef, looks: Looks<'_>) {
    let s = ui.scale;
    let side = top.h - 4.0 * s;
    let wide = side + ui.measure(Style::Text, &body.name) + 16.0 * s;
    let plate = Rect::new(top.x, top.y, wide, top.h);
    ui.plate(plate);
    let face = looks.portrait(Some(&body.key), body.frame);
    ui.portrait(
        Rect::new(plate.x + 2.0 * s, plate.y + 2.0 * s, side, side),
        face.as_deref(),
        &body.name,
    );
    let y = plate.y + (plate.h - ui.line_of(Style::Text)) * 0.5 + 2.0 * s;
    ui.text(
        Style::Text,
        Ink::Bone,
        plate.x + side + 8.0 * s,
        y.round(),
        &body.name,
    );
}

/// The choice of three across the top of the cards, and a card under each option, all as
/// tall as the tallest. Returns whether another style was picked, and the cards' height.
fn cards<C: Canvas>(
    ui: &mut Ui<'_, C>,
    area: Rect,
    view: &Cards<'_>,
    styles: [Mode; 3],
    at: &mut usize,
) -> (bool, f32) {
    let s = ui.scale;
    let head = 22.0 * s;
    let pad = 8.0 * s;
    let cells = ui::Row::new(area, 0.0).split(3);
    let inner_w = cells[0].w - 2.0 * pad;
    let high = styles
        .iter()
        .map(|mode| {
            ui.dry_run(|dry| {
                card_words(dry, Rect::new(0.0, 0.0, inner_w, 0.0), view, *mode);
            })
            .1
        })
        .fold(0.0, f32::max);
    let card_h = (head + high + 2.0 * pad).min(area.h);
    for (cell, mode) in cells.iter().zip(styles) {
        let card = Rect::new(cell.x, area.y, cell.w, card_h);
        ui.panel(card, "");
        let room = Rect::new(card.x + pad, card.y + head + pad, inner_w, high);
        card_words(ui, room, view, mode);
    }
    let names = styles.map(stage::style_name);
    let options = [0, 1, 2].map(|i| (styles[i].name(), names[i]));
    let bar = Rect::new(area.x, area.y, area.w, head);
    let mut changed = ui.segmented(&id!("create.style"), bar, &options, at);
    // The card is as much its style as its head: a finger lands on what it reads.
    for (i, (cell, (key, name))) in cells.iter().zip(options).enumerate() {
        let card = Rect::new(cell.x, area.y + head, cell.w, card_h - head);
        if ui.pressed_on(&Id::of("create.card", key), card, name) && *at != i {
            *at = i;
            changed = true;
        }
    }
    if let Some(cell) = cells.get(*at) {
        ui.mark(Rect::new(cell.x, area.y, cell.w, card_h));
    }
    (changed, card_h)
}

/// What a card says of a style: whether it is the body's own, one sentence, four rows of
/// what the hands do, and what the body starts with in it.
fn card_words<C: Canvas>(ui: &mut Ui<'_, C>, r: Rect, view: &Cards<'_>, mode: Mode) {
    let s = ui.scale;
    let small = ui.line_of(Style::Small);
    let mut y = r.y;
    // A line kept on every card, so that the three read level.
    if view.touch {
        let (ink, words) = match mode {
            Mode::Rpg => (Ink::Gold, W::UiCreateStyleEasiest),
            _ => (Ink::Dim, W::UiCreateStyleTouch),
        };
        ui.text(Style::Small, ink, r.x, y, w(words));
    } else if mode == view.body.mode {
        ui.text(
            Style::Small,
            Ink::Gold,
            r.x,
            y,
            w(W::UiCreateStyleSuggested),
        );
    }
    y += small + 2.0 * s;
    let line = crate::words::style_line(mode, view.touch);
    y += stage::para(ui, Style::Text, Ink::Bone, Rect { y, ..r }, &line) + 3.0 * s;
    stage::rule(ui, r, y);
    y += 5.0 * s;
    let arrival = Arrival::of(view.pack, view.body, mode, view.looks);
    if view.touch {
        for row in fingers(mode) {
            y += stage::para(ui, Style::Small, Ink::Bone, Rect { y, ..r }, w(*row)) + 3.0 * s;
        }
    } else {
        y = key_rows(ui, Rect { y, ..r }, view, mode, &arrival.hand);
    }
    y += 1.0 * s;
    stage::rule(ui, r, y);
    y += 5.0 * s;
    let holds = arrival.in_hand(W::UiCreateStyleInHand, W::UiCreateStyleInHands);
    let icon = view.looks.item(&arrival.hand);
    let more = carried(&arrival, view.body);
    stage::thing(
        ui,
        Rect { y, ..r },
        (icon.as_deref(), "item"),
        &holds,
        more.as_deref(),
    );
}

/// The rows of a card on a keyboard, from the top of `r` down: the keys as caps, and the
/// words of all of them in one column beside the widest row's, a second line where they are
/// long; in a card with no room for that (1280 by 720) under their keys, all of them. (Until
/// 2026-12-25 each row went where it fitted, and the cards fell apart.) Returns where they
/// end.
fn key_rows<C: Canvas>(
    ui: &mut Ui<'_, C>,
    r: Rect,
    view: &Cards<'_>,
    mode: Mode,
    hand: &str,
) -> f32 {
    const CAP: f32 = 16.0;
    let s = ui.scale;
    let platform = Platform::HERE;
    let mut y = r.y;
    // What the hands do is in the text face where the card is wide enough for it.
    let face = if r.w >= 250.0 * s {
        Style::Text
    } else {
        Style::Small
    };
    // (Two actions of one key are one cap.)
    let rows = rows(view, mode, hand).map(|(does, words)| {
        let mut caps: Vec<&str> = Vec::new();
        for action in does {
            let most = if *action == Does::Look { usize::MAX } else { 1 };
            for input in keys::inputs(*action, mode, platform).take(most) {
                let cap = keys::cap_in(input, mode);
                if !caps.contains(&cap) {
                    caps.push(cap);
                }
            }
        }
        (caps, words)
    });
    let column = rows
        .iter()
        .map(|(caps, _)| {
            let wide = |cap: &&str| crate::notice::cap_width(ui, cap) + 3.0 * s;
            caps.iter().map(wide).sum::<f32>() + s
        })
        .fold(r.w * 0.42, f32::max);
    let beside = r.w - column >= 100.0 * s;
    let from = if beside { column } else { 0.0 };
    let line = ui.line_of(face);
    // (The letters on the middle of the caps.)
    let drop = if beside {
        crate::notice::drop_in(ui, face, CAP * s)
    } else {
        (CAP + 1.0) * s
    };
    for (caps, words) in rows {
        let lines = even_lines(ui, face, &words, r.w - from);
        let more = lines.len().saturating_sub(1) as f32 * line;
        let mut x = r.x;
        let level = if beside { more * 0.5 } else { 0.0 };
        for cap in &caps {
            x += ui.keycap_told(x, (y + level).round(), cap) + 3.0 * s;
        }
        for (i, words) in lines.iter().enumerate() {
            let at = y + drop + i as f32 * line;
            ui.text(face, Ink::Bone, r.x + from, at, words);
        }
        y += more + if beside { (CAP + 3.0) * s } else { drop + line };
    }
    y
}

/// `words` in as few lines as fit `wide`, and those as even as they get: "Attack, second /
/// move, guard", not "guard" by itself on the second.
fn even_lines<C: Canvas>(ui: &Ui<'_, C>, face: Style, words: &str, wide: f32) -> Vec<String> {
    let wrap = |wide: f32| ui::wrap_measured(words, wide, |t| ui.measure(face, t));
    let mut lines = wrap(wide);
    loop {
        let widest = |l: &[String]| l.iter().map(|l| ui.measure(face, l)).fold(0.0, f32::max);
        let less = wrap(widest(&lines) - 0.5);
        if less.len() != lines.len() || widest(&less) >= widest(&lines) {
            return lines;
        }
        lines = less;
    }
}

/// What a body carries and does not hold in First Person (START.md 4): the firearm
/// beside a weapon that shoots, or its own weapon beside the firearm, and the shot.
fn carried(arrival: &Arrival, body: &BodyDef) -> Option<String> {
    let thing = arrival.carried.first()?;
    let name = crate::words::item_name(thing);
    let list = arrival
        .shot
        .as_ref()
        .map(Arrival::stack)
        .unwrap_or_default();
    let key = if *thing == body.start.weapon {
        W::UiCreateStyleGunInstead
    } else {
        W::UiCreateStyleGunToo
    };
    Some(say(
        key,
        &[
            ("item", name.as_str().into()),
            ("list", list.as_str().into()),
        ],
    ))
}
