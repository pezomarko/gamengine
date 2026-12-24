use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use gm_core::matrix::{Aspects, Element};
use gm_core::sim::test_content;
use gm_core::tick::TickRate;
use gm_hub_proto::protocol::{LocationSummary, SessionToken, TokenPayload};

use super::*;
use crate::ui::tests::Recorder;
use crate::ui::{UiInput, UiState};

/// A hub that answers what the test told it to, and remembers what it was asked.
#[derive(Clone, Default)]
struct Script {
    answers: Rc<RefCell<VecDeque<Answer>>>,
    asked: Rc<RefCell<Vec<PlayerRequest>>>,
    /// While set, what is asked is not answered: the answers wait in `held` for the
    /// test to give them, as a hub's do on a slow line.
    slow: Rc<std::cell::Cell<bool>>,
    held: Rc<RefCell<VecDeque<crate::hub::Filler<Answer>>>>,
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

fn character(id: i64, name: &str, zone: Option<&str>) -> CharacterSummary {
    let pack = test_content::pack(TickRate::COMBAT);
    CharacterSummary {
        id,
        name: name.into(),
        build: pack.builds[1].build.clone(),
        location: LocationSummary::Offline,
        last_zone: zone.map(str::to_string),
        play_seconds: 4000,
        model: None,
        worn: Default::default(),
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
        }
    }

    fn frame(&mut self, input: &UiInput) -> Action {
        let mut canvas = Recorder::new(self.size.0, self.size.1);
        let mut ui = Ui::begin(
            &mut canvas,
            &mut self.state,
            input,
            self.front.screen.name(),
            PANEL_UNITS,
        );
        let actions = self.front.frame(&mut ui);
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

    /// The screen as it stands is whole (see `ui::tests::tidy`).
    fn tidy(&mut self) {
        if self.front.wait.is_none() {
            self.frame(&UiInput::default());
        }
        // The selector lies across the whole frame (CLIENT.md 4.2).
        let whole = matches!(self.front.screen, Screen::Characters | Screen::NewCharacter);
        crate::ui::tests::tidy_in(&self.drawn, &self.state, PANEL_UNITS, whole);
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

    fn click(&mut self, text: &str) -> Action {
        let at = self
            .state
            .find(text)
            .unwrap_or_else(|| panic!("nothing on the screen says {text:?}: {:?}", self.said()))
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

    fn field(&mut self, label: &str, text: &str) {
        let a = self.click(label);
        assert_eq!(a, Action::None);
        self.frame(&UiInput {
            text: text.into(),
            ..Default::default()
        });
    }

    fn said(&self) -> Vec<String> {
        self.state.seen.iter().map(|s| s.text.clone()).collect()
    }

    fn says(&self, text: &str) -> bool {
        self.state.shows(text)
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
    let pack = test_content::pack(TickRate::COMBAT);
    let mut blurbs = vec![String::new(); pack.builds.len()];
    blurbs[0] = "A wall of plate behind a shield.".into();
    blurbs[2] = "Ice from a distance.".into();
    Ok(PlayerResponse::Content { pack, blurbs })
}

#[test]
fn a_person_logs_in_picks_a_character_and_gets_a_ticket() {
    let mut run = Run::new(
        None,
        vec![
            session(),
            Ok(PlayerResponse::Characters(vec![
                character(5, "Aldric", Some("arena")),
                character(6, "Brena", None),
            ])),
            content(),
            Ok(PlayerResponse::Ticket(ticket("arena", 6))),
        ],
    );
    run.frame(&UiInput::default());
    assert_eq!(run.front.screen, Screen::Login);
    run.field("Account name", "someone@example.com");
    run.field("password", "a long password");
    assert_eq!(run.click("Log in"), Action::None);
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
    // The selector says who the one shown is, what, where and for how long; the
    // arrows go to the next.
    assert!(run.says("Aldric"), "{:?}", run.said());
    assert!(run.says("in arena  |  played 1 h 6 m"));
    assert!(run.says("1 of 2"));
    // (What an arrow changed is on the screen a frame later.)
    run.click(">");
    run.frame(&UiInput::default());
    assert!(run.says("Brena"), "{:?}", run.said());
    assert!(run.says("not yet in the world"));
    assert!(run.says("2 of 2"));
    // Round the end and back, by the keys too.
    run.click(">");
    run.frame(&UiInput::default());
    assert!(run.says("Aldric"));
    run.frame(&UiInput {
        keys: vec![Key::Left],
        ..Default::default()
    });
    run.frame(&UiInput::default());
    assert!(run.says("Brena"), "{:?}", run.said());
    // The second one; Play asks for no zone: the hub knows where it was.
    assert_eq!(run.click("Play"), Action::None);
    let actions = run.settle();
    assert!(
        matches!(&actions[..], [Action::Enter { name, ticket }] if name == "Brena" && ticket.zone == "arena"),
        "{actions:?}"
    );
    assert_eq!(run.front.screen, Screen::Entering);
    assert!(run.says("entering arena"));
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

#[test]
fn what_the_form_can_tell_is_said_before_the_hub_is_asked() {
    let mut run = Run::new(None, vec![]);
    run.frame(&UiInput::default());
    run.click("Log in");
    assert!(run.says("Type your account name first."));
    run.field("Account name", "someone@example.com");
    run.field("password", "short");
    run.click("Log in");
    assert!(run.says("a password is 8 characters or more"));
    run.click("New account");
    assert!(run.says("password again"), "{:?}", run.said());
    run.field("password", "er and longer");
    run.field("password again", "something else");
    // A new name is held to the hub's rule; a login's is not (it may be an old one).
    for (more, says) in [
        ("+", "An account name cannot have + in it."),
        (
            &*"x".repeat(33),
            "That account name is too long: 32 characters at most.",
        ),
    ] {
        let typed = std::mem::replace(&mut run.front.email, format!("someone{more}"));
        run.click("Create account");
        assert!(run.says(says), "{says:?} not in {:?}", run.said());
        run.front.email = typed;
    }
    run.front.email = "ab".into();
    run.click("Create account");
    assert!(run.says("An account name needs at least 3 characters."));
    run.front.email = "someone".into();
    run.click("Create account");
    assert!(run.says("the two passwords differ"));
    assert!(run.hub.asked().is_empty(), "nothing was sent");
    run.click("Back");
    assert!(!run.says("password again"));
}

#[test]
fn every_refusal_of_the_login_is_said_in_words() {
    let cases: Vec<(Answer, &str)> = vec![
        (
            refused(HubError::Credentials),
            "Wrong account name or password.",
        ),
        (refused(HubError::Busy), "too many attempts; wait a minute"),
        (
            refused(HubError::Banned {
                until: 1_793_664_000,
                reason: "aim assistance, replay 4711".into(),
            }),
            "this account is banned until 2026-11-03: aim assistance, replay 4711",
        ),
        (
            Err(RpcError::Other("the hub does not answer".into())),
            "the hub does not answer",
        ),
        (
            refused(HubError::Internal),
            "the hub had a problem; try again",
        ),
    ];
    for (answer, says) in cases {
        let mut run = Run::new(None, vec![answer]);
        run.frame(&UiInput::default());
        run.field("Account name", "someone@example.com");
        run.field("password", "a long password");
        run.click("Log in");
        assert_eq!(run.settle(), []);
        assert_eq!(run.front.screen, Screen::Login);
        assert!(run.says(says), "{says:?} not in {:?}", run.said());
        assert!(run.front.account.is_none());
    }
    // A new account whose email is taken.
    let mut run = Run::new(None, vec![refused(HubError::Taken)]);
    run.frame(&UiInput::default());
    run.click("New account");
    run.field("Account name", "someone@example.com");
    run.field("password", "a long password");
    run.field("password again", "a long password");
    run.click("Create account");
    run.settle();
    assert!(run.says("That account name is taken. Log in instead, or choose another."));
    assert_eq!(
        super::words::WRONG,
        gm_words::w(gm_words::W::UiLoginErrorWrong)
    );
    assert_eq!(
        super::words::TAKEN,
        gm_words::w(gm_words::W::UiLoginErrorTaken)
    );
    // A ban with no end in sight.
    assert_eq!(day(u64::MAX / 2), "for good");
    assert_eq!(day(0), "until 1970-01-01");
    assert_eq!(day(951_782_400), "until 2000-02-29");
}

#[test]
fn an_account_without_characters_makes_one() {
    let mut run = Run::new(
        None,
        vec![
            session(),
            Ok(PlayerResponse::Characters(Vec::new())),
            content(),
            refused(HubError::Taken),
            Ok(PlayerResponse::Character(character(9, "Aldric", None))),
        ],
    );
    run.frame(&UiInput::default());
    run.field("Account name", "someone@example.com");
    run.field("password", "a long password");
    run.click("Log in");
    run.settle();
    assert_eq!(run.front.screen, Screen::NewCharacter);
    // The bodies with the content's words (BODIES.md 3.5), and no way back to an
    // empty list.
    assert!(run.says("brute"), "{:?}", run.said());
    assert!(run.says("Brute  |  colossus  |  melee  |  no aspect  |  action mode"));
    assert!(
        run.says("A big man in his thirties. Takes and gives blows. Slow, and no head for magic.")
    );
    assert!(run.says("Charge  body skill"));
    assert!(run.says("Fists  weapon"));
    assert!(
        run.state
            .find("Back")
            .is_none_or(|s| s.kind != ui::SeenKind::Button)
    );
    run.click("Next");
    assert!(run.says("a name is two letters or more"));
    run.field("name", "Zone");
    run.click("Next");
    assert!(run.says("that name is the game's own"));
    // The name is taken out again, by hand: End, then four times Backspace.
    run.click("name");
    run.frame(&UiInput {
        keys: vec![Key::End],
        ..Default::default()
    });
    for _ in 0..4 {
        run.frame(&UiInput {
            keys: vec![Key::Backspace],
            ..Default::default()
        });
    }
    run.click("elder");
    assert!(run.says(
        "A small old woman. Wards, healing, long statuses on others. Slow to move, weak to hit."
    ));
    assert!(run.says("Purify  body skill"));
    run.field("name", "Aldric");
    run.click("Next");
    // The points and the elements on the Elder's draft (BODIES.md 6.7): at the
    // floors with the thirty in hand, no spells to buy, a point placed on STR, an
    // element taken off the wheel.
    assert_eq!(run.front.screen, Screen::NewBuild);
    assert!(
        run.says("Elder  |  caster  |  body skill: Purify"),
        "{:?}",
        run.said()
    );
    assert!(run.says("floor 9   ward"), "{:?}", run.said());
    assert!(
        run.says("attributes   30 of 30 points to place"),
        "{:?}",
        run.said()
    );
    assert!(!run.says("Haste  8"), "{:?}", run.said());
    assert!(
        run.says("Empty-handed: Force blow, Kick and Parry"),
        "{:?}",
        run.said()
    );
    run.click("+");
    assert!(
        run.says("attributes   29 of 30 points to place"),
        "{:?}",
        run.said()
    );
    assert!(run.says("Fire: off"), "{:?}", run.said());
    run.click("Fire: off");
    assert!(run.says("Fire: on"), "{:?}", run.said());
    run.click("Water: off");
    assert!(run.says("Water: on"), "{:?}", run.said());
    assert!(run.says("Fire + Water"), "{:?}", run.said());
    // A third is refused: the box takes no click.
    run.click("Air: off");
    assert!(run.says("Air: off"), "{:?}", run.said());
    // Every point is placed here or never (MATRIX.md 20): Create is off until then.
    assert!(
        run.says("Create (off: place every point first)"),
        "{:?}",
        run.said()
    );
    run.click("Suggested spread");
    assert!(
        run.says("attributes   0 of 30 points to place"),
        "{:?}",
        run.said()
    );
    run.click("Create");
    run.settle();
    assert_eq!(run.front.screen, Screen::NewBuild);
    assert!(run.says("that name is taken"));
    run.click("Create");
    run.settle();
    assert_eq!(run.front.screen, Screen::Characters);
    assert_eq!(run.front.picked_name(), Some("Aldric"));
    let asked = run.hub.asked();
    let pack = test_content::pack(TickRate::COMBAT);
    assert!(matches!(
        asked.last(),
        Some(PlayerRequest::CreateCharacter { session: S, name, build: BuildChoice::Body(c) })
            if name == "Aldric" && c.body == "elder" && c.mode == Mode::Action
                && c.attributes.spent(Attributes::new(3, 3, 4, 6, 9)) == 30
                && c.aspects == Aspects::two(Element::Fire, Element::Water)
                && c.actives.is_empty()
    ));
    let _ = pack;
}

#[test]
fn a_zone_that_refuses_and_a_session_that_ended_lead_back() {
    let mut run = Run::new(
        None,
        vec![
            session(),
            Ok(PlayerResponse::Characters(vec![character(
                5, "Aldric", None,
            )])),
            content(),
            refused(HubError::Locked("the trial warden_leader".into())),
            refused(HubError::Unauthorized),
        ],
    );
    run.frame(&UiInput::default());
    run.field("Account name", "someone@example.com");
    run.field("password", "a long password");
    run.click("Log in");
    run.settle();
    run.click("Play");
    run.settle();
    assert_eq!(run.front.screen, Screen::Characters);
    assert!(
        run.says("that zone asks for the trial warden_leader"),
        "{:?}",
        run.said()
    );
    // The session has run out at the hub meanwhile.
    run.click("Play");
    assert_eq!(run.settle(), [Action::Session(None)]);
    assert_eq!(run.front.screen, Screen::Login);
    assert!(run.says("the session ended; log in again"));
    // The zone's connection ending while it is being entered or played.
    let mut run = Run::new(
        None,
        vec![
            session(),
            Ok(PlayerResponse::Characters(vec![character(
                5, "Aldric", None,
            )])),
            content(),
            Ok(PlayerResponse::Ticket(ticket("town", 5))),
            Ok(PlayerResponse::Characters(vec![character(
                5,
                "Aldric",
                Some("town"),
            )])),
        ],
    );
    run.frame(&UiInput::default());
    run.field("Account name", "someone@example.com");
    run.field("password", "a long password");
    run.click("Log in");
    run.settle();
    run.click("Play");
    run.settle();
    assert_eq!(run.front.screen, Screen::Entering);
    run.front.back_to_characters("kicked: zone stopped");
    run.settle();
    assert_eq!(run.front.screen, Screen::Characters);
    assert!(run.says("kicked: zone stopped"));
    assert!(run.says("in town"), "the list was asked for again");
}

#[test]
fn an_entry_is_tried_again_while_the_zone_left_is_still_saving() {
    let busy = || refused(HubError::Busy);
    let mut run = Run::new(
        None,
        vec![
            session(),
            Ok(PlayerResponse::Characters(vec![character(
                5,
                "Aldric",
                Some("town"),
            )])),
            content(),
            busy(),
            busy(),
            Ok(PlayerResponse::Ticket(ticket("town", 5))),
        ],
    );
    run.frame(&UiInput::default());
    run.field("Account name", "someone@example.com");
    run.field("password", "a long password");
    run.click("Log in");
    run.settle();
    run.click("Play");
    // Refused twice as busy: said, waited out, asked again; nobody has to click.
    let mut actions = Vec::new();
    for _ in 0..200 {
        actions.extend(run.settle());
        if !actions.is_empty() {
            break;
        }
        assert!(
            run.says("the zone it left is still putting the character away"),
            "{:?}",
            run.said()
        );
        assert!(
            run.state.find("Play").is_none(),
            "no second Play while it waits"
        );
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
    let mut run = Run::new(
        None,
        vec![
            session(),
            Ok(PlayerResponse::Characters(vec![character(
                5, "Aldric", None,
            )])),
            content(),
            Ok(PlayerResponse::Characters(vec![away])),
            Ok(PlayerResponse::Characters(vec![character(
                5,
                "Aldric",
                Some("arena"),
            )])),
        ],
    );
    run.frame(&UiInput::default());
    run.field("Account name", "someone@example.com");
    run.field("password", "a long password");
    run.click("Log in");
    run.settle();
    run.front.back_to_characters("");
    run.settle();
    assert!(run.says("in town"));
    std::thread::sleep(std::time::Duration::from_millis(20));
    run.settle();
    assert!(run.says("in arena"), "{:?}", run.said());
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
    run.frame(&UiInput::default());
    run.field("Account name", "someone@example.com");
    run.field("password", "a long password");
    run.click("Log in");
    run.settle();
    run.click(">");
    run.frame(&UiInput::default());
    assert!(run.says("Brena"), "{:?}", run.said());
    // Back from a zone, on a slow line: the list is on its way again.
    run.hub.slow.set(true);
    run.front.back_to_characters("");
    run.frame(&UiInput::default());
    assert!(run.front.wait.is_some(), "the list was asked for");
    // Play is there to be clicked meanwhile, and the click is not lost: the entry is
    // asked for as soon as the list has come.
    assert_eq!(run.click("Play"), Action::None);
    run.frame(&UiInput::default());
    assert!(run.says("asking the hub for a way in"), "{:?}", run.said());
    assert!(run.state.find("Play").is_none(), "one entry at a time");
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
    // The row that was picked is still the one picked.
    assert_eq!(run.front.picked_name(), Some("Brena"));
    run.hub
        .answer(Ok(PlayerResponse::Ticket(ticket("town", 6))));
    let actions = run.settle();
    assert!(matches!(&actions[..], [Action::Enter { name, .. }] if name == "Brena"));

    // A list that comes while a new character is being named leaves that screen up.
    run.front.back_to_characters("");
    run.frame(&UiInput::default());
    run.click("New character");
    assert_eq!(run.front.screen, Screen::NewCharacter);
    run.hub.answer(list(&away));
    run.frame(&UiInput::default());
    assert_eq!(run.front.screen, Screen::NewCharacter);
    run.click("Back");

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
    assert_eq!(run.click("Log out"), Action::Session(None));
    // (The list is the oldest request waiting, then the logout.)
    run.hub.answer(list(&away));
    run.hub.answer(Ok(PlayerResponse::Ok));
    run.frame(&UiInput::default());
    assert_eq!(run.front.screen, Screen::Login);
    assert!(run.front.characters.is_empty());
}

/// Tab until the keyboard is on `widget`.
fn tab_to(run: &mut Run, widget: &str) {
    for _ in 0..12 {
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

fn enter() -> UiInput {
    UiInput {
        keys: vec![Key::Enter],
        ..Default::default()
    }
}

#[test]
fn enter_presses_the_button_that_has_the_keyboard() {
    let mut run = Run::new(
        None,
        vec![
            session(),
            Ok(PlayerResponse::Characters(vec![character(
                5, "Aldric", None,
            )])),
            content(),
            Ok(PlayerResponse::Ok),
        ],
    );
    run.frame(&UiInput::default());
    run.field("Account name", "someone@example.com");
    run.field("password", "a long password");
    run.click("Log in");
    run.settle();
    // On the new character's screen with the keyboard on Back: Enter goes back, and
    // makes no character.
    run.click("New character");
    run.field("name", "Brena");
    tab_to(&mut run, "create.leave");
    assert_eq!(run.frame(&enter()), Action::None);
    assert_eq!(run.front.screen, Screen::Characters);
    // On the characters' screen with the keyboard on Log out: Enter logs out, and
    // nobody enters a zone.
    run.frame(&UiInput::default());
    tab_to(&mut run, "roster.log_out");
    assert_eq!(run.frame(&enter()), Action::Session(None));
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
fn the_archetypes_are_asked_for_again_and_an_empty_account_can_log_out() {
    // The content is lost on its way once (the hub does not answer), then comes.
    let mut run = Run::new(
        None,
        vec![
            session(),
            Ok(PlayerResponse::Characters(Vec::new())),
            Err(RpcError::Other("the hub does not answer".into())),
            content(),
            Ok(PlayerResponse::Ok),
        ],
    );
    run.frame(&UiInput::default());
    run.field("Account name", "someone@example.com");
    run.field("password", "a long password");
    run.click("Log in");
    run.settle();
    assert_eq!(run.front.screen, Screen::NewCharacter);
    assert!(run.says("the hub does not answer"), "{:?}", run.said());
    for _ in 0..500 {
        run.frame(&UiInput::default());
        if run.says("brute") {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    assert!(
        run.says("Brute  |  colossus  |  melee  |  no aspect  |  action mode"),
        "{:?}",
        run.said()
    );
    // Nothing of ours is cut short on this screen, the longest refusal of a name
    // that the field lets through included.
    run.field("name", "Aldric!");
    run.click("Next");
    assert!(
        run.says("a name is made of letters, digits, spaces, hyphens and apostrophes"),
        "{:?}",
        run.said()
    );
    assert!(run.state.clipped.is_empty(), "{:?}", run.state.clipped);
    // No character, so nowhere to go back to: but out.
    assert!(run.state.find("Back").is_none());
    assert_eq!(run.click("Log out"), Action::Session(None));
    assert_eq!(run.front.screen, Screen::Login);
}

#[test]
fn a_session_that_ended_takes_what_was_queued_under_it_along() {
    let mut away = character(5, "Aldric", Some("town"));
    away.location = LocationSummary::Zone("town".into());
    let mut run = Run::new(
        None,
        vec![
            session(),
            Ok(PlayerResponse::Characters(vec![character(
                5, "Aldric", None,
            )])),
            content(),
        ],
    );
    run.frame(&UiInput::default());
    run.field("Account name", "someone@example.com");
    run.field("password", "a long password");
    run.click("Log in");
    run.settle();
    // The list is on its way again; Play is clicked meanwhile; and the list's answer
    // is that the session has ended.
    run.hub.slow.set(true);
    run.front.back_to_characters("");
    run.frame(&UiInput::default());
    assert_eq!(run.click("Play"), Action::None);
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
    assert!(run.says("the session ended; log in again"));
    // A new login is not thrown out by what the old session left behind.
    run.hub.slow.set(false);
    run.hub
        .then(session())
        .then(Ok(PlayerResponse::Characters(vec![character(
            5, "Aldric", None,
        )])));
    run.field("password", "a long password");
    run.click("Log in");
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
    run.field("Account name", "someone@example.com");
    // A password is whatever the keyboard gives; shown only when asked.
    run.field("password", "pa\u{df}w\u{f6}rt \u{20ac}1");
    assert!(!run.says("w\u{f6}rt"));
    run.click("show the password");
    assert!(run.says("password: pa\u{df}w\u{f6}rt"), "{:?}", run.said());
    run.click("show the password");
    run.click("Log in");
    run.settle();
    assert_eq!(run.front.screen, Screen::Characters);
    assert!(matches!(
        &run.hub.asked()[0],
        PlayerRequest::Login { password, .. } if password == "pa\u{df}w\u{f6}rt \u{20ac}1"
    ));
    assert!(run.state.find("New character").is_none(), "ten is the most");
    assert!(run.state.find("Play").is_some());
}

#[test]
fn every_screen_is_whole_at_every_size() {
    // The longest of everything: names of 24 wide letters, an address as long as a
    // field takes, a blurb of 160 characters, a refusal of two lines.
    let wide = "W".repeat(24);
    let long_blurb = "word ".repeat(32).trim_end().to_string();
    assert_eq!(long_blurb.len(), 159);
    for size in crate::ui::tests::SIZES {
        let ten: Vec<CharacterSummary> = (0..10)
            .map(|i| {
                character(
                    i,
                    &format!("{wide}{i}")[1..],
                    Some("a-zone-with-a-long-name"),
                )
            })
            .collect();
        let pack = test_content::pack(TickRate::COMBAT);
        let blurbs = vec![long_blurb.clone(); pack.builds.len()];
        let mut run = Run::new(
            None,
            vec![
                refused(HubError::Banned {
                    until: 1_793_664_000,
                    reason: "a reason as long as a moderator cares to make it, and longer".into(),
                }),
                session(),
                Ok(PlayerResponse::Characters(ten)),
                Ok(PlayerResponse::Content { pack, blurbs }),
                Ok(PlayerResponse::Ticket(ticket("a-zone-with-a-long-name", 3))),
            ],
        );
        run.size = size;
        run.frame(&UiInput::default());
        run.tidy();
        run.click("New account");
        run.tidy();
        run.click("Create account");
        run.tidy();
        run.click("Back");
        run.field("Account name", &format!("{}@example.com", "m".repeat(60)));
        run.field("password", "a long password");
        run.click("show the password");
        run.click("Log in");
        run.settle();
        assert!(run.says("this account is banned"), "{:?}", run.said());
        run.tidy();
        run.click("Log in");
        run.settle();
        assert_eq!(run.front.screen, Screen::Characters);
        run.tidy();
        // The new character's screen, with the list at its fullest; then the
        // new build's, whole at every size too.
        run.front.screen = Screen::NewCharacter;
        run.frame(&UiInput::default());
        run.click("Next");
        assert!(run.says("a name is two letters or more"));
        run.field("name", &wide);
        run.tidy();
        run.click("Next");
        assert_eq!(run.front.screen, Screen::NewBuild, "{:?}", run.said());
        run.tidy();
        run.click("Back");
        assert_eq!(run.front.screen, Screen::NewCharacter);
        run.front.screen = Screen::Characters;
        run.frame(&UiInput::default());
        run.click("Play");
        run.settle();
        assert_eq!(run.front.screen, Screen::Entering);
        run.tidy();
    }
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
            PlayerRequest::CreateCharacter { .. },
            PlayerRequest::Enter { zone, .. },
        ] if zone == "arena"
    ));
    // A refusal ends it, in the hub's words.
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
    assert_eq!(run.click("Cancel"), Action::CancelEntering);
    assert_eq!(run.settle(), []);
    assert!(!run.front.on_autopilot());
    assert_eq!(run.front.screen, Screen::Characters);
    assert!(run.state.find("Play").is_some(), "{:?}", run.said());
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
