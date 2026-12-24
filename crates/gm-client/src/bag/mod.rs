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
mod asks;
mod inventory;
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
/// The two panels of the inventory, in units (EQUIPMENT.md 4): the bag, and the
/// equipment with the body between two columns of places, `EQUIP_ROWS` slots tall.
pub const BAG_UNITS: f32 = 300.0;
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
        if self.buying.gave_up(now) {
            self.say("the keeper did not answer: try again", true);
        }
        if self.wearing.gave_up(now) {
            self.say("the zone did not answer: try again", true);
        }
        let action = match self.page {
            Page::Inventory => self.inventory_page(ui, hub, keeps_stall, looks, wearer),
            Page::Storage => self.storage_page(ui, hub, looks),
            Page::Price => self.price_page(ui, hub),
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

    /// The two lines under the lists: what is being waited for or the last thing said,
    /// and that a list may be old.
    fn notice_lines<C: Canvas>(&self, ui: &mut Ui<'_, C>, r: Rect) {
        let (text, color) = if self.buying.waiting.is_some() {
            ("asking the keeper", ui::FAINT)
        } else if self.wearing.waiting.is_some() {
            ("asking the zone", ui::FAINT)
        } else if !self.asks.is_empty() {
            ("asking the hub", ui::FAINT)
        } else if self.bad {
            (self.notice.as_str(), ui::WARN)
        } else {
            (self.notice.as_str(), ui::TEXT)
        };
        let mut said = text.to_string();
        if self.old.contains(&true) && self.asks.is_empty() {
            if !said.is_empty() {
                said.push_str(". ");
            }
            said.push_str("This may be old: close it and look again");
        }
        if !said.is_empty() {
            ui.paragraph(r, color, &said);
        }
    }

    /// `label`, then an amount of coin in its colours (nothing while it is not known).
    pub(crate) fn purse<C: Canvas>(ui: &mut Ui<'_, C>, r: Rect, label: &str, coin: Option<i64>) {
        ui.label(r.x, r.y, 0.0, ui::FAINT, label);
        if let Some(coin) = coin {
            let x = r.x + ui.text_width(label) + 2.0 * ADVANCE * ui.scale;
            ui.coins(x, r.y, &coin_parts(coin));
        }
    }

    /// What is picked, in full (five lines): what it is, what it does, what is worn in
    /// its place now, and what it is made of. `worn` is the inventory, when the hub has
    /// said it.
    pub(crate) fn detail<C: Canvas>(
        ui: &mut Ui<'_, C>,
        r: Rect,
        item: Option<&ItemSummary>,
        worn: Option<&[ItemSummary]>,
        nothing: &str,
    ) {
        let line = ui.line();
        let Some(item) = item else {
            ui.label(r.x, r.y, r.w, ui::FAINT, nothing);
            return;
        };
        ui.label(r.x, r.y, r.w, ui::TEXT, &item.what);
        ui.label(r.x, r.y + line, r.w, ui::TEXT, &item.does.join("  "));
        // Beside what is worn in its place (PLAN.md 6: a thing is judged against what
        // one has), once the hub has said what that is.
        let mut y = r.y + 2.0 * line;
        if let (true, Some(worn)) = (item.place != PLACE_NONE && !item.worn, worn) {
            let now = worn
                .iter()
                .find(|w| w.worn && w.place == item.place && w.id != item.id);
            let said = match now {
                Some(w) => format!("you wear: {}", w.does.join("  ")),
                None => "you wear nothing in its place".to_string(),
            };
            ui.label(r.x, y, r.w, ui::FAINT, &said);
            y += line;
        }
        let rest = Rect::new(r.x, y, r.w, r.y + r.h - y);
        ui.paragraph(rest, ui::FAINT, &made_of(item));
    }

    /// What to say where a list's picked thing would be shown, when nothing is.
    fn nothing(known: bool, empty: bool, none: &'static str) -> &'static str {
        match (known, empty) {
            (false, _) => "",
            (true, true) => none,
            (true, false) => "pick one to see it",
        }
    }
}

#[cfg(test)]
mod tests;
