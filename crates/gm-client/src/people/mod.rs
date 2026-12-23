//! People together (PARTY.md 8): who is here and who is of the party, a trade between two,
//! and the tavern. What a party is, who asked what, and the trade itself are the hub's and
//! the zone's word: these screens work nothing out. Asking somebody into the party,
//! answering, leaving and asking for a trade are said to the zone; the trade's window and
//! the tavern are asked of the hub.
//!
//! The rules of the inventory's screens hold here (ITEMS.md 6): what is picked is picked
//! by what it is, and nothing takes a vanished thing's place; nothing is said that was not
//! said to this client. One list moves by itself, the other's side of a trade: it is the
//! only one that must, and everything on it that the player has not agreed to is marked
//! until they agree.

use crate::id;
use gm_hub_proto::player::{
    HireRow, PlayerEcon, PlayerEconReply, PlayerRequest, PlayerResponse, TavernRow,
};
use gm_hub_proto::protocol::{
    CharacterId, HubError, ItemSummary, PLACE_NONE, SessionId, TRADE_CANCELLED, TRADE_COMMITTED,
    TRADE_OPEN, TradeOffer,
};
use gm_net::control::FromClient;
use web_time::{Duration, Instant};

use crate::bag::{coin_fields, coin_parts, coin_row, headline, keep, name, silver_of};
use crate::font::ADVANCE;
use crate::front::PANEL_UNITS;
use crate::hub::{Answer, HubApi, Pending, RpcError};
use crate::ui::{self, Canvas, Column, Id, Key, NONE, Rect, RowMark, SlotMark, SlotThing, Ui};

mod social;
use social::*;
mod answers;
mod page;
mod tavern;
mod trade;

/// The zone takes one request about the party from a player in a second.
const ZONE_GAP: Duration = Duration::from_millis(1100);
/// An invitation waits a minute, a request to trade half of one (PARTY.md 11).
const INVITE_LIFE: Duration = Duration::from_secs(60);
const TRADE_ASK_LIFE: Duration = Duration::from_secs(gm_net::control::TRADE_ASK_SECS);
/// The trade window asks for the trade this often, and a view older than `STALE` arms
/// nothing; an offer must have been on this screen for `LOOK` before it can be accepted.
const POLL: Duration = Duration::from_secs(1);
const STALE: Duration = Duration::from_secs(2);
const LOOK: Duration = Duration::from_secs(3);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    People,
    Trade,
    Tavern,
}

impl Page {
    /// The name a UI script waits for (CLIENT.md 9).
    pub fn name(self) -> &'static str {
        match self {
            Page::People => "people",
            Page::Trade => "trade",
            Page::Tavern => "tavern",
        }
    }
}

/// What the app must do after a frame of these screens.
#[derive(Clone, Debug, PartialEq)]
pub enum PeopleAction {
    None,
    Close,
    /// Said to the zone (PARTY.md 4).
    Zone(FromClient),
    /// Open the chat line at a whisper to this name.
    Whisper(String),
}

/// Somebody asked something of this player.
#[derive(Clone, Debug, PartialEq)]
pub struct Ask {
    pub from: String,
    /// A request to trade, by this body; otherwise an invitation to a party.
    pub trade: Option<u32>,
    pub at: Instant,
}

/// What the zone has said of other people, kept while a zone is played.
#[derive(Default)]
pub struct Social {
    /// The party as the hub has it: its members by name, the leader first; nobody: none.
    pub party: Vec<String>,
    pub asks: Vec<Ask>,
    /// When the zone was last asked something about the party or a trade: it takes one a
    /// second, whichever page (or the chat line) the asking came from.
    pub asked: Option<Instant>,
}

/// Somebody whose body is in this zone.
#[derive(Clone, Debug, PartialEq)]
pub struct Here {
    pub body: u32,
    pub name: String,
    /// Within reach for a trade (the rule the zone decides with).
    pub near: bool,
}

/// What the hub was asked.
#[derive(Clone, Debug, PartialEq)]
enum What {
    View,
    Inventory,
    /// A change of the trade; what to say when it is done.
    Change(&'static str),
    /// An accept of this version, and the other's offer as it was shown then.
    Accept(TradeOffer),
    Tavern,
    Hires,
    Listed,
    /// A hire, a listing, a dismissal; what to say when it is done.
    Tavernly(&'static str),
}

/// A trade as the hub last showed it.
#[derive(Clone, Debug, PartialEq)]
struct Shown {
    state: u8,
    version: i32,
    wait_ms: u32,
    together: bool,
    mine: TradeOffer,
    theirs: TradeOffer,
}

struct Trade {
    id: i64,
    with: String,
    shown: Option<Shown>,
    /// When the last view came, and when one was last asked for.
    seen_at: Option<Instant>,
    asked_at: Option<Instant>,
    /// The version on the screen, and since when.
    version_since: Option<(i32, Instant)>,
    /// The other's offer as this player last accepted it: nothing, until they have.
    agreed: TradeOffer,
    /// This player has accepted at least once: before that everything the other offers
    /// is new, and "changed" is no word for it.
    agreed_once: bool,
    /// The other's offer as it was when Accept last armed (looked at for three seconds):
    /// what differs from it is "changed", not merely "new", and the lines say so.
    looked: Option<(i32, TradeOffer)>,
    /// The hub's last word is about a change this player made, whose version is still to
    /// be seen: that version does not clear it (the one after it does).
    own_word: bool,
    inventory: Option<Vec<ItemSummary>>,
    /// Picked in: this player's offer, the other's, the inventory.
    picked: [usize; 3],
    /// The list a row was last picked in: what the line under the lists tells of.
    told: usize,
    coin: [String; 2],
    /// How it ended, when it has.
    over: Option<&'static str>,
}

#[derive(Default)]
struct Tavern {
    list: Option<Vec<TavernRow>>,
    hires: Option<Vec<HireRow>>,
    /// The price this character is listed at (`Some(0)`: it is not).
    listed: Option<i64>,
    picked: usize,
    hired: usize,
    price: [String; 2],
}

pub struct People {
    pub page: Page,
    session: SessionId,
    character: CharacterId,
    /// The rows of the people page, in the places they keep while it is up.
    rows: Vec<String>,
    picked: usize,
    trade: Option<Trade>,
    tavern: Tavern,
    asks: Vec<(What, Pending<Answer>)>,
    notice: String,
    bad: bool,
    now: Instant,
}

fn nothing_offered() -> TradeOffer {
    TradeOffer {
        coin: 0,
        accepted: false,
        items: Vec::new(),
    }
}

/// A refusal in a person's words.
fn words(e: &RpcError) -> String {
    match e {
        RpcError::Refused(HubError::Invalid(why)) => why.clone(),
        RpcError::Refused(HubError::Cooldown) => {
            "the offer has just changed: look at it first".to_string()
        }
        RpcError::Refused(HubError::Insufficient) => "not enough coin".to_string(),
        RpcError::Refused(HubError::Full) => "there is no room for it".to_string(),
        RpcError::Refused(HubError::Busy) => "the hub is busy: try again".to_string(),
        RpcError::Refused(HubError::NotFound) => "it is not there any more".to_string(),
        RpcError::Refused(HubError::Unauthorized) => {
            "that is not yours to do from here".to_string()
        }
        other => other.to_string(),
    }
}

/// How long until a unix time, in words.
fn until(ends_at: u64, unix: u64) -> String {
    let secs = ends_at.saturating_sub(unix);
    match secs {
        0 => "ending".to_string(),
        s if s < 3600 => format!("{} min", (s / 60).max(1)),
        s => format!("{} h {} min", s / 3600, s % 3600 / 60),
    }
}

impl People {
    fn new(page: Page, session: SessionId, character: CharacterId, now: Instant) -> People {
        People {
            page,
            session,
            character,
            rows: Vec::new(),
            picked: NONE,
            trade: None,
            tavern: Tavern::default(),
            asks: Vec::new(),
            notice: String::new(),
            bad: false,
            now,
        }
    }

    /// The people of this zone and of the party.
    pub fn here(session: SessionId, character: CharacterId, now: Instant) -> People {
        People::new(Page::People, session, character, now)
    }

    /// Whether this is the window of that trade.
    pub fn trading(&self, trade: i64) -> bool {
        self.page == Page::Trade && self.trade.as_ref().is_some_and(|t| t.id == trade)
    }

    /// The window of a trade the zone said the hub opened.
    pub fn trade(
        hub: &dyn HubApi,
        session: SessionId,
        character: CharacterId,
        trade: i64,
        with: String,
        now: Instant,
    ) -> People {
        let mut p = People::new(Page::Trade, session, character, now);
        p.trade = Some(Trade {
            id: trade,
            with,
            shown: None,
            seen_at: None,
            asked_at: None,
            version_since: None,
            agreed: nothing_offered(),
            agreed_once: false,
            looked: None,
            own_word: false,
            inventory: None,
            picked: [NONE; 3],
            told: 2,
            coin: Default::default(),
            over: None,
        });
        p.ask(hub, What::Inventory, PlayerEcon::Inventory);
        p
    }

    fn ask(&mut self, hub: &dyn HubApi, what: What, op: PlayerEcon) {
        let req = PlayerRequest::Econ {
            session: self.session,
            character: self.character,
            op,
        };
        self.asks.push((what, hub.call(req)));
    }

    fn say(&mut self, text: impl Into<String>, bad: bool) {
        self.notice = text.into();
        self.bad = bad;
    }

    /// Something other than a look at the trade is being waited for.
    fn busy(&self) -> bool {
        self.asks.iter().any(|(what, _)| *what != What::View)
    }

    /// One frame. `ui` was begun for `self.page.name()`. `hub`: there is one to ask.
    /// `me`: the player's own name. `here`: the other people of the zone. `word`: what the
    /// zone last said to this player, a moment ago (its answer to this page's buttons).
    /// `unix`: the wall clock, in seconds.
    #[allow(clippy::too_many_arguments)]
    #[allow(clippy::too_many_arguments, dead_code)]
    pub fn frame<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        hub: Option<&dyn HubApi>,
        me: &str,
        social: &mut Social,
        here: &[Here],
        word: Option<&str>,
        now: Instant,
        unix: u64,
    ) -> PeopleAction {
        self.frame_with(
            ui,
            hub,
            me,
            social,
            here,
            word,
            now,
            unix,
            crate::bag::ItemLooks::default(),
        )
    }

    /// The same, with the bundle's pictures (LOOK.md 4).
    #[allow(clippy::too_many_arguments)]
    pub fn frame_with<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        hub: Option<&dyn HubApi>,
        me: &str,
        social: &mut Social,
        here: &[Here],
        word: Option<&str>,
        now: Instant,
        unix: u64,
        looks: crate::bag::ItemLooks<'_>,
    ) -> PeopleAction {
        self.now = now;
        social.forget(now);
        let action = match (self.page, hub) {
            (Page::People, _) => self.people_page(ui, hub, me, social, here, word),
            (Page::Trade, Some(hub)) => self.trade_page(ui, hub, looks),
            (Page::Tavern, Some(hub)) => self.tavern_page(ui, hub, unix),
            (_, None) => PeopleAction::Close,
        };
        // Answers are taken when the frame has been drawn: a page changes between two
        // frames, never inside one.
        if let Some(hub) = hub {
            self.answers(hub);
        }
        action
    }

    /// The two lines under the lists: what is being waited for, or the last thing said.
    fn notice_lines<C: Canvas>(&self, ui: &mut Ui<'_, C>, r: Rect) {
        let (text, color) = if self.busy() {
            ("asking the hub", ui::FAINT)
        } else if self.bad {
            (self.notice.as_str(), ui::WARN)
        } else {
            (self.notice.as_str(), ui::TEXT)
        };
        if !text.is_empty() {
            ui.paragraph(r, color, text);
        }
    }

    // ---------- the people of the zone and of the party ----------
}

#[cfg(test)]
mod tests;
