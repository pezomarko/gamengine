//! The account's characters (CLIENT.md 4.2): the stage of creation's first step with the
//! characters in place of the bodies. The one picked stands in the middle as the zone
//! draws it; on paper who it is, whether the rite has bound it, the stage it stands at
//! and where it was last; on wood the journey, stage by stage. Play leads on.

use gm_words::find;

use super::stage;
use super::*;
use crate::ui::{Seen, SeenKind};

impl Front {
    pub(super) fn characters<C: Canvas>(&mut self, ui: &mut Ui<'_, C>, looks: Looks<'_>) -> Action {
        self.ask_content();
        let s = ui.scale;
        let side = if ui.size().0 >= 900.0 * s { 52.0 } else { 40.0 } * s;
        let line = ui.line_of(Style::Text);
        let st = stage::stage(ui, side + ui.line() + 3.0 * s + line);
        let row = Rect::new(st.foot.x, st.foot.y, st.foot.w, side + ui.line());
        let under = Rect::new(st.foot.x, row.y + row.h + 3.0 * s, st.foot.w, line);
        let free = !self.waiting();
        let any = !self.characters.is_empty();
        // One that is played in another window is played here instead by the same button.
        let elsewhere = self.picked_elsewhere();
        let play = if elsewhere {
            w(W::UiCharactersPlayHere)
        } else {
            w(W::UiCharactersPlay)
        };
        let (lw, lh) = (stage::lead_width(ui, play), stage::LEAD_H * s);
        let mut clicked = None;
        if let Some(c) = self.characters.get(self.picked) {
            let elsewhere = self.picked_elsewhere();
            character_card(ui, st.left, self.content.as_ref(), c, looks, elsewhere);
            if let Some(pack) = self.content.as_ref() {
                journey(ui, st.right, pack, c);
            }
            stage::body(ui, st.body);
            clicked = self.faces(ui, row, (side, lw), looks);
        } else {
            let words = if self.waiting() {
                w(W::UiCharactersAsking)
            } else {
                w(W::UiCharactersNone)
            };
            stage::centred(ui, Style::Text, Ink::Dim, row, words);
        }
        let bar = self.bar(ui, st.top);
        let at = Rect::new(row.x + row.w - lw, row.y + (side - lh) * 0.5, lw, lh);
        let off = if any {
            self.busy_reason()
        } else {
            Some(w(W::UiCharactersNone))
        };
        ui.focus_default(&id!("roster.play"));
        let mut go = ui.button_lead(&id!("roster.play"), at, play, off);
        // Enter that no button took is the screen's own: Play. The arrows go to the
        // next or the previous character, round the ends.
        go |= free && any && ui.key(Key::Enter);
        let mut step = 0;
        if ui.key(Key::Left) || ui.key(Key::Up) {
            step -= 1;
        }
        if ui.key(Key::Right) || ui.key(Key::Down) {
            step += 1;
        }
        if let Some(i) = clicked {
            self.picked = i;
            ui.focus(&id!("roster.play"));
        } else if step != 0 && any {
            self.picked = stepped(self.picked, step, self.characters.len());
        }
        let line = Rect::new(under.x, under.y, under.w - lw, under.h);
        if elsewhere && !self.waiting() && self.notice.is_empty() {
            let words = w(W::UiCharactersElsewhere);
            stage::para(ui, Style::Text, Ink::Gold, line, words);
        } else {
            self.notice_line(ui, line);
        }
        match bar {
            Bar::New => {
                self.screen = Screen::Create(CreateStep::Body);
                self.notice.clear();
            }
            Bar::LogOut => return self.log_out(),
            Bar::Quit => return Action::Quit,
            Bar::None => {}
        }
        if go && let Some(c) = self.characters.get(self.picked) {
            let id = c.id;
            if self.picked_elsewhere() {
                self.play_here(id);
            } else {
                self.play(id);
            }
        }
        Action::None
    }

    /// The strip at the top: whose these are, and what else an account can do.
    fn bar<C: Canvas>(&self, ui: &mut Ui<'_, C>, top: Rect) -> Bar {
        let s = ui.scale;
        ui.plate(top);
        let ty = top.y + (top.h - ui.line_of(Style::Title)) * 0.5 + 1.0 * s;
        ui.text(
            Style::Title,
            Ink::Gold,
            top.x + 8.0 * s,
            ty.round(),
            w(W::UiCharactersTitle),
        );
        let free = !self.waiting();
        // An account has room for so many, and none can be deleted yet.
        let room = (self.characters.len() as i64) < MAX_CHARACTERS_PER_ACCOUNT;
        let new_off = if !room {
            Some(w(W::UiCharactersRoom))
        } else {
            self.busy_reason()
        };
        let bh = ui.button_height();
        let mut x = top.x + top.w - 4.0 * s;
        let mut place = |ui: &mut Ui<'_, C>, words: &str| {
            let bw = ui.measure(Style::Text, words) + 20.0 * s;
            x -= bw;
            let at = Rect::new(x, top.y + (top.h - bh) * 0.5, bw, bh);
            x -= 4.0 * s;
            at
        };
        let mut out = Bar::None;
        // A browser's tab is closed by the browser.
        if cfg!(not(target_arch = "wasm32")) {
            let quit = w(W::UiMenuQuit);
            let at = place(ui, quit);
            if ui.button(id!("roster.quit"), at, quit) {
                out = Bar::Quit;
            }
        }
        let log_out = w(W::UiCharactersLogOut);
        let at = place(ui, log_out);
        if ui.button_if(id!("roster.log_out"), at, log_out, free) {
            out = Bar::LogOut;
        }
        let new = w(W::UiCharactersNew);
        let at = place(ui, new);
        if ui.button_or(id!("roster.new_character"), at, new, new_off) {
            out = Bar::New;
        }
        out
    }

    /// The characters' faces in a row, the one picked lit. Returns the one clicked.
    fn faces<C: Canvas>(
        &self,
        ui: &mut Ui<'_, C>,
        row: Rect,
        (side, lead): (f32, f32),
        looks: Looks<'_>,
    ) -> Option<usize> {
        let s = ui.scale;
        let pack = self.content.as_ref();
        // The row leaves the button that leads on (`lead` wide) its room at the right.
        let lead = (lead + 12.0 * s).max(130.0 * s);
        let room = Rect::new(row.x, row.y, row.w - lead, row.h);
        // A face's cell is as wide as its name where the row has the room for all of them
        // (as creation's is), else as wide as the face, and the name is cut.
        let mut widths: Vec<f32> = self
            .characters
            .iter()
            .map(|c| (ui.measure(Style::Text, &c.name) + 2.0 * s).max(side))
            .collect();
        let gaps = 4.0 * s * widths.len().saturating_sub(1) as f32;
        if widths.iter().sum::<f32>() + gaps > room.w {
            widths.fill(side);
        }
        let cells = stage::row_of(room, &widths, side + ui.line(), 4.0 * s);
        let mut clicked = None;
        for (i, (c, cell)) in self.characters.iter().zip(cells).enumerate() {
            let body = pack.and_then(|p| c.build.body_def(p));
            let face = looks.portrait(body.map(|b| b.key.as_str()), c.build.frame);
            // Its name under its face, as much of it as the cell holds.
            let label = ui.fit_text(cell.w, &c.name);
            if ui.picture_box(
                Id::of("roster.character", &c.name),
                cell,
                face.as_deref().unwrap_or(""),
                &label,
                i == self.picked,
                None,
                &Vec::new,
            ) {
                clicked = Some(i);
            }
        }
        clicked
    }

    /// End the session here and at the hub, and show the login.
    pub(super) fn log_out(&mut self) -> Action {
        let session = self.session();
        // Nobody waits for the answer: the session is gone here either way. Nor for
        // anything else that was being asked.
        let _ = self.hub.call(PlayerRequest::Logout { session });
        self.account = None;
        self.characters.clear();
        self.elsewhere = None;
        self.left = false;
        self.wait = None;
        self.retry = None;
        (self.zones_asked, self.begin) = (None, None);
        self.busy = "";
        self.screen = Screen::Login;
        self.notice.clear();
        Action::Session(None)
    }
}

/// What the strip at the top asked for.
enum Bar {
    None,
    New,
    LogOut,
    Quit,
}

/// The card on paper, left of the character: as tall as what it says.
fn character_card<C: Canvas>(
    ui: &mut Ui<'_, C>,
    room: Rect,
    pack: Option<&ContentPack>,
    c: &CharacterSummary,
    looks: Looks<'_>,
    elsewhere: bool,
) {
    let pad = 10.0 * ui.scale;
    let inner = Rect::new(0.0, 0.0, room.w - 2.0 * pad, 0.0);
    let (_, high) = ui.dry_run(|dry| {
        character_words(dry, inner, pack, c, looks, elsewhere);
    });
    let high = high.min(room.h - 2.0 * pad);
    ui.paper(Rect::new(room.x, room.y, room.w, high + 2.0 * pad));
    let at = Rect::new(room.x + pad, room.y + pad, inner.w, high);
    character_words(ui, at, pack, c, looks, elsewhere);
}

/// Who a character is: its name, its body and style, whether it is bound, the stage it
/// stands at, where it was last and for how long it was played, what is in its hands.
fn character_words<C: Canvas>(
    ui: &mut Ui<'_, C>,
    r: Rect,
    pack: Option<&ContentPack>,
    c: &CharacterSummary,
    looks: Looks<'_>,
    elsewhere: bool,
) {
    let s = ui.scale;
    let small = ui.line_of(Style::Small);
    let mut y = r.y;
    // A name from a person is in the head face (the title faces lack letters).
    y += stage::para(ui, Style::Head, Ink::Bone, Rect { y, ..r }, &c.name);
    let what = say(
        W::UiCharactersWhat,
        &[
            ("body", class_name(pack, &c.build).as_str().into()),
            ("style", stage::style_name(c.build.mode).into()),
        ],
    );
    if pack.is_some() {
        y += stage::para(ui, Style::Text, Ink::Dim, Rect { y, ..r }, &what);
    }
    y += 3.0 * s;
    stage::rule(ui, r, y);
    y += 5.0 * s;
    let (state, line) = if c.journey.bound {
        (w(W::UiCharactersStateBound), w(W::BindingBoundLine))
    } else {
        (w(W::UiCharactersStateUnbound), w(W::BindingUnboundLine))
    };
    ui.text(Style::Head, Ink::Gold, r.x, y, state);
    y += ui.line_of(Style::Head);
    y += stage::para(ui, Style::Small, Ink::Dim, Rect { y, ..r }, line) + 3.0 * s;
    if let Some(pack) = pack.filter(|p| !p.stages.is_empty()) {
        let (words, task) = match pack.current_stage(&c.journey.passed) {
            Some((i, stage)) => (
                say(
                    W::UiCharactersStage,
                    &[
                        ("n", pack.in_part(i).0.into()),
                        ("max", pack.in_part(i).1.into()),
                        ("stage", stage_name(stage).into()),
                    ],
                ),
                find("stage", &stage.key, "do").unwrap_or(&stage.task),
            ),
            None => (w(W::UiCharactersWalked).to_string(), ""),
        };
        y += stage::para(ui, Style::Text, Ink::Bone, Rect { y, ..r }, &words);
        y += stage::para(ui, Style::Small, Ink::Dim, Rect { y, ..r }, task);
    }
    y += 3.0 * s;
    stage::rule(ui, r, y);
    y += 5.0 * s;
    let place = match &c.last_zone {
        _ if elsewhere => w(W::UiCharactersPlaying).to_string(),
        Some(zone) => say(
            W::UiCharactersHere,
            &[("the", crate::words::place(zone).1.into())],
        ),
        None => w(W::UiCharactersNotYet).to_string(),
    };
    y += stage::para(ui, Style::Text, Ink::Bone, Rect { y, ..r }, &place);
    let time = played(c.play_seconds);
    ui.text(Style::Small, Ink::Dim, r.x, y, &time);
    y += small + 4.0 * s;
    let (hand, off) = (&c.worn[0], &c.worn[1]);
    let name = |t: &String| crate::words::item_name(t);
    let holds = match (hand.is_empty(), off.is_empty()) {
        (true, true) => w(W::UiCharactersEmptyHanded).to_string(),
        (false, true) => say(
            W::UiCharactersInHand,
            &[("item", name(hand).as_str().into())],
        ),
        (true, false) => say(
            W::UiCharactersInHand,
            &[("item", name(off).as_str().into())],
        ),
        (false, false) => say(
            W::UiCharactersInHands,
            &[
                ("a", name(hand).as_str().into()),
                ("b", name(off).as_str().into()),
            ],
        ),
    };
    let held = if hand.is_empty() { off } else { hand };
    let icon = looks.item(held);
    stage::thing(ui, Rect { y, ..r }, (icon.as_deref(), "item"), &holds, None);
}

/// A stage's name: the table's, else the pack's own (a hub with newer content).
fn stage_name(stage: &gm_core::build::StageDef) -> &str {
    find("stage", &stage.key, "name").unwrap_or(&stage.name)
}

/// The panel on wood, right of the character: the journey's stages in their order, the
/// ones behind it ticked, the one it stands at marked and lit. The count is the pack's.
fn journey<C: Canvas>(ui: &mut Ui<'_, C>, room: Rect, pack: &ContentPack, c: &CharacterSummary) {
    if pack.stages.is_empty() {
        return;
    }
    let s = ui.scale;
    let pad = 10.0 * s;
    let row = ui.line_of(Style::Text) + 3.0 * s;
    let high = (ui.line_of(Style::Head) + 4.0 * s + pack.stages.len() as f32 * row)
        .min(room.h - 2.0 * pad);
    ui.panel(Rect::new(room.x, room.y, room.w, high + 2.0 * pad), "");
    let (x, mut y) = (room.x + pad, room.y + pad);
    ui.text(Style::Head, Ink::Gold, x, y, w(W::UiCharactersJourney));
    y += ui.line_of(Style::Head) + 4.0 * s;
    let here = pack.current_stage(&c.journey.passed).map(|(i, _)| i);
    for (i, stage) in pack.stages.iter().enumerate() {
        if y + row > room.y + pad + high + 0.5 {
            break;
        }
        let done = c.journey.passed.contains(&stage.trial);
        let (mark, ink) = match (done, here == Some(i)) {
            (true, _) => (Some("mark_done"), Ink::Dim),
            (false, true) => (Some("mark_here"), Ink::Bone),
            _ => (None, Ink::Off),
        };
        // (The mark's middle on the middle of the name's letters.)
        let mark_y = (y + ui.ascent() * 0.5 - 6.0 * s).round();
        let at = Rect::new(x, mark_y, 12.0 * s, 12.0 * s);
        if let Some(mark) = mark
            && ui.canvas.image(at.x, at.y, at.w, at.h, mark, [1.0; 4])
        {
            ui.saw(Seen {
                kind: SeenKind::Image,
                text: mark.into(),
                rect: at,
                ..Seen::default()
            });
        }
        ui.text(Style::Text, ink, x + 18.0 * s, y, stage_name(stage));
        y += row;
    }
}
