use std::cell::RefCell;

use gm_hub_proto::protocol::PLACE_WEAPON;

use super::*;
use crate::ui::tests::{Recorder, SIZES, tidy};
use crate::ui::{UiInput, UiState};

const S: SessionId = SessionId([7; 16]);
const ME: CharacterId = 41;

/// The hub as these screens know it: a purse, an inventory, a storage and one stall,
/// and everything that was asked of it.
#[derive(Default)]
struct Shop {
    coin: i64,
    items: Vec<ItemSummary>,
    stored: Vec<ItemSummary>,
    listings: Vec<ListingSummary>,
    mine: bool,
    closed: bool,
    /// Reads are refused with this from now on.
    deaf: Option<HubError>,
    /// Changes are refused with this from now on.
    refuse: Option<HubError>,
    /// Answers are not given at once but held, in the order asked.
    hold: bool,
    held: Vec<(crate::hub::Filler<Answer>, Answer)>,
    asked: Vec<PlayerEcon>,
    /// The item bar as the hub holds it (LOOK.md 3.2).
    bar: Vec<Option<String>>,
}

struct Hub(RefCell<Shop>);

fn item(id: i64, template: &str, does: &[&str], parts: &[&str]) -> ItemSummary {
    let whole = parts.len() > 1;
    ItemSummary {
        id,
        template: if whole { template } else { "component" }.to_string(),
        components: parts
            .iter()
            .map(|m| (m.split('/').next().unwrap().to_string(), m.to_string()))
            .collect(),
        place: if whole { PLACE_WEAPON } else { PLACE_NONE },
        edge: [0; 9],
        worn: false,
        worn_in: PLACE_NONE,
        off: false,
        quantity: 1,
        cap: 0,
        fits: true,
        hands: String::new(),
        both_hands: false,
        what: if whole {
            "a weapon, 250 of 250".to_string()
        } else {
            "a catalyst, for crafting".to_string()
        },
        does: does.iter().map(|d| d.to_string()).collect(),
    }
}

const BEST: [&str; 6] = [
    "shard/boss_scale",
    "core/dragonbone",
    "catalyst/thunderstone",
    "frame/whalebone",
    "gem/opal",
    "gem/opal",
];

impl HubApi for Hub {
    fn call(&self, req: PlayerRequest) -> Pending<Answer> {
        let PlayerRequest::Econ {
            session: S,
            character: ME,
            op,
        } = req
        else {
            panic!("not what these screens ask: {req:?}");
        };
        let mut shop = self.0.borrow_mut();
        shop.asked.push(op.clone());
        let holder = |coin, items: &Vec<ItemSummary>| PlayerEconReply::Holder {
            coin,
            items: items.clone(),
        };
        let read = matches!(
            op,
            PlayerEcon::Inventory
                | PlayerEcon::Bar
                | PlayerEcon::Storage
                | PlayerEcon::StallView { .. }
        );
        let refused = if read {
            shop.deaf.clone()
        } else {
            shop.refuse.clone()
        };
        let reply = match (refused, op) {
            (Some(e), _) => Err(e),
            (None, PlayerEcon::Inventory) => Ok(holder(shop.coin, &shop.items)),
            (None, PlayerEcon::Bar) => Ok(PlayerEconReply::Bar(shop.bar.clone())),
            (None, PlayerEcon::SetBar { cells }) => {
                shop.bar = cells;
                Ok(PlayerEconReply::Done)
            }
            (None, PlayerEcon::Storage) => Ok(holder(0, &shop.stored)),
            (None, PlayerEcon::StorageDeposit { item }) => {
                match shop.items.iter().position(|i| i.id == item) {
                    Some(at) => {
                        let moved = shop.items.remove(at);
                        shop.stored.push(moved);
                        Ok(PlayerEconReply::Done)
                    }
                    None => Err(HubError::Unauthorized),
                }
            }
            (None, PlayerEcon::StorageWithdraw { item }) => {
                match shop.stored.iter().position(|i| i.id == item) {
                    Some(at) => {
                        let moved = shop.stored.remove(at);
                        shop.items.push(moved);
                        Ok(PlayerEconReply::Done)
                    }
                    None => Err(HubError::Unauthorized),
                }
            }
            (None, PlayerEcon::StallView { .. }) if shop.closed => Err(HubError::NotFound),
            (None, PlayerEcon::StallView { .. }) => Ok(PlayerEconReply::Listings {
                owner: "Smith".into(),
                mine: shop.mine,
                listings: shop.listings.clone(),
            }),
            (None, PlayerEcon::StallList { item, price }) => {
                match shop.items.iter().position(|i| i.id == item) {
                    Some(at) => {
                        let moved = shop.items.remove(at);
                        shop.listings.push(ListingSummary {
                            id: 900 + item,
                            item: moved,
                            price,
                        });
                        Ok(PlayerEconReply::Id(900 + item))
                    }
                    None => Err(HubError::Unauthorized),
                }
            }
            (None, PlayerEcon::StallUnlist { listing }) => {
                match shop.listings.iter().position(|l| l.id == listing) {
                    Some(at) => {
                        let back = shop.listings.remove(at).item;
                        shop.items.push(back);
                        Ok(PlayerEconReply::Done)
                    }
                    None => Err(HubError::NotFound),
                }
            }
            (None, other) => panic!("not what these screens ask: {other:?}"),
        };
        let answer = reply.map(PlayerResponse::Econ).map_err(RpcError::Refused);
        if shop.hold {
            let (pending, filler) = Pending::new();
            shop.held.push((filler, answer));
            pending
        } else {
            Pending::ready(answer)
        }
    }
}

fn shop() -> Hub {
    let mut worn = item(2, "sword", &["slash +2.0%"], &["core/iron", "frame/oak"]);
    worn.what = "a weapon, 40 of 250".into();
    Hub(RefCell::new(Shop {
        coin: 215,
        items: vec![
            item(1, "sword", &["slash +11.0%", "electric +9.5%"], &BEST),
            worn,
            item(3, "", &[], &["catalyst/ember"]),
        ],
        ..Shop::default()
    }))
}

/// A test's own clock and screen.
struct Run {
    st: UiState,
    t: Instant,
    keeps: bool,
}

impl Run {
    fn new(keeps: bool) -> Run {
        Run {
            st: UiState::default(),
            t: Instant::now(),
            keeps,
        }
    }

    fn pass(&mut self, d: Duration) {
        self.t += d;
    }

    fn frame(&mut self, bag: &mut Bag, input: &UiInput, hub: &Hub) -> BagAction {
        let mut canvas = Recorder::new(1280.0, 720.0);
        let mut ui = Ui::begin(&mut canvas, &mut self.st, input, bag.name(), PANEL_UNITS);
        let action = bag.frame(&mut ui, hub, self.keeps, self.t);
        ui.end();
        action
    }

    /// The screen as it stands once the answers that have come are on it: answers are
    /// taken after a frame is drawn, so the frame after shows them.
    fn look(&mut self, bag: &mut Bag, hub: &Hub) {
        let idle = UiInput::default();
        self.frame(bag, &idle, hub);
        self.frame(bag, &idle, hub);
    }

    fn click(&mut self, bag: &mut Bag, text: &str, hub: &Hub) -> BagAction {
        self.look(bag, hub);
        let at = self
            .st
            .find(text)
            .unwrap_or_else(|| panic!("nothing to click says {text:?}"))
            .rect
            .centre();
        let press = UiInput {
            cursor: at,
            pressed: true,
            down: true,
            ..Default::default()
        };
        self.frame(bag, &press, hub);
        let release = UiInput {
            cursor: at,
            released: true,
            ..Default::default()
        };
        self.frame(bag, &release, hub)
    }

    /// A drag from what says `from` to what says `onto`: a press, four moves, a
    /// release (LOOK.md 2.4).
    fn drag(&mut self, bag: &mut Bag, from: &str, onto: &str, hub: &Hub) -> BagAction {
        self.look(bag, hub);
        let a = self
            .st
            .find(from)
            .unwrap_or_else(|| panic!("nothing to drag says {from:?}"))
            .rect
            .centre();
        let b = self
            .st
            .find(onto)
            .unwrap_or_else(|| panic!("nothing to drop on says {onto:?}"))
            .rect
            .centre();
        let press = UiInput {
            cursor: a,
            last_cursor: a,
            pressed: true,
            down: true,
            ..Default::default()
        };
        self.frame(bag, &press, hub);
        let mut last = a;
        for i in 1..=4 {
            let t = i as f32 / 4.0;
            let at = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
            let moved = UiInput {
                cursor: at,
                last_cursor: last,
                down: true,
                ..Default::default()
            };
            self.frame(bag, &moved, hub);
            last = at;
        }
        let release = UiInput {
            cursor: b,
            last_cursor: last,
            released: true,
            ..Default::default()
        };
        self.frame(bag, &release, hub)
    }

    fn typed(&mut self, bag: &mut Bag, text: &str, hub: &Hub) {
        let input = UiInput {
            text: text.into(),
            ..Default::default()
        };
        self.frame(bag, &input, hub);
    }

    fn shows(&self, text: &str) -> bool {
        self.st.shows(text)
    }

    fn offers(&self, text: &str) -> bool {
        self.st.find(text).is_some()
    }
}

#[test]
fn coin_is_said_in_units_and_never_as_a_row_of_digits() {
    assert_eq!(coin_words(0), "0 s");
    assert_eq!(coin_words(-5), "0 s");
    assert_eq!(coin_words(40), "40 s");
    assert_eq!(coin_words(100), "1 g");
    assert_eq!(coin_words(215), "2 g 15 s");
    assert_eq!(coin_words(10_005), "100 g 5 s");
    // A price ten times another is a digit longer in gold, and the thousands stand apart.
    assert_eq!(coin_words(12_345_678), "123,456 g 78 s");
    assert_eq!(coin_words(MAX_PRICE), "100,000,000 g");
    let colours: Vec<[f32; 4]> = coin_parts(215).into_iter().map(|p| p.1).collect();
    assert_eq!(colours, [GOLD, SILVER]);
    // In a row: whole when it fits, else its largest units and a mark that there is
    // more; never a number cut in the middle, and never longer than the row has room.
    assert_eq!(coin_row(215, 14), "2 g 15 s");
    assert_eq!(coin_row(999_999, 14), "9,999 g 99 s");
    assert_eq!(coin_row(123_456_789, 14), "1,234,567 g+");
    assert_eq!(coin_row(MAX_PRICE - 1, 14), "99,999,999 g+");
    assert_eq!(coin_row(MAX_PRICE, 14), "100,000,000 g");
    for silver in [
        1,
        99,
        100,
        9_999,
        10_000,
        123_456,
        98_765_432,
        MAX_PRICE - 1,
        MAX_PRICE,
    ] {
        let row = coin_row(silver, PRICE_CHARS);
        assert!(row.chars().count() <= PRICE_CHARS, "{silver}: {row}");
        let whole = coin_words(silver);
        assert!(
            row == whole || (row.ends_with('+') && whole.starts_with(row.trim_end_matches('+'))),
            "{silver}: {row} of {whole}"
        );
    }
}

/// A weapon the build's hands do not hold (ITEMS.md 2): the hub says so in the item's
/// lines and the screen offers no Wear for it, nor takes it dropped on the weapon slot.
#[test]
fn a_weapon_the_build_does_not_hold_is_not_offered_to_wear() {
    let hub = shop();
    let mut staff = item(4, "staff", &["blunt +9.0%"], &["core/iron", "frame/oak"]);
    staff.fits = false;
    staff
        .does
        .push("this build's hands are for the sword: not a staff".into());
    hub.0.borrow_mut().items.push(staff);
    let mut run = Run::new(false);
    let mut bag = Bag::inventory(&hub, S, ME, run.t);
    run.look(&mut bag, &hub);
    assert!(run.offers("Wear"), "the sword is worn as before");
    run.click(&mut bag, "staff  blunt +9.0%", &hub);
    run.look(&mut bag, &hub);
    assert!(run.shows("this build's hands are for the sword: not a staff"));
    assert!(!run.offers("Wear") && run.offers("Store"));
}

/// ITEMS.md 2: the equip panel has three slots; a sword dropped on the left hand's is
/// worn there (`WearIn`), on the right hand's as itself (`Wear`); a cuirass is nothing
/// to the left hand; and what is worn in each hand sits in its own slot.
/// The character sheet (EQUIPMENT.md 4.6): `C` opens the equipment with the stats
/// beside it; `I` brings the bag in beside them, `C` again hides the stats, and the
/// last panel closed closes the screen.
#[test]
fn the_sheet_s_panels_toggle_by_their_keys() {
    let hub = shop();
    let mut run = Run::new(false);
    let mut bag = Bag::sheet(&hub, S, ME, run.t);
    assert_eq!(bag.name(), "sheet");
    run.look(&mut bag, &hub);
    assert!(bag.show_equip && bag.show_stats && !bag.show_grid);
    // `I`: the three do not fit a 1280-wide frame at scale 2 (300 + 200 + 300
    // units and the gaps), so the frame sets the grid aside again.
    assert!(bag.toggle_grid());
    assert!(bag.show_grid);
    run.look(&mut bag, &hub);
    assert!(bag.show_equip && bag.show_stats && !bag.show_grid);
    assert_eq!(bag.name(), "sheet");
    // `C`: the stats go, and the equipment stands alone.
    assert!(bag.toggle_stats());
    run.look(&mut bag, &hub);
    assert!(!bag.show_stats && !bag.show_grid && bag.show_equip);
    assert_eq!(bag.name(), "equipment");
    // `I` brings the bag beside it, and the two fit; `O` and `I` close the last two.
    assert!(bag.toggle_grid());
    run.look(&mut bag, &hub);
    assert!(bag.show_grid && bag.show_equip);
    assert!(bag.toggle_equip());
    assert!(!bag.toggle_grid(), "nothing is shown: the screen closes");
}

#[test]
fn a_sword_dropped_on_the_left_hand_is_worn_there() {
    let hub = shop();
    {
        let mut shop = hub.0.borrow_mut();
        for i in &mut shop.items {
            if i.template == "sword" {
                i.off = true;
            }
        }
        let mut cuirass = item(9, "cuirass", &["physical -9.9%"], &BEST[..2]);
        cuirass.place = PLACE_ARMOUR;
        cuirass.what = "an armour, 220 of 250".into();
        shop.items.push(cuirass);
    }
    let mut run = Run::new(false);
    let mut bag = Bag::inventory(&hub, S, ME, run.t);
    // The bag alone has no places (EQUIPMENT.md 4): the equipment beside it has.
    run.look(&mut bag, &hub);
    assert!(!run.offers("weapon") && run.offers("Equipment"));
    assert_eq!(run.click(&mut bag, "Equipment", &hub), BagAction::None);
    run.look(&mut bag, &hub);
    assert!(bag.show_equip && bag.show_grid);
    assert!(run.offers("weapon") && run.offers("off") && run.offers("armour"));
    // The plain sword onto the left hand: worn there, not in its own place.
    assert_eq!(
        run.drag(&mut bag, "sword  slash +2.0%", "off", &hub),
        BagAction::WearIn {
            item: 2,
            place: PLACE_OFF
        }
    );
    assert_eq!(bag.worn(&hub, 2, Ok(())), None);
    run.pass(ZONE_GAP + Duration::from_millis(1));
    // The best sword onto the right hand: its own place.
    assert_eq!(
        run.drag(&mut bag, "sword  slash +11.0%", "weapon", &hub),
        BagAction::Wear { item: 1 }
    );
    assert_eq!(bag.worn(&hub, 1, Ok(())), None);
    run.pass(ZONE_GAP + Duration::from_millis(1));
    // A cuirass dropped on the left hand is nothing; on the body it is worn.
    assert_eq!(
        run.drag(&mut bag, "cuirass  physical -9.9%", "off", &hub),
        BagAction::None
    );
    assert_eq!(
        run.drag(&mut bag, "cuirass  physical -9.9%", "armour", &hub),
        BagAction::Wear { item: 9 }
    );
    assert_eq!(bag.worn(&hub, 9, Ok(())), None);
    // Worn in each hand, each sits in its own slot, said by the slot's name.
    {
        let mut shop = hub.0.borrow_mut();
        shop.items[0].worn = true;
        shop.items[0].worn_in = PLACE_WEAPON;
        shop.items[1].worn = true;
        shop.items[1].worn_in = PLACE_OFF;
    }
    let mut bag = Bag::inventory(&hub, S, ME, run.t);
    bag.show_equip = true;
    run.look(&mut bag, &hub);
    assert!(run.shows("sword  slash +11.0%  worn") && run.shows("sword  slash +2.0%  worn"));
    assert!(
        run.st.seen.iter().any(|s| s.text == "weapon: sword"),
        "{:?}",
        run.st.seen
    );
    assert!(
        run.st.seen.iter().any(|s| s.text == "off: sword"),
        "{:?}",
        run.st.seen
    );
    assert!(
        run.shows("right hand: sword  slash +11.0%") && run.shows("left hand: sword  slash +2.0%")
    );
    assert!(run.shows("body: nothing"));
}

/// EQUIPMENT.md 4: the equipment opens alone (`O`), named `equipment` for scripts,
/// with the places and what is worn; **Bag** opens the grid beside it; a wearable
/// thing dragged out of the bag opens the equipment when it is hidden; each
/// panel's Close closes it alone, and the last one closes the screen.
#[test]
fn the_equipment_stands_alone_or_beside_the_bag() {
    let hub = shop();
    let mut run = Run::new(false);
    let mut bag = Bag::equipment(&hub, S, ME, run.t);
    assert_eq!(bag.name(), "equipment");
    run.look(&mut bag, &hub);
    assert!(run.offers("weapon") && run.offers("off") && run.offers("armour"));
    assert!(run.shows("right hand: nothing") && !run.offers("items"));
    assert_eq!(run.click(&mut bag, "Bag", &hub), BagAction::None);
    assert_eq!(bag.name(), "inventory");
    run.look(&mut bag, &hub);
    assert!(run.shows("2 g 15 s") && run.offers("weapon"));
    // The equipment's Close leaves the bag; the bag's Close ends the screen.
    assert_eq!(run.click(&mut bag, "Close", &hub), BagAction::None);
    assert!(bag.show_grid && !bag.show_equip);
    run.look(&mut bag, &hub);
    assert!(!run.offers("weapon") && run.offers("Wear"));
    // A sword dragged out of the bag opens the equipment, and lands on its hand.
    assert_eq!(
        run.drag(&mut bag, "sword  slash +11.0%", "Storage", &hub),
        BagAction::None
    );
    assert!(bag.show_equip, "the drag opened the equipment");
    run.look(&mut bag, &hub);
    assert_eq!(
        run.drag(&mut bag, "sword  slash +11.0%", "weapon", &hub),
        BagAction::Wear { item: 1 }
    );
    assert_eq!(bag.worn(&hub, 1, Ok(())), None);
    run.pass(ZONE_GAP + Duration::from_millis(1));
    assert_eq!(run.click(&mut bag, "Close", &hub), BagAction::None);
    assert_eq!(run.click(&mut bag, "Close", &hub), BagAction::Close);
}

#[test]
fn the_inventory_shows_what_the_hub_says_and_wears_through_the_zone() {
    let hub = shop();
    let mut run = Run::new(false);
    let idle = UiInput::default();
    let mut bag = Bag::inventory(&hub, S, ME, run.t);
    // Before the hub's answer is taken nothing is said of what is carried: not that it
    // is nothing, and no button acts.
    run.frame(&mut bag, &idle, &hub);
    assert!(!run.shows("nothing is carried") && !run.offers("Wear"));
    run.look(&mut bag, &hub);
    // The purse in units, each row by the strongest thing the item does, and the one
    // picked in full: what it is, what it does, what is worn in its place (nothing
    // yet), what it is made of. All of it the hub's words.
    assert!(run.shows("2 g 15 s"));
    assert!(run.shows("sword  slash +11.0%") && run.shows("ember  a catalyst, for crafting"));
    assert!(run.shows("a weapon, 250 of 250") && run.shows("slash +11.0%  electric +9.5%"));
    assert!(run.shows("you wear nothing in its place"));
    assert!(run.shows("of boss scale, dragonbone, thunderstone, whalebone, opal, opal"));
    assert!(run.st.clipped.is_empty(), "{:?}", run.st.clipped);
    assert!(run.st.cut_cells.is_empty(), "{:?}", run.st.cut_cells);
    // Nothing to sell at without a stall here.
    assert!(!run.offers("Sell") && run.offers("Store"));
    // Enter is not a way to wear the first row (it is the chat's key a moment before).
    let enter = UiInput {
        keys: vec![Key::Enter],
        ..Default::default()
    };
    assert_eq!(run.frame(&mut bag, &enter, &hub), BagAction::None);

    // Wear: the zone is asked, not the hub; the screen waits and offers nothing
    // meanwhile; the zone's answer brings the inventory again.
    assert_eq!(
        run.click(&mut bag, "Wear", &hub),
        BagAction::Wear { item: 1 }
    );
    run.look(&mut bag, &hub);
    assert!(run.shows("asking the zone"));
    assert!(!run.offers("Wear") && !run.offers("Store"));
    // An answer about another item is not this screen's: it is said elsewhere, and
    // the screen goes on waiting.
    assert!(bag.worn(&hub, 2, Ok(())).is_some());
    run.look(&mut bag, &hub);
    assert!(run.shows("asking the zone"));
    hub.0.borrow_mut().items[0].worn = true;
    assert_eq!(bag.worn(&hub, 1, Ok(())), None);
    run.look(&mut bag, &hub);
    assert!(run.shows("sword  slash +11.0%  worn") && run.shows("done"));
    // One change a second: the button rests, then is there again. What is worn is
    // not for sale and not for the storage; it comes off.
    run.keeps = true;
    assert!(!run.offers("Take off"));
    run.pass(ZONE_GAP + Duration::from_millis(1));
    run.look(&mut bag, &hub);
    assert!(!run.offers("Sell") && !run.offers("Store"));
    assert_eq!(
        run.click(&mut bag, "Take off", &hub),
        BagAction::TakeOff { item: 1 }
    );
    // The zone's refusal is said as the zone said it, and the screen is usable again.
    assert_eq!(
        bag.worn(&hub, 1, Err("not in a fight: wait a moment".into())),
        None
    );
    run.look(&mut bag, &hub);
    assert!(run.shows("not in a fight: wait a moment"));
    // A zone that never answers is not waited for for ever.
    run.pass(ZONE_GAP + Duration::from_millis(1));
    run.click(&mut bag, "Take off", &hub);
    run.pass(PATIENCE + Duration::from_millis(1));
    run.look(&mut bag, &hub);
    assert!(run.shows("the zone did not answer: try again"));

    // The other sword is judged against the one worn; a part is worn nowhere.
    run.click(&mut bag, "sword  slash +2.0%", &hub);
    run.look(&mut bag, &hub);
    assert!(run.shows("you wear: slash +11.0%  electric +9.5%"));
    run.click(&mut bag, "ember", &hub);
    run.look(&mut bag, &hub);
    assert!(!run.offers("Wear"));
    assert!(run.shows("a catalyst, for crafting") && run.shows("of ember"));

    // Into the storage, seen there, and out again.
    run.click(&mut bag, "Store", &hub);
    run.look(&mut bag, &hub);
    assert!(run.shows("it is in the storage") && !run.offers("ember"));
    // What was picked went: nothing is picked now, and nothing acts until the person
    // picks again.
    assert!(run.shows("pick one to see it") && !run.offers("Store") && !run.offers("Wear"));
    run.click(&mut bag, "Storage", &hub);
    assert_eq!(bag.page, Page::Storage);
    run.look(&mut bag, &hub);
    assert!(run.shows("ember  a catalyst, for crafting"));
    run.click(&mut bag, "Take", &hub);
    run.look(&mut bag, &hub);
    assert!(run.shows("nothing is stored") && run.shows("it is in the inventory"));
    run.click(&mut bag, "Back", &hub);
    assert_eq!(bag.page, Page::Inventory);

    // Selling: a price in gold and silver, said back in words before it goes.
    run.click(&mut bag, "sword  slash +2.0%", &hub);
    run.click(&mut bag, "Sell", &hub);
    assert_eq!(bag.page, Page::Price);
    run.look(&mut bag, &hub);
    assert!(run.shows("name a price") && !run.offers("List it"));
    assert_eq!(run.st.focus(), Some("price.gold"));
    run.typed(&mut bag, "1", &hub);
    run.typed(&mut bag, "x", &hub);
    // An amount pasted with anything but digits in it is not taken: 12.50 is not 1250.
    run.typed(&mut bag, "2.50", &hub);
    run.click(&mut bag, "silver", &hub);
    run.typed(&mut bag, "205", &hub);
    run.look(&mut bag, &hub);
    assert!(
        run.shows("gold: 1") && run.shows("silver: 20"),
        "digits only, two of silver"
    );
    assert!(run.shows("1 g 20 s"));
    run.click(&mut bag, "List it", &hub);
    // The page changes between two frames: the frame that took the answer was still
    // the price's.
    run.look(&mut bag, &hub);
    assert_eq!(bag.page, Page::Inventory);
    assert!(run.shows("it is in your stall"));
    assert!(hub.0.borrow().asked.contains(&PlayerEcon::StallList {
        item: 2,
        price: 120
    }));
    // Escape closes.
    let escape = UiInput {
        keys: vec![Key::Escape],
        ..Default::default()
    };
    assert_eq!(run.frame(&mut bag, &escape, &hub), BagAction::Close);
}

#[test]
fn what_was_picked_and_is_gone_is_not_replaced_by_its_neighbour() {
    // A keeper takes back what the buyer is looking at and puts something else in
    // its row: the buyer's Buy is refused, and after it nothing is picked.
    let hub = shop();
    hub.0.borrow_mut().listings = vec![ListingSummary {
        id: 71,
        item: item(11, "sword", &["slash +11.0%"], &BEST),
        price: 5,
    }];
    let mut run = Run::new(false);
    let mut bag = Bag::stall(&hub, S, ME, 5, "Smith", run.t);
    run.look(&mut bag, &hub);
    hub.0.borrow_mut().listings = vec![ListingSummary {
        id: 72,
        item: item(12, "sword", &["slash +1.0%"], &["core/tin", "frame/oak"]),
        price: 40_000,
    }];
    assert_eq!(
        run.click(&mut bag, "Buy", &hub),
        BagAction::Buy {
            stall: 5,
            listing: 71,
            price: 5
        }
    );
    assert_eq!(
        bag.bought(&hub, 71, Err("it is no longer for sale here".into())),
        None
    );
    run.pass(ZONE_GAP + Duration::from_millis(1));
    run.look(&mut bag, &hub);
    assert!(run.shows("it is no longer for sale here"));
    assert!(
        run.shows("sword  slash +1.0%  400 g"),
        "the other thing is listed"
    );
    assert!(
        run.shows("pick one to see it") && !run.offers("Buy"),
        "and it is not picked: a second click buys nothing"
    );
    // Picked by the person, it can be bought.
    run.click(&mut bag, "sword  slash +1.0%", &hub);
    assert_eq!(
        run.click(&mut bag, "Buy", &hub),
        BagAction::Buy {
            stall: 5,
            listing: 72,
            price: 40_000
        }
    );

    // The same on the price page: the item a price is being typed for is sold from
    // another client meanwhile. The price is never sent for another item.
    let hub = shop();
    let mut run = Run::new(true);
    let mut bag = Bag::inventory(&hub, S, ME, run.t);
    run.click(&mut bag, "Sell", &hub);
    assert_eq!(bag.page, Page::Price);
    run.typed(&mut bag, "5", &hub);
    hub.0.borrow_mut().items.remove(0);
    run.click(&mut bag, "List it", &hub);
    run.look(&mut bag, &hub);
    assert_eq!(bag.page, Page::Inventory);
    assert!(run.shows("it is not there any more"));
    assert!(
        hub.0
            .borrow()
            .asked
            .iter()
            .all(|op| !matches!(op, PlayerEcon::StallList { item, .. } if *item != 1)),
        "{:?}",
        hub.0.borrow().asked
    );
}

#[test]
fn a_stall_is_bought_from_through_the_zone_at_the_price_shown() {
    let hub = shop();
    {
        let mut shop = hub.0.borrow_mut();
        shop.items[1].worn = true;
        shop.listings = vec![
            ListingSummary {
                id: 71,
                item: item(
                    11,
                    "sword",
                    &["slash +3.0%"],
                    &["core/dragonbone", "frame/oak"],
                ),
                price: 5,
            },
            ListingSummary {
                id: 72,
                item: item(12, "sword", &["slash +11.0%", "electric +9.5%"], &BEST),
                price: 120,
            },
            ListingSummary {
                id: 73,
                item: item(13, "sword", &["slash +1.0%"], &["core/tin", "frame/oak"]),
                price: 200,
            },
        ];
    }
    let mut run = Run::new(false);
    let mut bag = Bag::stall(&hub, S, ME, 5, "Smith", run.t);
    // Before the hub has answered: no "nothing is for sale", no comparison, no Buy.
    let idle = UiInput::default();
    run.frame(&mut bag, &idle, &hub);
    assert!(!run.shows("nothing is for sale here") && !run.shows("you wear"));
    assert!(!run.offers("Buy"));
    run.look(&mut bag, &hub);
    // Whose it is, what the buyer has, each thing with its price in units, and the one
    // picked beside what the buyer wears.
    assert!(run.shows("Smith's stall") && run.shows("you have") && run.shows("2 g 15 s"));
    assert!(run.shows("sword  slash +11.0%  1 g 20 s"));
    assert!(run.shows("sword  slash +3.0%  5 s"));
    assert!(run.shows("you wear: slash +2.0%"));
    assert!(run.st.clipped.is_empty(), "{:?}", run.st.clipped);
    assert!(run.st.cut_cells.is_empty(), "{:?}", run.st.cut_cells);

    // The second row is bought: the zone is asked, by the listing and at its price.
    run.click(&mut bag, "sword  slash +11.0%", &hub);
    assert_eq!(
        run.click(&mut bag, "Buy", &hub),
        BagAction::Buy {
            stall: 5,
            listing: 72,
            price: 120
        }
    );
    run.look(&mut bag, &hub);
    assert!(run.shows("asking the keeper") && !run.offers("Buy"));
    // Meanwhile somebody else bought the first row; nothing on the screen moves until
    // the zone answers this buy. An answer about another listing is not that answer.
    {
        let mut shop = hub.0.borrow_mut();
        shop.listings.remove(0);
        let bought = shop.listings.remove(0).item;
        shop.items.push(bought);
        shop.coin -= 120;
    }
    let asked = hub.0.borrow().asked.len();
    assert!(
        bag.bought(&hub, 71, Err("it is no longer for sale here".into()))
            .is_some()
    );
    run.look(&mut bag, &hub);
    assert!(run.shows("asking the keeper") && run.shows("sword  slash +3.0%  5 s"));
    assert_eq!(
        hub.0.borrow().asked.len(),
        asked,
        "the lists were not asked again"
    );
    assert_eq!(bag.bought(&hub, 72, Ok(())), None);
    run.look(&mut bag, &hub);
    assert!(run.shows("bought: it is in the inventory") && run.shows("95 s"));
    assert!(run.shows("sword  slash +1.0%  2 g") && !run.shows("slash +3.0%"));
    // What was bought is gone from the stall: nothing is picked, and Buy is off until
    // the person picks (and the zone's second has passed).
    assert!(!run.offers("Buy") && run.shows("pick one to see it"));
    run.pass(ZONE_GAP + Duration::from_millis(1));
    run.look(&mut bag, &hub);
    assert!(!run.offers("Buy"));
    run.click(&mut bag, "sword  slash +1.0%", &hub);
    // A refusal is said in the zone's words, and the purse and the stall asked again.
    assert_eq!(
        run.click(&mut bag, "Buy", &hub),
        BagAction::Buy {
            stall: 5,
            listing: 73,
            price: 200
        }
    );
    assert_eq!(bag.bought(&hub, 73, Err("not enough coin".into())), None);
    run.look(&mut bag, &hub);
    assert!(run.shows("not enough coin") && run.shows("sword  slash +1.0%  2 g"));
    // A zone that drops the request is not waited for for ever.
    run.pass(ZONE_GAP + Duration::from_millis(1));
    run.click(&mut bag, "Buy", &hub);
    run.pass(PATIENCE + Duration::from_millis(1));
    run.look(&mut bag, &hub);
    assert!(run.shows("the keeper did not answer: try again"));

    // The purchase went through and the lists could not be asked for again: the
    // purchase is what is said, the lists are called old, and nothing acts on them.
    run.pass(ZONE_GAP + Duration::from_millis(1));
    run.click(&mut bag, "Buy", &hub);
    hub.0.borrow_mut().deaf = Some(HubError::Busy);
    assert_eq!(bag.bought(&hub, 73, Ok(())), None);
    run.pass(ZONE_GAP + Duration::from_millis(1));
    run.look(&mut bag, &hub);
    assert!(run.shows("bought: it is in the inventory. This may be old: close it and look again"));
    assert!(!run.offers("Buy"));
    hub.0.borrow_mut().deaf = None;

    // At one's own stall the same screen takes things back instead.
    hub.0.borrow_mut().mine = true;
    let mut run = Run::new(true);
    let mut bag = Bag::stall(&hub, S, ME, 5, "Smith", run.t);
    run.look(&mut bag, &hub);
    assert!(run.shows("your stall") && !run.offers("Buy"));
    assert_eq!(run.click(&mut bag, "Take back", &hub), BagAction::None);
    run.look(&mut bag, &hub);
    assert!(run.shows("it is back in the inventory") && run.shows("nothing is for sale here"));
    assert!(
        hub.0
            .borrow()
            .asked
            .contains(&PlayerEcon::StallUnlist { listing: 73 })
    );
    // A stall that closed says so.
    hub.0.borrow_mut().closed = true;
    let mut bag = Bag::stall(&hub, S, ME, 5, "Smith", run.t);
    run.look(&mut bag, &hub);
    assert!(run.shows("this stall has closed"));
    let escape = UiInput {
        keys: vec![Key::Escape],
        ..Default::default()
    };
    assert_eq!(run.frame(&mut bag, &escape, &hub), BagAction::Close);
}

#[test]
fn refusals_and_late_answers_leave_the_screen_true() {
    // A thing moved from another client: the hub says it is not this holder's, and
    // the screen says it is not there and shows what is (not "log in again").
    let hub = shop();
    let mut run = Run::new(false);
    let mut bag = Bag::inventory(&hub, S, ME, run.t);
    run.look(&mut bag, &hub);
    let gone = hub.0.borrow_mut().items.remove(0);
    hub.0.borrow_mut().stored.push(gone);
    run.click(&mut bag, "Store", &hub);
    run.look(&mut bag, &hub);
    assert!(run.shows("it is not there any more") && !run.shows("log in again"));
    assert!(!run.shows("sword  slash +11.0%") && run.shows("pick one to see it"));
    // The same from the storage: a Take of what is no longer stored asks the storage
    // again.
    run.click(&mut bag, "Storage", &hub);
    run.look(&mut bag, &hub);
    let back = hub.0.borrow_mut().stored.remove(0);
    hub.0.borrow_mut().items.push(back);
    run.click(&mut bag, "Take", &hub);
    run.look(&mut bag, &hub);
    assert!(run.shows("it is not there any more") && run.shows("nothing is stored"));

    // A session that ended is said as that, when a list is refused for it.
    hub.0.borrow_mut().deaf = Some(HubError::Unauthorized);
    let mut bag = Bag::inventory(&hub, S, ME, run.t);
    run.look(&mut bag, &hub);
    assert!(run.shows("the session has ended: leave and log in again"));
    assert!(
        !run.shows("nothing is carried"),
        "nothing was said of what is carried"
    );
    hub.0.borrow_mut().deaf = None;

    // Answers that arrive in another order than they were asked: the storage is asked
    // for, then a thing is put into it and the storage asked for again; the first
    // answer (an empty storage) arrives last, and is not taken.
    let hub = shop();
    let mut bag = Bag::inventory(&hub, S, ME, run.t);
    run.look(&mut bag, &hub);
    hub.0.borrow_mut().hold = true;
    run.click(&mut bag, "Storage", &hub);
    let empty = hub.0.borrow_mut().held.remove(0);
    hub.0.borrow_mut().hold = false;
    let moved = hub.0.borrow_mut().items.remove(2);
    hub.0.borrow_mut().stored.push(moved);
    bag.read(&hub, List::Storage);
    run.look(&mut bag, &hub);
    assert!(run.shows("ember  a catalyst, for crafting"));
    empty.0.fill(empty.1);
    run.look(&mut bag, &hub);
    assert!(
        run.shows("ember  a catalyst, for crafting") && !run.shows("nothing is stored"),
        "an older answer is not what is"
    );
}

#[test]
fn every_page_is_whole_at_every_size() {
    for size in SIZES {
        let hub = shop();
        {
            // The longest things these screens are ever given.
            let mut shop = hub.0.borrow_mut();
            shop.coin = MAX_PRICE;
            let mut robe = item(
                4,
                "crossbow",
                &["electric -11.1%", "other elements -9.9%"],
                &BEST,
            );
            robe.what = "an armour, 250 of 250".into();
            shop.items.push(robe.clone());
            shop.items[1].worn = true;
            shop.items[1].does = vec!["slash +11.0%".into(), "air +9.5%".into()];
            // A part of the layer and the material with the longest names.
            shop.items[2] = item(3, "", &[], &["catalyst/thunderstone"]);
            shop.stored = shop.items.clone();
            shop.listings = (0..12)
                .map(|i| ListingSummary {
                    id: i,
                    item: if i % 2 == 0 {
                        robe.clone()
                    } else {
                        item(30 + i, "", &[], &["catalyst/thunderstone"])
                    },
                    price: [MAX_PRICE - 1, 9_999_999, 12_345_678, 21_540][i as usize % 4],
                })
                .collect();
        }
        let t = Instant::now();
        let mut st = UiState::default();
        let mut pages = vec![
            Bag::inventory(&hub, S, ME, t),
            Bag::stall(&hub, S, ME, 5, "Smith", t),
        ];
        pages[0].picked = 3;
        let mut storage = Bag::inventory(&hub, S, ME, t);
        storage.page = Page::Storage;
        storage.read(&hub, List::Storage);
        let mut price = Bag::inventory(&hub, S, ME, t);
        price.page = Page::Price;
        price.selling = Some(4);
        price.price = ["99999999".into(), "99".into()];
        pages.extend([storage, price]);
        // The equipment alone, and both panels side by side (EQUIPMENT.md 4), with
        // the ribbon as long as a class line gets.
        let mut both = Bag::inventory(&hub, S, ME, t);
        both.show_equip = true;
        // And the character sheet (EQUIPMENT.md 4.6): the stats beside the
        // equipment, alone and with the bag too, with the longest rows there are.
        let mut three = Bag::sheet(&hub, S, ME, t);
        three.show_grid = true;
        pages.extend([
            Bag::equipment(&hub, S, ME, t),
            both,
            Bag::sheet(&hub, S, ME, t),
            three,
        ]);
        let stats: Vec<(String, String)> = {
            let pack = gm_core::sim::test_content::pack(gm_core::tick::TickRate::TOWN);
            let b = &pack.builds[0].build;
            let mut d = b.derived_in(&pack);
            d.stamina_regen = 10.0;
            d.rest_focus = 10.0;
            d.max_speed = 1000.0;
            crate::character::stat_rows(b, &d)
        };
        // The stall as its keeper sees it (the answer is made when it is asked for),
        // and one whose keeper's name is as long as a name gets.
        hub.0.borrow_mut().mine = true;
        pages.push(Bag::stall(&hub, S, ME, 5, "Smith", t));
        hub.0.borrow_mut().mine = false;
        hub.0.borrow_mut().closed = true;
        pages.push(Bag::stall(&hub, S, ME, 5, "A name of twenty-four b.", t));
        hub.0.borrow_mut().closed = false;
        // The longest things these screens say under their lists.
        let notices = [
            "one thing at a time: try again in a moment",
            "you are between zones: try again in a moment",
            "the session has ended: leave and log in again",
            "the hub could not be asked: try again",
        ];
        for (n, bag) in pages.iter_mut().enumerate() {
            // Three times: the first frame is drawn before the hub's answers are
            // taken, the last with a notice and with a list called old.
            for round in 0..3 {
                if round == 2 {
                    bag.say(notices[n % notices.len()], true);
                    bag.old[0] = true;
                }
                let mut canvas = Recorder::new(size.0, size.1);
                let input = UiInput::default();
                let mut ui = Ui::begin(&mut canvas, &mut st, &input, bag.name(), PANEL_UNITS);
                let wearer = Wearer {
                    name: "A name of twenty-four b.",
                    ribbon: "Custom (a Frostweaver)  |  infiltrator in leather",
                    class: "Custom (a Frostweaver)",
                    stats: &stats,
                };
                bag.frame_with(&mut ui, &hub, true, t, ItemLooks::default(), wearer);
                ui.end();
                tidy(&canvas, &st, PANEL_UNITS);
                assert!(
                    st.clipped.is_empty() && st.cut_cells.is_empty(),
                    "{} at {size:?}, round {round}: cut {:?} {:?}",
                    bag.name(),
                    st.clipped,
                    st.cut_cells
                );
            }
        }
    }
}

/// The item bar in the inventory (LOOK.md 3.2, ITEMS.md 4): four slots under the
/// grid with the cells' stacks and keys; a stack dragged onto one sets it and the hub
/// is told; two cells dragged onto each other swap; a cell dragged into the grid
/// empties; gear is not a stack and sets nothing.
#[test]
fn a_stack_is_set_on_the_bar_by_a_drag_and_the_hub_keeps_it() {
    let hub = shop();
    {
        let mut shop = hub.0.borrow_mut();
        let mut kit = item(7, "kit", &["heals 30, used with F"], &[]);
        kit.template = "kit".into();
        kit.components.clear();
        kit.quantity = 3;
        kit.cap = 5;
        kit.what = "kit ×3 of 5".into();
        shop.items.push(kit);
        shop.bar = vec![None, None, None, None];
    }
    let mut run = Run::new(false);
    let mut bag = Bag::inventory(&hub, S, ME, run.t);
    run.look(&mut bag, &hub);
    assert!(
        run.offers("bar F") && run.offers("bar 8") && run.offers("bar 9") && run.offers("bar 0")
    );
    assert_eq!(bag.bar().map(<[_]>::len), Some(4));
    // The kit onto the second cell: the hub is told, and the row shows it there.
    assert_eq!(
        run.drag(&mut bag, "kit ×3  heals 30, used with F", "bar 8", &hub),
        BagAction::None
    );
    run.look(&mut bag, &hub);
    assert!(run.shows("the bar is set"), "{:?}", bag.notice);
    assert_eq!(
        hub.0.borrow().bar,
        vec![None, Some("kit".to_string()), None, None]
    );
    assert_eq!(bag.bar(), Some(hub.0.borrow().bar.as_slice()));
    // A sword is gear, not a stack: dropped on a cell it sets nothing.
    run.drag(&mut bag, "sword  slash +11.0%", "bar 9", &hub);
    run.look(&mut bag, &hub);
    assert_eq!(hub.0.borrow().bar[2], None);
    // The cell onto the first: swapped, under F.
    run.drag(&mut bag, "bar 8", "bar F", &hub);
    run.look(&mut bag, &hub);
    assert_eq!(
        hub.0.borrow().bar,
        vec![Some("kit".to_string()), None, None, None]
    );
    // The stack from the grid onto another cell while it sits on F: it moves (a kind
    // sits on one cell).
    run.drag(&mut bag, "kit ×3  heals 30, used with F", "bar 0", &hub);
    run.look(&mut bag, &hub);
    assert_eq!(
        hub.0.borrow().bar,
        vec![None, None, None, Some("kit".to_string())]
    );
    // The cell into the grid: empty again.
    run.drag(&mut bag, "bar 0", "sword  slash +11.0%", &hub);
    run.look(&mut bag, &hub);
    assert_eq!(hub.0.borrow().bar, vec![None, None, None, None]);
    assert!(run.st.clipped.is_empty(), "{:?}", run.st.clipped);
}
