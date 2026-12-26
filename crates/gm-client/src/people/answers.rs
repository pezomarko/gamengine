use super::*;

impl People {
    /// Take the answers that have come.
    pub(super) fn answers(&mut self, hub: &dyn HubApi) {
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
                    let shown = Shown {
                        state,
                        version,
                        wait_ms,
                        together,
                        mine,
                        theirs,
                    };
                    self.trade_came(shown, with);
                }
                (
                    What::View,
                    Err(RpcError::Refused(HubError::NotFound | HubError::Unauthorized)),
                ) => {
                    if let Some(t) = &mut self.trade {
                        t.over = Some(W::UiTradeOff);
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
                        t.inventory = Some(items);
                    }
                }
                (What::Inventory, _) => {}
                (What::Change(done), Ok(_)) => {
                    self.tell(done.map_or("", w), false);
                    if let Some(t) = &mut self.trade {
                        t.own_word = true;
                    }
                    self.look_again(hub);
                }
                (
                    What::Accept(_, theirs),
                    Ok(PlayerResponse::Econ(PlayerEconReply::Trade { committed })),
                ) => {
                    if let Some(t) = &mut self.trade {
                        // This is what was agreed to: what differs from it later is marked.
                        t.agreed = theirs;
                        t.agreed_once = true;
                        if committed {
                            t.over = Some(W::UiTradeDone);
                        }
                    }
                    self.look_again(hub);
                }
                (What::Change(_), Err(e)) => {
                    self.tell(goods::refusal(&e), true);
                    self.look_again(hub);
                }
                (What::Accept(mine, theirs), Err(e)) => {
                    self.tell(goods::refusal(&e), true);
                    if let Some(t) = &mut self.trade {
                        t.refused = Some((mine, theirs));
                    }
                    self.look_again(hub);
                }
                (What::Accept(..), Ok(_)) => self.tell(w(W::SaidServerTroubleText), true),
                (what, answer) => self.tavern_came(hub, what, answer),
            }
        }
    }

    /// The tavern's lists, or what became of something done there.
    fn tavern_came(&mut self, hub: &dyn HubApi, what: What, answer: Answer) {
        match (what, answer) {
            // (What is picked is picked by whose or which it is: a list that is
            // read again moves nothing under the pick, and what is gone unpicks.)
            (What::Tavern, Ok(PlayerResponse::Econ(PlayerEconReply::Tavern(list)))) => {
                let t = &mut self.tavern;
                t.picked = t.picked.filter(|p| list.iter().any(|r| r.character == *p));
                t.list = Some(list);
            }
            (What::Hires, Ok(PlayerResponse::Econ(PlayerEconReply::Hires(hires)))) => {
                let t = &mut self.tavern;
                t.hired = t.hired.filter(|h| hires.iter().any(|r| r.hire == *h));
                t.hires = Some(hires);
            }
            (What::Listed, Ok(PlayerResponse::Econ(PlayerEconReply::Id(price)))) => {
                self.tavern.listed = Some(price);
            }
            (What::Tavern | What::Hires | What::Listed, Err(e)) => {
                self.tell(goods::refusal(&e), true)
            }
            (What::Tavern | What::Hires | What::Listed, Ok(_)) => {
                self.tell(w(W::SaidServerTroubleText), true)
            }
            (What::Tavernly(done), Ok(_)) => {
                self.tell(w(done), false);
                self.tavern.price = Default::default();
                self.read_tavern(hub);
            }
            (What::Tavernly(_), Err(e)) => {
                self.tell(goods::refusal(&e), true);
                self.read_tavern(hub);
            }
            // (The trade's own are taken above.)
            _ => {}
        }
    }

    /// The trade as the hub has it now.
    fn trade_came(&mut self, shown: Shown, with: String) {
        let now = self.now;
        let Some(t) = &mut self.trade else { return };
        t.seen_at = Some(now);
        t.with = with;
        // A version is looked at from the moment it is first on the screen; what the hub
        // last answered was about the version before, unless it answered this player's
        // own change, which made this version, or refused an accept of these same offers.
        if t.version_since.is_none_or(|(v, _)| v != shown.version) {
            t.version_since = Some((shown.version, now));
            let own_word = std::mem::take(&mut t.own_word);
            let still_refused = t.refused.as_ref().is_some_and(|(mine, theirs)| {
                same_offer(mine, &shown.mine) && same_offer(theirs, &shown.theirs)
            });
            if t.shown.is_some() && !own_word && !still_refused {
                self.notice.clear();
            }
        }
        match shown.state {
            TRADE_COMMITTED => t.over = Some(W::UiTradeDone),
            TRADE_CANCELLED => t.over = Some(W::UiTradeOff),
            _ => {}
        }
        t.shown = Some(shown);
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
