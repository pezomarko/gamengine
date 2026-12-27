use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use gm_core::build::{StageDef, StartDef};
use gm_core::sim::test_content;
use gm_core::tick::TickRate;
use gm_hub_proto::player::PLAYER_VERSION;
use gm_hub_proto::protocol::{LocationSummary, SessionToken, TokenPayload};

use super::stage::Arrival;
use super::*;
use crate::ui::tests::Recorder;
use crate::ui::{UiInput, UiState};

mod begin;
mod creation;
mod layout;

/// A hub that answers what the test told it to, and remembers what it was asked.
#[derive(Clone, Default)]
struct Script {
    answers: Rc<RefCell<VecDeque<Answer>>>,
    asked: Rc<RefCell<Vec<PlayerRequest>>>,
    /// While set, what is asked is not answered: the answers wait in `held` for the
    /// test to give them, as a hub's do on a slow line.
    slow: Rc<std::cell::Cell<bool>>,
    held: Rc<RefCell<VecDeque<crate::hub::Filler<Answer>>>>,
    /// The hub's zones: what it lists whenever it is asked, at once and beside the script
    /// (Play asks before every entry; with none listed nothing is offered).
    zones: Rc<RefCell<Vec<ZoneSummary>>>,
    listed: Rc<std::cell::Cell<u32>>,
}

impl Script {
    fn then(&self, answer: Answer) -> &Script {
        self.answers.borrow_mut().push_back(answer);
        self
    }
    fn asked(&self) -> Vec<PlayerRequest> {
        self.asked.borrow().clone()
    }
    /// The oldest request still waiting gets its answer.
    fn answer(&self, answer: Answer) {
        let waiting = self.held.borrow_mut().pop_front();
        waiting.expect("a request is waiting").fill(answer);
    }
}

impl HubApi for Script {
    fn call(&self, req: PlayerRequest) -> Pending<Answer> {
        if matches!(req, PlayerRequest::ListZones { .. }) {
            self.listed.set(self.listed.get() + 1);
            return Pending::ready(Ok(PlayerResponse::Zones(self.zones.borrow().clone())));
        }
        self.asked.borrow_mut().push(req);
        if self.slow.get() {
            let (pending, filler) = Pending::new();
            self.held.borrow_mut().push_back(filler);
            return pending;
        }
        let answer = self
            .answers
            .borrow_mut()
            .pop_front()
            .unwrap_or(Err(RpcError::Other("the hub does not answer".into())));
        Pending::ready(answer)
    }
}

/// The content the scripted hub serves: the fixture's bodies, and what a new character
/// starts with as `journey.toml` has it.
fn pack() -> ContentPack {
    let mut pack = test_content::pack(TickRate::COMBAT);
    pack.start = StartDef {
        make: vec!["core/tin".into(), "frame/oak".into()],
        purse: 20,
        kits: 3,
        fps_weapon: "musket".into(),
        fps_ammo: "ball".into(),
        fps_rounds: 30,
    };
    // The journey as `journey.toml` has it: a stage a trial, in the order walked.
    pack.stages = [
        ("arrival", "Arrival", "town"),
        ("yard", "The Yard", "town"),
        ("gate", "The Gate", "dungeon"),
        ("hall", "The Hall", "dungeon"),
        ("antechamber", "The Antechamber", "dungeon"),
        ("warden", "The Warden", "dungeon"),
        ("rite", "The Rite", "dungeon"),
    ]
    .map(|(key, name, zone)| StageDef {
        key: key.into(),
        name: name.into(),
        zone: zone.into(),
        trial: key.into(),
        ..StageDef::default()
    })
    .into();
    pack
}

fn character(id: i64, name: &str, zone: Option<&str>) -> CharacterSummary {
    let pack = pack();
    let soldier = pack.body("soldier").expect("the fixture has a soldier");
    let body = &pack.bodies[soldier as usize];
    let build = Build::of_body(
        &pack,
        soldier,
        Mode::Action,
        body.suggested,
        Default::default(),
        Vec::new(),
    )
    .expect("a soldier's build");
    let mut worn: [String; PLACES] = Default::default();
    worn[0] = "sword".into();
    worn[1] = "shield".into();
    CharacterSummary {
        id,
        name: name.into(),
        build,
        location: LocationSummary::Offline,
        last_zone: zone.map(str::to_string),
        play_seconds: 4000,
        model: None,
        worn,
        journey: Default::default(),
    }
}

fn ticket(zone: &str, character: i64) -> ZoneTicket {
    ZoneTicket {
        zone: zone.into(),
        addr: "127.0.0.1:4433".parse().unwrap(),
        cert_der: Vec::new(),
        web: None,
        token: SessionToken {
            payload: TokenPayload {
                account: 1,
                character,
                zone: zone.into(),
                issued_at: 0,
                expires_at: 0,
                nonce: [0; 16],
            },
            signature: [0; 64],
        },
    }
}

/// The session the scripted hub hands out.
const S: SessionId = SessionId([7; 16]);

struct Run {
    front: Front,
    state: UiState,
    hub: Script,
    /// The frame's size, and what the last frame drew.
    size: (f32, f32),
    drawn: Recorder,
    /// Drawn with the committed bundle's faces and skin (a layout test), and with
    /// fingers on the glass.
    bundle: bool,
    touch: bool,
}

thread_local! {
    /// The committed atlas, read once.
    static BUNDLE: Recorder = Recorder::with_bundle(1.0, 1.0);
    /// The committed bundle's manifest: which model a template is, which an ability holds.
    static MANIFEST: gm_model::manifest::Manifest = {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/built/content/manifest.gmc"
        );
        let bytes = std::fs::read(path).expect("the committed manifest");
        gm_model::manifest::Manifest::decode(&bytes).expect("the manifest reads")
    };
}

impl Run {
    fn new(auto: Option<Auto>, answers: Vec<Answer>) -> Run {
        let hub = Script::default();
        for a in answers {
            hub.then(a);
        }
        Run {
            front: Front::new(Box::new(hub.clone()), String::new(), String::new(), auto),
            state: UiState::default(),
            hub,
            size: (1280.0, 720.0),
            drawn: Recorder::default(),
            bundle: false,
            touch: false,
        }
    }

    /// A person at the login of an account that has these characters.
    fn logged_in(characters: Vec<CharacterSummary>, then: Vec<Answer>) -> Run {
        let mut answers = vec![
            session(),
            Ok(PlayerResponse::Characters(characters)),
            content(),
        ];
        answers.extend(then);
        let mut run = Run::new(None, answers);
        run.log_in();
        run
    }

    fn log_in(&mut self) {
        self.frame(&UiInput::default());
        self.field("#login.account", "someone@example.com");
        self.field("#login.password", "a long password");
        self.click("#login.submit");
        self.settle();
    }

    fn frame(&mut self, input: &UiInput) -> Action {
        let mut canvas = Recorder::new(self.size.0, self.size.1);
        if self.bundle {
            canvas.faces = BUNDLE.with(|b| b.faces.clone());
        }
        let mut ui = Ui::begin(
            &mut canvas,
            &mut self.state,
            input,
            self.front.screen.name(),
            PANEL_UNITS,
        );
        ui.touch = self.touch;
        let actions = MANIFEST.with(|m| self.front.frame(&mut ui, Looks(Some(m))));
        ui.end();
        self.drawn = canvas;
        // What an answer asked for, or what the screen did: the tests here never
        // have both in one frame.
        match actions {
            [Action::None, clicked] => clicked,
            [answered, Action::None] => answered,
            both => panic!("two actions in one frame: {both:?}"),
        }
    }

    /// The screen as it stands is whole (see `ui::tests::tidy`): every screen here lies
    /// across the frame.
    fn tidy(&mut self) {
        if self.front.wait.is_none() {
            self.frame(&UiInput::default());
        }
        crate::ui::tests::tidy_in(&self.drawn, &self.state, PANEL_UNITS, true);
        assert!(
            self.state.clipped.is_empty(),
            "{}: cut short: {:?}",
            self.state.screen,
            self.state.clipped
        );
    }

    /// Frames until the machine has nothing more to pick up; the actions on the way.
    fn settle(&mut self) -> Vec<Action> {
        let mut actions = Vec::new();
        for _ in 0..8 {
            match self.frame(&UiInput::default()) {
                Action::None if self.front.wait.is_none() => break,
                Action::None => {}
                a => actions.push(a),
            }
        }
        actions
    }

    /// A click on a widget by its id (`#login.submit`) or by what it is called.
    fn click(&mut self, what: &str) -> Action {
        let at = self
            .state
            .find(what)
            .unwrap_or_else(|| panic!("nothing to click is {what:?}: {}", self.state.dump()))
            .rect
            .centre();
        let press = UiInput {
            cursor: at,
            pressed: true,
            down: true,
            ..Default::default()
        };
        let a = self.frame(&press);
        assert_eq!(a, Action::None);
        let action = self.frame(&UiInput {
            cursor: at,
            released: true,
            ..Default::default()
        });
        // What the click changed is on the screen a frame later; an answer that is
        // waited for is left for `settle`.
        if action == Action::None && self.front.wait.is_none() {
            assert_eq!(self.frame(&UiInput::default()), Action::None);
        }
        action
    }

    fn field(&mut self, id: &str, text: &str) {
        let a = self.click(id);
        assert_eq!(a, Action::None);
        self.frame(&UiInput {
            text: text.into(),
            ..Default::default()
        });
        self.frame(&UiInput::default());
    }

    fn key(&mut self, key: Key) -> Action {
        let a = self.frame(&UiInput {
            keys: vec![key],
            ..Default::default()
        });
        if a == Action::None && self.front.wait.is_none() {
            self.frame(&UiInput::default());
        }
        a
    }

    fn said(&self) -> Vec<String> {
        self.state.seen.iter().map(|s| s.text.clone()).collect()
    }

    fn says(&self, text: &str) -> bool {
        self.state.shows(text)
    }

    /// Whether the screen reads so, across the lines a sentence was wrapped into.
    fn reads(&self, text: &str) -> bool {
        self.said().join(" ").contains(text)
    }

    /// Whether the widget of this id is drawn and on.
    fn on(&self, id: &str) -> bool {
        self.state.shows(&format!("#{id} on"))
    }
}

fn session() -> Answer {
    Ok(PlayerResponse::Session {
        session: S,
        account: 1,
    })
}

fn refused(e: HubError) -> Answer {
    Err(RpcError::Refused(e))
}

fn content() -> Answer {
    Ok(PlayerResponse::Content {
        pack: pack(),
        blurbs: Vec::new(),
    })
}

fn free() -> Answer {
    Ok(PlayerResponse::Name(NameAnswer::Free))
}

#[test]
fn a_person_logs_in_picks_a_character_and_gets_a_ticket() {
    let mut second = character(6, "Brena", None);
    second.journey.passed = vec!["arrival".into()];
    let mut run = Run::new(
        None,
        vec![
            session(),
            Ok(PlayerResponse::Characters(vec![
                character(5, "Aldric", Some("arena")),
                second,
            ])),
            content(),
            Ok(PlayerResponse::Ticket(ticket("arena", 6))),
        ],
    );
    run.frame(&UiInput::default());
    assert_eq!(run.front.screen, Screen::Login);
    run.field("#login.account", "someone@example.com");
    run.field("#login.password", "a long password");
    assert_eq!(run.click("#login.submit"), Action::None);
    let actions = run.settle();
    assert_eq!(
        actions,
        [Action::Session(Some(Account {
            session: S,
            email: "someone@example.com".into()
        }))]
    );
    assert_eq!(run.front.screen, Screen::Characters);
    assert!(run.front.password.is_empty(), "the password is not kept");
    // The card says who the one shown is, whether it is bound, the stage it stands at,
    // where it was and for how long, and what it holds.
    for says in [
        "Aldric",
        "Soldier, Action",
        "Unbound",
        "Last seen in the Arena.",
        "Played 1 h 6 min",
        "In hand: Sword and Shield.",
    ] {
        assert!(run.reads(says), "{says:?} not in {:?}", run.said());
    }
    assert!(run.says("#roster.character.aldric picked"));
    // The other, by a click on its face, and round the ends by the keys.
    run.click("#roster.character.brena");
    assert!(run.says("Not in the world yet"), "{:?}", run.said());
    run.key(Key::Right);
    assert_eq!(run.front.picked_name(), Some("Aldric"));
    run.key(Key::Left);
    assert_eq!(run.front.picked_name(), Some("Brena"));
    // The second one; Play asks for no zone: the hub knows where it was.
    assert_eq!(run.click("#roster.play"), Action::None);
    let actions = run.settle();
    assert!(
        matches!(&actions[..], [Action::Enter { name, ticket }] if name == "Brena" && ticket.zone == "arena"),
        "{actions:?}"
    );
    assert_eq!(run.front.screen, Screen::Entering);
    assert!(run.says("Entering the Arena..."), "{:?}", run.said());
    let asked = run.hub.asked();
    assert!(matches!(
        &asked[..],
        [
            PlayerRequest::Login { email, password },
            PlayerRequest::Characters { session: S },
            PlayerRequest::Content { session: S },
            PlayerRequest::Enter { session: S, character: 6, zone },
        ] if email == "someone@example.com" && password == "a long password" && zone.is_empty()
    ));
}

/// The roster's stage line counts the journey from the pack, never from a literal.
#[test]
fn the_roster_reads_the_stage_from_the_journey() {
    let mut c = character(5, "Aldric", Some("town"));
    let pack = pack();
    let stages = pack.stages.len();
    assert!(stages >= 2, "the fixture has a journey");
    c.journey.passed = vec![pack.stages[0].trial.clone()];
    let mut run = Run::logged_in(vec![c], vec![]);
    let name = gm_words::find("stage", &pack.stages[1].key, "name").unwrap_or(&pack.stages[1].name);
    let line = format!("Stage 2 of {stages}: {name}");
    assert!(run.says(&line), "{line:?} not in {:?}", run.said());
    run.tidy();
    // Every stage is on the panel, in the pack's order.
    for stage in &pack.stages {
        let name = gm_words::find("stage", &stage.key, "name").unwrap_or(&stage.name);
        assert!(run.says(name), "{name:?} not in {:?}", run.said());
    }
}

#[test]
fn what_the_form_can_tell_is_said_before_the_hub_is_asked() {
    let mut run = Run::new(None, vec![]);
    run.frame(&UiInput::default());
    // The button that leads on is lit as the screen opens, and so is the line about
    // lost passwords, on both tabs.
    assert!(run.on("login.submit"));
    let lost = w(W::UiLoginNoRecovery);
    assert!(run.says(&lost[..20]), "{:?}", run.said());
    run.click("#login.submit");
    assert!(run.says("Type your account name first."));
    run.field("#login.account", "someone@example.com");
    run.field("#login.password", "short");
    run.click("#login.submit");
    assert!(run.says("A password needs at least 8 characters."));
    run.click("#login.tab.new_account");
    assert!(run.says("#login.password_again"), "{:?}", run.said());
    assert!(run.says("#login.tab.new_account picked"));
    assert!(run.says(&lost[..20]), "{:?}", run.said());
    run.field("#login.password", "er and longer");
    run.field("#login.password_again", "something else");
    // A new name is held to the hub's rule; a login's is not (it may be an old one).
    for (more, says) in [
        ("+", "An account name cannot have + in it."),
        (
            &*"x".repeat(33),
            "That account name is too long: 32 characters at most.",
        ),
    ] {
        let typed = std::mem::replace(&mut run.front.email, format!("someone{more}"));
        run.click("#login.submit");
        assert!(run.reads(says), "{says:?} not in {:?}", run.said());
        run.front.email = typed;
    }
    run.front.email = "ab".into();
    run.click("#login.submit");
    assert!(run.says("An account name needs at least 3 characters."));
    run.front.email = "someone".into();
    run.click("#login.submit");
    assert!(run.says("The two passwords are not the same."));
    assert!(run.hub.asked().is_empty(), "nothing was asked of the hub");
    // Escape leaves the new account's tab.
    run.key(Key::Escape);
    assert!(run.says("#login.tab.log_in picked"));
    assert!(run.says("no #login.password_again"));
}

/// A-35: a tab opens its form with the keyboard in it: what is typed next is the name, or the
/// password where the name stands there already.
#[test]
fn a_tab_of_the_login_puts_the_keyboard_into_its_form() {
    let mut run = Run::new(None, vec![]);
    run.frame(&UiInput::default());
    let write = |run: &mut Run, text: &str| {
        run.frame(&UiInput {
            text: text.into(),
            ..UiInput::default()
        });
    };
    run.click("#login.tab.new_account");
    assert_eq!(run.state.focus(), Some("login.account"));
    write(&mut run, "night");
    assert_eq!(run.front.email, "night");
    run.click("#login.tab.log_in");
    assert_eq!(run.state.focus(), Some("login.password"));
    write(&mut run, "a long password");
    assert_eq!(run.front.password, "a long password");
}

#[test]
fn every_refusal_of_the_login_is_said_in_words() {
    let cases: Vec<(Answer, &str)> = vec![
        (
            refused(HubError::Credentials),
            "Wrong account name or password.",
        ),
        (
            refused(HubError::Busy),
            "Too many tries. Wait a minute, then try again.",
        ),
        (
            refused(HubError::Banned {
                until: 1_793_664_000,
                reason: "aim assistance, replay 4711".into(),
            }),
            "This account is banned until 2026-11-03. Reason: aim assistance, replay 4711",
        ),
        (
            refused(HubError::Banned {
                until: u64::MAX / 2,
                reason: "aim assistance".into(),
            }),
            "This account is banned for good. Reason: aim assistance",
        ),
        (
            Err(RpcError::Other("the hub does not answer".into())),
            "The game server does not answer. Check your connection and try again.",
        ),
        (
            Err(RpcError::Version(PLAYER_VERSION + 1)),
            "This copy of the game is out of date. Download the new one to play.",
        ),
        (
            Err(RpcError::Version(PLAYER_VERSION - 1)),
            "The game server had a problem. Try again in a moment.",
        ),
        (
            refused(HubError::Internal),
            "The game server had a problem. Try again in a moment.",
        ),
    ];
    for (answer, says) in cases {
        let mut run = Run::new(None, vec![answer]);
        run.frame(&UiInput::default());
        run.field("#login.account", "someone@example.com");
        run.field("#login.password", "a long password");
        // Enter presses the button that leads on.
        assert_eq!(run.key(Key::Enter), Action::None);
        assert_eq!(run.settle(), []);
        assert_eq!(run.front.screen, Screen::Login);
        assert!(run.reads(says), "{says:?} not in {:?}", run.said());
        assert!(run.front.account.is_none());
        run.tidy();
    }
    // A new account whose name is taken.
    let mut run = Run::new(None, vec![refused(HubError::Taken)]);
    run.frame(&UiInput::default());
    run.click("#login.tab.new_account");
    run.field("#login.account", "someone@example.com");
    run.field("#login.password", "a long password");
    run.field("#login.password_again", "a long password");
    run.click("#login.submit");
    run.settle();
    assert!(run.reads("That account name is taken. Log in instead, or choose another."));
}

#[test]
fn a_zone_that_refuses_and_a_session_that_ended_lead_back() {
    let mut run = Run::logged_in(
        vec![character(5, "Aldric", None)],
        vec![
            refused(HubError::Locked("warden or rite".into())),
            refused(HubError::Unauthorized),
        ],
    );
    run.click("#roster.play");
    run.settle();
    assert_eq!(run.front.screen, Screen::Characters);
    let locked =
        "That place is still locked to this character. It opens after the Warden or the Rite.";
    assert!(run.reads(locked), "{:?}", run.said());
    // The session has run out at the hub meanwhile.
    run.click("#roster.play");
    assert_eq!(run.settle(), [Action::Session(None)]);
    assert_eq!(run.front.screen, Screen::Login);
    assert!(run.says("You were logged out. Log in again."));
    // The zone's connection ending while it is being entered or played.
    let mut run = Run::logged_in(
        vec![character(5, "Aldric", None)],
        vec![
            Ok(PlayerResponse::Ticket(ticket("town", 5))),
            Ok(PlayerResponse::Characters(vec![character(
                5,
                "Aldric",
                Some("town"),
            )])),
        ],
    );
    run.click("#roster.play");
    run.settle();
    assert_eq!(run.front.screen, Screen::Entering);
    let closing = gm_words::w(gm_words::W::SaidKickedStoppedText);
    run.front.back_to_characters(closing);
    run.settle();
    assert_eq!(run.front.screen, Screen::Characters);
    assert!(run.reads(closing), "{:?}", run.said());
    assert!(
        run.says("Last seen in the Town."),
        "the list was asked for again"
    );
}

#[test]
fn an_entry_is_tried_again_while_the_zone_left_is_still_saving() {
    let busy = || refused(HubError::Busy);
    let mut run = Run::logged_in(
        vec![character(5, "Aldric", Some("town"))],
        vec![
            busy(),
            busy(),
            Ok(PlayerResponse::Ticket(ticket("town", 5))),
        ],
    );
    run.click("#roster.play");
    // Refused twice as busy: said, waited out, asked again; nobody has to click.
    let mut actions = Vec::new();
    for _ in 0..200 {
        actions.extend(run.settle());
        if !actions.is_empty() {
            break;
        }
        assert!(run.says("Looking for a way in..."), "{:?}", run.said());
        assert!(!run.on("roster.play"), "no second Play while it waits");
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    assert!(
        matches!(&actions[..], [Action::Enter { .. }]),
        "{actions:?}"
    );
    let enters = run
        .hub
        .asked()
        .iter()
        .filter(|r| matches!(r, PlayerRequest::Enter { .. }))
        .count();
    assert_eq!(enters, 3);

    // A character still listed as in its zone: the list is asked for again by itself.
    let mut away = character(5, "Aldric", Some("town"));
    away.location = LocationSummary::Zone("town".into());
    let mut run = Run::logged_in(
        vec![character(5, "Aldric", None)],
        vec![
            Ok(PlayerResponse::Characters(vec![away])),
            Ok(PlayerResponse::Characters(vec![character(
                5,
                "Aldric",
                Some("arena"),
            )])),
        ],
    );
    run.front.back_to_characters("");
    run.settle();
    assert!(run.says("Last seen in the Town."));
    // (The one that left it here is not told that somebody else plays it.)
    assert!(run.says("Play") && !run.says("Play here instead"));
    std::thread::sleep(std::time::Duration::from_millis(20));
    run.settle();
    assert!(run.says("Last seen in the Arena."), "{:?}", run.said());

    // Play pressed before the list has come, while the zone just left is still saving: that
    // is what is said.
    let mut away = character(5, "Aldric", Some("arena"));
    away.location = LocationSummary::Zone("arena".into());
    run.hub.slow.set(true);
    run.front.back_to_characters("");
    run.frame(&UiInput::default());
    run.click("#roster.play");
    run.hub.answer(Ok(PlayerResponse::Characters(vec![away])));
    run.frame(&UiInput::default());
    run.frame(&UiInput::default());
    run.hub.answer(refused(HubError::Busy));
    run.frame(&UiInput::default());
    run.frame(&UiInput::default());
    assert!(
        run.says("Your character is still leaving its last place..."),
        "{:?}",
        run.said()
    );
}

/// CLIENT.md 4.2: a character that another window or device plays. The list says so, the
/// button plays it here instead, and what is said is true at every moment.
#[test]
fn a_character_played_in_another_window_is_taken_over_and_never_said_to_be_leaving() {
    let elsewhere = "It is played in another window now. Close it there, or play here instead.";
    let mut away = character(5, "Aldric", Some("town"));
    away.location = LocationSummary::Zone("town".into());
    let mut run = Run::logged_in(
        vec![away],
        vec![
            Ok(PlayerResponse::Ok),
            refused(HubError::Busy),
            Ok(PlayerResponse::Ticket(ticket("town", 5))),
        ],
    );
    run.settle();
    assert!(
        run.reads("In the game now, in another window."),
        "{:?}",
        run.said()
    );
    assert!(
        run.reads(elsewhere) && run.says("Play here instead"),
        "{:?}",
        run.said()
    );
    assert!(!run.says("Last seen in the Town."));
    // One press: the other is sent away, and the entry asked for until the zone let go.
    run.click("#roster.play");
    let mut actions = Vec::new();
    for _ in 0..200 {
        actions.extend(run.settle());
        if !actions.is_empty() {
            break;
        }
        assert!(!run.reads("still leaving"), "{:?}", run.said());
        assert!(
            run.says("The other window is letting go..."),
            "{:?}",
            run.said()
        );
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    assert!(
        matches!(&actions[..], [Action::Enter { .. }]),
        "{actions:?}"
    );
    let asked = run.hub.asked();
    let after: Vec<&PlayerRequest> = asked.iter().rev().take(3).collect();
    assert!(
        matches!(
            after[..],
            [
                PlayerRequest::Enter { character: 5, .. },
                PlayerRequest::Enter { .. },
                PlayerRequest::PlayHere {
                    character: 5,
                    session: S
                }
            ]
        ),
        "{after:?}"
    );

    // The list was older than the other window: Play is refused three times (three seconds,
    // the time a window that was just closed needs), and then the truth is told.
    let busy = || refused(HubError::Busy);
    let mut run = Run::logged_in(
        vec![character(5, "Aldric", Some("town"))],
        vec![busy(), busy(), busy()],
    );
    run.settle();
    assert!(!run.reads(elsewhere));
    run.click("#roster.play");
    for _ in 0..200 {
        run.settle();
        if run.on("roster.play") {
            break;
        }
        assert!(run.says("Looking for a way in..."), "{:?}", run.said());
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    assert!(
        run.reads(elsewhere) && run.says("Play here instead"),
        "{:?}",
        run.said()
    );

    // The window it was taken from: put out with the reason, and it says who has it now.
    let taken = gm_words::w(gm_words::W::SaidKickedTakenText);
    let mut away = character(5, "Aldric", Some("town"));
    away.location = LocationSummary::Zone("town".into());
    let mut run = Run::logged_in(
        vec![character(5, "Aldric", Some("town"))],
        vec![Ok(PlayerResponse::Characters(vec![away]))],
    );
    run.settle();
    run.front.back_to_characters(taken);
    run.settle();
    assert!(
        run.reads(taken) && run.says("Play here instead"),
        "{:?}",
        run.said()
    );
}

#[test]
fn the_list_asked_for_again_behind_the_screen_gets_in_nobodys_way() {
    let mut away = character(5, "Aldric", Some("town"));
    away.location = LocationSummary::Zone("town".into());
    let list = |first: &CharacterSummary| {
        Ok(PlayerResponse::Characters(vec![
            first.clone(),
            character(6, "Brena", None),
        ]))
    };
    let mut run = Run::new(
        None,
        vec![session(), list(&character(5, "Aldric", None)), content()],
    );
    run.log_in();
    run.key(Key::Right);
    assert_eq!(run.front.picked_name(), Some("Brena"));
    // Back from a zone, on a slow line: the list is on its way again.
    run.hub.slow.set(true);
    run.front.back_to_characters("");
    run.frame(&UiInput::default());
    assert!(run.front.wait.is_some(), "the list was asked for");
    // Play is there to be clicked meanwhile, and the click is not lost: the entry is
    // asked for as soon as the list has come.
    assert_eq!(run.click("#roster.play"), Action::None);
    run.frame(&UiInput::default());
    assert!(run.says("Looking for a way in..."), "{:?}", run.said());
    assert!(!run.on("roster.play"), "one entry at a time");
    run.hub.answer(list(&away));
    run.frame(&UiInput::default());
    run.frame(&UiInput::default());
    assert!(
        matches!(
            run.hub.asked().last(),
            Some(PlayerRequest::Enter { character: 6, .. })
        ),
        "{:?}",
        run.hub.asked().last()
    );
    // The one that was picked is still the one picked.
    assert_eq!(run.front.picked_name(), Some("Brena"));
    run.hub
        .answer(Ok(PlayerResponse::Ticket(ticket("town", 6))));
    let actions = run.settle();
    assert!(matches!(&actions[..], [Action::Enter { name, .. }] if name == "Brena"));

    // A list that comes while a new character is being made leaves that screen up.
    run.front.back_to_characters("");
    run.frame(&UiInput::default());
    run.click("#roster.new_character");
    assert_eq!(run.front.screen, Screen::Create(CreateStep::Body));
    run.hub.answer(list(&away));
    run.frame(&UiInput::default());
    assert_eq!(run.front.screen, Screen::Create(CreateStep::Body));
    run.click("#create.back");
    assert_eq!(run.front.screen, Screen::Characters);

    // Logging out while the list is on its way (it is asked for again in a moment:
    // Aldric was still away): its answer is nobody's any more.
    for _ in 0..500 {
        run.frame(&UiInput::default());
        if run.front.wait.is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    assert!(run.front.wait.is_some(), "the list was asked for again");
    assert_eq!(run.click("#roster.log_out"), Action::Session(None));
    // (The list is the oldest request waiting, then the logout.)
    run.hub.answer(list(&away));
    run.hub.answer(Ok(PlayerResponse::Ok));
    run.frame(&UiInput::default());
    assert_eq!(run.front.screen, Screen::Login);
    assert!(run.front.characters.is_empty());
}

/// Tab until the keyboard is on `widget`.
fn tab_to(run: &mut Run, widget: &str) {
    for _ in 0..24 {
        if run.state.focus() == Some(widget) {
            return;
        }
        run.frame(&UiInput {
            keys: vec![Key::Tab],
            ..Default::default()
        });
    }
    panic!(
        "the keyboard never reached {widget}: it is on {:?}",
        run.state.focus()
    );
}

#[test]
fn enter_presses_the_button_that_has_the_keyboard() {
    let mut run = Run::logged_in(
        vec![character(5, "Aldric", None)],
        vec![Ok(PlayerResponse::Ok)],
    );
    // On the first step of creation with the keyboard on Back: Enter goes back, and
    // not on to the next step.
    run.click("#roster.new_character");
    tab_to(&mut run, "create.back");
    assert_eq!(run.key(Key::Enter), Action::None);
    assert_eq!(run.front.screen, Screen::Characters);
    // On the characters' screen with the keyboard on Log out: Enter logs out, and
    // nobody enters a zone.
    run.frame(&UiInput::default());
    tab_to(&mut run, "roster.log_out");
    assert_eq!(run.key(Key::Enter), Action::Session(None));
    assert_eq!(run.front.screen, Screen::Login);
    let asked = run.hub.asked();
    assert!(
        !asked.iter().any(|r| matches!(
            r,
            PlayerRequest::Enter { .. } | PlayerRequest::CreateCharacter { .. }
        )),
        "{asked:?}"
    );
    assert!(matches!(asked.last(), Some(PlayerRequest::Logout { .. })));
}

#[test]
fn a_session_that_ended_takes_what_was_queued_under_it_along() {
    let mut run = Run::logged_in(vec![character(5, "Aldric", None)], vec![]);
    // The list is on its way again; Play is clicked meanwhile; and the list's answer
    // is that the session has ended.
    run.hub.slow.set(true);
    run.front.back_to_characters("");
    run.frame(&UiInput::default());
    assert_eq!(run.click("#roster.play"), Action::None);
    run.hub.answer(refused(HubError::Unauthorized));
    assert_eq!(run.frame(&UiInput::default()), Action::Session(None));
    assert_eq!(run.front.screen, Screen::Login);
    // The entry that was queued is not made under a session that is no more, and
    // nothing brings the characters' screen back without an account.
    for _ in 0..5 {
        run.frame(&UiInput::default());
        std::thread::sleep(std::time::Duration::from_millis(3));
    }
    assert_eq!(run.front.screen, Screen::Login);
    assert!(
        !run.hub
            .asked()
            .iter()
            .any(|r| matches!(r, PlayerRequest::Enter { .. })),
        "{:?}",
        run.hub.asked()
    );
    assert!(run.says("You were logged out. Log in again."));
    // A new login is not thrown out by what the old session left behind.
    run.hub.slow.set(false);
    run.hub
        .then(session())
        .then(Ok(PlayerResponse::Characters(vec![character(
            5, "Aldric", None,
        )])));
    run.field("#login.password", "a long password");
    run.click("#login.submit");
    run.settle();
    for _ in 0..5 {
        run.frame(&UiInput::default());
        std::thread::sleep(std::time::Duration::from_millis(3));
    }
    assert_eq!(run.front.screen, Screen::Characters);
    assert!(run.front.account.is_some());
}

#[test]
fn an_account_has_room_for_ten_and_a_password_can_be_shown() {
    let ten: Vec<CharacterSummary> = (0..10)
        .map(|i| character(i, &format!("Name{i}"), None))
        .collect();
    let mut run = Run::new(
        None,
        vec![session(), Ok(PlayerResponse::Characters(ten)), content()],
    );
    run.frame(&UiInput::default());
    run.field("#login.account", "someone@example.com");
    // A password is whatever the keyboard gives; shown only when asked.
    run.field("#login.password", "pa\u{df}w\u{f6}rt \u{20ac}1");
    assert!(!run.says("w\u{f6}rt"));
    run.click("#login.show_password");
    assert!(run.says("Password: pa\u{df}w\u{f6}rt"), "{:?}", run.said());
    run.click("#login.show_password");
    run.click("#login.submit");
    run.settle();
    assert_eq!(run.front.screen, Screen::Characters);
    assert!(matches!(
        &run.hub.asked()[0],
        PlayerRequest::Login { password, .. } if password == "pa\u{df}w\u{f6}rt \u{20ac}1"
    ));
    // Ten is the most: the button is off, and says why.
    assert!(run.says("#roster.new_character off"));
    assert!(run.says("An account holds ten characters."));
    assert!(run.on("roster.play"));
    run.tidy();
}

#[test]
fn the_command_line_is_the_screens_with_nobody_clicking() {
    let auto = Auto {
        email: "bot@example.com".into(),
        password: "a long password".into(),
        register: true,
        character: "Aldric".into(),
        preset: Some("blade".into()),
        zone: "arena".into(),
    };
    // The account exists, the character does not.
    let mut run = Run::new(
        Some(auto.clone()),
        vec![
            refused(HubError::Taken),
            session(),
            Ok(PlayerResponse::Characters(Vec::new())),
            Ok(PlayerResponse::Character(character(9, "Aldric", None))),
            Ok(PlayerResponse::Ticket(ticket("arena", 9))),
        ],
    );
    let actions = run.settle();
    assert!(
        matches!(&actions[..], [Action::Session(Some(_)), Action::Enter { name, .. }] if name == "Aldric"),
        "{actions:?}"
    );
    let asked = run.hub.asked();
    assert!(matches!(
        &asked[..],
        [
            PlayerRequest::Register { .. },
            PlayerRequest::Login { .. },
            PlayerRequest::Characters { .. },
            PlayerRequest::CreateCharacter { build: BuildChoice::Preset(preset), .. },
            PlayerRequest::Enter { zone, .. },
        ] if zone == "arena" && preset == "blade"
    ));
    // A refusal ends it, in words.
    let mut run = Run::new(
        Some(Auto {
            register: false,
            ..auto.clone()
        }),
        vec![refused(HubError::Credentials)],
    );
    assert_eq!(
        run.settle(),
        [Action::Failed("Wrong account name or password.".into())]
    );
    // Somebody cancels while the zone is being entered: from there they choose, and
    // the program goes on.
    let mut run = Run::new(
        Some(auto.clone()),
        vec![
            session(),
            Ok(PlayerResponse::Characters(vec![character(
                5, "Aldric", None,
            )])),
            Ok(PlayerResponse::Ticket(ticket("arena", 5))),
            Ok(PlayerResponse::Characters(vec![character(
                5, "Aldric", None,
            )])),
            content(),
        ],
    );
    let actions = run.settle();
    assert!(matches!(
        &actions[..],
        [Action::Session(Some(_)), Action::Enter { .. }]
    ));
    assert_eq!(run.front.screen, Screen::Entering);
    run.frame(&UiInput::default());
    assert_eq!(run.click("#front.cancel"), Action::CancelEntering);
    assert_eq!(run.settle(), []);
    assert!(!run.front.on_autopilot());
    assert_eq!(run.front.screen, Screen::Characters);
    assert!(run.on("roster.play"), "{:?}", run.said());
    // No character named: the autopilot stops at the list.
    let mut run = Run::new(
        Some(Auto {
            character: String::new(),
            register: false,
            ..auto
        }),
        vec![
            session(),
            Ok(PlayerResponse::Characters(vec![character(
                5, "Aldric", None,
            )])),
            content(),
        ],
    );
    let actions = run.settle();
    assert!(matches!(&actions[..], [Action::Session(Some(_))]));
    assert_eq!(run.front.screen, Screen::Characters);
    assert!(!run.front.on_autopilot());
    assert!(run.says("Aldric"));
}
