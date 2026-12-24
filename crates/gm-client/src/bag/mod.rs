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
    CharacterId, HubError, ItemSummary, ListingSummary, PLACE_ACCESSORY, PLACE_ARMOUR, PLACE_HEAD,
    PLACE_LEGS, PLACE_NAMES, PLACE_NONE, PLACE_OFF, PLACE_WEAPON, SessionId, place_index,
};
use web_time::{Duration, Instant};

use crate::font::ADVANCE;
use crate::front::PANEL_UNITS;
use crate::hub::{Answer, HubApi, Pending, RpcError};
use crate::ui::{self, Canvas, Column, Field, Id, Key, NONE, Rect, SlotMark, SlotThing, Ui};

mod items;
pub use items::*;
mod words;
pub(crate) use words::*;
mod asks;
mod inventory;
mod pack;
pub use pack::Hands;
mod stall;
mod storage;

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
/// What a row has room for of a price: the units that do not fit are in the line under
/// the list, and the row says that there are more.
const PRICE_CHARS: usize = 14;
/// The equipment's panel, in units (EQUIPMENT.md 4): the body between two columns of
/// places, `EQUIP_ROWS` slots tall. (The inventory's own window is `pack::PACK_W`.)
pub const EQUIP_UNITS: f32 = 300.0;
/// The character sheet's stats panel (EQUIPMENT.md 4.6), beside the equipment.
pub const STATS_UNITS: f32 = 200.0;
const EQUIP_ROWS: f32 = 6.0;

/// Who wears it (EQUIPMENT.md 4.1): the name over the body, the class line under it
/// (`showcase::short_ribbon`) and the class alone for a panel the line does not fit,
/// from the character being played; empty where nothing is known.
#[derive(Clone, Copy, Debug, Default)]
pub struct Wearer<'a> {
    pub name: &'a str,
    pub ribbon: &'a str,
    pub class: &'a str,
    /// The character sheet's rows (EQUIPMENT.md 4.6): name and value, the attributes
    /// then everything they come to, as `character::stat_rows` lists them; empty where
    /// nothing is known.
    pub stats: &'a [(String, String)],
    /// Its control style and the platform it is played on: the keys' caps, and the
    /// sentence for a weapon its hands cannot use.
    pub hands: Hands,
}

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
    Change(&'static str),
}

struct Stall {
    id: i64,
    owner: String,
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
    /// The inventory's two panels (EQUIPMENT.md 4): the bag's grid and the equipment,
    /// each shown or hidden on its own; neither shown, the screen closes.
    pub show_grid: bool,
    pub show_equip: bool,
    /// The character sheet's stats (EQUIPMENT.md 4.6), a third panel beside the equipment.
    pub show_stats: bool,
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
    /// The notice is a refusal.
    bad: bool,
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
    /// A stack was used from here: the inventory is asked for again at this time, when
    /// the zone has had the time to take one off it.
    look_again: Option<Instant>,
}

impl Bag {
    fn new(page: Page, session: SessionId, character: CharacterId, now: Instant) -> Bag {
        Bag {
            page,
            show_grid: true,
            show_equip: false,
            show_stats: false,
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
            bad: false,
            buying: Asked::default(),
            wearing: Asked::default(),
            now,
            bar: None,
            bar_filled: 0,
            hands: Hands::default(),
            look_again: None,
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

    /// The equipment of the character being played, alone (EQUIPMENT.md 4): the same
    /// screen with the bag's grid hidden.
    pub fn equipment(
        hub: &dyn HubApi,
        session: SessionId,
        character: CharacterId,
        now: Instant,
    ) -> Bag {
        let mut bag = Bag::inventory(hub, session, character, now);
        bag.show_grid = false;
        bag.show_equip = true;
        bag
    }

    /// The character sheet (EQUIPMENT.md 4.6): the equipment with every stat beside it,
    /// the bag's grid hidden.
    pub fn sheet(
        hub: &dyn HubApi,
        session: SessionId,
        character: CharacterId,
        now: Instant,
    ) -> Bag {
        let mut bag = Bag::equipment(hub, session, character, now);
        bag.show_stats = true;
        bag
    }

    /// The name a UI script waits for (CLIENT.md 9): the page's, `sheet` for the
    /// inventory with the stats up and the bag's grid hidden, else `equipment` for the
    /// inventory with the grid hidden.
    pub fn name(&self) -> &'static str {
        match self.page {
            Page::Inventory if !self.show_grid && self.show_stats => "sheet",
            Page::Inventory if !self.show_grid => "equipment",
            page => page.name(),
        }
    }

    /// Something is still shown: the screen stays.
    fn shows(&self) -> bool {
        self.show_grid || self.show_equip || self.show_stats
    }

    /// `C` while the inventory is up: the stats shown or hidden; as `toggle_grid`.
    pub fn toggle_stats(&mut self) -> bool {
        self.show_stats = !self.show_stats;
        self.shows()
    }

    /// `I` while the inventory is up: the bag's grid shown or hidden. `false`: nothing
    /// is shown any more, and the screen should close.
    pub fn toggle_grid(&mut self) -> bool {
        self.show_grid = !self.show_grid;
        self.shows()
    }

    /// `O` while the inventory is up: the equipment shown or hidden; as `toggle_grid`.
    pub fn toggle_equip(&mut self) -> bool {
        self.show_equip = !self.show_equip;
        self.shows()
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
            mine: false,
            listings: None,
            picked: 0,
        });
        bag.read(hub, List::Stall);
        bag.read(hub, List::Inventory);
        bag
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
            Wearer::default(),
        )
    }

    /// The same, with the bundle's pictures and who wears it.
    pub fn frame_with<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        hub: &dyn HubApi,
        keeps_stall: bool,
        now: Instant,
        looks: ItemLooks<'_>,
        wearer: Wearer<'_>,
    ) -> BagAction {
        self.now = now;
        // The zone takes one request of a kind in a second and may drop what comes
        // sooner; a screen does not wait for ever for an answer that is not coming.
        if self.buying.gave_up(now) || self.wearing.gave_up(now) {
            self.say(w(W::SaidNoAnswerText), true);
        }
        self.hands = wearer.hands;
        // Fingers have no keys: no cap is drawn for them (MODES.md 5.6).
        if ui.touch {
            self.hands.platform = crate::keys::Platform::Touch;
        }
        // One of a stack was used a moment ago: how many are left is the hub's to say.
        if self.look_again.is_some_and(|at| now >= at) && self.asks.is_empty() {
            self.look_again = None;
            self.read(hub, List::Inventory);
        }
        let action = match self.page {
            Page::Inventory => self.inventory_page(ui, hub, keeps_stall, looks, wearer),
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
    /// done, or why it was not), and that a list may be out of date. `None`: nothing.
    fn said(&self) -> Option<(String, ui::Ink)> {
        let waiting = !self.asks.is_empty() || self.buying.waiting() || self.wearing.waiting();
        let mut said = match waiting {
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
        let ink = match (self.bad || stale, said.is_empty()) {
            (_, true) => return None,
            (true, _) => ui::Ink::Bad,
            (false, _) => ui::Ink::Good,
        };
        Some((said, ink))
    }

    /// The same as two lines of the equipment's panel (EQUIPMENT.md 4), which is drawn as
    /// it was until the character's window takes it.
    fn notice_lines<C: Canvas>(&self, ui: &mut Ui<'_, C>, r: Rect) {
        // (Two lines there: what was said, or failing that that the list may be out of
        // date, never both.)
        let said = match self.said() {
            Some((_, ink)) if !self.notice.is_empty() => Some((self.notice.clone(), ink)),
            other => other,
        };
        if let Some((said, ink)) = said {
            ui.paragraph(r, ui::ink_of(ink, ui::Ground::Wood), &said);
        }
    }

    /// `label`, then an amount of coin in its colours (nothing while it is not known).
    /// (The smithy's and the trade window's, in the words they had: `2 g 15 s`.)
    pub(crate) fn purse<C: Canvas>(ui: &mut Ui<'_, C>, r: Rect, label: &str, coin: Option<i64>) {
        ui.label(r.x, r.y, 0.0, ui::FAINT, label);
        if let Some(coin) = coin {
            let x = r.x + ui.text_width(label) + 2.0 * ADVANCE * ui.scale;
            ui.coins(x, r.y, &coin_parts(coin));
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
