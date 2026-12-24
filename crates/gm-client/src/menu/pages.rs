use super::*;

impl GameMenu {
    pub(super) fn main<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        hub: Option<(&dyn HubApi, SessionId)>,
        offers: Offers,
    ) -> MenuAction {
        let s = ui.scale;
        let gap = 5.0 * s;
        let h = ui.button_height();
        let rows =
            if offers.gm { 11.0 } else { 10.0 } + offers.page_fullscreen.map_or(0.0, |_| 1.0);
        let inner = rows * (h + gap) + 2.0 * ui.line();
        let panel = Rect::centred(ui.size(), 160.0 * s, ui.panel_height(inner, true));
        let inner = ui.panel(panel, "menu");
        let mut col = Column::new(inner, gap);
        if ui.button(id!("menu.back"), col.take(h), "Resume") || ui.key(Key::Escape) {
            return MenuAction::Resume;
        }
        if ui.button_if(
            id!("menu.inventory"),
            col.take(h),
            "Inventory",
            offers.inventory,
        ) {
            return MenuAction::Inventory;
        }
        if ui.button_if(
            id!("menu.equipment"),
            col.take(h),
            "Equipment",
            offers.equipment,
        ) {
            return MenuAction::Equipment;
        }
        if ui.button_if(id!("menu.people"), col.take(h), "People", offers.people) {
            return MenuAction::People;
        }
        if ui.button_if(
            id!("menu.character"),
            col.take(h),
            "Character",
            offers.people,
        ) {
            return MenuAction::Character;
        }
        #[cfg(not(target_arch = "wasm32"))]
        if offers.gm && ui.button(id!("menu.game_master"), col.take(h), "Game master") {
            return MenuAction::Gm;
        }
        if ui.button_if(
            id!("menu.travel"),
            col.take(h),
            "Travel",
            offers.travel && hub.is_some(),
        ) && let Some((hub, session)) = hub
        {
            self.page = Page::Travel;
            self.notice.clear();
            self.wait = Some(hub.call(PlayerRequest::ListZones { session }));
        }
        if let Some(on) = offers.page_fullscreen
            && ui.button(
                id!("menu.fullscreen"),
                col.take(h),
                if on { "Leave fullscreen" } else { "Fullscreen" },
            )
        {
            return MenuAction::PageFullscreen;
        }
        if ui.button(id!("menu.settings"), col.take(h), "Settings") {
            self.page = Page::Settings;
        }
        if ui.button(id!("menu.keys"), col.take(h), "Keys") {
            self.page = Page::Keys;
        }
        if ui.button_if(id!("menu.leave"), col.take(h), "Leave", offers.leave) {
            return MenuAction::Leave;
        }
        if ui.button_if(id!("menu.quit"), col.take(h), "Quit", offers.quit) {
            return MenuAction::Quit;
        }
        // There is no pause in a shared world.
        ui.paragraph(
            col.rest(),
            ui::FAINT,
            "The world goes on while this is open.",
        );
        MenuAction::None
    }

    /// What the keys do, for the style played and what the hands are on (the action
    /// map's page, `keys::page`): nothing else tells a new player. Two columns where the
    /// frame has the room (the hands, then the windows and the people), else one.
    pub(super) fn keys<C: Canvas>(&mut self, ui: &mut Ui<'_, C>, offers: Offers) -> MenuAction {
        let lines = keys::page(offers.style, offers.platform, offers.gm);
        let s = ui.scale;
        let gap = 6.0 * s;
        let line = ui.line();
        let (wide, between) = (290.0 * s, 14.0 * s);
        let two = ui.size().0 >= 2.0 * wide + between + 24.0 * s;
        // A column is its groups' headings and their lines.
        let mut cols: Vec<Vec<(&str, &str)>> = vec![Vec::new()];
        let mut group = None;
        for l in &lines {
            if group != Some(l.group) {
                group = Some(l.group);
                if two && l.group == keys::Group::Windows {
                    cols.push(Vec::new());
                }
                cols.last_mut()
                    .expect("a column")
                    .push(("", l.group.name()));
            }
            cols.last_mut()
                .expect("a column")
                .push((l.keys.as_str(), l.does));
        }
        let rows = cols.iter().map(Vec::len).max().unwrap_or(0) as f32;
        let n = cols.len() as f32;
        let inner = rows * line + gap + ui.button_height();
        let panel = Rect::centred(
            ui.size(),
            n * wide + (n - 1.0) * between + 16.0 * s,
            ui.panel_height(inner, true),
        );
        let title = format!("keys: {} style", offers.style.name());
        let inner = ui.panel(panel, &title);
        for (i, rows) in cols.iter().enumerate() {
            let x = inner.x + i as f32 * (wide + between);
            let mut col = Column::new(Rect::new(x, inner.y, wide, inner.h), 0.0);
            for (keys, does) in rows {
                key_row(ui, col.take(line), keys, does);
            }
        }
        let back = Rect::new(
            inner.x,
            inner.y + rows * line + gap,
            inner.w,
            ui.button_height(),
        );
        let row = ui.buttons(back, &["Back"]);
        if ui.button(id!("keys.back"), row[0], "Back") || ui.key(Key::Escape) {
            self.page = Page::Main;
        }
        MenuAction::None
    }

    pub(super) fn travel<C: Canvas>(&mut self, ui: &mut Ui<'_, C>, here: &str) -> MenuAction {
        if let Some(answer) = self.wait.as_ref().and_then(|w| w.take()) {
            self.wait = None;
            match answer {
                Ok(PlayerResponse::Zones(zones)) => {
                    self.zones = zones;
                    self.picked = self.zones.iter().position(|z| z.id != here).unwrap_or(0);
                }
                // (Not printed whole: the words for every answer of the hub's would be
                // carried by every browser for this one line.)
                Ok(_) => self.notice = "the hub answered something else".into(),
                Err(e) => self.notice = e.to_string(),
            }
        }
        let s = ui.scale;
        let gap = 6.0 * s;
        let list = ui.list_height(6);
        let inner = list + gap + ui.line() + gap + ui.button_height();
        let panel = Rect::centred(ui.size(), 260.0 * s, ui.panel_height(inner, true));
        let inner = ui.panel(panel, "travel");
        let mut col = Column::new(inner, gap);
        // A zone that cannot be gone to says why: this one, a full one, one a browser
        // cannot reach. (What a zone asks of a character, the zone itself answers.)
        let closed = |z: &ZoneSummary| {
            if z.id == here {
                Some("here")
            } else if z.players >= z.max_players {
                Some("full")
            } else if cfg!(target_arch = "wasm32") && !z.web {
                Some("not from a browser")
            } else {
                None
            }
        };
        let rows: Vec<Vec<String>> = self
            .zones
            .iter()
            .map(|z| {
                vec![
                    z.id.clone(),
                    z.map.clone(),
                    match closed(z) {
                        Some(why) => why.to_string(),
                        None => format!("{} playing", z.players),
                    },
                ]
            })
            .collect();
        ui.focus_default(&id!("travel.row"));
        ui.row_keys(self.zones.iter().map(|z| z.id.as_str()));
        let event = ui.list(
            id!("travel.row"),
            col.take(list),
            &[0.0, 0.36, 0.64],
            &rows,
            &mut self.picked,
        );
        let notice = col.take(ui.line());
        if self.wait.is_some() {
            ui.label(notice.x, notice.y, notice.w, ui::FAINT, "asking the hub");
        } else if !self.notice.is_empty() {
            ui.label(notice.x, notice.y, notice.w, ui::WARN, &self.notice);
        }
        let row = ui.buttons(col.take(ui.button_height()), &["Go", "Back"]);
        let target = self.zones.get(self.picked).filter(|z| closed(z).is_none());
        let mut go = ui.button_if(id!("travel.go"), row[0], "Go", target.is_some());
        go |= target.is_some() && event == ListEvent::Activated;
        if ui.button(id!("travel.back"), row[1], "Back") || ui.key(Key::Escape) {
            self.page = Page::Main;
        }
        // Enter that no button took is the page's own: Go.
        go |= target.is_some() && ui.key(Key::Enter);
        match (go, target) {
            (true, Some(zone)) => MenuAction::Travel(zone.id.clone()),
            _ => MenuAction::None,
        }
    }

    pub(super) fn settings<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        offers: Offers,
        settings: &mut Settings,
    ) -> MenuAction {
        let s = ui.scale;
        let gap = 6.0 * s;
        let h = ui.button_height();
        let boxes = if offers.fullscreen { 4.0 } else { 3.0 };
        let inner = 4.0 * (ui.field_height() + gap) + boxes * (h + gap) + h;
        let panel = Rect::centred(ui.size(), 240.0 * s, ui.panel_height(inner, true));
        let inner = ui.panel(panel, "settings");
        let mut col = Column::new(inner, gap);
        let mut changed = ui.slider(
            id!("settings.mouse_sensitivity"),
            col.take(ui.field_height()),
            "mouse sensitivity",
            &mut settings.sensitivity,
            SENSITIVITY_RANGE,
        );
        // The sound (SOUND.md 3.2): how loud, and whether at all.
        let mut volume = settings.volume.min(100) as f32;
        if ui.slider(
            id!("settings.volume"),
            col.take(ui.field_height()),
            "volume",
            &mut volume,
            (0.0, 100.0),
        ) {
            settings.volume = volume.round() as u8;
            changed = true;
        }
        changed |= ui.checkbox(
            id!("settings.no_sound"),
            col.take(h),
            "no sound",
            &mut settings.mute,
        );
        // The size of everything drawn here: what the window gives, or one of four.
        let mut size = settings.ui_scale.min(4) as usize;
        if ui.choice(
            id!("settings.size_of_text"),
            col.take(ui.field_height()),
            "size of text",
            &["by the window", "1", "2", "3", "4"],
            &mut size,
        ) {
            settings.ui_scale = size as u8;
            changed = true;
        }
        // How fine the world's surfaces are drawn (CONTENT.md 15.2): from the next place.
        let mut detail = settings.world_detail.min(2) as usize;
        if ui.choice(
            id!("settings.world_detail"),
            col.take(ui.field_height()),
            "the world's detail",
            &["by the device", "low", "high"],
            &mut detail,
        ) {
            settings.world_detail = detail as u8;
            changed = true;
        }
        changed |= ui.checkbox(
            id!("settings.invert_mouse"),
            col.take(h),
            "invert the mouse's up and down",
            &mut settings.invert,
        );
        if offers.fullscreen {
            changed |= ui.checkbox(
                id!("settings.fullscreen"),
                col.take(h),
                "fullscreen",
                &mut settings.fullscreen,
            );
        }
        let row = ui.buttons(col.take(h), &["Back"]);
        if ui.button(id!("settings.back"), row[0], "Back") || ui.key(Key::Escape) {
            self.page = Page::Main;
        }
        if changed {
            MenuAction::Changed
        } else {
            MenuAction::None
        }
    }
}

/// A row of the Keys page: the caps, and what they do; a group's heading with no caps.
fn key_row<C: Canvas>(ui: &mut Ui<'_, C>, row: Rect, keys: &str, does: &str) {
    if keys.is_empty() {
        ui.label(row.x, row.y, row.w, ui::FOCUS, does);
    } else {
        ui.label(row.x, row.y, row.w * 0.34, ui::TEXT, keys);
        ui.label(row.x + row.w * 0.36, row.y, row.w * 0.64, ui::FAINT, does);
    }
}
