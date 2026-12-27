//! What a character owns and what a stall sells (ITEMS.md 6): the inventory, the account's
//! storage, the price of a thing put up for sale, and the stall the body stands at.
//! Everything on these screens is the hub's word: what an item is, where it is worn and
//! what it does arrive with it in words, and the screens work nothing out. Buying and
//! wearing are said to the zone, which knows where the body stands and whether it is in a
//! fight.
//!
//! Three rules hold on every page (PLAN.md 6):
//! - A list is asked for when its page opens and after something the person did, and at no
//!   other time: what is on the screen does not move under the pointer.
//! - What is picked is picked by what it is (an item's id, a listing's id). When that is
//!   gone, nothing is picked, and no button acts until the person picks again: nothing
//!   takes a vanished thing's place by standing in its row.
//! - Nothing is said that the hub did not say: a list that has not been answered is not
//!   an empty list.

use crate::id;
use gm_words::{W, say, w};

use gm_hub_proto::player::{PlayerEcon, PlayerEconReply, PlayerRequest, PlayerResponse};
use gm_hub_proto::protocol::{
    CharacterId, HubError, ItemSummary, ListingSummary, PLACE_NAMES, PLACE_NONE, PLACE_OFF,
    SessionId, place_index,
};
use web_time::{Duration, Instant};

use crate::character::{GearEvents, GearFacts};
use crate::goods::{self, carried, compared, facts, fit, item_name, kind, line, slot_name, title};
use crate::hub::{Answer, HubApi, Pending, RpcError};
use crate::ui::{self, Canvas, Column, Field, Id, Key, NONE, Rect, SlotMark, SlotThing, Ui};

mod items;
pub use items::*;
mod asks;
mod inventory;
mod pack;
pub use pack::Hands;
mod stall;
mod storage;
mod wants;
use wants::{Want, Wants};

/// A colour for each unit of coin (ECONOMY.md 2: silver and gold, nothing smaller).
pub const GOLD: [f32; 4] = crate::ui::palette::GOLD;
pub const SILVER: [f32; 4] = crate::ui::palette::SILVER;

/// Silver in a gold.
pub const SILVER_PER_GOLD: i64 = 100;

/// The most a price may be, in silver (the hub's own limit: a hundred million gold).
const MAX_PRICE: i64 = 10_000_000_000;
/// The slots a grid draws (ECONOMY.md 3: what a holder has room for).
const INVENTORY_SLOTS: usize = 24;
const STORAGE_SLOTS: usize = 60;
const STALL_SLOTS: usize = 12;
/// The zone takes one request of a kind from a player in a second; and one it never
/// answers is given up after `PATIENCE`.
const ZONE_GAP: Duration = Duration::from_millis(1100);
const PATIENCE: Duration = Duration::from_secs(12);
/// How long after a stack of the bar was spent the inventory is asked for again: the hub
/// hears of it from the zone.
const SPENT_LOOK: Duration = Duration::from_millis(900);
/// What stands beside the inventory's window (`Bag::frame_with`): drawn with what the
/// inventory knows of the gear and the left edge of its window when that is up.
pub type Beside<'b, C> =
    &'b mut dyn FnMut(&mut Ui<'_, C>, GearFacts<'_>, Option<f32>) -> GearEvents;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Inventory,
    Storage,
    Price,
    Stall,
}

impl Page {
    /// The name a UI script waits for (CLIENT.md 9).
    pub fn name(self) -> &'static str {
        match self {
            Page::Inventory => "inventory",
            Page::Storage => "storage",
            Page::Price => "price",
            Page::Stall => "stall",
        }
    }
}

/// What the app must say to the zone after a frame of these screens.
#[derive(Clone, Debug, PartialEq)]
pub enum BagAction {
    None,
    Close,
    /// Buy this listing of the stall the body stands at, at the price shown (ITEMS.md 5).
    Buy {
        stall: i64,
        listing: i64,
        price: i64,
    },
    /// Put this item of the inventory on, or take it off (ITEMS.md 2).
    Wear {
        item: i64,
    },
    /// Put it on in a named place (`PLACE_*`): a sword into the left hand.
    WearIn {
        item: i64,
        place: u8,
    },
    TakeOff {
        item: i64,
    },
    /// Use one of the stack on this cell of the bar (0-based), as its key does.
    Use {
        cell: usize,
    },
    /// Show what is worn: my character's window on its gear (the inventory's own
    /// button, and a wearable thing dragged out of the grid).
    Gear,
}

/// The three lists the hub is asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum List {
    Inventory = 0,
    Storage = 1,
    Stall = 2,
}

/// What the hub was asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ask {
    Read(List),
    /// The item bar (LOOK.md 3.2): the four cells' templates.
    Bar,
    /// Something that changes what is where; what to say when it is done.
    Change(Window, &'static str),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Window {
    Pack,
    Stall,
}

#[derive(Default)]
pub struct Spent {
    counts: Option<[u16; gm_core::sim::BAR_CELLS]>,
    last: Option<Instant>,
}

impl Spent {
    pub fn saw(&mut self, counts: [u16; gm_core::sim::BAR_CELLS], now: Instant) -> Option<Instant> {
        if self.counts.replace(counts).is_some_and(|was| was != counts) {
            self.last = Some(now);
        }
        self.last
    }
}

struct Stall {
    id: i64,
    owner: String,
    /// The face of who keeps it, when the bundle has it.
    face: Option<String>,
    mine: bool,
    /// `None` until the hub has said.
    listings: Option<Vec<ListingSummary>>,
    picked: usize,
}

/// A request the zone has yet to answer: what it was about, and when the last of its kind
/// was made.
#[derive(Default)]
pub(crate) struct Asked {
    waiting: Option<i64>,
    at: Option<Instant>,
}

impl Asked {
    /// The zone would take another now.
    pub(crate) fn free(&self, now: Instant) -> bool {
        self.waiting.is_none()
            && self
                .at
                .is_none_or(|at| now.saturating_duration_since(at) > ZONE_GAP)
    }

    pub(crate) fn begin(&mut self, about: i64, now: Instant) {
        self.waiting = Some(about);
        self.at = Some(now);
    }

    /// The zone never answered: `true` once, when the waiting is given up.
    pub(crate) fn gave_up(&mut self, now: Instant) -> bool {
        let late = self.waiting.is_some()
            && self
                .at
                .is_some_and(|at| now.saturating_duration_since(at) > PATIENCE);
        if late {
            self.waiting = None;
        }
        late
    }

    /// An answer about `about` came: `true` when it is the one waited for.
    pub(crate) fn waiting(&self) -> bool {
        self.waiting.is_some()
    }

    pub(crate) fn answered(&mut self, about: i64) -> bool {
        let mine = self.waiting == Some(about);
        if mine {
            self.waiting = None;
        }
        mine
    }
}

pub struct Bag {
    pub page: Page,
    /// The inventory's own window is shown. Hidden, the inventory still keeps the hub's
    /// list for my character's window, which stands beside it (CLIENT.md 4.5): whoever
    /// holds the two decides when neither is up.
    pub show_grid: bool,
    session: SessionId,
    character: CharacterId,
    /// `None` until the hub has said.
    coin: Option<i64>,
    items: Option<Vec<ItemSummary>>,
    picked: usize,
    stored: Option<Vec<ItemSummary>>,
    stored_picked: usize,
    stall: Option<Stall>,
    /// The item a price is being named for.
    selling: Option<i64>,
    /// The price being named: gold, silver.
    price: [String; 2],
    /// What the hub has been asked and has not answered, each with its number.
    asks: Vec<(u32, Ask, Pending<Answer>)>,
    serial: u32,
    /// The number of the newest answer each list was filled from: an older answer that
    /// arrives later is not taken.
    filled: [u32; 3],
    /// A list could not be asked for again after something changed: what it shows may be
    /// old, and nothing acts on it.
    old: [bool; 3],
    notice: String,
    said_in: Window,
    /// The notice is a refusal.
    bad: bool,
    notice_ends: Option<Instant>,
    buying: Asked,
    wearing: Asked,
    now: Instant,
    /// The item bar (LOOK.md 3.2, ITEMS.md 4): the template on each cell; `None` until
    /// the hub has said. Shown as a row of slots under the grid; a stack dragged onto one
    /// sets it, a cell dragged into the grid empties it, two cells swap.
    bar: Option<Vec<Option<String>>>,
    bar_filled: u32,
    /// Whose keys and hands (`Wearer::hands`), as the last frame was told.
    hands: Hands,
    /// The wears and take-offs asked for faster than the zone takes them (`wants.rs`).
    wants: Wants,
    /// The bar's cells as last arranged, while the hub could not be told yet.
    bar_wanted: Option<Vec<Option<String>>>,
    /// The bar's count changed: the inventory is asked for again at this time, when the
    /// zone has had the time to tell the hub.
    look_again: Option<Instant>,
    last_look: Option<Instant>,
    opened: Instant,
    spent: Option<Instant>,
    room_beside: bool,
}

impl Bag {
    fn new(page: Page, session: SessionId, character: CharacterId, now: Instant) -> Bag {
        Bag {
            page,
            show_grid: true,
            session,
            character,
            coin: None,
            items: None,
            picked: 0,
            stored: None,
            stored_picked: 0,
            stall: None,
            selling: None,
            price: Default::default(),
            asks: Vec::new(),
            serial: 0,
            filled: [0; 3],
            old: [false; 3],
            notice: String::new(),
            said_in: Window::Pack,
            notice_ends: None,
            bad: false,
            buying: Asked::default(),
            wearing: Asked::default(),
            now,
            bar: None,
            bar_filled: 0,
            hands: Hands::default(),
            wants: Wants::default(),
            bar_wanted: None,
            look_again: None,
            last_look: None,
            opened: now,
            spent: None,
            room_beside: false,
        }
    }

    /// The item bar as this screen last heard it from the hub (LOOK.md 3.2), for the HUD.
    pub fn bar(&self) -> Option<&[Option<String>]> {
        self.bar.as_deref()
    }

    /// The inventory of the character being played: the bag alone.
    pub fn inventory(
        hub: &dyn HubApi,
        session: SessionId,
        character: CharacterId,
        now: Instant,
    ) -> Bag {
        let mut bag = Bag::new(Page::Inventory, session, character, now);
        bag.read(hub, List::Inventory);
        bag.ask(hub, Ask::Bar, PlayerEcon::Bar);
        bag
    }

    /// The name a UI script waits for (CLIENT.md 9): the page's.
    pub fn name(&self) -> &'static str {
        self.page.name()
    }

    /// The list is to be asked for again: what is worn changed without this screen
    /// asking (a change of control style puts other things in the hands, MATRIX.md 25.2).
    /// (Not while this screen waits for the zone's word on a wear of its own, or for
    /// the hub's on a list: then it asks again by itself.)
    pub fn look_again(&mut self) {
        if !self.wearing.waiting() && self.asks.is_empty() {
            self.look_again = Some(self.now);
        }
    }

    pub fn spent(&mut self, at: Instant) {
        if self.spent.replace(at) == Some(at) || at + SPENT_LOOK <= self.opened {
            return;
        }
        self.look_again.get_or_insert(at + SPENT_LOOK);
        self.last_look = Some(at + SPENT_LOOK);
    }

    pub fn hears(&self, key: Key) -> bool {
        match self.page {
            Page::Inventory => true,
            Page::Stall => key == Key::Inventory,
            _ => false,
        }
    }

    pub fn show_or_hide(&mut self) {
        if self.page != Page::Stall || self.room_beside {
            self.show_grid = !self.show_grid;
        }
    }

    /// The stall the body stands at.
    pub fn stall(
        hub: &dyn HubApi,
        session: SessionId,
        character: CharacterId,
        stall: i64,
        owner: &str,
        now: Instant,
    ) -> Bag {
        let mut bag = Bag::new(Page::Stall, session, character, now);
        bag.stall = Some(Stall {
            id: stall,
            owner: owner.to_string(),
            face: None,
            mine: false,
            listings: None,
            picked: 0,
        });
        bag.read(hub, List::Stall);
        bag.read(hub, List::Inventory);
        // (The inventory stands beside the stall, with its bar: `beside_stall`.)
        bag.ask(hub, Ask::Bar, PlayerEcon::Bar);
        bag
    }

    /// The face of who keeps the stall (`app::faces`), for the window's bar.
    pub fn kept_by(mut self, face: Option<String>) -> Bag {
        if let Some(stall) = &mut self.stall {
            stall.face = face;
        }
        self
    }

    fn selling_item(&self) -> Option<&ItemSummary> {
        let id = self.selling?;
        self.items.as_ref()?.iter().find(|i| i.id == id)
    }

    /// One frame. `ui` was begun for `self.page.name()`. `keeps_stall`: the character has
    /// an open stall in this zone, so there is somewhere to sell. `now` is the frame's
    /// time.
    #[allow(dead_code)]
    pub fn frame<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        hub: &dyn HubApi,
        keeps_stall: bool,
        now: Instant,
    ) -> BagAction {
        self.frame_with(
            ui,
            hub,
            keeps_stall,
            now,
            ItemLooks::default(),
            Hands::default(),
            &mut |_, _, _| GearEvents::default(),
        )
    }

    /// The same, with the bundle's pictures, whose hands and keys (the control style and
    /// the platform), and what stands beside the inventory: `beside` is called once a
    /// frame of the inventory's own page, after its window is drawn, with what the hub
    /// said is carried and worn and with the window's left edge when it is up; it draws
    /// my character's window there and hands back what its gear asked for.
    #[allow(clippy::too_many_arguments)]
    pub fn frame_with<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        hub: &dyn HubApi,
        keeps_stall: bool,
        now: Instant,
        looks: ItemLooks<'_>,
        hands: Hands,
        beside: Beside<'_, C>,
    ) -> BagAction {
        self.now = now;
        // The zone takes one request of a kind in a second and may drop what comes
        // sooner; a screen does not wait for ever for an answer that is not coming.
        for (gave_up, window) in [
            (self.buying.gave_up(now), Window::Stall),
            (self.wearing.gave_up(now), Window::Pack),
        ] {
            if gave_up {
                self.say_in(window, w(W::SaidNoAnswerText), true);
            }
        }
        if self.notice_ends.is_some_and(|at| now >= at) {
            self.notice.clear();
            self.notice_ends = None;
        }
        self.hands = hands;
        // Fingers have no keys: no cap is drawn for them (MODES.md 5.6).
        if ui.touch {
            self.hands.platform = crate::keys::Platform::Touch;
        }
        // One of a stack was used a moment ago: how many are left is the hub's to say.
        if self.look_again.is_some_and(|at| now >= at) && self.asks.is_empty() {
            self.look_again = self.last_look.take().filter(|last| *last > now);
            self.read(hub, List::Inventory);
        }
        let action = match self.page {
            Page::Inventory => self.inventory_page(ui, hub, keeps_stall, looks, beside),
            Page::Storage => self.storage_page(ui, hub, looks),
            Page::Price => self.price_page(ui, hub, looks),
            Page::Stall => self.stall_page(ui, hub, looks),
        };
        // Answers are taken when the frame has been drawn: a page changes between two
        // frames, never inside one.
        self.answers(hub);
        action
    }

    /// Nothing is being waited for and every list shown is the hub's latest word: a
    /// button may act on what is on the screen.
    fn ready(&self) -> bool {
        self.asks.is_empty()
            && self.buying.waiting.is_none()
            && self.wearing.waiting.is_none()
            && !self.old.contains(&true)
    }

    /// What there is to say under a list: the last thing said (the answer to what was
    /// done, or why it was not: in the window it was done in), and that a list may be out of
    /// date. `None`: nothing.
    fn said(&self, window: Window) -> Option<(String, ui::Ink)> {
        let waiting = !self.asks.is_empty() || self.buying.waiting() || self.wearing.waiting();
        let here = window == self.where_said();
        let mut said = match waiting || !here {
            true => String::new(),
            false => self.notice.clone(),
        };
        let stale = self.old.contains(&true) && self.asks.is_empty();
        if stale {
            if !said.is_empty() {
                said.push(' ');
            }
            said.push_str(w(W::UiInventoryStale));
        }
        let ink = match (self.bad && here || stale, said.is_empty()) {
            (_, true) => return None,
            (true, _) => ui::Ink::Bad,
            (false, _) => ui::Ink::Good,
        };
        Some((said, ink))
    }

    fn where_said(&self) -> Window {
        match self.page {
            Page::Stall => self.said_in,
            _ => Window::Pack,
        }
    }

    fn unsay(&mut self, window: Window) {
        if window == self.where_said() {
            self.notice.clear();
        }
    }

    /// Why nothing acts on what is shown now: something is being waited for, or a list
    /// may be out of date. `None`: a button may act.
    fn held(&self) -> Option<&'static str> {
        if self.old.contains(&true) && self.asks.is_empty() {
            Some(w(W::UiInventoryStale))
        } else if !self.ready() {
            Some(w(W::UiInventoryWhyWait))
        } else {
            None
        }
    }

    /// What to say where a list's picked thing would be shown, when nothing is: nothing
    /// until the hub has said, that the list is empty, or to pick.
    fn nothing(known: bool, empty: bool, none: W, pick: W) -> pack::Detail {
        match (known, empty) {
            (false, _) => pack::Detail::default(),
            (true, true) => pack::Detail::nothing(w(none)),
            (true, false) => pack::Detail::nothing(w(pick)),
        }
    }
}

#[cfg(test)]
mod tests;
