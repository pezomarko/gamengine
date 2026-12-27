//! A trade between two (PARTY.md 6 and 8.3): what it does. How it is drawn is `trade_view`.

use super::trade_view::{Do, Marks, Offer, Picks, View, draw};
use super::*;

/// The page's width inside its window, in dots: two grids of six and the gutter.
pub(super) const WIDE: f32 = 470.0;

/// What has happened to one thing the other offers since this player last agreed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Since {
    Agreed,
    /// Not agreed to yet.
    New,
    /// Not agreed to, and not what was looked at either.
    Changed,
    /// Agreed to or looked at, and gone.
    Taken,
}

impl Since {
    fn of(in_agreed: bool, in_looked: Option<bool>) -> Since {
        match (in_agreed, in_looked) {
            (true, _) => Since::Agreed,
            (false, Some(false)) => Since::Changed,
            (false, _) => Since::New,
        }
    }

    pub(super) fn word(self) -> &'static str {
        match self {
            Since::Agreed => "",
            Since::New => w(W::UiTradeNew),
            Since::Changed => w(W::UiTradeSwapped),
            Since::Taken => w(W::UiTradeTaken),
        }
    }
}

/// Where the trade stands this frame: what may be done and why not.
struct Stand {
    open: bool,
    /// The other is not here.
    away: bool,
    /// Something is on the table.
    something: bool,
    mine_accepted: bool,
    /// The view is young enough to act on.
    fresh: bool,
    /// How long until it can be accepted.
    wait: Duration,
    version: Option<i32>,
}

impl Stand {
    fn armed(&self, busy: bool) -> bool {
        self.open
            && !busy
            && self.fresh
            && self.something
            && self.wait.is_zero()
            && !self.mine_accepted
    }

    /// The wait as whole seconds a player reads.
    fn left(&self) -> String {
        num::secs(self.wait.as_secs_f32().ceil() as u32 * 1000)
    }
}

impl Trade {
    /// The other's things as they stand to this player: what was not there when they last
    /// accepted is new, or changed when it was not there either when Accept last armed;
    /// what was there and is gone is still shown, until they accept again. (Said in a word
    /// as well as by a mark: a colour alone is not seen by all.)
    fn theirs(&self) -> (Vec<(ItemSummary, Since)>, Since) {
        let nothing = nothing_offered();
        let theirs = self.shown.as_ref().map_or(&nothing, |s| &s.theirs);
        let looked = self.looked.as_ref().map(|(_, offer)| offer);
        let has = |offer: &TradeOffer, id: i64| offer.items.iter().any(|a| a.id == id);
        let mut out: Vec<(ItemSummary, Since)> = theirs
            .items
            .iter()
            .map(|i| {
                let since = Since::of(has(&self.agreed, i.id), looked.map(|l| has(l, i.id)));
                (i.clone(), since)
            })
            .collect();
        let before = self.agreed.items.iter();
        for was in before.chain(looked.into_iter().flat_map(|l| l.items.iter())) {
            if !out.iter().any(|(i, _)| i.id == was.id) {
                out.push((was.clone(), Since::Taken));
            }
        }
        let coin = Since::of(
            theirs.coin == self.agreed.coin,
            looked.map(|l| l.coin == theirs.coin),
        );
        (out, coin)
    }

    fn stand(&self, now: Instant) -> Stand {
        let shown = self.shown.as_ref();
        let since = |at: Instant| now.saturating_duration_since(at);
        let looked_for = shown
            .zip(self.version_since)
            .filter(|(shown, (version, _))| shown.version == *version)
            .map(|(_, (_, at))| since(at));
        let waits = Duration::from_millis(shown.map_or(0, |v| v.wait_ms) as u64);
        let holds = |o: &TradeOffer| !o.items.is_empty() || o.coin > 0;
        Stand {
            open: shown.is_some_and(|v| v.state == TRADE_OPEN) && self.over.is_none(),
            away: shown.is_some_and(|v| !v.together),
            something: shown.is_some_and(|v| holds(&v.mine) || holds(&v.theirs)),
            mine_accepted: shown.is_some_and(|v| v.mine.accepted),
            fresh: self.seen_at.is_some_and(|at| since(at) < STALE),
            wait: waits.max(LOOK.saturating_sub(looked_for.unwrap_or_default())),
            version: shown.map(|v| v.version),
        }
    }
}

/// `Coin: 50 silver`, and what has happened to it.
fn coin_line(coin: i64, since: Since) -> String {
    let line = match coin {
        0 => w(W::UiTradeCoinNone).to_string(),
        n => say(W::UiTradeCoin, &[("coin", (&num::coin(n)).into())]),
    };
    match since.word() {
        "" => line,
        word => [line.as_str(), word].join(w(W::RulesJoin)),
    }
}

impl People {
    /// Seen by asking (PARTY.md 6): once a second while the window is up.
    fn trade_poll(&mut self, hub: &dyn HubApi) {
        let now = self.now;
        let polling = self.asks.iter().any(|(what, _)| *what == What::View);
        let Some(t) = &mut self.trade else { return };
        let due = t
            .asked_at
            .is_none_or(|at| now.saturating_duration_since(at) >= POLL);
        if t.over.is_none() && !polling && due {
            t.asked_at = Some(now);
            let trade = t.id;
            self.ask(hub, What::View, PlayerEcon::TradeView { trade });
        }
    }

    /// What the lines over the buttons say, the most pressing first: how it ended; that
    /// the other is gone; the hub's last word (about this version); why the swap of these
    /// offers was not done; that the offer was changed since it was looked at; how long
    /// until it can be accepted.
    fn trade_said(&self, t: &Trade, stand: &Stand, marks: &[Since]) -> (String, [f32; 4]) {
        let with = [("who", (&t.with).into())];
        let unagreed = marks.iter().any(|m| *m != Since::Agreed);
        let surprise = marks
            .iter()
            .any(|m| matches!(m, Since::Changed | Since::Taken));
        let failed = t.shown.as_ref().filter(|s| !s.mine.accepted);
        let failed = failed.and_then(|s| s.failed).map(|why| match why {
            TradeFault::Coin => W::SaidTradeCoinShortText,
            TradeFault::Room => W::SaidTradeNoRoomText,
            TradeFault::Gone => W::SaidTradeItemGoneText,
            TradeFault::Limit => W::SaidTradeLimitText,
        });
        if let Some(over) = t.over {
            (w(over).to_string(), ui::TEXT)
        } else if stand.away {
            (say(W::UiTradeLeft, &with), ui::WARN)
        } else if self.busy() || !self.notice.is_empty() {
            self.said()
        } else if let Some(why) = failed {
            (w(why).to_string(), ui::WARN)
        } else if surprise || (unagreed && t.agreed_once) {
            (say(W::UiTradeChanged, &with), ui::WARN)
        } else if stand.mine_accepted {
            (say(W::UiTradeYouAccepted, &with), ui::FAINT)
        } else if stand.open && stand.something && !stand.wait.is_zero() {
            let left = stand.left();
            (say(W::UiTradeWait, &[("secs", (&left).into())]), ui::FAINT)
        } else {
            (w(W::UiTradeHow).to_string(), ui::FAINT)
        }
    }

    /// Why each button is off, if it is.
    fn trade_off(&self, t: &Trade, stand: &Stand) -> [Option<String>; 4] {
        let nothing = nothing_offered();
        let mine = t.shown.as_ref().map_or(&nothing, |s| &s.mine);
        let offered = |id: i64| mine.items.iter().any(|i| i.id == id);
        let carried = t.picked[2].and_then(|id| {
            let list = t.inventory.as_ref()?;
            list.iter().find(|i| i.id == id)
        });
        let wait = (!stand.open || self.busy()).then_some(W::UiTradeWhyWait);
        let offer = match carried {
            None => Some(W::UiTradeWhyPick),
            Some(i) if i.worn => Some(W::UiTradeWhyWorn),
            Some(i) if offered(i.id) => Some(W::UiTradeWhyOffered),
            Some(_) => wait,
        };
        let take = match t.picked[0] {
            Some(id) if offered(id) => wait,
            _ => Some(W::UiTradeWhyPickBack),
        };
        let coin = match silver_of(&t.coin) {
            None => Some(W::UiTradeWhyCoin),
            Some(_) => wait,
        };
        let accept = if stand.mine_accepted {
            Some(say(W::UiTradeYouAccepted, &[("who", (&t.with).into())]))
        } else if !stand.something {
            Some(w(W::UiTradeWhyNothing).to_string())
        } else if !stand.fresh {
            Some(w(W::UiTradeWhyStale).to_string())
        } else if !stand.wait.is_zero() {
            let left = stand.left();
            Some(say(W::UiTradeWait, &[("secs", (&left).into())]))
        } else {
            wait.map(|k| w(k).to_string())
        };
        let said = |why: Option<W>| why.map(|k| w(k).to_string());
        [said(offer), said(take), said(coin), accept]
    }

    fn trade_view(&self, t: &Trade, stand: &Stand, looks: &crate::bag::ItemLooks<'_>) -> View {
        let nothing = nothing_offered();
        let (mine, theirs) = t
            .shown
            .as_ref()
            .map_or((&nothing, &nothing), |s| (&s.mine, &s.theirs));
        let (their_things, their_coin) = t.theirs();
        let mut since: Vec<Since> = their_things.iter().map(|(_, m)| *m).collect();
        since.push(their_coin);
        let mut marks: Marks = Vec::new();
        let carried = t.inventory.as_deref().unwrap_or_default();
        let their_cells = their_things.iter().map(|(i, since)| {
            let mark = match since {
                Since::Agreed => None,
                Since::New | Since::Changed => Some(SlotMark::New),
                Since::Taken => Some(SlotMark::Taken),
            };
            marks.push((i.clone(), since.word()));
            SlotThing {
                mark,
                off: *since == Since::Taken,
                fixed: true,
                ..goods::thing(looks, i, since.word())
            }
        });
        let their_cells = their_cells.collect();
        // What is worn or already offered is dim.
        let own_cells = carried.iter().map(|i| {
            let note = if i.worn {
                w(W::UiTradeWorn)
            } else if mine.items.iter().any(|o| o.id == i.id) {
                w(W::UiTradeOffered)
            } else {
                ""
            };
            marks.push((i.clone(), note));
            SlotThing {
                worn: i.worn,
                mark: i.worn.then_some(SlotMark::Worn),
                off: !note.is_empty(),
                fixed: !note.is_empty(),
                ..goods::thing(looks, i, note)
            }
        });
        let carried_cells = own_cells.collect();
        marks.extend(mine.items.iter().map(|i| (i.clone(), "")));
        let who = [("who", (&t.with).into())];
        View {
            mine: Offer {
                whose: w(W::UiTradeYouGive).to_string(),
                accepted: mine.accepted,
                coin: coin_line(mine.coin, Since::Agreed),
                things: mine
                    .items
                    .iter()
                    .map(|i| goods::thing(looks, i, ""))
                    .collect(),
            },
            theirs: Offer {
                whose: say(W::UiTradeTheyGive, &who),
                accepted: theirs.accepted,
                coin: coin_line(theirs.coin, their_coin),
                things: their_cells,
            },
            carried: carried_cells,
            marks,
            said: self.trade_said(t, stand, &since),
            off: self.trade_off(t, stand),
            over: t.over.is_some(),
        }
    }

    pub(super) fn trade_page<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        hub: &dyn HubApi,
        here: &[Here],
        looks: crate::bag::ItemLooks<'_>,
    ) -> PeopleAction {
        self.trade_poll(hub);
        let Some(t) = &self.trade else {
            return PeopleAction::Close;
        };
        let stand = t.stand(self.now);
        let v = self.trade_view(t, &stand, &looks);
        let mut p = Picks {
            picked: t.picked,
            coin: t.coin.clone(),
        };
        let wide = endless(WIDE * ui.scale);
        let size = ui.dry_run(|ui| {
            draw(ui, wide, &v, &mut p.clone());
        });
        let title = say(W::UiTradeTitle, &[("who", (&t.with).into())]);
        let title = (Style::Head, title.as_str());
        let (at, face) = (around(ui, size), face_in(here, &t.with));
        let window = ui.window_of(&id!("trade"), at, face.as_deref(), title, &[], &mut 0);
        ui.focus_default(&id!("trade.carried"));
        let pressed = draw(ui, window.inner, &v, &mut p);
        let armed = stand.armed(self.busy());
        let Some(t) = &mut self.trade else {
            return PeopleAction::Close;
        };
        t.picked = p.picked;
        t.coin = p.coin;
        if armed
            && let (Some(version), Some(shown)) = (stand.version, &t.shown)
            && t.looked.as_ref().is_none_or(|(v, _)| *v != version)
        {
            // Looked at, for as long as the rule asks: what changes from here is said to
            // have changed.
            t.looked = Some((version, shown.theirs.clone()));
        }
        if window.closed || pressed == Some(Do::Cancel) {
            if !v.over {
                // Said and not waited for: the window is gone either way.
                let trade = t.id;
                self.ask(hub, What::Change(None), PlayerEcon::TradeCancel { trade });
            }
            return PeopleAction::Close;
        }
        if let Some(what) = pressed {
            self.trade_do(what, &stand, hub);
        }
        PeopleAction::None
    }

    /// A button, or a drag that says the same.
    fn trade_do(&mut self, what: Do, stand: &Stand, hub: &dyn HubApi) {
        if !stand.open || self.busy() {
            return;
        }
        let Some(t) = &self.trade else { return };
        let Some(shown) = &t.shown else { return };
        let trade = t.id;
        let offered = |id: i64| shown.mine.items.iter().any(|i| i.id == id);
        let loose = |id: i64| {
            let list = t.inventory.as_deref().unwrap_or_default();
            list.iter().any(|i| i.id == id && !i.worn) && !offered(id)
        };
        let change = |done, op| Some((What::Change(Some(done)), op));
        let op = match what {
            Do::Offer(item) if loose(item) => {
                change(W::UiTradeDidOffer, PlayerEcon::TradeOffer { trade, item })
            }
            Do::TakeBack(item) if offered(item) => {
                change(W::UiTradeDidTake, PlayerEcon::TradeRetract { trade, item })
            }
            Do::SetCoin => silver_of(&t.coin)
                .and_then(|coin| change(W::UiTradeDidCoin, PlayerEcon::TradeCoin { trade, coin })),
            Do::Accept if stand.armed(false) => {
                let version = shown.version;
                let accept = PlayerEcon::TradeAccept { trade, version };
                Some((What::Accept(shown.theirs.clone()), accept))
            }
            _ => None,
        };
        if let Some((what, op)) = op {
            self.notice.clear();
            self.ask(hub, what, op);
        }
    }
}
