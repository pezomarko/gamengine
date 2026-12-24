//! The journey's tab (mockup 13): the stages as a record, in the order they are walked:
//! done, now, later; what each asks and what it gives; and the way to one. The stages and
//! what they open are the pack's (`journey.toml`), where the character stands is the
//! zone's word (`Journey`): the same two things the HUD's tracker reads.

use gm_core::build::{StageDef, opens};
use gm_words::{Arg, W, find, num, say, w};

use super::window::{MyCharacter, SheetAction, SheetView};
use crate::id;
use crate::keys::{self, Action};
use crate::ui::{self, Canvas, Column, IconState, Ink, ListEvent, Rect, Row, Style, Ui};

/// A stage's row, in dots.
const ROW: f32 = 30.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Done,
    Now,
    Later,
}

impl SheetView<'_> {
    /// A stage is passed: the zone said so, or it is the first blow and the own hand has
    /// landed one here (the zone's word of it may be a moment behind).
    fn passed(&self, stage: &StageDef) -> bool {
        self.journey
            .is_some_and(|j| j.passed.contains(&stage.trial))
            || (self.struck && stage.trial == gm_net::control::ARRIVAL)
    }

    /// Where the character stands: the first stage not passed.
    fn stage_now(&self) -> Option<usize> {
        self.pack.stages.iter().position(|s| !self.passed(s))
    }

    /// The name of an ability of the pack, as the table has it.
    fn ability(&self, index: Option<u16>) -> Option<String> {
        let def = self.pack.abilities.get(index? as usize)?;
        Some(crate::words::ability_name(&def.key, &def.ability.name))
    }

    /// What a stage gives, in the table's line for it (`stage.<key>.gives`), with the
    /// cell it opens and the ability that will stand there, for this character's hands;
    /// the cell's name alone while the ability is not known (the signature before the Rite).
    fn gives(&self, stage: &StageDef) -> String {
        let line = find("stage", &stage.key, "gives").unwrap_or("");
        if !line.contains('{') {
            return line.to_string();
        }
        let (cell, unlock) = if stage.opens & opens::SECOND != 0 {
            let second = self.worn.secondary.unwrap_or(self.build.secondary);
            ("secondary", self.ability(Some(second)))
        } else if stage.opens & opens::SPELL != 0 {
            ("weapon", self.ability(self.worn.spell))
        } else {
            ("signature", self.ability(self.worn.essence))
        };
        let cell = find("cell", cell, "name").unwrap_or("");
        // (An ability not known yet is not named: `Signature. The Arena opens.`)
        match unlock {
            Some(unlock) => gm_words::fill(
                line,
                &[("cell", cell.into()), ("unlock", unlock.as_str().into())],
            ),
            None => gm_words::fill(&line.replace(": {unlock}", ""), &[("cell", cell.into())]),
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
        let now = v.stage_now();
        let mut col = Column::new(inner, 0.0);
        head(ui, col.take(ui.line_of(Style::Text) + 5.0 * s), v);
        let foot = col.take_bottom(ui.button_height() + ui.line_of(Style::Small) + 10.0 * s);
        let list = col.rest();
        let mut picked = self
            .stage
            .or(now)
            .unwrap_or(0)
            .min(stages.len().saturating_sub(1));
        let id = id!("sheet.stage");
        let (rows, event) = ui.rows(&id, list, stages.len(), ROW * s, &mut picked);
        if event != ListEvent::None {
            self.stage = Some(picked);
        }
        for (i, at) in rows {
            let state = match (v.passed(&stages[i]), now == Some(i)) {
                (true, _) => State::Done,
                (false, true) => State::Now,
                _ => State::Later,
            };
            row(ui, at, &stages[i], state, v);
        }
        match stages.get(picked) {
            Some(stage) => self.foot(ui, foot, stage, v),
            None => SheetAction::None,
        }
    }

    /// Under the list: how the picked stage is won, where its trial asks for an own part
    /// of the fight (the pack's number), and the ways from here: to the stage, to the map.
    fn foot<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        at: Rect,
        stage: &StageDef,
        v: &SheetView<'_>,
    ) -> SheetAction {
        let s = ui.scale;
        ui.rule(Rect::new(at.x, at.y, at.w, s));
        let line = Rect::new(
            at.x,
            at.y + 6.0 * s,
            at.w,
            ui.button_height() + ui.line_of(Style::Small),
        );
        let mut row = Row::new(line, 6.0 * s);
        let mut action = SheetAction::None;
        let (style, platform) = (v.hands.style, v.hands.platform);
        if keys::screen_key(Action::OpenJourney).is_some() {
            let words = w(W::UiMeMap);
            let cap = keys::cap(Action::OpenJourney, style, platform);
            let cap_w = match cap.is_empty() {
                true => 0.0,
                false => (ui.measure(Style::Small, cap) + 8.0 * s).max(16.0 * s) + 4.0 * s,
            };
            let r = row.take_right(ui.measure(Style::Text, words) + 20.0 * s + cap_w);
            let r = r.centre_in(r.w, ui.button_height());
            let button = Rect::new(r.x, r.y, r.w - cap_w, r.h);
            if ui.button(id!("sheet.map"), button, words) {
                action = SheetAction::Open(Action::OpenJourney);
            }
            ui.keycap_for(
                button.x + button.w + 4.0 * s,
                r.y + 2.0 * s,
                Action::OpenJourney,
                style,
                platform,
            );
        }
        if v.ways {
            let words = w(W::UiMeShowWay);
            let r = row.take_right(ui.measure(Style::Text, words) + 20.0 * s);
            let r = r.centre_in(r.w, ui.button_height());
            let done = v
                .passed(stage)
                .then(|| find("stage", &stage.key, "done").unwrap_or(""));
            if ui.button_or(id!("sheet.way"), r, words, done) {
                action = SheetAction::ShowWay(stage.key.clone());
            }
        }
        let own = v
            .pack
            .trials
            .iter()
            .find(|t| t.key == stage.trial)
            .map_or(0, |t| t.own);
        let said = match (v.stage_now(), own) {
            (None, _) => w(W::JourneyNothingLeft).to_string(),
            (_, 0) => String::new(),
            (_, own) => {
                let pct = num::pct(own as f32 / 1000.0);
                say(W::UiMeJourneyRule, &[("pct", pct.as_str().into())])
            }
        };
        // What the picked stage asks, with the place when it is elsewhere, and under it
        // how it is won.
        let rest = row.rest();
        let task = crate::words::objective(&stage.key, &stage.zone, v.zone);
        let task = task.as_deref().unwrap_or(&stage.task);
        let y = rest.y + 3.0 * s;
        let ink = if v.passed(stage) { Ink::Dim } else { Ink::Bone };
        ui.text(Style::Small, ink, rest.x, y, task);
        ui.text(
            Style::Small,
            Ink::Dim,
            rest.x,
            y + ui.line_of(Style::Small),
            &said,
        );
        action
    }
}

/// The tab's head: its name, and how many of the stages are done, in a number and a bar.
fn head<C: Canvas>(ui: &mut Ui<'_, C>, at: Rect, v: &SheetView<'_>) {
    let s = ui.scale;
    ui.text(Style::Text, Ink::Gold, at.x, at.y, w(W::JourneyTitle));
    let stages = &v.pack.stages;
    if stages.is_empty() {
        return;
    }
    let done = stages.iter().filter(|stage| v.passed(stage)).count();
    let said = say(
        W::UiMeJourneyDone,
        &[
            ("n", Arg::Int(done as i64)),
            ("max", Arg::Int(stages.len() as i64)),
        ],
    );
    let bar = Rect::new(at.x + at.w - 110.0 * s, at.y + s, 110.0 * s, 12.0 * s);
    let part = done as f32 / stages.len() as f32;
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
    let name = find("stage", &stage.key, "name").unwrap_or(&stage.name);
    ui.text(Style::Head, name_ink, x, top, name);
    // (What it asks, as the table says it; where it is done is said under the list
    // for the picked one: a row has no room for the place before the longest task.)
    let task = find("stage", &stage.key, "do").unwrap_or(&stage.task);
    ui.text(Style::Small, ink, x, top + head, task);
    let gives = v.gives(stage);
    ui.text(
        Style::Small,
        ink,
        at.x + (at.w * 0.52).round(),
        mid(small),
        &gives,
    );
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
