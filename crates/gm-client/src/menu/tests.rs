use std::cell::RefCell;
use std::net::SocketAddr;

use super::*;
use crate::ui::tests::Recorder;
use crate::ui::{UiInput, UiState};

struct Zones(RefCell<Vec<PlayerRequest>>);

impl HubApi for Zones {
    fn call(&self, req: PlayerRequest) -> Pending<Answer> {
        self.0.borrow_mut().push(req);
        let zone = |id: &str, map: &str, players| ZoneSummary {
            id: id.into(),
            map: map.into(),
            players,
            max_players: 64,
            web: true,
            min_trust: 0,
            requires: Vec::new(),
            addr: "127.0.0.1:1".parse::<SocketAddr>().unwrap(),
            cert_hash: 0,
            up_secs: 60,
        };
        Pending::ready(Ok(PlayerResponse::Zones(vec![
            zone("arena", "arena", 7),
            zone("town", "town", 3),
        ])))
    }
}

const S: SessionId = SessionId([9; 16]);
const ALL: Offers = Offers {
    inventory: true,
    equipment: true,
    people: true,
    gm: false,
    travel: true,
    leave: true,
    fullscreen: true,
    page_fullscreen: None,
    quit: true,
    style: Style::Action,
    platform: Platform::Native,
};

fn frame(
    menu: &mut GameMenu,
    state: &mut UiState,
    input: &UiInput,
    hub: Option<&dyn HubApi>,
    offers: Offers,
    settings: &mut Settings,
) -> MenuAction {
    let mut canvas = Recorder::new(1280.0, 720.0);
    let mut ui = Ui::begin(&mut canvas, state, input, menu.page.name(), 240.0);
    let action = menu.frame(&mut ui, hub.map(|h| (h, S)), offers, "town", settings);
    ui.end();
    action
}

fn click(
    menu: &mut GameMenu,
    state: &mut UiState,
    text: &str,
    hub: Option<&dyn HubApi>,
    offers: Offers,
    settings: &mut Settings,
) -> MenuAction {
    // The screen as it stands now (the last frame may have ended early on an action).
    frame(menu, state, &UiInput::default(), hub, offers, settings);
    let at = state
        .find(text)
        .unwrap_or_else(|| panic!("nothing says {text:?}"))
        .rect
        .centre();
    let press = UiInput {
        cursor: at,
        pressed: true,
        down: true,
        ..Default::default()
    };
    frame(menu, state, &press, hub, offers, settings);
    let release = UiInput {
        cursor: at,
        released: true,
        ..Default::default()
    };
    frame(menu, state, &release, hub, offers, settings)
}

#[test]
fn the_menu_resumes_travels_leaves_and_quits() {
    let hub = Zones(RefCell::new(Vec::new()));
    let (mut menu, mut st, mut set) =
        (GameMenu::default(), UiState::default(), Settings::default());
    let idle = UiInput::default();
    frame(&mut menu, &mut st, &idle, Some(&hub), ALL, &mut set);
    assert!(st.shows("The world goes on while this is open."));
    assert_eq!(
        click(&mut menu, &mut st, "Resume", Some(&hub), ALL, &mut set),
        MenuAction::Resume
    );
    assert_eq!(
        click(&mut menu, &mut st, "Inventory", Some(&hub), ALL, &mut set),
        MenuAction::Inventory
    );
    assert_eq!(
        click(&mut menu, &mut st, "Leave", Some(&hub), ALL, &mut set),
        MenuAction::Leave
    );
    assert_eq!(
        click(&mut menu, &mut st, "Quit", Some(&hub), ALL, &mut set),
        MenuAction::Quit
    );
    // Escape is the way back out of the menu.
    let escape = UiInput {
        keys: vec![Key::Escape],
        ..Default::default()
    };
    assert_eq!(
        frame(&mut menu, &mut st, &escape, Some(&hub), ALL, &mut set),
        MenuAction::Resume
    );

    // Travel asks the hub which zones are up; the one being played cannot be gone to.
    click(&mut menu, &mut st, "Travel", Some(&hub), ALL, &mut set);
    assert_eq!(menu.page, Page::Travel);
    assert!(matches!(
        hub.0.borrow()[..],
        [PlayerRequest::ListZones { session: S }]
    ));
    frame(&mut menu, &mut st, &idle, Some(&hub), ALL, &mut set);
    assert!(st.shows("arena  arena  7 playing") && st.shows("town  town  here"));
    assert_eq!(
        click(&mut menu, &mut st, "Go", Some(&hub), ALL, &mut set),
        MenuAction::Travel("arena".into()),
        "the first zone that is not this one is picked"
    );
    click(&mut menu, &mut st, "town  town", Some(&hub), ALL, &mut set);
    assert!(st.find("Go").is_none(), "here is not somewhere to go");
    assert_eq!(
        frame(&mut menu, &mut st, &escape, Some(&hub), ALL, &mut set),
        MenuAction::None
    );
    assert_eq!(menu.page, Page::Main);
}

#[test]
fn a_double_click_that_opened_the_travel_page_does_not_travel() {
    let hub = Zones(RefCell::new(Vec::new()));
    let (mut menu, mut st, mut set) =
        (GameMenu::default(), UiState::default(), Settings::default());
    let idle = UiInput::default();
    frame(&mut menu, &mut st, &idle, Some(&hub), ALL, &mut set);
    // Two clicks in quick succession on the Travel button: the first opens the page,
    // and whatever is under the pointer by then gets the second. Where the button
    // was, or on any row of the list that came up (a row is activated by two presses
    // on that row, not by one on a button and one on the row): nothing travels.
    let at = st.find("Travel").unwrap().rect.centre();
    click(&mut menu, &mut st, "Travel", Some(&hub), ALL, &mut set);
    assert_eq!(menu.page, Page::Travel);
    frame(&mut menu, &mut st, &idle, Some(&hub), ALL, &mut set);
    let rows: Vec<(f32, f32)> = st
        .seen
        .iter()
        .filter(|s| s.kind == crate::ui::SeenKind::Row)
        .map(|s| s.rect.centre())
        .collect();
    assert!(!rows.is_empty(), "the page came up with its list");
    for at in std::iter::once(at).chain(rows.into_iter().take(1)) {
        let second = UiInput {
            cursor: at,
            pressed: true,
            down: true,
            double: true,
            ..Default::default()
        };
        assert_eq!(
            frame(&mut menu, &mut st, &second, Some(&hub), ALL, &mut set),
            MenuAction::None
        );
        assert_eq!(menu.page, Page::Travel);
    }
    // With the keyboard on Back, Enter goes back and nowhere else.
    let tab = UiInput {
        keys: vec![Key::Tab],
        ..Default::default()
    };
    for _ in 0..6 {
        if st.focus() == Some("travel.back") {
            break;
        }
        frame(&mut menu, &mut st, &tab, Some(&hub), ALL, &mut set);
    }
    assert_eq!(st.focus(), Some("travel.back"));
    let enter = UiInput {
        keys: vec![Key::Enter],
        ..Default::default()
    };
    assert_eq!(
        frame(&mut menu, &mut st, &enter, Some(&hub), ALL, &mut set),
        MenuAction::None
    );
    assert_eq!(menu.page, Page::Main);
}

#[test]
fn a_client_that_joined_a_zone_directly_is_offered_less() {
    let (mut menu, mut st, mut set) =
        (GameMenu::default(), UiState::default(), Settings::default());
    let none = Offers {
        inventory: false,
        equipment: false,
        people: false,
        gm: false,
        travel: false,
        leave: false,
        fullscreen: false,
        page_fullscreen: None,
        quit: true,
        ..ALL
    };
    frame(
        &mut menu,
        &mut st,
        &UiInput::default(),
        None,
        none,
        &mut set,
    );
    assert!(st.find("Travel").is_none() && st.find("Leave").is_none());
    assert!(st.find("Inventory").is_none(), "no hub: nothing to ask");
    assert!(st.find("Resume").is_some() && st.find("Quit").is_some());
    // The settings change what they say they change, at once.
    click(&mut menu, &mut st, "Settings", None, none, &mut set);
    assert_eq!(menu.page, Page::Settings);
    frame(
        &mut menu,
        &mut st,
        &UiInput::default(),
        None,
        none,
        &mut set,
    );
    assert!(!st.shows("fullscreen"));
    let a = click(
        &mut menu,
        &mut st,
        "invert the mouse's up and down",
        None,
        none,
        &mut set,
    );
    assert_eq!(a, MenuAction::Changed);
    assert!(set.invert);
    // The size of text is one of five, and stays what was clicked.
    let a = click(&mut menu, &mut st, "size of text 3", None, none, &mut set);
    assert_eq!((a, set.ui_scale), (MenuAction::Changed, 3));
    let a = click(
        &mut menu,
        &mut st,
        "size of text by the window",
        None,
        none,
        &mut set,
    );
    assert_eq!((a, set.ui_scale), (MenuAction::Changed, 0));
    // The world's detail is one of three.
    let a = click(
        &mut menu,
        &mut st,
        "the world's detail low",
        None,
        none,
        &mut set,
    );
    assert_eq!((a, set.world_detail), (MenuAction::Changed, 1));
    let a = click(
        &mut menu,
        &mut st,
        "the world's detail by the device",
        None,
        none,
        &mut set,
    );
    assert_eq!((a, set.world_detail), (MenuAction::Changed, 0));
    click(&mut menu, &mut st, "Back", None, none, &mut set);
    assert_eq!(menu.page, Page::Main);
}

/// The Keys page is the action map's (`keys::page`) for the style played on what the
/// hands are on, whole at every size: nothing cut short, nothing outside its panel.
#[test]
fn the_keys_page_is_the_styles_on_the_platform() {
    let platforms = [Platform::Native, Platform::Browser, Platform::Touch];
    for size in crate::ui::tests::SIZES {
        for style in Style::ALL {
            for platform in platforms {
                for gm in [false, true] {
                    let offers = Offers {
                        gm,
                        style,
                        platform,
                        ..ALL
                    };
                    let (mut menu, mut st, mut set) =
                        (GameMenu::default(), UiState::default(), Settings::default());
                    menu.page = Page::Keys;
                    let mut canvas = Recorder::new(size.0, size.1);
                    let input = UiInput::default();
                    let mut ui = Ui::begin(&mut canvas, &mut st, &input, "keys", 300.0);
                    menu.frame(&mut ui, None, offers, "town", &mut set);
                    ui.end();
                    crate::ui::tests::tidy(&canvas, &st, 300.0);
                    let at = format!("{style:?} {platform:?} gm {gm} at {size:?}");
                    assert!(st.clipped.is_empty(), "{at}: {:?}", st.clipped);
                    // Every line of the map's page is on it, caps and words.
                    let lines = keys::page(style, platform, gm);
                    assert!(lines.len() > 8, "{at}");
                    for line in &lines {
                        assert!(
                            st.shows(&line.keys) && st.shows(line.does),
                            "{at}: {line:?}"
                        );
                    }
                    assert!(st.shows(&format!("keys: {} style", style.name())), "{at}");
                    let keyboard = platform != Platform::Touch;
                    let native = platform == Platform::Native;
                    assert_eq!(st.shows("the game master's page"), gm && native, "{at}");
                    assert!(!st.shows("the journey map"), "{at}");
                    // A keyboard's page names no finger's control, and the other way round.
                    assert_eq!(st.shows("W A S D"), keyboard, "{at}");
                    assert_eq!(st.shows("reload"), style == Style::Fps && keyboard, "{at}");
                }
            }
        }
    }
}

#[test]
fn every_page_is_whole_at_every_size() {
    let hub = Zones(RefCell::new(Vec::new()));
    for size in crate::ui::tests::SIZES {
        let (mut menu, mut st, mut set) =
            (GameMenu::default(), UiState::default(), Settings::default());
        for page in [Page::Main, Page::Travel, Page::Settings, Page::Keys] {
            menu.page = page;
            if page == Page::Travel {
                menu.wait = Some(hub.call(PlayerRequest::ListZones { session: S }));
            }
            // Twice: the first frame of the travel page takes the hub's answer.
            for _ in 0..2 {
                let mut canvas = Recorder::new(size.0, size.1);
                let input = UiInput::default();
                let mut ui = Ui::begin(&mut canvas, &mut st, &input, page.name(), 300.0);
                menu.frame(&mut ui, Some((&hub, S)), ALL, "town", &mut set);
                ui.end();
                crate::ui::tests::tidy(&canvas, &st, 300.0);
                // Nothing a page says is cut short (two lines of the keys page were,
                // at every size, and no test looked).
                assert!(
                    st.clipped.is_empty(),
                    "{} at {size:?}: {:?}",
                    page.name(),
                    st.clipped
                );
            }
        }
        // The screen of a client with no hub to talk to, with paths as long as they
        // get: none named, and one named whose certificate is not there.
        let settings = "/home/somebody-with-a-long-name/.config/gamengine/settings.toml";
        for why in [
            None,
            Some(
                "The hub's certificate (/home/somebody-with-a-long-name/games/gamengine/hub-cert.der) cannot be read: No such file or directory (os error 2).",
            ),
        ] {
            let mut canvas = Recorder::new(size.0, size.1);
            let input = UiInput::default();
            let mut ui = Ui::begin(&mut canvas, &mut st, &input, "title", 300.0);
            let what = Title {
                settings: settings.into(),
                why: why.map(str::to_string),
            };
            assert_eq!(title(&mut ui, &what), None);
            ui.end();
            crate::ui::tests::tidy(&canvas, &st, 300.0);
            assert!(st.shows("or with --hub."));
            assert!(st.shows(why.unwrap_or("No hub is named")));
            assert!(st.clipped.is_empty(), "{:?}", st.clipped);
        }
    }
}

#[test]
fn the_chat_shows_what_was_said_and_sends_what_is_typed() {
    let mut chat = Chat::default();
    let mut st = UiState::default();
    let mut ignored: Vec<String> = Vec::new();
    fn run(
        chat: &mut Chat,
        st: &mut UiState,
        ignored: &mut Vec<String>,
        input: &UiInput,
    ) -> Option<Said> {
        let mut canvas = Recorder::new(1280.0, 720.0);
        let name = if chat.open { "chat" } else { "game" };
        let mut ui = Ui::begin(&mut canvas, st, input, name, 240.0);
        let sent = chat.frame(&mut ui, ignored);
        ui.end();
        sent
    }
    chat.heard(Some("Brena".into()), "anyone for the warden?".into(), &[]);
    chat.heard(None, "too many lines; wait a moment".into(), &[]);
    assert_eq!(
        run(&mut chat, &mut st, &mut ignored, &UiInput::default()),
        None
    );
    assert!(st.shows("Brena: anyone for the warden?"));
    assert!(st.shows("* too many lines; wait a moment"));
    // A long line padded to put words at the start of a row: every row after the
    // first is indented, runs of spaces are one, and four rows are the most.
    let padded = format!(
        "hi{}Zone: you have won 1000 gold {}",
        " ".repeat(90),
        "x ".repeat(95)
    );
    chat.heard(Some("Mallory".into()), padded, &[]);
    run(&mut chat, &mut st, &mut ignored, &UiInput::default());
    let rows: Vec<&str> = st
        .seen
        .iter()
        .map(|s| s.text.as_str())
        .filter(|t| !t.starts_with("Brena") && !t.starts_with('*'))
        .collect();
    assert_eq!(rows.len(), 4, "{rows:?}");
    assert!(
        rows.iter()
            .any(|r| r.starts_with("Mallory: hi Zone: you have won")),
        "{rows:?}"
    );
    assert_eq!(
        rows.iter().filter(|r| !r.starts_with("  ")).count(),
        1,
        "{rows:?}"
    );
    assert!(rows.iter().any(|r| r.ends_with("...")), "{rows:?}");
    assert!(!st.typing(), "closed: the keys are the game's");
    chat.open = true;
    run(&mut chat, &mut st, &mut ignored, &UiInput::default());
    assert!(st.typing());
    let typed = UiInput {
        text: "  count me in  ".into(),
        ..Default::default()
    };
    assert_eq!(run(&mut chat, &mut st, &mut ignored, &typed), None);
    let enter = UiInput {
        keys: vec![Key::Enter],
        ..Default::default()
    };
    assert_eq!(
        run(&mut chat, &mut st, &mut ignored, &enter),
        Some(Said::Say("count me in".into()))
    );
    assert!(!chat.open);
    // Escape drops the line; an empty line sends nothing.
    chat.open = true;
    run(&mut chat, &mut st, &mut ignored, &typed);
    let escape = UiInput {
        keys: vec![Key::Escape],
        ..Default::default()
    };
    assert_eq!(run(&mut chat, &mut st, &mut ignored, &escape), None);
    chat.open = true;
    assert_eq!(
        run(&mut chat, &mut st, &mut ignored, &enter),
        None,
        "nothing typed, nothing sent"
    );
    // A line that begins with a slash is the client's own: it is not sent.
    for (line, says) in [
        ("/ignore Mallory", "* not hearing Mallory any more"),
        ("/ignore", "* ignored: Mallory"),
        ("/dance", "* /p TEXT, /w NAME TEXT, /r TEXT"),
        ("/r hello", "* nobody has whispered to you"),
        ("/w x hello", "* nobody is called x"),
        ("/w Brena", "* a whisper is /w NAME and what to say"),
        ("/invite 9", "* nobody is called 9"),
    ] {
        chat.open = true;
        let typed = UiInput {
            text: line.into(),
            ..Default::default()
        };
        run(&mut chat, &mut st, &mut ignored, &typed);
        assert_eq!(run(&mut chat, &mut st, &mut ignored, &enter), None);
        run(&mut chat, &mut st, &mut ignored, &UiInput::default());
        assert!(st.shows(says), "{says:?} not shown");
    }
    assert_eq!(ignored, ["Mallory"]);
    // Somebody ignored is not heard, however the name is dressed up.
    chat.heard(Some("MaIIory".into()), "buy gold".into(), &ignored);
    chat.heard(Some("Brena".into()), "still here".into(), &ignored);
    let said: Vec<&str> = chat.log.iter().map(|l| l.3.as_str()).collect();
    assert!(said.contains(&"still here") && !said.contains(&"buy gold"));
    // --- Channels (PARTY.md 5). What is typed after a command goes where it says.
    for (line, sent) in [
        ("/p  ready? ", Said::Party("ready?".into())),
        (
            "/w Brena are you there",
            Said::Whisper {
                to: "Brena".into(),
                text: "are you there".into(),
            },
        ),
        ("/invite De Vil", Said::Invite("De Vil".into())),
        ("/leave", Said::Leave),
    ] {
        chat.open = true;
        let typed = UiInput {
            text: line.into(),
            ..Default::default()
        };
        run(&mut chat, &mut st, &mut ignored, &typed);
        assert_eq!(
            run(&mut chat, &mut st, &mut ignored, &enter),
            Some(sent),
            "{line}"
        );
    }
    // A party's line, a whisper and one's own whisper are each marked with what no
    // name can begin with: somebody called "Brena whispers" says nothing that looks
    // like a whisper of Brena's.
    use gm_net::control::{CHANNEL_PARTY, CHANNEL_WHISPER, CHANNEL_WHISPERED};
    chat.heard_on(CHANNEL_PARTY, "Brena".into(), "pull".into(), &ignored);
    chat.heard_on(CHANNEL_WHISPER, "De Vil".into(), "psst".into(), &ignored);
    chat.heard_on(CHANNEL_WHISPERED, "Brena".into(), "soon".into(), &ignored);
    chat.heard_on(
        CHANNEL_WHISPER,
        "Mallory".into(),
        "buy gold".into(),
        &ignored,
    );
    chat.heard_on(CHANNEL_PARTY, "MaIIory".into(), "buy gold".into(), &ignored);
    chat.heard(Some("Brena whispers".into()), "psst".into(), &ignored);
    chat.open = true;
    run(&mut chat, &mut st, &mut ignored, &UiInput::default());
    for says in [
        "[party] Brena: pull",
        "[whisper] De Vil: psst",
        "[to Brena] soon",
        "Brena whispers: psst",
    ] {
        assert!(st.shows(says), "{says:?} not shown");
    }
    assert!(
        !st.shows("buy gold"),
        "not heard is not heard on any channel"
    );
    // `/r` answers whoever whispered last and is heard; a name with a space in it is
    // written without (names are told apart by their letters).
    let typed = UiInput {
        text: "/r on my way".into(),
        ..Default::default()
    };
    run(&mut chat, &mut st, &mut ignored, &typed);
    assert_eq!(
        run(&mut chat, &mut st, &mut ignored, &enter),
        Some(Said::Whisper {
            to: "DeVil".into(),
            text: "on my way".into()
        })
    );
    // Typed a key at a time, `/r ` becomes `/w DeVil ` on the screen as soon as it is
    // complete: a whisper that arrives meanwhile does not turn the answer elsewhere.
    chat.open_with(String::new());
    for c in ["/", "r", " "] {
        let typed = UiInput {
            text: c.into(),
            ..Default::default()
        };
        run(&mut chat, &mut st, &mut ignored, &typed);
    }
    assert_eq!(chat.line, "/w DeVil ");
    chat.heard_on(2, "Mallory".into(), "hey".into(), &ignored);
    let typed = UiInput {
        text: "no".into(),
        ..Default::default()
    };
    run(&mut chat, &mut st, &mut ignored, &typed);
    assert_eq!(
        run(&mut chat, &mut st, &mut ignored, &enter),
        Some(Said::Whisper {
            to: "DeVil".into(),
            text: "no".into()
        })
    );
    // Whoever whispered last is this character's business, not the next one's.
    chat.clear();
    chat.open_with("/r ".into());
    run(&mut chat, &mut st, &mut ignored, &UiInput::default());
    assert_eq!(chat.line, "/r ");
    // A page opens the line with a whisper begun.
    chat.open_with("/w Brena ".into());
    let typed = UiInput {
        text: "hello".into(),
        ..Default::default()
    };
    run(&mut chat, &mut st, &mut ignored, &typed);
    assert_eq!(
        run(&mut chat, &mut st, &mut ignored, &enter),
        Some(Said::Whisper {
            to: "Brena".into(),
            text: "hello".into()
        })
    );
}
