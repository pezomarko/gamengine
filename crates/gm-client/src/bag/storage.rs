use super::pack::{
    BODY_LINES, BODY_LINES_MORE, Body, Detail, TIP_CHARS, button_why, button_width, docked,
};
use super::*;
use crate::ui::{Ink, Row, Style};

/// The storage's window: what is stored as a grid, the picked thing in words, **Take**
/// and **Back**.
struct Stored<'v> {
    things: &'v [SlotThing],
    stored: &'v [ItemSummary],
    worn: Option<&'v [ItemSummary]>,
    sel: Option<i64>,
    detail: Detail,
    style: gm_core::vocab::Mode,
    /// Why **Take** is off.
    take_off: Option<&'static str>,
}

/// What a frame of the storage was asked: what is picked now, **Take**, **Back**.
struct StoredEvents {
    sel: Option<i64>,
    take: bool,
    back: bool,
}

impl Body for Stored<'_> {
    type Out = StoredEvents;

    fn rows<C: Canvas>(&self, ui: &Ui<'_, C>) -> Vec<f32> {
        vec![
            4.0 * ui.slot_side() + 3.0 * 2.0 * ui.scale,
            Detail::height(ui, BODY_LINES_MORE),
            ui.button_height(),
        ]
    }

    fn body<C: Canvas>(&self, ui: &mut Ui<'_, C>, rows: &[Rect]) -> StoredEvents {
        let s = ui.scale;
        let [grid, detail, buttons] = [rows[0], rows[1], rows[2]];
        let (stored, worn, style) = (self.stored, self.worn, self.style);
        let tips = |t: &SlotThing| {
            stored
                .iter()
                .find(|i| i.id == t.id)
                .map(|i| tip(i, worn, style, TIP_CHARS))
                .unwrap_or_default()
        };
        let mut sel = self.sel;
        ui.grid(
            id!("storage.item"),
            grid,
            "stored",
            6,
            STORAGE_SLOTS,
            self.things,
            &mut sel,
            0.0,
            &tips,
        );
        self.detail.draw(ui, detail);
        let mut row = Row::new(buttons, 4.0 * s);
        let (take, back) = (w(W::UiStorageTake), w(W::UiStorageBack));
        let at = row.take(button_width(ui, take));
        let take = button_why(ui, id!("storage.take"), at, take, self.take_off);
        let at = row.take(button_width(ui, back));
        let back = ui.button(id!("storage.back"), at, back);
        StoredEvents { sel, take, back }
    }
}

/// The price's window: the thing being sold, the two fields, the whole said back in
/// words, **Put up for sale** and **Back**.
struct Pricing<'v> {
    detail: Detail,
    fields: &'v [String; 2],
    price: Option<i64>,
    /// Why the listing's button is off.
    list_off: Option<&'static str>,
}

struct PricingEvents {
    fields: [String; 2],
    list: bool,
    back: bool,
}

impl Body for Pricing<'_> {
    type Out = PricingEvents;

    fn rows<C: Canvas>(&self, ui: &Ui<'_, C>) -> Vec<f32> {
        vec![
            Detail::height(ui, BODY_LINES),
            ui.field_height(),
            ui.line_of(Style::Text),
            ui.button_height(),
        ]
    }

    fn body<C: Canvas>(&self, ui: &mut Ui<'_, C>, rows: &[Rect]) -> PricingEvents {
        let s = ui.scale;
        let [detail, fields_row, shown, buttons] = [rows[0], rows[1], rows[2], rows[3]];
        self.detail.draw(ui, detail);
        // Gold and silver apart, and the whole said back in words before it is sent: a
        // price is never a row of digits to miscount.
        let mut fields = self.fields.clone();
        let halves = Row::new(fields_row, 5.0 * s).split(2);
        let units = [
            (id!("price.gold"), w(W::UiStallGold), 10),
            (id!("price.silver"), w(W::UiStallSilver), 2),
        ];
        for (i, (id, label, digits)) in units.into_iter().enumerate() {
            ui.text_field(id, halves[i], label, &mut fields[i], Field::number(digits));
        }
        match self.price {
            Some(silver) => {
                let coin = crate::describe::coin(silver);
                let said = say(W::UiStallForPrice, &[("coin", (&coin).into())]);
                ui.text(Style::Text, Ink::Gold, shown.x, shown.y, &said);
            }
            None => {
                ui.text(
                    Style::Text,
                    Ink::Dim,
                    shown.x,
                    shown.y,
                    w(W::UiStallNamePrice),
                );
            }
        }
        let mut row = Row::new(buttons, 4.0 * s);
        let (list, back) = (w(W::UiStallList), w(W::UiStallBack));
        let at = row.take(button_width(ui, list));
        let list = button_why(ui, id!("price.list_it"), at, list, self.list_off);
        let at = row.take(button_width(ui, back));
        let back = ui.button(id!("price.back"), at, back);
        PricingEvents { fields, list, back }
    }
}

impl Bag {
    /// The account's storage (ITEMS.md 6.2): where what a closed stall could not hand
    /// back is, and where a full inventory is emptied into. It stands where the
    /// inventory's window stood.
    pub(super) fn storage_page<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        hub: &dyn HubApi,
        looks: ItemLooks<'_>,
    ) -> BagAction {
        let stored: Vec<ItemSummary> = self.stored.clone().unwrap_or_default();
        let things: Vec<SlotThing> = stored.iter().map(|i| looks.slot(i)).collect();
        let picked = stored.get(self.stored_picked).cloned();
        let style = self.hands.style;
        let detail = match &picked {
            Some(item) => Detail::of(
                item,
                looks,
                w(W::UiInventorySitsStored),
                self.items.as_deref(),
                style,
            ),
            None => Self::nothing(
                self.stored.is_some(),
                stored.is_empty(),
                W::UiStorageEmpty,
                W::UiStoragePick,
            ),
        };
        let take_off = match &picked {
            None => Some(w(W::UiStorageWhyPick)),
            Some(_) => self.held(),
        };
        let page = Stored {
            things: &things,
            stored: &stored,
            worn: self.items.as_deref(),
            sel: picked.as_ref().map(|i| i.id),
            detail: detail.saying(self.said()),
            style,
            take_off,
        };
        let title = (Style::Title, w(W::UiStorageTitle));
        let (_, closed, events) = docked(ui, &id!("storage"), title, &page);
        if !stored.is_empty() {
            let before = self.stored_picked;
            self.stored_picked = events
                .sel
                .and_then(|id| stored.iter().position(|i| i.id == id))
                .unwrap_or(NONE);
            if self.stored_picked != before {
                self.notice.clear();
            }
        }
        if events.back || closed {
            self.page = Page::Inventory;
            self.notice.clear();
            return BagAction::None;
        }
        if let (true, Some(item)) = (events.take, picked) {
            let op = PlayerEcon::StorageWithdraw { item: item.id };
            self.ask(hub, Ask::Change(w(W::UiStorageTaken)), op);
            self.notice.clear();
        }
        BagAction::None
    }

    /// The price named so far, in silver; `None` while it is not one.
    pub(super) fn price(&self) -> Option<i64> {
        silver_of(&self.price).filter(|total| *total > 0)
    }

    /// The price of a thing put up for sale (ITEMS.md 6.3), for the item it was opened
    /// for and no other.
    pub(super) fn price_page<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        hub: &dyn HubApi,
        looks: ItemLooks<'_>,
    ) -> BagAction {
        let item = self.selling_item().cloned();
        let price = self.price();
        let detail = match &item {
            Some(item) => Detail::of(
                item,
                looks,
                w(W::UiInventorySitsHere),
                None,
                self.hands.style,
            ),
            None => Detail::default(),
        };
        let list_off = match (price, &item) {
            (None, _) | (_, None) => Some(w(W::UiStallNamePrice)),
            _ => self.held(),
        };
        ui.focus_default(&id!("price.gold"));
        let page = Pricing {
            detail: detail.saying(self.said()),
            fields: &self.price,
            price,
            list_off,
        };
        let title = (Style::Title, w(W::UiStallPrice));
        let (_, closed, events) = docked(ui, &id!("price"), title, &page);
        self.price = events.fields;
        if events.back || closed {
            self.page = Page::Inventory;
            self.selling = None;
            self.notice.clear();
            return BagAction::None;
        }
        let list = events.list || (list_off.is_none() && ui.key(Key::Enter));
        if let (true, Some(price), Some(item)) = (list, price, item) {
            let op = PlayerEcon::StallList {
                item: item.id,
                price,
            };
            self.ask(hub, Ask::Change(w(W::UiStallListed)), op);
            self.notice.clear();
        }
        BagAction::None
    }
}
