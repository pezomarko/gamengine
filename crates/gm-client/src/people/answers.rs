use super::*;

impl People {
    /// Take the answers that have come.
    pub(super) fn answers(&mut self, hub: &dyn HubApi) {
        let now = self.now;
        let mut i = 0;
        while i < self.asks.len() {
            let Some(answer) = self.asks[i].1.take() else {
                i += 1;
                continue;
            };
            let (what, _) = self.asks.remove(i);
            match (what, answer) {
                (
                    What::View,
                    Ok(PlayerResponse::Econ(PlayerEconReply::TradeView {
                        state,
                        version,
                        wait_ms,
                        with,
                        together,
                        mine,
                        theirs,
                    })),
                ) => {
                    let Some(t) = &mut self.trade else { continue };
                    t.seen_at = Some(now);
                    t.with = with;
                    // A version is looked at from the moment it is first on the screen;
                    // what the hub last answered was about the version before, unless it
                    // answered this player's own change, which made this version.
                    if t.version_since.is_none_or(|(v, _)| v != version) {
                        t.version_since = Some((version, now));
                        if t.shown.is_some() && !std::mem::take(&mut t.own_word) {
                            self.notice.clear();
                        }
                    }
                    // The same things stay picked, by what they are.
                    let was = |list: &[ItemSummary], at: usize| list.get(at).map(|i| i.id);
                    if let Some(old) = &t.shown {
                        let (a, b) = (
                            was(&old.mine.items, t.picked[0]),
                            was(&old.theirs.items, t.picked[1]),
                        );
                        keep(&mine.items, &mut t.picked[0], a, |i| i.id);
                        keep(&theirs.items, &mut t.picked[1], b, |i| i.id);
                    }
                    match state {
                        TRADE_COMMITTED => t.over = Some("the trade is done"),
                        TRADE_CANCELLED => t.over = Some("the trade was called off"),
                        _ => {}
                    }
                    t.shown = Some(Shown {
                        state,
                        version,
                        wait_ms,
                        together,
                        mine,
                        theirs,
                    });
                }
                (
                    What::View,
                    Err(RpcError::Refused(HubError::NotFound | HubError::Unauthorized)),
                ) => {
                    if let Some(t) = &mut self.trade {
                        t.over = Some("the trade was called off");
                    }
                }
                // A look that failed is asked again in a second; what is on the screen
                // goes stale meanwhile, and a stale view arms nothing.
                (What::View, _) => {}
                (
                    What::Inventory,
                    Ok(PlayerResponse::Econ(PlayerEconReply::Holder { items, .. })),
                ) => {
                    if let Some(t) = &mut self.trade {
                        let was = t
                            .inventory
                            .as_ref()
                            .and_then(|l| l.get(t.picked[2]))
                            .map(|i| i.id);
                        keep(&items, &mut t.picked[2], was, |i| i.id);
                        t.inventory = Some(items);
                    }
                }
                (What::Inventory, _) => {}
                (What::Change(done), Ok(_)) => {
                    self.say(done, false);
                    if let Some(t) = &mut self.trade {
                        t.own_word = true;
                    }
                    self.look_again(hub);
                }
                (
                    What::Accept(theirs),
                    Ok(PlayerResponse::Econ(PlayerEconReply::Trade { committed })),
                ) => {
                    if let Some(t) = &mut self.trade {
                        // This is what was agreed to: what differs from it later is marked.
                        t.agreed = theirs;
                        t.agreed_once = true;
                        if committed {
                            t.over = Some("the trade is done");
                        }
                    }
                    self.look_again(hub);
                }
                (What::Change(_) | What::Accept(_), Err(e)) => {
                    self.say(words(&e), true);
                    self.look_again(hub);
                }
                (What::Accept(_), Ok(_)) => self.say("the hub answered something else", true),
                (What::Tavern, Ok(PlayerResponse::Econ(PlayerEconReply::Tavern(list)))) => {
                    let t = &mut self.tavern;
                    let was = t
                        .list
                        .as_ref()
                        .and_then(|l| l.get(t.picked))
                        .map(|r| r.character);
                    keep(&list, &mut t.picked, was, |r| r.character);
                    if t.list.is_none() {
                        t.picked = NONE;
                    }
                    t.list = Some(list);
                }
                (What::Hires, Ok(PlayerResponse::Econ(PlayerEconReply::Hires(hires)))) => {
                    let t = &mut self.tavern;
                    let was = t
                        .hires
                        .as_ref()
                        .and_then(|l| l.get(t.hired))
                        .map(|r| r.hire);
                    keep(&hires, &mut t.hired, was, |r| r.hire);
                    if t.hires.is_none() {
                        t.hired = NONE;
                    }
                    t.hires = Some(hires);
                }
                (What::Listed, Ok(PlayerResponse::Econ(PlayerEconReply::Id(price)))) => {
                    self.tavern.listed = Some(price);
                }
                (What::Tavern | What::Hires | What::Listed, Err(e)) => self.say(words(&e), true),
                (What::Tavern | What::Hires | What::Listed, Ok(_)) => {
                    self.say("the hub answered something else", true)
                }
                (What::Tavernly(done), Ok(_)) => {
                    self.say(done, false);
                    self.tavern.price = Default::default();
                    self.read_tavern(hub);
                }
                (What::Tavernly(_), Err(e)) => {
                    self.say(words(&e), true);
                    self.read_tavern(hub);
                }
            }
        }
    }

    /// After something the player did in a trade: what it looks like now, at once.
    pub(super) fn look_again(&mut self, hub: &dyn HubApi) {
        let Some(t) = &mut self.trade else { return };
        if t.over.is_some() {
            return;
        }
        let id = t.id;
        t.asked_at = Some(self.now);
        if !self.asks.iter().any(|(what, _)| *what == What::View) {
            self.ask(hub, What::View, PlayerEcon::TradeView { trade: id });
        }
        self.ask(hub, What::Inventory, PlayerEcon::Inventory);
    }
}
