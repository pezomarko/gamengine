use super::pack::{BODY_LINES_MORE, Body, Detail, PACK_W, button_why, button_width, docked};
use super::*;
use crate::ui::{Ink, Row, Style};

/// A stall's window: what is for sale as a grid with each price under its picture, the
/// picked thing in words beside what the buyer wears, its price whole, and **Buy** (at
/// one's own stall **Take back**).
struct Wares<'v> {
    things: &'v [SlotThing],
    listings: &'v [ListingSummary],
    worn: Option<&'v [ItemSummary]>,
    sel: Option<i64>,
    detail: Detail,
    /// The picked thing's price, whole: what a purchase is made at.
    price: Option<i64>,
    /// The buyer's purse, once the hub has said.
    coin: Option<i64>,
    style: gm_core::vocab::Mode,
    act: &'static str,
    /// Why the button is off.
    act_off: Option<&'static str>,
}

struct WaresEvents {
    sel: Option<i64>,
    act: bool,
}

impl Body for Wares<'_> {
    type Out = WaresEvents;

    /// What the buyer has (the bar is the keeper's name, as long as a name gets), two
    /// rows of cells with a line for the price under each, the picked thing in words, its
    /// price, the button.
    fn rows<C: Canvas>(&self, ui: &Ui<'_, C>) -> Vec<f32> {
        vec![
            ui.line_of(Style::Text),
            2.0 * (ui.slot_side() + ui.line()) + 2.0 * ui.scale,
            Detail::height(ui, BODY_LINES_MORE),
            ui.line_of(Style::Text),
            ui.button_height(),
        ]
    }

    fn body<C: Canvas>(&self, ui: &mut Ui<'_, C>, rows: &[Rect]) -> WaresEvents {
        let s = ui.scale;
        let under = ui.line();
        let [purse, grid, detail, priced, buttons] = [rows[0], rows[1], rows[2], rows[3], rows[4]];
        if let Some(coin) = self.coin {
            let coin = gm_words::num::coin_in(coin);
            let said = say(W::UiStallYouHave, &[("coin", (&coin).into())]);
            ui.text(Style::Text, Ink::Dim, purse.x, purse.y, &said);
        }
        let (listings, worn, style) = (self.listings, self.worn, self.style);
        let tips = |t: &SlotThing| {
            listings
                .iter()
                .find(|l| l.id == t.id)
                .map(|l| {
                    let mut lines = goods::tip_for(&l.item, worn, style);
                    lines.push((price_of(l.price), ui::ink_of(Ink::Gold, ui::Ground::Wood)));
                    lines
                })
                .unwrap_or_default()
        };
        let mut sel = self.sel;
        ui.grid(
            id!("stall.item"),
            grid,
            "for sale",
            6,
            STALL_SLOTS,
            self.things,
            &mut sel,
            under,
            &tips,
        );
        self.detail.draw(ui, detail);
        if let Some(price) = self.price {
            ui.text(Style::Text, Ink::Gold, priced.x, priced.y, &price_of(price));
        }
        let mut row = Row::new(buttons, 4.0 * s);
        let at = row.take(button_width(ui, self.act));
        let act = button_why(ui, id!("stall.act"), at, self.act, self.act_off);
        WaresEvents { sel, act }
    }
}

/// A price for under a picture: short and whole when it fits (`3g 20s`), else its gold and
/// a `+` that says there is more (the line under the grid has all of it, and that is the
/// price a purchase is made at), else nothing. Never a number cut in the middle.
fn under_price(silver: i64, fits: impl Fn(&str) -> bool) -> String {
    let whole = crate::describe::coin_short(silver);
    if fits(&whole) {
        return whole;
    }
    let gold = format!(
        "{}+",
        crate::describe::coin_short(silver - silver % SILVER_PER_GOLD)
    );
    match fits(&gold) {
        true => gold,
        false => String::new(),
    }
}

/// `Price: 1 gold 20 silver`.
fn price_of(silver: i64) -> String {
    let coin = crate::describe::coin(silver);
    say(W::UiStallPriceOf, &[("coin", (&coin).into())])
}

impl Bag {
    /// The stall the body stands at (ITEMS.md 6.4), where the inventory's window stands.
    pub(super) fn stall_page<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        hub: &dyn HubApi,
        looks: ItemLooks<'_>,
    ) -> BagAction {
        let held = self.held();
        let free = self.buying.free(self.now);
        let said = self.said(Window::Stall);
        let style = self.hands.style;
        let Some(stall) = &mut self.stall else {
            return BagAction::Close;
        };
        let title = match stall.mine {
            true => w(W::UiStallTitleYours).to_string(),
            false => say(W::UiStallTitleTheirs, &[("name", (&stall.owner).into())]),
        };
        let known = stall.listings.is_some();
        let listings = stall.listings.clone().unwrap_or_default();
        let gold = ui::ink_of(Ink::Gold, ui::Ground::Wood);
        let things: Vec<SlotThing> = listings
            .iter()
            .map(|l| {
                let thing = looks.slot(&l.item);
                SlotThing {
                    // Picked by the listing's id, not the item's (ITEMS.md 6).
                    id: l.id,
                    said: format!("{}  {}", thing.said, crate::describe::coin(l.price)),
                    under: under_price(l.price, |t| ui.text_width(t) <= ui.slot_side()),
                    under_colour: gold,
                    fixed: true,
                    ..thing
                }
            })
            .collect();
        let picked = listings.get(stall.picked).cloned();
        let detail = match &picked {
            Some(l) => Detail::of(&l.item, looks, "", self.items.as_deref(), style, false),
            None => Self::nothing(known, listings.is_empty(), W::UiStallEmpty, W::UiStallPick),
        };
        let (id, mine) = (stall.id, stall.mine);
        // The keeper takes a thing back; anybody else buys it.
        let act = match mine {
            true => w(W::UiStallTakeBack),
            false => w(W::UiStallBuy),
        };
        let act_off = match &picked {
            None => Some(w(W::UiStallWhyPick)),
            Some(_) if held.is_some() => held,
            Some(_) if !mine && !free => Some(w(W::UiInventoryWhyWait)),
            Some(_) => None,
        };
        let page = Wares {
            things: &things,
            listings: &listings,
            worn: self.items.as_deref(),
            sel: picked.as_ref().map(|l| l.id),
            detail: detail.saying(said),
            price: picked.as_ref().map(|l| l.price),
            coin: self.coin,
            style,
            act,
            act_off,
        };
        // A name is data: the head face, or the text face for one too long for the bar.
        let keeper = stall.face.as_deref();
        let taken = if keeper.is_some() { 82.0 } else { 60.0 };
        let style = match ui.measure(Style::Head, &title) <= (PACK_W - taken) * ui.scale {
            true => Style::Head,
            false => Style::Text,
        };
        let title = (style, title.as_str());
        let (at, closed, events) = docked(ui, &id!("stall"), keeper, title, &page);
        if !listings.is_empty() {
            let before = stall.picked;
            stall.picked = events
                .sel
                .and_then(|id| listings.iter().position(|l| l.id == id))
                .unwrap_or(NONE);
            if stall.picked != before {
                self.unsay(Window::Stall);
            }
        }
        if closed {
            return BagAction::Close;
        }
        let asked = match (events.act, picked) {
            (true, Some(l)) if mine => {
                let op = PlayerEcon::StallUnlist { listing: l.id };
                self.ask(hub, Ask::Change(Window::Stall, w(W::UiStallBackInBag)), op);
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
        };
        self.room_beside = super::pack::room_beside(ui, at).is_some();
        // The character's own inventory stands beside what is for sale; what the stall was
        // asked goes first.
        let beside = self.beside_stall(ui, hub, looks, at);
        match asked {
            BagAction::None => beside,
            asked => asked,
        }
    }
}
