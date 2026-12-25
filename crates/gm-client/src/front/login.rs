//! The title and the login (CLIENT.md 4.1, mockup 01): the game's name and what it is over
//! the scene, and one window with two tabs, Log in and New account.

use super::*;

/// The window's width, in dots.
const WINDOW: f32 = 290.0;

impl Front {
    pub(super) fn login<C: Canvas>(&mut self, ui: &mut Ui<'_, C>) -> Action {
        // In a browser the page's own form takes the account name and the password, so that the
        // browser can fill and remember them (CLIENT.md 4.1): nothing is drawn here, and
        // the app hands over what the form sent (`page_login`).
        if cfg!(target_arch = "wasm32") {
            return Action::None;
        }
        let s = ui.scale;
        let (fw, fh) = ui.size();
        let m = stage::MARGIN * s;
        // The window is as tall as its form: measured, then drawn.
        let wide = (WINDOW * s).min(fw - 2.0 * m);
        let room = Rect::new(0.0, 0.0, wide - 24.0 * s, 0.0);
        let (_, need) = ui.dry_run(|dry| {
            self.login_form(dry, room);
        });
        let high = (need + 24.0 * s).min(fh - 2.0 * m);
        // Right of the middle where the frame is wide; the title has the left.
        let right = (fw * 0.075).max(m).min(72.0 * s);
        let window = Rect::new(
            (fw - right - wide).round(),
            ((fh - high) * 0.45).round().max(m),
            wide,
            high,
        );
        title(ui, Rect::new(2.0 * m, 0.0, window.x - 4.0 * m, fh));
        let inner = ui.panel(window, "").inset(4.0 * s);
        let submit = self.login_form(ui, inner);
        // (The word of the menu and of the screen for no hub: one thing, one name.)
        let quit = w(W::UiMenuQuit);
        let bw = ui.measure(Style::Text, quit) + 28.0 * s;
        let at = Rect::new(
            window.x + window.w - bw,
            fh - m - ui.button_height() - 4.0 * s,
            bw,
            ui.button_height(),
        );
        // (A frame the window fills has no room under it: the window's manager closes.)
        if at.y >= window.y + window.h + 4.0 * s && ui.button(id!("login.quit"), at, quit) {
            return Action::Quit;
        }
        if self.tab == 1 && ui.key(Key::Escape) {
            self.tab = 0;
            self.notice.clear();
        }
        if submit {
            self.submit();
        }
        Action::None
    }

    /// The field a form is begun at: the account's name, or the password where the name is
    /// there already.
    fn first_field(&self) -> Id {
        match self.email.is_empty() {
            true => id!("login.account"),
            false => id!("login.password"),
        }
    }

    /// The two tabs and the form of the one open, from the top of `r` down.
    fn login_form<C: Canvas>(&mut self, ui: &mut Ui<'_, C>, r: Rect) -> bool {
        let s = ui.scale;
        let gap = 6.0 * s;
        let new = self.tab == 1;
        let mut col = ui::Column::new(Rect { h: 4096.0 * s, ..r }, gap);
        let tabs = [
            ("log_in", w(W::UiLoginLogIn)),
            ("new_account", w(W::UiLoginNewAccount)),
        ];
        if ui.tabs(&id!("login.tab"), col.take(22.0 * s), &tabs, &mut self.tab) {
            self.again.clear();
            self.notice.clear();
            // The keyboard goes with the hand: into the form it opened, not on the tab.
            ui.focus(&self.first_field());
        }
        ui.focus_default(&self.first_field());
        let account = Field {
            no_spaces: true,
            ..Field::text(254)
        };
        ui.text_field(
            id!("login.account"),
            col.take(ui.field_height()),
            w(W::UiLoginAccount),
            &mut self.email,
            account,
        );
        if new {
            let at = col.take(ui.line_of(Style::Small));
            ui.text(Style::Small, Ink::Dim, at.x, at.y, w(W::UiLoginAccountHint));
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
            w(W::UiLoginPassword),
            &mut self.password,
            secret,
        );
        if new {
            let at = col.take(ui.line_of(Style::Small));
            ui.text(
                Style::Small,
                Ink::Dim,
                at.x,
                at.y,
                w(W::UiLoginPasswordHint),
            );
            ui.text_field(
                id!("login.password_again"),
                col.take(ui.field_height()),
                w(W::UiLoginPasswordAgain),
                &mut self.again,
                secret,
            );
        }
        ui.checkbox(
            id!("login.show_password"),
            col.take(16.0 * s),
            w(W::UiLoginShowPassword),
            &mut self.show,
        );
        // Two lines are kept for what the hub may answer, so the button does not jump.
        let notice = col.take(2.0 * ui.line_of(Style::Text));
        let go = if new {
            w(W::UiLoginCreateAccount)
        } else {
            w(W::UiLoginLogIn)
        };
        let off = self.busy_reason();
        let lead = col.take(stage::LEAD_H * s);
        let mut submit = ui.button_lead(&id!("login.submit"), lead, go, off);
        stage::para(
            ui,
            Style::Small,
            Ink::Dim,
            col.rest(),
            w(W::UiLoginNoRecovery),
        );
        // Enter that no button took is the form's own.
        submit |= off.is_none() && ui.key(Key::Enter);
        self.notice_line(ui, notice);
        submit
    }

    /// The form was sent: what it can tell by itself is said before the hub is asked.
    fn submit(&mut self) {
        let new = self.tab == 1;
        // A new name is held to the hub's own rule here, so that a slip costs neither the
        // typed passwords nor a try; a login's is only looked up.
        let fault = gm_hub_proto::names::check_account(&self.email).err();
        if self.email.trim().is_empty() {
            self.notice = w(W::UiLoginErrorNoAccount).into();
        } else if let Some(fault) = fault.filter(|_| new) {
            self.notice = account_fault(fault);
        } else if self.password.chars().count() < 8 {
            self.notice = w(W::UiLoginErrorShortPassword).into();
        } else if new && self.password != self.again {
            self.notice = w(W::UiLoginErrorPasswordsDiffer).into();
        } else {
            self.sign_in(if new { Step::Register } else { Step::Login });
        }
    }
}

/// The game's name and what it is, left of the window: the game speaking, so on paper
/// (mockup 01 has it on the scene itself; a sky is too bright a ground for words, and
/// the scene is whatever map stands behind).
fn title<C: Canvas>(ui: &mut Ui<'_, C>, room: Rect) {
    let s = ui.scale;
    let name = w(W::GameName);
    let pad = 14.0 * s;
    let wide = room.w.min(300.0 * s);
    if wide < ui.measure(Style::Display, name) + 2.0 * pad {
        return;
    }
    let text_w = wide - 2.0 * pad;
    let lines = |style: Style, text: &str| {
        ui::wrap_measured(text, text_w, |t| ui.measure(style, t)).len() as f32 * ui.line_of(style)
    };
    let (head, more) = (
        lines(Style::Head, w(W::UiLoginPitch)),
        lines(Style::Text, w(W::UiLoginPitchMore)),
    );
    let high = ui.line_of(Style::Display) + 6.0 * s + head + 4.0 * s + more + 2.0 * pad;
    let card = Rect::new(
        room.x,
        ((room.h - high) * 0.45).round().max(stage::MARGIN * s),
        wide,
        high,
    );
    ui.paper(card);
    let at = Rect::new(card.x + pad, card.y + pad, text_w, 0.0);
    // The name stands in the display face as a mark, not as a word of the table's
    // (WORDS.md 6: the working title is allowed in this one place).
    wordmark(ui, at, name);
    let mut y = at.y + ui.line_of(Style::Display) + 6.0 * s;
    stage::para(
        ui,
        Style::Head,
        Ink::Bone,
        Rect { y, ..at },
        w(W::UiLoginPitch),
    );
    y += head + 4.0 * s;
    stage::para(
        ui,
        Style::Text,
        Ink::Dim,
        Rect { y, ..at },
        w(W::UiLoginPitchMore),
    );
}

/// The game's name as its mark: drawn in the display face, on record as a picture.
fn wordmark<C: Canvas>(ui: &mut Ui<'_, C>, at: Rect, name: &str) {
    let (face, scale) = ui::face_of(
        Style::Display,
        ui.canvas.has_face(ui::FaceId::Text),
        ui.canvas.has_face(ui::FaceId::Title),
    );
    let scale = (ui.scale * scale).max(1.0);
    let color = ui::ink_of(Ink::Gold, ui::Ground::Paper);
    ui.canvas.layer(ui::LAYER_INK);
    ui.canvas.text_in(face, at.x, at.y, scale, color, name);
    let wide = ui.canvas.width_in(face, scale, name);
    ui.saw(ui::Seen {
        kind: ui::SeenKind::Image,
        text: "wordmark".into(),
        rect: Rect::new(at.x, at.y, wide, ui.line_of(Style::Display)),
        style: Style::Display,
        ground: ui::Ground::Paper,
        ..ui::Seen::default()
    });
}
