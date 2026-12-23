use super::*;

/// Names are told apart as the hub tells them apart.
pub(super) fn same(a: &str, b: &str) -> bool {
    gm_hub_proto::names::skeleton(a) == gm_hub_proto::names::skeleton(b)
}

impl Social {
    /// `true`: it is new (the same one asked again is the one that waits already).
    pub(super) fn asked(&mut self, from: String, trade: Option<u32>, now: Instant) -> bool {
        self.forget(now);
        let known = self
            .asks
            .iter_mut()
            .find(|a| same(&a.from, &from) && a.trade.is_some() == trade.is_some());
        match known {
            Some(ask) => {
                // Asked again: the hub's new one begins its time anew.
                ask.trade = trade;
                ask.at = now;
                false
            }
            None => {
                self.asks.push(Ask {
                    from,
                    trade,
                    at: now,
                });
                true
            }
        }
    }

    pub fn invited(&mut self, from: String, now: Instant) -> bool {
        self.asked(from, None, now)
    }

    pub fn trade_asked(&mut self, body: u32, from: String, now: Instant) -> bool {
        self.asked(from, Some(body), now)
    }

    /// What nobody answered in its time is gone.
    pub fn forget(&mut self, now: Instant) {
        self.asks.retain(|a| {
            let life = if a.trade.is_some() {
                TRADE_ASK_LIFE
            } else {
                INVITE_LIFE
            };
            now.saturating_duration_since(a.at) < life
        });
    }

    pub(super) fn answered(&mut self, from: &str, trade: bool) {
        self.asks
            .retain(|a| !(same(&a.from, from) && a.trade.is_some() == trade));
    }

    pub(super) fn in_party(&self, who: &str) -> bool {
        self.party.iter().any(|m| same(m, who))
    }

    pub(super) fn leads(&self, who: &str) -> bool {
        self.party.first().is_some_and(|l| same(l, who))
    }
}
