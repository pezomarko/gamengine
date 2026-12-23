use super::*;

impl Bag {
    /// The account's storage: where what a closed stall could not hand back is, and
    /// where a full inventory is emptied into.
    pub(super) fn storage_page<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        hub: &dyn HubApi,
        looks: ItemLooks<'_>,
    ) -> BagAction {
        let s = ui.scale;
        let gap = 5.0 * s;
        let line = ui.line();
        let h = ui.button_height();
        let side = ui.slot_side();
        let cols = 8usize;
        let grid_h = 4.0 * side + 3.0 * 2.0 * s;
        let inner = grid_h + gap + 3.0 * line + gap + 2.0 * line + gap + h;
        let panel = Rect::centred(ui.size(), PANEL_UNITS * s, ui.panel_height(inner, true));
        let inner = ui.panel(panel, "storage");
        let mut col = Column::new(inner, gap);
        let stored: Vec<ItemSummary> = self.stored.clone().unwrap_or_default();
        let things: Vec<SlotThing> = stored.iter().map(|i| looks.thing(i)).collect();
        let area = col.take(grid_h);
        let mut sel = stored.get(self.stored_picked).map(|i| i.id);
        let worn_list = self.items.clone();
        let tip = |t: &SlotThing| {
            stored
                .iter()
                .find(|i| i.id == t.id)
                .map(|i| tooltip_lines(i, worn_list.as_deref()))
                .unwrap_or_default()
        };
        ui.grid(
            id!("storage.stored"),
            area,
            "stored",
            cols,
            STORAGE_SLOTS,
            &things,
            &mut sel,
            0.0,
            &tip,
        );
        if !stored.is_empty() {
            self.stored_picked = sel
                .and_then(|id| stored.iter().position(|i| i.id == id))
                .unwrap_or(NONE);
        }
        let picked = stored.get(self.stored_picked).cloned();
        let nothing = Self::nothing(
            self.stored.is_some(),
            stored.is_empty(),
            "nothing is stored",
        );
        Self::detail(
            ui,
            col.take(3.0 * line),
            picked.as_ref(),
            self.items.as_deref(),
            nothing,
        );
        self.notice_lines(ui, col.take(2.0 * line));
        let may = self.ready() && picked.is_some();
        let row = ui.buttons(col.take(h), &["Take", "Back"]);
        let take = ui.button_if(id!("storage.take"), row[0], "Take", may);
        if ui.button(id!("storage.back"), row[1], "Back") || ui.key(Key::Escape) {
            self.page = Page::Inventory;
            self.notice.clear();
            return BagAction::None;
        }
        if let (true, Some(item)) = (take, picked) {
            let op = PlayerEcon::StorageWithdraw { item: item.id };
            self.ask(hub, Ask::Change("it is in the inventory"), op);
            self.notice.clear();
        }
        BagAction::None
    }

    /// The price named so far, in silver; `None` while it is not one.
    pub(super) fn price(&self) -> Option<i64> {
        silver_of(&self.price).filter(|total| *total > 0)
    }

    pub(super) fn price_page<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        hub: &dyn HubApi,
    ) -> BagAction {
        let item = self.selling_item().cloned();
        let s = ui.scale;
        let gap = 6.0 * s;
        let line = ui.line();
        let h = ui.button_height();
        // (Three lines for what is said: this panel is the narrow one.)
        let inner = line + gap + ui.field_height() + gap + line + gap + 3.0 * line + gap + h;
        let panel = Rect::centred(ui.size(), 250.0 * s, ui.panel_height(inner, true));
        let inner = ui.panel(panel, "price");
        let mut col = Column::new(inner, gap);
        let what = col.take(line);
        if let Some(item) = &item {
            let said = format!("{}  {}", name(item), headline(item));
            ui.label(what.x, what.y, what.w, ui::TEXT, &said);
        }
        // Gold and silver apart, and the whole said back in words before it is sent: a
        // price is never a row of digits to miscount.
        let fields = col.take(ui.field_height());
        ui.focus_default(&id!("price.gold"));
        coin_fields(ui, &id!("price"), fields, gap, &mut self.price);
        let price = self.price();
        let shown = col.take(line);
        match price {
            Some(silver) => Self::purse(ui, shown, "for", Some(silver)),
            None => ui.label(shown.x, shown.y, shown.w, ui::FAINT, "name a price"),
        }
        self.notice_lines(ui, col.take(3.0 * line));
        let may = self.ready() && price.is_some() && item.is_some();
        let row = ui.buttons(col.take(h), &["List it", "Back"]);
        let mut list = ui.button_if(id!("price.list_it"), row[0], "List it", may);
        if ui.button(id!("price.back"), row[1], "Back") || ui.key(Key::Escape) {
            self.page = Page::Inventory;
            self.selling = None;
            self.notice.clear();
            return BagAction::None;
        }
        list |= may && ui.key(Key::Enter);
        if let (true, Some(price), Some(item)) = (list, price, item) {
            let op = PlayerEcon::StallList {
                item: item.id,
                price,
            };
            self.ask(hub, Ask::Change("it is in your stall"), op);
            self.notice.clear();
        }
        BagAction::None
    }
}
