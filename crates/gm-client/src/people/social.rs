use super::*;

const TRADE_LINE: &str = "trade.";
const INVITE_LINE: &str = "invited.";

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

    pub fn line_of(from: &str, trade: bool) -> String {
        let what = if trade { TRADE_LINE } else { INVITE_LINE };
        format!("{what}{from}")
    }

    pub fn is_over(&self, line: &str) -> bool {
        [(TRADE_LINE, true), (INVITE_LINE, false)]
            .into_iter()
            .filter_map(|(what, trade)| Some((line.strip_prefix(what)?, trade)))
            .any(|(who, trade)| {
                let waits = |a: &Ask| a.trade.is_some() == trade && same(&a.from, who);
                !self.asks.iter().any(waits)
            })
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
