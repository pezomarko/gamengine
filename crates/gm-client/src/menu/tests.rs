use std::cell::RefCell;
use std::net::SocketAddr;

use super::*;
use crate::ui::tests::{Recorder, SIZES, tidy};
use crate::ui::{SeenKind, UiInput, UiState};
use gm_core::sim::test_content;
use gm_core::tick::TickRate;
use gm_hub_proto::protocol::{CharacterSummary, LocationSummary};

/// A hub with a town, a dungeon and an arena that asks for the Warden or the Rite, and
/// one character who has passed what `passed` says.
struct Hubs {
    asked: RefCell<Vec<PlayerRequest>>,
    passed: Vec<String>,
    arena_asks: Vec<String>,
}

fn hub(passed: &[&str]) -> Hubs {
    Hubs {
        asked: RefCell::new(Vec::new()),
        passed: passed.iter().map(|p| p.to_string()).collect(),
        arena_asks: vec!["warden".into(), "rite".into()],
    }
}

impl HubApi for Hubs {
    fn call(&self, req: PlayerRequest) -> Pending<Answer> {
        let zone = |id: &str, players, requires: &[String]| ZoneSummary {
            id: id.into(),
            map: id.into(),
            players,
            max_players: 64,
            web: true,
            min_trust: 0,
            requires: requires.to_vec(),
            addr: "127.0.0.1:1".parse::<SocketAddr>().unwrap(),
            cert_hash: 0,
            up_secs: 60,
        };
        let answer = match &req {
            PlayerRequest::ListZones { .. } => PlayerResponse::Zones(vec![
                zone("arena", 7, &self.arena_asks),
                zone("dungeon", 0, &[]),
                zone("town", 3, &[]),
            ]),
            _ => PlayerResponse::Characters(vec![CharacterSummary {
                id: 5,
                name: "Aldric".into(),
                build: test_content::pack(TickRate::COMBAT).builds[1].build.clone(),
                location: LocationSummary::Zone("town".into()),
                last_zone: Some("town".into()),
                play_seconds: 60,
                model: None,
                worn: Default::default(),
                journey: gm_net::control::Journey {
                    passed: self.passed.clone(),
                    bound: self.passed.iter().any(|p| p == "rite"),
                },
            }]),
        };
        self.asked.borrow_mut().push(req);
        Pending::ready(Ok(answer))
    }
}

/// The journey's stages as the pack carries them: key, trial and where it is played.
fn stages() -> Vec<StageDef> {
    [
        ("arrival", "town"),
        ("yard", "town"),
        ("gate", "dungeon"),
        ("hall", "dungeon"),
        ("antechamber", "dungeon"),
        ("warden", "dungeon"),
        ("rite", "dungeon"),
    ]
    .into_iter()
    .map(|(key, zone)| StageDef {
        key: key.into(),
        trial: key.into(),
        zone: zone.into(),
        ..StageDef::default()
    })
    .collect()
}

const S: SessionId = SessionId([9; 16]);
const ALL: Offers = Offers {
    character: true,
    people: true,
    gm: false,
    travel: true,
    leave: true,
    title: false,
    fullscreen: true,
    page_fullscreen: None,
    quit: true,
    style: keys::Style::Action,
    platform: Platform::Native,
    dash: false,
    restyle: None,
    pad: None,
};

/// A menu on a frame of its own, and what its last frame put on the record.
struct Bench {
    menu: GameMenu,
    st: UiState,
    set: Settings,
    offers: Offers,
    here: &'static str,
    size: (f32, f32),
    /// The breadth the frame's scale is chosen for: the widest page's here, the app's
    /// own (340 dots) in the test of a small frame.
    need: f32,
    /// The text size somebody chose, `Settings::ui_scale`.
    chosen: u8,
    stages: Vec<StageDef>,
    /// The last frame's canvas, for `tidy`.
    drawn: Option<Recorder>,
    /// Under fingers (`Ui::touch`).
    touch: bool,
}

impl Bench {
    fn new() -> Bench {
        Bench {
            menu: GameMenu::default(),
            st: UiState::default(),
            set: Settings::default(),
            offers: ALL,
            here: "town",
            size: (1280.0, 720.0),
            need: 620.0,
            chosen: 0,
            stages: stages(),
            drawn: None,
            touch: false,
        }
    }

    fn frame(&mut self, input: &UiInput, hub: Option<&dyn HubApi>) -> MenuAction {
        let mut canvas = Recorder::with_bundle(self.size.0, self.size.1);
        let name = self.menu.page.name();
        let (st, need) = (&mut self.st, self.need);
        let mut ui = Ui::begin_at(&mut canvas, st, input, name, need, self.chosen);
        ui.touch = self.touch;
        let place = Place {
            here: self.here,
            character: Some(5),
            stages: &self.stages,
        };
        let action = self.menu.frame(
            &mut ui,
            hub.map(|h| (h, S)),
            self.offers,
            place,
            &mut self.set,
        );
        ui.end();
        self.drawn = Some(canvas);
        action
    }

    fn idle(&mut self, hub: Option<&dyn HubApi>) -> MenuAction {
        self.frame(&UiInput::default(), hub)
    }

    fn key(&mut self, key: Key, hub: Option<&dyn HubApi>) -> MenuAction {
        let input = UiInput {
            keys: vec![key],
            ..Default::default()
        };
        self.frame(&input, hub)
    }

    /// A press and a release on the widget of `id`.
    fn click(&mut self, id: &str, hub: Option<&dyn HubApi>) -> MenuAction {
        // The screen as it stands now (the last frame may have ended early on an action).
        self.idle(hub);
        let at = self
            .st
            .find_id(id)
            .unwrap_or_else(|| panic!("no #{id}: {}", self.st.dump()))
            .rect
            .centre();
        let press = UiInput {
            cursor: at,
            pressed: true,
            down: true,
            ..Default::default()
        };
        self.frame(&press, hub);
        let release = UiInput {
            cursor: at,
            released: true,
            ..Default::default()
        };
        self.frame(&release, hub)
    }

    /// No two texts of the page overlap (a long line and the next column).
    fn apart(&self, at: &str) {
        let label = |s: &&crate::ui::Seen| s.kind == SeenKind::Label && !s.text.is_empty();
        let texts: Vec<_> = self.st.seen.iter().filter(label).collect();
        for (i, a) in texts.iter().enumerate() {
            for other in &texts[i + 1..] {
                let (p, q) = (a.rect, other.rect);
                let apart =
                    p.x + p.w <= q.x || q.x + q.w <= p.x || p.y + p.h <= q.y || q.y + q.h <= p.y;
                // (A cap's letter lies on its cap: the same rectangle.)
                assert!(apart || p == q, "{at}: {:?} over {:?}", a.text, other.text);
            }
        }
    }

    fn has(&self, id: &str) -> bool {
        self.st.find_id(id).is_some()
    }

    /// Everything the last frame drew is where it may be, in words the table knows
    /// (`tidy`: inside its window or card, no two things to press overlapping, every text
    /// readable on its ground), the window or the card is no larger than 620 by 352 dots,
    /// and nothing is cut short.
    fn tidy(&self, what: &str) {
        let canvas = self.drawn.as_ref().expect("a frame");
        tidy(canvas, &self.st, self.need);
        let scale = crate::ui::scale_for(self.size, self.need, 0);
        let window = canvas.grounds.first().expect("a window or a card");
        assert!(
            window.w <= 620.0 * scale + 0.5 && window.h <= 352.0 * scale + 0.5,
            "{what}: {} by {} dots",
            window.w / scale,
            window.h / scale
        );
        assert!(self.st.clipped.is_empty(), "{what}: {:?}", self.st.clipped);
    }
}

#[test]
fn the_menu_goes_back_opens_leaves_and_quits() {
    let hub = hub(&[]);
    let mut b = Bench::new();
    b.idle(Some(&hub));
    assert!(b.st.shows("The world goes on while this is open."));
    assert!(b.st.shows("Town"), "the bar says where this is");
    assert_eq!(b.click("menu.back", Some(&hub)), MenuAction::Resume);
    // A row does what its key does in the game, and shows that key.
    for (id, action, cap) in [
        ("menu.character", keys::Action::OpenCharacter, "C"),
        ("menu.inventory", keys::Action::OpenBag, "I"),
        ("menu.journey", keys::Action::OpenJourney, "J"),
        ("menu.people", keys::Action::OpenPeople, "P"),
    ] {
        assert_eq!(b.click(id, Some(&hub)), MenuAction::Open(action), "{id}");
        let row = b.st.find_id(id).unwrap().rect;
        let caps: Vec<&str> =
            b.st.seen
                .iter()
                .filter(|s| s.style == Style::Small && row.contains(s.rect.centre()))
                .map(|s| s.text.as_str())
                .collect();
        assert_eq!(caps, [cap], "{id}");
    }
    assert_eq!(b.click("menu.leave", Some(&hub)), MenuAction::Leave);
    assert_eq!(b.click("menu.quit", Some(&hub)), MenuAction::Quit);
    // Escape and the window's own button are the way back out of the menu.
    assert_eq!(b.key(Key::Escape, Some(&hub)), MenuAction::Resume);
    assert_eq!(b.click("menu.close", Some(&hub)), MenuAction::Resume);
    // The game master's row is hers.
    assert!(!b.has("menu.game_master"));
    b.offers.gm = true;
    assert_eq!(
        b.click("menu.game_master", Some(&hub)),
        MenuAction::Open(keys::Action::OpenGm)
    );
    // Under fingers the rows show no key.
    b.offers.platform = Platform::Touch;
    b.idle(Some(&hub));
    assert!(!b.st.seen.iter().any(|s| s.text == "C" || s.text == "Esc"));
}

/// A-20: the letters drawn beside the menu's rows work in the menu, each as a click on its
/// row; so does every key any page of it has drawn on a thing.
#[test]
fn every_key_drawn_in_the_menu_does_what_its_row_does() {
    let hub = hub(&[]);
    let mut b = Bench::new();
    b.offers.gm = true;
    b.idle(Some(&hub));
    let rows: Vec<(String, String)> =
        b.st.caps
            .iter()
            .map(|cap| {
                let on = |s: &&crate::ui::Seen| {
                    s.id.is_some() && s.kind == SeenKind::Button && s.rect.meet(cap.rect).is_some()
                };
                let row = b.st.seen.iter().find(on).expect("a row under the cap");
                (
                    row.id.as_ref().unwrap().as_str().to_string(),
                    cap.cap.clone(),
                )
            })
            .collect();
    let caps: Vec<&str> = rows.iter().map(|(_, cap)| cap.as_str()).collect();
    assert_eq!(caps, ["Esc", "C", "I", "J", "P", "G", "F1"]);
    for (id, cap) in &rows {
        let (mut by_hand, mut by_key) = (Bench::new(), Bench::new());
        by_hand.offers.gm = true;
        by_key.offers.gm = true;
        let clicked = by_hand.click(id, Some(&hub));
        by_key.idle(Some(&hub));
        let pressed = by_key.frame(&crate::ui::tests::cap(cap), Some(&hub));
        assert_eq!(pressed, clicked, "{id} by {cap}");
        assert_eq!(by_key.menu.page, by_hand.menu.page, "{id} by {cap}");
        assert!(
            clicked != MenuAction::None || by_hand.menu.page != Page::Main,
            "{id} does something"
        );
    }
}

/// A-19: F1 opens the page of the keys from the game, and closing it is the game again; from
/// the menu it is a page of the menu's.
#[test]
fn the_controls_opened_from_the_game_lead_back_to_it() {
    let mut b = Bench::new();
    b.menu = GameMenu::at_controls();
    b.idle(None);
    assert!(b.st.shows("Control style: Action"));
    assert_eq!(b.key(Key::Escape, None), MenuAction::Resume);
    b.menu = GameMenu::default();
    b.click("menu.keys", None);
    assert_eq!(b.menu.page, Page::Keys);
    assert_eq!(b.key(Key::Escape, None), MenuAction::None);
    assert_eq!(b.menu.page, Page::Main);
}

/// CLIENT.md 3, "Under fingers": on a phone (780 by 360 dots) every page of the menu is whole
/// at the phone's own scale, no words run into others, and what one presses is a finger's:
/// the menu's rows 40 dots high in two columns, everything else 24 at least, which with the
/// 12 dots a finger reaches beside a thing (`touch::REACH_DOTS`) is a finger's width.
#[test]
fn under_fingers_every_page_is_whole_and_a_finger_wide() {
    let hub = hub(&[]);
    let mut b = Bench::new();
    b.size = (1560.0, 720.0);
    b.touch = true;
    b.offers.platform = Platform::Touch;
    b.offers.page_fullscreen = Some(true);
    b.idle(Some(&hub));
    b.tidy("the menu under fingers");
    let row = |b: &Bench, id: &str| b.st.find_id(id).unwrap_or_else(|| panic!("no #{id}")).rect;
    let (back, bag) = (row(&b, "menu.back"), row(&b, "menu.inventory"));
    assert!(back.h >= 80.0 && bag.h >= 80.0, "{back:?} {bag:?}");
    assert!(back.x + back.w < bag.x, "the game's windows at the right");
    assert_eq!(row(&b, "menu.travel").x, bag.x);
    assert_eq!(row(&b, "menu.settings").x, back.x);
    for page in [
        None,
        Some("menu.settings"),
        Some("menu.keys"),
        Some("menu.travel"),
    ] {
        if let Some(id) = page {
            b.click(id, Some(&hub));
            b.idle(Some(&hub));
        }
        let what = format!("{:?} under fingers", b.menu.page);
        b.tidy(&what);
        crate::ui::tests::words_apart(&b.st, &what);
        for s in b.st.seen.iter().filter(|s| s.id.is_some() && !s.off) {
            if matches!(
                s.kind,
                crate::ui::SeenKind::Button | crate::ui::SeenKind::Check
            ) {
                let least = s.rect.w.min(s.rect.h) / 2.0;
                let close =
                    s.id.as_ref()
                        .is_some_and(|i| i.as_str().ends_with(".close"));
                assert!(
                    least >= if close { 22.0 } else { 24.0 },
                    "{what}: {:?} is {least} dots",
                    s.text
                );
            }
        }
        b.menu.page = Page::Main;
    }
}

#[test]
fn a_client_that_joined_a_zone_directly_is_offered_less() {
    let mut b = Bench::new();
    b.offers = Offers {
        character: false,
        people: false,
        travel: false,
        leave: false,
        fullscreen: false,
        ..ALL
    };
    b.idle(None);
    for id in [
        "menu.travel",
        "menu.leave",
        "menu.inventory",
        "menu.character",
    ] {
        assert!(!b.has(id), "{id}: nothing to ask and nobody to ask it of");
    }
    assert!(b.has("menu.back") && b.has("menu.quit") && b.has("menu.settings"));
    // A browser: its tab is closed by the browser, and fullscreen is the page's.
    b.offers.quit = false;
    b.offers.page_fullscreen = Some(false);
    b.idle(None);
    assert!(!b.has("menu.quit"));
    assert_eq!(b.click("menu.fullscreen", None), MenuAction::PageFullscreen);
    b.offers.page_fullscreen = None;
    // A person's offline walk leads back to where it was begun (PLAY-C C-31).
    assert!(!b.has("menu.title"));
    b.offers.title = true;
    b.idle(None);
    assert_eq!(b.click("menu.title", None), MenuAction::PageTitle);
    b.offers.title = false;
    // Travel with a hub offered and none to ask is not offered either.
    b.offers.travel = true;
    b.idle(None);
    assert!(!b.has("menu.travel"));
}

#[test]
fn the_settings_say_their_numbers_in_words_and_change_at_once() {
    let mut b = Bench::new();
    b.offers.fullscreen = false;
    b.click("menu.settings", None);
    assert_eq!(b.menu.page, Page::Settings);
    b.idle(None);
    assert!(!b.has("settings.fullscreen"));
    // The volume is a share of a hundred, never 70.00; it goes by tens to its ends.
    assert_eq!(b.set.volume, 70);
    assert_eq!(b.st.find_id("settings.volume").unwrap().text, "70%");
    assert_eq!(b.click("settings.volume.plus", None), MenuAction::Changed);
    assert_eq!(b.set.volume, 80);
    b.set.volume = 97;
    b.click("settings.volume.plus", None);
    assert_eq!(b.set.volume, 100);
    b.idle(None);
    assert!(b.st.find_id("settings.volume.plus").unwrap().off, "the top");
    b.set.volume = 3;
    b.click("settings.volume.minus", None);
    assert_eq!(b.set.volume, 0);
    // The mouse's speed is 1 to 10, never 0.07: a step is a ninth of the range.
    b.set.sensitivity = SENSITIVITY_RANGE.0;
    b.idle(None);
    assert_eq!(b.st.find_id("settings.mouse").unwrap().text, "1");
    assert!(b.st.find_id("settings.mouse.minus").unwrap().off);
    for speed in 2..=10 {
        assert_eq!(b.click("settings.mouse.plus", None), MenuAction::Changed);
        b.idle(None);
        let said = b.st.find_id("settings.mouse").unwrap().text.clone();
        assert_eq!(said, speed.to_string());
    }
    assert_eq!(b.set.sensitivity, SENSITIVITY_RANGE.1);
    assert_eq!(b.click("settings.invert_mouse", None), MenuAction::Changed);
    assert!(b.set.invert);
    assert_eq!(b.click("settings.no_sound", None), MenuAction::Changed);
    assert!(b.set.mute);
    // The size of everything is the window's or one of three, and stays what was picked.
    for (id, scale) in [
        ("settings.size.large", 3),
        ("settings.size.small", 1),
        ("settings.size.window", 0),
    ] {
        assert_eq!(b.click(id, None), MenuAction::Changed, "{id}");
        assert_eq!(b.set.ui_scale, scale, "{id}");
    }
    // The world's detail is the device's or one of two.
    for (id, detail) in [
        ("settings.detail.low", 1),
        ("settings.detail.high", 2),
        ("settings.detail.device", 0),
    ] {
        assert_eq!(b.click(id, None), MenuAction::Changed, "{id}");
        assert_eq!(b.set.world_detail, detail, "{id}");
    }
    // The window's own button and Escape go back to the menu.
    b.click("settings.close", None);
    assert_eq!(b.menu.page, Page::Main);
    b.click("menu.settings", None);
    b.key(Key::Escape, None);
    assert_eq!(b.menu.page, Page::Main);
}

/// MODES.md 5.7: who plays the Classic style, and nobody else, finds its switch among the
/// settings, off, in its words, the page whole at every size, under a mouse and under
/// fingers; a click turns it on, another off.
#[test]
fn the_classic_style_s_switch_is_the_classic_style_s() {
    const ID: &str = "settings.keep_striking";
    for size in SIZES {
        for touch in [false, true] {
            for style in keys::Style::ALL {
                let mut b = Bench::new();
                (b.size, b.touch) = (size, touch);
                b.menu.page = Page::Settings;
                b.offers.style = style;
                b.idle(None);
                b.tidy(&format!("{style:?} at {size:?}, touch {touch}"));
                let classic = style == keys::Style::Rpg;
                assert_eq!(b.has(ID), classic, "{style:?} at {size:?}, touch {touch}");
                if !classic {
                    continue;
                }
                let row = b.st.find_id(ID).unwrap();
                assert!(!row.picked && row.text.contains(w(W::UiSettingsKeepStriking)));
                assert_eq!(b.click(ID, None), MenuAction::Changed);
                assert!(b.set.keep_striking);
                assert_eq!(b.click(ID, None), MenuAction::Changed);
                assert!(!b.set.keep_striking);
            }
        }
    }
}

/// MODES.md 13.1: the keyboard's own switch stands among the settings in every style under a
/// mouse, off, in its words, the page whole at every size; a finger has none; a click turns
/// it on, another off.
#[test]
fn the_keyboard_alone_has_a_switch_where_there_is_a_keyboard() {
    const ID: &str = "settings.keyboard_only";
    for size in SIZES {
        for touch in [false, true] {
            for style in keys::Style::ALL {
                let mut b = Bench::new();
                (b.size, b.touch) = (size, touch);
                b.menu.page = Page::Settings;
                b.offers.style = style;
                b.idle(None);
                b.tidy(&format!("{style:?} at {size:?}, touch {touch}"));
                assert_eq!(b.has(ID), !touch, "{style:?} at {size:?}, touch {touch}");
                assert_eq!(b.has("settings.meter"), !touch, "{style:?} at {size:?}");
                assert_eq!(b.has("settings.homing"), !touch, "{style:?} at {size:?}");
                assert_eq!(b.has("settings.spare"), !touch, "{style:?} at {size:?}");
                if touch {
                    continue;
                }
                let row = b.st.find_id(ID).unwrap();
                assert!(!row.picked && row.text.contains(w(W::UiSettingsKeyboardOnly)));
                assert_eq!(b.click(ID, None), MenuAction::Changed);
                assert!(b.set.keyboard_only);
                assert_eq!(b.click(ID, None), MenuAction::Changed);
                assert!(!b.set.keyboard_only);
                // The count's box (CLIENT.md 4.7) shares its row, and is as it is.
                const COUNT: &str = "settings.meter";
                let row = b.st.find_id(COUNT).unwrap();
                assert!(!row.picked && row.text.contains(w(W::UiSettingsMeter)));
                assert_eq!(b.click(COUNT, None), MenuAction::Changed);
                assert!(b.set.meter);
                assert_eq!(b.click(COUNT, None), MenuAction::Changed);
                assert!(!b.set.meter);
                // The homing upgrade's switch (MODES.md 17) shares the window's row.
                const HOMING: &str = "settings.homing";
                let row = b.st.find_id(HOMING).unwrap();
                assert!(!row.picked && row.text.contains(w(W::UiSettingsHoming)));
                assert_eq!(b.click(HOMING, None), MenuAction::Changed);
                assert!(b.set.homing);
                assert_eq!(b.click(HOMING, None), MenuAction::Changed);
                assert!(!b.set.homing);
                // And "no friendly fire" (MATRIX.md 26) stands in that row too.
                const SPARE: &str = "settings.spare";
                let row = b.st.find_id(SPARE).unwrap();
                assert!(!row.picked && row.text.contains(w(W::UiSettingsSpare)));
                assert_eq!(b.click(SPARE, None), MenuAction::Changed);
                assert!(b.set.spare);
                assert_eq!(b.click(SPARE, None), MenuAction::Changed);
                assert!(!b.set.spare);
            }
        }
    }
}

/// MODES.md 16: the lock's box stands on the controls page of the third person's two styles
/// where there is a Tab, off, in its words, the page whole at every size; First Person and
/// fingers have none; a click turns it on, another off.
#[test]
fn the_lock_has_a_box_on_the_controls_of_the_third_person() {
    const ID: &str = "keys.lock";
    let platforms = [Platform::Native, Platform::Browser, Platform::Touch];
    for size in SIZES {
        for style in keys::Style::ALL {
            for platform in platforms {
                let mut b = Bench::new();
                b.size = size;
                b.menu.page = Page::Keys;
                b.offers = Offers {
                    style,
                    platform,
                    ..ALL
                };
                b.idle(None);
                let at = format!("{style:?} {platform:?} at {size:?}");
                b.tidy(&at);
                let locks = style != keys::Style::Fps && platform != Platform::Touch;
                assert_eq!(b.has(ID), locks, "{at}");
                if !locks {
                    continue;
                }
                let row = b.st.find_id(ID).unwrap();
                let said = say(W::UiControlsLockBox, &[("binding", "Tab".into())]);
                assert!(!row.picked && row.text.contains(&said), "{at}");
                assert_eq!(b.click(ID, None), MenuAction::Changed, "{at}");
                assert!(b.set.target_lock, "{at}");
                assert_eq!(b.click(ID, None), MenuAction::Changed, "{at}");
                assert!(!b.set.target_lock, "{at}");
                // The action style's Tab is on the page; the Classic style's was.
                assert!(b.st.seen.iter().any(|s| s.text == "Tab"), "{at}");
            }
        }
    }
}

/// CLIENT.md 4.5 (the owner, 2026-12-26): the Controls page has the control style's own
/// switch where a character can be asked to change it: the three styles, the one played
/// picked, the page whole at every size in every style on every platform; a click on
/// another asks for it; while it cannot be changed the reason stands in its place; and
/// where nobody can be asked there is neither.
#[test]
fn the_controls_page_switches_the_control_style() {
    let platforms = [Platform::Native, Platform::Browser, Platform::Touch];
    for size in SIZES {
        for style in keys::Style::ALL {
            for platform in platforms {
                let mut b = Bench::new();
                b.size = size;
                b.menu.page = Page::Keys;
                b.offers = Offers {
                    style,
                    platform,
                    restyle: Some(None),
                    ..ALL
                };
                b.idle(None);
                let at = format!("{style:?} {platform:?} at {size:?}");
                b.tidy(&at);
                for other in keys::Style::ALL {
                    let id = format!("keys.style.{}", other.name());
                    let seg = b.st.find_id(&id).unwrap_or_else(|| panic!("{at}: no {id}"));
                    assert_eq!(seg.picked, other == style, "{at}: {id}");
                    assert_eq!(seg.text, style_name(other), "{at}");
                }
                let other = keys::Style::ALL.into_iter().find(|s| *s != style).unwrap();
                let id = format!("keys.style.{}", other.name());
                assert_eq!(b.click(&id, None), MenuAction::Style(other), "{at}");
                // A click on the one played asks for nothing.
                let id = format!("keys.style.{}", style.name());
                assert_eq!(b.click(&id, None), MenuAction::None, "{at}");
                // Not now: the reason, whole, and no switch.
                let why = w(W::UiControlsStyleBound);
                b.offers.restyle = Some(Some(why));
                b.idle(None);
                b.tidy(&format!("{at}, bound"));
                assert!(b.st.shows(why) && !b.has(&id), "{at}");
                // Nobody to ask: neither.
                b.offers.restyle = None;
                b.idle(None);
                assert!(!b.st.shows(why) && !b.has(&id), "{at}");
            }
        }
    }
}

/// MODES.md 13.1: with the keyboard alone the controls page names no mouse, says the arrows
/// turn the view, and is whole at every size.
#[test]
fn the_controls_of_the_keyboard_alone_name_no_mouse() {
    keys::set_keyboard_only(true);
    for size in SIZES {
        for style in keys::Style::ALL {
            for platform in [Platform::Native, Platform::Browser] {
                let mut b = Bench::new();
                b.size = size;
                b.menu.page = Page::Keys;
                b.offers = Offers {
                    style,
                    platform,
                    ..ALL
                };
                b.idle(None);
                let at = format!("{style:?} {platform:?} at {size:?}");
                b.tidy(&at);
                let lines = controls::lines(style, platform, false, false);
                for cap in ["LMB", "RMB", "Mouse", "Right drag", "Wheel"] {
                    assert!(lines.iter().all(|l| !l.caps.contains(&cap)), "{at}: {cap}");
                }
                let look = lines.iter().find(|l| l.caps.contains(&"Arrows"));
                let look = look.unwrap_or_else(|| panic!("{at}: no arrow turns the view"));
                assert_eq!(look.caps, ["Arrows"], "{at}");
                let fight: Vec<&str> = lines
                    .iter()
                    .filter(|l| l.group == keys::Group::Fight)
                    .take(2)
                    .flat_map(|l| l.caps.iter().copied())
                    .collect();
                assert_eq!(fight, ["1", "2"], "{at}");
            }
        }
    }
    keys::set_keyboard_only(false);
}

/// The controls page is the action map's (`keys::page`) for the style played on what the
/// hands are on, in the table's words, whole at every size: nothing cut short, nothing
/// outside its window, no line running into the next column.
#[test]
fn the_controls_are_the_styles_on_the_platform() {
    let platforms = [Platform::Native, Platform::Browser, Platform::Touch];
    for size in SIZES {
        for style in keys::Style::ALL {
            for platform in platforms {
                for gm in [false, true] {
                    let mut b = Bench::new();
                    b.size = size;
                    b.menu.page = Page::Keys;
                    b.offers = Offers {
                        gm,
                        style,
                        platform,
                        ..ALL
                    };
                    b.idle(None);
                    let at = format!("{style:?} {platform:?} gm {gm} at {size:?}");
                    b.tidy(&at);
                    // The same rows as the action map's own page, key for key.
                    let lines = controls::lines(style, platform, gm, false);
                    let map = keys::page(style, platform, gm);
                    assert_eq!(lines.len(), map.len(), "{at}");
                    for (line, of_map) in lines.iter().zip(&map) {
                        assert_eq!(line.group, of_map.group, "{at}");
                        let between = if of_map.keys.contains(" or ") {
                            " or "
                        } else {
                            " "
                        };
                        // (Under fingers a line is a sentence and has no cap.)
                        let of_map = match platform {
                            Platform::Touch => "",
                            _ => of_map.keys.as_str(),
                        };
                        assert_eq!(line.caps.join(between), of_map, "{at}");
                        assert!(b.st.shows(line.words), "{at}: {}", line.words);
                        for cap in &line.caps {
                            assert!(b.st.seen.iter().any(|s| s.text == *cap), "{at}: {cap}");
                        }
                    }
                    assert!(lines.len() > 8, "{at}");
                    let style_words = format!("Control style: {}", style_name(style));
                    assert!(b.st.shows(&style_words), "{at}: {}", b.st.dump());
                    let native = platform == Platform::Native;
                    assert_eq!(b.st.shows("Game master"), gm && native, "{at}");
                    let map = match platform {
                        Platform::Touch => "Tap Journey, top right, for the map.",
                        _ => "Journey map",
                    };
                    assert!(b.st.shows(map), "{at}");
                    let keyboard = platform != Platform::Touch;
                    assert_eq!(b.st.seen.iter().any(|s| s.text == "W"), keyboard, "{at}");
                    assert_eq!(
                        b.st.shows("Reload"),
                        style == keys::Style::Fps && keyboard,
                        "{at}"
                    );
                    b.apart(&at);
                }
            }
        }
    }
}

#[test]
fn every_line_of_the_controls_ends_before_the_next_column() {
    let four = ["Left", "Right", "Up", "Down"];
    for alone in [false, true] {
        keys::set_keyboard_only(alone);
        for size in SIZES {
            for chosen in 0..=3 {
                for style in keys::Style::ALL {
                    for platform in [Platform::Native, Platform::Browser] {
                        let mut b = Bench::new();
                        (b.size, b.chosen) = (size, chosen);
                        b.menu.page = Page::Keys;
                        b.offers = Offers {
                            style,
                            platform,
                            gm: true,
                            dash: true,
                            restyle: Some(None),
                            ..ALL
                        };
                        b.idle(None);
                        let at = format!("{style:?} {platform:?} {size:?} {chosen} {alone}");
                        if chosen == 0 {
                            b.tidy(&at);
                        }
                        b.apart(&at);
                        assert!(b.st.clipped.is_empty(), "{at}: {:?}", b.st.clipped);
                        let canvas = b.drawn.as_ref().expect("a frame");
                        let window = canvas.grounds.first().expect("a window");
                        for seen in b.st.seen.iter().filter(|s| s.kind == SeenKind::Label) {
                            let (r, w) = (seen.rect, window);
                            let across = r.x >= w.x && r.x + r.w <= w.x + w.w;
                            let down = r.y >= w.y && r.y + r.h <= w.y + w.h;
                            assert!(across && down, "{at}: {} is outside", seen.text);
                        }
                        let mut lines = controls::lines(style, platform, true, true);
                        for line in &mut lines {
                            assert!(b.st.shows(line.words), "{at}: {}", line.words);
                            if line.caps == ["Arrows"] {
                                line.caps = four.to_vec();
                            }
                        }
                        let mut canvas = Recorder::with_bundle(size.0, size.1);
                        let input = UiInput::default();
                        let mut ui =
                            Ui::begin_at(&mut canvas, &mut b.st, &input, "keys", 620.0, chosen);
                        let s = ui.fit_window(620.0, 352.0);
                        let cols = controls::columns(&lines, true);
                        let widths = controls::widths(&ui, &cols);
                        for (rows, (gap, wide)) in cols.iter().zip(&widths) {
                            for (_, caps, words) in rows {
                                let caps = caps.iter().map(|cap| ui.cap_width(cap) + 3.0 * s);
                                assert!(caps.sum::<f32>() < *gap, "{at}: {words}");
                                let end = gap + ui.measure(Style::Text, words);
                                assert!(end <= *wide + 0.01, "{at}: {words}");
                            }
                        }
                        let all: f32 = widths.iter().map(|(_, wide)| wide + 12.0 * s).sum();
                        assert!(all + 12.0 * s <= size.0 + 0.01, "{at}: {all}");
                    }
                }
            }
        }
    }
    keys::set_keyboard_only(false);
}

/// The controls follow a change of style made while the page is up (a live build change,
/// `BuildApplied`): the app hands the style in every frame.
#[test]
fn the_controls_follow_the_style_while_they_are_up() {
    let mut b = Bench::new();
    b.click("menu.keys", None);
    assert_eq!(b.menu.page, Page::Keys);
    b.idle(None);
    assert!(b.st.shows("Control style: Action") && b.st.shows("Look around"));
    // One line for Space, and it says what this body's Space does (PLAY-A, A-11).
    let space = |b: &Bench| b.st.seen.iter().filter(|s| s.text == "Space").count();
    let dash = "Dash, or jump while Dash is not ready";
    assert!(b.st.shows("Jump") && !b.st.shows(dash) && space(&b) == 1);
    b.offers.dash = true;
    b.idle(None);
    assert!(b.st.shows(dash) && space(&b) == 1);
    b.offers.style = keys::Style::Rpg;
    b.idle(None);
    assert!(b.st.shows("Control style: Classic") && b.st.shows("Pick the next enemy in sight"));
    assert!(!b.st.shows(dash) && b.st.shows("Jump"));
    b.click("keys.close", None);
    assert_eq!(b.menu.page, Page::Main);
}

/// The journey runs through the Dungeon until it is done; then the list says what is there
/// for whoever has walked it (PLAY-B, B-37).
#[test]
fn a_journey_that_is_done_runs_through_no_place() {
    let all = [
        "arrival",
        "yard",
        "gate",
        "hall",
        "antechamber",
        "warden",
        "rite",
    ];
    for (passed, bound) in [(&all[..5], false), (&all[..], true)] {
        let hub = hub(passed);
        let mut b = Bench::new();
        b.click("menu.travel", Some(&hub));
        b.idle(Some(&hub));
        assert_eq!(b.st.shows("Your journey runs through it"), !bound);
        assert_eq!(b.st.shows("The Warden stands again"), bound);
        b.tidy("travel, bound or not");
    }
}

#[test]
fn travel_picks_the_next_stages_place_and_never_a_locked_one() {
    // A character who has beaten the Yard: the Gate is next, in the Dungeon.
    let hub = hub(&["arrival", "yard"]);
    let mut b = Bench::new();
    b.click("menu.travel", Some(&hub));
    assert_eq!(b.menu.page, Page::Travel);
    assert!(matches!(
        hub.asked.borrow()[..],
        [
            PlayerRequest::ListZones { session: S },
            PlayerRequest::Characters { session: S }
        ]
    ));
    b.idle(Some(&hub));
    b.tidy("travel");
    let row = |b: &Bench, zone: &str| b.st.find_id(&format!("travel.row.{zone}")).unwrap().clone();
    assert!(
        row(&b, "dungeon").picked,
        "the next stage's place is picked"
    );
    assert!(b.st.shows("Your next stage") && b.st.shows("You are here"));
    assert!(b.st.shows("7 players") && b.st.shows("Dungeon"));
    // The arena asks for the Warden or the Rite: the row says when it opens.
    assert!(
        b.st.shows("Opens after the Warden or the Rite."),
        "{}",
        b.st.dump()
    );
    assert_eq!(
        b.click("travel.go", Some(&hub)),
        MenuAction::Travel("dungeon".into())
    );
    // The card stays for the answer, saying where it goes; Go is off meanwhile.
    b.idle(Some(&hub));
    assert!(b.st.shows("Travelling to the Dungeon..."));
    assert!(b.st.find_id("travel.go").unwrap().off);
    assert_eq!(b.key(Key::Enter, Some(&hub)), MenuAction::None);
    // The zone refuses: the card says so in the zone's words, and Go is on again.
    let full = "The Dungeon is full. Try again in a moment.";
    assert!(b.menu.travel.refused(full));
    b.idle(Some(&hub));
    assert!(b.st.shows(full));
    assert!(!b.st.find_id("travel.go").unwrap().off);
    assert!(!b.menu.travel.refused("late"), "nothing was waiting");
    // Asked again and let in: the place changes under the card, which closes.
    assert_eq!(
        b.key(Key::Enter, Some(&hub)),
        MenuAction::Travel("dungeon".into())
    );
    b.here = "dungeon";
    assert_eq!(b.idle(Some(&hub)), MenuAction::Resume);
}

#[test]
fn a_locked_place_says_when_it_opens_and_cannot_be_gone_to() {
    let hub = hub(&["arrival"]);
    let mut b = Bench::new();
    // At the arena's door: the card opens on what can be gone to, not on the door's zone.
    b.menu = GameMenu::at_sign(&hub, S, Some("arena".into()));
    b.idle(Some(&hub));
    b.idle(Some(&hub));
    b.tidy("the card at a door");
    let picked =
        |b: &Bench, zone: &str| b.st.find_id(&format!("travel.row.{zone}")).unwrap().picked;
    assert!(!picked(&b, "arena") && picked(&b, "dungeon"));
    // Picked by hand: Go is off and says the lock's sentence, as the row and the card do.
    b.click("travel.row.arena", Some(&hub));
    b.idle(Some(&hub));
    assert!(picked(&b, "arena"));
    let go = b.st.find_id("travel.go").unwrap().clone();
    assert!(go.off && go.text.contains("Opens after the Warden or the Rite."));
    assert_eq!(b.key(Key::Enter, Some(&hub)), MenuAction::None);
    assert_eq!(b.click("travel.go", Some(&hub)), MenuAction::None);
    // Here is not somewhere to go either.
    b.click("travel.row.town", Some(&hub));
    b.idle(Some(&hub));
    let go = b.st.find_id("travel.go").unwrap().clone();
    assert!(go.off && go.text.contains("You are here"));
    // Opened at a sign, closing it closes the menu; from the menu it goes back there.
    assert_eq!(b.click("travel.close", Some(&hub)), MenuAction::Resume);
    assert_eq!(b.key(Key::Escape, Some(&hub)), MenuAction::Resume);
    b.menu = GameMenu::default();
    b.click("menu.travel", Some(&hub));
    assert_eq!(b.key(Key::Escape, Some(&hub)), MenuAction::None);
    assert_eq!(b.menu.page, Page::Main);
}

#[test]
fn the_lock_is_what_the_hub_asks_and_opens_on_any_one_of_it() {
    // The Warden has fallen and the rite is not done: the arena is open (the hub lets in
    // on either, PR 125), and at its door it is the pick.
    let open = hub(&["arrival", "yard", "gate", "hall", "antechamber", "warden"]);
    let mut b = Bench::new();
    b.menu = GameMenu::at_sign(&open, S, Some("arena".into()));
    b.idle(Some(&open));
    b.idle(Some(&open));
    assert!(!b.st.shows("Opens after the Warden or the Rite."));
    // (The journey's next stage, the Rite, is in the Dungeon: that is the pick.)
    assert!(b.st.find_id("travel.row.dungeon").unwrap().picked);
    b.click("travel.row.arena", Some(&open));
    assert_eq!(
        b.click("travel.go", Some(&open)),
        MenuAction::Travel("arena".into())
    );
    // A zone that asks for one trial says one; the zone's refusal of a lock says the same.
    let mut one = hub(&["arrival"]);
    one.arena_asks = vec!["rite".into()];
    let mut b = Bench::new();
    b.menu = GameMenu::at_sign(&one, S, None);
    b.idle(Some(&one));
    b.idle(Some(&one));
    assert!(b.st.shows("Opens after the Rite."), "{}", b.st.dump());
    // A trial the journey has no stage for: locked, in a word.
    let mut odd = hub(&["arrival"]);
    odd.arena_asks = vec!["skirmish".into()];
    let mut b = Bench::new();
    b.menu = GameMenu::at_sign(&odd, S, None);
    b.idle(Some(&odd));
    b.idle(Some(&odd));
    assert!(b.st.shows("Locked") && !b.st.shows("skirmish"));
}

/// The app chooses a frame's scale for a window 340 dots wide: in a frame of 1024 by 768
/// that is two pixels a dot, 512 dots across, and the controls and the card are wider.
/// They ask for their room (`Ui::fit_window`) and are drawn whole, a pixel a dot.
#[test]
fn a_small_frame_steps_its_scale_down_for_the_wide_pages() {
    let hub = hub(&["arrival"]);
    let mut b = Bench::new();
    b.size = (1024.0, 768.0);
    b.need = 340.0;
    assert_eq!(crate::ui::scale_for(b.size, b.need, 0), 2.0);
    for page in [Page::Keys, Page::Travel, Page::Settings, Page::Main] {
        b.menu.page = page;
        if page == Page::Travel {
            b.menu.travel.open(&hub, S, None, false);
        }
        for _ in 0..2 {
            b.idle(Some(&hub));
            b.tidy(page.name());
        }
        // (Two columns still: the windows' heading stands right of the hands'.)
        if page == Page::Keys {
            let at = |id: &str| b.st.find_id(id).expect("a heading").rect;
            assert!(at("keys.group.windows").x > at("keys.group.move").x + 200.0);
            assert_eq!(at("keys.group.windows").y, at("keys.group.move").y);
        }
    }
}

#[test]
fn every_page_is_whole_at_every_size() {
    let hub = hub(&["arrival"]);
    for size in SIZES {
        for platform in [Platform::Native, Platform::Touch] {
            let mut b = Bench::new();
            b.size = size;
            b.touch = platform == Platform::Touch;
            b.offers = Offers {
                gm: true,
                platform,
                ..ALL
            };
            for page in [Page::Main, Page::Travel, Page::Settings, Page::Keys] {
                b.menu.page = page;
                if page == Page::Travel {
                    b.menu.travel.open(&hub, S, None, false);
                }
                // Twice: the first frame of the card takes the hub's answers.
                for _ in 0..2 {
                    b.idle(Some(&hub));
                    b.tidy(&format!("{} at {size:?} on {platform:?}", page.name()));
                }
            }
            // A browser's menu: fullscreen is a row, quitting is the tab's.
            b.menu.page = Page::Main;
            b.offers.page_fullscreen = Some(true);
            b.offers.quit = false;
            b.idle(Some(&hub));
            b.tidy("a browser's menu");
        }
        // The screen of a client with no hub to talk to, with paths as long as they
        // get: none named, and one named whose certificate is not there.
        let mut st = UiState::default();
        let settings = "/home/somebody-with-a-long-name/.config/gamengine/settings.toml";
        for why in [
            None,
            Some(
                "The hub's certificate (/home/somebody-with-a-long-name/games/gamengine/hub-cert.der) cannot be read: No such file or directory (os error 2).",
            ),
        ] {
            let mut canvas = Recorder::with_bundle(size.0, size.1);
            let input = UiInput::default();
            let mut ui = Ui::begin(&mut canvas, &mut st, &input, "title", 340.0);
            let what = Title {
                settings: settings.into(),
                why: why.map(str::to_string),
            };
            assert_eq!(title(&mut ui, &what), None);
            ui.end();
            tidy(&canvas, &st, 340.0);
            // A player's words; the paths and the certificate's trouble are the log's.
            assert!(st.shows("No game server is set up"));
            assert!(!st.shows("hub") && !st.shows("certificate"));
            assert!(st.find_id("title.walk_around_offline").is_some());
            assert!(st.clipped.is_empty(), "{:?}", st.clipped);
        }
    }
}

/// The log has what the windows leave of its room: the rows under a foot, a column beside
/// one, or nothing (2026-12-25: at 1280 by 720 it was read through every window but one).
#[test]
fn the_log_keeps_out_of_the_windows() {
    use crate::notice::HudLayout;
    for size in SIZES {
        for (w, h) in [(620.0, 352.0), (460.0, 300.0), (300.0, 240.0)] {
            let mut canvas = Recorder::with_bundle(size.0, size.1);
            let mut st = UiState::default();
            let input = UiInput::default();
            let mut ui = Ui::begin(&mut canvas, &mut st, &input, "window", 340.0);
            let s = ui.scale;
            let room = HudLayout::of(size, s, false).chat;
            let least = (150.0 * s, 20.0 * s);
            assert_eq!(ui.free_of_windows(room, least), Some(room));
            let at = Rect::centred(size, w * s, h * s);
            ui.window(&id!("t"), at, (Style::Title, "Menu"), &[], &mut 0);
            if let Some(left) = ui.free_of_windows(room, least) {
                assert!(at.meet(left).is_none(), "{size:?}: {left:?} on {at:?}");
                assert!(left.w >= least.0 && left.h >= least.1, "{left:?}");
                assert_eq!(room.meet(left), Some(left), "in its own room");
            }
            ui.dim();
            assert_eq!(ui.free_of_windows(room, least), None);
            ui.end();
        }
    }
}

/// With its line open the log is as long as the room under the squad's plate (B-28 of the
/// playtest: it lay over the healer's state).
#[test]
fn the_open_log_stops_where_the_squad_begins() {
    let mut chat = Chat::default();
    for _ in 0..30 {
        chat.heard(Some("Brena".into()), "anyone for the warden?".into(), &[]);
    }
    chat.open = true;
    let mut canvas = Recorder::with_bundle(1920.0, 1080.0);
    let mut st = UiState::default();
    let input = UiInput::default();
    let mut ui = Ui::begin(&mut canvas, &mut st, &input, "chat", 240.0);
    let at = crate::notice::HudLayout::of(ui.size(), ui.scale, false);
    let squad_foot = 420.0;
    chat.frame_in(&mut ui, &mut Vec::new(), &[], at.chat, squad_foot);
    ui.end();
    let plate = chat.plate.expect("a log");
    assert!(plate.y >= squad_foot, "{plate:?}");
    assert!(
        plate.y < squad_foot + 40.0,
        "as long as it may be: {plate:?}"
    );
}

#[derive(Default)]
struct Talk {
    chat: Chat,
    st: UiState,
    ignored: Vec<String>,
    known: Vec<String>,
}

impl Talk {
    fn frame(&mut self, text: &str, keys: Vec<Key>) -> Option<Said> {
        let input = UiInput {
            text: text.into(),
            keys,
            ..Default::default()
        };
        let mut canvas = Recorder::new(1920.0, 1080.0);
        let mut ui = Ui::begin(&mut canvas, &mut self.st, &input, "chat", 240.0);
        let at = crate::notice::HudLayout::of(ui.size(), ui.scale, false);
        let (room, top) = (at.chat, at.chat_top);
        let sent = self
            .chat
            .frame_in(&mut ui, &mut self.ignored, &self.known, room, top);
        ui.end();
        sent
    }

    /// The chat's key, the words typed, Enter.
    fn say(&mut self, text: &str) -> Option<Said> {
        self.chat.open_line();
        self.frame("", vec![]);
        self.frame(text, vec![]);
        self.frame("", vec![Key::Enter])
    }

    fn keys(&mut self, text: &str) -> String {
        self.chat.open_line();
        self.frame("", vec![]);
        for c in text.chars() {
            self.frame(&c.to_string(), vec![]);
        }
        self.frame("", vec![]);
        self.chat.line.clone()
    }

    fn enter(&mut self) -> Option<Said> {
        self.frame("", vec![Key::Enter])
    }

    fn answer(&self) -> &str {
        &self.chat.log.back().expect("an answer").3
    }
}

fn aloud(text: &str) -> Option<Said> {
    Some(Said::Say(text.into()))
}

fn whisper(to: &str, text: &str) -> Option<Said> {
    Some(Said::Whisper {
        to: to.into(),
        text: text.into(),
    })
}

/// CLIENT.md 5 (the owner, 2026-12-26): after a whisper of one's own the line opens with
/// `/w NAME ` on it, so the talk goes on without the name typed again; `/s` ends that, as it
/// is typed or as a command, and what follows it is said aloud; an answer by `/r` is a
/// whisper to go on with too.
#[test]
fn a_whisper_goes_on_until_s_ends_it() {
    let mut t = Talk::default();
    // Nothing whispered yet: the line opens empty, and what is typed is for everybody.
    assert_eq!(t.say("hello all"), aloud("hello all"));
    assert_eq!(
        t.say("/w Iva are you there"),
        whisper("Iva", "are you there")
    );
    // From now on the line opens on her name: the next words are hers.
    assert_eq!(t.say("at the gate"), whisper("Iva", "at the gate"));
    assert_eq!(t.say("in a minute"), whisper("Iva", "in a minute"));
    // `/s` and words: said aloud, and the whispering is over.
    t.chat.open_line();
    t.frame("", vec![]);
    assert_eq!(t.chat.line, "/w Iva ");
    t.frame("/s", vec![]);
    assert_eq!(t.chat.line, "/w Iva /s");
    t.frame(" ", vec![]);
    assert_eq!(
        t.chat.line, "",
        "`/s ` is taken off the line as it is typed"
    );
    t.frame("back in town", vec![]);
    assert_eq!(t.frame("", vec![Key::Enter]), aloud("back in town"));
    assert_eq!(t.say("anyone?"), aloud("anyone?"));
    // `/s` alone, as a command, is answered and says nothing.
    assert_eq!(t.say("/w Iva later"), whisper("Iva", "later"));
    assert_eq!(t.say("/s"), None);
    assert!(t.chat.log.iter().any(|l| l.3 == w(W::UiChatAloud)));
    assert_eq!(t.say("hello again"), aloud("hello again"));
    // An answer to somebody's whisper is a talk to go on with as well.
    let from = gm_net::control::CHANNEL_WHISPER;
    t.chat.heard_on(from, "Dara".into(), "psst".into(), &[]);
    assert_eq!(t.say("/r yes?"), whisper("Dara", "yes?"));
    assert_eq!(t.say("go on"), whisper("Dara", "go on"));
    // Another character's chat begins with nobody.
    t.chat.clear();
    assert_eq!(t.say("hello"), aloud("hello"));
}

#[test]
fn a_command_behind_the_name_is_never_whispered() {
    let talk = || {
        let mut t = Talk::default();
        assert_eq!(t.say("/w QaPavle hello"), whisper("QaPavle", "hello"));
        t
    };
    let sent = [
        ("/s", None),
        ("/s good evening all", aloud("good evening all")),
        ("/p at the gate", Some(Said::Party("at the gate".into()))),
        ("/invite Qa Pavle", Some(Said::Invite("Qa Pavle".into()))),
        ("/leave", Some(Said::Leave)),
        ("/w Dara psst", whisper("Dara", "psst")),
        ("/ignore Mallory", None),
        ("/shrug", None),
        ("/", None),
    ];
    for (typed, asks) in &sent {
        let mut t = talk();
        t.keys(typed);
        assert_eq!(t.enter(), *asks, "{typed} a key at a time");
        let mut t = talk();
        t.chat.open_with(format!("/w QaPavle {typed}"));
        assert_eq!(t.enter(), *asks, "{typed} as one line");
    }

    for (typed, line) in [
        ("/s ", ""),
        ("/s good", "good"),
        ("/p ", "/p "),
        ("/p hi", "/p hi"),
        ("/w ", "/w "),
        ("/w Dara ", "/w Dara "),
        ("/invite ", "/w QaPavle /invite "),
        ("and/or ", "/w QaPavle and/or "),
        ("so /s ", "/w QaPavle so /s "),
    ] {
        assert_eq!(talk().keys(typed), line, "{typed:?}");
    }
    let mut t = talk();
    let from = gm_net::control::CHANNEL_WHISPER;
    t.chat.heard_on(from, "De Vil".into(), "psst".into(), &[]);
    assert_eq!(t.keys("/r "), "/w DeVil ");

    let mut t = talk();
    assert_eq!(t.say("so /s is it"), whisper("QaPavle", "so /s is it"));
    assert_eq!(t.say("/shrug"), None);
    assert_eq!(t.answer(), w(W::UiChatHelp));
    assert_eq!(t.say("/ignore Mallory"), None);
    assert_eq!(t.ignored, ["Mallory"]);
    assert_eq!(t.say("/unignore Mallory"), None);
    assert!(t.ignored.is_empty());
    assert_eq!(t.say("/invite Dara"), Some(Said::Invite("Dara".into())));
    assert_eq!(t.say("still you"), whisper("QaPavle", "still you"));
    assert_eq!(t.say("/s"), None);
    assert_eq!(t.answer(), w(W::UiChatAloud));
    assert_eq!(t.say("hello all"), aloud("hello all"));
}

#[test]
fn a_name_is_taken_as_it_stands_over_the_head() {
    let knows = |names: &[&str]| Talk {
        known: names.iter().map(|n| n.to_string()).collect(),
        ..Talk::default()
    };
    for (known, typed, to, text) in [
        (&["Qa Pavle", "Iva"][..], "/w Qa Pavle hi", "Qa Pavle", "hi"),
        (&["Qa Pavle"], "/w qa pavle hi", "qa pavle", "hi"),
        (&["Qa Pavle"], "/w QaPavle hi all", "QaPavle", "hi all"),
        (&["Qa", "Qa Pavle"], "/w Qa Pavle hi", "Qa Pavle", "hi"),
        (&["Qa", "Qa Pavle"], "/w Qa hi", "Qa", "hi"),
        (&["Qa Pavle"], "/w Qa Pav hi", "Qa", "Pav hi"),
        (&["Ana od Mora"], "/w Ana od Mora hi", "Ana od Mora", "hi"),
        (&["Ana od Mora"], "/w Ana od hi", "Ana", "od hi"),
        (&["Ivano"], "/w Iva no way", "Iva", "no way"),
        (&[], "/w Qa Pavle hi", "Qa", "Pavle hi"),
    ] {
        assert_eq!(knows(known).say(typed), whisper(to, text), "{typed}");
    }
    let mut t = knows(&["Qa Pavle"]);
    assert_eq!(t.keys("/w Qa Pavle /s "), "");
    assert_eq!(t.say("/w Qa Pavle /leave"), Some(Said::Leave));
    let mut t = Talk::default();
    let from = gm_net::control::CHANNEL_WHISPER;
    t.chat.heard_on(from, "Qa Pavle".into(), "psst".into(), &[]);
    assert_eq!(t.say("/w Qa Pavle yes?"), whisper("Qa Pavle", "yes?"));
    assert_eq!(t.keys(""), "/w QaPavle ");
}

#[test]
fn a_whisper_that_reached_nobody_is_no_talk_to_go_on_with() {
    let nobody = |who: &str| say(W::SaidPartyNotInGameText, &[("who", who.into())]);
    let how = |name: &str| say(W::UiChatWhisperSpace, &[("name", name.into())]);
    for (typed, to, tells) in [
        ("/w Qa Pavle are you there", "Qa", Some("QaPavle")),
        ("/w qa pavle are you there", "qa", Some("qapavle")),
        ("/w Qa are you there", "Qa", None),
        ("/w Qa Pavle, are you there", "Qa", None),
    ] {
        let mut t = Talk::default();
        assert!(t.say(typed).is_some());
        t.chat.heard(None, nobody(to), &[]);
        let said = tells.map_or_else(|| nobody(to), how);
        assert_eq!(t.answer(), said, "{typed}");
        assert_eq!(t.keys(""), "", "{typed}");
    }

    let whispered = gm_net::control::CHANNEL_WHISPERED;
    let mut t = Talk::default();
    assert!(t.say("/w Iva hello").is_some());
    t.chat
        .heard_on(whispered, "Iva".into(), "hello".into(), &[]);
    t.chat.heard(None, nobody("Iva"), &[]);
    assert_eq!(t.say("go on"), whisper("Iva", "go on"));
    t.chat.heard(None, w(W::SaidNoAnswerText).into(), &[]);
    assert_eq!(t.say("again"), whisper("Iva", "again"));
    t.chat.heard(None, nobody("Iva"), &[]);
    assert_eq!(t.say("anyone?"), aloud("anyone?"));

    assert!(t.say("/w Me hello").is_some());
    t.chat.heard(None, w(W::SaidWhisperSelfText).into(), &[]);
    assert_eq!(t.say("anyone?"), aloud("anyone?"));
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
        let mut canvas = Recorder::new(1920.0, 1080.0);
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
        "x ".repeat(190)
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
        ("/ignore Mallory", "* You no longer hear Mallory."),
        ("/ignore", "* You do not hear Mallory."),
        ("/dance", "* /p to your party \u{b7} /w NAME"),
        ("/r hello", "* Nobody has whispered to you."),
        ("/w x hello", "* Nobody can be called that."),
        ("/w Brena", "* Type /w, a name and your words"),
        ("/invite 9", "* Nobody can be called that."),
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
        "[Party] Brena: pull",
        "[Whisper] De Vil: psst",
        "[To Brena] soon",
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

/// MODES.md 18: with a pad plugged in the Controls page has the pad's look speed and its
/// invert, which change at once; once the pad was the hands' last the page's lines are its
/// controls. With no pad there is nothing of one, and every page is whole either way.
#[test]
fn the_controls_have_the_pad_s_settings_and_its_buttons_while_one_is_there() {
    let mut b = Bench::new();
    b.menu.page = Page::Keys;
    b.idle(None);
    assert!(
        !b.has("keys.pad_look") && !b.has("keys.pad_invert"),
        "no pad"
    );
    b.offers.pad = Some(false);
    b.idle(None);
    assert!(
        b.st.shows("LMB"),
        "the keyboard's lines while it was used last"
    );
    assert!(
        !b.has("keys.pad_look"),
        "the pad's look is on the pad's page"
    );
    b.offers.pad = Some(true);
    b.idle(None);
    assert!(b.has("keys.pad_look") && b.has("keys.pad_invert"));
    assert_eq!(b.click("keys.pad_look.plus", None), MenuAction::Changed);
    assert_eq!(b.set.pad_look, 6);
    assert_eq!(b.click("keys.pad_invert", None), MenuAction::Changed);
    assert!(b.set.pad_invert);
    b.set.pad_look = 10;
    b.idle(None);
    assert!(b.st.shows("#keys.pad_look.plus off"), "{}", b.st.dump());
    assert!(b.st.shows("R2") && !b.st.shows("LMB"), "the pad's lines");
    assert!(
        b.st.shows("R1+Square"),
        "a skill is R1 and Square, by name on the record"
    );
    for style in [keys::Style::Action, keys::Style::Rpg, keys::Style::Fps] {
        for size in crate::ui::tests::SIZES {
            for pad in [Some(true), Some(false)] {
                let mut b = Bench::new();
                b.menu.page = Page::Keys;
                b.size = size;
                b.offers = Offers {
                    style,
                    pad,
                    restyle: Some(None),
                    ..ALL
                };
                b.idle(None);
                b.tidy(&format!("{style:?} at {size:?}, pad {pad:?}"));
                b.apart(&format!("{style:?} at {size:?}, pad {pad:?}"));
            }
        }
    }
}

/// CLIENT.md 3, a pad on the screens: the menu is worked with the d-pad and Cross alone,
/// the focus going from row to row the way it is pushed (`UiInput::roam`) and Enter
/// pressing the row it is on.
#[test]
fn a_pad_works_the_menu_by_its_focus() {
    let hub = hub(&[]);
    let mut b = Bench::new();
    b.idle(Some(&hub));
    let roam = |key| UiInput {
        keys: vec![key],
        roam: true,
        ..Default::default()
    };
    let mut went = Vec::new();
    for _ in 0..12 {
        b.frame(&roam(Key::Down), Some(&hub));
        let at = b.st.focus().unwrap_or("").to_string();
        if went.last() != Some(&at) {
            went.push(at);
        }
    }
    for id in [
        "menu.character",
        "menu.inventory",
        "menu.settings",
        "menu.keys",
    ] {
        assert!(went.iter().any(|w| w == id), "{id} not reached: {went:?}");
    }
    // Back up to the settings, and Cross is Enter there.
    while b.st.focus() != Some("menu.settings") {
        b.frame(&roam(Key::Up), Some(&hub));
    }
    b.key(Key::Enter, Some(&hub));
    assert_eq!(b.menu.page, Page::Settings);
}
