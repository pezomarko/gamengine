use super::*;

impl<'a, C: Canvas> Ui<'a, C> {
    /// The side of a slot at this scale (LOOK.md 2.4: 36 dots, an icon of 32 with a rim).
    pub fn slot_side(&self) -> f32 {
        36.0 * self.scale
    }

    /// A grid of `cols` slots across `r`: each thing by its id, with its icon key (an
    /// icon the atlas lacks is drawn as the thing's initial), its name, its corner mark
    /// (`worn`, `new`, `taken`) and a line under the cell (a price). Hovering shows the
    /// tooltip the caller gives for the hovered thing; a press picks; a press that moves
    /// starts a drag. `selected` is the id picked (`None` for nothing; a thing that is
    /// gone unpicks itself, ITEMS.md 6). Returns the event, as a list does.
    #[allow(clippy::too_many_arguments)]
    pub fn grid(
        &mut self,
        id: Id,
        r: Rect,
        name: &str,
        cols: usize,
        capacity: usize,
        things: &[SlotThing],
        selected: &mut Option<i64>,
        under: f32,
        tooltip: &dyn Fn(&SlotThing) -> TipLines,
    ) -> ListEvent {
        let s = self.scale;
        self.claim(&id);
        let ids = Self::ids_of(&id, things.len(), |i| things[i].key.as_str());
        let id = id.as_str().to_string();
        let side = self.slot_side();
        let gap = 2.0 * s;
        let cols = cols.max(1);
        let rows_shown = ((r.h + gap) / (side + under + gap)).floor().max(1.0) as usize;
        let rows_all = things.len().max(capacity).div_ceil(cols).max(1);
        let mut first_row = *self.state.scrolls.get(&id).unwrap_or(&0);
        let hot_grid = self.over(r);
        if hot_grid && self.input.wheel != 0.0 {
            let turn = -self.input.wheel.round() as i64;
            first_row = (first_row as i64 + turn)
                .clamp(0, rows_all.saturating_sub(rows_shown) as i64)
                as usize;
        }
        first_row = first_row.min(rows_all.saturating_sub(rows_shown));
        // The thing picked must still be there.
        if let Some(sel) = *selected
            && !things.iter().any(|t| t.id == sel)
        {
            *selected = None;
        }
        let before = *selected;
        let mut event = ListEvent::None;
        // With the keyboard on the grid the arrows move the pick from thing to thing and
        // Enter acts on it, as a double click does.
        let focused = self.focusable(&id);
        if focused && !things.is_empty() {
            let at = selected.and_then(|sel| things.iter().position(|t| t.id == sel));
            let last = things.len() - 1;
            let mut to = at;
            if self.key(Key::Right) {
                to = Some(to.map_or(0, |i| (i + 1).min(last)));
            }
            if self.key(Key::Left) {
                to = Some(to.map_or(0, |i| i.saturating_sub(1)));
            }
            if self.key(Key::Down) {
                to = Some(to.map_or(0, |i| if i + cols <= last { i + cols } else { i }));
            }
            if self.key(Key::Up) {
                to = Some(to.map_or(0, |i| i.checked_sub(cols).unwrap_or(i)));
            }
            if to != at
                && let Some(i) = to
            {
                *selected = Some(things[i].id);
                let row = i / cols;
                if row < first_row {
                    first_row = row;
                } else if row >= first_row + rows_shown {
                    first_row = row + 1 - rows_shown;
                }
            }
            if selected.is_some() && self.key(Key::Enter) {
                event = ListEvent::Activated;
            }
        }
        let dropped_here = self
            .state
            .drag_ended
            .as_ref()
            .filter(|d| d.live && self.over(r))
            .cloned();
        if let Some(d) = &dropped_here {
            self.dropped = Some((name.to_string(), d.grid.clone()));
        }
        let mut hovered: Option<usize> = None;
        let mut hovered_at = r;
        for (i, thing) in things.iter().enumerate() {
            let (row, col) = (i / cols, i % cols);
            if row < first_row || row >= first_row + rows_shown {
                continue;
            }
            let cell = Rect::new(
                r.x + col as f32 * (side + gap),
                r.y + (row - first_row) as f32 * (side + under + gap),
                side,
                side,
            );
            let over = self.over(cell);
            let thing_id = format!("{id}:{}", thing.id);
            if over {
                hovered = Some(i);
                hovered_at = cell;
            }
            if self.input.pressed && over {
                let here = Some((id.clone(), i));
                if self.input.double && self.state.last_row == here {
                    event = ListEvent::Activated;
                }
                *selected = Some(thing.id);
                self.state.last_row = here;
                self.row_pressed = true;
                self.state.focus = Some(id.clone());
                if !thing.fixed {
                    self.state.drag = Some(Drag {
                        grid: name.to_string(),
                        id: thing.id,
                        icon: thing.icon.clone(),
                        name: thing.name.clone(),
                        from: self.input.cursor,
                        live: false,
                    });
                }
            }
            let picked = *selected == Some(thing.id);
            let piece = if thing.off {
                "slot_off"
            } else if picked {
                "slot_picked"
            } else if thing.worn {
                "slot_worn"
            } else if over {
                "slot_hot"
            } else {
                "slot"
            };
            self.canvas.layer(LAYER_PLATES);
            if !self
                .canvas
                .frame(cell.x, cell.y, cell.w, cell.h, piece, s, [1.0; 4])
            {
                let fill = if picked {
                    PICKED
                } else if over {
                    BUTTON
                } else {
                    WELL
                };
                self.canvas.rect(cell.x, cell.y, cell.w, cell.h, fill);
                self.outline(
                    cell,
                    if thing.worn {
                        [0.3, 0.7, 0.3, 1.0]
                    } else {
                        EDGE
                    },
                );
            }
            self.canvas.layer(LAYER_INK);
            if thing.bad {
                self.outline(cell, WARN);
            }
            let inner = cell.inset(2.0 * s);
            let tint = if thing.off {
                [0.5, 0.5, 0.5, 1.0]
            } else {
                [1.0; 4]
            };
            let drawn = thing
                .icon
                .as_deref()
                .is_some_and(|k| self.canvas.icon(inner.x, inner.y, inner.w, k, tint));
            if drawn && let Some(k) = &thing.icon {
                self.note(SeenKind::Image, k, inner);
            }
            if !drawn {
                // No picture: the thing's initial, large, as a glyph of its own.
                let initial: String = thing.name.chars().take(2).collect();
                let tw = self.canvas.width_in(self.title_face, s, &initial);
                let (lh, _) = self.canvas.metrics(self.title_face);
                self.canvas.text_in(
                    self.title_face,
                    (cell.x + (cell.w - tw) * 0.5).round(),
                    (cell.y + (cell.h - lh * s) * 0.5).round(),
                    s,
                    if thing.off { OFF } else { FAINT },
                    &initial,
                );
            }
            if let Some(mark) = thing.mark {
                let m = 12.0 * s;
                let piece = match mark {
                    SlotMark::Worn => "mark_worn",
                    SlotMark::New => "mark_new",
                    SlotMark::Taken => "mark_taken",
                };
                if !self
                    .canvas
                    .image(cell.x + cell.w - m - s, cell.y + s, m, m, piece, [1.0; 4])
                {
                    let colour = match mark {
                        SlotMark::Worn => [0.3, 0.75, 0.3, 1.0],
                        SlotMark::New => FOCUS,
                        SlotMark::Taken => WARN,
                    };
                    self.canvas
                        .rect(cell.x + cell.w - m - s, cell.y + s, m, m, colour);
                }
            }
            if let Some(count) = thing.count.filter(|c| *c > 1) {
                let t = count.to_string();
                let tw = self.text_width(&t);
                self.ink(
                    cell.x + cell.w - tw - 2.0 * s,
                    cell.y + cell.h - self.ascent() - 2.0 * s,
                    TEXT,
                    &t,
                );
            }
            if under > 0.0 && !thing.under.is_empty() {
                let shown = self.fit_text(side, &thing.under);
                let tw = self.text_width(&shown);
                self.ink(
                    (cell.x + (cell.w - tw) * 0.5).round(),
                    cell.y + cell.h + s,
                    thing.under_colour,
                    &shown,
                );
            }
            // A script finds the thing by its words, as it found the row.
            let said = if !thing.said.is_empty() {
                thing.said.clone()
            } else if thing.under.is_empty() {
                thing.name.clone()
            } else {
                format!("{}  {}", thing.name, thing.under)
            };
            self.note_widget(
                SeenKind::Row,
                &ids[i],
                &said,
                cell,
                thing.off,
                *selected == Some(thing.id),
            );
            let _ = thing_id;
        }
        // The keyboard's place: a gold rim round the thing picked.
        if focused
            && let Some(i) = selected.and_then(|sel| things.iter().position(|t| t.id == sel))
            && (first_row..first_row + rows_shown).contains(&(i / cols))
        {
            let cell = Rect::new(
                r.x + (i % cols) as f32 * (side + gap),
                r.y + (i / cols - first_row) as f32 * (side + under + gap),
                side,
                side,
            );
            self.canvas.layer(LAYER_INK);
            self.outline(cell, FOCUS);
        }
        // The empty slots up to the capacity: wells with nothing in them.
        for i in things.len()..capacity {
            let (row, col) = (i / cols, i % cols);
            if row < first_row || row >= first_row + rows_shown {
                continue;
            }
            let cell = Rect::new(
                r.x + col as f32 * (side + gap),
                r.y + (row - first_row) as f32 * (side + under + gap),
                side,
                side,
            );
            self.canvas.layer(LAYER_PLATES);
            if !self
                .canvas
                .frame(cell.x, cell.y, cell.w, cell.h, "slot", s, [1.0; 4])
            {
                self.canvas.rect(cell.x, cell.y, cell.w, cell.h, WELL);
                self.outline(cell, EDGE);
            }
            self.canvas.layer(LAYER_INK);
        }
        if rows_all > rows_shown {
            first_row = self.scrollbar(&id, r, first_row, rows_all, rows_shown);
        }
        self.state.scrolls.insert(id.clone(), first_row);
        // The tooltip, after 150 ms over one thing (LOOK.md 2.4).
        if let Some(i) = hovered {
            let key = format!("{id}:{}", things[i].id);
            let since = match &self.state.hover {
                Some((k, t)) if *k == key => *t,
                _ => self.input.time,
            };
            self.hovered = Some(key.clone());
            self.state.hover = Some((key, since));
            if self.input.time - since >= 0.15 && self.state.drag.as_ref().is_none_or(|d| !d.live) {
                let lines = tooltip(&things[i]);
                // Beside its cell, not at the pointer: a tip never covers its subject.
                if !lines.is_empty() {
                    self.tip_for(hovered_at, Side::Right, lines);
                }
            }
        }
        if event == ListEvent::None && *selected != before {
            event = ListEvent::Picked;
        }
        event
    }

    /// A drop that ended on the grid or slot called `onto` this frame, from a slot of
    /// `from`: the thing's id. Asked after the grids were drawn.
    pub fn dropped(&self, onto: &str) -> Option<(String, i64)> {
        let d = self.state.drag_ended.as_ref()?;
        if !d.live {
            return None;
        }
        match &self.dropped {
            Some((target, from)) if target == onto => Some((from.clone(), d.id)),
            _ => None,
        }
    }

    /// A single slot that takes a drop (the weapon or armour slot of the equip panel,
    /// LOOK.md 4): drawn like a grid's cell with what is in it, named for scripts, and
    /// `Some(id)` when a dragged thing was let go on it this frame.
    pub fn drop_slot(
        &mut self,
        id: Id,
        r: Rect,
        name: &str,
        thing: Option<&SlotThing>,
        tooltip: &dyn Fn(&SlotThing) -> TipLines,
    ) -> Option<(String, i64)> {
        self.drop_slot_ghost(id, r, (name, name), thing, tooltip)
    }

    /// The same, the picture of what goes in it named apart from the words it says: an
    /// empty slot draws the skin's `slot_ghost_<ghost>` ("core", "gem": the same picture
    /// for "Gem 1" and "Gem 2"), and where the skin has none, `name` in the box.
    pub fn drop_slot_ghost(
        &mut self,
        id: Id,
        r: Rect,
        named: (&str, &str),
        thing: Option<&SlotThing>,
        tooltip: &dyn Fn(&SlotThing) -> TipLines,
    ) -> Option<(String, i64)> {
        self.slot(id, r, named, thing, None, tooltip).1
    }

    pub fn pick_slot(
        &mut self,
        id: Id,
        r: Rect,
        name: &str,
        thing: Option<&SlotThing>,
        on: bool,
        tooltip: &dyn Fn(&SlotThing) -> TipLines,
    ) -> (bool, Option<(String, i64)>) {
        self.slot(id, r, (name, name), thing, Some(on), tooltip)
    }

    fn slot(
        &mut self,
        id: Id,
        r: Rect,
        (name, ghost): (&str, &str),
        thing: Option<&SlotThing>,
        pick: Option<bool>,
        tooltip: &dyn Fn(&SlotThing) -> TipLines,
    ) -> (bool, Option<(String, i64)>) {
        self.claim(&id);
        let focused = self.focusable(id.as_str());
        let s = self.scale;
        let over = self.over(r);
        let pressed =
            pick.is_some() && ((self.input.pressed && over) || (focused && self.key(Key::Enter)));
        let on = pressed || pick == Some(true);
        let dragging = self.state.drag.as_ref().is_some_and(|d| d.live);
        // A press on what is in the slot may become a drag out of it (a worn thing dragged
        // into the grid comes off; Gemini's review).
        if self.input.pressed
            && over
            && let Some(t) = thing
        {
            self.state.focus = Some(id.as_str().to_string());
            self.state.drag = Some(Drag {
                grid: name.to_string(),
                id: t.id,
                icon: t.icon.clone(),
                name: t.name.clone(),
                from: self.input.cursor,
                live: false,
            });
        }
        let piece = if over && dragging {
            "slot_hot"
        } else if on {
            "slot_picked"
        } else if thing.is_some() {
            "slot_worn"
        } else {
            "slot"
        };
        self.canvas.layer(LAYER_PLATES);
        if !self.canvas.frame(r.x, r.y, r.w, r.h, piece, s, [1.0; 4]) {
            let fill = if on { PICKED } else { WELL };
            self.canvas.rect(r.x, r.y, r.w, r.h, fill);
            self.outline(r, if over && dragging { FOCUS } else { EDGE });
        }
        self.canvas.layer(LAYER_INK);
        match thing {
            Some(t) => {
                let inner = r.inset(2.0 * s);
                let drawn = t
                    .icon
                    .as_deref()
                    .is_some_and(|k| self.canvas.icon(inner.x, inner.y, inner.w, k, [1.0; 4]));
                if drawn && let Some(k) = &t.icon {
                    self.note(SeenKind::Image, k, inner);
                }
                if !drawn {
                    let initial: String = t.name.chars().take(2).collect();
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
                self.note_widget(
                    SeenKind::Row,
                    &id,
                    &format!("{name}: {}", t.name),
                    r,
                    false,
                    on,
                );
                if over {
                    let key = id.as_str().to_string();
                    let since = match &self.state.hover {
                        _ if pressed => f32::INFINITY,
                        Some((k, t)) if *k == key => *t,
                        _ => self.input.time,
                    };
                    self.hovered = Some(key.clone());
                    self.state.hover = Some((key, since));
                    if self.input.time - since >= 0.15 && !dragging {
                        let lines = tooltip(t);
                        if !lines.is_empty() {
                            self.tip_for(r, Side::Right, lines);
                        }
                    }
                }
            }
            None => {
                // What goes here, whole: in small print when the word is wider than
                // the slot.
                // The silhouette of what goes in a place of the equipment (the skin's
                // `slot_ghost_<place>`), else the word.
                let side = (24.0 * s).min(r.w);
                let (gx, gy) = (r.x + (r.w - side) * 0.5, r.y + (r.h - side) * 0.5);
                let piece = format!("slot_ghost_{ghost}");
                let drawn = self
                    .canvas
                    .image(gx.round(), gy.round(), side, side, &piece, [1.0; 4]);
                let room = if drawn { 0.0 } else { r.w - 2.0 * s };
                let face = if self.text_width(name) <= room {
                    self.face
                } else {
                    theme::face_of(Style::Small, self.face != FaceId::Small, false).0
                };
                let mut shown = name.to_string();
                while self.canvas.width_in(face, s, &shown) > room && shown.pop().is_some() {}
                let tw = self.canvas.width_in(face, s, &shown);
                let (_, ascent) = self.canvas.metrics(face);
                self.canvas.text_in(
                    face,
                    (r.x + (r.w - tw) * 0.5).round(),
                    (r.y + (r.h - ascent * s) * 0.5).round(),
                    s,
                    OFF,
                    &shown,
                );
                self.note_widget(
                    SeenKind::Row,
                    &id,
                    &format!("{name}: nothing"),
                    r,
                    false,
                    on,
                );
            }
        }
        // With the keyboard on the slot: a gold rim, and what is in it said beside it.
        if focused {
            self.canvas.layer(LAYER_INK);
            self.outline(r, FOCUS);
            if let Some(t) = thing {
                self.tip_for(r, Side::Right, tooltip(t));
            }
        }
        let dropped = self.state.drag_ended.as_ref();
        let dropped = dropped.filter(|d| d.live && over);
        (pressed, dropped.map(|d| (d.grid.clone(), d.id)))
    }
}
