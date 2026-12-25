use std::cell::RefCell;

use gm_hub_proto::protocol::{HubError, PLACE_WEAPON};

use super::*;
use crate::hub::RpcError;
use crate::ui::tests::{Recorder, SIZES, tidy};
use crate::ui::{Seen, UiInput, UiState};

/// What the screens are begun with (`Ui::begin_at` in the app).
const NEED: f32 = crate::front::PANEL_UNITS;

const S: SessionId = SessionId([7; 16]);
const ME: CharacterId = 41;
/// What this scripted smith takes to move an Essence: the screen shows and asks what the
/// pack gives it (`ContentPack::essence_fee`), as it shows this scripted hub's prices.
const ESSENCE_FEE: i64 = 20;

fn part(id: i64, material: &str) -> ItemSummary {
    ItemSummary {
        id,
        template: "component".to_string(),
        components: vec![(
            material.split('/').next().unwrap().to_string(),
            material.to_string(),
        )],
        place: PLACE_NONE,
        edge: [0; 9],
        worn: false,
        worn_in: PLACE_NONE,
        off: false,
        quantity: 1,
        cap: 0,
        fits: true,
        hands: String::new(),
        both_hands: false,
        what: goods::layer_name(material.split('/').next().unwrap()).to_string(),
        // (The content's own sentences, ITEMS.md 6.6.)
        does: content().material_words(material),
    }
}

/// The items of the game's content, which says what they do.
fn content() -> gm_content::items::ItemContent {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
    gm_content::items::load_items(std::path::Path::new(dir)).expect("the items")
}

/// The hub as these screens know it: the wares, the templates, an inventory, and
/// what a craft of iron on oak makes.
struct Shop {
    coin: i64,
    items: Vec<ItemSummary>,
    asked: Vec<PlayerEcon>,
    refuse_preview: Option<String>,
    /// A craft does as much as the content can make one do.
    long: bool,
}

struct Hub(RefCell<Shop>);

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
        let reply = match op {
            PlayerEcon::Inventory => Ok(PlayerEconReply::Holder {
                coin: shop.coin,
                items: shop.items.clone(),
            }),
            PlayerEcon::Smithy => Ok(PlayerEconReply::Smithy {
                wares: [
                    ("core/tin", 5),
                    ("core/iron", 15),
                    ("frame/oak", 5),
                    ("catalyst/ember", 100),
                    ("gem/opal", 300),
                ]
                .iter()
                .map(|(m, p)| Ware {
                    material: m.to_string(),
                    price: *p,
                    item: part(0, m),
                })
                .collect(),
                templates: vec![
                    CraftTemplate {
                        template: "sword".into(),
                        kind: "weapon".into(),
                        layers: ["core", "catalyst", "frame", "gem"]
                            .iter()
                            .map(|l| l.to_string())
                            .collect(),
                    },
                    CraftTemplate {
                        template: "cuirass".into(),
                        kind: "armour".into(),
                        layers: ["core", "frame", "gem"]
                            .iter()
                            .map(|l| l.to_string())
                            .collect(),
                    },
                ],
            }),
            PlayerEcon::CraftView {
                template,
                components,
            } => match &shop.refuse_preview {
                Some(why) => Err(HubError::Invalid(why.clone())),
                None if components.len() < 2 => {
                    Err(HubError::Invalid(w(W::SaidForgeNeedsText).into()))
                }
                None => {
                    let mut item = part(0, "core/iron");
                    item.template = template;
                    item.place = PLACE_WEAPON;
                    item.what = "Weapon".into();
                    item.does = vec!["Slash damage +2%".into()];
                    if shop.long {
                        item.does.extend([
                            "One blow in 5 leaves the target Burning for 2 s".to_string(),
                            "Weakened from your blows lasts 50% longer".to_string(),
                            "Exposed from your blows lasts 50% longer".to_string(),
                            "Blows cost \u{2212}25% stamina".to_string(),
                        ]);
                    }
                    item.does.push("Quality 40 of 250".into());
                    Ok(PlayerEconReply::CraftView { item, fee: 20 })
                }
            },
            other => panic!("not what these screens ask: {other:?}"),
        };
        Pending::ready(reply.map(PlayerResponse::Econ).map_err(RpcError::Refused))
    }
}

fn shop() -> Hub {
    Hub(RefCell::new(Shop {
        coin: 120,
        items: vec![
            part(1, "core/iron"),
            part(2, "frame/oak"),
            part(3, "gem/opal"),
        ],
        asked: Vec::new(),
        refuse_preview: None,
        long: false,
    }))
}

/// Tidy, and the window within the 620 by 352 dots every window has.
fn whole(canvas: &Recorder, st: &UiState) {
    tidy(canvas, st, NEED);
    let window = canvas.rects[0].0;
    let s = ui::scale_for(canvas.size, NEED, 0);
    assert!(
        window.w <= 620.0 * s && window.h <= 352.0 * s,
        "{window:?} at {s}"
    );
}

struct Run {
    st: UiState,
    t: Instant,
    size: (f32, f32),
    essence: Option<(String, bool)>,
}

impl Run {
    fn new() -> Run {
        Run {
            st: UiState::default(),
            t: Instant::now(),
            size: (1280.0, 720.0),
            essence: None,
        }
    }

    fn shop_frame(&mut self, s: &mut Smithy, input: &UiInput, hub: &Hub) -> SmithyAction {
        let mut canvas = Recorder::with_bundle(self.size.0, self.size.1);
        let mut ui = Ui::begin(&mut canvas, &mut self.st, input, s.name(), NEED);
        let essence = (self.essence.clone(), ESSENCE_FEE);
        let a = s.frame(&mut ui, hub, ItemLooks::default(), essence, self.t);
        ui.end();
        whole(&canvas, &self.st);
        a
    }

    fn forge_frame(&mut self, f: &mut Forge, input: &UiInput, hub: &Hub) -> ForgeAction {
        let mut canvas = Recorder::with_bundle(self.size.0, self.size.1);
        let mut ui = Ui::begin(&mut canvas, &mut self.st, input, f.name(), NEED);
        let a = f.frame(&mut ui, hub, ItemLooks::default(), self.t);
        ui.end();
        whole(&canvas, &self.st);
        a
    }

    /// What the last frame drew under that id.
    fn widget(&self, id: &str) -> &Seen {
        let is = |s: &&Seen| s.id.as_ref().is_some_and(|i| i.as_str() == id);
        let found = self.st.seen.iter().find(is);
        found.unwrap_or_else(|| panic!("no #{id}: {:?}", self.st.seen))
    }

    /// Why the button `id` is off, as it says it.
    fn why(&self, id: &str) -> &str {
        let seen = self.widget(id);
        assert!(seen.off, "{id} is on");
        let said = seen.text.split_once("(off: ").map(|(_, why)| why);
        said.and_then(|why| why.strip_suffix(')'))
            .unwrap_or_else(|| panic!("{id} is a silent grey: {:?}", seen.text))
    }

    fn click(&self, id: &str) -> UiInput {
        let seen = self.widget(id);
        assert!(!seen.off, "{id} is off: {}", seen.text);
        UiInput {
            cursor: seen.rect.centre(),
            pressed: true,
            released: true,
            down: false,
            ..Default::default()
        }
    }
}

#[test]
fn the_shop_shows_the_wares_by_shelf_and_buys_the_picked_one() {
    let hub = shop();
    let mut run = Run::new();
    let mut s = Smithy::open(&hub, S, ME, run.t);
    // The first frame asks; the second shows.
    run.shop_frame(&mut s, &UiInput::default(), &hub);
    run.shop_frame(&mut s, &UiInput::default(), &hub);
    assert!(
        run.st.shows("You have 1 gold 20 silver"),
        "{:?}",
        run.st.seen
    );
    let iron = "smithy.shelf.core.core_iron";
    assert_eq!(
        run.widget(iron).text,
        "Iron  Adds 30 to an item's quality  15s"
    );
    for shelf in ["Cores", "Mounts", "Element Stones", "Gems"] {
        assert!(run.st.shows(shelf), "{shelf}");
    }
    assert!(run.st.shows("Pick a part to see what it does."));
    // Nothing picked: no buy, and it says so; no Essence yet, and it says so.
    assert_eq!(run.why("smithy.buy"), "Pick a part first.");
    let none = "You have no Essence yet. It wakes at the Rite.";
    assert_eq!(run.why("smithy.essence"), none);
    let press = run.click(iron);
    run.shop_frame(&mut s, &press, &hub);
    run.shop_frame(&mut s, &UiInput::default(), &hub);
    assert!(run.st.shows("The standard. What most things are made of."));
    assert!(run.st.shows("Price 15 silver"));
    let buy = run.click("smithy.buy");
    let action = run.shop_frame(&mut s, &buy, &hub);
    assert_eq!(
        action,
        SmithyAction::Buy {
            material: "core/iron".into(),
            price: 15
        }
    );
    // Waiting for the zone: another buy is not sent.
    run.shop_frame(&mut s, &UiInput::default(), &hub);
    assert!(run.st.shows("Asking the smith."));
    let wait = "One thing at a time. Wait a moment.";
    assert_eq!(run.why("smithy.buy"), wait);
    assert_eq!(s.bought(&hub, "core/iron", Ok(())), None);
    // The purse is asked again; the frame after the answer says what was done.
    run.shop_frame(&mut s, &UiInput::default(), &hub);
    run.shop_frame(&mut s, &UiInput::default(), &hub);
    assert!(
        run.st.shows("Bought: Iron. It is in your inventory."),
        "{:?}",
        run.st.seen
    );
    // Too dear: the button says why.
    hub.0.borrow_mut().coin = 10;
    let mut s = Smithy::open(&hub, S, ME, run.t);
    run.shop_frame(&mut s, &UiInput::default(), &hub);
    run.shop_frame(&mut s, &UiInput::default(), &hub);
    let press = run.click("smithy.shelf.gem.gem_opal");
    run.shop_frame(&mut s, &press, &hub);
    run.shop_frame(&mut s, &UiInput::default(), &hub);
    assert_eq!(
        run.why("smithy.buy"),
        "Not enough coin. It costs 3 gold and you have 10 silver."
    );
    // The Essence: in the weapon already, too dear, then moved for the fee.
    run.essence = Some(("Seal of Silence".into(), true));
    run.shop_frame(&mut s, &UiInput::default(), &hub);
    assert_eq!(
        run.why("smithy.essence"),
        "Your Essence is already in this weapon."
    );
    run.essence = Some(("Seal of Silence".into(), false));
    run.shop_frame(&mut s, &UiInput::default(), &hub);
    assert!(run.why("smithy.essence").starts_with("Not enough coin."));
    let fee = ESSENCE_FEE;
    hub.0.borrow_mut().coin = fee;
    let mut s = Smithy::open(&hub, S, ME, run.t);
    run.shop_frame(&mut s, &UiInput::default(), &hub);
    run.shop_frame(&mut s, &UiInput::default(), &hub);
    let press = run.click("smithy.essence");
    let action = run.shop_frame(&mut s, &press, &hub);
    assert_eq!(action, SmithyAction::Infuse { fee });
    let press = run.click("smithy.close");
    assert_eq!(run.shop_frame(&mut s, &press, &hub), SmithyAction::Close);
}

#[test]
fn the_forge_fills_slots_by_click_and_asks_what_they_make() {
    let hub = shop();
    let mut run = Run::new();
    let mut f = Forge::open(&hub, S, ME, run.t);
    run.forge_frame(&mut f, &UiInput::default(), &hub);
    run.forge_frame(&mut f, &UiInput::default(), &hub);
    assert!(
        run.st.shows("3 parts in your inventory"),
        "{:?}",
        run.st.seen
    );
    assert_eq!(run.widget("forge.slot.core").text, "Core: nothing");
    assert_eq!(run.widget("forge.slot.frame").text, "Mount: nothing");
    assert_eq!(run.widget("forge.slot.gem_2").text, "Gem 2: nothing");
    assert!(
        run.st
            .shows("Put a core and a mount in, from your parts on the right.")
    );
    assert_eq!(run.why("forge.make"), "Put parts in the slots first.");
    assert_eq!(run.why("forge.clear"), "The slots are empty already.");
    // A click puts the part in its layer's slot; one part is not a craft.
    let press = run.click("forge.part.core_iron");
    run.forge_frame(&mut f, &press, &hub);
    run.forge_frame(&mut f, &UiInput::default(), &hub);
    run.forge_frame(&mut f, &UiInput::default(), &hub);
    assert_eq!(run.widget("forge.slot.core").text, "Core: Iron");
    let needs = "A craft needs one core and one mount.";
    assert!(run.st.shows(needs), "{:?}", run.st.seen);
    assert_eq!(run.why("forge.make"), needs);
    let press = run.click("forge.part.frame_oak");
    run.forge_frame(&mut f, &press, &hub);
    run.forge_frame(&mut f, &UiInput::default(), &hub);
    run.forge_frame(&mut f, &UiInput::default(), &hub);
    assert_eq!(run.widget("forge.slot.frame").text, "Mount: Oak");
    assert!(run.st.shows("Makes: Sword"), "{:?}", run.st.seen);
    assert!(run.st.shows("Slash damage +2% \u{b7} Quality 40 of 250"));
    assert!(run.st.shows("Fee 20 silver"));
    let forge = run.click("forge.make");
    let action = run.forge_frame(&mut f, &forge, &hub);
    assert_eq!(
        action,
        ForgeAction::Forge {
            template: "sword".into(),
            components: vec![1, 2],
            fee: 20
        }
    );
    run.forge_frame(&mut f, &UiInput::default(), &hub);
    assert!(run.st.shows("Asking the forge."));
    hub.0.borrow_mut().items = vec![part(3, "gem/opal")];
    assert_eq!(f.forged(&hub, Ok(99)), None);
    run.forge_frame(&mut f, &UiInput::default(), &hub);
    run.forge_frame(&mut f, &UiInput::default(), &hub);
    assert!(run.st.shows("Forged: Sword. It is in your inventory."));
    assert_eq!(run.widget("forge.slot.core").text, "Core: nothing");
    assert!(run.st.shows("1 part in your inventory"));
    // Another template empties the slots and offers its own; what it has no slot for is
    // refused by name.
    let press = run.click("forge.template.cuirass");
    run.forge_frame(&mut f, &press, &hub);
    run.forge_frame(&mut f, &UiInput::default(), &hub);
    assert!(!run.st.shows("Element Stone: nothing"));
    assert_eq!(run.widget("forge.slot.gem_1").text, "Gem 1: nothing");
    hub.0.borrow_mut().items = vec![part(4, "catalyst/ember")];
    let mut f = Forge::open(&hub, S, ME, run.t);
    run.forge_frame(&mut f, &UiInput::default(), &hub);
    run.forge_frame(&mut f, &UiInput::default(), &hub);
    let press = run.click("forge.template.cuirass");
    run.forge_frame(&mut f, &press, &hub);
    run.forge_frame(&mut f, &UiInput::default(), &hub);
    let press = run.click("forge.part.catalyst_ember");
    run.forge_frame(&mut f, &press, &hub);
    run.forge_frame(&mut f, &UiInput::default(), &hub);
    assert!(
        run.st.shows("No Element Stone fits into Jerkin."),
        "{:?}",
        run.st.seen
    );
}

#[test]
fn both_screens_are_whole_at_every_size() {
    // The most the content has to say of a part and of a craft.
    let items = content();
    let ember = items.material_words("catalyst/ember");
    let garnet = items.material_words("gem/garnet");
    for size in SIZES {
        let hub = shop();
        hub.0.borrow_mut().long = true;
        let mut run = Run::new();
        run.size = size;
        run.essence = Some(("Seal of Silence".into(), false));
        let mut s = Smithy::open(&hub, S, ME, run.t);
        run.shop_frame(&mut s, &UiInput::default(), &hub);
        run.shop_frame(&mut s, &UiInput::default(), &hub);
        for (i, w) in s_wares(&mut s).iter_mut().enumerate() {
            w.item.does = if i % 2 == 0 { &ember } else { &garnet }.clone();
        }
        for part in ["core.core_iron", "catalyst.catalyst_ember", "gem.gem_opal"] {
            let press = run.click(&format!("smithy.shelf.{part}"));
            run.shop_frame(&mut s, &press, &hub);
            run.shop_frame(&mut s, &UiInput::default(), &hub);
            assert!(run.st.clipped.is_empty(), "{size:?}: {:?}", run.st.clipped);
        }
        let mut run = Run::new();
        run.size = size;
        let mut f = Forge::open(&hub, S, ME, run.t);
        run.forge_frame(&mut f, &UiInput::default(), &hub);
        run.forge_frame(&mut f, &UiInput::default(), &hub);
        let press = run.click("forge.part.core_iron");
        run.forge_frame(&mut f, &press, &hub);
        let press = run.click("forge.part.frame_oak");
        run.forge_frame(&mut f, &press, &hub);
        run.forge_frame(&mut f, &UiInput::default(), &hub);
        run.forge_frame(&mut f, &UiInput::default(), &hub);
        assert!(run.st.shows("Makes: Sword"), "{size:?}");
        assert!(run.st.clipped.is_empty(), "{size:?}: {:?}", run.st.clipped);
    }
}

/// The wares the shop was told, to say more of them than the test's hub does.
fn s_wares(s: &mut Smithy) -> &mut Vec<Ware> {
    s.wares.as_mut().expect("the wares were told")
}
