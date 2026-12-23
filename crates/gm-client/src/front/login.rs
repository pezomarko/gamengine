use gm_words::{W, w};

use super::*;

impl Front {
    pub(super) fn login<C: Canvas>(&mut self, ui: &mut Ui<'_, C>) -> Action {
        // In a browser the page's own form takes the account name and the password, so that the
        // browser can fill and remember them (CLIENT.md 4.1): nothing is drawn here, and
        // the app hands over what the form sent (`page_login`).
        if cfg!(target_arch = "wasm32") {
            return Action::None;
        }
        let s = ui.scale;
        let gap = 6.0 * s;
        let (field, line, tick) = (ui.field_height(), ui.line(), ui.line() + 2.0 * s);
        // Two fields, the box, the notice and the buttons; a new account has a third
        // field, what a name is made of under the name, and a word about the password.
        let mut inner =
            2.0 * (field + gap) + (tick + gap) + (2.0 * line + gap) + ui.button_height();
        if self.registering {
            inner += field + gap + line + gap + 2.0 * line + gap;
        }
        let panel = Rect::centred(ui.size(), PANEL_UNITS * s, ui.panel_height(inner, true));
        let inner = ui.panel(
            panel,
            if self.registering {
                "gamengine: a new account"
            } else {
                "gamengine"
            },
        );
        let mut col = Column::new(inner, gap);
        ui.focus_default(&if self.email.is_empty() {
            id!("login.account")
        } else {
            id!("login.password")
        });
        let email = Field {
            no_spaces: true,
            ..Field::text(254)
        };
        ui.text_field(
            id!("login.account"),
            col.take(ui.field_height()),
            w(W::UiLoginAccount),
            &mut self.email,
            email,
        );
        if self.registering {
            ui.paragraph(col.take(line), ui::FAINT, w(W::UiLoginAccountHint));
        }
        // A password is whatever the keyboard gives, drawable or not.
        let secret = Field {
            secret: !self.show,
            any: true,
            max_bytes: 256,
            ..Field::text(256)
        };
        ui.text_field(
            id!("login.password"),
            col.take(ui.field_height()),
            "password",
            &mut self.password,
            secret,
        );
        if self.registering {
            ui.text_field(
                id!("login.password_again"),
                col.take(ui.field_height()),
                "password again",
                &mut self.again,
                secret,
            );
            ui.paragraph(
                col.take(2.0 * ui.line()),
                ui::FAINT,
                w(W::UiLoginNoRecovery),
            );
        }
        ui.checkbox(
            id!("login.show_password"),
            col.take(tick),
            "show the password",
            &mut self.show,
        );
        let notice = col.take(2.0 * line);
        let free = !self.waiting();
        let (go, other) = if self.registering {
            ("Create account", "Back")
        } else {
            ("Log in", "New account")
        };
        let row = ui.buttons(col.take(ui.button_height()), &[go, other, "Quit"]);
        let mut submit = ui.button_if(id!("login.submit"), row[0], go, free);
        if ui.button_if(id!("login.other"), row[1], other, free) {
            self.registering = !self.registering;
            self.again.clear();
            self.notice.clear();
        }
        if ui.button(id!("login.quit"), row[2], "Quit") {
            return Action::Quit;
        }
        submit |= free && ui.key(Key::Enter);
        if self.registering && ui.key(Key::Escape) {
            self.registering = false;
        }
        if submit {
            // A new name is held to the hub's own rule here, so that a slip costs neither the
            // typed passwords nor a try; a login's is only looked up.
            let fault = gm_hub_proto::names::check_account(&self.email).err();
            if self.email.trim().is_empty() {
                self.notice = w(W::UiLoginErrorNoAccount).into();
            } else if let Some(fault) = fault.filter(|_| self.registering) {
                self.notice = account_fault(fault);
            } else if self.password.chars().count() < 8 {
                self.notice = "a password is 8 characters or more".into();
            } else if self.registering && self.password != self.again {
                self.notice = "the two passwords differ".into();
            } else {
                self.sign_in(if self.registering {
                    Step::Register
                } else {
                    Step::Login
                });
            }
        }
        self.notice_line(ui, notice);
        Action::None
    }
}
