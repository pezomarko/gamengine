//! The lanes' tests, and what another package's tests draw its notices with (`lanes_on`,
//! `sample`).

use gm_words::{W, say, w};

use super::*;
use crate::keys::{Action, Platform, Style as Keys};
use crate::ui::tests::{Recorder, SIZES, assert_contrast, tidy_in};
use crate::ui::{PANEL_HIGH, Rect, Ui, UiInput, UiState, scale_for};

/// A frame of the game with nothing over it, `time` seconds in.
pub(crate) fn open(time: f32) -> Frame<'static> {
    Frame {
        time,
        keys: Keys::Action,
        platform: Platform::Native,
        playing: true,
        covered: false,
        typing: false,
        idle: false,
        here: "town",
        tally: None,
    }
}

/// One frame of the lanes on a recorder, as the game draws them: the record a test reads
/// (`state.find_id("notice.toast.0")`, `tidy_in(canvas, &state, PANEL_HIGH, true)`), and
/// the card that has the slot with the slot.
pub(crate) fn lanes_on(
    canvas: &mut Recorder,
    notices: &mut Notices,
    frame: &Frame<'_>,
    touch: bool,
) -> (UiState, Option<(Card, Rect)>) {
    lanes_and_chat(canvas, notices, frame, touch, None)
}

/// The same with the chat's log drawn first on its plate, as the game draws it.
pub(crate) fn lanes_and_chat(
    canvas: &mut Recorder,
    notices: &mut Notices,
    frame: &Frame<'_>,
    touch: bool,
    chat: Option<&mut crate::menu::Chat>,
) -> (UiState, Option<(Card, Rect)>) {
    let mut state = UiState::default();
    let input = UiInput::default();
    let size = canvas.size;
    let mut ui = Ui::begin(canvas, &mut state, &input, "game", PANEL_HIGH);
    ui.touch = touch;
    let at = HudLayout::of(size, ui.scale, touch);
    if let Some(chat) = chat {
        chat.frame_in(&mut ui, &mut Vec::new(), &[], at.chat, at.chat_top);
    }
    let card = notices.frame(&mut ui, &at, frame);
    ui.end();
    (state, card)
}

/// Every lane filled as the mockups fill them (`Notices::demo`).
pub(crate) fn sample(notices: &mut Notices) {
    notices.demo();
}

fn ids(notices: &Notices, lane: Lane) -> Vec<(String, u32)> {
    notices
        .shown(lane)
        .map(|(n, count)| (n.id.clone(), count))
        .collect()
}

fn all(_: Lane) -> bool {
    true
}

#[test]
fn what_is_about_the_place_goes_with_it() {
    let mut n = Notices::default();
    n.arrive("arena", "arena", "");
    n.unlock("rite", Banner::line("The Rite", ""));
    n.toast_here("death", Tone::Bad, "Borna killed you. You get up in 3 s.");
    n.toast("bought", Tone::Good, "Bought.");
    n.toast_here("order", Tone::Bad, "Borna got away.");
    n.toast("loot", Tone::Good, "+1 bandage");
    n.toast_here("room_returns", Tone::Plain, "It fills again.");
    n.toast("way", Tone::Plain, "Follow the gold marker.");
    n.answer_press("Not yet.");
    n.tick(0.0, all);
    assert!(ids(&n, Lane::Toast).iter().any(|(id, _)| id == "death"));
    assert!(n.waiting(Lane::Toast) > 0 && n.answered().is_some());
    n.in_another_zone();
    n.arrive("town", "town", "");
    let left = |n: &Notices, lane: Lane| -> Vec<String> {
        let q = &n.lanes[lane as usize];
        let all = q.shown.iter().chain(&q.waiting);
        all.map(|e| e.notice.id.clone()).collect()
    };
    assert_eq!(left(&n, Lane::Toast), ["bought", "loot", "way"]);
    assert_eq!(left(&n, Lane::Banner), ["rite", "place.town"]);
    assert_eq!(n.answered(), None);
    let said = n.take_said().join(" ");
    assert!(said.contains("Borna killed you."), "the log keeps it");
}

#[test]
fn a_lane_shows_what_it_has_room_for_and_the_rest_waits_by_priority() {
    let mut n = Notices::default();
    for (id, priority) in [
        ("a", NORMAL),
        ("b", NORMAL),
        ("c", NORMAL + 50),
        ("d", NORMAL),
    ] {
        n.push(Notice {
            lane: Lane::Banner,
            priority,
            id: id.to_string(),
            ttl: BANNER_SECS,
            local: false,
            payload: Payload::Banner(Banner::line(id, "")),
        });
    }
    // Nothing is up until the lane runs; then one, the most urgent, and the rest wait.
    assert!(ids(&n, Lane::Banner).is_empty());
    n.tick(0.0, all);
    assert_eq!(ids(&n, Lane::Banner), [("c".to_string(), 1)]);
    assert_eq!(n.waiting(Lane::Banner), 3);
    // A higher priority waits for the lane: it does not cut what is up.
    n.push(Notice {
        lane: Lane::Banner,
        priority: 255,
        id: "urgent".to_string(),
        ttl: BANNER_SECS,
        local: false,
        payload: Payload::Banner(Banner::line("urgent", "")),
    });
    n.tick(1.0, all);
    assert_eq!(ids(&n, Lane::Banner), [("c".to_string(), 1)]);
    // Four wait at most: the least urgent, latest one is gone (the log has it).
    assert_eq!(n.waiting(Lane::Banner), BANNERS_WAITING);
    n.push(Notice {
        lane: Lane::Banner,
        priority: NORMAL,
        id: "e".to_string(),
        ttl: BANNER_SECS,
        local: false,
        payload: Payload::Banner(Banner::line("e", "")),
    });
    assert_eq!(n.waiting(Lane::Banner), BANNERS_WAITING);
    // Each stays its five seconds, the urgent one next, then in the order pushed.
    let mut order = Vec::new();
    for _ in 0..40 {
        n.tick(1.0, all);
        if let Some((id, _)) = ids(&n, Lane::Banner).first()
            && order.last() != Some(id)
        {
            order.push(id.clone());
        }
    }
    assert_eq!(order, ["c", "urgent", "a", "b", "d"]);
    assert!(ids(&n, Lane::Banner).is_empty());
}

/// What a card says now is not said by the banner behind it as well.
#[test]
fn a_banner_withdrawn_leaves_the_lane_to_the_next() {
    let mut n = Notices::default();
    n.banner("result.gate", Banner::line("The Gate is open", ""));
    n.banner("place.town", Banner::line("Town", ""));
    n.banner("result.hall", Banner::line("The Hall is clear", ""));
    n.tick(0.0, all);
    n.withdraw("result.gate");
    n.withdraw("result.hall");
    n.tick(0.0, all);
    assert_eq!(ids(&n, Lane::Banner), [("place.town".to_string(), 1)]);
    assert_eq!(n.waiting(Lane::Banner), 0);
}

#[test]
fn the_same_toast_is_counted_and_not_repeated() {
    let mut n = Notices::default();
    n.toast("heal", Tone::Good, "+12");
    n.tick(0.0, all);
    n.tick(4.0, all);
    n.toast("heal", Tone::Good, "+14");
    n.toast("heal", Tone::Good, "+9");
    n.toast("bought", Tone::Plain, "Bought.");
    n.tick(0.0, all);
    assert_eq!(
        ids(&n, Lane::Toast),
        [("heal".to_string(), 3), ("bought".to_string(), 1)]
    );
    // It says the newest and stays its five seconds again from the last time it was said.
    let (heal, _) = n.shown(Lane::Toast).next().expect("the toast");
    assert!(matches!(&heal.payload, Payload::Toast(t) if t.lead == "+9"));
    n.tick(4.0, all);
    assert_eq!(ids(&n, Lane::Toast).len(), 2);
    n.tick(1.5, all);
    assert!(ids(&n, Lane::Toast).is_empty());
    // Once it is gone, the same id is a new line.
    n.toast("heal", Tone::Good, "+12");
    n.tick(0.0, all);
    assert_eq!(ids(&n, Lane::Toast), [("heal".to_string(), 1)]);
    // The chat log has each thing once, not once a count.
    assert_eq!(n.take_said(), ["+12", "Bought.", "+12"]);
}

#[test]
fn three_toasts_show_and_the_fourth_waits_for_a_place() {
    let mut n = Notices::default();
    for id in ["a", "b", "c", "d"] {
        n.toast(id, Tone::Plain, id);
    }
    n.tick(0.0, all);
    assert_eq!(ids(&n, Lane::Toast).len(), TOAST_LINES);
    assert_eq!(n.waiting(Lane::Toast), 1);
    n.tick(TOAST_SECS, all);
    assert_eq!(ids(&n, Lane::Toast), [("d".to_string(), 1)]);
    // It waited with its whole time in hand.
    n.tick(TOAST_SECS - 0.5, all);
    assert_eq!(ids(&n, Lane::Toast).len(), 1);
    n.tick(1.0, all);
    assert!(ids(&n, Lane::Toast).is_empty());
}

#[test]
fn lives_are_the_lanes_own_and_run_only_while_the_lane_is_drawn() {
    let mut n = Notices::default();
    n.place("town");
    n.tick(0.0, all);
    n.tick(PLACE_SECS - 0.1, all);
    assert_eq!(ids(&n, Lane::Banner).len(), 1);
    n.tick(0.2, all);
    assert!(ids(&n, Lane::Banner).is_empty());
    // A banner behind a window waits: its five seconds are seconds on screen.
    n.banner("unlock", Banner::line("Sweep", ""));
    n.tick(60.0, |lane| lane == Lane::Card);
    assert!(ids(&n, Lane::Banner).is_empty());
    assert_eq!(n.waiting(Lane::Banner), 1);
    n.tick(0.0, all);
    n.tick(BANNER_SECS - 0.1, all);
    assert_eq!(ids(&n, Lane::Banner).len(), 1);
    n.tick(0.2, all);
    assert!(ids(&n, Lane::Banner).is_empty());
    // A prompt has no clock: it is there while it is said, and gone when it is not.
    let smith = Prompt {
        action: Action::Use,
        name: "Smith".into(),
        does: "Talk".into(),
        why_not: None,
    };
    n.prompt(Some(smith.clone()));
    n.tick(3600.0, all);
    n.prompt(Some(smith));
    assert_eq!(ids(&n, Lane::Prompt).len(), 1);
    n.prompt(None);
    assert!(ids(&n, Lane::Prompt).is_empty());
}

#[test]
fn a_lesson_stays_until_done_or_twenty_seconds_and_does_not_come_back() {
    let mut n = Notices::default();
    n.teach(Some(("guard", "Hold {k.guard} to guard.".to_string())));
    assert_eq!(n.teaching(), Some("guard"));
    // Said every frame, it is one lesson on one clock.
    for _ in 0..19 {
        n.teach(Some(("guard", "Hold {k.guard} to guard.".to_string())));
        n.tick(1.0, all);
    }
    assert_eq!(n.teaching(), Some("guard"));
    n.tick(1.5, all);
    assert_eq!(n.teaching(), None);
    // Its time ran out: saying it again does not bring it back; another lesson shows.
    n.teach(Some(("guard", "Hold {k.guard} to guard.".to_string())));
    assert_eq!(n.teaching(), None);
    n.teach(Some(("rest", "Sit.".to_string())));
    assert_eq!(n.teaching(), Some("rest"));
    // Done: it goes at once.
    n.teach(None);
    assert_eq!(n.teaching(), None);
}

#[test]
fn nothing_cuts_a_card_and_the_most_urgent_is_next() {
    let mut n = Notices::default();
    let result = n.card("result.gate", CARD_RESULT, "The Gate: done");
    assert_eq!(n.card_up(), Some(result));
    let death = n.card("death", CARD_DEATH, "You died.");
    let rite = n.card("rite", CARD_RITE, "");
    assert_eq!(n.card("death", CARD_DEATH, "You died."), death);
    assert_eq!(
        n.card_up(),
        Some(result),
        "a card is not cut by a higher one"
    );
    // Under a card the other lanes stand still and show nothing new.
    n.toast("loot", Tone::Good, w(W::UiStallBought));
    let mut canvas = Recorder::with_bundle(1920.0, 1080.0);
    let (state, card) = lanes_on(&mut canvas, &mut n, &open(1.0), false);
    assert_eq!(card.map(|c| c.0), Some(result));
    assert!(state.find_id("notice.toast.0").is_none());
    assert!(state.find_id("notice.corner").is_none());
    n.answer(result);
    assert_eq!(n.card_up(), Some(rite));
    n.answer(rite);
    assert_eq!(n.card_up(), Some(death));
    // A card answered before its turn is gone from the line too.
    n.answer(death);
    assert_eq!(n.card_up(), None);
    let (state, card) = lanes_on(&mut canvas, &mut n, &open(2.0), false);
    assert!(card.is_none());
    assert!(state.find_id("notice.toast.0").is_some());
    assert_eq!(
        n.take_said(),
        ["The Gate: done", "You died.", w(W::UiStallBought)]
    );
}

#[test]
fn what_is_shown_is_written_to_the_chat_log_once() {
    let mut n = Notices::default();
    sample(&mut n);
    let mut canvas = Recorder::with_bundle(1920.0, 1080.0);
    lanes_on(&mut canvas, &mut n, &open(0.0), false);
    lanes_on(&mut canvas, &mut n, &open(0.1), false);
    let said = n.take_said();
    assert_eq!(said.len(), 4, "{said:?}");
    assert!(said.iter().any(|l| l == w(W::UiStallBought)));
    assert!(said.iter().any(|l| l == "+12 Mender"));
    // A lesson is no event and a prompt is of the moment: neither has a line.
    assert!(!said.iter().any(|l| l.contains("Tap ")), "{said:?}");
    assert!(!said.iter().any(|l| l.contains(w(W::PersonSmithPrompt))));
    assert!(said.iter().any(|l| l.starts_with("Sweep")), "{said:?}");
}

#[test]
fn nothing_is_said_before_the_body_is_in_the_world() {
    let mut n = Notices::default();
    sample(&mut n);
    let mut canvas = Recorder::with_bundle(1280.0, 720.0);
    let away = Frame {
        playing: false,
        ..open(0.0)
    };
    let (state, _) = lanes_on(&mut canvas, &mut n, &away, false);
    assert!(state.seen.is_empty(), "{:?}", state.seen);
    assert!(state.find_id("game.zone").is_none());
    // The clocks stood still: a minute later everything is still to come.
    let later = Frame {
        playing: false,
        ..open(60.0)
    };
    lanes_on(&mut canvas, &mut n, &later, false);
    let (state, _) = lanes_on(&mut canvas, &mut n, &open(60.1), false);
    // (In a frame this low the news, first of the toasts' lane, has the third toast's room.)
    for id in [
        "notice.banner",
        "notice.teach",
        "notice.prompt",
        "notice.toast.1",
    ] {
        assert!(state.find_id(id).is_some(), "{id} is not drawn");
    }
    // With a window over the game only a card would be drawn; with the chat line open,
    // no prompt and no corner plate (the keys are text).
    let covered = Frame {
        covered: true,
        ..open(60.2)
    };
    let (state, _) = lanes_on(&mut canvas, &mut n, &covered, false);
    let drawn: Vec<_> = state.seen.iter().filter(|s| !s.text.is_empty()).collect();
    // (Where the body is stays on the record under a window: it is not drawn.)
    assert_eq!(drawn.len(), 1, "{drawn:?}");
    assert_eq!(
        state.find_id("game.zone").map(|z| z.text.as_str()),
        Some("Town")
    );
    let typing = Frame {
        typing: true,
        ..open(60.3)
    };
    let (state, _) = lanes_on(&mut canvas, &mut n, &typing, false);
    assert!(state.find_id("notice.prompt").is_none());
    assert!(state.find_id("notice.toast.0").is_some());
}

/// Where the mockups have the HUD's plates (05 and 06 and their 720p proofs), in pixels:
/// the own plate with the squad under it, the tracker in a fight, the hotbar with its
/// names. The lanes keep clear of them.
fn hud_plates(size: (f32, f32), s: f32) -> [(&'static str, Rect); 3] {
    let (w, h) = size;
    let narrow = w < 760.0 * s;
    let tracker_w = if narrow { 190.0 } else { 200.0 } * s;
    let bar_w = (if narrow { 7.0 * 52.0 } else { 7.0 * 60.0 }) * s;
    [
        (
            "the own plate",
            Rect::new(10.0 * s, 10.0 * s, 218.0 * s, 70.0 * s),
        ),
        (
            "the tracker",
            Rect::new(w - 10.0 * s - tracker_w, 10.0 * s, tracker_w, 132.0 * s),
        ),
        (
            "the hotbar",
            Rect::new((w - bar_w) * 0.5, h - 85.0 * s, bar_w, 85.0 * s),
        ),
    ]
}

fn apart(a: &Rect, b: &Rect) -> bool {
    a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y
}

#[test]
fn the_lanes_fit_every_frame_and_keep_clear_of_the_hud_and_of_each_other() {
    for (size, touch) in SIZES
        .map(|s| (s, false))
        .into_iter()
        .chain([((1560.0, 720.0), true)])
    {
        let mut n = Notices::default();
        sample(&mut n);
        let mut canvas = Recorder::with_bundle(size.0, size.1);
        // The log full of the game's own lines, on its plate.
        let mut chat = crate::menu::Chat::default();
        for _ in 0..8 {
            chat.heard(None, w(W::SaidBagFullText).to_string(), &[]);
        }
        let (state, _) = lanes_and_chat(&mut canvas, &mut n, &open(0.0), touch, Some(&mut chat));
        tidy_in(&canvas, &state, PANEL_HIGH, true);
        assert_contrast(&canvas, "notices", 4.5, &[]);
        let s = scale_for(size, PANEL_HIGH, 0);
        // Each lane by its id and its plate; the chat's is the room the layout gives it.
        let mut lanes: Vec<(String, Rect)> = state
            .seen
            .iter()
            .filter_map(|seen| Some((seen.id.as_ref()?.as_str().to_string(), seen.rect)))
            .collect();
        lanes.push((
            "the chat plate".to_string(),
            HudLayout::of(size, s, touch).chat,
        ));
        let plates = hud_plates(size, s);
        // (A frame of fewer than 640 by 360 dots, 1024 by 600 pixels at two a dot, holds
        // no HUD of the mockups: there the lanes only fit the frame.)
        let whole = size.0 >= 640.0 * s && size.1 >= 360.0 * s;
        for (i, (id, rect)) in lanes.iter().enumerate() {
            for (other, there) in &lanes[..i] {
                assert!(
                    !whole || apart(rect, there),
                    "{size:?}: {id} at {rect:?} is over {other} at {there:?}"
                );
            }
            for (name, plate) in &plates {
                assert!(
                    !whole || apart(rect, plate),
                    "{size:?}: {id} at {rect:?} is over {name} at {plate:?}"
                );
            }
        }
        // Every word and key of a lane stands on the lane's own plate.
        for words in state.seen.iter().filter(|seen| seen.id.is_none()) {
            let r = &words.rect;
            let held = lanes.iter().any(|(_, l)| {
                r.x >= l.x && r.y >= l.y && r.x + r.w <= l.x + l.w && r.y + r.h <= l.y + l.h
            });
            assert!(held, "{size:?}: {:?} at {r:?} is on no lane", words.text);
        }
        // A phone has its buttons at the right edge: no toasts there, and no corner plate.
        let toasts = lanes
            .iter()
            .filter(|(id, _)| id.starts_with("notice.toast"))
            .count();
        // The news is the first of their lane (CLIENT.md 4.7): where the lane is low and a
        // toast is two rows, the third has no room under it for the news's seconds.
        let low = size.0 < 760.0 * s || size.1 < 440.0 * s;
        if touch {
            assert_eq!(toasts, 0, "{size:?}");
        } else if whole && low {
            assert!((2..=3).contains(&toasts), "{size:?}: {toasts}");
        } else if whole {
            assert_eq!(toasts, 3, "{size:?}");
        }
        // And the news is there, at the lane's top and against its right edge, under
        // fingers in the upper middle.
        let news = state.find_id("notice.banner").expect("the news").rect;
        match HudLayout::of(size, s, touch).toasts {
            Some(room) => {
                assert_eq!(news.y, room.y.round(), "{size:?}");
                assert_eq!(news.x + news.w, room.x + room.w, "{size:?}");
            }
            None => assert!(news.x + news.w * 0.5 < size.0 * 0.75, "{size:?}: {news:?}"),
        }
        assert_eq!(
            state.find_id("notice.corner").is_some(),
            !touch && size.0 >= 760.0 * s && size.1 >= 440.0 * s
        );
    }
}

/// CLIENT.md 4.7: the count of what the own hand dealt and healed stands on the foot of the
/// toasts' lane, against its right edge, in the table's words, clear of the HUD's plates and
/// of every other lane at every size; a phone, which has no such lane, has none; and nobody
/// who did not ask for it.
#[test]
fn the_count_stands_on_the_foot_of_the_toasts_lane() {
    let sums = [
        Sum {
            dealt: 1240,
            healed: 310,
        },
        Sum {
            dealt: 58_700,
            healed: 11_200,
        },
    ];
    for (size, touch) in SIZES
        .map(|s| (s, false))
        .into_iter()
        .chain([((1560.0, 720.0), true)])
    {
        let mut n = Notices::default();
        sample(&mut n);
        let mut canvas = Recorder::with_bundle(size.0, size.1);
        let frame = Frame {
            tally: Some(sums),
            ..open(0.0)
        };
        let (state, _) = lanes_on(&mut canvas, &mut n, &frame, touch);
        tidy_in(&canvas, &state, PANEL_HIGH, true);
        let s = scale_for(size, PANEL_HIGH, 0);
        let count = state.find_id("notice.meter");
        let Some(room) = HudLayout::of(size, s, touch).toasts else {
            assert!(count.is_none(), "{size:?}: fingers have no lane for it");
            continue;
        };
        if size.0 < 640.0 * s || size.1 < 360.0 * s {
            continue;
        }
        let count = count.unwrap_or_else(|| panic!("{size:?}: no count"));
        assert_eq!(
            count.text, "Fight 1240 dealt 310 healed Town 58700 dealt 11200 healed",
            "{size:?}"
        );
        let r = count.rect;
        assert_eq!(r.x + r.w, room.x + room.w, "{size:?}");
        assert_eq!(r.y + r.h, (room.y + room.h).round(), "{size:?}");
        for seen in &state.seen {
            let other = seen.id.as_ref().map(|id| id.as_str().to_string());
            if let Some(other) = other.filter(|id| id != "notice.meter" && id != "game.zone") {
                assert!(apart(&r, &seen.rect), "{size:?}: the count is over {other}");
            }
        }
        for (name, plate) in hud_plates(size, s) {
            assert!(apart(&r, &plate), "{size:?}: the count is over {name}");
        }
    }
    let mut n = Notices::default();
    sample(&mut n);
    let mut canvas = Recorder::with_bundle(1920.0, 1080.0);
    let (state, _) = lanes_on(&mut canvas, &mut n, &open(0.0), false);
    assert!(state.find_id("notice.meter").is_none());
}

/// PLAY-C C-31: a visitor stood in a dark room without a word of what it was.
#[test]
fn an_offline_walk_says_what_it_is_and_names_the_way_back() {
    for (size, touch) in SIZES
        .map(|s| (s, false))
        .into_iter()
        .chain([((1560.0, 720.0), true)])
    {
        let mut canvas = Recorder::with_bundle(size.0, size.1);
        let (mut state, input) = (UiState::default(), UiInput::default());
        let mut ui = Ui::begin(&mut canvas, &mut state, &input, "game", PANEL_HIGH);
        ui.touch = touch;
        let at = HudLayout::of(size, ui.scale, touch);
        let hands = if touch {
            Platform::Touch
        } else {
            Platform::Native
        };
        let frame = Frame {
            playing: false,
            platform: hands,
            ..open(0.0)
        };
        super::walk(&mut ui, &at, &frame);
        ui.end();
        tidy_in(&canvas, &state, PANEL_HIGH, true);
        let said = state.find_id("notice.teach").expect("the sentence");
        assert!(said.text.starts_with("You are offline"), "{}", said.text);
        // (Under fingers no key: the word on the button.)
        let key = if touch { "Menu" } else { "Esc" };
        assert!(said.text.ends_with(key), "{}", said.text);
        let r = said.rect;
        assert!(r.x >= 0.0 && r.x + r.w <= size.0, "{size:?}: {r:?}");
    }
}

/// The rooms themselves, not only what this test's sample says in them: a longer line of the
/// zone ran in under the unlock's banner at 1440p.
#[test]
fn the_longest_toast_ends_where_the_banners_room_does() {
    for size in SIZES {
        let s = scale_for(size, PANEL_HIGH, 0);
        let at = HudLayout::of(size, s, false);
        let toasts = at.toasts.unwrap();
        assert!(
            apart(&at.banner, &toasts),
            "{size:?}: banners in {:?}, toasts in {toasts:?}",
            at.banner
        );
        // Still as wide as the tracker over it, and against the same edge.
        assert!(toasts.w >= 190.0 * s, "{size:?}: {toasts:?}");
        assert_eq!(toasts.x + toasts.w, size.0 - 10.0 * s, "{size:?}");
    }
}

#[test]
fn a_notice_that_wraps_keeps_a_sign_between_its_title_and_its_sentence() {
    let line = "Welcome. Now strike the Sparring Master. Nobody in the Yard strikes first.";
    let twice = say(W::UnitTimes, &[("n", 2.into())]);
    let whole = format!("Your first blow{}{line}", w(W::RulesJoin));
    for size in SIZES {
        let said = |n: &mut Notices| {
            let mut canvas = Recorder::with_bundle(size.0, size.1);
            lanes_on(&mut canvas, n, &open(0.0), false);
            let rows: Vec<&str> = canvas.texts.iter().map(|(_, _, t)| t.as_str()).collect();
            rows.join(" ")
        };
        let mut news = Notices::default();
        news.banner("first", Banner::line("Your first blow", line));
        let news = said(&mut news);
        assert!(news.contains(&whole), "{size:?}: {news}");
        let mut toast = Notices::default();
        for _ in 0..2 {
            toast.toast_from("first", Tone::Good, "Your first blow", line);
        }
        let toast = said(&mut toast);
        assert!(
            toast.contains(&format!("{whole} {twice}")),
            "{size:?}: {toast}"
        );
    }
}

#[test]
fn a_prompt_says_the_key_the_name_and_what_it_does() {
    let mut n = Notices::default();
    n.prompt(Some(Prompt {
        action: Action::Use,
        name: String::new(),
        does: say(W::UseStall, &[("name", "Keeper".into())]),
        why_not: None,
    }));
    let mut canvas = Recorder::with_bundle(1920.0, 1080.0);
    let (state, _) = lanes_on(&mut canvas, &mut n, &open(0.0), false);
    let prompt = state.find_id("notice.prompt").expect("the prompt");
    assert_eq!(prompt.text, "Look at Keeper's stall");
    assert!(state.shows("E"), "the key is drawn as a key");
    // Fingers have a button for it: no cap. First person: under the aim itself.
    let (state, _) = lanes_on(&mut canvas, &mut n, &open(0.1), true);
    assert!(!state.shows("E"));
    let at = HudLayout::of((1920.0, 1080.0), 2.0, false);
    assert_eq!(at.first_person().prompt.0, 960.0);
    assert!(at.prompt.0 > 960.0);
    // Where the key would be refused the reason is under it, on the same plate.
    n.prompt(Some(Prompt {
        action: Action::Use,
        name: String::new(),
        does: "Open the chest".into(),
        why_not: Some("Its guards still stand.".into()),
    }));
    let (state, _) = lanes_on(&mut canvas, &mut n, &open(0.2), false);
    let refused = state.find_id("notice.prompt").expect("the prompt");
    assert_eq!(refused.text, "Open the chest");
    let why = state.find_id("notice.prompt.why").expect("the reason");
    assert_eq!(why.text, "Its guards still stand.");
    assert!(state.shows("E"));
    assert!(why.rect.y >= refused.rect.y && refused.rect.h > prompt.rect.h);
    let foot = |r: &crate::ui::Rect| r.y + r.h;
    assert!((foot(&why.rect) - foot(&refused.rect)).abs() <= 4.0);
}

/// A line of the zone's is of the moment: held back by a card for longer than it is true, it
/// is in the log alone. What a player is given is told after the card, however long it was up.
#[test]
fn a_line_of_the_zone_s_does_not_outlive_its_moment_behind_a_card() {
    let mut n = Notices::default();
    let under_a_card = |lane| lane != Lane::Toast;
    n.echo("closes", Tone::Plain, "The Dungeon closes in 10 s.");
    n.toast("coin", Tone::Good, "+2 silver");
    n.tick(3.0, under_a_card);
    n.tick(0.0, all);
    assert_eq!(ids(&n, Lane::Toast).len(), 2);
    n.tick(3.0, under_a_card);
    n.tick(0.0, all);
    assert_eq!(ids(&n, Lane::Toast), [("coin".to_string(), 1)]);
}

/// WORLD.md 16, "A place says its name" (W6's E6): a named place come into is said once in
/// the banner lane and kept in the corner beside the zone; on arriving in a zone only the
/// zone's own banner speaks.
#[test]
fn a_place_come_into_is_named_once_and_kept_in_the_corner() {
    let mut n = Notices::default();
    n.arrive("town", "town", "range");
    n.tick(0.0, all);
    assert_eq!(ids(&n, Lane::Banner), [("place.town".to_string(), 1)]);
    n.tick(PLACE_SECS + 0.1, all);
    n.arrive("town", "town", "yard");
    n.arrive("town", "town", "yard");
    n.tick(0.0, all);
    assert_eq!(ids(&n, Lane::Banner), [("place.yard".to_string(), 1)]);
    let mut canvas = Recorder::with_bundle(1920.0, 1080.0);
    n.tick(PLACE_SECS + 0.1, all);
    let (state, _) = lanes_on(&mut canvas, &mut n, &open(10.0), false);
    let corner = state.find_id("notice.corner").map(|c| c.text.clone());
    assert!(
        corner
            .as_deref()
            .is_some_and(|c| c.starts_with("Town \u{b7} The Yard")),
        "{corner:?}"
    );
    n.arrive("town", "town", "");
    n.tick(0.0, all);
    assert!(ids(&n, Lane::Banner).is_empty(), "leaving says nothing");
}

#[test]
fn a_zone_newly_come_to_is_named_once() {
    let mut n = Notices::default();
    n.arrive("town", "town", "");
    n.arrive("town", "yard", "");
    n.tick(0.0, all);
    assert_eq!(ids(&n, Lane::Banner), [("place.town".to_string(), 1)]);
    let mut canvas = Recorder::with_bundle(1280.0, 720.0);
    let (state, _) = lanes_on(&mut canvas, &mut n, &open(0.0), false);
    assert_eq!(
        state.find_id("notice.banner").map(|b| b.text.as_str()),
        Some("Town")
    );
    assert_eq!(n.take_said(), ["You arrive at the Town."]);
    n.tick(PLACE_SECS + 0.1, all);
    n.arrive("town", "town", "");
    n.tick(0.0, all);
    assert!(ids(&n, Lane::Banner).is_empty());
    n.arrive("dungeon", "dungeon", "");
    n.tick(0.0, all);
    assert_eq!(ids(&n, Lane::Banner), [("place.dungeon".to_string(), 1)]);
    // Left and come back to: it is said again; and a body that arrives at a place of the
    // journey's reads that place's one name, on the sign and in the log.
    n.clear();
    n.take_said();
    n.arrive("town", "yard", "");
    n.tick(0.0, all);
    let (state, _) = lanes_on(&mut canvas, &mut n, &open(30.0), false);
    let sign = state.find_id("notice.banner").map(|b| b.text.as_str());
    assert_eq!(sign, Some("The Yard"));
    assert_eq!(n.take_said(), ["You arrive at the Yard."]);
}

#[test]
fn the_zone_s_own_line_is_a_toast_too_and_is_in_the_log_once() {
    let mut n = Notices::default();
    n.echo("full", Tone::Plain, w(W::SaidBagFullText));
    n.tick(0.0, all);
    assert_eq!(ids(&n, Lane::Toast), [("full".to_string(), 1)]);
    assert!(
        n.take_said().is_empty(),
        "the log has it as the zone said it"
    );
    // What the lanes showed is the game's own line in the log, not the zone's word: a
    // page that shows the zone's answer to its button does not take it for one.
    let mut chat = crate::menu::Chat::default();
    let within = std::time::Duration::from_secs(8);
    chat.told(say(W::NoticeArrive, &[("the", "the Town".into())]));
    assert_eq!(chat.zone_said(within), None);
    chat.heard(None, "not now".into(), &[]);
    chat.told(w(W::UiStallBought).to_string());
    assert_eq!(chat.zone_said(within), Some("not now"));
}

/// A-13: a press of a locked cell is answered over the bar, where the eyes are: one line a
/// press, the next in its place, the lesson behind it with its clock.
#[test]
fn a_press_that_did_nothing_is_answered_in_the_lesson_s_place() {
    for (size, touch) in SIZES
        .map(|s| (s, false))
        .into_iter()
        .chain([((1560.0, 720.0), true)])
    {
        let mut n = Notices::default();
        n.teach(Some(("move", w(W::TeachMoveText).to_string())));
        let mut canvas = Recorder::with_bundle(size.0, size.1);
        let (state, _) = lanes_on(&mut canvas, &mut n, &open(0.0), touch);
        let strip = state.find_id("notice.teach").expect("the lesson").rect;
        n.answer_press("Briar Patch is earned at the Gate.");
        n.answer_press("Illusion Slash is earned at the Gate.");
        let mut canvas = Recorder::with_bundle(size.0, size.1);
        let (state, _) = lanes_on(&mut canvas, &mut n, &open(0.1), touch);
        assert!(
            state.find_id("notice.teach").is_none(),
            "{size:?}: both at once"
        );
        let line = state.find_id("notice.answer").expect("the answer");
        assert_eq!(line.text, "Illusion Slash is earned at the Gate.");
        assert_eq!((line.rect.y, line.rect.h), (strip.y, strip.h), "{size:?}");
        assert!(line.rect.x >= 0.0 && line.rect.x + line.rect.w <= size.0);
        tidy_in(&canvas, &state, crate::ui::PANEL_HIGH, true);
        assert_contrast(&canvas, "the answer", 4.5, &[]);
        // Gone by itself; the lesson had none of that time.
        for frame in 1..30 {
            let mut canvas = Recorder::with_bundle(size.0, size.1);
            lanes_on(&mut canvas, &mut n, &open(0.1 + frame as f32 * 0.1), touch);
        }
        assert!(n.answered().is_none());
        assert_eq!(n.teaching(), Some("move"));
        assert!(n.take_said().is_empty(), "no line of the log");
    }
}
