//! Every screen before the game, whole at every size (CLIENT.md 3): drawn with the
//! committed bundle's faces and skin, inside the frame, nothing cut short, nothing
//! overlapping, no id twice, every word at 4.5 to 1 or better on what it stands on, and
//! every word one a player may read.

use super::*;
use crate::ui::tests::SIZES;
use gm_words::find;

/// A run drawn with the bundle at `size`.
fn at(size: (f32, f32), answers: Vec<Answer>) -> Run {
    let mut run = Run::new(None, answers);
    run.size = size;
    run.bundle = true;
    run
}

/// The screen as it stands is whole; on the skin `tidy` holds every word to 4.5 to 1
/// against what is under it, with no exception here.
fn whole(run: &mut Run) {
    run.tidy();
    if run.touch {
        crate::ui::tests::words_apart(&run.state, "under fingers");
    }
}

/// The longest of everything a person may bring: a name of 24 wide letters.
fn wide_name() -> String {
    "W".repeat(24)
}

#[test]
fn the_title_and_the_login_are_whole_at_every_size() {
    for size in SIZES {
        let mut run = at(
            size,
            vec![refused(HubError::Banned {
                until: 1_793_664_000,
                reason: "a reason as long as a moderator cares to make it, and longer".into(),
            })],
        );
        run.frame(&UiInput::default());
        whole(&mut run);
        run.click("#login.tab.new_account");
        whole(&mut run);
        run.click("#login.submit");
        whole(&mut run);
        run.click("#login.tab.log_in");
        run.field("#login.account", &format!("{}@example.com", "m".repeat(60)));
        run.field("#login.password", "a long password");
        run.click("#login.show_password");
        run.click("#login.submit");
        run.settle();
        assert!(run.front.notice.starts_with("This account is banned"));
        whole(&mut run);
    }
}

/// What a body's skill does is on its card (the playtest of 2026-12-25, A-34: at 1280 by
/// 720 the Thief's said "Fade" and no more).
fn says_its_skill(run: &Run, body: usize, size: (f32, f32)) {
    let pack = pack();
    let key = &pack.abilities[pack.bodies[body].skill as usize].key;
    let line = gm_words::find("ability", key, "line").expect("a line");
    let mut seen = run.state.seen.iter();
    assert!(
        seen.any(|s| s.text.len() > 8 && line.starts_with(&s.text)),
        "{key} at {size:?}: {:?}",
        run.said()
    );
}

#[test]
fn creation_is_whole_at_every_size_for_every_body() {
    let bodies = pack().bodies.len();
    // (And a tablet's, at the scale these screens have there: `ui::front_scale`.)
    let tablet = (2048.0, 1536.0);
    for size in SIZES.into_iter().chain([tablet]) {
        for touch in [false, true] {
            if size == tablet && !touch {
                continue;
            }
            let mut run = at(
                size,
                vec![
                    session(),
                    Ok(PlayerResponse::Characters(Vec::new())),
                    content(),
                ],
            );
            run.touch = touch;
            run.log_in();
            for body in 0..bodies {
                run.front.body = body;
                run.front.screen = Screen::Create(CreateStep::Body);
                run.frame(&UiInput::default());
                whole(&mut run);
                // Where the card has no room for what each thing does, each says it when it
                // is pressed, on a card that is as whole as before; pressed again it goes.
                for what in ["weapon", "off", "skill", "element"] {
                    let id = format!("create.about.{what}");
                    if run.state.find_id(&id).is_none() {
                        continue;
                    }
                    let line = {
                        let (pack, start) = (pack(), pack().bodies[body].start.clone());
                        let skill = &pack.abilities[pack.bodies[body].skill as usize].key;
                        match what {
                            "weapon" => find("item", &start.weapon, "line"),
                            "off" => find("item", &start.off, "line"),
                            "element" => find("body", &pack.bodies[body].key, "element"),
                            _ => find("ability", skill, "line"),
                        }
                        .expect("a thing that answers has an answer")
                    };
                    assert!(!run.reads(line), "{what} of body {body} at {size:?}");
                    run.click(&format!("#{id}"));
                    run.frame(&UiInput::default());
                    whole(&mut run);
                    assert!(run.reads(line), "{line:?}: {:?}", run.said());
                    run.click(&format!("#{id}"));
                    run.frame(&UiInput::default());
                    assert!(!run.reads(line));
                }
                // (Nor is one left that neither says what its body's skill does nor can be asked.)
                if run.state.find_id("create.about.skill").is_none() && size.1 >= 720.0 {
                    says_its_skill(&run, body, size);
                }
                run.click("#create.next");
                for style in ["action", "rpg", "fps"] {
                    run.click(&format!("#create.style.{style}"));
                    whole(&mut run);
                }
                // A card is as much its style as its head is.
                run.click("#create.card.action");
                assert!(run.says("#create.style.action picked"));
                run.click("#create.next");
                whole(&mut run);
            }
        }
    }
}

#[test]
fn the_name_step_is_whole_with_the_longest_name_and_every_verdict() {
    for size in SIZES {
        let mut run = at(
            size,
            vec![
                session(),
                Ok(PlayerResponse::Characters(Vec::new())),
                content(),
                free(),
                Ok(PlayerResponse::Name(NameAnswer::Taken)),
                free(),
                refused(HubError::Full),
            ],
        );
        run.log_in();
        // The soldier in First Person arrives with the most: a row more than the rest.
        run.click("#create.body.soldier");
        run.click("#create.next");
        run.click("#create.style.fps");
        run.click("#create.next");
        // No name yet: Begin is off, with why. The purse is under the skin's coin.
        whole(&mut run);
        assert!(run.says("#create.begin off"));
        assert!(run.state.shows_image("coin_silver"), "{:?}", run.said());
        run.field("#create.name", &wide_name());
        run.settle();
        assert_eq!(run.front.verdict(), name::Verdict::Free);
        whole(&mut run);
        run.field("#create.name", "W");
        assert!(run.reads("No more fits: 24 characters at most"));
        whole(&mut run);
        run.key(Key::Backspace);
        run.settle();
        assert_eq!(run.front.verdict(), name::Verdict::Taken);
        whole(&mut run);
        // A fault of two lines, and the hub's own refusal of the character.
        run.field("#create.name", "!");
        whole(&mut run);
        run.key(Key::Backspace);
        run.key(Key::Backspace);
        run.settle();
        run.click("#create.begin");
        run.settle();
        assert_eq!(run.front.notice, "An account holds ten characters.");
        whole(&mut run);
    }
}

#[test]
fn the_characters_and_the_way_in_are_whole_at_every_size() {
    for size in SIZES {
        let wide = wide_name();
        let ten: Vec<CharacterSummary> = (0..10)
            .map(|i| {
                let mut c = character(i, &format!("{wide}{i}")[1..], Some("town"));
                c.journey.passed = pack()
                    .stages
                    .iter()
                    .take(i as usize)
                    .map(|s| s.trial.clone())
                    .collect();
                c.journey.bound = i == 9;
                c
            })
            .collect();
        let mut run = at(
            size,
            vec![
                session(),
                Ok(PlayerResponse::Characters(ten)),
                content(),
                refused(HubError::Busy),
                Ok(PlayerResponse::Ticket(ticket("town", 3))),
            ],
        );
        // A phone's frame is a finger's.
        run.touch = size == (1560.0, 720.0);
        run.log_in();
        assert_eq!(run.front.screen, Screen::Characters);
        for _ in 0..10 {
            whole(&mut run);
            run.key(Key::Right);
        }
        // One that another window plays: what is said of it is one line of the strip.
        let was = run.front.characters[0].location.clone();
        run.front.characters[0].location = LocationSummary::Zone("town".into());
        whole(&mut run);
        assert!(run.on("roster.play") && run.says("Play here instead"));
        let line = gm_words::w(gm_words::W::UiCharactersElsewhere);
        assert!(
            run.says(line),
            "cut or wrapped at {size:?}: {:?}",
            run.said()
        );
        run.front.characters[0].location = was;
        run.frame(&UiInput::default());
        // The way in is waited for, with what is waited for said; then the zone.
        run.click("#roster.play");
        run.frame(&UiInput::default());
        whole(&mut run);
        for _ in 0..200 {
            if run.front.screen == Screen::Entering {
                break;
            }
            run.settle();
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert_eq!(run.front.screen, Screen::Entering);
        run.frame(&UiInput::default());
        whole(&mut run);
    }
}

#[test]
fn an_account_with_one_character_and_the_command_line_are_whole() {
    for size in SIZES {
        let mut run = at(
            size,
            vec![
                session(),
                Ok(PlayerResponse::Characters(vec![character(
                    5, "Aldric", None,
                )])),
                content(),
            ],
        );
        run.log_in();
        whole(&mut run);
        // Nobody clicking: one line says what is waited for.
        let auto = Auto {
            email: "bot@example.com".into(),
            password: "a long password".into(),
            character: "Aldric".into(),
            ..Auto::default()
        };
        let mut run = Run::new(Some(auto), Vec::new());
        run.size = size;
        run.bundle = true;
        run.hub.slow.set(true);
        run.front = Front::new(
            Box::new(run.hub.clone()),
            String::new(),
            String::new(),
            run.front.auto.clone(),
        );
        run.frame(&UiInput::default());
        whole(&mut run);
    }
}
