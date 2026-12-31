use super::*;

impl<'a, C: Canvas> Ui<'a, C> {
    /// Rows of columns, one of them selected. `columns` are where each cell starts, as a
    /// part of the list's width.
    pub fn list(
        &mut self,
        id: Id,
        r: Rect,
        columns: &[f32],
        rows: &[Vec<String>],
        selected: &mut usize,
    ) -> ListEvent {
        self.list_marked(id, r, columns, rows, &[], selected)
    }

    /// A list some of whose rows are marked (`marks` by row; rows past its end are
    /// plain): one that calls for a second look is drawn in the colour of a warning, one
    /// that is gone is drawn faint with a line through it. (PARTY.md 6: what was not
    /// agreed to, and what was taken back.)
    pub fn list_marked(
        &mut self,
        id: Id,
        r: Rect,
        columns: &[f32],
        rows: &[Vec<String>],
        marks: &[RowMark],
        selected: &mut usize,
    ) -> ListEvent {
        let s = self.scale;
        self.claim(&id);
        let keys = std::mem::take(&mut self.keys);
        let faces = std::mem::take(&mut self.faces);
        let ids = Self::ids_of(&id, rows.len(), |i| keys.get(i).map_or("", String::as_str));
        let id = id.as_str().to_string();
        let focused = self.focusable(&id);
        // (Under fingers a row is ten dots higher, and fewer are seen at a time.)
        let more = if self.touch { 10.0 * s } else { 0.0 };
        let plain = self.line() + 2.0 * s + more;
        // A row of people is as high as its face, which fills it.
        let (row_h, face) = match faces.is_empty() {
            true => (plain, 0.0),
            false => (plain.max(self.face_row()), plain.max(self.face_row()) - s),
        };
        let room = ((r.h - 2.0 * s) / row_h).floor().max(1.0) as usize;
        let mut event = ListEvent::None;
        let before = *selected;
        if rows.is_empty() {
            *selected = if *selected == NONE { NONE } else { 0 };
        } else if *selected != NONE {
            *selected = (*selected).min(rows.len() - 1);
        }
        let mut first = *self.state.scrolls.get(&id).unwrap_or(&0);
        let hot = self.over(r);
        if self.input.pressed && hot {
            self.state.focus = Some(id.clone());
        }
        let focused = focused || self.state.focus.as_deref() == Some(id.as_str());
        if focused && !rows.is_empty() {
            let last = rows.len() - 1;
            for i in 0..self.input.keys.len() {
                if self.used[i] {
                    continue;
                }
                // With nothing picked the keys start from an end.
                let nothing = *selected == NONE;
                let done = match self.input.keys[i] {
                    Key::Up | Key::PageUp | Key::End if nothing => {
                        *selected = last;
                        true
                    }
                    Key::Down | Key::PageDown | Key::Home if nothing => {
                        *selected = 0;
                        true
                    }
                    // A pad's arrow at the list's end leaves it (`UiInput::roam`).
                    Key::Up if self.input.roam && *selected == 0 => false,
                    Key::Down if self.input.roam && *selected == last => false,
                    Key::Up => {
                        *selected = selected.saturating_sub(1);
                        true
                    }
                    Key::Down => {
                        *selected = (*selected + 1).min(last);
                        true
                    }
                    Key::PageUp => {
                        *selected = selected.saturating_sub(room);
                        true
                    }
                    Key::PageDown => {
                        *selected = (*selected + room).min(last);
                        true
                    }
                    Key::Home => {
                        *selected = 0;
                        true
                    }
                    Key::End => {
                        *selected = last;
                        true
                    }
                    Key::Enter => {
                        if !nothing {
                            event = ListEvent::Activated;
                        }
                        true
                    }
                    _ => false,
                };
                self.used[i] |= done;
            }
        }
        if hot && self.input.wheel != 0.0 {
            let turn = -self.input.wheel.round() as i64;
            first = (first as i64 + turn).clamp(0, rows.len().saturating_sub(room) as i64) as usize;
        }
        // The selection stays in view when the keys moved it, and when it was changed
        // from outside since this list was last drawn (the character played last, the
        // one just made).
        let moved = *selected != before || self.state.selections.get(&id) != Some(&*selected);
        if moved && *selected != NONE {
            if *selected < first {
                first = *selected;
            } else if *selected >= first + room {
                first = *selected + 1 - room;
            }
        }
        first = first.min(rows.len().saturating_sub(room));

        self.canvas.layer(LAYER_PLATES);
        if !self.canvas.frame(r.x, r.y, r.w, r.h, "well", s, [1.0; 4]) {
            self.canvas.rect(r.x, r.y, r.w, r.h, WELL);
            self.outline(r, if focused { FOCUS } else { EDGE });
        } else if focused {
            self.outline(r, FOCUS);
        }
        self.canvas.layer(LAYER_INK);
        for (i, row) in rows.iter().enumerate().skip(first).take(room) {
            let rr = Rect::new(
                r.x + s,
                r.y + s + row_h * (i - first) as f32,
                r.w - 2.0 * s,
                row_h,
            );
            let over = self.over(rr);
            if over {
                self.row_over = Some((id.clone(), i));
            }
            let off = marks.get(i) == Some(&RowMark::Off);
            if self.input.pressed && over && !off {
                // A double click activates the row both of its presses were on.
                let here = Some((id.clone(), i));
                if self.input.double && self.state.last_row == here {
                    event = ListEvent::Activated;
                }
                *selected = i;
                self.state.last_row = here;
                self.row_pressed = true;
            }
            if i == *selected || marks.get(i) == Some(&RowMark::Picked) {
                self.canvas.rect(rr.x, rr.y, rr.w, rr.h, PICKED);
            } else if over && !off {
                self.canvas.rect(rr.x, rr.y, rr.w, rr.h, BUTTON);
            }
            if face > 0.0 {
                let at = Rect::new(rr.x + s, rr.y + s, face, face);
                let key = faces.get(i).and_then(|f| f.as_deref());
                self.row_face(at, key, row.first().map_or("", String::as_str));
            }
            for (c, cell) in row.iter().enumerate() {
                let from = columns.get(c).copied().unwrap_or(0.0);
                let to = columns.get(c + 1).copied().unwrap_or(1.0);
                // The first column stands after the face; the others where they always do.
                let after = if c == 0 { face } else { 0.0 };
                let x = rr.x + 4.0 * s + (rr.w - 8.0 * s) * from + after;
                let room = (rr.w - 8.0 * s) * (to - from) - 2.0 * s - after;
                let shown = self.fit_text(room, cell);
                if shown.len() < cell.len() {
                    self.cut.push(cell.clone());
                }
                let mark = marks.get(i).copied().unwrap_or(RowMark::Plain);
                let ink = match mark {
                    RowMark::Marked => WARN,
                    RowMark::Struck => OFF,
                    RowMark::Off => OFF_DIM,
                    RowMark::Plain | RowMark::Picked if c == 0 => TEXT,
                    RowMark::Plain | RowMark::Picked => FAINT,
                };
                // The letters in the row's middle, beside the middle of a face.
                let y = rr.y + ((row_h - self.ascent()) * 0.5).round();
                self.canvas.text_in(self.face, x, y, s, ink, &shown);
            }
            if marks.get(i) == Some(&RowMark::Struck) {
                let y = rr.y + rr.h * 0.5;
                self.canvas.rect(rr.x + 3.0 * s, y, rr.w - 6.0 * s, s, OFF);
            }
            self.note_widget(
                SeenKind::Row,
                &ids[i],
                &row.join("  "),
                rr,
                marks.get(i) == Some(&RowMark::Off),
                i == *selected,
            );
        }
        // A bar on the right says where in the list the window is, and moves it
        // (LOOK.md 2.4: a scrollbar, for a machine without a wheel).
        if rows.len() > room {
            first = self.scrollbar(&id, r, first, rows.len(), room);
        }
        self.state.scrolls.insert(id.clone(), first);
        self.state.selections.insert(id, *selected);
        if event == ListEvent::None && *selected != before {
            event = ListEvent::Picked;
        }
        event
    }

    /// The small head a row of people begins with: the picture on the well's dark, without
    /// the frame, which would leave of a head this small a few dots.
    fn row_face(&mut self, r: Rect, icon: Option<&str>, name: &str) {
        self.canvas.layer(LAYER_PLATES);
        self.canvas.rect(r.x, r.y, r.w, r.h, WELL);
        self.canvas.layer(LAYER_INK);
        match icon {
            Some(key) if self.canvas.icon(r.x, r.y, r.w, key, [1.0; 4]) => {
                self.note(SeenKind::Image, key, r);
            }
            _ => {
                let initial: String = name.chars().take(1).collect();
                let x = r.x + (r.w - self.canvas.width_in(self.face, self.scale, &initial)) * 0.5;
                let y = r.y + (r.h - self.ascent()) * 0.5;
                self.canvas
                    .text_in(self.face, x.round(), y.round(), self.scale, FAINT, &initial);
            }
        }
    }

    /// The row of the list `id` the cursor is over, once that list was drawn
    /// this frame (what a line under the lists describes).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn row_over(&self, id: &Id) -> Option<usize> {
        self.row_over
            .as_ref()
            .filter(|(n, _)| n == id.as_str())
            .map(|(_, i)| *i)
    }

    /// A scrollbar at the right edge of `r` for a window of `room` of `len` rows starting
    /// at `first`; returns the new `first` (a drag on the knob, a click on the rail).
    pub(super) fn scrollbar(
        &mut self,
        id: &str,
        r: Rect,
        first: usize,
        len: usize,
        room: usize,
    ) -> usize {
        let s = self.scale;
        let track = Rect::new(r.x + r.w - 7.0 * s, r.y + 2.0 * s, 6.0 * s, r.h - 4.0 * s);
        let past = len.saturating_sub(room).max(1);
        let bar = (track.h * room as f32 / len as f32).max(8.0 * s);
        let mut first = first.min(past);
        let bar_id = format!("scroll:{id}");
        let (_, held, _) = self.clicked(&bar_id, track);
        if held && self.input.down {
            let t = ((self.input.cursor.1 - track.y - bar * 0.5) / (track.h - bar).max(1.0))
                .clamp(0.0, 1.0);
            first = (t * past as f32).round() as usize;
        }
        let at = (track.h - bar) * first as f32 / past as f32;
        self.canvas.layer(LAYER_INK);
        if !self.canvas.frame(
            track.x,
            track.y,
            track.w,
            track.h,
            "scroll_rail",
            s,
            [1.0; 4],
        ) {
            self.canvas
                .rect(track.x + 2.0 * s, track.y, 2.0 * s, track.h, WELL);
        }
        if !self.canvas.frame(
            track.x,
            track.y + at,
            track.w,
            bar,
            "scroll_knob",
            s,
            [1.0; 4],
        ) {
            self.canvas
                .rect(track.x + 2.0 * s, track.y + at, 2.0 * s, bar, EDGE);
        }
        first
    }
}
