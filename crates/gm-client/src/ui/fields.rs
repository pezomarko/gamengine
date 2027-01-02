use super::*;

/// The band under the text of a field when all of it is picked: the kit's gold, thin enough
/// to read bone on, and plainly not the well's own dark.
const PICKED_TEXT: [f32; 4] = {
    let [r, g, b, _] = palette::GOLD;
    [r, g, b, 0.2]
};

impl<'a, C: Canvas> Ui<'a, C> {
    /// Put a field's caret at the end of its text (a screen that wrote the text itself).
    pub fn caret_to_end(&mut self, id: &Id) {
        self.state
            .carets
            .insert(id.as_str().to_string(), usize::MAX);
    }

    /// All of a field's text picked, as a double click does it: what is typed next takes its
    /// place. (For a field that a click enters to write another number.)
    #[cfg(all(not(target_arch = "wasm32"), any(test, feature = "pose")))]
    pub fn pick_all(&mut self, id: &Id) {
        self.state.all_of = Some(id.as_str().to_string());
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
        let room = self.fit(well.w - 8.0 * s);
        let mut all = focused && self.state.all_of.as_deref() == Some(id.as_str());
        let mut changed = false;
        if focused {
            if self.input.pressed && self.over(well) {
                caret = self.caret_at(&chars, caret, room, well);
                all = false;
            }
            // A double click picks all of it. (Not two taps: a phone's keyboard writes in a
            // field of the page's own, which would not know, docs/WEB.md 3.6.)
            let twice = self.input.double && self.input.pressed && !self.touch;
            all |= twice && self.over(well);
            changed |= self.edit_keys(&mut chars, &mut caret, &mut all, how);
            changed |= self.typed_into(&mut chars, &mut caret, &mut all, how);
        }
        all &= !chars.is_empty();
        if all {
            self.state.all_of = Some(id.clone());
        } else if self.state.all_of.as_deref() == Some(id.as_str()) {
            self.state.all_of = None;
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
        if all {
            // All of it picked: on the plates' layer, over the well and under the letters.
            let wide = self.text_width(&shown) + 2.0 * s;
            self.canvas.layer(LAYER_PLATES);
            self.canvas.rect(
                well.x + 3.0 * s,
                ty - 2.0 * s,
                wide,
                self.ascent() + 4.0 * s,
                PICKED_TEXT,
            );
            self.canvas.layer(LAYER_INK);
        }
        self.canvas
            .text_in(self.face, well.x + 4.0 * s, ty, s, TEXT, &shown);
        if focused && !all && ((self.input.time * 2.0) as u32).is_multiple_of(2) {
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
        self.note_widget(SeenKind::Field, &widget, &said, well, false, all);
        changed
    }

    /// Where a click on a field puts the caret: at the character whose start is nearest,
    /// measured in the face.
    fn caret_at(&self, chars: &[char], caret: usize, room: usize, well: Rect) -> usize {
        let first = first_shown(chars.len(), caret, room);
        let shown: Vec<char> = chars.iter().skip(first).take(room).copied().collect();
        let x = self.input.cursor.0 - well.x - 4.0 * self.scale;
        let mut best = (f32::MAX, 0usize);
        for i in 0..=shown.len() {
            let prefix: String = shown[..i].iter().collect();
            let d = (self.text_width(&prefix) - x).abs();
            if d < best.0 {
                best = (d, i);
            }
        }
        (first + best.1).min(chars.len())
    }

    /// The keys an editor's hands know: the caret by a letter, a word (Ctrl) and to an end;
    /// a letter or a word taken off on either side; all of it picked (Ctrl+A). With all of
    /// it picked a key that takes something off takes it all, and one that moves lets go.
    fn edit_keys(
        &mut self,
        chars: &mut Vec<char>,
        caret: &mut usize,
        all: &mut bool,
        how: Field,
    ) -> bool {
        let mut changed = false;
        for i in 0..self.input.keys.len() {
            if self.used[i] {
                continue;
            }
            let key = self.input.keys[i];
            // (Where the words of a password end is nobody's to see.)
            let words = !how.secret;
            let (back, on) = match key {
                Key::Left | Key::Backspace => (caret.saturating_sub(1), *caret),
                Key::Right | Key::Delete => (*caret, (*caret + 1).min(chars.len())),
                Key::WordLeft | Key::WordBack if words => (word_back(chars, *caret), *caret),
                Key::WordRight | Key::WordOn if words => (*caret, word_on(chars, *caret)),
                Key::WordLeft | Key::WordBack | Key::Home => (0, *caret),
                Key::WordRight | Key::WordOn | Key::End => (*caret, chars.len()),
                Key::PickAll => (0, chars.len()),
                _ => continue,
            };
            self.used[i] = true;
            match key {
                Key::PickAll => {
                    (*all, *caret) = (true, on);
                    continue;
                }
                Key::Backspace | Key::Delete | Key::WordBack | Key::WordOn => {
                    let range = if *all { 0..chars.len() } else { back..on };
                    changed |= !range.is_empty();
                    *caret = range.start;
                    chars.drain(range);
                }
                Key::Left | Key::WordLeft | Key::Home => *caret = if *all { 0 } else { back },
                _ => *caret = if *all { chars.len() } else { on },
            }
            *all = false;
        }
        changed
    }

    /// The characters typed, or pasted, this frame, at the caret; in place of all of it when
    /// all of it is picked and something of what came can stand here.
    fn typed_into(
        &mut self,
        chars: &mut Vec<char>,
        caret: &mut usize,
        all: &mut bool,
        how: Field,
    ) -> bool {
        if std::mem::replace(&mut self.text_used, true) {
            return false;
        }
        // An amount that arrives all at once (a paste) with anything but digits in it is not
        // an amount this field can read: `12.50` is not 1250.
        let pasted = self.input.text.chars().count() > 1;
        let amount = self.input.text.chars().all(|c| c.is_ascii_digit());
        if how.digits && pasted && !amount {
            return false;
        }
        let wanted = |c: &char| {
            (how.any || font::has_glyph(*c))
                && !(how.no_spaces && *c == ' ')
                && (!how.digits || c.is_ascii_digit())
        };
        if *all && self.input.text.chars().any(|c| wanted(&c)) {
            chars.clear();
            (*caret, *all) = (0, false);
        }
        let mut bytes: usize = chars.iter().map(|c| c.len_utf8()).sum();
        let mut changed = false;
        for c in self.input.text.chars() {
            // (Full: the rest is dropped whole, not sieved for what still fits.)
            if chars.len() >= how.max_chars || bytes + c.len_utf8() > how.max_bytes {
                self.text_dropped = wanted(&c);
                break;
            }
            if wanted(&c) {
                chars.insert(*caret, c);
                *caret += 1;
                bytes += c.len_utf8();
                changed = true;
            }
        }
        changed
    }

    pub fn text_dropped(&self) -> bool {
        self.text_dropped
    }

    /// The height a text field needs: its label and its well.
    pub fn field_height(&self) -> f32 {
        self.line() + self.button_height()
    }
}

/// The start of the word before `caret`: over the spaces, then over the word.
fn word_back(chars: &[char], caret: usize) -> usize {
    let word = chars[..caret].iter().rposition(|c| *c != ' ');
    let space = |end: usize| chars[..end].iter().rposition(|c| *c == ' ');
    word.and_then(space).map_or(0, |at| at + 1)
}

/// The start of the word after `caret`: over the rest of this one, then over the spaces.
fn word_on(chars: &[char], caret: usize) -> usize {
    let rest = |from: usize, space: bool| {
        let next = chars[from..].iter().position(|c| (*c == ' ') == space);
        next.map_or(chars.len(), |n| from + n)
    };
    rest(rest(caret, true), false)
}

/// The first character of a field's text that is drawn, so that the caret is in view.
pub(super) fn first_shown(len: usize, caret: usize, room: usize) -> usize {
    if len <= room || room == 0 {
        0
    } else {
        (caret + 1).saturating_sub(room).min(len - room)
    }
}
