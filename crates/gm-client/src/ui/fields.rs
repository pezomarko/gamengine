use super::*;

impl<'a, C: Canvas> Ui<'a, C> {
    /// Put a field's caret at the end of its text (a screen that wrote the text itself).
    pub fn caret_to_end(&mut self, id: &Id) {
        self.state
            .carets
            .insert(id.as_str().to_string(), usize::MAX);
    }

    /// One line of text to edit, with its label above it. Returns whether it changed.
    pub fn text_field(
        &mut self,
        id: Id,
        r: Rect,
        label: &str,
        value: &mut String,
        how: Field,
    ) -> bool {
        let s = self.scale;
        self.claim(&id);
        let widget = id;
        let id = widget.as_str().to_string();
        self.fields.push((id.clone(), label.to_string()));
        let focused = self.focusable(&id);
        let label_h = self.line();
        self.canvas.layer(LAYER_INK);
        self.canvas.text_in(self.face, r.x, r.y, s, FAINT, label);
        let well = Rect::new(r.x, r.y + label_h, r.w, (r.h - label_h).max(0.0));
        let (_, _, _) = self.clicked(&id, well);
        let focused = focused || self.state.focus.as_deref() == Some(id.as_str());
        let mut chars: Vec<char> = value.chars().collect();
        let mut caret = (*self.state.carets.get(&id).unwrap_or(&chars.len())).min(chars.len());
        let mut changed = false;
        let room = self.fit(well.w - 8.0 * s);
        if focused {
            // A click puts the caret where it landed: at the character whose start is
            // nearest, measured in the face.
            if self.input.pressed && well.contains(self.input.cursor) {
                let first = first_shown(chars.len(), caret, room);
                let shown: Vec<char> = chars.iter().skip(first).take(room).copied().collect();
                let x = self.input.cursor.0 - well.x - 4.0 * s;
                let mut best = (f32::MAX, 0usize);
                for i in 0..=shown.len() {
                    let prefix: String = shown[..i].iter().collect();
                    let d = (self.text_width(&prefix) - x).abs();
                    if d < best.0 {
                        best = (d, i);
                    }
                }
                caret = (first + best.1).min(chars.len());
            }
            for i in 0..self.input.keys.len() {
                if self.used[i] {
                    continue;
                }
                let done = match self.input.keys[i] {
                    Key::Left => {
                        caret = caret.saturating_sub(1);
                        true
                    }
                    Key::Right => {
                        caret = (caret + 1).min(chars.len());
                        true
                    }
                    Key::Home => {
                        caret = 0;
                        true
                    }
                    Key::End => {
                        caret = chars.len();
                        true
                    }
                    Key::Backspace => {
                        if caret > 0 {
                            caret -= 1;
                            chars.remove(caret);
                            changed = true;
                        }
                        true
                    }
                    Key::Delete => {
                        if caret < chars.len() {
                            chars.remove(caret);
                            changed = true;
                        }
                        true
                    }
                    _ => false,
                };
                self.used[i] |= done;
            }
            if !self.text_used {
                self.text_used = true;
                let mut bytes: usize = chars.iter().map(|c| c.len_utf8()).sum();
                // An amount that arrives all at once (a paste) with anything but digits in
                // it is not an amount this field can read: `12.50` is not 1250.
                let pasted = self.input.text.chars().count() > 1;
                let amount = self.input.text.chars().all(|c| c.is_ascii_digit());
                let text = if how.digits && pasted && !amount {
                    ""
                } else {
                    self.input.text.as_str()
                };
                for c in text.chars() {
                    let fits = chars.len() < how.max_chars && bytes + c.len_utf8() <= how.max_bytes;
                    // (Full: the rest is dropped whole, not sieved for what still fits.)
                    if !fits {
                        break;
                    }
                    let known = how.any || font::has_glyph(c);
                    let wanted =
                        !(how.no_spaces && c == ' ') && (!how.digits || c.is_ascii_digit());
                    if known && wanted {
                        chars.insert(caret, c);
                        caret += 1;
                        bytes += c.len_utf8();
                        changed = true;
                    }
                }
            }
        }
        if changed {
            *value = chars.iter().collect();
        }
        self.state.carets.insert(id, caret);

        self.canvas.layer(LAYER_PLATES);
        let piece = if focused { "field_focus" } else { "field" };
        if !self
            .canvas
            .frame(well.x, well.y, well.w, well.h, piece, s, [1.0; 4])
        {
            self.canvas.rect(well.x, well.y, well.w, well.h, WELL);
            self.outline(well, if focused { FOCUS } else { EDGE });
        }
        self.canvas.layer(LAYER_INK);
        let first = first_shown(chars.len(), caret, room);
        let shown: String = chars
            .iter()
            .skip(first)
            .take(room)
            .map(|c| if how.secret { '*' } else { *c })
            .collect();
        let ty = (well.y + (well.h - self.ascent()) * 0.5).round();
        self.canvas
            .text_in(self.face, well.x + 4.0 * s, ty, s, TEXT, &shown);
        if focused && ((self.input.time * 2.0) as u32).is_multiple_of(2) {
            let before: String = shown.chars().take(caret - first).collect();
            let cx = well.x + 4.0 * s + self.text_width(&before) - s;
            self.canvas
                .rect(cx, ty - s, s, self.ascent() + 2.0 * s, FOCUS);
        }
        // A script and a test see the label, and the value unless it is a secret.
        let said = if how.secret {
            label.to_string()
        } else {
            format!("{label}: {value}")
        };
        self.note_widget(SeenKind::Field, &widget, &said, well, false, false);
        changed
    }

    /// The height a text field needs: its label and its well.
    pub fn field_height(&self) -> f32 {
        self.line() + self.button_height()
    }
}

/// The first character of a field's text that is drawn, so that the caret is in view.
pub(super) fn first_shown(len: usize, caret: usize, room: usize) -> usize {
    if len <= room || room == 0 {
        0
    } else {
        (caret + 1).saturating_sub(room).min(len - room)
    }
}
