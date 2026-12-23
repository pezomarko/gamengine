use super::*;

impl People {
    pub(super) fn trade_page<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        hub: &dyn HubApi,
        looks: crate::bag::ItemLooks<'_>,
    ) -> PeopleAction {
        let now = self.now;
        let busy = self.busy();
        let Some(t) = &mut self.trade else {
            return PeopleAction::Close;
        };
        // Seen by asking (PARTY.md 6): once a second while the window is up.
        let polling = self.asks.iter().any(|(what, _)| *what == What::View);
        let due = t
            .asked_at
            .is_none_or(|at| now.saturating_duration_since(at) >= POLL);
        let (id, over) = (t.id, t.over);
        if over.is_none() && !polling && due {
            t.asked_at = Some(now);
            self.ask(hub, What::View, PlayerEcon::TradeView { trade: id });
        }
        let Some(t) = &mut self.trade else {
            return PeopleAction::Close;
        };

        let s = ui.scale;
        let gap = 5.0 * s;
        let line = ui.line();
        let h = ui.button_height();
        let side = ui.slot_side();
        // The two offers one above the other as grids of six (LOOK.md 4), each with its
        // coin on its header line; under them what is carried, to offer from, two rows of
        // six; a drag from the carried into the offer offers, and back takes back.
        let cols = 6usize;
        let offer_h = side;
        let carried_h = 2.0 * side + 2.0 * s;
        let inner = line
            + gap
            + offer_h
            + gap
            + line
            + gap
            + offer_h
            + gap
            + carried_h
            + gap
            + ui.field_height()
            + gap
            + 2.0 * line
            + gap
            + h;
        let panel = Rect::centred(ui.size(), PANEL_UNITS * s, ui.panel_height(inner, true));
        let title = format!("trade with {}", t.with);
        let inner = ui.panel(panel, &title);
        let mut col = Column::new(inner, gap);

        let (mine, theirs) = match &t.shown {
            Some(shown) => (shown.mine.clone(), shown.theirs.clone()),
            None => (nothing_offered(), nothing_offered()),
        };
        // A header says whose offer it is, its coin (with its mark), and whether they have
        // accepted it as it stands.
        let header = |ui: &mut Ui<'_, C>, r: Rect, whose: &str, coin_said: &str, accepted: bool| {
            let gap = 8.0 * ui.scale;
            let acc_w = if accepted {
                ui.text_width("accepted") + gap
            } else {
                0.0
            };
            let coin_w = ui.text_width(coin_said);
            let whose_w = (r.w - coin_w - acc_w - gap).max(0.0);
            // A name too long for the room beside the coin is shortened on purpose (a
            // cut would be a clip): `Abcdefghijklmn.. gives`.
            let mut shown = whose.to_string();
            while ui.text_width(&shown) > whose_w && shown.len() > 8 {
                let (head, tail) = shown.split_once(' ').unwrap_or((&shown, ""));
                let head = head.trim_end_matches('.');
                let mut chars: Vec<char> = head.chars().collect();
                if chars.len() <= 3 {
                    break;
                }
                chars.truncate(chars.len() - 1);
                let head: String = chars.into_iter().collect();
                shown = format!("{head}.. {tail}");
            }
            ui.label(r.x, r.y, whose_w, ui::FAINT, &shown);
            ui.label(r.x + r.w - acc_w - coin_w, r.y, coin_w, ui::TEXT, coin_said);
            if accepted {
                let w = ui.text_width("accepted");
                ui.label(r.x + r.w - w, r.y, w, ui::TEXT, "accepted");
            }
        };
        // What a cell says of a thing: its name, what it does and (for gear) how much of
        // it is left, and its mark; the coin is said on the header.
        let said_of = |i: &ItemSummary| -> String {
            let left = i.what.rsplit_once(", ").map(|(_, rest)| rest);
            match (i.does.first(), left) {
                (Some(does), Some(left)) if i.place != PLACE_NONE => format!("{does}, {left}"),
                _ => headline(i).to_string(),
            }
        };
        let thing_of = |i: &ItemSummary, word: &str, mark: Option<SlotMark>, off: bool| SlotThing {
            id: i.id,
            key: crate::bag::key(i),
            name: name(i),
            said: if word.is_empty() {
                format!("{}  {}", name(i), said_of(i))
            } else {
                format!("{}  {}  {word}", name(i), said_of(i))
            },
            icon: looks.icon(i),
            mark,
            off,
            fixed: off,
            ..Default::default()
        };
        let tip =
            |i: &ItemSummary| -> Vec<(String, [f32; 4])> { crate::bag::tooltip_lines(i, None) };

        let mine_coin = format!("coin  {}", coin_row(mine.coin, 27));
        header(ui, col.take(line), "you give", &mine_coin, mine.accepted);
        let mine_things: Vec<SlotThing> = mine
            .items
            .iter()
            .map(|i| thing_of(i, "", None, false))
            .collect();
        let before = t.picked;
        let mut sel0 = mine.items.get(t.picked[0]).map(|i| i.id);
        let mine_items = mine.items.clone();
        let tip0 = |th: &SlotThing| {
            mine_items
                .iter()
                .find(|i| i.id == th.id)
                .map(tip)
                .unwrap_or_default()
        };
        ui.grid(
            id!("trade.yours"),
            col.take(offer_h),
            "yours",
            cols,
            cols,
            &mine_things,
            &mut sel0,
            0.0,
            &tip0,
        );
        if !mine.items.is_empty() {
            t.picked[0] = sel0
                .and_then(|id| mine.items.iter().position(|i| i.id == id))
                .unwrap_or(NONE);
        }

        // The other's offer, and what of it this player has not agreed to: what was not
        // there when they last accepted is marked `new`, or `changed` when it was not
        // there either when Accept last armed; what was there and is gone is shown
        // struck, until they accept again. (Said in a word as well as in a colour: a
        // colour alone is not seen by all.)
        let looked = t
            .looked
            .as_ref()
            .filter(|(_, _)| t.shown.is_some())
            .map(|(_, offer)| offer);
        let word_for = |in_agreed: bool, in_looked: Option<bool>| -> (&'static str, RowMark) {
            match (in_agreed, in_looked) {
                (true, _) => ("", RowMark::Plain),
                (false, Some(false)) => ("changed", RowMark::Marked),
                (false, _) => ("new", RowMark::Marked),
            }
        };
        let gives = format!("{} gives", t.with);
        let mut their_things: Vec<SlotThing> = Vec::new();
        let mut marks: Vec<RowMark> = Vec::new();
        let mut their_rows: Vec<Vec<String>> = Vec::new();
        for item in &theirs.items {
            let known = t.agreed.items.iter().any(|a| a.id == item.id);
            let seen = looked.map(|l| l.items.iter().any(|a| a.id == item.id));
            let (word, mark) = word_for(known, seen);
            let slot_mark = (mark == RowMark::Marked).then_some(SlotMark::New);
            their_things.push(thing_of(item, word, slot_mark, true));
            their_rows.push(vec![name(item), said_of(item), word.to_string()]);
            marks.push(mark);
        }
        let their_coin = {
            let known = theirs.coin == t.agreed.coin;
            let seen = looked.map(|l| l.coin == theirs.coin);
            let (word, mark) = word_for(known, seen);
            their_rows.push(vec![
                "coin".into(),
                coin_row(theirs.coin, 27),
                word.to_string(),
            ]);
            marks.push(mark);
            if word.is_empty() {
                format!("coin  {}", coin_row(theirs.coin, 27))
            } else {
                format!("coin  {}  {word}", coin_row(theirs.coin, 27))
            }
        };
        // Gone since it was agreed to, or since it was looked at: struck.
        let mut gone: Vec<&ItemSummary> = Vec::new();
        for was in t
            .agreed
            .items
            .iter()
            .chain(looked.into_iter().flat_map(|l| l.items.iter()))
        {
            if !theirs.items.iter().any(|i| i.id == was.id) && !gone.iter().any(|g| g.id == was.id)
            {
                gone.push(was);
            }
        }
        for item in &gone {
            their_things.push(thing_of(item, "taken back", Some(SlotMark::Taken), true));
            their_rows.push(vec![name(item), said_of(item), "taken back".to_string()]);
            marks.push(RowMark::Struck);
        }
        header(ui, col.take(line), &gives, &their_coin, theirs.accepted);
        let mut sel1 = theirs.items.get(t.picked[1]).map(|i| i.id);
        let their_items: Vec<ItemSummary> = theirs
            .items
            .iter()
            .cloned()
            .chain(gone.iter().map(|i| (*i).clone()))
            .collect();
        let tip1 = |th: &SlotThing| {
            their_items
                .iter()
                .find(|i| i.id == th.id)
                .map(tip)
                .unwrap_or_default()
        };
        ui.grid(
            id!("trade.theirs"),
            col.take(offer_h),
            "theirs",
            cols,
            cols,
            &their_things,
            &mut sel1,
            0.0,
            &tip1,
        );
        if !theirs.items.is_empty() {
            t.picked[1] = sel1
                .and_then(|id| theirs.items.iter().position(|i| i.id == id))
                .unwrap_or(NONE);
        }

        // What is carried, to offer from: what is worn or already offered is dim.
        let items: Vec<ItemSummary> = t.inventory.clone().unwrap_or_default();
        let carried_things: Vec<SlotThing> = items
            .iter()
            .map(|i| {
                let note = if i.worn {
                    "worn"
                } else if mine.items.iter().any(|o| o.id == i.id) {
                    "offered"
                } else {
                    ""
                };
                let mut th = thing_of(i, note, i.worn.then_some(SlotMark::Worn), !note.is_empty());
                th.worn = i.worn;
                th
            })
            .collect();
        let mut sel2 = items.get(t.picked[2]).map(|i| i.id);
        let tip2 = |th: &SlotThing| {
            items
                .iter()
                .find(|i| i.id == th.id)
                .map(tip)
                .unwrap_or_default()
        };
        ui.grid(
            id!("trade.carried"),
            col.take(carried_h),
            "carried",
            cols,
            2 * cols,
            &carried_things,
            &mut sel2,
            0.0,
            &tip2,
        );
        if !items.is_empty() {
            t.picked[2] = sel2
                .and_then(|id| items.iter().position(|i| i.id == id))
                .unwrap_or(NONE);
        }
        // A drag from the carried onto the offer, or from the offer into the carried.
        let dropped_to_offer = ui
            .dropped("yours")
            .filter(|(from, _)| from == "carried")
            .map(|(_, id)| id);
        let dropped_to_retract = ui
            .dropped("carried")
            .filter(|(from, _)| from == "yours")
            .map(|(_, id)| id);
        for (list, was) in before.iter().enumerate() {
            if t.picked[list] != *was && t.picked[list] != NONE {
                t.told = list;
            }
        }
        let picked = t.picked;

        let fields = col.take(ui.field_height());
        // The two fields, and at the end of their row the button that sends them.
        let wide = ui.text_width("Set coin") + 12.0 * s;
        let set = Rect::new(fields.x + fields.w - wide, fields.y + fields.h - h, wide, h);
        let room = Rect::new(fields.x, fields.y, fields.w - wide - gap, fields.h);
        coin_fields(ui, &id!("trade.coin"), room, gap, &mut t.coin);
        let coin = silver_of(&t.coin);

        // What is said: how it ended; that the other is gone; the hub's last word (about
        // this version); that they changed the offer since it was looked at; how long
        // until it can be accepted.
        let said = col.take(2.0 * line);
        let unagreed = marks.iter().any(|m| *m != RowMark::Plain);
        let changed_since_looked = marks.contains(&RowMark::Struck)
            || their_rows
                .iter()
                .any(|r| r.last().is_some_and(|w| w == "changed"));
        let looked_for = t
            .shown
            .as_ref()
            .zip(t.version_since)
            .filter(|(shown, (version, _))| shown.version == *version)
            .map(|(_, (_, since))| now.saturating_duration_since(since));
        let fresh = t
            .seen_at
            .is_some_and(|at| now.saturating_duration_since(at) < STALE);
        let open = t.shown.as_ref().is_some_and(|v| v.state == TRADE_OPEN) && t.over.is_none();
        let waits = t.shown.as_ref().map_or(0, |v| v.wait_ms);
        let left_to_look = LOOK.saturating_sub(looked_for.unwrap_or_default());
        let wait = Duration::from_millis(waits as u64).max(left_to_look);
        let something =
            !mine.items.is_empty() || !theirs.items.is_empty() || mine.coin > 0 || theirs.coin > 0;
        let with = t.with.clone();
        let away = t.shown.as_ref().is_some_and(|v| !v.together);
        let (over, mine_accepted, version) =
            (t.over, mine.accepted, t.shown.as_ref().map(|v| v.version));
        let agreed_once = t.agreed_once;
        let may = open && !busy;
        let armed = may && fresh && something && wait.is_zero() && !mine_accepted;
        if armed
            && let Some(version) = version
            && t.looked.as_ref().is_none_or(|(v, _)| *v != version)
        {
            // Looked at, for as long as the rule asks: what changes from here is said to
            // have changed.
            t.looked = Some((version, theirs.clone()));
        }
        if let Some(over) = over {
            ui.paragraph(said, ui::TEXT, over);
        } else if away {
            let gone = format!("{with} is not here any more");
            ui.paragraph(said, ui::WARN, &gone);
        } else if busy || !self.notice.is_empty() {
            // (The hub's last word is about this version: a new version clears it.)
            self.notice_lines(ui, said);
        } else if changed_since_looked || (unagreed && agreed_once) {
            let changed = format!("{with} changed the offer: look at what is marked");
            ui.paragraph(said, ui::WARN, &changed);
        } else if open && something && !wait.is_zero() && !mine_accepted {
            let secs = wait.as_secs_f32().ceil() as u32;
            let text = format!("look at the offer: it can be accepted in {secs} s");
            ui.paragraph(said, ui::FAINT, &text);
        } else if mine_accepted {
            let text = format!("you accepted: waiting for {with}");
            ui.paragraph(said, ui::FAINT, &text);
        }

        if over.is_some() {
            let row = ui.buttons(col.take(h), &["Close"]);
            if ui.button(id!("trade.close"), row[0], "Close") || ui.key(Key::Escape) {
                return PeopleAction::Close;
            }
            return PeopleAction::None;
        }
        let row = ui.buttons(col.take(h), &["Offer", "Take back", "Accept", "Cancel"]);
        let loose = items
            .get(picked[2])
            .filter(|i| !i.worn && !mine.items.iter().any(|o| o.id == i.id))
            .map(|i| i.id);
        let offered = mine.items.get(picked[0]).map(|i| i.id);
        let mut op: Option<(What, PlayerEcon)> = None;
        let offer_by_drag = dropped_to_offer
            .filter(|id| items.iter().any(|i| i.id == *id && !i.worn))
            .filter(|id| !mine.items.iter().any(|o| o.id == *id));
        let offer_pressed =
            ui.button_if(id!("trade.offer"), row[0], "Offer", may && loose.is_some());
        if let Some(item) = offer_by_drag
            .filter(|_| may)
            .or(loose.filter(|_| offer_pressed))
        {
            let change = PlayerEcon::TradeOffer { trade: id, item };
            op = Some((What::Change("offered"), change));
        }
        let retract_by_drag =
            dropped_to_retract.filter(|id| mine.items.iter().any(|o| o.id == *id));
        let retract_pressed = ui.button_if(
            id!("trade.take_back"),
            row[1],
            "Take back",
            may && offered.is_some(),
        );
        if let Some(item) = retract_by_drag
            .filter(|_| may)
            .or(offered.filter(|_| retract_pressed))
        {
            let change = PlayerEcon::TradeRetract { trade: id, item };
            op = Some((What::Change("taken back"), change));
        }
        if ui.button_if(
            id!("trade.set_coin"),
            set,
            "Set coin",
            may && coin.is_some(),
        ) && let Some(coin) = coin
        {
            let change = PlayerEcon::TradeCoin { trade: id, coin };
            op = Some((What::Change("the coin is set"), change));
        }
        if ui.button_if(id!("trade.accept"), row[2], "Accept", armed)
            && let Some(version) = version
        {
            let accept = PlayerEcon::TradeAccept { trade: id, version };
            op = Some((What::Accept(theirs.clone()), accept));
        }
        if ui.button(id!("trade.cancel"), row[3], "Cancel") || ui.key(Key::Escape) {
            // Said and not waited for: the window is gone either way.
            self.ask(hub, What::Change(""), PlayerEcon::TradeCancel { trade: id });
            return PeopleAction::Close;
        }
        if let Some((what, op)) = op {
            self.notice.clear();
            self.ask(hub, what, op);
        }
        PeopleAction::None
    }

    // ---------- the tavern ----------
}
