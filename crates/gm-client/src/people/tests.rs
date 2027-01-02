use std::cell::RefCell;

use gm_core::vocab::ArchetypeFrame;
use gm_hub_proto::protocol::{PLACE_NONE, PLACE_WEAPON};

use super::*;
use crate::ui::tests::{Recorder, SIZES, tidy};
use crate::ui::{Seen, UiInput, UiState};

/// What the screens are begun with (`Ui::begin_at` in the app).
const NEED: f32 = crate::front::PANEL_UNITS;

const S: SessionId = SessionId([7; 16]);
const ME: CharacterId = 42;

fn item(id: i64, template: &str, does: &str) -> ItemSummary {
    let whole = !template.is_empty();
    ItemSummary {
        id,
        template: if whole { template } else { "component" }.to_string(),
        components: vec![("core".into(), "core/iron".into())],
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
        what: if whole { "Weapon" } else { "Core" }.to_string(),
        does: [does, "Quality 250 of 250"]
            .iter()
            .filter(|d| whole && !d.is_empty())
            .map(|d| d.to_string())
            .collect(),
    }
}

/// A trade and a tavern as a hub would keep them, moved by the test's hand.
#[derive(Default)]
struct Desk {
    state: u8,
    version: i32,
    wait_ms: u32,
    together: bool,
    mine: Vec<ItemSummary>,
    my_coin: i64,
    i_accepted: bool,
    theirs: Vec<ItemSummary>,
    their_coin: i64,
    they_accepted: bool,
    carried: Vec<ItemSummary>,
    for_hire: Vec<TavernRow>,
    hires: Vec<HireRow>,
    listed: i64,
    /// Whom the trade is with (Bojan, when nobody is named).
    with: Option<String>,
    /// What a look at the trade, and what anything else, is refused with.
    deaf: Option<HubError>,
    refuse: Option<HubError>,
    fails: Option<TradeFault>,
    failed: Option<TradeFault>,
    asked: Vec<PlayerEcon>,
}

const FAULTS: [TradeFault; 4] = [
    TradeFault::Coin,
    TradeFault::Room,
    TradeFault::Gone,
    TradeFault::Limit,
];

fn fault_said(why: TradeFault) -> &'static str {
    match why {
        TradeFault::Coin => "One of you has less coin than was offered. Look at the offer again.",
        TradeFault::Room => {
            "One of you has no room for what was offered. Offer something back, or cancel and make room."
        }
        TradeFault::Gone => "Something in the offer is no longer there. Look at it again.",
        TradeFault::Limit => {
            "One of you cannot carry that many of one thing. Look at the offer again."
        }
    }
}

struct Hub(RefCell<Desk>);

impl Hub {
    /// The other side changes its offer: both accepts are cleared, the version moves
    /// and the three seconds begin again (ECONOMY.md 6).
    fn they_offer(&self, items: Vec<ItemSummary>, coin: i64) {
        let mut d = self.0.borrow_mut();
        d.theirs = items;
        d.their_coin = coin;
        d.version += 1;
        d.wait_ms = 3000;
        d.i_accepted = false;
        d.they_accepted = false;
        d.failed = None;
    }

    fn looks(&self) -> usize {
        let d = self.0.borrow();
        d.asked
            .iter()
            .filter(|op| matches!(op, PlayerEcon::TradeView { .. }))
            .count()
    }

    fn last(&self) -> PlayerEcon {
        let d = self.0.borrow();
        d.asked
            .iter()
            .rev()
            .find(|op| {
                !matches!(
                    op,
                    PlayerEcon::TradeView { .. }
                        | PlayerEcon::Inventory
                        | PlayerEcon::Tavern
                        | PlayerEcon::Hires
                        | PlayerEcon::HireListed
                )
            })
            .cloned()
            .expect("something was asked")
    }
}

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
        let mut d = self.0.borrow_mut();
        d.asked.push(op.clone());
        let look = matches!(op, PlayerEcon::TradeView { .. });
        let refused = if look {
            d.deaf.clone()
        } else {
            d.refuse.clone()
        };
        let touched = |d: &mut Desk| {
            d.version += 1;
            d.wait_ms = 3000;
            d.i_accepted = false;
            d.they_accepted = false;
            d.failed = None;
        };
        let reply = match (refused, op) {
            (Some(e), _) => Err(e),
            (None, PlayerEcon::TradeView { .. }) => Ok(PlayerEconReply::TradeView {
                state: d.state,
                version: d.version,
                wait_ms: d.wait_ms,
                with: d.with.clone().unwrap_or_else(|| "Bojan".into()),
                together: d.together,
                failed: d.failed,
                mine: TradeOffer {
                    coin: d.my_coin,
                    accepted: d.i_accepted,
                    items: d.mine.clone(),
                },
                theirs: TradeOffer {
                    coin: d.their_coin,
                    accepted: d.they_accepted,
                    items: d.theirs.clone(),
                },
            }),
            (None, PlayerEcon::Inventory) => Ok(PlayerEconReply::Holder {
                coin: 500,
                items: d.carried.clone(),
            }),
            (None, PlayerEcon::TradeOffer { item, .. }) => {
                let it = d.carried.iter().find(|i| i.id == item).cloned();
                match it {
                    Some(it) => {
                        d.mine.push(it);
                        touched(&mut d);
                        Ok(PlayerEconReply::Done)
                    }
                    None => Err(HubError::Unauthorized),
                }
            }
            (None, PlayerEcon::TradeRetract { item, .. }) => {
                d.mine.retain(|i| i.id != item);
                touched(&mut d);
                Ok(PlayerEconReply::Done)
            }
            (None, PlayerEcon::TradeCoin { coin, .. }) => {
                d.my_coin = coin;
                touched(&mut d);
                Ok(PlayerEconReply::Done)
            }
            (None, PlayerEcon::TradeAccept { version, .. }) => {
                if version != d.version {
                    Err(HubError::Invalid(w(W::SaidTradeChangedText).into()))
                } else if d.wait_ms > 0 {
                    Err(HubError::Cooldown)
                } else if let Some(why) = d.fails.filter(|_| d.they_accepted) {
                    touched(&mut d);
                    d.failed = Some(why);
                    Err(HubError::Invalid(fault_said(why).into()))
                } else {
                    d.i_accepted = true;
                    let committed = d.they_accepted;
                    if committed {
                        d.state = TRADE_COMMITTED;
                    }
                    Ok(PlayerEconReply::Trade { committed })
                }
            }
            (None, PlayerEcon::TradeCancel { .. }) => {
                d.state = TRADE_CANCELLED;
                Ok(PlayerEconReply::Done)
            }
            (None, PlayerEcon::Tavern) => Ok(PlayerEconReply::Tavern(d.for_hire.clone())),
            (None, PlayerEcon::Hires) => Ok(PlayerEconReply::Hires(d.hires.clone())),
            (None, PlayerEcon::HireListed) => Ok(PlayerEconReply::Id(d.listed)),
            (None, PlayerEcon::Hire { avatar, price }) => {
                let row = d.for_hire.iter().find(|r| r.character == avatar).cloned();
                match row {
                    Some(row) if row.price == price => {
                        d.hires.push(HireRow {
                            hire: 900 + avatar,
                            name: row.name,
                            body: row.body,
                            frame: row.frame,
                            what: row.what,
                            role: row.role,
                            ends_at: 1_000 + 12 * 3600,
                        });
                        Ok(PlayerEconReply::Id(900 + avatar))
                    }
                    Some(_) => Err(HubError::Invalid(w(W::SaidPriceChangedText).into())),
                    None => Err(HubError::NotFound),
                }
            }
            (None, PlayerEcon::Dismiss { hire }) => {
                d.hires.retain(|h| h.hire != hire);
                Ok(PlayerEconReply::Done)
            }
            (None, PlayerEcon::HireList { price }) => {
                d.listed = price;
                Ok(PlayerEconReply::Done)
            }
            (None, PlayerEcon::HireUnlist) => {
                d.listed = 0;
                Ok(PlayerEconReply::Done)
            }
            (None, other) => panic!("not what these screens ask: {other:?}"),
        };
        Pending::ready(reply.map(PlayerResponse::Econ).map_err(RpcError::Refused))
    }
}

/// The bundle's manifest and the content it was built from: whose face is whose.
fn looks() -> crate::bag::ItemLooks<'static> {
    use gm_core::build::ContentPack;
    use gm_model::manifest::Manifest;
    static GAME: std::sync::OnceLock<(Manifest, ContentPack)> = std::sync::OnceLock::new();
    let (manifest, pack) = GAME.get_or_init(|| {
        let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let bytes = std::fs::read(assets.join("built/content/manifest.gmc")).expect("a manifest");
        let rate = gm_core::tick::TickRate::COMBAT;
        (
            Manifest::decode(&bytes).expect("the manifest"),
            gm_content::load_dir(&assets.join("content"), rate).expect("the pack"),
        )
    });
    crate::bag::ItemLooks {
        manifest: Some(manifest),
        pack: Some(pack),
    }
}

/// The index of a body in the pack.
fn body_of(key: &str) -> Option<u16> {
    let bodies = &looks().pack?.bodies;
    Some(bodies.iter().position(|b| b.key == key)? as u16)
}

/// A test's own clock, screen, and what the zone has said of people.
struct Run {
    st: UiState,
    t: Instant,
    social: Social,
    here: Vec<Here>,
    /// What the zone last said.
    word: Option<String>,
    size: (f32, f32),
    canvas: Recorder,
}

impl Run {
    fn new() -> Run {
        Run {
            st: UiState::default(),
            t: Instant::now(),
            social: Social::default(),
            here: Vec::new(),
            word: None,
            size: (1280.0, 720.0),
            canvas: Recorder::new(1280.0, 720.0),
        }
    }

    fn arrives(&mut self, body: u32, name: &str, near: bool) {
        self.here.push(Here {
            body,
            name: name.into(),
            near,
            sells: false,
            face: Some("portrait/brute".into()),
        });
    }

    fn frame(&mut self, p: &mut People, input: &UiInput, hub: Option<&Hub>) -> PeopleAction {
        self.canvas = Recorder::with_bundle(self.size.0, self.size.1);
        let mut ui = Ui::begin(&mut self.canvas, &mut self.st, input, p.page.name(), NEED);
        // A phone's frame is a finger's.
        ui.touch = self.size == (1560.0, 720.0);
        let hub = hub.map(|h| h as &dyn HubApi);
        let action = p.frame_with(
            &mut ui,
            hub,
            "Ana",
            &mut self.social,
            &self.here,
            self.word.as_deref(),
            self.t,
            1_000,
            looks(),
        );
        ui.end();
        action
    }

    /// The screen once the answers that have come are on it.
    fn look(&mut self, p: &mut People, hub: Option<&Hub>) {
        let idle = UiInput::default();
        self.frame(p, &idle, hub);
        self.frame(p, &idle, hub);
    }

    /// Time passes, a frame every half second (the window asks every second).
    fn pass(&mut self, p: &mut People, hub: Option<&Hub>, secs: f32) {
        let steps = (secs * 2.0).round() as u32;
        for _ in 0..steps {
            self.t += Duration::from_millis(500);
            self.look(p, hub);
        }
    }

    /// Press and let go on the widget `id`.
    fn click(&mut self, p: &mut People, id: &str, hub: Option<&Hub>) -> PeopleAction {
        self.look(p, hub);
        let seen = self.widget(id);
        assert!(
            !seen.off || seen.kind == ui::SeenKind::Row,
            "{id} is off: {}",
            seen.text
        );
        let at = seen.rect.centre();
        let press = UiInput {
            cursor: at,
            pressed: true,
            down: true,
            ..Default::default()
        };
        self.frame(p, &press, hub);
        let release = UiInput {
            cursor: at,
            released: true,
            ..Default::default()
        };
        let action = self.frame(p, &release, hub);
        self.look(p, hub);
        action
    }

    /// What the last frame drew under that id.
    fn widget(&self, id: &str) -> &Seen {
        let found = self
            .st
            .seen
            .iter()
            .find(|s| s.id.as_ref().is_some_and(|i| i.as_str() == id));
        found.unwrap_or_else(|| panic!("no #{id}: {:?}", self.said()))
    }

    /// The faces the last frame drew, in its order.
    fn faces(&self) -> Vec<&str> {
        let drawn = self.st.seen.iter();
        let drawn = drawn.filter(|s| s.kind == ui::SeenKind::Image);
        let keys = drawn.map(|s| s.text.as_str());
        keys.filter(|k| k.starts_with("portrait/")).collect()
    }

    fn has(&self, id: &str) -> bool {
        let is = |s: &Seen| s.id.as_ref().is_some_and(|i| i.as_str() == id);
        self.st.seen.iter().any(is)
    }

    /// The button `id` can be pressed.
    fn on(&self, id: &str) -> bool {
        !self.widget(id).off
    }

    /// Why the button `id` is off, as it says it.
    fn why(&self, id: &str) -> &str {
        let seen = self.widget(id);
        assert!(seen.off, "{id} is on");
        let said = seen.text.split_once("(off: ").map(|(_, why)| why);
        said.and_then(|why| why.strip_suffix(')'))
            .unwrap_or_else(|| panic!("{id} is a silent grey: {:?}", seen.text))
    }

    fn typed(&mut self, p: &mut People, text: &str, hub: Option<&Hub>) {
        let input = UiInput {
            text: text.into(),
            ..Default::default()
        };
        self.frame(p, &input, hub);
    }

    fn shows(&self, text: &str) -> bool {
        self.st.shows(text)
    }

    fn said(&self) -> Vec<&str> {
        self.st.seen.iter().map(|s| s.text.as_str()).collect()
    }
}

#[test]
fn the_page_of_people_says_who_is_here_and_asks_the_zone() {
    let mut run = Run::new();
    run.arrives(5, "Bojan", true);
    run.arrives(6, "Cvita", false);
    run.arrives(7, "De Vil", true);
    let mut p = People::here(S, ME, run.t);
    // No hub is asked anything on this page: the zone is.
    run.look(&mut p, None);
    assert!(run.shows("You are in no party. Pick a player and invite them."));
    for name in ["bojan", "cvita", "de_vil"] {
        assert!(run.has(&format!("people.near.{name}")), "{:?}", run.said());
    }
    // Each row begins with a face.
    assert_eq!(run.faces(), ["portrait/brute"; 3]);
    // Nothing is picked: nothing acts but what needs no row, and every button says why.
    for off in ["invite", "join", "decline", "whisper"] {
        assert_eq!(
            run.why(&format!("people.{off}")),
            "Pick a player in the lists first."
        );
    }
    assert_eq!(run.why("people.remove"), "You are in no party.");
    assert_eq!(run.why("people.leave"), "You are in no party.");
    let offline = "You are playing without an account. This needs one.";
    assert_eq!(run.why("people.trade"), offline);
    assert_eq!(run.why("people.tavern"), offline);
    // A row is picked: somebody here can be asked into a party, and whispered to.
    run.click(&mut p, "people.near.bojan", None);
    assert!(run.on("people.invite") && run.on("people.whisper"));
    assert_eq!(
        run.why("people.join"),
        "Bojan has not invited you to a party."
    );
    assert_eq!(
        run.click(&mut p, "people.invite", None),
        PeopleAction::Zone(FromClient::PartyInvite {
            name: "Bojan".into()
        })
    );
    // The zone takes one a second: the button is off for that long. What the zone
    // answers is said on the page as well as in the chat's lines under it.
    assert_eq!(
        run.why("people.invite"),
        "One request a second. Wait a moment."
    );
    run.word = Some("You asked Bojan to join.".into());
    run.look(&mut p, None);
    assert!(run.shows("You asked Bojan to join."));
    run.word = None;
    run.pass(&mut p, None, 1.5);
    assert!(run.on("people.invite"));
    // A whisper to a name with a space in it is written as one word.
    run.click(&mut p, "people.near.de_vil", None);
    assert_eq!(
        run.click(&mut p, "people.whisper", None),
        PeopleAction::Whisper("DeVil".into())
    );

    // The party is the zone's word: the leader first. Its members are in its own list.
    run.social.party = vec!["Ana".into(), "Bojan".into(), "Ema".into()];
    run.look(&mut p, None);
    assert!(run.has("people.party.bojan") && !run.has("people.near.bojan"));
    assert_eq!(run.widget("people.party.ema").text, "Ema  Away");
    assert!(!run.has("people.party.ana"), "oneself is no row");
    // The leader removes; anybody leaves; a member is not invited again.
    run.click(&mut p, "people.party.bojan", None);
    assert_eq!(run.why("people.invite"), "Bojan is in your party already.");
    assert!(run.on("people.leave"));
    assert_eq!(
        run.click(&mut p, "people.remove", None),
        PeopleAction::Zone(FromClient::PartyRemove {
            name: "Bojan".into()
        })
    );
    run.pass(&mut p, None, 1.5);
    assert_eq!(
        run.click(&mut p, "people.leave", None),
        PeopleAction::Zone(FromClient::PartyLeave)
    );
    // Somebody else leads: no inviting, no removing.
    run.social.party = vec!["Bojan".into(), "Ana".into()];
    run.pass(&mut p, None, 1.5);
    assert_eq!(run.widget("people.party.bojan").text, "Bojan  Leader");
    let who = "That is Bojan.";
    run.click(&mut p, "people.party.bojan", None);
    assert!(run.why("people.remove").ends_with(who));
    run.click(&mut p, "people.near.cvita", None);
    assert_eq!(
        run.why("people.invite"),
        "Only the leader of your party can invite. That is Bojan."
    );
    assert_eq!(run.why("people.remove"), "Cvita is not in your party.");

    // Who asked what is on its row, and the buttons answer it.
    run.social.party.clear();
    assert!(run.social.invited("Cvita".into(), run.t));
    assert!(
        !run.social.invited("cvita".into(), run.t),
        "the same one, once"
    );
    assert!(run.social.trade_asked(5, "Bojan".into(), run.t));
    run.look(&mut p, None);
    assert_eq!(run.widget("people.near.cvita").text, "Cvita  Invites you");
    assert_eq!(
        run.widget("people.near.bojan").text,
        "Bojan  Wants to trade"
    );
    assert_eq!(
        run.click(&mut p, "people.join", None),
        PeopleAction::Zone(FromClient::PartyAnswer {
            from: "Cvita".into(),
            join: true
        })
    );
    // The invitation stands until the party itself answers it (the zone may have
    // refused the request); the button is off for the zone's second meanwhile.
    assert!(run.shows("Invites you") && !run.on("people.join"));
    run.social.party = vec!["Cvita".into(), "Ana".into()];
    run.social.asks.retain(|a| a.trade.is_some());
    run.pass(&mut p, None, 1.5);
    assert!(!run.shows("Invites you"), "in the party: answered");
    run.social.party.clear();
    // Declining takes the invitation off the page at once.
    assert!(run.social.invited("Cvita".into(), run.t));
    run.pass(&mut p, None, 1.5);
    run.click(&mut p, "people.near.cvita", None);
    assert_eq!(
        run.click(&mut p, "people.decline", None),
        PeopleAction::Zone(FromClient::PartyAnswer {
            from: "Cvita".into(),
            join: false
        })
    );
    assert!(!run.shows("Invites you"), "declined");
    // A trade: with a hub, with somebody near. Asking back is the same request.
    let hub = Hub(RefCell::default());
    run.pass(&mut p, Some(&hub), 1.5);
    assert_eq!(run.why("people.trade"), "Walk up to them to trade.");
    run.click(&mut p, "people.near.bojan", Some(&hub));
    assert_eq!(
        run.click(&mut p, "people.trade", Some(&hub)),
        PeopleAction::Zone(FromClient::TradeAsk { with: 5 })
    );
    assert!(
        hub.0.borrow().asked.is_empty(),
        "the zone is asked, not the hub"
    );
}

/// The rows keep their places while the page is up: whoever leaves stays as a row that
/// says so, whoever comes is added at the end, and what was picked stays picked by its
/// name. Who keeps a stall is no player to list.
#[test]
fn the_rows_keep_their_places_and_a_merchant_is_none_of_them() {
    let hub = Hub(RefCell::default());
    let mut run = Run::new();
    run.arrives(5, "Bojan", true);
    run.arrives(6, "Cvita", false);
    run.arrives(8, "Weapon Seller Mara", true);
    run.here[2].sells = true;
    let mut p = People::here(S, ME, run.t);
    run.click(&mut p, "people.near.cvita", Some(&hub));
    assert!(!run.shows("Mara"), "{:?}", run.said());
    let place = |run: &Run, name: &str| run.widget(&format!("people.near.{name}")).rect.y;
    let (bojan, cvita) = (place(&run, "bojan"), place(&run, "cvita"));
    run.here.remove(0);
    run.arrives(9, "Aldric", true);
    run.pass(&mut p, Some(&hub), 1.5);
    assert_eq!(run.widget("people.near.bojan").text, "Bojan  Gone");
    assert_eq!((place(&run, "bojan"), place(&run, "cvita")), (bojan, cvita));
    assert!(place(&run, "aldric") > cvita, "added at the end");
    assert!(run.on("people.invite"), "Cvita is still picked");
    run.click(&mut p, "people.near.bojan", Some(&hub));
    assert_eq!(run.why("people.invite"), "Bojan is not here now.");
    assert_eq!(run.why("people.trade"), "Bojan is not here now.");
    // A merchant who asks something is somebody to answer.
    run.social.invited("Weapon Seller Mara".into(), run.t);
    run.look(&mut p, Some(&hub));
    assert!(run.has("people.near.weapon_seller_mara"));
    // An invitation and a request to trade lapse by themselves.
    run.social.trade_asked(6, "Cvita".into(), run.t);
    run.pass(&mut p, Some(&hub), 31.0);
    assert!(run.shows("Invites you") && !run.shows("Wants to trade"));
    run.pass(&mut p, Some(&hub), 30.0);
    assert!(!run.shows("Invites you"));
    // Escape closes it, and so does the window's own button.
    let escape = UiInput {
        keys: vec![Key::Escape],
        ..Default::default()
    };
    assert_eq!(run.frame(&mut p, &escape, Some(&hub)), PeopleAction::Close);
    assert_eq!(
        run.click(&mut p, "people.close", Some(&hub)),
        PeopleAction::Close
    );
    assert!(run.st.clipped.is_empty(), "{:?}", run.st.clipped);
}

/// Every page can be walked without a mouse: Tab reaches every button that is on.
#[test]
fn tab_reaches_every_button_that_is_on() {
    let mut run = Run::new();
    run.arrives(5, "Bojan", true);
    let hub = Hub(RefCell::default());
    let mut p = People::here(S, ME, run.t);
    run.click(&mut p, "people.near.bojan", Some(&hub));
    let tab = UiInput {
        keys: vec![Key::Tab],
        ..Default::default()
    };
    let enter = UiInput {
        keys: vec![Key::Enter],
        ..Default::default()
    };
    // From the list the walk comes to Invite, and Enter presses it.
    let mut asked = PeopleAction::None;
    for _ in 0..12 {
        run.frame(&mut p, &tab, Some(&hub));
        asked = run.frame(&mut p, &enter, Some(&hub));
        if asked != PeopleAction::None {
            break;
        }
    }
    assert_eq!(
        asked,
        PeopleAction::Zone(FromClient::PartyInvite {
            name: "Bojan".into()
        })
    );
}

#[test]
fn a_trade_marks_what_was_not_agreed_to_and_arms_only_what_was_looked_at() {
    let hub = Hub(RefCell::new(Desk {
        together: true,
        carried: vec![item(1, "sword", "Slash damage +2%"), item(2, "", "")],
        ..Desk::default()
    }));
    const ACCEPT: &str = "trade.accept";
    const THEIRS: &str = "trade.theirs.sword";
    const TAKEN: &str = "trade.theirs.sword.2";
    const CHANGED: &str = "Bojan changed the offer. Look at what is marked.";
    let mut run = Run::new();
    run.arrives(5, "Bojan", true);
    let mut p = People::trade(&hub, S, ME, 7, "Bojan".into(), run.t);
    run.look(&mut p, Some(&hub));
    // With whom, by their face and their name.
    assert!(run.shows("Trade with Bojan"));
    assert_eq!(run.faces(), ["portrait/brute"]);
    assert!(run.shows("You give") && run.shows("Bojan gives"));
    // A cell says what a thing does; a part, what it is.
    assert_eq!(
        run.widget("trade.carried.sword").text,
        "Sword  Slash damage +2%"
    );
    assert_eq!(run.widget("trade.carried.core_iron").text, "Iron  Core");
    // The coin is a line of each offer.
    assert!(run.shows("Coin: none"));
    // It is asked for once a second while the window is up, not every frame.
    let before = hub.looks();
    run.pass(&mut p, Some(&hub), 4.0);
    assert!(
        (3..=5).contains(&(hub.looks() - before)),
        "{}",
        hub.looks() - before
    );
    // Nothing is offered on either side: there is nothing to accept.
    assert_eq!(run.why(ACCEPT), "Nothing is offered yet.");
    assert_eq!(
        run.why("trade.offer"),
        "Pick something in your inventory first."
    );
    assert_eq!(
        run.why("trade.take_back"),
        "Pick something in your offer first."
    );
    assert!(run.on("trade.cancel"));

    // The other offers the best sword. It is new, and says so; it can be accepted
    // only when the hub's three seconds are over AND it has been on this screen
    // for three.
    hub.they_offer(vec![item(8, "sword", "Slash damage +11%")], 0);
    run.pass(&mut p, Some(&hub), 1.0);
    assert_eq!(run.widget(THEIRS).text, "Sword  Slash damage +11%  New");
    assert!(
        run.why(ACCEPT)
            .starts_with("Look at the offer. You can accept in ")
    );
    assert!(
        run.shows("Look at the offer. You can accept in"),
        "{:?}",
        run.said()
    );
    hub.0.borrow_mut().wait_ms = 0;
    run.pass(&mut p, Some(&hub), 1.0);
    assert!(!run.on(ACCEPT), "the hub is ready, the eye is not");
    run.pass(&mut p, Some(&hub), 2.0);
    assert!(run.on(ACCEPT));
    // The quick swap before anything was agreed to: the lesser sword in the place
    // of the one that was looked at is not merely new, it is a change, and the one
    // that was looked at is still shown, struck.
    hub.they_offer(vec![item(9, "sword", "Slash damage +2%")], 0);
    run.pass(&mut p, Some(&hub), 1.0);
    assert_eq!(run.widget(THEIRS).text, "Sword  Slash damage +2%  Changed");
    assert_eq!(
        run.widget(TAKEN).text,
        "Sword  Slash damage +11%  Taken back"
    );
    assert!(run.shows(CHANGED));
    assert!(!run.on(ACCEPT));
    hub.they_offer(vec![item(8, "sword", "Slash damage +11%")], 0);
    hub.0.borrow_mut().wait_ms = 0;
    // (Seen at the next look, within a second; three seconds on the screen from then.)
    run.pass(&mut p, Some(&hub), 4.5);
    assert!(run.on(ACCEPT), "{:?}", run.said());
    // This player's own offer: an item and coin, by the hub's requests.
    run.click(&mut p, "trade.carried.core_iron", Some(&hub));
    run.click(&mut p, "trade.offer", Some(&hub));
    assert_eq!(hub.last(), PlayerEcon::TradeOffer { trade: 7, item: 2 });
    assert_eq!(
        run.widget("trade.carried.core_iron").text,
        "Iron  Core  Offered"
    );
    assert_eq!(run.why("trade.offer"), "It is in your offer already.");
    run.click(&mut p, "trade.coin.silver", Some(&hub));
    run.typed(&mut p, "50", Some(&hub));
    run.click(&mut p, "trade.set_coin", Some(&hub));
    assert_eq!(hub.last(), PlayerEcon::TradeCoin { trade: 7, coin: 50 });
    // The hub's word on this player's own change stays through the version it made;
    // the other's next change clears it (the word was about the offer before).
    run.pass(&mut p, Some(&hub), 1.5);
    assert!(run.shows("The coin is in your offer."), "{:?}", run.said());
    assert!(run.shows("Coin: 50 silver"));
    hub.they_offer(vec![item(8, "sword", "Slash damage +11%")], 0);
    run.pass(&mut p, Some(&hub), 1.5);
    assert!(!run.shows("The coin is in your offer."), "{:?}", run.said());
    // Its own change began the three seconds again, at the hub and on the screen.
    assert!(!run.on(ACCEPT));
    hub.0.borrow_mut().wait_ms = 0;
    run.pass(&mut p, Some(&hub), 3.5);
    run.click(&mut p, ACCEPT, Some(&hub));
    assert!(matches!(
        hub.last(),
        PlayerEcon::TradeAccept { trade: 7, .. }
    ));
    assert!(run.shows("You accepted. Waiting for Bojan."));
    assert_eq!(run.why(ACCEPT), "You accepted. Waiting for Bojan.");
    assert!(!run.shows("New"), "what was accepted is agreed to");

    // The swap after an accept: the other takes the sword back and puts a lesser one
    // of the same name in its place. Both accepts are gone; the new one is marked
    // and the old one is still shown, struck, with a line that says what happened.
    hub.they_offer(vec![item(9, "sword", "Slash damage +2%")], 0);
    run.pass(&mut p, Some(&hub), 1.0);
    assert_eq!(run.widget(THEIRS).text, "Sword  Slash damage +2%  Changed");
    assert_eq!(
        run.widget(TAKEN).text,
        "Sword  Slash damage +11%  Taken back"
    );
    assert!(run.shows(CHANGED));
    assert!(!run.on(ACCEPT));
    // The marks do not fade with the three seconds: they stay until this player
    // accepts again, however long that is. (Looked at for three seconds, the change
    // is "new" rather than "changed": not agreed to, and no longer a surprise.)
    hub.0.borrow_mut().wait_ms = 0;
    run.pass(&mut p, Some(&hub), 20.0);
    assert!(run.on(ACCEPT));
    assert_eq!(run.widget(THEIRS).text, "Sword  Slash damage +2%  New");
    assert!(run.widget(TAKEN).text.ends_with("Taken back"));
    assert!(run.shows(CHANGED));
    // The coin too: a line, marked like the rest.
    hub.they_offer(vec![item(9, "sword", "Slash damage +2%")], 3);
    hub.0.borrow_mut().wait_ms = 0;
    run.pass(&mut p, Some(&hub), 1.0);
    assert!(
        run.shows("Coin: 3 silver \u{b7} Changed"),
        "{:?}",
        run.said()
    );
    run.pass(&mut p, Some(&hub), 3.5);
    assert!(run.shows("Coin: 3 silver \u{b7} New"), "{:?}", run.said());
    run.click(&mut p, ACCEPT, Some(&hub));
    assert!(!run.shows("New") && !run.shows("Taken back") && !run.shows("Changed"));
    assert!(run.shows("Coin: 3 silver"));

    // A view that is old arms nothing: the hub does not answer, and two seconds
    // later the button is off.
    hub.they_offer(vec![item(9, "sword", "Slash damage +2%")], 310);
    hub.0.borrow_mut().wait_ms = 0;
    run.pass(&mut p, Some(&hub), 4.0);
    assert!(run.on(ACCEPT));
    hub.0.borrow_mut().deaf = Some(HubError::Busy);
    run.pass(&mut p, Some(&hub), 3.0);
    assert_eq!(
        run.why(ACCEPT),
        "The offer is being read again. Wait a moment.",
        "nothing acts on a view that is old"
    );
    hub.0.borrow_mut().deaf = None;
    run.pass(&mut p, Some(&hub), 1.5);
    assert!(run.on(ACCEPT));
    // A refusal is said in words.
    hub.0.borrow_mut().refuse = Some(HubError::Insufficient);
    run.click(&mut p, ACCEPT, Some(&hub));
    assert!(run.shows("You do not have enough coin."));
    hub.0.borrow_mut().refuse = None;
    // The other is elsewhere: said, over the last refusal.
    hub.0.borrow_mut().together = false;
    run.click(&mut p, "trade.carried.sword", Some(&hub));
    run.pass(&mut p, Some(&hub), 1.5);
    assert!(run.shows("Bojan is no longer here."), "{:?}", run.said());

    // The other accepts, then this player: done, and only Close is left.
    {
        let mut d = hub.0.borrow_mut();
        d.together = true;
        d.they_accepted = true;
    }
    run.pass(&mut p, Some(&hub), 1.5);
    assert!(run.shows("Accepted"));
    run.click(&mut p, ACCEPT, Some(&hub));
    assert!(run.shows("The trade is done."), "{:?}", run.said());
    assert!(!run.has(ACCEPT) && !run.has("trade.cancel"));
    assert_eq!(
        run.click(&mut p, "trade.leave", Some(&hub)),
        PeopleAction::Close
    );

    // Cancel says so to the hub and closes, and the window's own button does the same; a
    // trade called off by the hub says so.
    for (id, way) in [(8, "trade.cancel"), (9, "trade.close")] {
        let hub = Hub(RefCell::new(Desk {
            together: true,
            ..Desk::default()
        }));
        let mut p = People::trade(&hub, S, ME, id, "Bojan".into(), run.t);
        assert_eq!(run.click(&mut p, way, Some(&hub)), PeopleAction::Close);
        assert_eq!(hub.last(), PlayerEcon::TradeCancel { trade: id });
        let mut p = People::trade(&hub, S, ME, id, "Bojan".into(), run.t);
        run.pass(&mut p, Some(&hub), 1.5);
        assert!(run.shows("The trade was called off.") && run.on("trade.leave"));
    }
}

#[test]
fn why_a_trade_did_not_go_through_stays_while_the_same_offers_stand() {
    const ACCEPT: &str = "trade.accept";
    const HOW: &str = "Pick something and offer it, or drag it across.";
    for why in FAULTS {
        let said = fault_said(why);
        for size in SIZES {
            let hub = Hub(RefCell::new(Desk {
                together: true,
                fails: Some(why),
                carried: vec![item(1, "sword", "Slash damage +2%")],
                theirs: vec![item(8, "sword", "Slash damage +11%")],
                my_coin: 9,
                they_accepted: true,
                ..Desk::default()
            }));
            let mut run = Run::new();
            run.size = size;
            run.arrives(5, "Bojan", true);
            let mut p = People::trade(&hub, S, ME, 7, "Bojan".into(), run.t);
            run.pass(&mut p, Some(&hub), 4.5);
            assert!(run.shows(HOW) && run.on(ACCEPT), "{:?}", run.said());
            run.click(&mut p, ACCEPT, Some(&hub));
            assert_eq!(hub.0.borrow().version, 1);
            assert!(run.shows(said), "{:?}", run.said());
            run.pass(&mut p, Some(&hub), 5.0);
            assert!(run.shows(said), "{:?}", run.said());
            assert!(
                run.why(ACCEPT)
                    .starts_with("Look at the offer. You can accept in "),
                "{}",
                run.why(ACCEPT)
            );
            assert!(run.st.clipped.is_empty(), "{size:?}: {:?}", run.st.clipped);

            {
                let mut d = hub.0.borrow_mut();
                d.wait_ms = 0;
                d.they_accepted = true;
            }
            run.pass(&mut p, Some(&hub), 1.5);
            assert!(run.shows(said) && run.on(ACCEPT), "{:?}", run.said());
            run.click(&mut p, ACCEPT, Some(&hub));
            run.pass(&mut p, Some(&hub), 2.0);
            assert_eq!(hub.0.borrow().version, 2);
            assert!(run.shows(said), "{:?}", run.said());

            hub.they_offer(vec![item(9, "sword", "Slash damage +2%")], 0);
            run.pass(&mut p, Some(&hub), 1.5);
            assert!(!run.shows(said), "{:?}", run.said());

            {
                let mut d = hub.0.borrow_mut();
                d.wait_ms = 0;
                d.they_accepted = true;
            }
            run.pass(&mut p, Some(&hub), 4.5);
            run.click(&mut p, ACCEPT, Some(&hub));
            run.pass(&mut p, Some(&hub), 1.5);
            assert!(run.shows(said), "{:?}", run.said());
            run.click(&mut p, "trade.coin.silver", Some(&hub));
            run.typed(&mut p, "5", Some(&hub));
            run.click(&mut p, "trade.set_coin", Some(&hub));
            run.pass(&mut p, Some(&hub), 1.5);
            assert!(!run.shows(said), "{:?}", run.said());
            assert!(run.shows("The coin is in your offer."), "{:?}", run.said());
            hub.they_offer(vec![item(9, "sword", "Slash damage +2%")], 0);
            run.pass(&mut p, Some(&hub), 1.5);
            assert!(!run.shows(said), "{:?}", run.said());
            assert!(!run.shows("The coin is in your offer."), "{:?}", run.said());
        }
    }
}

#[test]
fn whoever_accepted_first_reads_why_a_trade_did_not_go_through_as_well() {
    const ACCEPT: &str = "trade.accept";
    const WAITS: &str = "You accepted. Waiting for Bojan.";
    for why in FAULTS {
        let said = fault_said(why);
        let hub = Hub(RefCell::new(Desk {
            together: true,
            carried: vec![item(1, "sword", "Slash damage +2%")],
            theirs: vec![item(8, "sword", "Slash damage +11%")],
            my_coin: 9,
            ..Desk::default()
        }));
        let mut run = Run::new();
        run.arrives(5, "Bojan", true);
        let mut p = People::trade(&hub, S, ME, 7, "Bojan".into(), run.t);
        run.pass(&mut p, Some(&hub), 4.5);
        run.click(&mut p, ACCEPT, Some(&hub));
        run.pass(&mut p, Some(&hub), 1.5);
        assert!(run.shows(WAITS) && !run.shows(said), "{:?}", run.said());

        let (theirs, coin) = {
            let d = hub.0.borrow();
            (d.theirs.clone(), d.their_coin)
        };
        hub.they_offer(theirs, coin);
        hub.0.borrow_mut().failed = Some(why);
        run.pass(&mut p, Some(&hub), 1.5);
        assert!(run.shows(said) && !run.shows(WAITS), "{:?}", run.said());
        hub.0.borrow_mut().wait_ms = 0;
        run.pass(&mut p, Some(&hub), 5.0);
        assert!(run.shows(said) && run.on(ACCEPT), "{:?}", run.said());

        run.click(&mut p, ACCEPT, Some(&hub));
        run.pass(&mut p, Some(&hub), 1.5);
        assert!(run.shows(WAITS) && !run.shows(said), "{:?}", run.said());

        hub.they_offer(vec![item(9, "sword", "Slash damage +2%")], 0);
        run.pass(&mut p, Some(&hub), 1.5);
        assert!(!run.shows(said) && !run.shows(WAITS), "{:?}", run.said());
    }
}

#[test]
fn its_own_key_puts_the_page_and_the_tavern_away_and_never_a_trade() {
    let hub = Hub(RefCell::new(Desk {
        together: true,
        ..Desk::default()
    }));
    let mut run = Run::new();
    let keys = [Key::People, Key::Inventory, Key::Journey, Key::Escape];
    let mut p = People::here(S, ME, run.t);
    assert_eq!(keys.map(|key| p.hears(key)), [true, false, false, false]);
    run.click(&mut p, "people.tavern", Some(&hub));
    assert_eq!(p.page, Page::Tavern);
    assert!(p.hears(Key::People));
    let trade = People::trade(&hub, S, ME, 7, "Bojan".into(), run.t);
    assert_eq!(keys.map(|key| trade.hears(key)), [false; 4]);
}

#[test]
fn the_line_of_a_request_lasts_no_longer_than_the_request() {
    let mut run = Run::new();
    let mut notices = crate::notice::Notices::default();
    let up = |notices: &crate::notice::Notices| -> Vec<String> {
        let shown = notices.shown(crate::notice::Lane::Toast);
        shown.map(|(n, _)| n.id.clone()).collect()
    };
    let trade = Social::line_of("Bojan", true);
    let invite = Social::line_of("Bojan", false);
    assert!(run.social.trade_asked(5, "Bojan".into(), run.t));
    assert!(run.social.invited("Bojan".into(), run.t));
    for line in [&trade, &invite] {
        notices.toast_here(line, crate::notice::Tone::Plain, "Bojan asks.");
    }
    notices.toast("bought", crate::notice::Tone::Good, "Bought.");
    notices.tick(0.0, |_| true);
    let after = |social: &Social, notices: &mut crate::notice::Notices| {
        notices.withdraw_all(|id| social.is_over(id));
        up(notices)
    };
    let all = [trade.as_str(), invite.as_str(), "bought"];
    assert_eq!(after(&run.social, &mut notices), all);
    run.social.answered("Bojan", true);
    assert_eq!(after(&run.social, &mut notices), all[1..]);
    run.social.forget(run.t + INVITE_LIFE);
    assert_eq!(after(&run.social, &mut notices), all[2..]);
}

/// A drag from the inventory onto the offer offers, and back takes back.
#[test]
fn a_thing_dragged_across_is_offered_and_dragged_back_is_taken_back() {
    let hub = Hub(RefCell::new(Desk {
        together: true,
        carried: vec![item(1, "sword", "Slash damage +2%")],
        ..Desk::default()
    }));
    let mut run = Run::new();
    let mut p = People::trade(&hub, S, ME, 7, "Bojan".into(), run.t);
    run.pass(&mut p, Some(&hub), 1.0);
    let offers = run.widget("trade.carried.sword").rect.centre();
    // (The first slot of one's own offer: under its heading.)
    let head = run
        .st
        .seen
        .iter()
        .find(|s| s.text == "You give")
        .unwrap()
        .rect;
    let onto = (head.x + 10.0, head.y + 40.0);
    let mut drag = |run: &mut Run, from: (f32, f32), to: (f32, f32)| {
        for (cursor, pressed, down, released) in [
            (from, true, true, false),
            (to, false, true, false),
            (to, false, true, false),
            (to, false, false, true),
        ] {
            let input = UiInput {
                cursor,
                last_cursor: from,
                pressed,
                down,
                released,
                ..Default::default()
            };
            run.frame(&mut p, &input, Some(&hub));
        }
        run.look(&mut p, Some(&hub));
    };
    drag(&mut run, offers, onto);
    assert_eq!(hub.last(), PlayerEcon::TradeOffer { trade: 7, item: 1 });
    let mine = run.widget("trade.yours.sword").rect.centre();
    drag(&mut run, mine, (offers.0, offers.1 + 80.0));
    assert_eq!(hub.last(), PlayerEcon::TradeRetract { trade: 7, item: 1 });
}

#[test]
fn the_tavern_hires_at_the_price_shown_and_lists_this_character() {
    let row = |character, name: &str, what: &str, role: &str, price, hires| TavernRow {
        character,
        name: name.into(),
        body: body_of(if role == "heal" { "elder" } else { "brute" }),
        frame: ArchetypeFrame::Colossus,
        what: what.into(),
        role: role.into(),
        price,
        hires,
    };
    let hub = Hub(RefCell::new(Desk {
        for_hire: vec![
            row(11, "Aldric", "Ironclad", "tank", 120, 0),
            row(12, "Mirela", "Mender", "heal", 95, 4),
        ],
        ..Desk::default()
    }));
    let mut run = Run::new();
    run.arrives(5, "Bojan", true);
    let mut p = People::here(S, ME, run.t);
    run.click(&mut p, "people.tavern", Some(&hub));
    assert_eq!(p.page, Page::Tavern);
    // What the rule is, before anybody pays; and the list.
    assert!(run.shows("The owner can take them back at any time, and no coin is returned."));
    assert_eq!(
        run.widget("tavern.row.aldric").text,
        "Aldric  Vanguard  1g 20s  "
    );
    assert_eq!(
        run.widget("tavern.row.mirela").text,
        "Mirela  Healer  95s  Hired 4 times"
    );
    // Each row begins with the face of who is for hire, by the body the hub says.
    assert_eq!(run.faces(), ["portrait/brute", "portrait/elder"]);
    assert!(run.shows("Not for hire. Name a price"));
    assert_eq!(
        run.why("tavern.hire"),
        "Pick a companion in the list first."
    );
    assert_eq!(run.why("tavern.dismiss"), "You have hired nobody.");
    assert_eq!(run.why("tavern.list"), "Name a price first.");
    assert_eq!(
        run.why("tavern.withdraw"),
        "Your character is not for hire."
    );
    // Hired at the price that was shown: the request names it.
    run.click(&mut p, "tavern.row.aldric", Some(&hub));
    assert!(run.shows("Vanguard. Goes first and takes the blows."));
    assert!(run.shows("Aldric, for 1 gold 20 silver"));
    run.click(&mut p, "tavern.hire", Some(&hub));
    assert_eq!(
        hub.last(),
        PlayerEcon::Hire {
            avatar: 11,
            price: 120
        }
    );
    assert!(run.shows("Hired. They join your squad at the next place you enter."));
    assert_eq!(
        run.widget("tavern.hired.aldric").text,
        "Aldric  Vanguard  12 h left"
    );
    assert_eq!(
        run.faces(),
        ["portrait/brute", "portrait/elder", "portrait/brute"]
    );
    assert_eq!(
        run.why("tavern.dismiss"),
        "Pick one of your companions first."
    );
    // The price is another by the time of the click: nothing is hired, and it is said.
    hub.0.borrow_mut().for_hire[1].price = 990;
    run.click(&mut p, "tavern.row.mirela", Some(&hub));
    // (The screen still shows the price it was told.)
    hub.0.borrow_mut().for_hire[1].price = 1_200;
    run.click(&mut p, "tavern.hire", Some(&hub));
    assert!(
        run.shows("The price just changed. Look again."),
        "{:?}",
        run.said()
    );
    // (The request named the price on the screen, not the one at the hub.)
    assert!(
        hub.0.borrow().asked.iter().any(|op| matches!(
            op,
            PlayerEcon::Hire {
                avatar: 12,
                price: 95
            }
        )),
        "{:?}",
        hub.0.borrow().asked
    );
    assert_eq!(hub.0.borrow().hires.len(), 1);
    // A hire is sent away.
    run.click(&mut p, "tavern.hired.aldric", Some(&hub));
    run.click(&mut p, "tavern.dismiss", Some(&hub));
    assert_eq!(hub.last(), PlayerEcon::Dismiss { hire: 911 });
    assert!(run.shows("Sent away."));
    // This character is listed at a price named in two fields, and taken off.
    run.click(&mut p, "tavern.price.gold", Some(&hub));
    run.typed(&mut p, "2", Some(&hub));
    run.click(&mut p, "tavern.list", Some(&hub));
    assert_eq!(hub.last(), PlayerEcon::HireList { price: 200 });
    assert!(run.shows("For hire at 2 gold, while you are away."));
    run.click(&mut p, "tavern.withdraw", Some(&hub));
    assert_eq!(hub.last(), PlayerEcon::HireUnlist);
    assert!(run.shows("Not for hire. Name a price"));
    assert!(run.st.clipped.is_empty(), "{:?}", run.st.clipped);
    // Back is the page of people again, and so is Escape; the window's × closes.
    run.click(&mut p, "tavern.back", Some(&hub));
    assert_eq!(p.page, Page::People);
    run.click(&mut p, "people.tavern", Some(&hub));
    let escape = UiInput {
        keys: vec![Key::Escape],
        ..Default::default()
    };
    assert_eq!(run.frame(&mut p, &escape, Some(&hub)), PeopleAction::None);
    assert_eq!(p.page, Page::People);
    run.click(&mut p, "people.tavern", Some(&hub));
    assert_eq!(
        run.click(&mut p, "tavern.close", Some(&hub)),
        PeopleAction::Close
    );
}

#[test]
fn every_page_is_whole_at_every_size() {
    // The longest words the content and the hub can put in a row: a name of 24
    // bytes, the longest material, the longest things an item is said to do, the
    // dearest price there is.
    let long = "Žanamarija Škrinjarić";
    let longest_name = "Abcdefghijklmnopqrstuvwx";
    let dearest = 10_000_000_000;
    let mut thunderstone = item(2, "", "");
    thunderstone.components = vec![("catalyst".into(), "catalyst/thunderstone".into())];
    thunderstone.what = "Element Stone".into();
    let mut cuirass = item(8, "cuirass", "Weapon damage taken \u{2212}13%");
    cuirass.place = gm_hub_proto::protocol::PLACE_ARMOUR;
    cuirass.what = "Armour".into();
    for size in SIZES {
        let hub = Hub(RefCell::new(Desk {
            together: true,
            carried: vec![
                item(1, "crossbow", "Pierce damage +11%"),
                thunderstone.clone(),
            ],
            theirs: vec![cuirass.clone(), thunderstone.clone()],
            their_coin: dearest,
            my_coin: dearest,
            with: Some(longest_name.into()),
            for_hire: vec![TavernRow {
                character: 11,
                name: longest_name.into(),
                body: None,
                frame: ArchetypeFrame::Infiltrator,
                what: "Frostweaver".into(),
                role: "tank".into(),
                price: dearest,
                hires: 12,
            }],
            hires: vec![HireRow {
                hire: 3,
                name: longest_name.into(),
                body: None,
                frame: ArchetypeFrame::Infiltrator,
                what: "Frostweaver".into(),
                role: "tank".into(),
                ends_at: 1_000 + 11 * 3600 + 59 * 60,
            }],
            listed: dearest,
            ..Desk::default()
        }));
        let mut run = Run::new();
        run.size = size;
        run.arrives(5, long, true);
        run.arrives(6, "Bojan", true);
        run.social.party = vec![long.into(), "Ana".into(), "Bojan".into()];
        run.social.invited("Bojan".into(), run.t);
        run.social.trade_asked(6, "Bojan".into(), run.t);
        let mut pages = vec![
            People::here(S, ME, run.t),
            People::trade(&hub, S, ME, 7, long.into(), run.t),
        ];
        let mut tavern = People::here(S, ME, run.t);
        run.click(&mut tavern, "people.tavern", Some(&hub));
        pages.push(tavern);
        for p in &mut pages {
            let row = match p.page {
                Page::People => "people.party.bojan",
                Page::Trade => "trade.carried.crossbow",
                Page::Tavern => "tavern.row.abcdefghijklmnopqrstuvwx",
            };
            run.click(p, row, Some(&hub));
            run.pass(p, Some(&hub), 1.5);
            if p.page == Page::Trade {
                // The other's offer with its marks: the coin, looked at and changed.
                assert!(
                    run.shows("Coin: 100,000,000 gold \u{b7} New"),
                    "{:?}",
                    run.said()
                );
                let cell = |id: &str| run.widget(&format!("trade.theirs.{id}")).text.clone();
                assert_eq!(
                    cell("cuirass"),
                    "Jerkin  Weapon damage taken \u{2212}13%  New"
                );
                let stone = cell("catalyst_thunderstone");
                assert_eq!(stone, "Thunderstone  Element Stone  New");
                assert!(run.shows(&format!("Trade with {longest_name}")));
            }
            if p.page == Page::Tavern {
                let price = format!("{longest_name}, for 100,000,000 gold");
                assert!(run.shows(&price), "{:?}", run.said());
            }
            tidy(&run.canvas, &run.st, NEED);
            if size == (1560.0, 720.0) {
                ui::tests::words_apart(&run.st, p.page.name());
            }
            // Every window fits 620 by 352 dots.
            let window = run.canvas.rects[0].0;
            let s = ui::scale_for(size, NEED, 0);
            assert!(
                window.w <= 620.0 * s && window.h <= 352.0 * s,
                "{window:?} at {s}"
            );
            assert!(
                run.st.clipped.is_empty(),
                "{} at {size:?}: cut {:?}",
                p.page.name(),
                run.st.clipped
            );
            // A price and what somebody is are never cut; a long name in a narrow
            // list may be (the line under the list has it whole).
            let cut: Vec<&String> = run
                .st
                .cut_cells
                .iter()
                .filter(|c| !c.contains("Žana") && c.as_str() != longest_name)
                .collect();
            assert!(cut.is_empty(), "{} at {size:?}: cut {cut:?}", p.page.name());
        }
    }
}
