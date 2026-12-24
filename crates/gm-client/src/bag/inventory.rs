use super::pack::{Act, BAR, DOCK, Detail, PACK_W, Pack, PackEvents, SELL, STORE, USE, WEAR};
use super::*;

/// How long after a stack was used the inventory is asked for again: the use takes its
/// time in the zone (MODES.md 11.3) and the hub hears of it after.
const USED_LOOK: Duration = Duration::from_millis(2500);

/// Where the two panels the character's window is to take stand, and their measures
/// (EQUIPMENT.md 4): as they were, left of the inventory's window.
struct OldPanels {
    equip: Rect,
    stats_x: f32,
    stats_w: f32,
    egap: f32,
    body_h: f32,
    /// The taller of the equipment's panel and the inventory's window: the stats' limit.
    tallest: f32,
}

/// What the equipment's panel was asked to do.
struct EquipEvents {
    dropped_on: Vec<(u8, Option<(String, i64)>)>,
    take_off: bool,
    want_bag: bool,
    close: bool,
}

impl Bag {
    /// The inventory (ITEMS.md 6.1): its own window docked to the right edge (`pack.rs`),
    /// and left of it, each shown or hidden on its own, the two panels that wait for the
    /// character's window: the **equipment** (the body with its places at its sides) and
    /// the **stats**. A drag from the grid onto a place wears; a worn thing dragged into
    /// the grid comes off; the buttons do the same (LOOK.md 1.3). A wearable thing dragged
    /// out of the grid while the equipment is hidden opens it.
    pub(super) fn inventory_page<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        hub: &dyn HubApi,
        keeps_stall: bool,
        looks: ItemLooks<'_>,
        wearer: Wearer<'_>,
    ) -> BagAction {
        let s = ui.scale;
        let items: Vec<ItemSummary> = self.items.clone().unwrap_or_default();
        // A wearable thing on its way out of the bag opens the equipment (EQUIPMENT.md
        // 4.1): whoever never pressed its key finds the places by picking a sword up.
        if !self.show_equip
            && let Some(("items", id)) = ui.dragging()
            && items
                .iter()
                .any(|i| i.id == id && i.place != PLACE_NONE && !i.worn)
        {
            self.show_equip = true;
        }
        // Escape closes the screen whole, as it does every screen (EQUIPMENT.md 4.3; a
        // script's Escape must mean one thing); each window's own button closes it
        // alone, and the last one closes the screen.
        if !self.shows() || ui.key(Key::Escape) {
            return BagAction::Close;
        }
        // The panels that do not fit beside the inventory's window set it aside
        // (EQUIPMENT.md 4.6); its key brings it back.
        let (fw, _) = ui.size();
        let between = 10.0 * s;
        let old_w = self.old_width(s, between);
        if self.show_grid && old_w > 0.0 && old_w + between + (PACK_W + DOCK) * s > fw {
            self.show_grid = false;
        }
        let picked = items.get(self.picked).cloned();
        let style = self.hands.style;
        let tips = |t: &SlotThing| {
            items
                .iter()
                .find(|i| i.id == t.id)
                .map(|i| goods::tip_for(i, Some(&items), style))
                .unwrap_or_default()
        };
        let mut pack_rect = None;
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
            pack_rect = Some(rect);
            events = said;
        }
        let old = self.old_panels(ui, pack_rect, old_w, between);
        let may_take_off = picked
            .as_ref()
            .is_some_and(|i| i.worn && self.may_not_want(i).is_none());
        let equip = match self.show_equip {
            true => self.equip_panel(ui, &old, &items, looks, wearer, &tips, may_take_off),
            false => EquipEvents {
                dropped_on: Vec::new(),
                take_off: false,
                want_bag: false,
                close: false,
            },
        };
        let close_stats = self.show_stats && Self::stats_panel(ui, &old, wearer);
        self.after_panels(ui, hub, &items, events, equip, close_stats)
    }

    /// The width the equipment and the stats take, side by side: nothing when neither
    /// is shown.
    fn old_width(&self, s: f32, between: f32) -> f32 {
        match (self.show_equip, self.show_stats) {
            (true, true) => (EQUIP_UNITS + STATS_UNITS) * s + between,
            (true, false) => EQUIP_UNITS * s,
            (false, true) => STATS_UNITS * s,
            (false, false) => 0.0,
        }
    }

    /// Where the equipment and the stats stand: in the middle of what the inventory's
    /// window leaves of the frame, or of the frame.
    fn old_panels<C: Canvas>(
        &self,
        ui: &Ui<'_, C>,
        pack: Option<Rect>,
        old_w: f32,
        between: f32,
    ) -> OldPanels {
        let s = ui.scale;
        let line = ui.line();
        let h = ui.button_height();
        let side = ui.slot_side();
        let (fw, fh) = ui.size();
        // The equipment's rows sit closer than the bag's, and its slots two dots apart
        // like a grid's cells: six of them with the ribbon, the words, the notice and
        // the buttons fit under `PANEL_HIGH` that way.
        let egap = 3.0 * s;
        let slot_gap = 2.0 * s;
        let body_h = EQUIP_ROWS * side + (EQUIP_ROWS - 1.0) * slot_gap;
        let mut equip_inner = line + egap + body_h + egap + 3.0 * line + egap + h;
        if !self.show_grid {
            equip_inner += 2.0 * line + egap;
        }
        let equip_h = ui.panel_height(equip_inner, true);
        let room = pack.map_or(fw, |r| r.x - between);
        let x0 = ((room - old_w) * 0.5).round().max(0.0);
        let stats_x = match self.show_equip {
            true => x0 + EQUIP_UNITS * s + between,
            false => x0,
        };
        OldPanels {
            equip: Rect::new(x0, ((fh - equip_h) * 0.5).round(), EQUIP_UNITS * s, equip_h),
            stats_x,
            stats_w: STATS_UNITS * s,
            egap,
            body_h,
            tallest: equip_h.max(pack.map_or(0.0, |r| r.h)),
        }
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
                thing.count = Some(carried.map_or(0, |it| it.quantity));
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
            .or_else(|| (!keeps_stall).then(|| w(W::UiInventorySellStall).to_string()))
            .or_else(|| held.clone());
        acts[STORE].off = worn_first.or(held);
        acts
    }

    /// The equipment's panel as it was (EQUIPMENT.md 4.1 and 10.8), for the character's
    /// window to take: the body's places down the left in the order of the body (head,
    /// chest, legs), the hands and the accessory down the right (right hand, left hand,
    /// accessory), every other row so that the three span the body. The body stands
    /// between them in the open, turned by a drag.
    #[allow(clippy::too_many_arguments)]
    fn equip_panel<C: Canvas>(
        &self,
        ui: &mut Ui<'_, C>,
        old: &OldPanels,
        items: &[ItemSummary],
        looks: ItemLooks<'_>,
        wearer: Wearer<'_>,
        tip: &dyn Fn(&SlotThing) -> ui::TipLines,
        may_take_off: bool,
    ) -> EquipEvents {
        let s = ui.scale;
        let line = ui.line();
        let h = ui.button_height();
        let side = ui.slot_side();
        let slot_gap = 2.0 * s;
        let (equip_rect, egap, body_h) = (old.equip, old.egap, old.body_h);
        let (may_change, worn) = (may_take_off, true);
        const LEFT: [u8; 3] = [PLACE_HEAD, PLACE_ARMOUR, PLACE_LEGS];
        const RIGHT: [u8; 3] = [PLACE_WEAPON, PLACE_OFF, PLACE_ACCESSORY];
        let worn_in = |code: u8| items.iter().find(|i| i.worn && i.worn_in == code);
        let mut dropped_on: Vec<(u8, Option<(String, i64)>)> = Vec::new();
        let (take_off, want_bag, close_equip);
        let weapon = worn_in(PLACE_WEAPON);
        {
            let title = if wearer.name.is_empty() {
                "equipment"
            } else {
                wearer.name
            };
            let inner = ui.panel(equip_rect, title);
            let mut col = Column::new(inner, egap);
            // The class line, or the class alone where the line does not fit.
            let r = col.take(line);
            let said = if ui.text_width(wearer.ribbon) <= r.w {
                wearer.ribbon
            } else {
                wearer.class
            };
            ui.label(r.x, r.y, r.w, ui::FAINT, said);
            let area = col.take(body_h);
            let well = Rect::new(
                area.x + side + egap,
                area.y,
                (area.w - 2.0 * (side + egap)).max(0.0),
                area.h,
            );
            if well.w >= 20.0 * s {
                ui.paperdoll_open(well);
            }
            let at = |column: f32, row: usize| {
                Rect::new(column, area.y + row as f32 * (side + slot_gap), side, side)
            };
            // Under a two-hander the left hand shows it ghosted (EQUIPMENT.md 3): dim,
            // with `both hands` beneath. Dragged into the grid it comes off like any
            // worn thing, and a thing dropped there takes it off at the hub.
            let two = weapon.is_some_and(|i| i.both_hands);
            let right = area.x + area.w - side;
            for (x, codes) in [(area.x, LEFT), (right, RIGHT)] {
                for (row, code) in codes.into_iter().enumerate() {
                    let r = at(x, row * 2);
                    let ghost = code == PLACE_OFF && two && worn_in(PLACE_OFF).is_none();
                    let thing = match (worn_in(code), ghost) {
                        (Some(i), _) => Some(looks.thing(i)),
                        (None, true) => weapon.map(|i| {
                            let mut t = looks.thing(i);
                            t.off = true;
                            t.mark = None;
                            t
                        }),
                        (None, false) => None,
                    };
                    // (2026-12-24) What is on its way into this place is shown in it
                    // before the zone has answered, and said to be on its way; so is
                    // what is on its way out of it.
                    let coming = self.wanted_in(code, items);
                    let going = worn_in(code).and_then(|i| self.wants.of(i.id));
                    let thing = coming.map(|i| looks.thing(i)).or(thing);
                    let on_its_way = coming.and_then(|i| self.wants.of(i.id)).or(going);
                    dropped_on.push((
                        code,
                        ui.drop_slot(
                            Id::of("bag.place", place_name(code)),
                            r,
                            place_name(code),
                            thing.as_ref(),
                            &tip,
                        ),
                    ));
                    if ghost {
                        ui.small(r.x + r.w, r.y + r.h + 2.0 * s, ui::FAINT, "both hands");
                    }
                    if let Some(want) = on_its_way {
                        ui.small(r.x + r.w, r.y + r.h + 2.0 * s, ui::FAINT, want.words());
                    }
                }
            }
            // What is worn, in the hub's words (ITEMS.md 6): the hands a line each, the
            // rest of the body and the accessory by name on the third.
            let said = col.take(3.0 * line);
            let words = |i: Option<&ItemSummary>| match i {
                Some(i) => format!("{}  {}", name(i), headline(i)),
                None => "nothing".to_string(),
            };
            let rest: Vec<String> = LEFT
                .iter()
                .chain(RIGHT[2..].iter())
                .filter_map(|code| worn_in(*code))
                .map(name)
                .collect();
            let rest = if rest.is_empty() {
                "nothing".to_string()
            } else {
                rest.join(", ")
            };
            for (row, text) in [
                format!("right hand: {}", words(weapon)),
                format!("left hand: {}", words(worn_in(PLACE_OFF))),
                format!("body: {rest}"),
            ]
            .iter()
            .enumerate()
            {
                ui.label(said.x, said.y + row as f32 * line, said.w, ui::TEXT, text);
            }
            if !self.show_grid {
                self.notice_lines(ui, col.take(2.0 * line));
            }
            let row = ui.buttons(col.take(h), &["Take off", "Bag", "Close"]);
            take_off = ui.button_if(id!("bag.take_off"), row[0], "Take off", may_change && worn);
            want_bag = ui.button(id!("bag.bag"), row[1], "Bag");
            close_equip = ui.button(id!("bag.equip.close"), row[2], "Close");
        }
        EquipEvents {
            dropped_on,
            take_off,
            want_bag,
            close: close_equip,
        }
    }

    /// The stats (EQUIPMENT.md 4.6), as they were, for the character's window to take:
    /// the character sheet's rows, name on the left and value on the right, as many as
    /// the panel holds, and Close. Returns whether it was closed.
    fn stats_panel<C: Canvas>(ui: &mut Ui<'_, C>, old: &OldPanels, wearer: Wearer<'_>) -> bool {
        let line = ui.line();
        let h = ui.button_height();
        let (_, fh) = ui.size();
        let (stats_x, stats_w, egap) = (old.stats_x, old.stats_w, old.egap);
        let (equip_h, bag_h) = (old.tallest, old.tallest);
        let close_stats;
        {
            let rows_h = (wearer.stats.len() as f32 * (line + egap)).max(line);
            let want = ui
                .panel_height(rows_h + egap + h, true)
                .min(equip_h.max(bag_h));
            let rect = Rect::new(stats_x, ((fh - want) * 0.5).round(), stats_w, want);
            let inner = ui.panel(rect, "stats");
            let mut y = inner.y;
            let bottom = inner.y + inner.h - h - egap;
            for (name, value) in wearer.stats {
                if y + line > bottom {
                    break;
                }
                ui.label(inner.x, y, inner.w * 0.5, ui::FAINT, name);
                let vw = ui.text_width(value);
                ui.label(
                    (inner.x + inner.w - vw).max(inner.x + inner.w * 0.4),
                    y,
                    inner.w * 0.6,
                    ui::TEXT,
                    value,
                );
                y += line + egap;
            }
            let row = Rect::new(inner.x, inner.y + inner.h - h, inner.w, h);
            let buttons = ui.buttons(row, &["Close"]);
            close_stats = ui.button(id!("bag.sheet.close"), buttons[0], "Close");
        }
        close_stats
    }
}

/// What a frame of the inventory was asked to do, once its windows are drawn.
impl Bag {
    fn after_panels<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        hub: &dyn HubApi,
        items: &[ItemSummary],
        events: PackEvents,
        equip: EquipEvents,
        close_stats: bool,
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
        if equip.close {
            self.show_equip = false;
        }
        if events.closed {
            self.show_grid = false;
        }
        if close_stats {
            self.show_stats = false;
        }
        if equip.want_bag {
            self.show_grid = true;
        }
        if events.gear {
            self.show_equip = !self.show_equip;
        }
        if !self.shows() {
            return BagAction::Close;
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
            self.look_again = Some(self.now + USED_LOOK);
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
        if (change || equip.take_off)
            && let Some(item) = &picked
        {
            let want = match worn {
                true => Want::TakeOff { item: item.id },
                false => Want::Wear {
                    item: item.id,
                    place: None,
                },
            };
            self.want(want, items);
        }
        self.dropped(items, &events, &equip);
        // Another page: what is not sent yet is not wanted any more.
        if self.page != Page::Inventory {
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
    fn dropped(&mut self, items: &[ItemSummary], events: &PackEvents, equip: &EquipEvents) {
        let for_place = |i: &ItemSummary, code: u8| i.place == code || (code == PLACE_OFF && i.off);
        for (code, dropped) in &equip.dropped_on {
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
