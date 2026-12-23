use super::*;

impl Bag {
    pub(super) fn stall_page<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        hub: &dyn HubApi,
        looks: ItemLooks<'_>,
    ) -> BagAction {
        let ready = self.ready();
        let free = self.buying.free(self.now);
        let worn_list = self.items.clone();
        let Some(stall) = &mut self.stall else {
            return BagAction::Close;
        };
        let s = ui.scale;
        let gap = 5.0 * s;
        let line = ui.line();
        let h = ui.button_height();
        let side = ui.slot_side();
        let cols = 6usize;
        let under = line;
        let grid_h = 2.0 * (side + under) + 2.0 * s;
        let inner =
            line + gap + grid_h + gap + 5.0 * line + gap + line + gap + 2.0 * line + gap + h;
        let panel = Rect::centred(ui.size(), PANEL_UNITS * s, ui.panel_height(inner, true));
        let title = if stall.mine {
            "your stall".to_string()
        } else {
            format!("{}'s stall", stall.owner)
        };
        let inner = ui.panel(panel, &title);
        let mut col = Column::new(inner, gap);
        Self::purse(ui, col.take(line), "you have", self.coin);
        let known = stall.listings.is_some();
        let listings = stall.listings.clone().unwrap_or_default();
        let things: Vec<SlotThing> = listings
            .iter()
            .map(|l| SlotThing {
                // Picked by the listing's id, not the item's (ITEMS.md 6).
                id: l.id,
                said: format!(
                    "{}  {}  {}",
                    name(&l.item),
                    headline(&l.item),
                    coin_row(l.price, PRICE_CHARS)
                ),
                under: coin_row(l.price, 9),
                under_colour: ui::FOCUS,
                fixed: true,
                ..looks.thing(&l.item)
            })
            .collect();
        let area = col.take(grid_h);
        let mut sel = listings.get(stall.picked).map(|l| l.id);
        let tip = |t: &SlotThing| {
            listings
                .iter()
                .find(|l| l.id == t.id)
                .map(|l| {
                    let mut lines = tooltip_lines(&l.item, worn_list.as_deref());
                    lines.push((format!("price: {}", coin_row(l.price, 40)), ui::FOCUS));
                    lines
                })
                .unwrap_or_default()
        };
        ui.grid(
            id!("stall.item"),
            area,
            "for sale",
            cols,
            STALL_SLOTS,
            &things,
            &mut sel,
            under,
            &tip,
        );
        if !listings.is_empty() {
            stall.picked = sel
                .and_then(|id| listings.iter().position(|l| l.id == id))
                .unwrap_or(NONE);
        }
        let picked = listings.get(stall.picked).cloned();
        let nothing = Self::nothing(known, listings.is_empty(), "nothing is for sale here");
        Self::detail(
            ui,
            // Five lines: what it is, what it does, what is worn in its place, and what
            // it is made of, which may take two (three lines of room laid the last over
            // the price).
            col.take(5.0 * line),
            picked.as_ref().map(|l| &l.item),
            self.items.as_deref(),
            nothing,
        );
        let priced = col.take(line);
        if let Some(l) = &picked {
            Self::purse(ui, priced, "price", Some(l.price));
        }
        let (id, mine) = (stall.id, stall.mine);
        self.notice_lines(ui, col.take(2.0 * line));
        // The keeper takes a thing back; anybody else buys it.
        let act = if mine { "Take back" } else { "Buy" };
        let may = picked.is_some() && ready && (mine || free);
        let row = ui.buttons(col.take(h), &[act, "Close"]);
        let pressed = ui.button_if(id!("stall.act"), row[0], act, may);
        if ui.button(id!("stall.close"), row[1], "Close") || ui.key(Key::Escape) {
            return BagAction::Close;
        }
        match (pressed, picked) {
            (true, Some(l)) if mine => {
                let op = PlayerEcon::StallUnlist { listing: l.id };
                self.ask(hub, Ask::Change("it is back in the inventory"), op);
                self.notice.clear();
                BagAction::None
            }
            (true, Some(l)) => {
                self.buying.begin(l.id, self.now);
                self.notice.clear();
                BagAction::Buy {
                    stall: id,
                    listing: l.id,
                    price: l.price,
                }
            }
            _ => BagAction::None,
        }
    }
}
