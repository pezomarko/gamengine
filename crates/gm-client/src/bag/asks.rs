use super::*;

impl Bag {
    pub(super) fn ask(&mut self, hub: &dyn HubApi, what: Ask, op: PlayerEcon) {
        let req = PlayerRequest::Econ {
            session: self.session,
            character: self.character,
            op,
        };
        self.serial += 1;
        self.asks.push((self.serial, what, hub.call(req)));
    }

    /// Ask for a list again.
    pub(super) fn read(&mut self, hub: &dyn HubApi, list: List) {
        let op = match (list, &self.stall) {
            (List::Inventory, _) => PlayerEcon::Inventory,
            (List::Storage, _) => PlayerEcon::Storage,
            (List::Stall, Some(stall)) => PlayerEcon::StallView { stall: stall.id },
            (List::Stall, None) => return,
        };
        self.ask(hub, Ask::Read(list), op);
    }

    /// Everything this bag shows, asked again: after something the person did.
    pub(super) fn refresh(&mut self, hub: &dyn HubApi) {
        self.read(hub, List::Stall);
        self.read(hub, List::Inventory);
        if self.page == Page::Inventory {
            self.ask(hub, Ask::Bar, PlayerEcon::Bar);
        }
        if self.stored.is_some() || self.page == Page::Storage {
            self.read(hub, List::Storage);
        }
    }

    pub(crate) fn say(&mut self, text: impl Into<String>, bad: bool) {
        self.say_in(Window::Pack, text, bad);
    }

    pub(super) fn say_in(&mut self, window: Window, text: impl Into<String>, bad: bool) {
        let pack_up = self.room_beside && self.show_grid;
        self.said_in = if pack_up { window } else { Window::Stall };
        self.notice = text.into();
        self.notice_ends = None;
        self.bad = bad;
    }

    pub(crate) fn say_for_now(&mut self, text: impl Into<String>) {
        self.say(text, true);
        let secs = Duration::from_secs_f32(crate::notice::TOAST_SECS);
        self.notice_ends = Some(self.now + secs);
    }

    /// The zone answered a buy of `listing`. `Some`: this screen was not waiting for it
    /// (it is the answer to an earlier request), and here is what to say of it where the
    /// game says such things; the lists are left as they are.
    pub fn bought(
        &mut self,
        hub: &dyn HubApi,
        listing: i64,
        result: Result<(), String>,
    ) -> Option<String> {
        if !self.buying.answered(listing) {
            return Some(match result {
                Ok(()) => w(W::UiStallLateOk).to_string(),
                Err(why) => say(W::UiStallLateNo, &[("why", (&why).into())]),
            });
        }
        match result {
            Ok(()) => self.say_in(Window::Stall, w(W::UiStallBought), false),
            Err(why) => {
                let said = self.short_of(listing, &why);
                self.say_in(Window::Stall, said.unwrap_or(why), true);
            }
        }
        self.refresh(hub);
        None
    }

    /// The zone's plain "You do not have enough coin." with what this screen knows of it (WORDS.md 3.7: what
    /// it costs and what one has): the listing's price and the purse.
    fn short_of(&self, listing: i64, why: &str) -> Option<String> {
        let price = self
            .stall
            .as_ref()?
            .listings
            .as_ref()?
            .iter()
            .find(|l| l.id == listing)?
            .price;
        let short = why == w(W::SaidNoCoinPlainText);
        let have = self.coin.filter(|_| short)?;
        let (coin, have) = (crate::describe::coin(price), gm_words::num::coin_in(have));
        Some(say(
            W::SaidNoCoinText,
            &[("coin", (&coin).into()), ("have", (&have).into())],
        ))
    }

    /// The zone answered a wear or a take-off of `item`; as `bought`.
    pub fn worn(
        &mut self,
        hub: &dyn HubApi,
        item: i64,
        result: Result<(), String>,
    ) -> Option<String> {
        if !self.wearing.answered(item) {
            return Some(match result {
                Ok(()) => w(W::UiInventoryLateOk).to_string(),
                Err(why) => say(W::UiInventoryLateNo, &[("why", (&why).into())]),
            });
        }
        // Too soon for the zone, and nothing else: it goes again by itself.
        if self.wear_answered(&result) {
            return None;
        }
        // What the lists say until they are asked again is how it was: worn then, it
        // was taken off.
        let was_worn = self
            .items
            .as_ref()
            .and_then(|l| l.iter().find(|i| i.id == item))
            .is_some_and(|i| i.worn);
        match (result, was_worn) {
            (Ok(()), true) => self.say(w(W::UiInventoryTakenOff), false),
            (Ok(()), false) => self.say(w(W::SaidWearDoneText), false),
            (Err(why), _) => {
                // A refusal is said at the thing it concerns: that thing is picked, and
                // the lines under the grid are its.
                let at = self
                    .items
                    .as_ref()
                    .and_then(|l| l.iter().position(|i| i.id == item));
                self.picked = at.unwrap_or(self.picked);
                self.say(why, true);
            }
        }
        self.refresh(hub);
        None
    }

    /// Take the answers that have come.
    pub(super) fn answers(&mut self, hub: &dyn HubApi) {
        let mut i = 0;
        while i < self.asks.len() {
            let Some(answer) = self.asks[i].2.take() else {
                i += 1;
                continue;
            };
            let (serial, what, _) = self.asks.remove(i);
            let window = match what {
                Ask::Read(List::Stall) => Window::Stall,
                Ask::Change(window, _) => window,
                _ => Window::Pack,
            };
            match (what, answer) {
                (Ask::Read(list), Ok(PlayerResponse::Econ(reply))) => {
                    // An answer older than the one a list was filled from says what was,
                    // not what is.
                    if serial < self.filled[list as usize] {
                        continue;
                    }
                    if self.fill(list, reply) {
                        self.filled[list as usize] = serial;
                        self.old[list as usize] = false;
                    } else {
                        self.say_in(window, w(W::SaidServerTroubleText), true);
                        self.old[list as usize] = true;
                    }
                }
                (Ask::Read(List::Stall), Err(RpcError::Refused(HubError::NotFound))) => {
                    if let Some(stall) = &mut self.stall {
                        stall.listings = Some(Vec::new());
                        stall.picked = NONE;
                    }
                    self.filled[List::Stall as usize] = serial;
                    self.say_in(window, w(W::UiStallClosed), true);
                }
                (Ask::Read(list), Err(e)) => {
                    // What the screen shows of this list may be old now. The word of
                    // what was done stays; a session that ended is said, since nothing
                    // will work until it is mended.
                    self.old[list as usize] = true;
                    if matches!(e, RpcError::Refused(HubError::Unauthorized)) {
                        self.say_in(window, w(W::UiLoginErrorSessionOver), true);
                    } else if self.notice.is_empty() {
                        self.say_in(window, Self::words(&e), true);
                    }
                }
                (Ask::Read(list), Ok(_)) => self.old[list as usize] = true,
                (Ask::Bar, Ok(PlayerResponse::Econ(PlayerEconReply::Bar(cells)))) => {
                    // (Cells arranged since and not sent yet are what is shown.)
                    if serial >= self.bar_filled && self.bar_wanted.is_none() {
                        self.bar_filled = serial;
                        self.bar = Some(cells);
                    }
                }
                (Ask::Bar, Ok(_)) => self.say_in(window, w(W::SaidServerTroubleText), true),
                (Ask::Bar, Err(e)) => {
                    if self.notice.is_empty() {
                        self.say_in(window, Self::words(&e), true);
                    }
                }
                (
                    Ask::Change(_, done),
                    Ok(PlayerResponse::Econ(PlayerEconReply::Done | PlayerEconReply::Id(_))),
                ) => {
                    self.say_in(window, done, false);
                    if self.page == Page::Price {
                        self.page = Page::Inventory;
                        self.selling = None;
                    }
                    self.refresh(hub);
                }
                (
                    Ask::Change(..),
                    Err(RpcError::Refused(HubError::NotFound | HubError::Unauthorized)),
                ) => {
                    // What was acted on is not where this screen had it (it was moved, or
                    // sold, from somewhere else): the lists say what is.
                    let why = match self.page {
                        Page::Price => W::UiStallNoStall,
                        _ => W::SaidWearNotThereText,
                    };
                    self.say_in(window, w(why), true);
                    self.refresh(hub);
                }
                (Ask::Change(..), Ok(_)) => self.say_in(window, w(W::SaidServerTroubleText), true),
                // No room where it was sent: the storage's from the inventory, the
                // stall's from the price, the inventory's from anywhere else.
                (Ask::Change(..), Err(RpcError::Refused(HubError::Full))) => {
                    let why = match self.page {
                        Page::Inventory => W::SaidStorageFullText,
                        Page::Price => W::UiStallFull,
                        _ => W::SaidBagFullText,
                    };
                    self.say_in(window, w(why), true);
                }
                (Ask::Change(..), Err(e)) => self.say_in(window, Self::words(&e), true),
            }
        }
        // The item a price was being named for is gone: there is nothing to name one for.
        if self.page == Page::Price && self.selling_item().is_none() && self.items.is_some() {
            self.page = Page::Inventory;
            self.selling = None;
            self.say(w(W::SaidWearNotThereText), true);
        }
    }

    /// Put an answer into its list; `false` when it is not an answer to that question.
    pub(super) fn fill(&mut self, list: List, reply: PlayerEconReply) -> bool {
        match (list, reply) {
            (List::Inventory, PlayerEconReply::Holder { coin, items }) => {
                let was = self
                    .items
                    .as_ref()
                    .and_then(|l| l.get(self.picked))
                    .map(|i| i.id);
                keep(&items, &mut self.picked, was, |i| i.id);
                self.coin = Some(coin);
                self.items = Some(items);
            }
            (List::Storage, PlayerEconReply::Holder { items, .. }) => {
                let was = self
                    .stored
                    .as_ref()
                    .and_then(|l| l.get(self.stored_picked))
                    .map(|i| i.id);
                keep(&items, &mut self.stored_picked, was, |i| i.id);
                self.stored = Some(items);
            }
            (
                List::Stall,
                PlayerEconReply::Listings {
                    owner,
                    mine,
                    listings,
                },
            ) => {
                let Some(stall) = &mut self.stall else {
                    return true;
                };
                let was = stall
                    .listings
                    .as_ref()
                    .and_then(|l| l.get(stall.picked))
                    .map(|l| l.id);
                keep(&listings, &mut stall.picked, was, |l| l.id);
                stall.owner = owner;
                stall.mine = mine;
                stall.listings = Some(listings);
            }
            _ => return false,
        }
        true
    }

    /// A refusal in a person's words (`goods::refusal`). Nobody but the session's own
    /// character is asked for here: who may not ask is logged out.
    pub(crate) fn words(e: &RpcError) -> String {
        match e {
            RpcError::Refused(HubError::Unauthorized) => w(W::UiLoginErrorSessionOver).to_string(),
            e => goods::refusal(e),
        }
    }
}
