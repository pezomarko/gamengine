use super::pack::{Act, BAR, Detail, Pack, PackEvents, SELL, STORE, USE, WEAR};
use super::*;

/// How long after a stack was used the inventory is asked for again: the use takes its
/// time in the zone (MODES.md 11.3) and the hub hears of it after.
const USED_LOOK: Duration = Duration::from_millis(2500);

impl Bag {
    /// The inventory (ITEMS.md 6.1): its own window docked to the right edge (`pack.rs`),
    /// and beside it whatever `beside` draws: my character's window, whose gear takes
    /// the drags (CLIENT.md 4.5.1). A drag from the grid onto a place wears; a worn thing
    /// dragged into the grid comes off; the buttons do the same (LOOK.md 1.3). With its
    /// window hidden the inventory still asks the hub and answers the gear.
    pub(super) fn inventory_page<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        hub: &dyn HubApi,
        keeps_stall: bool,
        looks: ItemLooks<'_>,
        beside: Beside<'_, C>,
    ) -> BagAction {
        let items: Vec<ItemSummary> = self.items.clone().unwrap_or_default();
        // Escape closes the inventory's window before what stands beside it (the window
        // on top goes first; a script's Escape closes one window).
        if self.show_grid && ui.key(Key::Escape) {
            self.show_grid = false;
            self.drop_unsent();
            return BagAction::Close;
        }
        let picked = items.get(self.picked).cloned();
        let mut dock = None;
        let mut events = PackEvents::default();
        if self.show_grid {
            let things: Vec<SlotThing> = items.iter().map(|i| self.cell(i, looks)).collect();
            let pack = Pack {
                things: &things,
                items: &items,
                sel: picked.as_ref().map(|i| i.id),
                detail: self.detail_of(picked.as_ref(), &items, looks),
                quick: self.bar_things(&items, looks),
                hands: self.hands,
                acts: self.acts(picked.as_ref(), keeps_stall),
            };
            let (rect, said) = pack.frame(ui, self.coin);
            dock = Some(rect.x);
            events = said;
        }
        let gear = self.beside(ui, &items, looks, dock, beside);
        // A wearable thing on its way out of the grid turns what stands beside to the
        // places it goes to (EQUIPMENT.md 4.1): whoever never pressed the gear's key
        // finds them by picking a sword up.
        let wearable = |id: i64| {
            items
                .iter()
                .any(|i| i.id == id && i.place != PLACE_NONE && !i.worn)
        };
        let lifted = !gear.shown && matches!(ui.dragging(), Some(("items", id)) if wearable(id));
        match self.after_panels(ui, hub, &items, events, gear) {
            BagAction::None if lifted => BagAction::Gear,
            action => action,
        }
    }

    /// What stands beside the inventory's window is drawn, with what the inventory
    /// knows of the gear: the hub's list, what is on its way to the zone, why nothing
    /// more may be asked, and what was last said.
    fn beside<C: Canvas>(
        &self,
        ui: &mut Ui<'_, C>,
        items: &[ItemSummary],
        looks: ItemLooks<'_>,
        dock: Option<f32>,
        beside: Beside<'_, C>,
    ) -> GearEvents {
        let said = self.said();
        let busy: Vec<(i64, &'static str)> =
            self.wants.all().map(|w| (w.item(), w.words())).collect();
        let coming: Vec<(u8, i64)> = PLACE_NAMES
            .iter()
            .enumerate()
            .map(|(index, _)| gm_hub_proto::protocol::place_code(index))
            .filter_map(|code| self.wanted_in(code, items).map(|i| (code, i.id)))
            .collect();
        let stale = self.old.contains(&true) && self.asks.is_empty();
        let held = match (stale, self.wants.full()) {
            (true, _) => Some(w(W::UiInventoryStale)),
            (false, true) => Some(w(W::UiInventoryWhyWait)),
            _ => None,
        };
        beside(
            ui,
            GearFacts {
                items: self.items.as_deref(),
                asking: !self.asks.is_empty() || self.wearing.waiting(),
                held,
                busy: &busy,
                coming: &coming,
                said: said
                    .as_ref()
                    .map(|(text, ink)| (text.as_str(), *ink == ui::Ink::Bad)),
                looks,
                inventory: true,
            },
            dock,
        )
    }

    /// An item's cell in the grid: marked, and said to be on its way, while a wear or a
    /// take-off of it waits for the zone.
    fn cell(&self, item: &ItemSummary, looks: ItemLooks<'_>) -> SlotThing {
        let mut thing = looks.slot(item);
        if let Some(want) = self.wants.of(item.id) {
            thing.mark = Some(SlotMark::New);
            thing.said = format!("{}  {}", thing.said, want.words());
        }
        thing
    }

    /// What the lines under the grid say: the picked thing, or that there is none.
    fn detail_of(
        &self,
        picked: Option<&ItemSummary>,
        items: &[ItemSummary],
        looks: ItemLooks<'_>,
    ) -> Detail {
        let Some(item) = picked else {
            let nothing = Self::nothing(
                self.items.is_some(),
                items.is_empty(),
                W::UiInventoryEmpty,
                W::UiInventoryPick,
            );
            return nothing.saying(self.said());
        };
        let on_bar = self.bar_cell(item);
        let sits = match (item.worn, on_bar) {
            _ if self.wants.of(item.id).is_some() => {
                self.wants.of(item.id).map_or("", Want::words).to_string()
            }
            (true, _) => say(
                W::UiInventorySitsWorn,
                &[("slot", slot_name(item.worn_in).into())],
            ),
            (false, Some(_)) => w(W::UiInventorySitsBar).to_string(),
            (false, None) => w(W::UiInventorySitsHere).to_string(),
        };
        let mut detail = Detail::of(item, looks, &sits, None, self.hands.style, true);
        if let Some(cell) = on_bar.filter(|_| !item.worn) {
            let action = crate::keys::Action::Item(cell as u8 + 1);
            detail.cap = crate::keys::cap(action, self.hands.style, self.hands.platform);
        }
        detail.saying(self.said())
    }

    /// The cell of the bar a stack is set on.
    fn bar_cell(&self, item: &ItemSummary) -> Option<usize> {
        let cells = self.bar.as_ref()?;
        cells
            .iter()
            .position(|c| item.cap > 0 && c.as_deref() == Some(item.template.as_str()))
    }

    /// The bar's cells as slots (LOOK.md 3.2): the stack set on each, dim with none
    /// carried.
    fn bar_things(&self, items: &[ItemSummary], looks: ItemLooks<'_>) -> Vec<Option<SlotThing>> {
        let mut cells: Vec<Option<String>> = self.bar.clone().unwrap_or_default();
        cells.resize(gm_core::sim::BAR_CELLS, None);
        cells
            .iter()
            .enumerate()
            .map(|(i, t)| {
                let template = t.as_deref()?;
                let carried = items
                    .iter()
                    .find(|it| it.template == template && it.cap > 0);
                let mut thing = match carried {
                    Some(it) => looks.slot(it),
                    None => {
                        let name = crate::words::item_name(template);
                        SlotThing {
                            id: -(i as i64) - 1,
                            said: name.clone(),
                            name,
                            icon: looks.icon_of(template),
                            off: true,
                            ..Default::default()
                        }
                    }
                };
                // (How many there are is not known before the hub has said what is carried.)
                let known = self.items.is_some();
                thing.count = known.then(|| carried.map_or(0, |it| it.quantity));
                thing.mark = None;
                Some(thing)
            })
            .collect()
    }

    /// The four buttons under the grid, each on or off with its reason (mockup 15): what
    /// is worn comes off whatever it is; what is not must have a place to go and fit
    /// these hands (ITEMS.md 2: the hub said so); what is worn is not for sale or for
    /// the storage, and there must be a stall to sell at.
    fn acts(&self, picked: Option<&ItemSummary>, keeps_stall: bool) -> [Act; 4] {
        let worn = picked.is_some_and(|i| i.worn);
        let wear = match worn {
            true => w(W::UiGearTakeOff),
            false => w(W::UiInventoryWear),
        };
        let mut acts = [
            (id!("bag.use"), w(W::UiInventoryUse)),
            (id!("bag.wear"), wear),
            (id!("bag.sell"), w(W::UiInventorySell)),
            (id!("bag.store"), w(W::UiInventoryToStorage)),
        ]
        .map(|(id, words)| Act {
            id,
            words,
            off: Some(w(W::UiInventoryWhyPick).to_string()),
        });
        let Some(item) = picked else { return acts };
        let name = item_name(item);
        let named = |key: W| say(key, &[("item", (&name).into())]);
        let held = self.held().map(str::to_string);
        let worn_first = worn.then(|| w(W::UiInventoryWornFirst).to_string());
        acts[USE].off = match (item.cap > 0, item.place) {
            (true, _) if self.bar_cell(item).is_none() => Some(w(W::UiInventoryUseBar).to_string()),
            (true, _) => None,
            (false, PLACE_NONE) => Some(w(W::UiInventoryUsePart).to_string()),
            (false, _) => Some(named(W::UiInventoryUseWorn)),
        };
        // (A wear waits its turn for the zone, `wants.rs`: the button is off only for the
        // thing that is on its way already.)
        let may_not = || self.may_not_want(item).map(str::to_string);
        acts[WEAR].off = if worn {
            may_not()
        } else if item.cap > 0 {
            Some(named(W::UiInventoryWearSupplies))
        } else if item.place == PLACE_NONE {
            Some(w(W::UiInventoryWearPart).to_string())
        } else {
            fit(item, self.hands.style).or_else(may_not)
        };
        acts[SELL].off = worn_first
            .clone()
            .or_else(|| (!keeps_stall).then(|| self.no_stall()))
            .or_else(|| held.clone());
        acts[STORE].off = worn_first.or(held);
        acts
    }

    /// Why nothing can be sold without a stall of one's own, and the key that opens one
    /// where these hands have it.
    fn no_stall(&self) -> String {
        let (style, platform) = (self.hands.style, self.hands.platform);
        let key = crate::keys::cap(crate::keys::Action::StallOpen, style, platform);
        if key.is_empty() {
            return w(W::UiInventorySellStall).to_string();
        }
        crate::words::caps(w(W::UiInventorySellStallKey), style, platform)
    }
}

/// What a frame of the inventory was asked to do, once its windows are drawn.
impl Bag {
    /// The inventory beside a stall's window, which stands at `stall` (the owner,
    /// 2026-12-26: "At that action, also open the characters inventory"): the same window
    /// with the same buttons, left of the stall where the frame has the room for both. What
    /// was bought is worn from it without leaving the stall. Its own button puts it away
    /// and the stall stays; the gear's window is the inventory's own page's.
    pub(super) fn beside_stall<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        hub: &dyn HubApi,
        looks: ItemLooks<'_>,
        stall: Rect,
    ) -> BagAction {
        let Some(right) = super::pack::room_beside(ui, stall).filter(|_| self.show_grid) else {
            return BagAction::None;
        };
        let items: Vec<ItemSummary> = self.items.clone().unwrap_or_default();
        let picked = items.get(self.picked).cloned();
        let things: Vec<SlotThing> = items.iter().map(|i| self.cell(i, looks)).collect();
        let pack = Pack {
            things: &things,
            items: &items,
            sel: picked.as_ref().map(|i| i.id),
            detail: self.detail_of(picked.as_ref(), &items, looks),
            quick: self.bar_things(&items, looks),
            hands: self.hands,
            acts: self.acts(picked.as_ref(), false),
        };
        let (_, events) = pack.frame_at(ui, self.coin, right);
        match self.after_panels(ui, hub, &items, events, GearEvents::default()) {
            BagAction::Close | BagAction::Gear => BagAction::None,
            action => action,
        }
    }

    fn after_panels<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        hub: &dyn HubApi,
        items: &[ItemSummary],
        events: PackEvents,
        gear: GearEvents,
    ) -> BagAction {
        // (An empty or unknown list leaves the pick as it was: the first thing is picked
        // when the list arrives, as a list's first row was.)
        let before = self.picked;
        if self.show_grid && !items.is_empty() {
            self.picked = events
                .sel
                .and_then(|id| items.iter().position(|i| i.id == id))
                .unwrap_or(NONE);
        }
        // What was said was said of the thing picked then.
        if self.picked != before {
            self.notice.clear();
        }
        let picked = items.get(self.picked).cloned();
        let worn = picked.as_ref().is_some_and(|i| i.worn);
        self.set_bar(items, &events);
        // The window's own button: it goes; whoever holds the inventory keeps it, unseen,
        // while my character's window shows what is worn.
        if events.closed {
            self.show_grid = false;
            return BagAction::Close;
        }
        if gear.want_inventory {
            self.show_grid = !self.show_grid;
        }
        if events.gear {
            return BagAction::Gear;
        }
        let [used, mut change, sell, store] = events.pressed;
        // Enter on the picked thing is its lead action (mockup 15): a stack is used, a
        // thing that can be worn is worn. (The buttons were on: the page said so.)
        let mut used = used;
        if events.entered
            && let Some(item) = &picked
        {
            let acts = self.acts(Some(item), false);
            used |= item.cap > 0 && acts[USE].off.is_none();
            change |= item.cap == 0 && !worn && acts[WEAR].off.is_none();
        }
        if used && let Some(cell) = picked.as_ref().and_then(|i| self.bar_cell(i)) {
            let look = self.now + USED_LOOK;
            self.look_again.get_or_insert(look);
            self.last_look = Some(look);
            self.notice.clear();
            return BagAction::Use { cell };
        }
        if sell && let Some(item) = &picked {
            self.page = Page::Price;
            self.selling = Some(item.id);
            self.price = Default::default();
            self.notice.clear();
            ui.focus(&id!("price.gold"));
        }
        if store && let Some(item) = &picked {
            let op = PlayerEcon::StorageDeposit { item: item.id };
            self.ask(hub, Ask::Change(w(W::UiStorageStored)), op);
            self.notice.clear();
        }
        if events.storage {
            self.page = Page::Storage;
            self.notice.clear();
            self.read(hub, List::Storage);
        }
        // A wear or a take-off, by a button or by a drop, takes its turn for the zone
        // (`wants.rs`); so does the bar for the hub.
        if change && let Some(item) = &picked {
            let want = match worn {
                true => Want::TakeOff { item: item.id },
                false => Want::Wear {
                    item: item.id,
                    place: None,
                },
            };
            self.want(want, items);
        }
        // The gear's own Take off names the thing (the place picked there).
        if let Some(item) = gear.take_off {
            self.want(Want::TakeOff { item }, items);
        }
        self.dropped(items, &events, &gear);
        // Another page: what is not sent yet is not wanted any more. (A stall has the
        // inventory beside it: `beside_stall`.)
        if !matches!(self.page, Page::Inventory | Page::Stall) {
            self.drop_unsent();
            return BagAction::None;
        }
        self.send_bar(hub);
        self.send_next(items).unwrap_or(BagAction::None)
    }

    /// The bar set by a drag (LOOK.md 3.2, ITEMS.md 4): a stack dragged from the grid onto
    /// a cell sets it, a cell dragged into the grid empties it, a cell dragged onto
    /// another swaps them.
    fn set_bar(&mut self, items: &[ItemSummary], events: &PackEvents) {
        let mut arranged: Vec<Option<String>> = self.bar.clone().unwrap_or_default();
        arranged.resize(gm_core::sim::BAR_CELLS, None);
        // The cell a thing was dragged out of: the one its kind sits on; a stack that ran
        // out is known by its cell's own number (`bar_things`).
        let cell_of = |from: &str, id: i64| -> Option<usize> {
            if from != BAR {
                return None;
            }
            let carried = items.iter().find(|it| it.id == id);
            match carried {
                Some(it) => self.bar_cell(it),
                None => usize::try_from(-id - 1).ok(),
            }
            .filter(|k| *k < gm_core::sim::BAR_CELLS)
        };
        let from_grid = |from: &str| from == "items";
        let mut changed = false;
        for (i, dropped) in events.dropped_on_bar.iter().enumerate() {
            let Some((from, id)) = dropped else { continue };
            if from_grid(from) {
                if let Some(it) = items.iter().find(|it| it.id == *id && it.cap > 0) {
                    // A kind sits on one cell: dragged onto another it moves there.
                    for cell in arranged.iter_mut() {
                        if cell.as_deref() == Some(it.template.as_str()) {
                            *cell = None;
                        }
                    }
                    arranged[i] = Some(it.template.clone());
                    changed = true;
                }
            } else if let Some(k) = cell_of(from, *id)
                && k != i
            {
                arranged.swap(i, k);
                changed = true;
            }
        }
        if let Some((from, id)) = &events.dropped_in_grid
            && let Some(k) = cell_of(from, *id)
        {
            arranged[k] = None;
            changed = true;
        }
        // Shown at once; the hub is told when it would take it (`send_bar`), and of the
        // last arrangement only.
        if changed {
            self.bar = Some(arranged.clone());
            self.bar_wanted = Some(arranged);
            self.notice.clear();
        }
    }

    /// Drops do what the buttons do, through the same line: an unworn thing onto its
    /// place wears it; a worn thing dragged into the grid comes off. A thing dropped on a
    /// slot must be for that slot (a cuirass on the weapon slot is nothing; the zone
    /// would refuse it, and the screen does not ask). The left hand takes what goes
    /// there by nature (a shield) and what may go there beside the right hand's (a
    /// one-handed weapon, `off`).
    fn dropped(&mut self, items: &[ItemSummary], events: &PackEvents, gear: &GearEvents) {
        let for_place = |i: &ItemSummary, code: u8| i.place == code || (code == PLACE_OFF && i.off);
        for (code, dropped) in &gear.dropped_on {
            let Some((from, id)) = dropped else { continue };
            if from != "items" {
                continue;
            }
            let Some(i) = items.iter().find(|i| i.id == *id) else {
                continue;
            };
            // A weapon dropped on a hand that is not for it says why (EQUIPMENT.md 2): a
            // drop that is silently nothing reads as "can't equip".
            if !i.fits {
                if let Some(why) = fit(i, self.hands.style) {
                    self.picked = items
                        .iter()
                        .position(|x| x.id == i.id)
                        .unwrap_or(self.picked);
                    self.say(why, true);
                }
            } else if !i.worn && for_place(i, *code) {
                let place = Some(*code).filter(|code| *code != i.place);
                self.want(Want::Wear { item: i.id, place }, items);
            }
        }
        let taken_off = events
            .dropped_in_grid
            .as_ref()
            .filter(|(from, _)| PLACE_NAMES.contains(&from.as_str()))
            .and_then(|(_, id)| items.iter().find(|i| i.id == *id))
            .filter(|i| i.worn);
        if let Some(item) = taken_off {
            self.want(Want::TakeOff { item: item.id }, items);
        }
    }
}
