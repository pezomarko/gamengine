use super::*;

impl Front {
    pub(super) fn characters<C: Canvas>(&mut self, ui: &mut Ui<'_, C>) -> Action {
        let s = ui.scale;
        let gap = 6.0 * s;
        // The strip at the bottom: the buttons, and a line under them for the notice.
        let strip_inner = ui.button_height() + gap + ui.line();
        let pack = self.content.as_ref();
        let c = self.characters.get(self.picked);
        // (The ribbon over it names the body: here is where it is.)
        let words = c.map(|c| match &c.last_zone {
            Some(zone) => format!("in {zone}  |  played {}", played(c.play_seconds)),
            None => "not yet in the world".to_string(),
        });
        let shown = match (c, &words) {
            (Some(c), Some(words)) => Some(Shown {
                name: &c.name,
                build: &c.build,
                pack,
                rate: TickRate::COMBAT,
                words,
                index: self.picked,
                count: self.characters.len(),
            }),
            _ => None,
        };
        let waiting = if self.characters.is_empty() {
            "no characters yet"
        } else {
            "asking the hub for the content"
        };
        let picked = showcase::selector(
            ui,
            shown.as_ref(),
            waiting,
            None,
            &mut self.ability_at,
            strip_inner,
        );
        let mut col = Column::new(picked.strip, gap);
        // A browser's tab is closed by the browser.
        let web = cfg!(target_arch = "wasm32");
        let labels: &[&str] = if web {
            &["Play", "New character", "Log out"]
        } else {
            &["Play", "New character", "Log out", "Quit"]
        };
        let row = showcase::lead_buttons(ui, col.take(ui.button_height()), labels);
        let free = !self.waiting();
        let any = !self.characters.is_empty();
        let mut play = ui.button_if(id!("roster.play"), row[0], "Play", free && any);
        // An account has room for so many, and none can be deleted yet.
        let room = (self.characters.len() as i64) < MAX_CHARACTERS_PER_ACCOUNT;
        if ui.button_if(
            id!("roster.new_character"),
            row[1],
            "New character",
            free && room,
        ) {
            self.screen = Screen::NewCharacter;
            self.ability_at = 0;
            self.notice.clear();
        }
        if ui.button_if(id!("roster.log_out"), row[2], "Log out", free) {
            return self.log_out();
        }
        if !web && ui.button(id!("roster.quit"), row[3], "Quit") {
            return Action::Quit;
        }
        let notice = col.take(ui.line());
        // Enter that no button took is the screen's own: Play. The arrows and the keys
        // go to the next or the previous character.
        play |= free && any && ui.key(Key::Enter);
        let mut step = picked.step;
        if ui.key(Key::Left) || ui.key(Key::Up) {
            step -= 1;
        }
        if ui.key(Key::Right) || ui.key(Key::Down) {
            step += 1;
        }
        if step != 0 && any {
            self.picked = stepped(self.picked, step, self.characters.len());
            self.ability_at = 0;
        }
        self.ask_content();
        if play && let Some(c) = self.characters.get(self.picked) {
            let id = c.id;
            self.enter(id, String::new());
        }
        self.notice_line(ui, notice);
        Action::None
    }

    /// End the session here and at the hub, and show the login.
    pub(super) fn log_out(&mut self) -> Action {
        let session = self.session();
        // Nobody waits for the answer: the session is gone here either way. Nor for
        // anything else that was being asked.
        let _ = self.hub.call(PlayerRequest::Logout { session });
        self.account = None;
        self.characters.clear();
        self.wait = None;
        self.retry = None;
        self.busy = "";
        self.screen = Screen::Login;
        self.notice.clear();
        Action::Session(None)
    }
}
