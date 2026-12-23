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

    pub(super) fn say(&mut self, text: impl Into<String>, bad: bool) {
        self.notice = text.into();
        self.bad = bad;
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
                Ok(()) => "an earlier purchase went through".to_string(),
                Err(why) => format!("an earlier purchase did not: {why}"),
            });
        }
        match result {
            Ok(()) => self.say("bought: it is in the inventory", false),
            Err(why) => self.say(why, true),
        }
        self.refresh(hub);
        None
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
                Ok(()) => "what is worn changed".to_string(),
                Err(why) => format!("what is worn did not change: {why}"),
            });
        }
        match result {
            Ok(()) => self.say("done", false),
            Err(why) => self.say(why, true),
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
                        self.say("the hub answered something else", true);
                        self.old[list as usize] = true;
                    }
                }
                (Ask::Read(List::Stall), Err(RpcError::Refused(HubError::NotFound))) => {
                    if let Some(stall) = &mut self.stall {
                        stall.listings = Some(Vec::new());
                        stall.picked = NONE;
                    }
                    self.filled[List::Stall as usize] = serial;
                    self.say("this stall has closed", true);
                }
                (Ask::Read(list), Err(e)) => {
                    // What the screen shows of this list may be old now. The word of
                    // what was done stays; a session that ended is said, since nothing
                    // will work until it is mended.
                    self.old[list as usize] = true;
                    if matches!(e, RpcError::Refused(HubError::Unauthorized)) {
                        self.say("the session has ended: leave and log in again", true);
                    } else if self.notice.is_empty() {
                        self.say(Self::words(&e), true);
                    }
                }
                (Ask::Read(list), Ok(_)) => self.old[list as usize] = true,
                (Ask::Bar, Ok(PlayerResponse::Econ(PlayerEconReply::Bar(cells)))) => {
                    if serial >= self.bar_filled {
                        self.bar_filled = serial;
                        self.bar = Some(cells);
                    }
                }
                (Ask::Bar, Ok(_)) => self.say("the hub answered something else", true),
                (Ask::Bar, Err(e)) => {
                    if self.notice.is_empty() {
                        self.say(Self::words(&e), true);
                    }
                }
                (
                    Ask::Change(done),
                    Ok(PlayerResponse::Econ(PlayerEconReply::Done | PlayerEconReply::Id(_))),
                ) => {
                    self.say(done, false);
                    if self.page == Page::Price {
                        self.page = Page::Inventory;
                        self.selling = None;
                    }
                    self.refresh(hub);
                }
                (
                    Ask::Change(_),
                    Err(RpcError::Refused(HubError::NotFound | HubError::Unauthorized)),
                ) => {
                    // What was acted on is not where this screen had it (it was moved, or
                    // sold, from somewhere else): the lists say what is.
                    let why = match self.page {
                        Page::Price => "you have no open stall here to sell at",
                        _ => "it is not there any more",
                    };
                    self.say(why, true);
                    self.refresh(hub);
                }
                (Ask::Change(_), Ok(_)) => self.say("the hub answered something else", true),
                (Ask::Change(_), Err(e)) => self.say(Self::words(&e), true),
            }
        }
        // The item a price was being named for is gone: there is nothing to name one for.
        if self.page == Page::Price && self.selling_item().is_none() && self.items.is_some() {
            self.page = Page::Inventory;
            self.selling = None;
            self.say("it is not there any more", true);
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

    /// A refusal in a person's words.
    pub(crate) fn words(e: &RpcError) -> String {
        match e {
            RpcError::Refused(HubError::Invalid(why)) => why.clone(),
            RpcError::Refused(HubError::Full) => "there is no room for it".to_string(),
            RpcError::Refused(HubError::Busy) => "the hub is busy: try again".to_string(),
            RpcError::Refused(HubError::Unauthorized) => {
                "the session has ended: leave and log in again".to_string()
            }
            other => other.to_string(),
        }
    }
}
