use super::*;

impl Bag {
    /// The inventory (LOOK.md 4, EQUIPMENT.md 4): two panels side by side, each shown or
    /// hidden on its own. The **equipment**: the body in the open with its places at its
    /// sides, what is worn in words, **Take off**, **Bag**, **Close**. The **bag**: the
    /// purse, the 24 slots as a grid, the item bar, the picked thing in full, and the
    /// buttons. A drag from the bag onto a place wears; a worn thing dragged into the
    /// grid comes off; the buttons do the same (ITEMS.md 6 and LOOK.md 1.3). A wearable
    /// thing dragged out of the bag while the equipment is hidden opens it beside the bag.
    pub(super) fn inventory_page<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        hub: &dyn HubApi,
        keeps_stall: bool,
        looks: ItemLooks<'_>,
        wearer: Wearer<'_>,
    ) -> BagAction {
        let s = ui.scale;
        let gap = 5.0 * s;
        let line = ui.line();
        let h = ui.button_height();
        let side = ui.slot_side();
        let cols = 6usize;
        let grid_h = 4.0 * side + 3.0 * 2.0 * s;
        let bar_h = side + line;
        let items: Vec<ItemSummary> = self.items.clone().unwrap_or_default();
        let worn_list = self.items.clone();
        let tip = |t: &SlotThing| {
            items
                .iter()
                .find(|i| i.id == t.id)
                .map(|i| tooltip_lines(i, worn_list.as_deref()))
                .unwrap_or_default()
        };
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
        if !self.shows() {
            return BagAction::Close;
        }
        // Where the panels stand: side by side in the middle of the frame (the
        // equipment, the stats, the bag), or the ones shown there.
        let (fw, fh) = ui.size();
        let bag_w = BAG_UNITS * s;
        let equip_w = EQUIP_UNITS * s;
        let stats_w = STATS_UNITS * s;
        let between = 10.0 * s;
        // Three panels that do not fit across the frame: the sheet wins and the bag's
        // grid is set aside (EQUIPMENT.md 4.6); `I` brings it back.
        if self.show_stats
            && self.show_grid
            && self.show_equip
            && equip_w + stats_w + bag_w + 2.0 * between > fw
        {
            self.show_grid = false;
        }
        let bag_inner =
            line + gap + grid_h + gap + bar_h + gap + 3.0 * line + gap + 2.0 * line + gap + h;
        let bag_h = ui.panel_height(bag_inner, true);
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
        let widths = [
            (self.show_equip, equip_w),
            (self.show_stats, stats_w),
            (self.show_grid, bag_w),
        ];
        let across = |widths: &[(bool, f32)]| {
            let shown: Vec<f32> = widths
                .iter()
                .filter(|(on, _)| *on)
                .map(|(_, w)| *w)
                .collect();
            shown.iter().sum::<f32>() + between * (shown.len() as f32 - 1.0)
        };
        let total = across(&widths);
        let x0 = ((fw - total) * 0.5).round();
        let equip_rect = Rect::new(x0, ((fh - equip_h) * 0.5).round(), equip_w, equip_h);
        let stats_x = if self.show_equip {
            x0 + equip_w + between
        } else {
            x0
        };
        let bag_x = if self.show_stats {
            stats_x + stats_w + between
        } else {
            stats_x
        };
        let bag_rect = Rect::new(bag_x, ((fh - bag_h) * 0.5).round(), bag_w, bag_h);
        let may_change = self.ready() && self.wearing.free(self.now);
        let picked = items.get(self.picked).cloned();
        let worn = picked.as_ref().is_some_and(|i| i.worn);

        // The equipment (EQUIPMENT.md 4.1 and 10.8): the body's places down the left in
        // the order of the body (head, chest, legs), the hands and the accessory down the
        // right (right hand, left hand, accessory), every other row so that the three
        // span the body. The body stands between them in the open, turned by a drag.
        const LEFT: [u8; 3] = [PLACE_HEAD, PLACE_ARMOUR, PLACE_LEGS];
        const RIGHT: [u8; 3] = [PLACE_WEAPON, PLACE_OFF, PLACE_ACCESSORY];
        let worn_in = |code: u8| items.iter().find(|i| i.worn && i.worn_in == code);
        let mut dropped_on: Vec<(u8, Option<(String, i64)>)> = Vec::new();
        let (mut take_off, mut want_bag, mut close_equip) = (false, false, false);
        let weapon = worn_in(PLACE_WEAPON);
        if self.show_equip {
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
                    dropped_on.push((
                        code,
                        ui.drop_slot(
                            id!("bag.place").of(place_name(code)),
                            r,
                            place_name(code),
                            thing.as_ref(),
                            &tip,
                        ),
                    ));
                    if ghost {
                        ui.small(r.x + r.w, r.y + r.h + 2.0 * s, ui::FAINT, "both hands");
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

        // The stats (EQUIPMENT.md 4.6): the character sheet's rows, name on the left
        // and value on the right, as many as the panel holds, and Close.
        let mut close_stats = false;
        if self.show_stats {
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

        // The bag (ITEMS.md 6.1, LOOK.md 4).
        let mut dropped_in_grid = None;
        let (mut change, mut sell, mut store, mut storage, mut want_equip, mut close_bag) =
            (false, false, false, false, false, false);
        if self.show_grid {
            let inner = ui.panel(bag_rect, "inventory");
            let mut col = Column::new(inner, gap);
            Self::purse(ui, col.take(line), "coin", self.coin);
            let things: Vec<SlotThing> = items.iter().map(|i| looks.thing(i)).collect();
            let area = col.take(grid_h);
            let grid_w = cols as f32 * side + (cols - 1) as f32 * 2.0 * s;
            let grid = Rect::new(area.x, area.y, grid_w, area.h);
            let mut sel = items.get(self.picked).map(|i| i.id);
            ui.grid(
                id!("bag.items"),
                grid,
                "items",
                cols,
                INVENTORY_SLOTS,
                &things,
                &mut sel,
                0.0,
                &tip,
            );
            // (An empty or unknown list leaves the pick as it was: the first thing is
            // picked when the list arrives, as a list's first row was.)
            if !items.is_empty() {
                self.picked = sel
                    .and_then(|id| items.iter().position(|i| i.id == id))
                    .unwrap_or(NONE);
            }
            dropped_in_grid = ui.dropped("items");
            // The item bar (LOOK.md 3.2, ITEMS.md 4): its four cells as slots under the
            // grid, each with the stack set on it (dim with none carried) and its key
            // beneath; a stack dragged from the grid onto one sets it, a cell dragged
            // into the grid empties it, a cell dragged onto another swaps them.
            let bar_area = col.take(bar_h);
            let mut cells: Vec<Option<String>> = self.bar.clone().unwrap_or_default();
            cells.resize(gm_core::sim::BAR_CELLS, None);
            ui.small(
                bar_area.x + 14.0 * s,
                bar_area.y + 2.0 * s,
                ui::FAINT,
                "bar",
            );
            let mut dropped_on_bar: Vec<Option<(String, i64)>> = Vec::new();
            let bar_things: Vec<Option<SlotThing>> = cells
                .iter()
                .enumerate()
                .map(|(i, t)| {
                    let template = t.as_deref()?;
                    let carried = items
                        .iter()
                        .find(|it| it.template == template && it.cap > 0);
                    let mut thing = match carried {
                        Some(it) => looks.thing(it),
                        None => SlotThing {
                            id: -(i as i64) - 1,
                            name: template.to_string(),
                            said: template.to_string(),
                            off: true,
                            ..Default::default()
                        },
                    };
                    thing.count = Some(carried.map_or(0, |it| it.quantity));
                    thing.mark = None;
                    Some(thing)
                })
                .collect();
            for (i, key) in crate::app::BAR_KEYS.iter().enumerate() {
                let r = Rect::new(
                    bar_area.x + 22.0 * s + i as f32 * (side + gap),
                    bar_area.y,
                    side,
                    side,
                );
                let name = format!("bar {key}");
                dropped_on_bar.push(ui.drop_slot(
                    id!("bag.quick").of(&name),
                    r,
                    &name,
                    bar_things[i].as_ref(),
                    &tip,
                ));
                ui.small(r.x + r.w, r.y + r.h + 2.0 * s, ui::FAINT, key);
            }
            let mut arranged = cells.clone();
            let mut changed = false;
            for (i, dropped) in dropped_on_bar.iter().enumerate() {
                let Some((from, id)) = dropped else { continue };
                if from == "items" {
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
                } else if let Some(k) = crate::app::BAR_KEYS
                    .iter()
                    .position(|key| *from == format!("bar {key}"))
                    && k != i
                {
                    arranged.swap(i, k);
                    changed = true;
                }
            }
            if let Some((from, _)) = &dropped_in_grid
                && let Some(k) = crate::app::BAR_KEYS
                    .iter()
                    .position(|key| *from == format!("bar {key}"))
            {
                arranged[k] = None;
                changed = true;
            }
            if changed && self.ready() {
                self.bar = Some(arranged.clone());
                self.ask(
                    hub,
                    Ask::Change("the bar is set"),
                    PlayerEcon::SetBar { cells: arranged },
                );
                self.notice.clear();
            }
            let nothing =
                Self::nothing(self.items.is_some(), items.is_empty(), "nothing is carried");
            Self::detail(
                ui,
                col.take(3.0 * line),
                picked.as_ref(),
                self.items.as_deref(),
                nothing,
            );
            self.notice_lines(ui, col.take(2.0 * line));
            // What is worn comes off whatever it is; what is not must have a place to go
            // and fit this build's hands (ITEMS.md 2: the hub said so, and its words are
            // in the item's lines above).
            let wearable = picked
                .as_ref()
                .is_some_and(|i| i.worn || (i.place != PLACE_NONE && i.fits));
            let wear = if worn { "Take off" } else { "Wear" };
            let row = ui.buttons(
                col.take(h),
                &[wear, "Sell", "Store", "Storage", "Equipment", "Close"],
            );
            change = ui.button_if(id!("bag.wear"), row[0], wear, may_change && wearable);
            // What is worn is not for sale, and there must be a stall to sell at.
            let loose = picked.is_some() && !worn;
            sell = ui.button_if(
                id!("bag.sell"),
                row[1],
                "Sell",
                self.ready() && loose && keeps_stall,
            );
            store = ui.button_if(id!("bag.store"), row[2], "Store", self.ready() && loose);
            storage = ui.button(id!("bag.storage"), row[3], "Storage");
            want_equip = ui.button(id!("bag.equipment"), row[4], "Equipment");
            close_bag = ui.button(id!("bag.close"), row[5], "Close");
        }

        // Escape closes the screen whole, as it does every screen (EQUIPMENT.md 4.3; a
        // script's Escape must mean one thing); each panel's Close closes it alone, and
        // the last one closes the screen.
        if ui.key(Key::Escape) {
            return BagAction::Close;
        }
        if close_equip {
            self.show_equip = false;
        }
        if close_bag {
            self.show_grid = false;
        }
        if close_stats {
            self.show_stats = false;
        }
        if want_bag {
            self.show_grid = true;
        }
        if want_equip {
            self.show_equip = true;
        }
        if !self.shows() {
            return BagAction::Close;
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
            self.ask(hub, Ask::Change("it is in the storage"), op);
            self.notice.clear();
        }
        if storage {
            self.page = Page::Storage;
            self.notice.clear();
            self.read(hub, List::Storage);
        }
        // Drops do what the buttons do, through the same gate: an unworn thing onto its
        // place wears it; a worn thing dragged into the grid comes off.
        // A thing dropped on a slot must be for that slot (a cuirass on the weapon slot is
        // nothing; the zone would refuse it, and the screen does not ask).
        // The left hand takes what goes there by nature (a shield) and what may go there
        // beside the right hand's (a one-handed weapon, `off`).
        let for_place = |i: &ItemSummary, code: u8| i.place == code || (code == PLACE_OFF && i.off);
        let mut dropped_to_wear: Option<(ItemSummary, u8)> = None;
        let mut refused: Option<String> = None;
        for (code, dropped) in &dropped_on {
            let Some((from, id)) = dropped else { continue };
            if from != "items" {
                continue;
            }
            let Some(i) = items.iter().find(|i| i.id == *id) else {
                continue;
            };
            // A weapon dropped on a hand that is not for it says why, in the hub's words
            // (EQUIPMENT.md 2): a drop that is silently nothing reads as "can't equip".
            if !i.fits {
                refused = i.does.last().cloned();
            } else if !i.worn && for_place(i, *code) && dropped_to_wear.is_none() {
                dropped_to_wear = Some((i.clone(), *code));
            }
        }
        if let Some(why) = refused {
            self.say(why, true);
        }
        let dropped_to_take_off = dropped_in_grid
            .filter(|(from, _)| PLACE_NAMES.contains(&from.as_str()))
            .map(|(_, id)| id)
            .and_then(|id| items.iter().find(|i| i.id == id))
            .filter(|i| i.worn)
            .cloned();
        if may_change && let Some((item, place)) = dropped_to_wear {
            self.wearing.begin(item.id, self.now);
            self.notice.clear();
            return if place == item.place {
                BagAction::Wear { item: item.id }
            } else {
                BagAction::WearIn {
                    item: item.id,
                    place,
                }
            };
        }
        if may_change && let Some(item) = dropped_to_take_off {
            self.wearing.begin(item.id, self.now);
            self.notice.clear();
            return BagAction::TakeOff { item: item.id };
        }
        match (change || take_off, picked) {
            (true, Some(item)) => {
                self.wearing.begin(item.id, self.now);
                self.notice.clear();
                if worn {
                    BagAction::TakeOff { item: item.id }
                } else {
                    BagAction::Wear { item: item.id }
                }
            }
            _ => BagAction::None,
        }
    }
}
