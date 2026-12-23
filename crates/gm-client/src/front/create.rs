use super::*;

impl Front {
    pub(super) fn new_character<C: Canvas>(&mut self, ui: &mut Ui<'_, C>) -> Action {
        let s = ui.scale;
        let gap = 6.0 * s;
        let line = ui.line();
        // The strip at the bottom: the name's field with the buttons beside it, and a
        // line under them for the notice.
        let strip_inner = ui.field_height() + gap + line;
        let count = self.content.as_ref().map_or(0, |p| p.bodies.len());
        if count > 0 && self.archetype >= count {
            self.archetype = 0;
        }
        let at = self.archetype;
        let _ = self.draft_of(at);
        let names: Vec<String> = self
            .content
            .as_ref()
            .map_or(&[][..], |p| &p.bodies[..])
            .iter()
            .map(|b| b.key.clone())
            .collect();
        let shown = match (self.content.as_ref(), self.draft.as_ref()) {
            (Some(pack), Some(b)) => pack.bodies.get(at).map(|body| Shown {
                name: &body.name,
                build: b,
                pack: Some(pack),
                rate: TickRate::COMBAT,
                words: &body.blurb,
                index: at,
                count,
            }),
            _ => None,
        };
        let picked = showcase::selector(
            ui,
            shown.as_ref(),
            "asking the hub for the bodies",
            Some(&names),
            &mut self.ability_at,
            strip_inner,
        );
        let mut col = Column::new(picked.strip, gap);
        let row = col.take(ui.field_height());
        ui.focus_default(&id!("create.name"));
        // The hub counts a name in bytes (24 of them). The field takes the left part of
        // the row, the buttons the rest, level with its box.
        let name = Field {
            max_bytes: 24,
            ..Field::text(24)
        };
        let field_w = (row.w * 0.38).max((160.0 * s).min(row.w * 0.5));
        ui.text_field(
            id!("create.name"),
            Rect::new(row.x, row.y, field_w, row.h),
            "name",
            &mut self.name,
            name,
        );
        let web = cfg!(target_arch = "wasm32");
        // An account with no character has nowhere to go back to but out.
        let empty = self.characters.is_empty();
        let back = if empty { "Log out" } else { "Back" };
        let labels: &[&str] = if web {
            &["Next", back]
        } else {
            &["Next", back, "Quit"]
        };
        let bh = ui.button_height();
        let buttons = Rect::new(
            row.x + field_w + 2.0 * gap,
            row.y + row.h - bh,
            (row.w - field_w - 2.0 * gap).max(0.0),
            bh,
        );
        let brow = showcase::lead_buttons(ui, buttons, labels);
        let free = !self.waiting();
        let ready = free && self.draft.is_some();
        let mut next = ui.button_if(id!("create.next"), brow[0], "Next", ready);
        if ui.button_if(id!("create.leave"), brow[1], back, free) || (!empty && ui.key(Key::Escape))
        {
            if empty {
                return self.log_out();
            }
            self.screen = Screen::Characters;
            self.ability_at = 0;
            self.notice.clear();
        }
        if !web && ui.button(id!("create.quit"), brow[2], "Quit") {
            return Action::Quit;
        }
        let notice = col.take(line);
        // Enter that no button took is the screen's own: Next. The arrows and the keys
        // the name's field left (it has them while it is typed in) cycle the bodies.
        next |= ready && ui.key(Key::Enter);
        let mut step = picked.step;
        if ui.key(Key::Left) || ui.key(Key::Up) {
            step -= 1;
        }
        if ui.key(Key::Right) || ui.key(Key::Down) {
            step += 1;
        }
        let was = self.archetype;
        if let Some(i) = picked.tab {
            self.archetype = i;
        } else if step != 0 {
            self.archetype = stepped(self.archetype, step, count);
        }
        if self.archetype != was {
            self.ability_at = 0;
        }
        self.ask_content();
        if next {
            // The hub's own rule on the name, said before anything else is asked.
            match gm_hub_proto::names::character_name(&self.name) {
                Ok(_) => {
                    self.screen = Screen::NewBuild;
                    self.notice.clear();
                }
                Err(why) => self.notice = why.to_string(),
            }
        }
        self.notice_line(ui, notice);
        Action::None
    }

    /// The new character's points, elements and spells (BODIES.md 3.5): the character
    /// page's editor on the draft of the body picked, then Create.
    pub(super) fn new_build<C: Canvas>(&mut self, ui: &mut Ui<'_, C>) -> Action {
        let s = ui.scale;
        let gap = 5.0 * s;
        let h = ui.button_height();
        let Some(pack) = self.content.as_ref() else {
            self.screen = Screen::NewCharacter;
            return Action::None;
        };
        let Some(body) = pack.bodies.get(self.archetype) else {
            self.screen = Screen::NewCharacter;
            return Action::None;
        };
        let Some(mut b) = self.draft.take() else {
            self.screen = Screen::NewCharacter;
            return Action::None;
        };
        let w = panel_width(ui);
        let want = editor_height(ui, pack, w - 16.0 * s) + gap + h;
        let most = ui::PANEL_HIGH * s - ui.panel_height(0.0, true);
        let inner = want.min(most);
        let panel = Rect::centred(ui.size(), w, ui.panel_height(inner, true));
        let title = format!("{}, {}", self.name.trim(), body.name);
        let inner = ui.panel(panel, &title);
        let rest = inner;
        creation_editor(
            ui,
            Rect::new(rest.x, rest.y, rest.w, rest.h - gap - h),
            pack,
            TickRate::COMBAT,
            &mut b,
        );
        let row = Rect::new(rest.x, rest.y + rest.h - h, rest.w, h);
        let (valid, words) = verdict(pack, &b);
        // The verdict's count is the K page's; here the points still in hand are what
        // a player wants to know before Create.
        let left = Attributes::FREE_POINTS.saturating_sub(b.points_spent(pack));
        let note = if !valid {
            words.clone()
        } else if !self.notice.is_empty() {
            self.notice.clone()
        } else if left > 0 {
            format!("{left} points still to place")
        } else {
            String::new()
        };
        ui.label(
            row.x + row.w * 0.42,
            row.y + (row.h - ui.line()) * 0.5,
            row.w * 0.58,
            if valid && self.notice.is_empty() {
                ui::FAINT
            } else {
                ui::WARN
            },
            &note,
        );
        let buttons = ui.buttons(
            Rect::new(row.x, row.y, row.w * 0.4, row.h),
            &["Create", "Back"],
        );
        let free = !self.waiting();
        // Every point is placed here or never (MATRIX.md 20: no trainer places them).
        let off = if !valid {
            Some(words.as_str())
        } else if left > 0 {
            Some("place every point first")
        } else if !free {
            Some(self.busy)
        } else {
            None
        };
        let create = ui.button_or(id!("create.create"), buttons[0], "Create", off)
            || (valid && left == 0 && free && ui.key(Key::Enter));
        if ui.button_if(id!("create.back"), buttons[1], "Back", free) || ui.key(Key::Escape) {
            self.screen = Screen::NewCharacter;
            self.notice.clear();
        }
        if create {
            let choice = BodyChoice {
                body: body.key.clone(),
                mode: b.mode,
                attributes: b.attributes,
                aspects: b.aspects,
                actives: b.actives.clone(),
            };
            match gm_hub_proto::names::character_name(&self.name) {
                Ok(name) => self.create(name, BuildChoice::Body(choice)),
                Err(why) => self.notice = why.to_string(),
            }
        }
        self.draft = Some(b);
        Action::None
    }
}
