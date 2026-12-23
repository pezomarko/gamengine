use super::*;

impl People {
    pub(super) fn read_tavern(&mut self, hub: &dyn HubApi) {
        self.ask(hub, What::Tavern, PlayerEcon::Tavern);
        self.ask(hub, What::Hires, PlayerEcon::Hires);
        self.ask(hub, What::Listed, PlayerEcon::HireListed);
    }

    pub(super) fn tavern_page<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        hub: &dyn HubApi,
        unix: u64,
    ) -> PeopleAction {
        let s = ui.scale;
        let gap = 5.0 * s;
        let line = ui.line();
        let h = ui.button_height();
        let list = ui.list_height(4);
        let hires = ui.list_height(2);
        let inner = 2.0 * line
            + gap
            + list
            + gap
            + 2.0 * line
            + gap
            + hires
            + gap
            + line
            + gap
            + ui.field_height()
            + gap
            + 2.0 * line
            + gap
            + h;
        let panel = Rect::centred(ui.size(), PANEL_UNITS * s, ui.panel_height(inner, true));
        let inner = ui.panel(panel, "tavern");
        let mut col = Column::new(inner, gap);
        // What ECONOMY.md 11 rules, said before anybody pays.
        ui.paragraph(
            col.take(2.0 * line),
            ui::FAINT,
            "A hire is for twelve hours. Its owner may take it back at any time: nothing is refunded.",
        );
        let t = &mut self.tavern;
        let for_hire: Vec<TavernRow> = t.list.clone().unwrap_or_default();
        let rows: Vec<Vec<String>> = for_hire
            .iter()
            .map(|r| {
                let hired = match r.hires {
                    0 => String::new(),
                    n => format!("hired {n}x"),
                };
                vec![r.name.clone(), r.role.clone(), coin_row(r.price, 12), hired]
            })
            .collect();
        ui.focus_default(&id!("tavern.row"));
        ui.row_keys(for_hire.iter().map(|r| r.name.as_str()));
        ui.list(
            id!("tavern.row"),
            col.take(list),
            &[0.0, 0.38, 0.52, 0.8],
            &rows,
            &mut t.picked,
        );
        let picked = for_hire.get(t.picked).cloned();
        // The picked one in full: what it is in the hub's words, and the whole price a
        // hire is made at.
        let cost = col.take(2.0 * line);
        match (&picked, t.list.is_some(), for_hire.is_empty()) {
            (Some(row), _, _) => {
                let what = format!("{}, {}", row.what, row.role);
                ui.label(cost.x, cost.y, cost.w, ui::TEXT, &what);
                // (The longest name and the dearest price fit the line together; the
                // label is bounded so that a cut would be recorded, not drawn over.)
                let label = format!("{} for", row.name);
                let parts = coin_parts(row.price);
                let price_w: f32 = parts.iter().map(|(t, _)| ui.text_width(t)).sum::<f32>()
                    + (parts.len() as f32) * ADVANCE * s;
                let room = cost.w - price_w - 2.0 * ADVANCE * s;
                ui.label(cost.x, cost.y + line, room.max(1.0), ui::FAINT, &label);
                let x = cost.x + ui.text_width(&label).min(room) + 2.0 * ADVANCE * s;
                ui.spans(x, cost.y + line, &parts);
            }
            (None, true, true) => ui.label(cost.x, cost.y, cost.w, ui::FAINT, "nobody is for hire"),
            (None, true, false) => ui.label(cost.x, cost.y, cost.w, ui::FAINT, "pick one to hire"),
            (None, false, _) => {}
        }
        let mine: Vec<HireRow> = t.hires.clone().unwrap_or_default();
        let hired_rows: Vec<Vec<String>> = mine
            .iter()
            .map(|r| vec![r.name.clone(), r.role.clone(), until(r.ends_at, unix)])
            .collect();
        ui.row_keys(mine.iter().map(|r| r.name.as_str()));
        ui.list(
            id!("tavern.hired"),
            col.take(hires),
            &[0.0, 0.42, 0.62],
            &hired_rows,
            &mut t.hired,
        );
        let hired = mine.get(t.hired).map(|r| r.hire);
        let listing = col.take(line);
        match t.listed {
            Some(0) => ui.label(
                listing.x,
                listing.y,
                listing.w,
                ui::FAINT,
                "not for hire: name a price to list this character",
            ),
            Some(price) => {
                let label = "this character is for hire at";
                let parts = coin_parts(price);
                let price_w: f32 = parts.iter().map(|(t, _)| ui.text_width(t)).sum::<f32>()
                    + (parts.len() as f32) * ADVANCE * s;
                let room = listing.w - price_w - 2.0 * ADVANCE * s;
                ui.label(listing.x, listing.y, room.max(1.0), ui::FAINT, label);
                let x = listing.x + ui.text_width(label).min(room) + 2.0 * ADVANCE * s;
                ui.spans(x, listing.y, &parts);
            }
            None => {}
        }
        let fields = col.take(ui.field_height());
        coin_fields(ui, &id!("tavern.price"), fields, gap, &mut t.price);
        let price = silver_of(&t.price).filter(|p| *p > 0);
        let listed = t.listed;
        let known = t.list.is_some();
        let ready = !self.busy() && known;
        self.notice_lines(ui, col.take(2.0 * line));
        let row = ui.buttons(
            col.take(h),
            &["Hire", "Dismiss", "List", "Withdraw", "Back"],
        );
        let mut op: Option<(&'static str, PlayerEcon)> = None;
        if ui.button_if(
            id!("tavern.hire"),
            row[0],
            "Hire",
            ready && picked.is_some(),
        ) && let Some(row) = &picked
        {
            // At the price shown: the hub refuses when it is another now.
            let hire = PlayerEcon::Hire {
                avatar: row.character,
                price: row.price,
            };
            op = Some((
                "hired: it joins your squad at the next zone you enter",
                hire,
            ));
        }
        if ui.button_if(
            id!("tavern.dismiss"),
            row[1],
            "Dismiss",
            ready && hired.is_some(),
        ) && let Some(hire) = hired
        {
            op = Some(("sent away", PlayerEcon::Dismiss { hire }));
        }
        if ui.button_if(id!("tavern.list"), row[2], "List", ready && price.is_some())
            && let Some(price) = price
        {
            op = Some((
                "listed: it serves while you are away",
                PlayerEcon::HireList { price },
            ));
        }
        if ui.button_if(
            id!("tavern.withdraw"),
            row[3],
            "Withdraw",
            ready && listed.is_some_and(|p| p > 0),
        ) {
            op = Some(("not for hire any more", PlayerEcon::HireUnlist));
        }
        if ui.button(id!("tavern.back"), row[4], "Back") || ui.key(Key::Escape) {
            self.page = Page::People;
            self.notice.clear();
            return PeopleAction::None;
        }
        if let Some((done, op)) = op {
            self.notice.clear();
            self.ask(hub, What::Tavernly(done), op);
        }
        PeopleAction::None
    }

    // ---------- answers ----------
}
