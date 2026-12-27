//! Creation, step 1 (CLIENT.md 4.3, mockup 02): who are you? Eight bodies in a row, the
//! one picked on the stage with what it will hold; on paper who it is and what it starts
//! with, on wood what it is made of, in words and pips. No number, no engine's word. The
//! screen is valid as it opens: a body is picked, and one button leads on. Four of the
//! eight are a woman or a man (BODIES.md 6.10): one face in the row, and a switch over
//! the body on the stage that goes from the one to the other.

use gm_core::build::BodyDef;
use gm_core::matrix::Aspects;
use gm_words::find;

use super::stage::{self, Arrival};
use super::*;

/// The five attributes in the order they are read, by their keys in the words table.
const ATTRIBUTES: [&str; 5] = ["str", "agi", "con", "int", "spr"];

impl Front {
    /// The body on the stage is the picked body's suggested build in the picked style,
    /// holding what that body starts with in that style (`BodyDef::start`, the pack's
    /// `start`): made again whenever either changes, so that nothing of another choice
    /// stays in its hands.
    pub(super) fn dress(&mut self, looks: Looks<'_>) {
        let mode = self.style_now();
        let Some(pack) = self.content.as_ref() else {
            return;
        };
        if self.body >= pack.bodies.len() {
            self.body = 0;
        }
        if self.dressed == Some((self.body, mode)) && self.draft.is_some() {
            return;
        }
        let Some(body) = pack.bodies.get(self.body) else {
            return;
        };
        let aspects = body.element.map_or(Aspects::NONE, Aspects::one);
        self.draft = Build::of_body(
            pack,
            self.body as u16,
            mode,
            body.suggested,
            aspects,
            Vec::new(),
        )
        .ok();
        self.wears = Arrival::of(pack, body, mode, looks).worn(body);
        self.dressed = Some((self.body, mode));
    }

    pub(super) fn create_body<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        looks: Looks<'_>,
    ) -> Action {
        self.ask_content();
        self.dress(looks);
        let s = ui.scale;
        // The strip at the bottom: the row of faces, and under it what is for good.
        let side = if ui.size().0 >= 900.0 * s { 52.0 } else { 40.0 } * s;
        let small = ui.line_of(Style::Small);
        let st = stage::stage(ui, side + ui.line() + 3.0 * s + small);
        stage::steps(ui, st.top, 0);
        let row = Rect::new(st.foot.x, st.foot.y, st.foot.w, side + ui.line());
        let under = Rect::new(st.foot.x, row.y + row.h + 3.0 * s, st.foot.w, small);
        stage::centred(ui, Style::Small, Ink::Dim, under, w(W::BodycardPermanent));
        let empty = self.characters.is_empty();
        let mut picked = None;
        let mut asked = None;
        if let Some(pack) = self.content.as_ref()
            && let Some(body) = pack.bodies.get(self.body)
        {
            asked = body_card(ui, st.left, pack, body, looks, self.about);
            made_of(ui, st.right, body);
            stage::body(ui, st.body);
            picked = faces(ui, row, side, pack, self.body, looks);
            // (After the body, which is pressed to be turned: the switch is over it.)
            if let Some((woman, man)) = pack.forms(self.body as u16) {
                let now = self.body == man as usize;
                let other = form_switch(ui, st.body, now);
                picked = picked.or(other.map(|man_now| if man_now { man } else { woman } as usize));
            }
        } else {
            let inner = ui.plate(Rect::centred(
                ui.size(),
                ui.measure(Style::Text, w(W::UiCreateBodyWaiting)) + 32.0 * s,
                ui.line_of(Style::Text) + 18.0 * s,
            ));
            let words = w(W::UiCreateBodyWaiting);
            stage::centred(ui, Style::Text, Ink::Dim, inner, words);
        }
        if let Some(what) = asked {
            // Asked again, the card is as it was.
            self.about = (self.about != asked).then_some(what);
        }
        // Back to the characters; an account with none has nowhere to go back to but out.
        let (back_id, back) = if empty {
            (id!("create.log_out"), w(W::UiCharactersLogOut))
        } else {
            (id!("create.back"), w(W::UiCreateBodyBack))
        };
        let bh = ui.button_height();
        let bw = ui.measure(Style::Text, back) + 20.0 * s;
        let at = Rect::new(row.x, row.y + (side - bh) * 0.5, bw, bh);
        let leave = ui.button(back_id, at, back) || (!empty && ui.key(Key::Escape));
        let next = w(W::UiCreateBodyNext);
        let (lw, lh) = (stage::lead_width(ui, next), stage::LEAD_H * s);
        let at = Rect::new(row.x + row.w - lw, row.y + (side - lh) * 0.5, lw, lh);
        let off = self.draft.is_none().then_some(w(W::UiCreateBodyWaiting));
        ui.focus_default(&id!("create.next"));
        let mut go = ui.button_lead(&id!("create.next"), at, next, off);
        // Enter that no button took is the screen's own: Next. The arrows go from body
        // to body, round the ends.
        go |= off.is_none() && ui.key(Key::Enter);
        let shown = self.body;
        let mut step = 0;
        if ui.key(Key::Left) || ui.key(Key::Up) {
            step -= 1;
        }
        if ui.key(Key::Right) || ui.key(Key::Down) {
            step += 1;
        }
        if let Some(i) = picked {
            self.body = i;
            // The keyboard goes back to the button that leads on: Enter is Next.
            ui.focus(&id!("create.next"));
        } else if step != 0
            && let Some(pack) = self.content.as_ref()
        {
            self.body = next_face(pack, self.body, step);
        }
        if self.body != shown {
            self.about = None;
        }
        if leave {
            if empty {
                return self.log_out();
            }
            self.screen = Screen::Characters;
            self.notice.clear();
        } else if go {
            self.screen = Screen::Create(CreateStep::Style);
            self.notice.clear();
        }
        Action::None
    }
}

/// The bodies that have a face in the row, in its order: every body but a man, who stands
/// behind his woman's (BODIES.md 6.10).
fn in_the_row(pack: &ContentPack) -> impl Iterator<Item = usize> + '_ {
    (0..pack.bodies.len()).filter(|&i| pack.bodies[i].man_of.is_none())
}

/// The body `step` faces on from the one picked, round the ends: the woman of a body
/// that has two forms, as the row shows it before the switch is pressed.
fn next_face(pack: &ContentPack, at: usize, step: i32) -> usize {
    let row: Vec<usize> = in_the_row(pack).collect();
    let face = pack
        .bodies
        .get(at)
        .and_then(|b| b.man_of)
        .map_or(at, usize::from);
    let i = row.iter().position(|&b| b == face).unwrap_or(0);
    row.get(stepped(i, step, row.len())).copied().unwrap_or(at)
}

/// The two forms of a body that has a man (BODIES.md 6.10), over the body on the stage:
/// the one shown lit. Returns the other when it is picked: whether it is the man.
fn form_switch<C: Canvas>(ui: &mut Ui<'_, C>, room: Rect, man: bool) -> Option<bool> {
    let s = ui.scale;
    let options = [
        ("woman", w(W::UiCreateBodyWoman)),
        ("man", w(W::UiCreateBodyMan)),
    ];
    let wide = options
        .iter()
        .map(|(_, words)| ui.measure(Style::Text, words))
        .fold(0.0, f32::max)
        + 20.0 * s;
    let (wide, high) = ((2.0 * wide).min(room.w), ui.button_height());
    let at = Rect::new(
        (room.x + (room.w - wide) * 0.5).round(),
        room.y + 2.0 * s,
        wide,
        high,
    );
    let mut picked = usize::from(man);
    ui.segmented(&id!("create.form"), at, &options, &mut picked)
        .then_some(picked == 1)
}

/// The faces of the bodies in a row: the one picked lit. Returns the one clicked.
fn faces<C: Canvas>(
    ui: &mut Ui<'_, C>,
    row: Rect,
    side: f32,
    pack: &ContentPack,
    at: usize,
    looks: Looks<'_>,
) -> Option<usize> {
    let s = ui.scale;
    // A face a body: the cell of a body that has two forms shows the one picked, the
    // woman until then. (Its id is hers either way: it is one place in the row.)
    let shown: Vec<(usize, usize)> = in_the_row(pack)
        .map(|woman| {
            let man = pack.man(woman as u16).map(usize::from);
            (woman, man.filter(|&m| m == at).unwrap_or(woman))
        })
        .collect();
    // A cell is as wide as its face or its name, whichever is wider: no name runs into
    // its neighbour's. (The wider of two forms' names: the row stays where it is.)
    let widths: Vec<f32> = shown
        .iter()
        .map(|&(woman, _)| {
            let man = pack.man(woman as u16).map(usize::from);
            [Some(woman), man]
                .into_iter()
                .flatten()
                .map(|b| ui.text_width(&pack.bodies[b].name) + 4.0 * s)
                .fold(side, f32::max)
        })
        .collect();
    let cells = stage::row_of(row, &widths, side + ui.line(), 3.0 * s);
    let mut picked = None;
    for (&(woman, i), cell) in shown.iter().zip(cells) {
        let body = &pack.bodies[i];
        let face = looks.portrait(Some(&body.key), body.frame);
        // Who it is, in a line, beside the pointer that rests on the face.
        let who = find("body", &body.key, "who").unwrap_or("");
        let tip = || {
            if who.is_empty() {
                Vec::new()
            } else {
                vec![(who.to_string(), ui::TEXT)]
            }
        };
        if ui.picture_box(
            Id::of("create.body", &pack.bodies[woman].key),
            cell,
            face.as_deref().unwrap_or(""),
            &body.name,
            i == at,
            None,
            &tip,
        ) {
            picked = Some(i);
        }
    }
    picked
}

/// The card on paper, left of the body: as tall as what it says, with as much as fits.
/// `about`: the thing it was asked about. Returns the one a press asks about now.
fn body_card<C: Canvas>(
    ui: &mut Ui<'_, C>,
    room: Rect,
    pack: &ContentPack,
    body: &BodyDef,
    looks: Looks<'_>,
    about: Option<&'static str>,
) -> Option<&'static str> {
    let pad = 10.0 * ui.scale;
    let inner = Rect::new(0.0, 0.0, room.w - 2.0 * pad, 0.0);
    let (detail, high) = stage::most_that_fits(5, room.h - 2.0 * pad, |d| {
        ui.dry_run(|dry| {
            body_words(dry, inner, pack, body, looks, (d, about));
        })
        .1
    });
    ui.paper(Rect::new(room.x, room.y, room.w, high + 2.0 * pad));
    let at = Rect::new(room.x + pad, room.y + pad, inner.w, high);
    body_words(ui, at, pack, body, looks, (detail, about))
}

/// What the card says: the body's name, who it is, what it starts with, its element.
/// `detail` 5 is all of it, 4 a smaller name, 3 leaves the lines of what is held out, 2 halves
/// the gaps, 1 leaves the element's line out (it may be changed, the body and its skill may
/// not: "Fade" alone tells nobody what is taken for good), 0 the skill's as well. A line that
/// is left out is said when its row is pressed (`about`), in the room of who the body is,
/// which has been read.
fn body_words<C: Canvas>(
    ui: &mut Ui<'_, C>,
    r: Rect,
    pack: &ContentPack,
    body: &BodyDef,
    looks: Looks<'_>,
    (detail, about): (u8, Option<&'static str>),
) -> Option<&'static str> {
    let s = ui.scale;
    let head = if detail >= 5 {
        Style::Display
    } else {
        Style::Title
    };
    let gap = if detail <= 2 { s } else { 2.0 * s };
    // (What `thing` leaves under itself is three dots.)
    let closer = if detail <= 2 { 2.0 * s } else { 0.0 };
    let mut y = r.y;
    ui.text(head, Ink::Bone, r.x, y, &body.name);
    y += ui.line_of(head) + gap;
    let lines = detail >= 4;
    let mut asked = None;
    if lines || about.is_none() {
        y += stage::para(ui, Style::Text, Ink::Bone, Rect { y, ..r }, &body.blurb) + 2.0 * gap;
    }
    stage::rule(ui, r, y);
    y += 2.0 * gap + s;
    ui.text(Style::Head, Ink::Gold, r.x, y, w(W::UiCreateBodyStarts));
    y += ui.line_of(Style::Head) + gap;
    let mut row = |ui: &mut Ui<'_, C>,
                   (key, room): (&'static str, bool),
                   y: f32,
                   icon: (Option<&str>, &str),
                   name: &str,
                   line: Option<&str>| {
        let line = line.filter(|l| !l.is_empty());
        // (One that was asked stays one to press: without who the body is there may be room
        // for its line anyway, and there would be no way back.)
        let pressed = about == Some(key) && !lines;
        if line.is_none() || (room && !pressed) {
            return stage::thing(ui, Rect { y, ..r }, icon, name, line) - closer;
        }
        let mark = 14.0 * s;
        let room = Rect::new(r.x, y, r.w - mark - 4.0 * s, r.h);
        let high = stage::thing(ui, room, icon, name, line.filter(|_| pressed)) - closer;
        let at = Rect::new(r.x + r.w - mark, y + 3.0 * s, mark, mark);
        stage::question(ui, at, pressed);
        let id = Id::of("create.about", key);
        if ui.pressed_on(&id, Rect::new(r.x, y, r.w, high - 1.0 * s), name) {
            asked = Some(key);
        }
        high
    };
    let start = &body.start;
    for (key, template) in [("weapon", &start.weapon), ("off", &start.off)] {
        if template.is_empty() {
            continue;
        }
        let name = crate::words::item_name(template);
        let line = find("item", template, "line");
        let icon = looks.item(template);
        y += row(ui, (key, lines), y, (icon.as_deref(), "item"), &name, line);
    }
    if let Some(def) = pack.abilities.get(body.skill as usize) {
        let name = crate::words::ability_name(&def.key, &def.ability.name);
        let name = say(W::BodycardSkill, &[("ability", name.as_str().into())]);
        let line = find("ability", &def.key, "line");
        let icon = looks.ability(&def.key);
        let said = ("skill", detail >= 1);
        y += row(ui, said, y, (icon.as_deref(), "skill"), &name, line);
    }
    y += gap - s;
    stage::rule(ui, r, y);
    y += 2.0 * gap + s;
    let (icon, name) = match body.element {
        Some(e) => {
            let name = find("element", e.name(), "name").unwrap_or("");
            (
                Some(format!("elem_{}", e.name())),
                say(W::UiCreateBodyElement, &[("element", name.into())]),
            )
        }
        None => (None, w(W::UiCreateBodyElementNone).to_string()),
    };
    // (What an element does for this body, with what it starts with: a body's own row, held
    // to the content by a test.)
    let line = find("body", &body.key, "element");
    let said = ("element", detail >= 2);
    row(ui, said, y, (icon.as_deref(), "spell"), &name, line);
    asked
}

/// The panel on wood, right of the body: what it is made of, and how it fights best.
fn made_of<C: Canvas>(ui: &mut Ui<'_, C>, room: Rect, body: &BodyDef) {
    let pad = 10.0 * ui.scale;
    let inner = Rect::new(0.0, 0.0, room.w - 2.0 * pad, 0.0);
    let (detail, high) = stage::most_that_fits(2, room.h - 2.0 * pad, |d| {
        ui.dry_run(|dry| {
            made_of_words(dry, inner, body, d);
        })
        .1
    });
    ui.panel(Rect::new(room.x, room.y, room.w, high + 2.0 * pad), "");
    let at = Rect::new(room.x + pad, room.y + pad, inner.w, high);
    made_of_words(ui, at, body, detail);
}

/// Five attributes as words and pips (from the body's floors: `stage::pips_of`), what it
/// is good and weak at, and how it wants to be played. `detail` 2 says what each
/// attribute is for, 1 leaves that out, 0 leaves the good and the weak out as well.
fn made_of_words<C: Canvas>(ui: &mut Ui<'_, C>, r: Rect, body: &BodyDef, detail: u8) {
    let s = ui.scale;
    let mut y = r.y;
    ui.text(Style::Head, Ink::Gold, r.x, y, w(W::UiCreateBodyMadeOf));
    y += ui.line_of(Style::Head) + 3.0 * s;
    let line = ui.line_of(Style::Text);
    let small = ui.line_of(Style::Small);
    let pips_w = 5.0 * 14.0 * s + 4.0 * 2.0 * s;
    let word_w = (1..=5)
        .map(|n| ui.measure(Style::Small, stage::level(n)))
        .fold(0.0, f32::max);
    let pips_x = r.x + r.w - word_w - 5.0 * s - pips_w;
    for (key, floor) in ATTRIBUTES.iter().zip(body.floors.as_array()) {
        let name = find("attribute", key, "name").unwrap_or("");
        ui.text(Style::Text, Ink::Bone, r.x, y, name);
        let n = stage::pips_of(floor);
        ui.pips(Rect::new(pips_x, y, pips_w, line - 3.0 * s), n, 5);
        let level = stage::level(n);
        let at = pips_x + pips_w + 5.0 * s;
        ui.text(Style::Small, Ink::Dim, at, y + 2.0 * s, level);
        y += line;
        if detail >= 2 {
            let what = find("attribute", key, "line").unwrap_or("");
            y += stage::para(ui, Style::Small, Ink::Dim, Rect { y, ..r }, what);
        }
        y += 2.0 * s;
    }
    if detail >= 1 {
        y += 2.0 * s;
        let half = ((r.w - 8.0 * s) * 0.5).floor();
        let mut high: f32 = 0.0;
        for (i, (head, ink, field)) in [
            (w(W::BodycardGood), Ink::Good, "good"),
            (w(W::BodycardWeak), Ink::Bad, "weak"),
        ]
        .into_iter()
        .enumerate()
        {
            let col = Rect::new(r.x + i as f32 * (half + 8.0 * s), y, half, 0.0);
            ui.text(Style::Small, ink, col.x, col.y, head);
            let mut used = small;
            for n in 0..3 {
                let Some(what) = find("body", &body.key, &format!("{field}.{n}")) else {
                    break;
                };
                let at = Rect { y: y + used, ..col };
                used += stage::para(ui, Style::Small, Ink::Bone, at, what);
            }
            high = high.max(used);
        }
        y += high + 2.0 * s;
    }
    y += 2.0 * s;
    stage::rule(ui, r, y);
    y += 5.0 * s;
    y += stage::para(
        ui,
        Style::Small,
        Ink::Dim,
        Rect { y, ..r },
        w(W::UiCreateBodyPointsNote),
    ) + 3.0 * s;
    stage::rule(ui, r, y);
    y += 5.0 * s;
    ui.text(Style::Head, Ink::Gold, r.x, y, w(W::UiCreateBodyFights));
    y += ui.line_of(Style::Head) + 2.0 * s;
    let play = find("body", &body.key, "play").unwrap_or("");
    stage::para(ui, Style::Text, Ink::Bone, Rect { y, ..r }, play);
}
