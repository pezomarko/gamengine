use std::cell::RefCell;

use gm_hub_proto::protocol::{PLACE_NONE, PLACE_WEAPON};

use super::*;
use crate::ui::tests::{Recorder, SIZES, tidy};
use crate::ui::{UiInput, UiState};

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
        what: if whole {
            "a weapon, 250 of 250".to_string()
        } else {
            "a core, for crafting".to_string()
        },
        does: if does.is_empty() {
            Vec::new()
        } else {
            vec![does.to_string()]
        },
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
    asked: Vec<PlayerEcon>,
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
        };
        let reply = match (refused, op) {
            (Some(e), _) => Err(e),
            (None, PlayerEcon::TradeView { .. }) => Ok(PlayerEconReply::TradeView {
                state: d.state,
                version: d.version,
                wait_ms: d.wait_ms,
                with: d.with.clone().unwrap_or_else(|| "Bojan".into()),
                together: d.together,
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
                    Err(HubError::Invalid("the offer changed".into()))
                } else if d.wait_ms > 0 {
                    Err(HubError::Cooldown)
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
                            what: row.what,
                            role: row.role,
                            ends_at: 1_000 + 12 * 3600,
                        });
                        Ok(PlayerEconReply::Id(900 + avatar))
                    }
                    Some(_) => Err(HubError::Invalid("the price changed: look again".into())),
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
        });
    }

    fn frame(&mut self, p: &mut People, input: &UiInput, hub: Option<&Hub>) -> PeopleAction {
        self.canvas = Recorder::new(self.size.0, self.size.1);
        let mut ui = Ui::begin(
            &mut self.canvas,
            &mut self.st,
            input,
            p.page.name(),
            PANEL_UNITS,
        );
        let hub = hub.map(|h| h as &dyn HubApi);
        let action = p.frame(
            &mut ui,
            hub,
            "Ana",
            &mut self.social,
            &self.here,
            self.word.as_deref(),
            self.t,
            1_000,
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

    fn click(&mut self, p: &mut People, text: &str, hub: Option<&Hub>) -> PeopleAction {
        self.look(p, hub);
        let at = self
            .st
            .find(text)
            .unwrap_or_else(|| panic!("nothing to click says {text:?}: {:?}", self.said()))
            .rect
            .centre();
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

    fn offers(&self, text: &str) -> bool {
        self.st.find(text).is_some()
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
    assert!(run.shows("you are in no party"));
    assert!(run.shows("Bojan") && run.shows("Cvita") && run.shows("De Vil"));
    // Nothing is picked: nothing acts but what needs no row.
    for off in [
        "Invite", "Join", "Decline", "Remove", "Leave", "Trade", "Whisper", "Tavern",
    ] {
        assert!(!run.offers(off), "{off} with nothing picked");
    }
    // A row is picked: somebody here can be asked into a party, and whispered to;
    // a trade needs a hub and somebody near.
    run.click(&mut p, "Bojan", None);
    assert!(run.offers("Invite") && run.offers("Whisper") && !run.offers("Trade"));
    assert_eq!(
        run.click(&mut p, "Invite", None),
        PeopleAction::Zone(FromClient::PartyInvite {
            name: "Bojan".into()
        })
    );
    // The zone takes one a second: the button is off for that long. What the zone
    // answers is said on the page as well as in the chat's lines under it.
    assert!(!run.offers("Invite"));
    run.word = Some("Bojan was asked to join".into());
    run.look(&mut p, None);
    assert!(run.shows("Bojan was asked to join"));
    run.word = None;
    run.pass(&mut p, None, 1.5);
    assert!(run.offers("Invite"));
    // A whisper to a name with a space in it is written as one word.
    run.click(&mut p, "De Vil", None);
    assert_eq!(
        run.click(&mut p, "Whisper", None),
        PeopleAction::Whisper("DeVil".into())
    );

    // The party is the zone's word: the leader first.
    run.social.party = vec!["Ana".into(), "Bojan".into(), "Ema".into()];
    run.look(&mut p, None);
    assert!(run.shows("your party: Ana, Bojan, Ema"));
    assert!(run.shows("Bojan  party") && run.shows("Ema  party, away"));
    // The leader removes; anybody leaves; a member is not invited again.
    run.click(&mut p, "Bojan", None);
    assert!(!run.offers("Invite") && run.offers("Remove") && run.offers("Leave"));
    assert_eq!(
        run.click(&mut p, "Remove", None),
        PeopleAction::Zone(FromClient::PartyRemove {
            name: "Bojan".into()
        })
    );
    run.pass(&mut p, None, 1.5);
    assert_eq!(
        run.click(&mut p, "Leave", None),
        PeopleAction::Zone(FromClient::PartyLeave)
    );
    // Somebody else leads: no inviting, no removing.
    run.social.party = vec!["Bojan".into(), "Ana".into()];
    run.pass(&mut p, None, 1.5);
    assert!(run.shows("Bojan  leads"));
    run.click(&mut p, "Cvita", None);
    assert!(!run.offers("Invite") && !run.offers("Remove") && run.offers("Leave"));

    // Who asked what is on its row, and the buttons answer it.
    run.social.party.clear();
    assert!(run.social.invited("Cvita".into(), run.t));
    assert!(
        !run.social.invited("cvita".into(), run.t),
        "the same one, once"
    );
    assert!(run.social.trade_asked(5, "Bojan".into(), run.t));
    run.look(&mut p, None);
    assert!(run.shows("Cvita  invites you") && run.shows("Bojan  asks to trade"));
    assert!(run.offers("Join") && run.offers("Decline"));
    assert_eq!(
        run.click(&mut p, "Join", None),
        PeopleAction::Zone(FromClient::PartyAnswer {
            from: "Cvita".into(),
            join: true
        })
    );
    // The invitation stands until the party itself answers it (the zone may have
    // refused the request); the button is off for the zone's second meanwhile.
    assert!(run.shows("invites you"));
    assert!(!run.offers("Join"));
    run.social.party = vec!["Cvita".into(), "Ana".into()];
    run.social.asks.retain(|a| a.trade.is_some());
    run.pass(&mut p, None, 1.5);
    assert!(!run.shows("invites you"), "in the party: answered");
    run.social.party.clear();
    // Declining takes the invitation off the page at once.
    assert!(run.social.invited("Cvita".into(), run.t));
    run.pass(&mut p, None, 1.5);
    run.click(&mut p, "Cvita", None);
    assert_eq!(
        run.click(&mut p, "Decline", None),
        PeopleAction::Zone(FromClient::PartyAnswer {
            from: "Cvita".into(),
            join: false
        })
    );
    assert!(!run.shows("invites you"), "declined");
    // A trade: with a hub, with somebody near. Asking back is the same request.
    let hub = Hub(RefCell::default());
    run.pass(&mut p, Some(&hub), 1.5);
    assert!(!run.offers("Trade"), "Cvita is across the square");
    run.click(&mut p, "Bojan", Some(&hub));
    assert_eq!(
        run.click(&mut p, "Trade", Some(&hub)),
        PeopleAction::Zone(FromClient::TradeAsk { with: 5 })
    );
    assert!(
        hub.0.borrow().asked.is_empty(),
        "the zone is asked, not the hub"
    );

    // The rows keep their places while the page is up: whoever leaves stays as a row
    // that says so, whoever comes is added at the end, and what was picked stays
    // picked by its name.
    run.click(&mut p, "Cvita", Some(&hub));
    let place = |run: &Run, name: &str| run.st.find(name).unwrap().rect.y;
    let (bojan, cvita) = (place(&run, "Bojan"), place(&run, "Cvita"));
    run.here.remove(0);
    run.arrives(9, "Aldric", true);
    run.pass(&mut p, Some(&hub), 1.5);
    assert!(run.shows("Bojan  gone"));
    assert_eq!((place(&run, "Bojan"), place(&run, "Cvita")), (bojan, cvita));
    assert!(place(&run, "Aldric") > cvita, "added at the end");
    assert!(run.offers("Invite"), "Cvita is still picked");
    // An invitation and a request to trade lapse by themselves.
    run.social.invited("De Vil".into(), run.t);
    run.social.trade_asked(7, "De Vil".into(), run.t);
    run.pass(&mut p, Some(&hub), 31.0);
    assert!(run.shows("De Vil  invites you") && !run.shows("asks to trade"));
    run.pass(&mut p, Some(&hub), 30.0);
    assert!(!run.shows("invites you"));
    // Escape closes it.
    let escape = UiInput {
        keys: vec![Key::Escape],
        ..Default::default()
    };
    assert_eq!(run.frame(&mut p, &escape, Some(&hub)), PeopleAction::Close);
    assert!(run.st.clipped.is_empty(), "{:?}", run.st.clipped);
}

#[test]
fn a_trade_marks_what_was_not_agreed_to_and_arms_only_what_was_looked_at() {
    let hub = Hub(RefCell::new(Desk {
        together: true,
        carried: vec![item(1, "sword", "slash +2.0%"), item(2, "", "")],
        ..Desk::default()
    }));
    let mut run = Run::new();
    let mut p = People::trade(&hub, S, ME, 7, "Bojan".into(), run.t);
    run.look(&mut p, Some(&hub));
    assert!(run.shows("trade with Bojan"));
    assert!(run.shows("you give") && run.shows("Bojan gives"));
    // A row says what a thing does and, of gear, how much of it is left.
    assert!(run.shows("sword  slash +2.0%, 250 of 250"));
    assert!(run.shows("iron  a core, for crafting"));
    // The coin is a row of each offer.
    assert!(run.shows("coin  0 s"));
    // It is asked for once a second while the window is up, not every frame.
    let before = hub.looks();
    run.pass(&mut p, Some(&hub), 4.0);
    assert!(
        (3..=5).contains(&(hub.looks() - before)),
        "{}",
        hub.looks() - before
    );
    // Nothing is offered on either side: there is nothing to accept.
    assert!(!run.offers("Accept") && run.offers("Cancel"));

    // The other offers the best sword. It is new, and says so; it can be accepted
    // only when the hub's three seconds are over AND it has been on this screen
    // for three.
    hub.they_offer(vec![item(8, "sword", "slash +11.0%")], 0);
    run.pass(&mut p, Some(&hub), 1.0);
    assert!(run.shows("sword  slash +11.0%, 250 of 250  new"));
    assert!(!run.offers("Accept"));
    assert!(
        run.shows("look at the offer: it can be accepted in"),
        "{:?}",
        run.said()
    );
    hub.0.borrow_mut().wait_ms = 0;
    run.pass(&mut p, Some(&hub), 1.0);
    assert!(!run.offers("Accept"), "the hub is ready, the eye is not");
    run.pass(&mut p, Some(&hub), 2.0);
    assert!(run.offers("Accept"));
    // The quick swap before anything was agreed to: the lesser sword in the place
    // of the one that was looked at is not merely new, it is a change, and the one
    // that was looked at is still shown, struck.
    hub.they_offer(vec![item(9, "sword", "slash +2.0%")], 0);
    run.pass(&mut p, Some(&hub), 1.0);
    assert!(
        run.shows("sword  slash +2.0%, 250 of 250  changed"),
        "{:?}",
        run.said()
    );
    assert!(run.shows("sword  slash +11.0%, 250 of 250  taken back"));
    assert!(run.shows("Bojan changed the offer: look at what is marked"));
    assert!(!run.offers("Accept"));
    hub.they_offer(vec![item(8, "sword", "slash +11.0%")], 0);
    hub.0.borrow_mut().wait_ms = 0;
    // (Seen at the next look, within a second; three seconds on the screen from then.)
    run.pass(&mut p, Some(&hub), 4.5);
    assert!(run.offers("Accept"), "{:?}", run.said());
    // This player's own offer: an item and coin, by the hub's requests.
    run.click(&mut p, "iron", Some(&hub));
    run.click(&mut p, "Offer", Some(&hub));
    assert_eq!(hub.last(), PlayerEcon::TradeOffer { trade: 7, item: 2 });
    assert!(run.shows("iron  a core, for crafting  offered"));
    run.click(&mut p, "silver", Some(&hub));
    run.typed(&mut p, "50", Some(&hub));
    run.click(&mut p, "Set coin", Some(&hub));
    assert_eq!(hub.last(), PlayerEcon::TradeCoin { trade: 7, coin: 50 });
    // The hub's word on this player's own change stays through the version it made;
    // the other's next change clears it (the word was about the offer before).
    run.pass(&mut p, Some(&hub), 1.5);
    assert!(run.shows("the coin is set"), "{:?}", run.said());
    hub.they_offer(vec![item(8, "sword", "slash +11.0%")], 0);
    run.pass(&mut p, Some(&hub), 1.5);
    assert!(!run.shows("the coin is set"), "{:?}", run.said());
    // Its own change began the three seconds again, at the hub and on the screen.
    assert!(!run.offers("Accept"));
    hub.0.borrow_mut().wait_ms = 0;
    run.pass(&mut p, Some(&hub), 3.5);
    run.click(&mut p, "Accept", Some(&hub));
    assert!(matches!(
        hub.last(),
        PlayerEcon::TradeAccept { trade: 7, .. }
    ));
    assert!(run.shows("you accepted: waiting for Bojan"));
    assert!(!run.shows("new"), "what was accepted is agreed to");

    // The swap after an accept: the other takes the sword back and puts a lesser one
    // of the same name in its place. Both accepts are gone; the new one is marked
    // and the old one is still shown, struck, with a line that says what happened.
    hub.they_offer(vec![item(9, "sword", "slash +2.0%")], 0);
    run.pass(&mut p, Some(&hub), 1.0);
    assert!(run.shows("sword  slash +2.0%, 250 of 250  changed"));
    assert!(run.shows("sword  slash +11.0%, 250 of 250  taken back"));
    assert!(run.shows("Bojan changed the offer: look at what is marked"));
    assert!(!run.offers("Accept"));
    // The marks do not fade with the three seconds: they stay until this player
    // accepts again, however long that is. (Looked at for three seconds, the change
    // is "new" rather than "changed": not agreed to, and no longer a surprise.)
    hub.0.borrow_mut().wait_ms = 0;
    run.pass(&mut p, Some(&hub), 20.0);
    assert!(run.offers("Accept"));
    assert!(
        run.shows("sword  slash +2.0%, 250 of 250  new"),
        "{:?}",
        run.said()
    );
    assert!(run.shows("sword  slash +11.0%, 250 of 250  taken back"));
    assert!(run.shows("Bojan changed the offer"));
    // The coin too: a row, marked like the rest.
    hub.they_offer(vec![item(9, "sword", "slash +2.0%")], 3);
    hub.0.borrow_mut().wait_ms = 0;
    run.pass(&mut p, Some(&hub), 1.0);
    assert!(run.shows("coin  3 s  changed"), "{:?}", run.said());
    run.pass(&mut p, Some(&hub), 3.5);
    assert!(run.shows("coin  3 s  new"), "{:?}", run.said());
    run.click(&mut p, "Accept", Some(&hub));
    assert!(!run.shows("new") && !run.shows("taken back") && !run.shows("changed"));
    assert!(run.shows("coin  3 s"));

    // A view that is old arms nothing: the hub does not answer, and two seconds
    // later the button is off.
    hub.they_offer(vec![item(9, "sword", "slash +2.0%")], 310);
    hub.0.borrow_mut().wait_ms = 0;
    run.pass(&mut p, Some(&hub), 4.0);
    assert!(run.offers("Accept"));
    hub.0.borrow_mut().deaf = Some(HubError::Busy);
    run.pass(&mut p, Some(&hub), 3.0);
    assert!(!run.offers("Accept"), "nothing acts on a view that is old");
    hub.0.borrow_mut().deaf = None;
    run.pass(&mut p, Some(&hub), 1.5);
    assert!(run.offers("Accept"));
    // A refusal is said in words.
    hub.0.borrow_mut().refuse = Some(HubError::Insufficient);
    run.click(&mut p, "Accept", Some(&hub));
    assert!(run.shows("not enough coin"));
    hub.0.borrow_mut().refuse = None;
    // The other is elsewhere: said, over the last refusal.
    hub.0.borrow_mut().together = false;
    run.click(&mut p, "sword", Some(&hub));
    run.pass(&mut p, Some(&hub), 1.5);
    assert!(run.shows("Bojan is not here any more"), "{:?}", run.said());

    // The other accepts, then this player: done, and only Close is left.
    {
        let mut d = hub.0.borrow_mut();
        d.together = true;
        d.they_accepted = true;
    }
    run.pass(&mut p, Some(&hub), 1.5);
    run.click(&mut p, "Accept", Some(&hub));
    assert!(run.shows("the trade is done"), "{:?}", run.said());
    assert!(!run.offers("Accept") && !run.offers("Cancel") && run.offers("Close"));
    assert_eq!(run.click(&mut p, "Close", Some(&hub)), PeopleAction::Close);

    // Cancel says so to the hub and closes; a trade called off by the hub says so.
    let hub = Hub(RefCell::new(Desk {
        together: true,
        ..Desk::default()
    }));
    let mut p = People::trade(&hub, S, ME, 8, "Bojan".into(), run.t);
    assert_eq!(run.click(&mut p, "Cancel", Some(&hub)), PeopleAction::Close);
    assert_eq!(hub.last(), PlayerEcon::TradeCancel { trade: 8 });
    let mut p = People::trade(&hub, S, ME, 8, "Bojan".into(), run.t);
    run.pass(&mut p, Some(&hub), 1.5);
    assert!(run.shows("the trade was called off") && run.offers("Close"));
}

#[test]
fn the_tavern_hires_at_the_price_shown_and_lists_this_character() {
    let row = |character, name: &str, what: &str, role: &str, price, hires| TavernRow {
        character,
        name: name.into(),
        what: what.into(),
        role: role.into(),
        price,
        hires,
    };
    let hub = Hub(RefCell::new(Desk {
        for_hire: vec![
            row(11, "Aldric", "ironclad: colossus in plate", "tank", 120, 0),
            row(12, "Mirela", "mender: caster in cloth", "heal", 95, 4),
        ],
        ..Desk::default()
    }));
    let mut run = Run::new();
    run.arrives(5, "Bojan", true);
    let mut p = People::here(S, ME, run.t);
    run.click(&mut p, "Tavern", Some(&hub));
    assert_eq!(p.page, Page::Tavern);
    // What the rule is, before anybody pays; and the list, in the hub's words.
    assert!(run.shows("may take it back at any time") && run.shows("nothing is refunded"));
    assert!(run.shows("Aldric  tank  1 g 20 s"));
    assert!(run.shows("Mirela  heal  95 s  hired 4x"));
    assert!(run.shows("not for hire: name a price to list this character"));
    assert!(!run.offers("Hire") && !run.offers("Dismiss") && !run.offers("Withdraw"));
    // Hired at the price that was shown: the request names it.
    run.click(&mut p, "Aldric", Some(&hub));
    assert!(run.shows("ironclad: colossus in plate, tank") && run.shows("Aldric for"));
    run.click(&mut p, "Hire", Some(&hub));
    assert_eq!(
        hub.last(),
        PlayerEcon::Hire {
            avatar: 11,
            price: 120
        }
    );
    assert!(run.shows("hired: it joins your squad at the next zone you enter"));
    assert!(run.shows("Aldric  tank  12 h 0 min"));
    // The price is another by the time of the click: nothing is hired, and it is said.
    hub.0.borrow_mut().for_hire[1].price = 990;
    run.click(&mut p, "Mirela", Some(&hub));
    // (The screen still shows the price it was told.)
    hub.0.borrow_mut().for_hire[1].price = 1_200;
    run.click(&mut p, "Hire", Some(&hub));
    assert!(
        run.shows("the price changed: look again"),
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
    run.click(&mut p, "Aldric  tank  12 h 0 min", Some(&hub));
    run.click(&mut p, "Dismiss", Some(&hub));
    assert_eq!(hub.last(), PlayerEcon::Dismiss { hire: 911 });
    assert!(run.shows("sent away"));
    // This character is listed at a price named in two fields, and taken off.
    run.click(&mut p, "gold", Some(&hub));
    run.typed(&mut p, "2", Some(&hub));
    run.click(&mut p, "List", Some(&hub));
    assert_eq!(hub.last(), PlayerEcon::HireList { price: 200 });
    assert!(run.shows("this character is for hire at"));
    run.click(&mut p, "Withdraw", Some(&hub));
    assert_eq!(hub.last(), PlayerEcon::HireUnlist);
    assert!(run.shows("not for hire: name a price to list this character"));
    assert!(run.st.clipped.is_empty(), "{:?}", run.st.clipped);
    // Back is the page of people again.
    run.click(&mut p, "Back", Some(&hub));
    assert_eq!(p.page, Page::People);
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
    thunderstone.what = "a catalyst, for crafting".into();
    let mut cuirass = item(8, "cuirass", "physical -12.5%");
    cuirass.place = gm_hub_proto::protocol::PLACE_ARMOUR;
    cuirass.what = "an armour, 250 of 250".into();
    for size in SIZES {
        let hub = Hub(RefCell::new(Desk {
            together: true,
            carried: vec![item(1, "crossbow", "pierce +11.0%"), thunderstone.clone()],
            theirs: vec![cuirass.clone(), thunderstone.clone()],
            their_coin: dearest,
            my_coin: dearest,
            with: Some(longest_name.into()),
            for_hire: vec![TavernRow {
                character: 11,
                name: longest_name.into(),
                what: "frostweaver: infiltrator in leather".into(),
                role: "support".into(),
                price: dearest,
                hires: 12,
            }],
            hires: vec![HireRow {
                hire: 3,
                name: longest_name.into(),
                what: "frostweaver: infiltrator in leather".into(),
                role: "support".into(),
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
        run.click(&mut tavern, "Tavern", Some(&hub));
        pages.push(tavern);
        for p in &mut pages {
            let row = match p.page {
                Page::People => "Bojan",
                Page::Trade => "crossbow",
                Page::Tavern => longest_name,
            };
            run.click(p, row, Some(&hub));
            run.pass(p, Some(&hub), 1.5);
            if p.page == Page::Trade {
                // The other's offer with its marks: the coin, looked at and changed.
                assert!(run.shows("coin  100,000,000 g  new"), "{:?}", run.said());
                assert!(run.shows("cuirass  physical -12.5%, 250 of 250  new"));
                assert!(run.shows("thunderstone  a catalyst, for crafting  new"));
                assert!(run.shows(&format!("trade with {longest_name}")));
            }
            if p.page == Page::Tavern {
                assert!(
                    run.shows(&format!("{longest_name} for")),
                    "{:?}",
                    run.said()
                );
            }
            tidy(&run.canvas, &run.st, PANEL_UNITS);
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
