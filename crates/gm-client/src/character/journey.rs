//! The journey's tab (mockup 13): the stages as a record, in the order they are walked:
//! done, now, later; what each asks and what it gives; and the way to one. The stages and
//! what they open are the pack's (`journey.toml`), where the character stands is the
//! zone's word (`Journey`): the same two things the HUD's tracker reads.

use gm_core::build::StageDef;
use gm_words::order::stage_gone;
use gm_words::{Arg, W, find, num, say, w};

use super::window::{MyCharacter, SheetAction, SheetView};
use crate::id;
use crate::journey_map::{State, Walk, stage_name};
use crate::keys::{self, Action};
use crate::ui::{self, Canvas, Column, IconState, Ink, ListEvent, Rect, Row, Style, Ui};

/// A stage's row, in dots.
const ROW: f32 = 30.0;

impl SheetView<'_> {
    /// The journey as the map says it too (`journey_map::Walk`).
    fn walk(&self) -> Walk<'_> {
        Walk {
            pack: self.pack,
            journey: self.journey,
            struck: self.struck,
            build: self.build,
            worn: self.worn,
        }
    }
}

impl MyCharacter {
    pub(super) fn journey<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        inner: Rect,
        v: &SheetView<'_>,
    ) -> SheetAction {
        let s = ui.scale;
        let stages = &v.pack.stages;
        let walk = v.walk();
        let now = walk.now();
        let mut picked = self
            .stage
            .or(now)
            .unwrap_or(0)
            .min(stages.len().saturating_sub(1));
        let mut col = Column::new(inner, 0.0);
        let top = col.take(ui.line_of(Style::Text) + 5.0 * s);
        let foot = col.take_bottom(ui.button_height() + ui.line_of(Style::Small) + 10.0 * s);
        let list = col.rest();
        if self.page > 0 {
            let first = self.page == 1;
            let title = if first {
                W::QuestionsTitle
            } else {
                W::QuestionsMore
            };
            ui.text(Style::Text, Ink::Gold, top.x, top.y, w(title));
            questions(ui, list, v, first);
            ui.rule(Rect::new(foot.x, foot.y, foot.w, s));
            self.page_button(ui, &mut Row::new(buttons_row(ui, foot), 6.0 * s), v);
            return SheetAction::None;
        }
        head(ui, top, v, picked);
        let id = id!("sheet.stage");
        let (rows, event) = ui.rows(&id, list, stages.len(), ROW * s, &mut picked);
        if event != ListEvent::None {
            self.stage = Some(picked);
        }
        for (i, at) in rows {
            // A rule where a part begins (START.md 5, "Stages in parts").
            if i > 0 && stages[i].part != stages[i - 1].part {
                ui.rule(Rect::new(at.x, at.y, at.w, s));
            }
            row(ui, at, &stages[i], walk.state(i), v);
        }
        match stages.get(picked) {
            Some(stage) => self.foot(ui, foot, (picked, stage), v),
            None => SheetAction::None,
        }
    }

    /// Under the list: what the picked stage asks, across the tab; under it how it is won,
    /// where its trial asks for an own part of the fight (the pack's number), and the ways from
    /// here: to the givers' quests, to the map, to the stage. (Until TB-221 the two lines
    /// stood beside the buttons; beside three the longest line had no room.)
    fn foot<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        at: Rect,
        (index, stage): (usize, &StageDef),
        v: &SheetView<'_>,
    ) -> SheetAction {
        let s = ui.scale;
        let walk = v.walk();
        ui.rule(Rect::new(at.x, at.y, at.w, s));
        let mut row = Row::new(buttons_row(ui, at), 6.0 * s);
        let mut action = SheetAction::None;
        self.page_button(ui, &mut row, v);
        let (style, platform) = (v.hands.style, v.hands.platform);
        // Half a button under the inventory's window is no button.
        let cut = |r: Rect| v.dock.is_some_and(|x| r.x < x && r.x + r.w > x);
        if keys::screen_key(Action::OpenJourney).is_some() {
            let words = w(W::UiMeMap);
            // (Under a finger the map is behind the objective's paper: that is no key's name.)
            let cap = match platform {
                keys::Platform::Touch => "",
                _ => keys::cap(Action::OpenJourney, style, platform),
            };
            let cap_w = match cap.is_empty() {
                true => 0.0,
                false => ui.cap_width(cap) + 6.0 * s,
            };
            let r = row.take_right(ui.measure(Style::Text, words) + 20.0 * s + cap_w);
            let r = r.centre_in(r.w, ui.button_height());
            if !cut(r) && ui.button_key(&id!("sheet.map"), r, words, cap, None) {
                action = SheetAction::Open(Action::OpenJourney);
            }
        }
        if v.ways {
            let words = w(W::UiMeShowWay);
            let r = row.take_right(ui.measure(Style::Text, words) + 20.0 * s);
            let r = r.centre_in(r.w, ui.button_height());
            let off = walk.way_off(index);
            if !cut(r) && ui.button_or(id!("sheet.way"), r, words, off.as_deref()) {
                action = SheetAction::ShowWay(stage.key.clone());
            }
        }
        // What makes it one's own (START.md 5).
        let said = match walk.now() {
            None => w(W::JourneyNothingLeft).to_string(),
            Some(_) => walk.part_rule(stage).unwrap_or_default(),
        };
        // What the picked stage asks, with the place when it is elsewhere, and under it
        // how it is won.
        let rest = row.rest();
        let lost = v.lost.get(index).copied().flatten();
        let task = match lost {
            Some(why) => Some(stage_gone(&stage.key, why)),
            None => crate::words::objective(&stage.key, &stage.zone, v.zone),
        };
        let task = task.as_deref().unwrap_or(&stage.task);
        let ink = if walk.passed(stage) {
            Ink::Dim
        } else {
            Ink::Bone
        };
        ui.text(Style::Small, ink, at.x, at.y + 4.0 * s, task);
        let y = rest.y + ((rest.h - ui.line_of(Style::Small)) * 0.5).round();
        ui.text(Style::Small, Ink::Dim, rest.x, y, &said);
        action
    }
}

/// The foot's row of buttons: under a line of words, at the bottom of `foot`.
fn buttons_row<C: Canvas>(ui: &Ui<'_, C>, foot: Rect) -> Rect {
    let s = ui.scale;
    let y = foot.y + 6.0 * s + ui.line_of(Style::Small);
    Rect::new(foot.x, y, foot.w, ui.button_height())
}

impl MyCharacter {
    /// The button at the right of the foot that turns the tab's pages (START.md 5, "What a
    /// player sees", "Any giver's quests"): the stages, the first giver's quests, the other
    /// givers' where the pack has any, the stages again. It names the page it turns to.
    fn page_button<C: Canvas>(&mut self, ui: &mut Ui<'_, C>, row: &mut Row, v: &SheetView<'_>) {
        let s = ui.scale;
        let first = v.pack.quests.first().map(|q| &q.giver);
        let others = v.pack.quests.iter().any(|q| Some(&q.giver) != first);
        let next = match self.page {
            0 => 1,
            1 if others => 2,
            _ => 0,
        };
        let words = w(match next {
            0 => W::QuestionsStages,
            1 => W::QuestionsShow,
            _ => W::QuestionsMore,
        });
        let r = row.take_right(ui.measure(Style::Text, words) + 20.0 * s);
        let r = r.centre_in(r.w, ui.button_height());
        let cut = v.dock.is_some_and(|x| r.x < x && r.x + r.w > x);
        if !cut && ui.button(id!("sheet.questions"), r, words) {
            self.page = next;
        }
    }
}

/// The table's first giver's quests (`first`: brother Toma's six), or the other givers', in
/// the table's order (START.md 5): each with its cell's name (the first giver's) or its giver's
/// name (the others') over where it stands for this character, as the HUD works it out from the
/// same sheet and journey.
fn questions<C: Canvas>(ui: &mut Ui<'_, C>, at: Rect, v: &SheetView<'_>, first: bool) {
    use crate::quests::{Stands, cell_name, heard, stage_name, stands, todo};
    let s = ui.scale;
    let sheet = gm_core::build::Sheet::wearing(v.build.clone(), v.worn.clone(), v.pack, 0);
    let passed = v.journey.map_or(&[][..], |j| j.passed.as_slice());
    let mut col = Column::new(at, 0.0);
    let giver = v.pack.quests.first().map(|q| &q.giver);
    let page = v
        .pack
        .quests
        .iter()
        .filter(|q| (Some(&q.giver) == giver) == first);
    for (i, q) in page.enumerate() {
        let r = col.take(ROW * s);
        let (said, ink) = match stands(v.pack, &sheet, passed, q) {
            // With the letter it lit, where it lights one.
            Stands::Answered => match find("quest", &q.key, "letter") {
                Some(name) => (
                    say(W::QuestionsStateAnswered, &[("name", name.into())]),
                    Ink::Good,
                ),
                None => (w(W::JourneyStateDone).to_string(), Ink::Good),
            },
            // (What to do, or of a quest of parts all in, the way back to its giver; another
            // giver's not heard on this client: that he has something to ask, TB-309.)
            Stands::Open(_) | Stands::Return if !first && !v.heard.contains(&heard(&q.key)) => {
                let who = find("person", &q.giver, "name").unwrap_or_default();
                (
                    say(W::QuestionsStateUnheard, &[("who", who.into())]),
                    Ink::Bone,
                )
            }
            Stands::Open(_) | Stands::Return => (
                todo(v.pack, &sheet, passed, &q.key, None).unwrap_or_default(),
                Ink::Bone,
            ),
            Stands::Later(after) => {
                let stage = stage_name(v.pack, after);
                (
                    say(W::QuestionsStateLater, &[("stage", stage.into())]),
                    Ink::Off,
                )
            }
            Stands::Empty => (w(W::QuestionsStateEmpty).to_string(), Ink::Off),
        };
        let mark = Rect::new(r.x + 7.0 * s, r.y + 7.0 * s, 16.0 * s, 16.0 * s);
        match ink {
            Ink::Good => {
                let (x, y, side) = (mark.x + 2.0 * s, mark.y + 2.0 * s, 12.0 * s);
                ui.canvas.image(x, y, side, side, "mark_done", [1.0; 4]);
            }
            Ink::Bone => {
                let (x, y, side) = (mark.x + 3.0 * s, mark.y + 3.0 * s, 10.0 * s);
                ui.canvas
                    .image(x, y, side, side, "mark_here", ui::palette::GOLD);
            }
            _ => {
                ui.icon(mark, None, "item", IconState::Locked);
            }
        }
        let x = r.x + 32.0 * s;
        let name_ink = if ink == Ink::Off { Ink::Off } else { Ink::Bone };
        // (Another giver's quest by its own name, and beside it in the quieter ink who gives
        // it: two quests of one giver must not read alike.)
        let head = match first {
            true => q.cell().map_or("", cell_name),
            false => find("quest", &q.key, "name").unwrap_or_default(),
        };
        ui.text(Style::Head, name_ink, x, r.y, head);
        if !first {
            let who = find("person", &q.giver, "name").unwrap_or_default();
            let bx = x + ui.measure(Style::Head, head) + 10.0 * s;
            let by = r.y + ui.line_of(Style::Head) - ui.line_of(Style::Small) - 2.0 * s;
            ui.text(Style::Small, Ink::Dim, bx, by, who);
        }
        ui.text(Style::Small, ink, x, r.y + ui.line_of(Style::Head), &said);
        ui.saw(ui::Seen {
            id: Some(ui::Id::n("sheet.question", i + 1)),
            text: said,
            rect: r,
            style: Style::Small,
            ..ui::Seen::default()
        });
    }
}

/// The tab's head: the name of the picked stage's part (the journey's, or another's:
/// START.md 5, "Stages in parts"), and how many of its stages are done, in a number and a
/// bar.
fn head<C: Canvas>(ui: &mut Ui<'_, C>, at: Rect, v: &SheetView<'_>, picked: usize) {
    let s = ui.scale;
    let stages = &v.pack.stages;
    let part = stages.get(picked).map_or("", |st| st.part.as_str());
    let title = match part {
        "" => W::JourneyTitle,
        _ => W::JourneyPartValley,
    };
    ui.text(Style::Text, Ink::Gold, at.x, at.y, w(title));
    let walk = v.walk();
    let of_it: Vec<&StageDef> = stages.iter().filter(|st| st.part == part).collect();
    if of_it.is_empty() {
        return;
    }
    let done = of_it.iter().filter(|st| walk.passed(st)).count();
    let said = say(
        W::UiMeJourneyDone,
        &[
            ("n", Arg::Int(done as i64)),
            ("max", Arg::Int(of_it.len() as i64)),
        ],
    );
    let bar = Rect::new(at.x + at.w - 110.0 * s, at.y + s, 110.0 * s, 12.0 * s);
    let part = done as f32 / of_it.len() as f32;
    ui.meter(bar, "", part, "", ui::palette::GOOD, None);
    let x = bar.x - 8.0 * s - ui.measure(Style::Text, &said);
    ui.text(Style::Text, Ink::Bone, x, at.y, &said);
}

/// A stage's row: its mark, its name over what it asks, what it gives, and where the
/// character stands to it.
fn row<C: Canvas>(ui: &mut Ui<'_, C>, at: Rect, stage: &StageDef, state: State, v: &SheetView<'_>) {
    let s = ui.scale;
    let mid = |h: f32| at.y + ((at.h - h) * 0.5).round();
    let mark = Rect::new(at.x + 7.0 * s, mid(16.0 * s), 16.0 * s, 16.0 * s);
    match state {
        State::Later => ui.icon(mark, None, "item", IconState::Locked),
        // The skin's own marks (a tick, a pin), where the bundle has them.
        State::Done => {
            ui.canvas.image(
                mark.x + 2.0 * s,
                mark.y + 2.0 * s,
                12.0 * s,
                12.0 * s,
                "mark_done",
                [1.0; 4],
            );
        }
        State::Now => {
            ui.canvas.image(
                mark.x + 3.0 * s,
                mark.y + 3.0 * s,
                10.0 * s,
                10.0 * s,
                "mark_here",
                ui::palette::GOLD,
            );
        }
    }
    let (name_ink, ink) = match state {
        State::Later => (Ink::Off, Ink::Off),
        _ => (Ink::Bone, Ink::Dim),
    };
    let x = at.x + 32.0 * s;
    let (head, small) = (ui.line_of(Style::Head), ui.line_of(Style::Small));
    let top = mid(head + small);
    ui.text(Style::Head, name_ink, x, top, stage_name(stage));
    // (What it asks, as the table says it; where it is done is said under the list
    // for the picked one: a row has no room for the place before the longest task.)
    let task = find("stage", &stage.key, "do").unwrap_or(&stage.task);
    ui.text(Style::Small, ink, x, top + head, task);
    let gives = v.walk().gives(stage);
    let gives_x = at.x + (at.w * 0.52).round();
    // (Under fingers the longest task reaches under this column: it is beside the name then.)
    let clear = x + ui.measure(Style::Small, task) + 6.0 * s <= gives_x;
    let gives_y = if clear {
        mid(small)
    } else {
        top + ((head - small) * 0.5).round()
    };
    ui.text(Style::Small, ink, gives_x, gives_y, &gives);
    let said = match state {
        State::Done => (w(W::JourneyStateDone).to_string(), Ink::Good),
        State::Later => (w(W::JourneyStateLocked).to_string(), Ink::Off),
        State::Now => {
            let far = v
                .goal
                .filter(|(key, _)| *key == stage.key)
                .map(|(_, units)| num::metres(units));
            let said = match far {
                Some(far) => format!("{}{}{far}", w(W::JourneyStateCurrent), w(W::RulesJoin)),
                None => w(W::JourneyStateCurrent).to_string(),
            };
            (said, Ink::Gold)
        }
    };
    let rx = at.x + at.w - 8.0 * s - ui.measure(Style::Small, &said.0);
    ui.text(Style::Small, said.1, rx, mid(small), &said.0);
}
