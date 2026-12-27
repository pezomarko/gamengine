use std::cell::RefCell;

use gm_hub_proto::protocol::{PLACE_ARMOUR, PLACE_HEAD, PLACE_WEAPON};

use super::*;
use crate::character::Tab;
use crate::character::tests::{Bench, Scene};
use crate::front::PANEL_UNITS;
use crate::keys::Platform;
use crate::ui::tests::{Recorder, SIZES, tidy};
use crate::ui::{SeenKind, UiInput, UiState};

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

/// A thing as the hub says it (gm-content `item_words`): `does`, then how good it is.
fn item(id: i64, template: &str, does: &[&str], parts: &[&str]) -> ItemSummary {
    let whole = parts.len() > 1;
    let quality = whole.then_some("Quality 250 of 250");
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
        what: if whole { "Weapon" } else { "Element Stone" }.to_string(),
        does: does
            .iter()
            .copied()
            .chain(quality)
            .map(str::to_string)
            .collect(),
    }
}

/// The same thing of another quality.
fn of_quality(mut thing: ItemSummary, n: u32) -> ItemSummary {
    *thing.does.last_mut().expect("a made thing") = format!("Quality {n} of 250");
    thing
}

const BEST: [&str; 5] = [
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
    let worn = item(
        2,
        "sword",
        &["Slash damage +2%"],
        &["core/iron", "frame/oak"],
    );
    let worn = of_quality(worn, 40);
    Hub(RefCell::new(Shop {
        coin: 215,
        items: vec![
            item(
                1,
                "sword",
                &["Slash damage +11%", "Electric damage +10%"],
                &BEST,
            ),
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
    hands: Hands,
    /// The frame's time for the toolkit's own clocks (a tip's 150 ms).
    time: f32,
    /// Everything the frames asked of the app, in order (a wear that waited its turn is
    /// asked by a later frame than the click).
    asked: Vec<BagAction>,
    /// The frame's size, in pixels.
    size: (f32, f32),
    /// My character's window, drawn beside the inventory as the app draws it.
    beside: Option<Bench>,
}

impl Run {
    fn new(keeps: bool) -> Run {
        Run {
            st: UiState::default(),
            t: Instant::now(),
            keeps,
            hands: Hands::default(),
            time: 0.0,
            asked: Vec::new(),
            size: (1280.0, 720.0),
            beside: None,
        }
    }

    /// The same with my character's window beside the inventory, on `tab`.
    fn beside(tab: Tab) -> Run {
        Run {
            beside: Some(Bench::new(Scene::of("soldier"), tab)),
            ..Run::new(false)
        }
    }

    fn pass(&mut self, d: Duration) {
        self.t += d;
    }

    fn frame(&mut self, bag: &mut Bag, input: &UiInput, hub: &Hub) -> BagAction {
        let mut canvas = Recorder::new(self.size.0, self.size.1);
        let mut ui = Ui::begin(&mut canvas, &mut self.st, input, bag.name(), PANEL_UNITS);
        let looks = ItemLooks::default();
        let (keeps, t, hands) = (self.keeps, self.t, self.hands);
        let window = &mut self.beside;
        if window.is_some() {
            ui.fit_window(crate::character::WIDE, crate::character::HIGH);
        }
        let mut beside =
            |ui: &mut Ui<'_, Recorder>, gear: GearFacts<'_>, dock: Option<f32>| match window {
                Some(bench) => bench.beside(ui, gear, dock),
                None => GearEvents::default(),
            };
        let action = bag.frame_with(&mut ui, hub, keeps, t, looks, hands, &mut beside);
        ui.end();
        if action != BagAction::None {
            self.asked.push(action.clone());
        }
        action
    }

    /// The screen as it stands once the answers that have come are on it: answers are
    /// taken after a frame is drawn, so the frame after shows them.
    fn look(&mut self, bag: &mut Bag, hub: &Hub) {
        let idle = UiInput::default();
        self.frame(bag, &idle, hub);
        self.frame(bag, &idle, hub);
    }

    /// Where `what` is: a widget by its id (`#bag.wear`), or anything by its words.
    fn at(&self, what: &str) -> (f32, f32) {
        let seen = match what.strip_prefix('#') {
            Some(id) => self.st.find_id(id),
            None => self.st.find(what),
        };
        seen.unwrap_or_else(|| panic!("nothing is {what:?}:\n{}", self.st.dump()))
            .rect
            .centre()
    }

    fn click(&mut self, bag: &mut Bag, what: &str, hub: &Hub) -> BagAction {
        self.look(bag, hub);
        let at = self.at(what);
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

    /// A drag from `from` onto `onto`: a press, four moves, a release (LOOK.md 2.4).
    fn drag(&mut self, bag: &mut Bag, from: &str, onto: &str, hub: &Hub) -> BagAction {
        self.look(bag, hub);
        let (a, b) = (self.at(from), self.at(onto));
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

    fn key(&mut self, bag: &mut Bag, key: Key, hub: &Hub) -> BagAction {
        let input = UiInput {
            keys: vec![key],
            ..Default::default()
        };
        self.frame(bag, &input, hub)
    }

    /// What the tip of the widget `id` says once the pointer has rested on it: the lines
    /// joined by ` / `; `None` when it raises none.
    fn tip_of(&mut self, bag: &mut Bag, id: &str, hub: &Hub) -> Option<String> {
        self.look(bag, hub);
        let at = self.at(&format!("#{id}"));
        for _ in 0..2 {
            self.time += 0.2;
            let rest = UiInput {
                cursor: at,
                last_cursor: at,
                time: self.time,
                ..Default::default()
            };
            self.frame(bag, &rest, hub);
        }
        let tip = self
            .st
            .seen
            .iter()
            .find_map(|s| s.text.strip_prefix("tooltip: "))
            .map(str::to_string);
        // The pointer leaves: the next frame is as it was.
        self.look(bag, hub);
        tip
    }

    fn shows(&self, text: &str) -> bool {
        self.st.shows(text)
    }

    /// The widget of this id is drawn and on.
    fn on(&self, id: &str) -> bool {
        self.st.find_id(id).is_some_and(|s| !s.off)
    }

    /// The widget of this id is drawn and off.
    fn off(&self, id: &str) -> bool {
        self.st.find_id(id).is_some_and(|s| s.off)
    }
}

/// A healing stack of three, as a new character carries (START.md 4).
fn kit() -> ItemSummary {
    let mut kit = item(7, "kit", &["Heals 30 health"], &[]);
    kit.template = "kit".into();
    kit.components.clear();
    kit.quantity = 3;
    kit.cap = 5;
    kit.what = "Supplies".into();
    kit
}

#[test]
fn coin_is_said_in_units_and_never_as_a_row_of_digits() {
    let words = |silver| -> String {
        let parts: Vec<String> = coin_words(silver).into_iter().map(|(t, _)| t).collect();
        parts.join(" ")
    };
    assert_eq!(words(0), "No coin");
    assert_eq!(words(-5), "No coin");
    assert_eq!(words(40), "40 silver");
    assert_eq!(words(100), "1 gold");
    assert_eq!(words(215), "2 gold 15 silver");
    // A price ten times another is a digit longer in gold, and the thousands stand apart.
    assert_eq!(words(12_345_678), "123,456 gold 78 silver");
    assert_eq!(words(MAX_PRICE), "100,000,000 gold");
    let colours: Vec<[f32; 4]> = coin_words(215).into_iter().map(|p| p.1).collect();
    assert_eq!(colours, [GOLD, SILVER]);
}

/// What the inventory says of the things a new character carries (the hub words what they
/// do, gm-content `item_words`): a stack by its name and how many,
/// a made thing by its numbers, a part by its material, nothing by its id.
#[test]
fn the_things_a_new_character_carries_are_said_in_the_table_s_words() {
    let sword = item(
        1,
        "sword",
        &["Slash damage +11%", "Electric damage +10%"],
        &BEST,
    );
    assert_eq!(
        facts(&sword),
        [
            "Slash damage +11%",
            "Electric damage +10%",
            "Quality 250 of 250"
        ]
    );
    assert_eq!((title(&sword).as_str(), kind(&sword)), ("Sword", "Weapon"));
    let kit = kit();
    assert_eq!(title(&kit), "Bandage \u{d7}3");
    assert_eq!(kind(&kit), "Supplies");
    assert_eq!(facts(&kit), ["Heals 30 health"]);
    assert_eq!(carried(&kit).as_deref(), Some("3 of 5 carried"));
    assert_eq!(carried(&sword), None);
    let part = item(3, "", &[], &["catalyst/ember"]);
    assert_eq!(title(&part), "Ember");
    // A template the table does not know is its id without the underscore, never a key.
    let odd = item(8, "moon_blade", &[], &BEST);
    assert_eq!(title(&odd), "moon blade");
}

/// A weapon these hands cannot use (ITEMS.md 2; a Thief in the First Person style finds
/// her dagger in the inventory, START.md 4): it is dim in the grid, the lines under it say
/// why in a whole sentence for this character, Wear is off with that reason, and it can
/// still be put in storage.
#[test]
fn a_weapon_the_hands_cannot_use_says_why_and_is_not_worn() {
    let hub = shop();
    let dagger = item(
        4,
        "dagger",
        &["Slash damage +2%"],
        &["core/tin", "frame/oak"],
    );
    let mut dagger = of_quality(dagger, 20);
    dagger.fits = false;
    hub.0.borrow_mut().items.push(dagger);
    let mut run = Run::new(false);
    run.hands.style = gm_core::vocab::Mode::Fps;
    let mut bag = Bag::inventory(&hub, S, ME, run.t);
    run.look(&mut bag, &hub);
    assert!(run.on("bag.wear"), "the sword is worn as before");
    run.click(&mut bag, "#bag.item.dagger", &hub);
    run.look(&mut bag, &hub);
    let why = "First Person has no use for Dagger. It takes bows and guns.";
    assert!(run.shows(why), "{}", run.st.dump());
    assert!(run.shows("Slash damage +2%") && run.shows("Quality 20 of 250"));
    assert!(run.off("bag.wear") && run.on("bag.store"));
    assert!(run.st.find_id("bag.item.dagger").is_some_and(|s| s.off));
    let tip = run.tip_of(&mut bag, "bag.wear", &hub).expect("a reason");
    assert!(tip.starts_with("Wear / First Person has no use"), "{tip}");
    // Nothing is sold without a stall: the button says where one is opened, and with what.
    let tip = run.tip_of(&mut bag, "bag.sell", &hub).expect("a reason");
    assert!(tip.contains("in the Market and press B."), "{tip}");
    // In another style the hub refuses a gun and nothing else: the sentence is that one.
    run.hands.style = gm_core::vocab::Mode::Action;
    run.look(&mut bag, &hub);
    assert!(run.shows("A gun is only for the First Person style."));
}

/// Every off button of the inventory, the storage, the price and a stall says why
/// (mockup 15): with the pointer resting on it, a tip of its word and a sentence.
#[test]
fn every_off_button_says_why() {
    let hub = shop();
    hub.0.borrow_mut().items.push(kit());
    hub.0.borrow_mut().bar = vec![None; 4];
    let mut run = Run::new(false);
    let mut bag = Bag::inventory(&hub, S, ME, run.t);
    // Every state of the inventory's buttons: a sword, a worn sword, a part, a stack
    // off the bar, nothing picked, and an answer still waited for.
    hub.0.borrow_mut().items[1].worn = true;
    let mut seen_off = std::collections::BTreeSet::new();
    let picks = [
        "#bag.item.sword",
        "#bag.item.sword.2",
        "#bag.item.catalyst_ember",
        "#bag.item.kit",
    ];
    let mut check = |run: &mut Run, bag: &mut Bag, state: &str| {
        run.look(bag, &hub);
        let off: Vec<(String, String)> = run
            .st
            .seen
            .iter()
            .filter(|s| s.off && s.kind != SeenKind::Row)
            .map(|s| {
                (
                    s.id.as_ref().expect("an id").as_str().to_string(),
                    s.text.clone(),
                )
            })
            .collect();
        for (id, words) in off {
            let tip = run.tip_of(bag, &id, &hub);
            let tip = tip.unwrap_or_else(|| panic!("{state}: {id} is off and says nothing"));
            let (word, why) = tip.split_once(" / ").unwrap_or((&tip, ""));
            assert_eq!(word, words, "{state}: {id}");
            assert!(why.len() > 12 && why.ends_with('.'), "{state}: {id}: {tip}");
            seen_off.insert(id);
        }
    };
    for pick in picks {
        run.click(&mut bag, pick, &hub);
        check(&mut run, &mut bag, pick);
    }
    bag.picked = NONE;
    check(&mut run, &mut bag, "nothing picked");
    bag.picked = 0;
    hub.0.borrow_mut().hold = true;
    bag.read(&hub, List::Inventory);
    check(&mut run, &mut bag, "waiting");
    hub.0.borrow_mut().hold = false;
    // The storage with nothing picked, the price with none named, a stall with nothing
    // picked.
    let mut storage = Bag::inventory(&hub, S, ME, run.t);
    storage.page = Page::Storage;
    storage.read(&hub, List::Storage);
    check(&mut run, &mut storage, "storage");
    let mut price = Bag::inventory(&hub, S, ME, run.t);
    price.page = Page::Price;
    price.selling = Some(1);
    check(&mut run, &mut price, "price");
    let mut stall = Bag::stall(&hub, S, ME, 5, "Smith", run.t);
    check(&mut run, &mut stall, "stall");
    let all: Vec<&str> = seen_off.iter().map(String::as_str).collect();
    assert_eq!(
        all,
        [
            "bag.sell",
            "bag.store",
            "bag.use",
            "bag.wear",
            "price.list_it",
            "stall.act",
            "storage.take"
        ]
    );
}

/// The inventory's window closes alone (its button, Escape) and says so; the inventory
/// stays the keeper of what is worn for my character's window beside it, whose gear
/// shows the places and takes a thing off by its own button (CLIENT.md 4.5.1).
#[test]
fn the_inventory_keeps_the_list_for_the_gear_when_its_window_is_closed() {
    let hub = shop();
    {
        let mut shop = hub.0.borrow_mut();
        shop.items[0].worn = true;
        shop.items[0].worn_in = PLACE_WEAPON;
    }
    let mut run = Run::beside(Tab::Gear);
    let mut bag = Bag::inventory(&hub, S, ME, run.t);
    run.look(&mut bag, &hub);
    assert_eq!(run.click(&mut bag, "#bag.close", &hub), BagAction::Close);
    assert!(!bag.show_grid);
    run.look(&mut bag, &hub);
    assert!(run.st.find_id("bag.item.sword").is_none());
    assert!(
        run.shows("#sheet.place.weapon says \"Sword\""),
        "{}",
        run.st.dump()
    );
    assert!(run.shows("Main hand") && run.shows("Off hand") && run.shows("Accessory"));
    // The main hand is the place picked as the tab opens: its thing comes off.
    assert_eq!(
        run.click(&mut bag, "#sheet.take_off", &hub),
        BagAction::TakeOff { item: 1 }
    );
    // On its way, the button waits and the place says so.
    run.look(&mut bag, &hub);
    assert!(run.shows("#sheet.take_off off") && run.shows(w(W::UiInventoryTakingOff)));
    hub.0.borrow_mut().items[0].worn = false;
    assert_eq!(bag.worn(&hub, 1, Ok(())), None);
    run.look(&mut bag, &hub);
    assert!(run.shows(w(W::UiInventoryTakenOff)), "{}", run.st.dump());
    // An empty place has nothing to take off, and its button says so.
    assert!(run.shows("#sheet.take_off off"));
    assert!(run.shows(w(W::UiGearWearingNothing)));
    // The gear's own button brings the inventory's window back.
    assert_eq!(
        run.click(&mut bag, "#sheet.inventory", &hub),
        BagAction::None
    );
    assert!(bag.show_grid);
    let escape = run.key(&mut bag, Key::Escape, &hub);
    assert_eq!(escape, BagAction::Close);
    assert!(!bag.show_grid, "Escape closed the window on top, not both");
}

/// ITEMS.md 2: a sword dropped on the left hand's place is worn there (`WearIn`), on the
/// right hand's as itself (`Wear`); a jerkin is nothing to the left hand; and what is
/// worn in each hand sits in its own place.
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
        let cuirass = item(
            9,
            "cuirass",
            &["Weapon damage taken \u{2212}10%"],
            &BEST[..2],
        );
        let mut cuirass = of_quality(cuirass, 220);
        cuirass.place = PLACE_ARMOUR;
        cuirass.what = "Armour".into();
        shop.items.push(cuirass);
    }
    let mut run = Run::new(false);
    let mut bag = Bag::inventory(&hub, S, ME, run.t);
    // The inventory alone has no places (EQUIPMENT.md 4): the gear beside it has.
    run.look(&mut bag, &hub);
    assert!(run.st.find_id("sheet.place.weapon").is_none() && run.on("bag.gear"));
    assert_eq!(run.click(&mut bag, "#bag.gear", &hub), BagAction::Gear);
    run.beside = Some(Bench::new(Scene::of("soldier"), Tab::Gear));
    run.look(&mut bag, &hub);
    assert!(bag.show_grid);
    for place in ["weapon", "off", "armour"] {
        assert!(run.st.find_id(&format!("sheet.place.{place}")).is_some());
    }
    // The plain sword onto the left hand: worn there, not in its own place.
    assert_eq!(
        run.drag(&mut bag, "#bag.item.sword.2", "#sheet.place.off", &hub),
        BagAction::WearIn {
            item: 2,
            place: PLACE_OFF
        }
    );
    assert_eq!(bag.worn(&hub, 2, Ok(())), None);
    run.pass(ZONE_GAP + Duration::from_millis(1));
    // The best sword onto the right hand: its own place.
    assert_eq!(
        run.drag(&mut bag, "#bag.item.sword", "#sheet.place.weapon", &hub),
        BagAction::Wear { item: 1 }
    );
    assert_eq!(bag.worn(&hub, 1, Ok(())), None);
    run.pass(ZONE_GAP + Duration::from_millis(1));
    // A jerkin dropped on the left hand is nothing; on the body it is worn.
    assert_eq!(
        run.drag(&mut bag, "#bag.item.cuirass", "#sheet.place.off", &hub),
        BagAction::None
    );
    assert_eq!(
        run.drag(&mut bag, "#bag.item.cuirass", "#sheet.place.armour", &hub),
        BagAction::Wear { item: 9 }
    );
    assert_eq!(bag.worn(&hub, 9, Ok(())), None);
    // Worn in each hand, each sits in its own place and its cell says so.
    {
        let mut shop = hub.0.borrow_mut();
        shop.items[0].worn = true;
        shop.items[0].worn_in = PLACE_WEAPON;
        shop.items[1].worn = true;
        shop.items[1].worn_in = PLACE_OFF;
    }
    let mut bag = Bag::inventory(&hub, S, ME, run.t);
    run.look(&mut bag, &hub);
    assert!(run.shows("#bag.item.sword says \"Worn\""));
    assert!(run.shows("#bag.item.sword.2 says \"Worn\""));
    assert!(
        run.shows("Weapon \u{b7} Worn: Main hand"),
        "{}",
        run.st.dump()
    );
    run.click(&mut bag, "#bag.item.sword.2", &hub);
    run.look(&mut bag, &hub);
    assert!(run.shows("Weapon \u{b7} Worn: Off hand"));
    assert!(run.shows("#sheet.place.weapon says \"Sword\""));
    assert!(run.shows("#sheet.place.off says \"Sword\""));
}

/// My character's window and the inventory's stand together (CLIENT.md 4.5.1): the
/// inventory docked at the frame's right edge, the gear's places in sight left of it. A
/// frame of 640 dots has room for one of them whole: beside the inventory the window is
/// the gear's places alone, whole and with its close button; another of its tabs puts the
/// inventory away, and the inventory opened over another tab turns it to the gear. Where
/// both fit, a wearable thing dragged out of the grid while the gear is not shown asks for
/// it, and lands on its hand once it is.
#[test]
fn the_gear_stands_beside_the_inventory() {
    let hub = shop();
    let mut run = Run::beside(Tab::Gear);
    let mut bag = Bag::inventory(&hub, S, ME, run.t);
    assert_eq!(bag.name(), "inventory");
    run.look(&mut bag, &hub);
    assert!(run.shows("2 gold 15 silver") && run.st.find_id("sheet.place.weapon").is_some());
    let docked = run.st.find_id("bag.close").expect("the window").rect;
    assert!(docked.x + docked.w <= 1280.0 - 2.0 * 10.0);
    for place in PLACE_NAMES {
        let at = run
            .st
            .find_id(&format!("sheet.place.{place}"))
            .expect("a place")
            .rect;
        assert!(at.x + at.w < docked.x, "{place} is under the inventory");
    }
    // Nothing of the window is under the inventory, and none of it is cut.
    let left = run.st.find_id("bag").map_or(docked.x, |b| b.rect.x);
    for id in ["sheet.close", "sheet.tab.journey"] {
        let at = run.st.find_id(id).expect("the window is whole").rect;
        assert!(at.x + at.w < left, "{id} {at:?}");
    }
    assert!(run.st.clipped.is_empty(), "{:?}", run.st.clipped);
    assert_eq!(
        run.drag(&mut bag, "#bag.item.sword", "#sheet.place.weapon", &hub),
        BagAction::Wear { item: 1 }
    );
    assert_eq!(bag.worn(&hub, 1, Ok(())), None);
    run.pass(ZONE_GAP + Duration::from_millis(1));
    // Another tab puts the inventory away, and is whole the frame after.
    run.click(&mut bag, "#sheet.tab.me", &hub);
    run.look(&mut bag, &hub);
    assert!(run.st.find_id("bag.close").is_none() && run.shows("#sheet.points.str.plus"));
    // The inventory opened over it brings the gear's places back.
    bag.show_grid = true;
    run.look(&mut bag, &hub);
    assert!(run.shows("#sheet.place.weapon") && run.st.find_id("bag.close").is_some());
    // The window opened on a tab of its own over the inventory: that is what was asked for.
    run.beside = Some(Bench::new(Scene::of("soldier"), Tab::Skills));
    run.look(&mut bag, &hub);
    assert!(run.st.find_id("bag.close").is_none() && run.shows("#sheet.skill.0"));
    // In a frame wide enough the two stand side by side, whole.
    let mut wide = Run::beside(Tab::Gear);
    wide.size = (1920.0, 1080.0);
    let mut bag = Bag::inventory(&hub, S, ME, wide.t);
    wide.look(&mut bag, &hub);
    let docked = wide.st.find_id("bag.close").expect("the window").rect;
    let close = wide
        .st
        .find_id("sheet.close")
        .expect("the window beside it")
        .rect;
    assert!(close.x + close.w < docked.x - 270.0 * 2.0 + 22.0 * 2.0);
    // On another tab the places are not shown: a sword lifted out of the grid asks for them.
    wide.beside = Some(Bench::new(Scene::of("soldier"), Tab::Skills));
    wide.asked.clear();
    wide.drag(&mut bag, "#bag.item.sword.2", "#bag.storage", &hub);
    assert!(wide.asked.contains(&BagAction::Gear), "{:?}", wide.asked);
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
    assert!(!run.shows("You carry nothing") && run.off("bag.wear"));
    run.look(&mut bag, &hub);
    // The purse in words, each thing by its name, and the one picked in words: what it
    // is, where it sits, the table's line about it, what it does. No id of a template.
    assert!(run.shows("2 gold 15 silver"));
    assert!(run.shows("#bag.item.sword says \"Sword\""));
    assert!(run.shows("#bag.item.catalyst_ember says \"Ember\""));
    assert!(run.shows("Weapon \u{b7} In your inventory"));
    assert!(run.shows("A one-handed blade. Quick, and it leaves a hand free for a shield."));
    assert!(
        run.shows("Slash damage +11% \u{b7} Electric damage +10% \u{b7} Quality 250 of 250"),
        "{}",
        run.st.dump()
    );
    assert!(run.st.clipped.is_empty(), "{:?}", run.st.clipped);
    assert!(run.st.cut_cells.is_empty(), "{:?}", run.st.cut_cells);
    // Nothing to sell at without a stall here.
    assert!(run.off("bag.sell") && run.on("bag.store"));
    // Enter with the keyboard nowhere does nothing (it is the chat's key a moment
    // before); with the keyboard on the grid it is the picked thing's lead action.
    assert_eq!(run.key(&mut bag, Key::Enter, &hub), BagAction::None);

    // Wear: the zone is asked, not the hub; the screen waits and offers nothing
    // meanwhile; the zone's answer brings the inventory again.
    assert_eq!(
        run.click(&mut bag, "#bag.wear", &hub),
        BagAction::Wear { item: 1 }
    );
    run.look(&mut bag, &hub);
    assert!(run.off("bag.wear") && run.off("bag.store"));
    // An answer about another item is not this screen's: it is said elsewhere, and
    // the screen goes on waiting.
    assert_eq!(
        bag.worn(&hub, 2, Ok(())).as_deref(),
        Some("What you wear has changed.")
    );
    run.look(&mut bag, &hub);
    assert!(run.off("bag.wear"));
    hub.0.borrow_mut().items[0].worn = true;
    hub.0.borrow_mut().items[0].worn_in = PLACE_WEAPON;
    assert_eq!(bag.worn(&hub, 1, Ok(())), None);
    run.look(&mut bag, &hub);
    assert!(run.shows("#bag.item.sword says \"Worn\"") && run.shows("Worn."));
    assert!(run.shows("Weapon \u{b7} Worn: Main hand"));
    // What is worn is not for sale and not for the storage; it comes off. Asked inside
    // the zone's second, the take-off waits its turn: the cell and the lines say so, and
    // it is sent when the second has passed, once.
    run.keeps = true;
    assert!(run.on("bag.wear") && run.shows("#bag.wear says \"Take off\""));
    assert!(run.off("bag.sell") && run.off("bag.store"));
    run.asked.clear();
    assert_eq!(run.click(&mut bag, "#bag.wear", &hub), BagAction::None);
    run.look(&mut bag, &hub);
    assert!(run.shows("#bag.item.sword says \"Taking off...\""));
    assert!(run.shows("Weapon \u{b7} Taking off...") && run.off("bag.wear"));
    assert!(run.asked.is_empty(), "{:?}", run.asked);
    run.pass(ZONE_GAP + Duration::from_millis(1));
    run.look(&mut bag, &hub);
    assert_eq!(run.asked, [BagAction::TakeOff { item: 1 }]);
    // The zone's refusal is said as the zone said it, and the screen is usable again.
    assert_eq!(
        bag.worn(&hub, 1, Err(w(W::SaidNotInFightText).into())),
        None
    );
    run.look(&mut bag, &hub);
    assert!(run.shows(w(W::SaidNotInFightText)) && run.on("bag.wear"));
    // A zone that never answers is not waited for for ever.
    run.pass(ZONE_GAP + Duration::from_millis(1));
    run.click(&mut bag, "#bag.wear", &hub);
    run.pass(PATIENCE + Duration::from_millis(1));
    run.look(&mut bag, &hub);
    assert!(run.shows("The game server did not answer. Try again."));

    // The other sword is picked: what was said of the first is gone. A part is worn
    // nowhere.
    run.click(&mut bag, "#bag.item.sword.2", &hub);
    run.look(&mut bag, &hub);
    assert!(!run.shows("did not answer") && run.shows("Slash damage +2%"));
    run.click(&mut bag, "#bag.item.catalyst_ember", &hub);
    run.look(&mut bag, &hub);
    assert!(run.off("bag.wear"));
    assert!(run.shows("Element Stone \u{b7} In your inventory"));

    // Into the storage, seen there, and out again.
    run.click(&mut bag, "#bag.store", &hub);
    run.look(&mut bag, &hub);
    assert!(run.shows("Stored.") && run.st.find_id("bag.item.catalyst_ember").is_none());
    // What was picked went: nothing is picked now, and nothing acts until the person
    // picks again.
    assert!(run.off("bag.store") && run.off("bag.wear"));
    run.click(&mut bag, "#bag.storage", &hub);
    assert_eq!(bag.page, Page::Storage);
    run.look(&mut bag, &hub);
    assert!(run.shows("#storage.item.catalyst_ember says \"Ember\""));
    assert!(run.shows("Element Stone \u{b7} In your storage"));
    run.click(&mut bag, "#storage.take", &hub);
    run.look(&mut bag, &hub);
    assert!(run.shows("It is in your inventory.") && run.off("storage.take"));
    run.click(&mut bag, "#storage.back", &hub);
    assert_eq!(bag.page, Page::Inventory);

    // Selling: a price in gold and silver, said back in words before it goes.
    run.click(&mut bag, "#bag.item.sword.2", &hub);
    run.click(&mut bag, "#bag.sell", &hub);
    assert_eq!(bag.page, Page::Price);
    run.look(&mut bag, &hub);
    assert!(run.shows("Name a price first.") && run.off("price.list_it"));
    assert_eq!(run.st.focus(), Some("price.gold"));
    run.typed(&mut bag, "1", &hub);
    run.typed(&mut bag, "x", &hub);
    // An amount pasted with anything but digits in it is not taken: 12.50 is not 1250.
    run.typed(&mut bag, "2.50", &hub);
    run.click(&mut bag, "#price.silver", &hub);
    run.typed(&mut bag, "205", &hub);
    run.look(&mut bag, &hub);
    assert!(
        run.shows("Gold: 1") && run.shows("Silver: 20"),
        "digits only, two of silver"
    );
    assert!(run.shows("For 1 gold 20 silver"));
    run.click(&mut bag, "#price.list_it", &hub);
    // The page changes between two frames: the frame that took the answer was still
    // the price's.
    run.look(&mut bag, &hub);
    assert_eq!(bag.page, Page::Inventory);
    assert!(run.shows("It is in your stall."));
    assert!(hub.0.borrow().asked.contains(&PlayerEcon::StallList {
        item: 2,
        price: 120
    }));
    // Escape closes.
    assert_eq!(run.key(&mut bag, Key::Escape, &hub), BagAction::Close);
}

/// The zone takes one wear a session at a time and one a second (ITEMS.md 5), and a
/// player drags faster: a helm and then a jerkin, a dagger and then a sword into the same
/// hand. Nothing is lost and nothing is asked twice: what cannot go yet waits its turn,
/// is shown as on its way on its cell and in its place, and is sent when the zone would
/// take it, in the order it was asked.
#[test]
fn what_is_asked_faster_than_the_zone_takes_it_waits_its_turn() {
    let hub = shop();
    {
        let mut shop = hub.0.borrow_mut();
        let mut cuirass = item(
            9,
            "cuirass",
            &["Weapon damage taken \u{2212}10%"],
            &BEST[..2],
        );
        cuirass.place = PLACE_ARMOUR;
        let mut helm = item(8, "helm", &["Weapon damage taken \u{2212}4%"], &BEST[..2]);
        helm.place = PLACE_HEAD;
        shop.items.extend([cuirass, helm]);
    }
    let mut run = Run::beside(Tab::Gear);
    let mut bag = Bag::inventory(&hub, S, ME, run.t);
    run.look(&mut bag, &hub);
    // Three drags, one after another, no time between them.
    let first = run.drag(&mut bag, "#bag.item.helm", "#sheet.place.head", &hub);
    assert_eq!(first, BagAction::Wear { item: 8 });
    let second = run.drag(&mut bag, "#bag.item.cuirass", "#sheet.place.armour", &hub);
    let third = run.drag(&mut bag, "#bag.item.sword", "#sheet.place.weapon", &hub);
    assert_eq!((second, third), (BagAction::None, BagAction::None));
    // The same thing dragged again is not asked twice.
    run.drag(&mut bag, "#bag.item.cuirass", "#sheet.place.armour", &hub);
    run.look(&mut bag, &hub);
    assert_eq!(run.asked, [BagAction::Wear { item: 8 }], "one ask is out");
    // Each is on its way: its cell says so, its place shows it and says so.
    for cell in ["helm", "cuirass", "sword"] {
        assert!(
            run.shows(&format!("#bag.item.{cell} says \"Wearing...\"")),
            "{cell}"
        );
    }
    assert!(run.shows("#sheet.place.armour says \"Jerkin\""));
    assert!(run.shows("#sheet.place.weapon says \"Sword\""));
    assert!(run.shows(w(W::UiInventoryWearing)));
    // The zone answers the first; the hub's lists are asked again; inside the zone's
    // second nothing more is sent.
    hub.0.borrow_mut().items[4].worn = true;
    hub.0.borrow_mut().items[4].worn_in = PLACE_HEAD;
    assert_eq!(bag.worn(&hub, 8, Ok(())), None);
    run.look(&mut bag, &hub);
    assert_eq!(run.asked.len(), 1);
    assert!(
        run.shows("#bag.item.helm says \"Worn\"")
            && !run.shows("#bag.item.helm says \"Wearing...\"")
    );
    // The second passes: the next goes, and only it.
    run.pass(ZONE_GAP + Duration::from_millis(1));
    run.look(&mut bag, &hub);
    assert_eq!(run.asked[1..], [BagAction::Wear { item: 9 }]);
    // The zone calls it too soon all the same (its clock, not ours): it goes again by
    // itself after the second, and nothing is said of it.
    let too_soon = Err(w(W::SaidOneAtATimeText).to_string());
    assert_eq!(bag.worn(&hub, 9, too_soon), None);
    run.look(&mut bag, &hub);
    assert!(
        !run.shows("One thing at a time") && run.shows("#bag.item.cuirass says \"Wearing...\"")
    );
    run.pass(ZONE_GAP + Duration::from_millis(1));
    run.look(&mut bag, &hub);
    assert_eq!(run.asked[2..], [BagAction::Wear { item: 9 }]);
    // A refusal of the thing itself is said at that thing: it is picked, and the lines
    // under the grid are its; the line goes on with the next.
    assert_eq!(
        bag.worn(&hub, 9, Err(w(W::SaidNotInFightText).into())),
        None
    );
    run.look(&mut bag, &hub);
    assert!(run.shows("#bag.item.cuirass picked") && run.shows(w(W::SaidNotInFightText)));
    run.pass(ZONE_GAP + Duration::from_millis(1));
    run.look(&mut bag, &hub);
    assert_eq!(run.asked[3..], [BagAction::Wear { item: 1 }]);
    assert_eq!(bag.worn(&hub, 1, Ok(())), None);
    // Nothing is left to send.
    run.pass(ZONE_GAP + Duration::from_millis(1));
    run.look(&mut bag, &hub);
    assert_eq!(run.asked.len(), 4);

    // What is not sent yet is dropped when the body dies or the page is left.
    let mut bag = Bag::inventory(&hub, S, ME, run.t);
    run.look(&mut bag, &hub);
    run.asked.clear();
    run.click(&mut bag, "#bag.item.sword.2", &hub);
    assert_eq!(
        run.click(&mut bag, "#bag.wear", &hub),
        BagAction::Wear { item: 2 }
    );
    run.click(&mut bag, "#bag.item.cuirass", &hub);
    assert_eq!(run.click(&mut bag, "#bag.wear", &hub), BagAction::None);
    bag.drop_unsent();
    assert_eq!(bag.worn(&hub, 2, Ok(())), None);
    run.pass(ZONE_GAP + Duration::from_millis(1));
    run.look(&mut bag, &hub);
    assert_eq!(run.asked, [BagAction::Wear { item: 2 }]);

    // The bar the same way: arranged twice while the hub has not answered the first, the
    // hub is told the last arrangement, once.
    let hub = shop();
    hub.0.borrow_mut().items.push(kit());
    hub.0.borrow_mut().bar = vec![None; 4];
    let mut bag = Bag::inventory(&hub, S, ME, run.t);
    run.look(&mut bag, &hub);
    hub.0.borrow_mut().hold = true;
    run.drag(&mut bag, "#bag.item.kit", "#bag.quick.8", &hub);
    run.drag(&mut bag, "#bag.item.kit", "#bag.quick.9", &hub);
    run.drag(&mut bag, "#bag.item.kit", "#bag.quick.0", &hub);
    run.look(&mut bag, &hub);
    assert!(
        run.shows("#bag.quick.0 says \"Bandage\""),
        "shown before the hub has answered"
    );
    let held: Vec<_> = hub.0.borrow_mut().held.drain(..).collect();
    hub.0.borrow_mut().hold = false;
    for (filler, answer) in held {
        filler.fill(answer);
    }
    run.look(&mut bag, &hub);
    run.look(&mut bag, &hub);
    let set: Vec<PlayerEcon> = hub
        .0
        .borrow()
        .asked
        .iter()
        .filter(|op| matches!(op, PlayerEcon::SetBar { .. }))
        .cloned()
        .collect();
    let cells = |at: usize| {
        let mut cells = vec![None; 4];
        cells[at] = Some("kit".to_string());
        PlayerEcon::SetBar { cells }
    };
    assert_eq!(
        set,
        [cells(1), cells(3)],
        "the first, then the last; never the one between"
    );
    assert_eq!(
        hub.0.borrow().bar,
        vec![None, None, None, Some("kit".to_string())]
    );
}

/// The keyboard reaches the inventory (mockup 15): Tab to the grid, the arrows move the
/// pick, Enter is the picked thing's lead action (a stack on the bar is used, a thing
/// that can be worn is worn), and a stack used is counted again by the hub.
#[test]
fn the_keyboard_picks_and_enter_is_the_lead_action() {
    let hub = shop();
    hub.0.borrow_mut().items.insert(0, kit());
    hub.0.borrow_mut().bar = vec![None, Some("kit".into()), None, None];
    let mut run = Run::new(false);
    let mut bag = Bag::inventory(&hub, S, ME, run.t);
    run.look(&mut bag, &hub);
    assert!(run.shows("Bandage \u{d7}3") && run.shows("Supplies \u{b7} On your bar"));
    assert!(run.shows("Heals 30 health") && run.shows("3 of 5 carried"));
    assert!(run.on("bag.use") && run.off("bag.wear"));
    // (The window's own close button is the first thing Tab comes to.)
    run.key(&mut bag, Key::Tab, &hub);
    run.key(&mut bag, Key::Tab, &hub);
    assert_eq!(run.st.focus(), Some("bag.item"));
    // Enter on the stack: its cell's key is pressed for it (the second cell here).
    assert_eq!(
        run.key(&mut bag, Key::Enter, &hub),
        BagAction::Use { cell: 1 }
    );
    // The zone takes one off it; a moment later the hub is asked how many are left.
    hub.0.borrow_mut().items[0].quantity = 2;
    bag.spent(run.t);
    run.look(&mut bag, &hub);
    assert!(run.shows("Bandage \u{d7}3"));
    run.pass(Duration::from_secs(3));
    run.look(&mut bag, &hub);
    run.look(&mut bag, &hub);
    assert!(run.shows("Bandage \u{d7}2"), "{}", run.st.dump());
    // Right: the sword. Enter wears it.
    run.key(&mut bag, Key::Right, &hub);
    assert_eq!(bag.picked, 1);
    assert_eq!(
        run.key(&mut bag, Key::Enter, &hub),
        BagAction::Wear { item: 1 }
    );
    // The button does what Enter did.
    let mut bag = Bag::inventory(&hub, S, ME, run.t);
    assert_eq!(
        run.click(&mut bag, "#bag.use", &hub),
        BagAction::Use { cell: 1 }
    );
    let mut bag = Bag::inventory(&hub, S, ME, run.t);
    run.look(&mut bag, &hub);
    let at = run.at("#bag.item.kit");
    let press = |double| UiInput {
        cursor: at,
        pressed: true,
        down: true,
        double,
        ..Default::default()
    };
    assert_eq!(run.frame(&mut bag, &press(false), &hub), BagAction::None);
    assert_eq!(
        run.frame(&mut bag, &press(true), &hub),
        BagAction::Use { cell: 1 }
    );
    let full = gm_words::w(gm_words::W::SaidItemFullHealthText);
    bag.say(full, true);
    run.look(&mut bag, &hub);
    assert!(run.shows(full), "{}", run.st.dump());
    // Off the bar a stack is not used from here, and the button says what to do.
    hub.0.borrow_mut().bar = vec![None; 4];
    let mut bag = Bag::inventory(&hub, S, ME, run.t);
    run.look(&mut bag, &hub);
    assert!(run.off("bag.use") && run.shows("Supplies \u{b7} In your inventory"));
    let tip = run.tip_of(&mut bag, "bag.use", &hub).expect("a reason");
    assert!(tip.contains("Drag it onto your bar first."), "{tip}");
}

#[test]
fn the_count_follows_every_use_of_several() {
    let hub = shop();
    hub.0.borrow_mut().items.insert(0, kit());
    hub.0.borrow_mut().items[0].quantity = 4;
    hub.0.borrow_mut().bar = vec![Some("kit".into()), None, None, None];
    let mut run = Run::new(false);
    let mut bag = Bag::inventory(&hub, S, ME, run.t);
    run.look(&mut bag, &hub);
    let mut shown = Vec::new();
    for step in 0..80 {
        if step % 16 == 0 && step < 64 {
            let used = run.click(&mut bag, "#bag.use", &hub);
            assert_eq!(used, BagAction::Use { cell: 0 }, "{step}");
        }
        if step % 16 == 15 && step < 64 {
            hub.0.borrow_mut().items[0].quantity -= 1;
            if hub.0.borrow().items[0].quantity == 0 {
                hub.0.borrow_mut().items.remove(0);
            }
            bag.spent(run.t);
        }
        run.pass(Duration::from_millis(100));
        run.look(&mut bag, &hub);
        let left = (1..=4).find(|n| run.shows(&format!("Bandage \u{d7}{n}")));
        shown.push(left.unwrap_or(0));
    }
    assert_eq!([shown[10], shown[30], shown[46], shown[62]], [4, 3, 2, 1]);
    assert_eq!(shown[79], 0, "{shown:?}");
}

#[test]
fn the_count_follows_a_bandage_spent_by_its_key() {
    let hub = shop();
    hub.0.borrow_mut().items.insert(0, kit());
    hub.0.borrow_mut().bar = vec![Some("kit".into()), None, None, None];
    let asked = |hub: &Hub| {
        let shop = hub.0.borrow();
        let lists = |op: &&PlayerEcon| matches!(op, PlayerEcon::Inventory);
        shop.asked.iter().filter(lists).count()
    };
    let ms = Duration::from_millis;
    for (opened, hears) in [(-400, 100), (0, 300), (700, 800)] {
        let mut run = Run::new(false);
        let (mut spent, mut left) = (Spent::default(), [3, 0, 0, 0]);
        hub.0.borrow_mut().items[0].quantity = 3;
        assert_eq!(spent.saw(left, run.t), None);
        let mut bag = None;
        for now in (-1000..6000).step_by(50) {
            run.pass(ms(50));
            if now == opened {
                bag = Some(Bag::inventory(&hub, S, ME, run.t));
            }
            if now == 0 {
                left[0] = 2;
            }
            if now == hears {
                hub.0.borrow_mut().items[0].quantity = 2;
            }
            let at = spent.saw(left, run.t);
            let Some(bag) = &mut bag else { continue };
            if let Some(at) = at {
                bag.spent(at);
            }
            let before = asked(&hub);
            run.look(bag, &hub);
            assert!(
                now == opened || now == 900 || asked(&hub) == before,
                "{now}"
            );
            if now > opened + 100 && !(0..=950).contains(&now) {
                let n = if now < 0 { 3 } else { 2 };
                assert!(run.shows(&format!("Bandage \u{d7}{n}")), "{opened}, {now}");
            }
        }
    }
    let mut run = Run::new(false);
    let mut spent = Spent::default();
    spent.saw([3, 0, 0, 0], run.t);
    let at = spent.saw([2, 0, 0, 0], run.t).expect("one is spent");
    run.pass(ms(1000));
    let mut bag = Bag::inventory(&hub, S, ME, run.t);
    let before = asked(&hub);
    for _ in 0..80 {
        bag.spent(at);
        run.pass(ms(50));
        run.look(&mut bag, &hub);
    }
    assert_eq!(asked(&hub), before, "the list was asked for after it");
}

#[test]
fn why_a_use_did_nothing_is_said_as_long_as_a_toast() {
    let hub = shop();
    let mut run = Run::new(false);
    let mut bag = Bag::inventory(&hub, S, ME, run.t);
    run.look(&mut bag, &hub);
    let using = gm_words::w(gm_words::W::SaidItemUsingText);
    bag.say_for_now(using);
    run.pass(Duration::from_secs(4));
    run.look(&mut bag, &hub);
    assert!(run.shows(using), "{}", run.st.dump());
    run.pass(Duration::from_secs(2));
    run.look(&mut bag, &hub);
    assert!(!run.shows(using), "{}", run.st.dump());
    bag.say_for_now(using);
    bag.say("The bar is set.", false);
    run.pass(Duration::from_secs(20));
    run.look(&mut bag, &hub);
    assert!(run.shows("The bar is set."), "{}", run.st.dump());
}

/// With nothing carried the window says so in a sentence, and where to get something.
#[test]
fn an_empty_inventory_says_where_to_get_something() {
    let hub = shop();
    hub.0.borrow_mut().items.clear();
    hub.0.borrow_mut().coin = 20;
    let mut run = Run::new(false);
    let mut bag = Bag::inventory(&hub, S, ME, run.t);
    run.look(&mut bag, &hub);
    assert!(run.shows("You carry nothing yet. The sellers in the Market have"));
    assert!(run.shows("20 silver") && run.off("bag.wear") && run.off("bag.use"));
    assert!(run.st.clipped.is_empty(), "{:?}", run.st.clipped);
}

#[test]
fn what_was_picked_and_is_gone_is_not_replaced_by_its_neighbour() {
    // A keeper takes back what the buyer is looking at and puts something else in
    // its row: the buyer's Buy is refused, and after it nothing is picked.
    let hub = shop();
    hub.0.borrow_mut().listings = vec![ListingSummary {
        id: 71,
        item: item(11, "sword", &["Slash damage +11%"], &BEST),
        price: 5,
    }];
    let mut run = Run::new(false);
    let mut bag = Bag::stall(&hub, S, ME, 5, "Smith", run.t);
    run.look(&mut bag, &hub);
    hub.0.borrow_mut().listings = vec![ListingSummary {
        id: 72,
        item: item(
            12,
            "dagger",
            &["Slash damage +1%"],
            &["core/tin", "frame/oak"],
        ),
        price: 40_000,
    }];
    assert_eq!(
        run.click(&mut bag, "#stall.act", &hub),
        BagAction::Buy {
            stall: 5,
            listing: 71,
            price: 5
        }
    );
    assert_eq!(
        bag.bought(&hub, 71, Err(w(W::SaidNotForSaleText).into())),
        None
    );
    run.pass(ZONE_GAP + Duration::from_millis(1));
    run.look(&mut bag, &hub);
    assert!(run.shows(w(W::SaidNotForSaleText)));
    assert!(
        run.shows("#stall.item.dagger says \"400 gold\""),
        "the other thing is listed: {}",
        run.st.dump()
    );
    assert!(
        run.off("stall.act"),
        "and it is not picked: a second click buys nothing"
    );
    // Picked by the person, it can be bought.
    run.click(&mut bag, "#stall.item.dagger", &hub);
    assert_eq!(
        run.click(&mut bag, "#stall.act", &hub),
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
    run.click(&mut bag, "#bag.sell", &hub);
    assert_eq!(bag.page, Page::Price);
    run.typed(&mut bag, "5", &hub);
    hub.0.borrow_mut().items.remove(0);
    run.click(&mut bag, "#price.list_it", &hub);
    run.look(&mut bag, &hub);
    assert_eq!(bag.page, Page::Inventory);
    assert!(run.shows("That item is no longer in your inventory."));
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

/// ITEMS.md 6 (the owner, 2026-12-26: "At that action, also open the characters
/// inventory"): a stall opens with the character's own inventory beside it, left of it,
/// neither over the other; a thing of the inventory is picked and worn from there; the
/// inventory's own button puts it away and the stall stays; a frame too narrow for both
/// has the stall alone.
#[test]
fn the_inventory_stands_beside_a_stall() {
    let hub = shop();
    let mut run = Run::new(false);
    let mut bag = Bag::stall(&hub, S, ME, 5, "Smith", run.t);
    run.look(&mut bag, &hub);
    run.look(&mut bag, &hub);
    assert!(run.on("stall.close") && run.on("bag.close"));
    let (stall, pack) = (run.at("#stall.close"), run.at("#bag.close"));
    let apart = stall.0 - pack.0;
    assert!((270.0 * 2.0..290.0 * 2.0).contains(&apart), "{apart}");
    assert!(
        pack.0 > 270.0 * 2.0 - 40.0,
        "the inventory is in the frame: {pack:?}"
    );
    assert!(run.shows("Smith's stall") && run.shows("You have 2 gold 15 silver"));
    // What is carried is picked and worn from where it stands.
    run.click(&mut bag, "#bag.item.sword.2", &hub);
    run.click(&mut bag, "#bag.item.sword", &hub);
    run.look(&mut bag, &hub);
    assert!(run.on("bag.wear"), "{}", run.st.dump());
    let worn = run.click(&mut bag, "#bag.wear", &hub);
    assert_eq!(worn, BagAction::Wear { item: 1 });
    assert_eq!(bag.page, Page::Stall);
    assert_eq!(bag.worn(&hub, 1, Ok(())), None);
    // Its own button puts it away; the stall stays, and says so to nobody.
    let closed = run.click(&mut bag, "#bag.close", &hub);
    assert_eq!(closed, BagAction::None);
    run.look(&mut bag, &hub);
    assert!(run.st.find_id("bag.close").is_none() && run.on("stall.close"));
    assert_eq!(bag.page, Page::Stall);
    // Shown again (the inventory's key), it is there as it was.
    let keys = [Key::Inventory, Key::Equipment, Key::Sheet, Key::Character];
    assert_eq!(keys.map(|key| bag.hears(key)), [true, false, false, false]);
    for up in [true, false, true] {
        bag.show_or_hide();
        run.look(&mut bag, &hub);
        assert_eq!(run.st.find_id("bag.close").is_some(), up);
        assert!(run.on("stall.close"));
    }
    // A frame too narrow for both has the stall alone, whole.
    let mut narrow = Run {
        size: (800.0, 720.0),
        ..Run::new(false)
    };
    let mut bag = Bag::stall(&hub, S, ME, 5, "Smith", narrow.t);
    narrow.look(&mut bag, &hub);
    narrow.look(&mut bag, &hub);
    assert!(narrow.on("stall.close") && narrow.st.find_id("bag.close").is_none());
    bag.show_or_hide();
    assert!(bag.show_grid, "there is no room to show it or to hide it");
    let inventory = Bag::inventory(&hub, S, ME, narrow.t);
    assert_eq!(keys.map(|key| inventory.hears(key)), [true; 4]);
}

#[test]
fn what_was_done_is_said_in_the_window_it_was_done_in() {
    let hub = shop();
    hub.0.borrow_mut().listings = vec![ListingSummary {
        id: 71,
        item: item(11, "dagger", &["Slash damage +1%"], &BEST),
        price: 5,
    }];
    let mut run = Run::new(false);
    let mut bag = Bag::stall(&hub, S, ME, 5, "Smith", run.t);
    run.look(&mut bag, &hub);
    run.look(&mut bag, &hub);
    let between = run.at("#bag.close").0 + 10.0;
    let sides = |run: &Run, text: &str| -> Vec<bool> {
        let lines = run.st.seen.iter().filter(|s| s.text.contains(text));
        lines.map(|s| s.rect.x > between).collect()
    };
    let (stall, pack) = (vec![true], vec![false]);
    let later = |run: &mut Run, bag: &mut Bag| {
        run.pass(ZONE_GAP + Duration::from_millis(1));
        run.look(bag, &hub);
        run.look(bag, &hub);
    };
    let (bought, worn) = (w(W::UiStallBought), w(W::SaidWearDoneText));
    let (no_coin, not_there) = (w(W::SaidNoCoinPlainText), w(W::SaidWearNotThereText));

    run.click(&mut bag, "#stall.act", &hub);
    assert_eq!(bag.bought(&hub, 71, Err(no_coin.into())), None);
    later(&mut run, &mut bag);
    assert_eq!(sides(&run, "Not enough coin."), stall, "{}", run.st.dump());
    run.click(&mut bag, "#bag.item.sword.2", &hub);
    run.look(&mut bag, &hub);
    assert_eq!(sides(&run, "Not enough coin."), stall, "a pick beside it");
    run.click(&mut bag, "#stall.act", &hub);
    assert_eq!(bag.bought(&hub, 71, Ok(())), None);
    later(&mut run, &mut bag);
    assert_eq!(sides(&run, bought), stall);

    run.click(&mut bag, "#bag.item.sword", &hub);
    run.click(&mut bag, "#bag.wear", &hub);
    assert_eq!(bag.worn(&hub, 1, Ok(())), None);
    later(&mut run, &mut bag);
    assert_eq!(
        (sides(&run, worn), sides(&run, bought)),
        (pack.clone(), vec![])
    );
    run.click(&mut bag, "#bag.wear", &hub);
    assert_eq!(bag.worn(&hub, 1, Err(not_there.into())), None);
    later(&mut run, &mut bag);
    assert_eq!(sides(&run, not_there), pack);
    bag.say_for_now(w(W::SaidItemUsingText));
    run.look(&mut bag, &hub);
    assert_eq!(sides(&run, w(W::SaidItemUsingText)), pack);

    let using = w(W::SaidItemUsingText);
    bag.show_or_hide();
    run.look(&mut bag, &hub);
    assert!(sides(&run, using).is_empty(), "it goes with its window");
    bag.say_for_now(using);
    run.look(&mut bag, &hub);
    assert_eq!(sides(&run, using), stall, "the only window there is");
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
                    "axe",
                    &["Slash damage +3%"],
                    &["core/dragonbone", "frame/oak"],
                ),
                price: 5,
            },
            ListingSummary {
                id: 72,
                item: item(
                    12,
                    "sword",
                    &["Slash damage +11%", "Electric damage +10%"],
                    &BEST,
                ),
                price: 120,
            },
            ListingSummary {
                id: 73,
                item: item(
                    13,
                    "dagger",
                    &["Slash damage +1%"],
                    &["core/tin", "frame/oak"],
                ),
                price: 200,
            },
        ];
    }
    let mut run = Run::new(false);
    let mut bag = Bag::stall(&hub, S, ME, 5, "Smith", run.t);
    // Before the hub has answered: no "nothing is for sale", no comparison, no Buy.
    let idle = UiInput::default();
    run.frame(&mut bag, &idle, &hub);
    assert!(!run.shows("Nothing is for sale here") && !run.shows("You wear"));
    assert!(run.off("stall.act"));
    run.look(&mut bag, &hub);
    // Whose it is, what the buyer has, each thing with its price, and the one picked
    // beside what the buyer wears, with its price whole.
    assert!(run.shows("Smith's stall") && run.shows("You have 2 gold 15 silver"));
    assert!(run.shows("#stall.item.sword says \"1 gold 20 silver\""));
    assert!(run.shows("#stall.item.axe says \"5 silver\""));
    assert!(run.shows("Price: 5 silver"));
    assert!(
        run.shows("You wear Sword: Slash damage +2%"),
        "{}",
        run.st.dump()
    );
    assert!(run.st.clipped.is_empty(), "{:?}", run.st.clipped);
    assert!(run.st.cut_cells.is_empty(), "{:?}", run.st.cut_cells);

    // The second thing is bought: the zone is asked, by the listing and at its price.
    run.click(&mut bag, "#stall.item.sword", &hub);
    assert_eq!(
        run.click(&mut bag, "#stall.act", &hub),
        BagAction::Buy {
            stall: 5,
            listing: 72,
            price: 120
        }
    );
    run.look(&mut bag, &hub);
    assert!(run.off("stall.act"));
    // Meanwhile somebody else bought the first; nothing on the screen moves until the
    // zone answers this buy. An answer about another listing is not that answer.
    {
        let mut shop = hub.0.borrow_mut();
        shop.listings.remove(0);
        let bought = shop.listings.remove(0).item;
        shop.items.push(bought);
        shop.coin -= 120;
    }
    let asked = hub.0.borrow().asked.len();
    assert_eq!(
        bag.bought(&hub, 71, Err(w(W::SaidNotForSaleText).into()))
            .as_deref(),
        Some("An earlier purchase did not go through. That is no longer for sale.")
    );
    run.look(&mut bag, &hub);
    assert!(run.off("stall.act") && run.st.find_id("stall.item.axe").is_some());
    assert_eq!(
        hub.0.borrow().asked.len(),
        asked,
        "the lists were not asked again"
    );
    assert_eq!(bag.bought(&hub, 72, Ok(())), None);
    run.look(&mut bag, &hub);
    assert!(run.shows("Bought. It is in your inventory.") && run.shows("You have 95 silver"));
    assert!(run.shows("#stall.item.dagger says \"2 gold\""));
    assert!(run.st.find_id("stall.item.axe").is_none());
    // What was bought is gone from the stall: nothing is picked, and Buy is off until
    // the person picks (and the zone's second has passed).
    assert!(run.off("stall.act"));
    run.pass(ZONE_GAP + Duration::from_millis(1));
    run.look(&mut bag, &hub);
    assert!(run.off("stall.act"));
    run.click(&mut bag, "#stall.item.dagger", &hub);
    // A refusal is said in the zone's words, and the purse and the stall asked again.
    assert_eq!(
        run.click(&mut bag, "#stall.act", &hub),
        BagAction::Buy {
            stall: 5,
            listing: 73,
            price: 200
        }
    );
    assert_eq!(
        bag.bought(&hub, 73, Err(w(W::SaidNoCoinPlainText).into())),
        None
    );
    run.look(&mut bag, &hub);
    assert!(
        run.shows("Not enough coin. It costs 2 gold and you have 95 silver."),
        "{}",
        run.st.dump()
    );
    assert!(run.st.find_id("stall.item.dagger").is_some());
    // A zone that drops the request is not waited for for ever.
    run.pass(ZONE_GAP + Duration::from_millis(1));
    run.click(&mut bag, "#stall.act", &hub);
    run.pass(PATIENCE + Duration::from_millis(1));
    run.look(&mut bag, &hub);
    assert!(run.shows("The game server did not answer. Try again."));

    // The purchase went through and the lists could not be asked for again: the
    // purchase is what is said, the lists are called out of date, and nothing acts.
    run.pass(ZONE_GAP + Duration::from_millis(1));
    run.click(&mut bag, "#stall.act", &hub);
    hub.0.borrow_mut().deaf = Some(HubError::Busy);
    assert_eq!(bag.bought(&hub, 73, Ok(())), None);
    run.pass(ZONE_GAP + Duration::from_millis(1));
    run.look(&mut bag, &hub);
    assert!(run.shows(
        "Bought. It is in your inventory. This may be out of date. Close it and open it again."
    ));
    assert!(run.off("stall.act"));
    hub.0.borrow_mut().deaf = None;

    // At one's own stall the same screen takes things back instead.
    hub.0.borrow_mut().mine = true;
    let mut run = Run::new(true);
    let mut bag = Bag::stall(&hub, S, ME, 5, "Smith", run.t);
    run.look(&mut bag, &hub);
    assert!(run.shows("Your stall") && run.shows("#stall.act says \"Take back\""));
    assert_eq!(run.click(&mut bag, "#stall.act", &hub), BagAction::None);
    run.look(&mut bag, &hub);
    assert!(run.shows("It is back in your inventory."));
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
    assert!(run.shows("This stall has closed."));
    assert_eq!(run.key(&mut bag, Key::Escape, &hub), BagAction::Close);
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
    run.click(&mut bag, "#bag.store", &hub);
    run.look(&mut bag, &hub);
    assert!(run.shows("That item is no longer in your inventory.") && !run.shows("Log in again"));
    assert!(run.st.find_id("bag.item.sword.2").is_none() && run.off("bag.store"));
    // The same from the storage: a Take of what is no longer stored asks the storage
    // again.
    run.click(&mut bag, "#bag.storage", &hub);
    run.look(&mut bag, &hub);
    let back = hub.0.borrow_mut().stored.remove(0);
    hub.0.borrow_mut().items.push(back);
    run.click(&mut bag, "#storage.take", &hub);
    run.look(&mut bag, &hub);
    assert!(run.shows("That item is no longer in your inventory."));
    assert!(run.st.find_id("storage.item.sword").is_none());

    // A session that ended is said as that, when a list is refused for it.
    hub.0.borrow_mut().deaf = Some(HubError::Unauthorized);
    let mut bag = Bag::inventory(&hub, S, ME, run.t);
    run.look(&mut bag, &hub);
    assert!(run.shows("You were logged out. Log in again."));
    assert!(
        !run.shows("You carry nothing"),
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
    run.click(&mut bag, "#bag.storage", &hub);
    let empty = hub.0.borrow_mut().held.remove(0);
    hub.0.borrow_mut().hold = false;
    let moved = hub.0.borrow_mut().items.remove(2);
    hub.0.borrow_mut().stored.push(moved);
    bag.read(&hub, List::Storage);
    run.look(&mut bag, &hub);
    assert!(run.st.find_id("storage.item.catalyst_ember").is_some());
    empty.0.fill(empty.1);
    run.look(&mut bag, &hub);
    assert!(
        run.st.find_id("storage.item.catalyst_ember").is_some() && !run.shows("Nothing is stored"),
        "an older answer is not what is"
    );
}

/// The longest things these screens are ever given, on every page, at every size
/// (`ui::tests::SIZES`), laid out with the bundle's own faces and pieces: everything
/// inside its window and the frame, no id twice, nothing cut, every text at 4.5 to 1
/// against what is under it (`tidy` on the bundle holds a screen to all of it).
#[test]
fn every_page_is_whole_at_every_size() {
    for size in SIZES {
        let hub = shop();
        let crossbow = {
            let mut shop = hub.0.borrow_mut();
            shop.coin = MAX_PRICE;
            let mut crossbow = item(
                4,
                "crossbow",
                &[
                    "Electric damage taken \u{2212}11%",
                    "Other spell damage taken \u{2212}10%",
                ],
                &BEST,
            );
            crossbow.what = "Armour".into();
            crossbow.fits = false;
            shop.items.push(crossbow.clone());
            shop.items[1].worn = true;
            shop.items[1].does = vec![
                "Slash damage +11%".into(),
                "Air damage +10%".into(),
                "Quality 250 of 250".into(),
            ];
            // A part of the layer and the material with the longest names, and a stack
            // on the bar.
            shop.items[2] = item(3, "", &[], &["catalyst/thunderstone"]);
            shop.items.push(kit());
            shop.bar = vec![Some("kit".into()), Some("ball".into()), None, None];
            shop.stored = shop.items.clone();
            shop.listings = (0..12)
                .map(|i| ListingSummary {
                    id: i,
                    item: if i % 2 == 0 {
                        crossbow.clone()
                    } else {
                        item(30 + i, "", &[], &["catalyst/thunderstone"])
                    },
                    price: [MAX_PRICE - 1, 9_999_999, 12_345_678, 21_540][i as usize % 4],
                })
                .collect();
            crossbow
        };
        let t = Instant::now();
        let mut st = UiState::default();
        let mut pages = vec![
            (Bag::inventory(&hub, S, ME, t), true),
            (Bag::stall(&hub, S, ME, 5, "Smith", t), true),
        ];
        pages[0].0.picked = 3;
        let mut storage = Bag::inventory(&hub, S, ME, t);
        storage.page = Page::Storage;
        storage.read(&hub, List::Storage);
        let mut price = Bag::inventory(&hub, S, ME, t);
        price.page = Page::Price;
        price.selling = Some(crossbow.id);
        price.price = ["99999999".into(), "99".into()];
        pages.extend([(storage, true), (price, true)]);
        // The stall as its keeper sees it (the answer is made when it is asked for),
        // and one whose keeper's name is as long as a name gets.
        hub.0.borrow_mut().mine = true;
        pages.push((Bag::stall(&hub, S, ME, 5, "Smith", t), true));
        hub.0.borrow_mut().mine = false;
        hub.0.borrow_mut().closed = true;
        pages.push((
            Bag::stall(&hub, S, ME, 5, "A name of twenty-four b.", t),
            true,
        ));
        hub.0.borrow_mut().closed = false;
        // The longest things these screens say in answer.
        let notices = [
            "Your inventory is full. Put something in storage or sell it first.",
            "You sell from your own stall in the Market. Open one there first.",
            "You were logged out. Log in again.",
            "The game server had a problem. Try again in a moment.",
        ];
        for (n, (bag, _)) in pages.iter_mut().enumerate() {
            // Three times: the first frame is drawn before the hub's answers are
            // taken, the last with a notice and with a list called out of date.
            for round in 0..3 {
                if round == 2 {
                    bag.say(notices[n % notices.len()], true);
                    bag.old[0] = true;
                }
                let mut canvas = Recorder::with_bundle(size.0, size.1);
                let input = UiInput::default();
                let mut ui = Ui::begin(&mut canvas, &mut st, &input, bag.name(), PANEL_UNITS);
                // A phone's frame is a finger's: no key is drawn there.
                ui.touch = size == (1560.0, 720.0);
                let hands = Hands {
                    style: gm_core::vocab::Mode::Fps,
                    ..Hands::default()
                };
                let looks = ItemLooks::default();
                let mut alone = |_: &mut Ui<'_, Recorder>, _: GearFacts<'_>, _: Option<f32>| {
                    GearEvents::default()
                };
                bag.frame_with(&mut ui, &hub, true, t, looks, hands, &mut alone);
                ui.end();
                tidy(&canvas, &st, PANEL_UNITS);
                if size == (1560.0, 720.0) {
                    crate::ui::tests::words_apart(&st, bag.name());
                }
                // Every window fits 620 by 352 dots (the interface plan, 3.1), and a
                // page's stands ten dots from the frame's right edge.
                {
                    let scale = ui::scale_for(size, PANEL_UNITS, 0);
                    let window = canvas.grounds.first().expect("a window");
                    assert!(
                        window.h <= 352.0 * scale && window.w <= 620.0 * scale,
                        "{} at {size:?}: a window of {} by {} dots",
                        bag.name(),
                        window.w / scale,
                        window.h / scale
                    );
                    assert_eq!(window.x + window.w, size.0 - 10.0 * scale);
                    if std::env::var_os("GM_PRINT_WINDOWS").is_some() && round == 1 {
                        let dots = (window.w / scale, window.h / scale);
                        eprintln!("{} at {size:?}: {dots:?} dots", bag.name());
                    }
                }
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

/// My character's window beside the inventory's, every tab at every size, with the
/// bundle's faces: whole where the frame holds both, and where it does not the gear's
/// places beside the inventory or the tab alone, whole too; no id twice, nothing outside its window, every text readable.
#[test]
fn the_window_and_the_inventory_are_whole_together_at_every_size() {
    for size in SIZES {
        for tab in [Tab::Me, Tab::Gear, Tab::Skills, Tab::Journey] {
            let hub = shop();
            {
                let mut shop = hub.0.borrow_mut();
                shop.items[0].worn = true;
                shop.items[0].worn_in = PLACE_WEAPON;
                shop.items.push(kit());
            }
            let t = Instant::now();
            let mut st = UiState::default();
            let mut bag = Bag::inventory(&hub, S, ME, t);
            let mut bench = Bench::new(Scene::of("elder"), tab);
            for round in 0..3 {
                if round == 2 {
                    bag.say(w(W::UiInventoryWornFirst), true);
                }
                let mut canvas = Recorder::with_bundle(size.0, size.1);
                let input = UiInput::default();
                let need = crate::character::WIDE;
                let mut ui = Ui::begin(&mut canvas, &mut st, &input, "character", need);
                ui.touch = size == (1560.0, 720.0);
                ui.fit_window(need, crate::character::HIGH);
                let looks = ItemLooks::default();
                let mut beside = |ui: &mut Ui<'_, Recorder>, gear: GearFacts<'_>, dock| {
                    bench.beside(ui, gear, dock)
                };
                bag.frame_with(&mut ui, &hub, true, t, looks, Hands::default(), &mut beside);
                ui.end();
                tidy(&canvas, &st, need);
                assert!(
                    st.clipped.is_empty() && st.cut_cells.is_empty(),
                    "{tab:?} at {size:?}, round {round}: cut {:?} {:?}",
                    st.clipped,
                    st.cut_cells
                );
            }
        }
    }
}

/// The bar in the inventory (LOOK.md 3.2, ITEMS.md 4): four cells beside the grid's
/// foot with the stacks set on them and their keys; a stack dragged onto one sets it and
/// the hub is told; two cells dragged onto each other swap; a cell dragged into the grid
/// empties; gear is not a stack and sets nothing.
#[test]
fn a_stack_is_set_on_the_bar_by_a_drag_and_the_hub_keeps_it() {
    let hub = shop();
    {
        let mut shop = hub.0.borrow_mut();
        shop.items.push(kit());
        shop.bar = vec![None, None, None, None];
    }
    let mut run = Run::new(false);
    let mut bag = Bag::inventory(&hub, S, ME, run.t);
    run.look(&mut bag, &hub);
    for key in ["f", "8", "9", "0"] {
        assert!(run.st.find_id(&format!("bag.quick.{key}")).is_some());
        // Each cell's key is drawn as a cap, from the action map.
        assert!(run.shows(&key.to_uppercase()), "the cap of {key}");
    }
    assert_eq!(bag.bar().map(<[_]>::len), Some(4));
    // The stack onto the second cell: the hub is told, and the row shows it there.
    assert_eq!(
        run.drag(&mut bag, "#bag.item.kit", "#bag.quick.8", &hub),
        BagAction::None
    );
    run.look(&mut bag, &hub);
    assert!(run.shows("The bar is set."), "{:?}", bag.notice);
    assert_eq!(
        hub.0.borrow().bar,
        vec![None, Some("kit".to_string()), None, None]
    );
    assert_eq!(bag.bar(), Some(hub.0.borrow().bar.as_slice()));
    assert!(run.shows("#bag.quick.8 says \"Bandage\""));
    // The cell says how many, as the hotbar's does.
    assert!(run.shows("\u{d7}3"), "{}", run.st.dump());
    // A sword is gear, not a stack: dropped on a cell it sets nothing.
    run.drag(&mut bag, "#bag.item.sword", "#bag.quick.9", &hub);
    run.look(&mut bag, &hub);
    assert_eq!(hub.0.borrow().bar[2], None);
    // The cell onto the first: swapped, under F.
    run.drag(&mut bag, "#bag.quick.8", "#bag.quick.f", &hub);
    run.look(&mut bag, &hub);
    assert_eq!(
        hub.0.borrow().bar,
        vec![Some("kit".to_string()), None, None, None]
    );
    // The stack from the grid onto another cell while it sits on F: it moves (a kind
    // sits on one cell).
    run.drag(&mut bag, "#bag.item.kit", "#bag.quick.0", &hub);
    run.look(&mut bag, &hub);
    assert_eq!(
        hub.0.borrow().bar,
        vec![None, None, None, Some("kit".to_string())]
    );
    // The cell into the grid: empty again.
    run.drag(&mut bag, "#bag.quick.0", "#bag.item.sword", &hub);
    run.look(&mut bag, &hub);
    assert_eq!(hub.0.borrow().bar, vec![None, None, None, None]);
    assert!(run.st.clipped.is_empty(), "{:?}", run.st.clipped);
}

/// Every thing a player can hold has a picture of its own in the cell the inventory draws:
/// every template of the content (gear and what stacks) and every material, by the key
/// the committed bundle's manifest gives it, found in the bundle's atlas or its icon
/// sheet. On a screen the glyph of its kind stands in for a missing picture
/// (`ItemLooks::icon`); a thing that would need it fails here, not before a player's eyes.
/// (Until 2026-12-24 a stack was asked for its first material's picture, has no
/// material, and was drawn as the letters `ki`.)
#[test]
fn every_thing_the_content_defines_has_its_picture_in_a_cell() {
    let assets = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets");
    let read = |file: &str| {
        std::fs::read(format!("{assets}/built/content/{file}"))
            .unwrap_or_else(|e| panic!("{file}: {e}"))
    };
    let content = std::path::PathBuf::from(format!("{assets}/content"));
    let items = gm_content::items::load_items(&content).expect("the items");
    let manifest =
        gm_model::manifest::Manifest::decode(&read("manifest.gmc")).expect("the manifest");
    let atlas = gm_model::atlas::Atlas::decode(&read("ui.gma")).expect("the atlas");
    let sheet = gm_model::atlas::Atlas::decode(&read("icons.gma")).expect("the icon sheet");
    let looks = ItemLooks {
        manifest: Some(&manifest),
        pack: None,
    };
    let mut lacking = Vec::new();
    let mut seen = 0;
    let mut check = |what: &str, thing: &ItemSummary| {
        seen += 1;
        let key = looks.slot(thing).icon.unwrap_or_default();
        if key == "kind/item" || (atlas.icon(&key).is_none() && sheet.icon(&key).is_none()) {
            lacking.push(format!("{what} ({key})"));
        }
    };
    for template in items.template_ids() {
        let mut thing = item(1, &template, &[], &["core/iron", "frame/oak"]);
        if let Some((cap, _)) = items.stack(&template) {
            thing.components.clear();
            thing.place = PLACE_NONE;
            (thing.quantity, thing.cap) = (1, cap);
        }
        check(&template, &thing);
    }
    for (material, _) in items.wares() {
        check(material, &item(2, "", &[], &[material]));
    }
    assert!(seen > 50, "{seen} things");
    // The three the bundle has no picture for (two armours and the ring have no model to
    // bake one from; six on 2026-12-24): the glyph of their kind is what a player sees.
    // This list only shrinks: a thing that gets its picture must leave it, and no other may
    // lack one.
    const NO_PICTURE_YET: [&str; 3] = [
        "mail_shirt (kind/item)",
        "plate (kind/item)",
        "ring (kind/item)",
    ];
    assert_eq!(
        lacking, NO_PICTURE_YET,
        "the things without a picture of their own in the bundle"
    );
}

fn dressed() -> Hub {
    let hub = shop();
    hub.0.borrow_mut().items = PLACE_NAMES
        .iter()
        .zip(["sword", "shield", "cuirass", "helm", "greaves", "ring"])
        .enumerate()
        .map(|(index, (_, template))| {
            let code = gm_hub_proto::protocol::place_code(index);
            let mut worn = item(10 + index as i64, template, &["Quality"], &BEST);
            (worn.place, worn.worn, worn.worn_in) = (code, true, code);
            worn
        })
        .collect();
    hub
}

fn lit(run: &Run) -> Vec<&'static str> {
    let on = |place: &&str| {
        let at = run.st.find_id(&format!("sheet.place.{place}"));
        at.expect("a place").picked
    };
    PLACE_NAMES.into_iter().filter(on).collect()
}

fn tab_to(run: &mut Run, bag: &mut Bag, id: &str, hub: &Hub) {
    for _ in 0..60 {
        if run.st.focus() == Some(id) {
            return;
        }
        run.key(bag, Key::Tab, hub);
    }
    panic!("Tab never comes to {id}");
}

#[test]
fn what_is_pressed_beside_the_body_is_what_comes_off() {
    for way in ["pointer", "finger", "keys"] {
        for (index, place) in PLACE_NAMES.into_iter().enumerate() {
            let hub = dressed();
            let mut run = Run::beside(Tab::Gear);
            if way == "finger" {
                run.hands.platform = Platform::Touch;
            }
            let mut bag = Bag::inventory(&hub, S, ME, run.t);
            bag.show_grid = false;
            run.look(&mut bag, &hub);
            let id = format!("sheet.place.{place}");
            let press = |run: &mut Run, bag: &mut Bag, id: &str| match way {
                "keys" => {
                    tab_to(run, bag, id, &hub);
                    run.key(bag, Key::Enter, &hub)
                }
                _ => run.click(bag, &format!("#{id}"), &hub),
            };
            assert_eq!(press(&mut run, &mut bag, &id), BagAction::None);
            run.look(&mut bag, &hub);
            assert_eq!(lit(&run), [place], "{way}");
            let item = 10 + index as i64;
            let off = press(&mut run, &mut bag, "sheet.take_off");
            assert_eq!(off, BagAction::TakeOff { item }, "{way}: {place}");
            run.look(&mut bag, &hub);
            assert_eq!(run.asked, [BagAction::TakeOff { item }], "{way}: {place}");
            hub.0.borrow_mut().items[index].worn = false;
            assert_eq!(bag.worn(&hub, item, Ok(())), None);
            run.look(&mut bag, &hub);
            run.click(&mut bag, "#sheet.worn.0", &hub);
            press(&mut run, &mut bag, &id);
            run.look(&mut bag, &hub);
            assert_eq!(lit(&run), [place], "{way}: an empty place");
            assert!(run.off("sheet.take_off"), "{way}: {place} is empty");
        }
    }
}

#[test]
fn a_line_of_the_list_lights_its_place_beside_the_body() {
    let hub = dressed();
    let mut run = Run::beside(Tab::Gear);
    let mut bag = Bag::inventory(&hub, S, ME, run.t);
    bag.show_grid = false;
    run.look(&mut bag, &hub);
    let listed = ["weapon", "off", "head", "armour", "legs", "accessory"];
    assert_eq!(lit(&run), ["weapon"]);
    for (line, place) in listed.into_iter().enumerate() {
        run.click(&mut bag, &format!("#sheet.worn.{line}"), &hub);
        run.look(&mut bag, &hub);
        assert_eq!(lit(&run), [place]);
    }
    for place in listed.into_iter().rev().skip(1) {
        run.key(&mut bag, Key::Up, &hub);
        run.look(&mut bag, &hub);
        assert_eq!(lit(&run), [place]);
    }
}

#[test]
fn the_place_that_shows_the_two_hander_again_is_the_two_hander() {
    let weapon = BagAction::TakeOff { item: 10 };
    for way in ["pointer", "finger", "keys"] {
        for grid in [false, true] {
            let hub = dressed();
            let index = |place| PLACE_NAMES.iter().position(|p| *p == place).unwrap();
            hub.0.borrow_mut().items[index("weapon")].both_hands = true;
            hub.0.borrow_mut().items[index("off")].worn = false;
            let mut run = Run::beside(Tab::Gear);
            if way == "finger" {
                run.hands.platform = Platform::Touch;
            }
            let mut bag = Bag::inventory(&hub, S, ME, run.t);
            bag.show_grid = grid;
            let case = format!("{way}, beside the grid: {grid}");
            let press = |run: &mut Run, bag: &mut Bag, id: &str| match way {
                "keys" => {
                    tab_to(run, bag, id, &hub);
                    run.key(bag, Key::Enter, &hub)
                }
                _ => run.click(bag, &format!("#{id}"), &hub),
            };
            press(&mut run, &mut bag, "sheet.place.armour");
            run.look(&mut bag, &hub);
            assert_eq!(lit(&run), ["armour"], "{case}");
            press(&mut run, &mut bag, "sheet.place.off");
            run.look(&mut bag, &hub);
            assert_eq!(lit(&run), ["weapon", "off"], "{case}");
            assert!(!run.shows("tooltip: "), "{case}");
            let off = if grid { "bag.wear" } else { "sheet.take_off" };
            assert_eq!(press(&mut run, &mut bag, off), weapon, "{case}");
        }
    }
    let hub = dressed();
    hub.0.borrow_mut().items[0].both_hands = true;
    hub.0.borrow_mut().items.retain(|i| i.id != 11);
    let mut run = Run::beside(Tab::Gear);
    let mut bag = Bag::inventory(&hub, S, ME, run.t);
    let out = run.drag(&mut bag, "#sheet.place.off", "#bag.item.cuirass", &hub);
    assert_eq!(out, weapon, "dragged into the grid");
}

#[test]
fn the_empty_off_hand_beside_a_two_hander_is_still_a_line_of_the_list() {
    let hub = dressed();
    hub.0.borrow_mut().items[0].both_hands = true;
    let off = PLACE_NAMES.iter().position(|p| *p == "off").unwrap();
    hub.0.borrow_mut().items[off].worn = false;
    let mut run = Run::beside(Tab::Gear);
    let mut bag = Bag::inventory(&hub, S, ME, run.t);
    bag.show_grid = false;
    run.look(&mut bag, &hub);
    assert_eq!(lit(&run), ["weapon", "off"]);
    run.click(&mut bag, "#sheet.worn.1", &hub);
    run.look(&mut bag, &hub);
    assert_eq!(lit(&run), ["off"]);
    assert!(run.off("sheet.take_off"));
}

#[test]
fn the_words_of_a_place_give_way_to_what_the_pick_is_called() {
    for size in [(1280.0, 720.0), (1920.0, 1080.0), (2238.0, 1087.0)] {
        for place in PLACE_NAMES {
            let hub = dressed();
            let mut run = Run::beside(Tab::Gear);
            run.size = size;
            let mut bag = Bag::inventory(&hub, S, ME, run.t);
            bag.show_grid = false;
            run.look(&mut bag, &hub);
            let id = format!("sheet.place.{place}");
            assert!(run.tip_of(&mut bag, &id, &hub).is_some());
            let at = run.at(&format!("#{id}"));
            let input = |pressed, time| UiInput {
                cursor: at,
                last_cursor: at,
                pressed,
                down: pressed,
                released: !pressed,
                time,
                ..Default::default()
            };
            for pressed in [true, false, false, false] {
                run.time += 0.2;
                run.frame(&mut bag, &input(pressed, run.time), &hub);
                assert!(!run.shows("tooltip: "), "{place} at {size:?}");
            }
            run.look(&mut bag, &hub);
            assert!(!run.shows("tooltip: "), "{place}: with the pointer gone");
            assert!(run.tip_of(&mut bag, &id, &hub).is_some(), "{place}: again");
        }
    }
}

#[test]
fn beside_the_inventory_a_place_picks_its_thing_there() {
    let hub = dressed();
    let mut run = Run::beside(Tab::Gear);
    let mut bag = Bag::inventory(&hub, S, ME, run.t);
    run.look(&mut bag, &hub);
    assert!(run.st.find_id("sheet.take_off").is_none(), "the well alone");
    for (index, place) in PLACE_NAMES.into_iter().enumerate() {
        run.click(&mut bag, &format!("#sheet.place.{place}"), &hub);
        run.look(&mut bag, &hub);
        assert_eq!(lit(&run), [place]);
        assert_eq!(bag.picked, index);
        assert_eq!(run.st.focus(), Some("bag.item"));
    }
    assert_eq!(
        run.click(&mut bag, "#bag.wear", &hub),
        BagAction::TakeOff { item: 15 }
    );
    let mut run = Run::beside(Tab::Gear);
    hub.0.borrow_mut().items[1].worn = false;
    let mut bag = Bag::inventory(&hub, S, ME, run.t);
    run.look(&mut bag, &hub);
    run.click(&mut bag, "#sheet.place.off", &hub);
    run.look(&mut bag, &hub);
    assert_eq!(lit(&run), ["weapon"], "an empty place has nothing to pick");
}
