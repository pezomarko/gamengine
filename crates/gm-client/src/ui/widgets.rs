use super::*;

impl<'a, C: Canvas> Ui<'a, C> {
    /// A plate with an edge and a title; returns the room inside it.
    pub fn panel(&mut self, r: Rect, title: &str) -> Rect {
        let s = self.scale;
        self.ground = Ground::Wood;
        self.canvas.layer(LAYER_PLATES);
        if !self.canvas.frame(r.x, r.y, r.w, r.h, "window", s, [1.0; 4]) {
            self.canvas.rect(r.x, r.y, r.w, r.h, PLATE);
            self.outline(r, EDGE);
        }
        self.canvas.layer(LAYER_INK);
        let pad = 8.0 * s;
        if title.is_empty() {
            return r.inset(pad);
        }
        // A title longer than the panel is cut to it, in the title face.
        let (title_line, _) = self.canvas.metrics(self.title_face);
        let title_h = title_line * s;
        let shown = {
            let mut out = String::new();
            for c in title.chars() {
                out.push(c);
                if self.canvas.width_in(self.title_face, s, &out) > r.w - 2.0 * pad {
                    out.pop();
                    break;
                }
            }
            out
        };
        let tw = self.canvas.width_in(self.title_face, s, &shown);
        self.canvas.layer(LAYER_PLATES);
        // The bar inside the window's three lines, ending four dots over the first row.
        let bar = Rect::new(
            r.x + 3.0 * s,
            r.y + 3.0 * s,
            r.w - 6.0 * s,
            title_h + pad - 3.0 * s,
        );
        let framed = self
            .canvas
            .frame(bar.x, bar.y, bar.w, bar.h, "window_bar", s, [1.0; 4]);
        self.canvas.layer(LAYER_INK);
        self.canvas.text_in(
            self.title_face,
            r.x + pad,
            r.y + pad * 0.75,
            s,
            FOCUS,
            &shown,
        );
        self.note_in(
            SeenKind::Label,
            title,
            Rect::new(r.x + pad, r.y + pad * 0.75, tw, title_h),
            Style::Title,
        );
        let top = pad * 0.75 + title_h + pad * 0.75;
        if !framed {
            self.canvas
                .rect(r.x + pad, r.y + top - 3.0 * s, r.w - 2.0 * pad, s, EDGE);
        }
        Rect::new(
            r.x + pad,
            r.y + top,
            (r.w - 2.0 * pad).max(0.0),
            (r.h - top - pad).max(0.0),
        )
    }

    /// A gold edge round `r`, over what was drawn there: the tab that is shown, the
    /// preset a draft is (CLIENT.md 4.3). Drawn after the widget it marks.
    pub fn mark(&mut self, r: Rect) {
        self.canvas.layer(LAYER_INK);
        self.outline(r, FOCUS);
        let t = self.scale;
        self.outline(r.inset(t), FOCUS);
    }

    pub fn button(&mut self, id: Id, r: Rect, text: &str) -> bool {
        self.button_if(id, r, text, true)
    }

    /// A button that can be off: drawn faint, takes no click and no focus.
    pub fn button_if(&mut self, id: Id, r: Rect, text: &str, enabled: bool) -> bool {
        self.button_or(id, r, text, if enabled { None } else { Some("") })
    }

    /// A button that is off for a reason (`Some(why)`), else on: off, it says why beside
    /// the pointer while the pointer rests on it (after the tooltip's 150 ms) and for two
    /// seconds after a press on it (a tap on a phone), so that a click on a grey button
    /// never looks like a click that did nothing. An empty reason says nothing.
    pub fn button_or(&mut self, id: Id, r: Rect, text: &str, off: Option<&str>) -> bool {
        let s = self.scale;
        self.claim(&id);
        let widget = id;
        let id = widget.as_str().to_string();
        let enabled = off.is_none();
        if let Some(why) = off.filter(|why| !why.is_empty()) {
            let hot = self.over(r);
            let time = self.input.time;
            if hot && self.input.pressed {
                self.state.explained = Some((id.clone(), time));
            }
            let tapped =
                matches!(&self.state.explained, Some((k, at)) if *k == id && time - at < 2.0);
            let mut rested = false;
            if hot {
                let since = match &self.state.hover {
                    Some((k, t)) if *k == id => *t,
                    _ => time,
                };
                self.hovered = Some(id.clone());
                self.state.hover = Some((id.clone(), since));
                rested = time - since >= 0.15;
            }
            if (rested || tapped) && self.tooltip.is_none() {
                self.tooltip = Some((
                    Rect::new(self.input.cursor.0, self.input.cursor.1, 0.0, 0.0),
                    vec![(why.to_string(), TEXT)],
                ));
            }
        }
        let (mut pressed, mut fill, mut ink) = (false, BUTTON, TEXT);
        let mut piece = "button_off";
        let mut focused = false;
        if enabled {
            focused = self.focusable(&id);
            let (hot, down, click) = self.clicked(&id, r);
            pressed = click || (focused && self.key(Key::Enter));
            if pressed {
                self.state.presses += 1;
            }
            (fill, piece) = match (down, hot) {
                (true, _) => (BUTTON_DOWN, "button_down"),
                (false, true) => (BUTTON_HOT, "button_hot"),
                _ => (BUTTON, "button"),
            };
        } else {
            fill[3] = 0.6;
            ink = OFF;
        }
        self.canvas.layer(LAYER_PLATES);
        if !self.canvas.frame(r.x, r.y, r.w, r.h, piece, s, [1.0; 4]) {
            self.canvas.rect(r.x, r.y, r.w, r.h, fill);
            self.outline(
                r,
                if !enabled {
                    OFF
                } else if focused {
                    FOCUS
                } else {
                    EDGE
                },
            );
        } else if focused {
            self.outline(r, FOCUS);
        }
        self.canvas.layer(LAYER_INK);
        let tw = self.text_width(text);
        self.canvas.text_in(
            self.face,
            (r.x + (r.w - tw) * 0.5).round(),
            (r.y + (r.h - self.ascent()) * 0.5).round(),
            s,
            ink,
            text,
        );
        if enabled {
            self.note_widget(SeenKind::Button, &widget, text, r, false, false);
        } else if let Some(why) = off.filter(|why| !why.is_empty()) {
            // Off, and the reason it would give: a label, so that no script finds it.
            self.note_widget(
                SeenKind::Label,
                &widget,
                &format!("{text} (off: {why})"),
                r,
                true,
                false,
            );
        } else {
            // Off and silent: there for whoever asks by its id, not by its words.
            self.note_widget(SeenKind::Off, &widget, text, r, true, false);
        }
        pressed
    }

    /// One of a few, in a row under its label: the one picked is lit. Returns whether
    /// another was picked. (A slider would do for a number; for a choice it jumps about
    /// under the hand when what it sets moves the slider itself.)
    pub fn choice(
        &mut self,
        id: Id,
        r: Rect,
        label: &str,
        options: &[&str],
        picked: &mut usize,
    ) -> bool {
        let widget = id;
        let s = self.scale;
        let label_h = self.line();
        self.canvas.layer(LAYER_INK);
        self.canvas.text_in(self.face, r.x, r.y, s, FAINT, label);
        let row = Rect::new(r.x, r.y + label_h, r.w, (r.h - label_h).max(0.0));
        let before = *picked;
        for (i, (option, at)) in options.iter().zip(self.buttons(row, options)).enumerate() {
            let option_id = Id::of(&widget, option);
            self.claim(&option_id);
            let id = option_id.as_str().to_string();
            let focused = self.focusable(&id);
            let (hot, down, click) = self.clicked(&id, at);
            if click || (focused && self.key(Key::Enter)) {
                *picked = i;
            }
            let fill = match (i == *picked, down, hot) {
                (true, _, _) => PICKED,
                (false, true, _) => BUTTON_DOWN,
                (false, false, true) => BUTTON_HOT,
                _ => BUTTON,
            };
            let piece = match (i == *picked, down, hot) {
                (true, _, _) => "button_down",
                (false, true, _) => "button_down",
                (false, false, true) => "button_hot",
                _ => "button",
            };
            self.canvas.layer(LAYER_PLATES);
            if !self
                .canvas
                .frame(at.x, at.y, at.w, at.h, piece, s, [1.0; 4])
            {
                self.canvas.rect(at.x, at.y, at.w, at.h, fill);
                self.outline(at, if focused { FOCUS } else { EDGE });
            } else if focused || i == *picked {
                self.outline(at, FOCUS);
            }
            self.canvas.layer(LAYER_INK);
            let tw = self.text_width(option);
            self.canvas.text_in(
                self.face,
                (at.x + (at.w - tw) * 0.5).round(),
                (at.y + (at.h - self.ascent()) * 0.5).round(),
                s,
                TEXT,
                option,
            );
            let lit = if i == *picked { ": on" } else { "" };
            self.note_widget(
                SeenKind::Check,
                &option_id,
                &format!("{label} {option}{lit}"),
                at,
                false,
                i == *picked,
            );
        }
        *picked != before
    }

    /// A box to tick, with its label to the right. Returns whether it changed.
    /// A picture to pick (the elements of the creation screen, BODIES.md 6.7): a well
    /// with an icon by key in it (the label's first letter where the atlas lacks it)
    /// and the label under it; lit when `picked`; off for a reason (`Some(why)`), it
    /// takes no click and says why beside the pointer; the lines of `tip` are said
    /// beside the pointer once it rests there. Returns whether it was clicked. Seen as
    /// a check, `label: on|off`, so a script clicks it by its word.
    #[allow(clippy::too_many_arguments)]
    pub fn picture_box(
        &mut self,
        id: Id,
        r: Rect,
        icon: &str,
        label: &str,
        picked: bool,
        off: Option<&str>,
        tip: &dyn Fn() -> TipLines,
    ) -> bool {
        let s = self.scale;
        let line = self.line();
        self.claim(&id);
        let widget = id;
        let id = widget.as_str().to_string();
        let hot = self.over(r);
        let (_, down, click) = self.clicked(&id, r);
        // The keyboard reaches a picture as it reaches a button: Tab to it, Enter picks.
        let focused = self.focusable(&id);
        let click = click || (focused && off.is_none() && self.key(Key::Enter));
        // The box over the label: a square as wide as the rect allows, the word under it.
        let side = r.w.min(r.h - line).max(0.0);
        let b = Rect::new((r.x + (r.w - side) * 0.5).round(), r.y, side, side);
        self.canvas.layer(LAYER_PLATES);
        let fill = match (picked, down, hot && off.is_none()) {
            (true, ..) => PICKED,
            (false, true, _) => BUTTON_DOWN,
            (false, false, true) => BUTTON_HOT,
            _ => WELL,
        };
        self.canvas.rect(b.x, b.y, b.w, b.h, fill);
        self.canvas.layer(LAYER_INK);
        let pad = 2.0 * s;
        let tint = if off.is_some() {
            [0.45, 0.45, 0.45, 1.0]
        } else {
            [1.0; 4]
        };
        if self
            .canvas
            .icon(b.x + pad, b.y + pad, side - 2.0 * pad, icon, tint)
        {
            self.note(SeenKind::Image, icon, b);
        } else {
            let initial: String = label.chars().take(1).flat_map(char::to_uppercase).collect();
            let tw = self.text_width(&initial);
            self.canvas.text_in(
                self.face,
                b.x + (b.w - tw) * 0.5,
                b.y + (b.h - line) * 0.5,
                s,
                FAINT,
                &initial,
            );
        }
        self.outline(b, EDGE);
        if picked {
            self.mark(b);
        }
        let tw = self.text_width(label);
        let ink = match (picked, off.is_some()) {
            (true, _) => FOCUS,
            (false, true) => FAINT,
            _ => TEXT,
        };
        self.canvas.text_in(
            self.face,
            (b.x + (b.w - tw) * 0.5).round(),
            b.y + b.h + s,
            s,
            ink,
            label,
        );
        self.note_widget(
            SeenKind::Check,
            &widget,
            &format!("{label}: {}", if picked { "on" } else { "off" }),
            r,
            off.is_some(),
            picked,
        );
        if hot {
            let time = self.input.time;
            let since = match &self.state.hover {
                Some((k, t)) if *k == id => *t,
                _ => time,
            };
            self.hovered = Some(id.clone());
            self.state.hover = Some((id, since));
            if time - since >= 0.15 && self.tooltip.is_none() {
                let mut lines = tip();
                if let Some(why) = off.filter(|why| !why.is_empty()) {
                    lines.insert(0, (why.to_string(), WARN));
                }
                if !lines.is_empty() {
                    let at = self.input.cursor;
                    self.tooltip = Some((Rect::new(at.0, at.1, 0.0, 0.0), lines));
                }
            }
        }
        if focused {
            self.canvas.layer(LAYER_INK);
            self.outline(b, FOCUS);
            // (A tap gives the focus too: under fingers a tip is a held finger's.)
            if !self.touch {
                let mut lines = tip();
                if let Some(why) = off.filter(|why| !why.is_empty()) {
                    lines.insert(0, (why.to_string(), WARN));
                }
                self.tip_for(r, Side::Right, lines);
            }
        }
        click && off.is_none()
    }

    pub fn checkbox(&mut self, id: Id, r: Rect, label: &str, value: &mut bool) -> bool {
        let s = self.scale;
        self.claim(&id);
        let widget = id;
        let id = widget.as_str().to_string();
        let focused = self.focusable(&id);
        let (hot, _, click) = self.clicked(&id, r);
        let changed = click || (focused && self.key(Key::Enter));
        if changed {
            *value = !*value;
        }
        // The skin's box is 14 dots: drawn at its own size, never stretched.
        let side = (14.0 * s).min(r.h);
        let b = Rect::new(r.x, (r.y + (r.h - side) * 0.5).round(), side, side);
        self.canvas.layer(LAYER_PLATES);
        let piece = match (self.ground, *value) {
            (Ground::Wood, true) => "check_on",
            (Ground::Wood, false) => "check_off",
            (Ground::Paper, true) => "check_on_paper",
            (Ground::Paper, false) => "check_off_paper",
        };
        if !self.canvas.image(b.x, b.y, b.w, b.h, piece, [1.0; 4]) {
            self.canvas
                .rect(b.x, b.y, b.w, b.h, if hot { BUTTON_HOT } else { WELL });
            self.outline(b, if focused { FOCUS } else { EDGE });
            if *value {
                let m = b.inset(3.0 * s);
                self.canvas.rect(m.x, m.y, m.w, m.h, FOCUS);
            }
        } else if focused {
            self.outline(b, theme::ink_of(Ink::Gold, self.ground));
        }
        self.canvas.layer(LAYER_INK);
        self.canvas.text_in(
            self.face,
            b.x + side + 6.0 * s,
            (r.y + (r.h - self.ascent()) * 0.5).round(),
            s,
            theme::ink_of(Ink::Bone, self.ground),
            label,
        );
        let said = format!("{label}: {}", if *value { "on" } else { "off" });
        self.note_widget(SeenKind::Check, &widget, &said, r, false, *value);
        changed
    }

    /// A value between two ends, with its label above. Returns whether it changed.
    pub fn slider(
        &mut self,
        id: Id,
        r: Rect,
        label: &str,
        value: &mut f32,
        range: (f32, f32),
    ) -> bool {
        self.slider_in(id, r, label, value, range, None)
    }

    /// A slider that says its value in its caller's words ("Volume" at the left, "70%"
    /// at the right): `said` is what the value is to a player, never the number as stored.
    #[allow(dead_code)]
    pub fn slider_said(
        &mut self,
        id: Id,
        r: Rect,
        label: &str,
        value: &mut f32,
        range: (f32, f32),
        said: &str,
    ) -> bool {
        self.slider_in(id, r, label, value, range, Some(said))
    }

    fn slider_in(
        &mut self,
        id: Id,
        r: Rect,
        label: &str,
        value: &mut f32,
        range: (f32, f32),
        said: Option<&str>,
    ) -> bool {
        let s = self.scale;
        self.claim(&id);
        let widget = id;
        let id = widget.as_str().to_string();
        let focused = self.focusable(&id);
        let label_h = self.line();
        let track = Rect::new(r.x, r.y + label_h, r.w, (r.h - label_h).max(0.0));
        let (_, down, _) = self.clicked(&id, track);
        let focused = focused || self.state.focus.as_deref() == Some(id.as_str());
        let before = *value;
        let span = (range.1 - range.0).max(f32::EPSILON);
        if down {
            let t = ((self.input.cursor.0 - track.x) / track.w.max(1.0)).clamp(0.0, 1.0);
            *value = range.0 + span * t;
        }
        if focused {
            if self.key(Key::Left) {
                *value -= span / 20.0;
            }
            if self.key(Key::Right) {
                *value += span / 20.0;
            }
        }
        *value = value.clamp(range.0, range.1);
        let t = (*value - range.0) / span;
        self.canvas.layer(LAYER_INK);
        let seen = match said {
            Some(said) => {
                // The label at the left in the dim ink of the ground, what it says at the
                // right in the bright one.
                let (dim, bright) = (
                    theme::ink_of(Ink::Dim, self.ground),
                    theme::ink_of(Ink::Bone, self.ground),
                );
                self.canvas.text_in(self.face, r.x, r.y, s, dim, label);
                let w = self.text_width(said);
                self.canvas
                    .text_in(self.face, r.x + r.w - w, r.y, s, bright, said);
                format!("{label}: {said}")
            }
            None => {
                let words = format!("{label}  {value:.2}");
                self.canvas.text_in(self.face, r.x, r.y, s, FAINT, &words);
                format!("{label}: {value:.2}")
            }
        };
        let mid = track.y + track.h * 0.5;
        self.canvas.layer(LAYER_PLATES);
        if !self.canvas.frame(
            track.x,
            mid - 4.0 * s,
            track.w,
            8.0 * s,
            "slider_rail",
            s,
            [1.0; 4],
        ) {
            self.canvas.rect(
                track.x,
                mid - s,
                track.w,
                2.0 * s,
                if focused { FOCUS } else { EDGE },
            );
        }
        let knob = 6.0 * s;
        let kx = (track.x + (track.w - knob) * t).round();
        let (ky, kh) = (track.y + 2.0 * s, (track.h - 4.0 * s).max(s));
        if !self
            .canvas
            .frame(kx - s, ky, knob + 2.0 * s, kh, "slider_knob", s, [1.0; 4])
        {
            self.canvas.rect(kx, ky, knob, kh, TEXT);
        }
        if focused {
            self.outline(Rect::new(kx - s, ky, knob + 2.0 * s, kh), FOCUS);
        }
        self.canvas.layer(LAYER_INK);
        self.note_widget(SeenKind::Slider, &widget, &seen, track, false, false);
        *value != before
    }

    /// A portrait by icon key in its frame, `side` square; the initial of `name` when the
    /// atlas lacks it.
    #[allow(dead_code)]
    pub fn portrait(&mut self, r: Rect, icon: Option<&str>, name: &str) {
        let s = self.scale;
        self.canvas.layer(LAYER_PLATES);
        if !self
            .canvas
            .frame(r.x, r.y, r.w, r.h, "portrait_frame", s, [1.0; 4])
        {
            self.canvas.rect(r.x, r.y, r.w, r.h, WELL);
            self.outline(r, EDGE);
        }
        self.canvas.layer(LAYER_INK);
        let inner = r.inset(3.0 * s);
        let drawn = icon.is_some_and(|k| {
            self.canvas
                .icon(inner.x, inner.y, inner.w.min(inner.h), k, [1.0; 4])
        });
        if drawn && let Some(k) = icon {
            self.note(SeenKind::Image, k, inner);
        }
        if !drawn {
            let initial: String = name.chars().take(1).collect();
            let tw = self.canvas.width_in(self.title_face, s, &initial);
            let (lh, _) = self.canvas.metrics(self.title_face);
            self.canvas.text_in(
                self.title_face,
                (r.x + (r.w - tw) * 0.5).round(),
                (r.y + (r.h - lh * s) * 0.5).round(),
                s,
                FAINT,
                &initial,
            );
        }
    }

    /// A bar in its frame, filled to `frac`, with `text` inside it.
    #[allow(dead_code)]
    pub fn bar(&mut self, r: Rect, frac: f32, fill: [f32; 4], text: &str) {
        let s = self.scale;
        self.canvas.layer(LAYER_PLATES);
        let framed = self
            .canvas
            .frame(r.x, r.y, r.w, r.h, "bar_track", s, [1.0; 4]);
        let inner = r.inset(s);
        if !framed {
            self.canvas.rect(r.x, r.y, r.w, r.h, WELL);
        }
        let w = (inner.w * frac.clamp(0.0, 1.0)).round();
        if w > 0.0 {
            if !self
                .canvas
                .image(inner.x, inner.y, w, inner.h, "bar_fill", fill)
            {
                self.canvas.rect(inner.x, inner.y, w, inner.h, fill);
            }
            // The fill's lit upper edge.
            self.canvas
                .rect(inner.x, inner.y, w, (2.0 * s).min(inner.h * 0.5), SHINE);
        }
        self.canvas.layer(LAYER_INK);
        if !text.is_empty() {
            let tw = self.text_width(text);
            self.ink(
                (r.x + (r.w - tw) * 0.5).round(),
                (r.y + (r.h - self.ascent()) * 0.5).round(),
                TEXT,
                text,
            );
            self.note(SeenKind::Label, text, r);
        }
    }

    /// A rectangle a body is drawn into by the app (LOOK.md 5), in the open: no well,
    /// drawn over what is behind the screen (the map behind the selector, CLIENT.md
    /// 4.2; the equipment's panel, EQUIPMENT.md 4); a drag across it turns the body.
    /// (The dark well of Phase 14 is `paperdoll_in(r, true)`, which no screen draws
    /// since the equipment window.)
    pub fn paperdoll_open(&mut self, r: Rect) {
        self.paperdoll_in(r, false);
    }

    /// Whether a drag has turned a body since the client started.
    pub fn paperdoll_turned(&self) -> bool {
        self.state.paperdoll_turn != 0.0
    }

    pub(super) fn paperdoll_in(&mut self, r: Rect, well: bool) {
        let s = self.scale;
        let id = "paperdoll";
        let (_, held, _) = self.clicked(id, r);
        // A drag across the body turns it: one full turn per `TURN_DOTS` units dragged.
        // Not on the frame of the press itself, whose last cursor is wherever the
        // pointer (or the last finger) was before.
        if held && self.input.down && !self.input.pressed {
            self.state.paperdoll_turn +=
                (self.input.cursor.0 - self.input.last_cursor.0) / (TURN_DOTS * s);
        }
        if well {
            self.canvas.layer(LAYER_PLATES);
            if !self.canvas.frame(r.x, r.y, r.w, r.h, "well", s, [1.0; 4]) {
                self.canvas.rect(r.x, r.y, r.w, r.h, WELL);
                self.outline(r, EDGE);
            }
            self.canvas.layer(LAYER_INK);
        }
        self.state.paperdolls.push(Paperdoll {
            rect: r.inset(2.0 * s),
            turn: self.state.paperdoll_turn,
            open: !well,
        });
        self.note(SeenKind::Label, "paperdoll", r);
    }
}
