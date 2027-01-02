//! Creation in three steps (CLIENT.md 4.3): what each step says and asks, and what Begin
//! sends.

use super::*;
use gm_core::build::BodyDef;

/// A person with a new account, at the first step of creation.
fn newcomer(then: Vec<Answer>) -> Run {
    Run::logged_in(Vec::new(), then)
}

fn made(id: i64, name: &str) -> Answer {
    Ok(PlayerResponse::Character(character(id, name, None)))
}

/// Pick a body on the first step: its face in the row and, for a man (BODIES.md 6.10),
/// the switch over the body on the stage.
fn pick(run: &mut Run, pack: &ContentPack, body: &BodyDef) {
    let face = body.man_of.map_or(body, |hers| &pack.bodies[hers as usize]);
    run.click(&format!("#create.body.{}", face.key));
    if body.man_of.is_some() {
        run.click("#create.form.man");
    }
}

/// The bodies that have a face in the row, and with each the man behind it.
fn row(pack: &ContentPack) -> Vec<(&BodyDef, Option<&BodyDef>)> {
    (0..pack.bodies.len() as u16)
        .filter(|&i| pack.bodies[i as usize].man_of.is_none())
        .map(|i| {
            let man = pack.man(i).map(|m| &pack.bodies[m as usize]);
            (&pack.bodies[i as usize], man)
        })
        .collect()
}

#[test]
fn the_steps_open_with_their_lead_button_lit_and_begin_waits_for_a_name() {
    let mut run = newcomer(vec![free()]);
    // Who are you? A body is picked as the screen opens, and Next leads on.
    assert_eq!(run.front.screen, Screen::Create(CreateStep::Body));
    assert!(run.on("create.next"), "{}", run.state.dump());
    assert!(run.says("#create.body.brute picked"));
    assert_eq!(run.state.focus(), Some("create.next"));
    run.tidy();
    // How do you play? The body's own style is picked, and Next leads on.
    assert_eq!(run.key(Key::Enter), Action::None);
    assert_eq!(run.front.screen, Screen::Create(CreateStep::Style));
    assert!(run.on("create.next"), "{}", run.state.dump());
    assert!(run.says("#create.style.action picked"));
    run.tidy();
    // Your name: the field has the keyboard. Gold says "go", so Begin is off until there
    // is a name to send, and says why; Enter sends nothing either.
    run.key(Key::Enter);
    assert_eq!(run.front.screen, Screen::Create(CreateStep::Name));
    assert_eq!(run.state.focus(), Some("create.name"));
    assert!(run.says("#create.begin off"), "{}", run.state.dump());
    assert!(
        run.says("Begin (off: Type a name first.)"),
        "{:?}",
        run.said()
    );
    run.tidy();
    run.key(Key::Enter);
    assert!(
        run.hub
            .asked()
            .iter()
            .all(|r| !matches!(r, PlayerRequest::CreateCharacter { .. }))
    );
    // With a name the hub calls free, it is lit.
    run.field("#create.name", "Vesna");
    run.settle();
    assert!(run.on("create.begin"), "{}", run.state.dump());
    run.tidy();
}

#[test]
fn back_and_next_keep_what_was_chosen_and_escape_is_back() {
    let mut run = newcomer(vec![free()]);
    run.click("#create.body.elder");
    assert!(run.says("#create.body.elder picked"));
    // (A click on a face gives the keyboard back to Next: Enter leads on.)
    assert_eq!(run.state.focus(), Some("create.next"));
    run.key(Key::Enter);
    // The elder's own style is Classic; another is picked.
    assert!(run.says("#create.style.rpg picked"), "{}", run.state.dump());
    run.click("#create.style.fps");
    assert!(run.says("#create.style.fps picked"));
    run.click("#create.next");
    run.field("#create.name", "Vesna");
    run.settle();
    // Back twice, by the button and by Escape: everything is as it was left.
    run.click("#create.back");
    assert_eq!(run.front.screen, Screen::Create(CreateStep::Style));
    assert!(run.says("#create.style.fps picked"));
    run.key(Key::Escape);
    assert_eq!(run.front.screen, Screen::Create(CreateStep::Body));
    assert!(run.says("#create.body.elder picked"));
    run.click("#create.next");
    run.click("#create.next");
    assert!(run.says("Name: Vesna"), "{:?}", run.said());
    // An account with no character has nowhere to go back to from the first step but
    // out: Escape does nothing there, and the button logs out.
    run.key(Key::Escape);
    run.key(Key::Escape);
    assert_eq!(run.front.screen, Screen::Create(CreateStep::Body));
    run.key(Key::Escape);
    assert_eq!(run.front.screen, Screen::Create(CreateStep::Body));
    assert!(run.says("no #create.back"));
    run.hub.then(Ok(PlayerResponse::Ok));
    assert_eq!(run.click("#create.log_out"), Action::Session(None));
    assert_eq!(run.front.screen, Screen::Login);
}

/// The playtest of 2026-12-25 (A-33): the steps at the top look like a way back and were
/// none. A done one leads back to it with everything chosen kept; one to come is off.
#[test]
fn a_done_step_leads_back_to_it_and_one_to_come_does_not_lead_on() {
    let mut run = newcomer(vec![free()]);
    run.click("#create.body.thief");
    assert!(run.says("#create.steps.1 off") && run.says("#create.steps.2 off"));
    run.click("#create.next");
    run.click("#create.style.fps");
    run.click("#create.next");
    run.field("#create.name", "Vesna");
    run.settle();
    assert!(run.says("#create.steps.2 picked"));
    run.click("#create.steps.0");
    assert_eq!(run.front.screen, Screen::Create(CreateStep::Body));
    assert!(run.says("#create.body.thief picked"), "{:?}", run.said());
    run.click("#create.body.brute");
    run.click("#create.next");
    assert!(run.says("#create.style.fps picked"), "{:?}", run.said());
    run.click("#create.next");
    assert_eq!(run.front.name, "Vesna");
    run.click("#create.steps.1");
    assert_eq!(run.front.screen, Screen::Create(CreateStep::Style));
}

/// A-34 of the same: on every card the words of the rows stand in one column, beside the keys
/// or under them, at every size.
#[test]
fn the_words_of_a_style_s_keys_stand_in_one_column() {
    for size in crate::ui::tests::SIZES {
        let mut run = newcomer(Vec::new());
        (run.size, run.bundle) = (size, true);
        run.frame(&UiInput::default());
        run.click("#create.next");
        run.frame(&UiInput::default());
        for mode in [Mode::Action, Mode::Rpg, Mode::Fps] {
            let card = run.state.find_id(&format!("create.card.{}", key_of(mode)));
            let card = card.expect("a card").rect;
            let inside = |s: &&crate::ui::Seen| {
                s.rect.x >= card.x && s.rect.x + s.rect.w <= card.x + card.w + 0.5
            };
            // (Three rows of each begin with the table's own word; the fourth with a skill's.)
            let rows = match mode {
                Mode::Action => [
                    W::UiCreateStyleRowsAction0,
                    W::UiCreateStyleRowsAction1,
                    W::UiCreateStyleRowsAction2,
                ],
                Mode::Rpg => [
                    W::UiCreateStyleRowsRpg0,
                    W::UiCreateStyleRowsRpg1,
                    W::UiCreateStyleRowsRpg3,
                ],
                Mode::Fps => [
                    W::UiCreateStyleRowsFps0,
                    W::UiCreateStyleNoScope,
                    W::UiCreateStyleRowsFps0,
                ],
            };
            let starts = rows.map(|row| {
                let first = gm_words::w(row).split(' ').next().expect("a word");
                let mut seen = run.state.seen.iter().filter(inside);
                let seen = seen.find(|s| s.text.starts_with(first) && s.rect.y > card.y + 40.0);
                seen.unwrap_or_else(|| panic!("{size:?}: {first:?}")).rect.x
            });
            assert!(
                starts.iter().all(|x| *x == starts[0]),
                "{size:?} {mode:?}: {starts:?}"
            );
        }
    }
}

#[test]
fn with_the_keyboard_alone_every_row_has_its_keys_and_names_no_mouse() {
    let walk = ["W", "A", "S", "D"];
    for size in crate::ui::tests::SIZES {
        crate::keys::set_keyboard_only(true);
        let mut run = newcomer(Vec::new());
        (run.size, run.bundle) = (size, true);
        run.frame(&UiInput::default());
        run.click("#create.next");
        run.frame(&UiInput::default());
        run.tidy();
        let said = run.said().join("\n");
        for mouse in ["ouse", "LMB", "RMB", "drag", "Wheel", "lick", "zoom"] {
            assert!(!said.contains(mouse), "{size:?}: {mouse} in {said}");
        }
        for (mode, line) in [
            (Mode::Action, "The arrow keys aim, 1 and 2 strike."),
            (Mode::Rpg, "Tab picks an enemy, 1 walks up and strikes"),
            (Mode::Fps, "Through your character's eyes."),
        ] {
            let card = run.state.find_id(&format!("create.card.{}", key_of(mode)));
            let card = card.expect("a card").rect;
            let inside = |s: &&crate::ui::Seen| {
                s.id.is_none() && s.rect.x >= card.x && s.rect.x < card.x + card.w
            };
            let seen: Vec<&crate::ui::Seen> = run.state.seen.iter().filter(inside).collect();
            let words = seen
                .iter()
                .map(|s| s.text.as_str())
                .collect::<Vec<_>>()
                .join(" ");
            assert!(words.contains(line), "{size:?} {mode:?}: {words}");
            let caps: Vec<&str> = seen
                .iter()
                .filter(|s| s.kind == crate::ui::SeenKind::Label && s.text.len() <= 6)
                .inspect(|s| {
                    let (right, foot) = (s.rect.x + s.rect.w, s.rect.y + s.rect.h);
                    let fits = right <= card.x + card.w && foot <= card.y + card.h;
                    assert!(fits, "{size:?} {mode:?}: {} is out of its card", s.text);
                })
                .map(|s| s.text.as_str())
                .collect();
            let has = |want: &[&str]| caps.windows(want.len()).any(|c| c == want);
            assert!(
                has(&walk) && has(&["Arrows"]),
                "{size:?} {mode:?}: {caps:?}"
            );
            if mode == Mode::Rpg {
                assert!(has(&["W", "A", "S", "D", "Tab", "1"]), "{caps:?}");
            }
        }
    }
    crate::keys::set_keyboard_only(false);
}

fn key_of(mode: Mode) -> &'static str {
    match mode {
        Mode::Action => "action",
        Mode::Rpg => "rpg",
        Mode::Fps => "fps",
    }
}

#[test]
fn the_body_step_says_who_in_words_and_no_number() {
    let mut run = newcomer(vec![]);
    let pack = pack();
    // Every face of the row, and behind four of them the man (BODIES.md 6.10).
    let forms = row(&pack)
        .into_iter()
        .enumerate()
        .flat_map(|(i, (woman, man))| {
            [Some((i, woman, woman)), man.map(|m| (i, woman, m))]
                .into_iter()
                .flatten()
        });
    for (i, face, body) in forms {
        if body.man_of.is_some() {
            run.click("#create.form.man");
        } else if i > 0 {
            run.key(Key::Right);
        }
        assert!(
            run.says(&format!("#create.body.{} picked", face.key)),
            "{}",
            run.state.dump()
        );
        // Its name, what it holds by the table's names, its own skill.
        let weapon = crate::words::item_name(&body.start.weapon);
        let skill = &pack.abilities[body.skill as usize];
        let skill = crate::words::ability_name(&skill.key, &skill.ability.name);
        for says in [body.name.clone(), weapon, format!("Body skill: {skill}")] {
            assert!(
                run.says(&says),
                "{}: {says:?} not in {:?}",
                body.key,
                run.said()
            );
        }
        if !body.start.off.is_empty() {
            let off = crate::words::item_name(&body.start.off);
            assert!(run.says(&off), "{}: {off:?}", body.key);
        }
        // Five attributes by their names, each with its pips from the floor.
        for (key, floor) in ["str", "agi", "con", "int", "spr"]
            .iter()
            .zip(body.floors.as_array())
        {
            let name = gm_words::find("attribute", key, "name").unwrap();
            assert!(run.says(name), "{name}");
            let pips = format!("pips/{}/5", stage::pips_of(floor));
            assert!(run.state.shows_image(&pips), "{}: {pips}", body.key);
        }
        // No number of the engine, no frame, no group, no style on this step.
        for seen in &run.state.seen {
            let text = seen.text.as_str();
            // (The steps at the top are numbered, and a picture's key is no word.)
            let step = seen
                .id
                .as_ref()
                .is_some_and(|id| id.as_str().starts_with("create.steps"));
            let bare = step || text.starts_with("pips/");
            assert!(
                bare || !text.chars().any(|c| c.is_ascii_digit()),
                "{}: a number on the body step: {text:?}",
                body.key
            );
            for word in ["colossus", "infiltrator", "melee", "Action", "Classic"] {
                assert!(!text.contains(word), "{}: {text:?}", body.key);
            }
        }
        run.tidy();
    }
    // Round the end, and back by the other arrow.
    run.key(Key::Right);
    assert!(run.says("#create.body.brute picked"));
    run.key(Key::Left);
    assert!(run.says("#create.body.thief picked"));
}

#[test]
fn pips_follow_the_floors() {
    let lit: Vec<usize> = (3..=9).map(stage::pips_of).collect();
    assert_eq!(lit, [1, 2, 3, 3, 4, 4, 5]);
    assert_eq!(stage::level(1), "Weak");
    assert_eq!(stage::level(5), "Great");
}

/// What a new character wears and carries, as the hub's grant gives it
/// (`gm-hub/tests/starter.rs`, `TABLE`, whose rows these are): in the plain styles the
/// body's own things in its hands; in First Person its own weapon where that shoots,
/// else the musket, and the other one carried.
const GRANTED: [Granted; 8] = [
    ("brute", &["greataxe"], &["musket"], &["greataxe"]),
    ("veteran", &["crossbow"], &["crossbow"], &["musket"]),
    (
        "soldier",
        &["sword", "shield"],
        &["musket", "shield"],
        &["sword"],
    ),
    ("huntress", &["bow"], &["bow"], &["musket"]),
    ("sorceress", &["staff"], &["staff"], &["musket"]),
    ("elder", &["wand", "focus"], &["wand", "focus"], &["musket"]),
    ("whelp", &["spear"], &["musket"], &["spear"]),
    ("thief", &["dagger"], &["musket"], &["dagger"]),
];

#[test]
fn the_stage_draws_nothing_beside_a_weapon_that_needs_both_hands() {
    let hands = |run: &Run| MANIFEST.with(|m| run.front.hands(Looks(Some(m))).map(str::to_string));
    let mut run = newcomer(vec![]);
    run.click("#create.body.soldier");
    run.click("#create.next");
    run.click("#create.style.action");
    assert_eq!(hands(&run), ["sword", "shield"]);
    run.click("#create.style.fps");
    assert_eq!(hands(&run), ["musket", ""]);
    assert!(run.reads("In hand: Musket and Shield."), "{:?}", run.said());
    run.click("#create.next");
    assert_eq!(hands(&run), ["musket", ""]);

    let mut gunner = character(1, "Aldric", None);
    gunner.build.mode = Mode::Fps;
    for (right, left, seen) in [
        ("musket", "shield", ["musket", ""]),
        ("musket", "pistol", ["musket", ""]),
        ("wand", "pistol", ["wand", ""]),
        ("wand", "shield", ["wand", "shield"]),
        ("", "pistol", ["", "pistol"]),
    ] {
        (gunner.worn[0], gunner.worn[1]) = (right.into(), left.into());
        let run = Run::logged_in(vec![gunner.clone(), character(2, "Berta", None)], vec![]);
        assert_eq!(hands(&run), seen, "{right}, {left}");
    }
    let run = Run::logged_in(vec![character(2, "Berta", None)], vec![]);
    assert_eq!(hands(&run), ["sword", "shield"]);
}

#[test]
fn the_stage_dresses_the_left_hand_as_the_zone_does() {
    let dir = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content"));
    let pack = gm_content::load_dir(dir, TickRate::COMBAT).expect("the content");
    let looks = gm_content::looks::Looks::load_dir(dir).expect("the looks");
    let elder = pack.body("elder").expect("an elder");
    let body = &pack.bodies[elder as usize];
    let build = Build::of_body(
        &pack,
        elder,
        Mode::Fps,
        body.suggested,
        gm_core::matrix::Aspects::one(body.element.expect("an element")),
        Vec::new(),
    )
    .expect("a build");
    let arms = || looks.templates.iter().filter(|t| t.kind == "weapon");
    let mut empty = 0;
    MANIFEST.with(|m| {
        let stage = Looks(Some(m));
        for hand in arms().filter(|t| stage.shoots(&pack, &t.key)) {
            for off in arms().filter(|t| t.held != "two") {
                let mut worn = vec![String::new(); PLACES];
                (worn[0], worn[1]) = (hand.key.clone(), off.key.clone());
                let in_hand = gm_content::worn::worn_of(&looks, &pack, &build, &worn).primary;
                let zone = gm_content::worn::left_beside(&looks, &pack, in_hand, &off.key);
                let here = stage.left_beside(Some(&pack), Mode::Fps, &hand.key, &off.key);
                let bare = here.is_empty();
                assert_eq!(
                    bare,
                    zone == gm_content::looks::NONE,
                    "{} beside {}",
                    off.key,
                    hand.key
                );
                empty += usize::from(bare);
            }
        }
    });
    assert!(empty > 0);
}

/// A body's key, what it holds in the plain styles, what it holds in First Person, and
/// what it then carries and does not hold.
type Granted = (
    &'static str,
    &'static [&'static str],
    &'static [&'static str],
    &'static [&'static str],
);

#[test]
fn what_a_body_arrives_with_is_what_the_hub_grants() {
    let pack = pack();
    assert_eq!(row(&pack).len(), GRANTED.len());
    // (A man arrives with what his woman does: BODIES.md 6.10.)
    let both = GRANTED.into_iter().flat_map(|granted| {
        let woman = pack.body(granted.0).expect(granted.0);
        [Some(woman), pack.man(woman)]
            .into_iter()
            .flatten()
            .map(move |body| (body, granted))
    });
    for (body, (_, plain, gun, carried)) in both {
        let body = &pack.bodies[body as usize];
        let key = body.key.as_str();
        for mode in [Mode::Action, Mode::Rpg, Mode::Fps] {
            let a = MANIFEST.with(|m| Arrival::of(&pack, body, mode, Looks(Some(m))));
            let held: Vec<&str> = [a.hand.as_str(), a.off.as_str()]
                .into_iter()
                .filter(|t| !t.is_empty())
                .collect();
            let fps = mode == Mode::Fps;
            assert_eq!(held, if fps { gun } else { plain }, "{key} in {mode:?}");
            let none: &[&str] = &[];
            assert_eq!(
                a.carried,
                if fps { carried } else { none },
                "{key} in {mode:?}"
            );
            assert_eq!(a.kits, Some(("kit".into(), 3)));
            assert_eq!(
                a.shot,
                fps.then(|| ("ball".into(), 30)),
                "{key} in {mode:?}"
            );
            assert_eq!(a.purse, 20);
        }
    }
}

/// The cards say what `BodyDef::start` and the pack's `start` say, by the table's names:
/// another purse, another count of bandages and of shot are another card.
#[test]
fn the_cards_read_the_start_from_the_pack() {
    let mut served = pack();
    served.start.purse = 55;
    served.start.kits = 4;
    served.start.fps_rounds = 12;
    let mut run = Run::new(
        None,
        vec![
            session(),
            Ok(PlayerResponse::Characters(Vec::new())),
            Ok(PlayerResponse::Content {
                pack: served,
                blurbs: Vec::new(),
            }),
            free(),
        ],
    );
    run.log_in();
    run.click("#create.body.soldier");
    run.click("#create.next");
    // The three cards: what is in hand in each style, and where the other thing is.
    for says in [
        "In hand: Sword and Shield.",
        "In hand: Musket and Shield.",
        "These hands take only what shoots: your Sword waits in your inventory, with Musket Ball ×12.",
    ] {
        assert!(run.reads(says), "{says:?} not in {:?}", run.said());
    }
    run.click("#create.style.fps");
    run.click("#create.next");
    for says in [
        "Musket",
        "Shield",
        "Sword",
        "Bandage ×4",
        "Musket Ball ×12",
        "55 silver",
    ] {
        assert!(run.says(says), "{says:?} not in {:?}", run.said());
    }
    run.tidy();
    // In a plain style: no firearm, no shot.
    run.click("#create.back");
    run.click("#create.style.rpg");
    run.click("#create.next");
    assert!(!run.says("Musket"), "{:?}", run.said());
    assert!(run.says("Bandage ×4") && run.says("55 silver"));
}

#[test]
fn the_body_on_the_stage_wears_what_the_picked_body_and_style_start_with() {
    let mut run = newcomer(vec![]);
    let hands = |run: &Run| {
        let (build, _, worn) = run.front.shown().expect("a body is shown");
        let worn = worn.expect("with what it wears");
        (build.body, build.mode, worn[0].clone(), worn[1].clone())
    };
    run.click("#create.body.soldier");
    let soldier = pack().body("soldier");
    assert_eq!(
        hands(&run),
        (soldier, Mode::Action, "sword".into(), "shield".into())
    );
    // First Person puts the musket in the hand; going back takes it out again.
    run.click("#create.next");
    run.click("#create.style.fps");
    run.click("#create.back");
    assert_eq!(
        hands(&run),
        (soldier, Mode::Fps, "musket".into(), "shield".into())
    );
    run.click("#create.next");
    run.click("#create.style.action");
    run.click("#create.back");
    assert_eq!(
        hands(&run),
        (soldier, Mode::Action, "sword".into(), "shield".into())
    );
    // Another body: its own things, and nothing of the soldier's.
    run.click("#create.body.whelp");
    let whelp = pack().body("whelp");
    assert_eq!(
        hands(&run),
        (whelp, Mode::Action, "spear".into(), String::new())
    );
}

#[test]
fn a_touch_device_is_offered_classic_first_and_the_others_say_why() {
    let mut run = newcomer(vec![]);
    run.touch = true;
    run.frame(&UiInput::default());
    run.click("#create.next");
    assert!(run.says("#create.style.rpg picked"), "{}", run.state.dump());
    let order: Vec<&str> = run
        .state
        .seen
        .iter()
        .filter_map(|s| s.id.as_ref().map(|i| i.as_str()))
        .filter(|id| id.starts_with("create.style."))
        .collect();
    assert_eq!(
        order,
        [
            "create.style.rpg",
            "create.style.action",
            "create.style.fps"
        ]
    );
    let why = w(W::UiCreateStyleTouch);
    let times = run.said().iter().filter(|t| *t == why).count();
    assert_eq!(times, 2, "{:?}", run.said());
    run.tidy();
}

#[test]
fn a_letter_the_name_has_no_room_for_is_said() {
    let full = "No more fits: 24 characters at most, and a letter with a mark counts for two.";
    let mut run = newcomer(vec![]);
    run.click("#create.next");
    run.click("#create.next");
    assert!(run.reads("A letter with a mark counts for two."));
    for c in "Đurđica Šćepanović".chars() {
        run.field("#create.name", &c.to_string());
    }
    assert_eq!(run.front.name, "Đurđica Šćepanović");
    assert!(!run.reads(full), "{:?}", run.said());
    run.field("#create.name", "Ž");
    assert_eq!(run.front.name, "Đurđica Šćepanović");
    assert!(run.reads(full), "{:?}", run.said());
    run.field("#create.name", "a");
    assert_eq!(run.front.name, "Đurđica Šćepanovića");
    assert!(!run.reads(full), "{:?}", run.said());
    run.field("#create.name", "a");
    assert!(run.reads(full), "{:?}", run.said());
    run.click("#create.back");
    run.click("#create.next");
    assert!(!run.reads(full), "{:?}", run.said());
    run.key(Key::Backspace);
    assert!(!run.reads(full), "{:?}", run.said());
}

#[test]
fn the_name_is_checked_as_it_is_typed() {
    let mut run = newcomer(vec![]);
    run.click("#create.next");
    run.click("#create.next");
    assert_eq!(run.front.screen, Screen::Create(CreateStep::Name));
    // What the hub's own rule refuses is said at once, and the hub is not asked.
    run.field("#create.name", "A");
    assert!(
        run.says("A name needs at least 2 characters."),
        "{:?}",
        run.said()
    );
    run.field("#create.name", "ldric!");
    let fault = "Letters, digits, and single spaces, hyphens or apostrophes between them.";
    assert!(run.reads(fault), "{:?}", run.said());
    assert!(
        run.hub
            .asked()
            .iter()
            .all(|r| !matches!(r, PlayerRequest::NameFree { .. }))
    );
    // A sound name is asked about, by the name the hub would take.
    run.hub.then(Ok(PlayerResponse::Name(NameAnswer::Taken)));
    run.key(Key::Backspace);
    run.settle();
    assert!(matches!(
        run.hub.asked().last(),
        Some(PlayerRequest::NameFree { session: S, name }) if name == "Aldric"
    ));
    assert!(run.says("That name is taken."), "{:?}", run.said());
    // Begin is off for a name the hub has called taken, and says so; Enter sends nothing.
    assert!(
        run.says("Begin (off: That name is taken.)"),
        "{:?}",
        run.said()
    );
    run.key(Key::Enter);
    assert!(
        run.hub
            .asked()
            .iter()
            .all(|r| !matches!(r, PlayerRequest::CreateCharacter { .. }))
    );
    // Another letter is another name: asked again, and free.
    run.hub.then(free());
    run.field("#create.name", "a");
    run.settle();
    assert!(run.says("Aldrica is free."), "{:?}", run.said());
    let asks = |run: &Run| {
        run.hub
            .asked()
            .iter()
            .filter(|r| matches!(r, PlayerRequest::NameFree { .. }))
            .count()
    };
    assert_eq!(asks(&run), 2);
    // The same name is not asked about twice.
    for _ in 0..5 {
        run.frame(&UiInput::default());
    }
    assert_eq!(asks(&run), 2);
    run.tidy();
}

#[test]
fn an_answer_about_an_older_name_is_dropped_and_a_busy_hub_is_left_alone() {
    let mut run = newcomer(vec![]);
    run.click("#create.next");
    run.click("#create.next");
    run.hub.slow.set(true);
    run.field("#create.name", "Brena");
    assert!(run.says("Checking..."), "{:?}", run.said());
    assert!(run.says("#create.begin off"), "not while the hub is asked");
    // The name changes while the question is on its way: its answer is about another.
    run.field("#create.name", "x");
    run.hub.answer(Ok(PlayerResponse::Name(NameAnswer::Taken)));
    run.frame(&UiInput::default());
    run.frame(&UiInput::default());
    assert!(!run.says("That name is taken."), "{:?}", run.said());
    // The new name is asked about; the hub is busy: nothing is said, nothing is asked
    // again, and Begin asks in earnest.
    run.hub.answer(refused(HubError::Busy));
    for _ in 0..5 {
        run.frame(&UiInput::default());
    }
    let asked = run.hub.asked();
    let about: Vec<&str> = asked
        .iter()
        .filter_map(|r| match r {
            PlayerRequest::NameFree { name, .. } => Some(name.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(about, ["Brena", "Brenax"]);
    assert!(!run.says("Checking..."), "{:?}", run.said());
    assert!(run.on("create.begin"));
    run.click("#create.begin");
    assert!(matches!(
        run.hub.asked().last(),
        Some(PlayerRequest::CreateCharacter { name, .. }) if name == "Brenax"
    ));
}

/// B-50: Enter on a name the hub has not answered about yet is kept until it has: free, and
/// the character is made without another press; taken, and that is said and nothing made; and
/// a name changed since is not begun with.
#[test]
fn an_enter_before_the_hub_has_answered_is_kept() {
    let made = |run: &Run| {
        let asked = run.hub.asked();
        let creates = |r: &&PlayerRequest| matches!(r, PlayerRequest::CreateCharacter { .. });
        asked.iter().filter(creates).count()
    };
    for (taken, changed, want) in [(false, false, 1), (true, false, 0), (false, true, 0)] {
        let mut run = newcomer(vec![]);
        run.click("#create.next");
        run.click("#create.next");
        run.hub.slow.set(true);
        run.field("#create.name", "Peti");
        assert!(run.says("Checking..."), "{:?}", run.said());
        run.key(Key::Enter);
        assert_eq!(made(&run), 0, "not before the hub has answered");
        if changed {
            run.field("#create.name", "x");
        }
        let answer = if taken {
            NameAnswer::Taken
        } else {
            NameAnswer::Free
        };
        run.hub.answer(Ok(PlayerResponse::Name(answer)));
        run.frame(&UiInput::default());
        run.frame(&UiInput::default());
        if changed {
            // The new name is asked about, found free, and waits for a press of its own.
            run.hub.answer(Ok(PlayerResponse::Name(answer)));
            run.frame(&UiInput::default());
            run.frame(&UiInput::default());
            assert!(run.says("Petix is free."), "{:?}", run.said());
        }
        assert_eq!(made(&run), want, "taken {taken}, changed {changed}");
        assert_eq!(run.says("That name is taken."), taken, "{:?}", run.said());
    }
}

#[test]
fn begin_makes_the_character_with_the_bodys_own_build_and_enters_at_once() {
    let mut run = newcomer(vec![
        free(),
        made(9, "Vesna"),
        Ok(PlayerResponse::Ticket(ticket("town", 9))),
    ]);
    run.click("#create.body.elder");
    run.click("#create.next");
    run.click("#create.next");
    run.field("#create.name", "  Vesna ");
    run.settle();
    assert!(run.says("Vesna is free."), "{:?}", run.said());
    // What she begins as, in the names a player reads.
    assert!(run.says("Elder, Classic"), "{:?}", run.said());
    assert_eq!(run.click("#create.begin"), Action::None);
    let actions = run.settle();
    assert!(
        matches!(&actions[..], [Action::Enter { name, ticket }] if name == "Vesna" && ticket.zone == "town"),
        "{actions:?}"
    );
    // The list of characters was never shown: Begin leads into the world.
    assert_eq!(run.front.screen, Screen::Entering);
    let pack = pack();
    let elder = &pack.bodies[pack.body("elder").unwrap() as usize];
    let asked = run.hub.asked();
    let [
        ..,
        PlayerRequest::CreateCharacter {
            session: S,
            name,
            build,
        },
        PlayerRequest::Enter {
            character: 9, zone, ..
        },
    ] = &asked[..]
    else {
        panic!("{asked:?}");
    };
    assert_eq!((name.as_str(), zone.as_str()), ("Vesna", ""));
    // The body's suggestion and nothing chosen here: no custom build, no skill slotted
    // (the hub refuses both at creation).
    let BuildChoice::Body(choice) = build else {
        panic!("{build:?}");
    };
    assert_eq!(choice.body, "elder");
    assert_eq!(choice.mode, elder.mode);
    assert_eq!(choice.attributes, elder.suggested);
    assert_eq!(
        choice.aspects.iter().collect::<Vec<_>>(),
        elder.element.into_iter().collect::<Vec<_>>()
    );
    assert!(choice.actives.is_empty());
}

/// BODIES.md 6.10: four of the eight are a woman or a man. The row keeps its eight faces;
/// over the body of those four, and of no other, is a switch, the woman first. The man is
/// his own body on the stage, on the cards and to the hub; his face and his name stand in
/// her place in the row while he is picked, and the arrows go from face to face.
#[test]
fn four_bodies_are_a_woman_or_a_man() {
    let mut run = newcomer(vec![
        free(),
        made(9, "Vuk"),
        Ok(PlayerResponse::Ticket(ticket("town", 9))),
    ]);
    let pack = pack();
    let faces = |run: &Run| {
        let face = |s: &&crate::ui::Seen| {
            let id = s.id.as_ref().map(|id| id.as_str().to_string());
            id.is_some_and(|id| id.starts_with("create.body."))
        };
        run.state.seen.iter().filter(face).count()
    };
    for (woman, man) in row(&pack) {
        run.click(&format!("#create.body.{}", woman.key));
        assert_eq!(faces(&run), 8, "{}", run.state.dump());
        let two = ["huntress", "sorceress", "elder", "thief"].contains(&woman.key.as_str());
        assert_eq!(man.is_some(), two, "{}", woman.key);
        assert_eq!(run.says("#create.form.woman picked"), two, "{}", woman.key);
        assert_eq!(run.says("#create.form.man"), two, "{}", woman.key);
        run.tidy();
    }
    // The huntress's man: his name, who he is, his body on the stage, her place in the row.
    let hunter = pack.body("hunter").expect("the fixture has him");
    run.click("#create.body.huntress");
    assert!(run.says("Huntress") && run.reads("A lean woman of the woods"));
    run.click("#create.form.man");
    assert!(run.says("#create.form.man picked") && run.says("#create.body.huntress picked"));
    assert!(
        run.says("Hunter") && !run.says("Huntress"),
        "{:?}",
        run.said()
    );
    assert!(run.reads("A lean man of the woods"), "{:?}", run.said());
    assert_eq!(run.front.shown().map(|(b, ..)| b.body), Some(Some(hunter)));
    assert_eq!(faces(&run), 8);
    run.tidy();
    // His face pressed again is still him; the switch leads back to her.
    run.click("#create.body.huntress");
    assert!(run.says("#create.form.man picked"));
    run.click("#create.form.woman");
    assert!(run.says("Huntress") && !run.says("Hunter"));
    // The arrows go from face to face, to the woman of the next and back to this one's.
    run.click("#create.form.man");
    run.key(Key::Right);
    assert!(run.says("#create.body.sorceress picked") && run.says("#create.form.woman picked"));
    run.key(Key::Left);
    assert!(run.says("#create.body.huntress picked") && run.says("#create.form.woman picked"));
    // Begin makes him: the hub is asked for his body by its own key.
    run.click("#create.form.man");
    run.click("#create.next");
    run.click("#create.next");
    run.field("#create.name", "Vuk");
    run.settle();
    assert!(run.says("Hunter, Action"), "{:?}", run.said());
    assert_eq!(run.click("#create.begin"), Action::None);
    run.settle();
    let asked = run.hub.asked();
    let made: Vec<&str> = asked
        .iter()
        .filter_map(|r| match r {
            PlayerRequest::CreateCharacter {
                build: BuildChoice::Body(choice),
                ..
            } => Some(choice.body.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(made, ["hunter"]);
}

#[test]
fn nothing_of_the_list_shows_between_begin_and_the_world() {
    let mut run = newcomer(vec![free()]);
    run.click("#create.next");
    run.click("#create.next");
    run.field("#create.name", "Brena");
    run.settle();
    // On a slow line: every frame from Begin to the ticket is the name's step, then
    // the screen that says a way in is looked for; never the characters.
    run.hub.slow.set(true);
    run.click("#create.begin");
    run.frame(&UiInput::default());
    assert_eq!(run.front.screen, Screen::Create(CreateStep::Name));
    assert!(!run.on("create.begin"), "one character at a time");
    run.hub.answer(made(9, "Brena"));
    run.frame(&UiInput::default());
    assert_eq!(run.front.screen, Screen::Entering);
    run.frame(&UiInput::default());
    assert!(run.says("Looking for a way in..."), "{:?}", run.said());
    run.tidy();
    run.hub
        .answer(Ok(PlayerResponse::Ticket(ticket("town", 9))));
    let a = run.frame(&UiInput::default());
    assert!(matches!(a, Action::Enter { .. }), "{a:?}");
    assert_eq!(run.front.screen, Screen::Entering);
    run.frame(&UiInput::default());
    assert!(run.says("Entering the Town..."), "{:?}", run.said());
}

#[test]
fn a_refusal_at_begin_is_said_where_it_can_be_mended() {
    // The hub would not have the name after all (somebody was quicker).
    let mut run = newcomer(vec![free(), refused(HubError::Taken)]);
    run.click("#create.next");
    run.click("#create.next");
    run.field("#create.name", "Brena");
    run.settle();
    run.click("#create.begin");
    run.settle();
    assert_eq!(run.front.screen, Screen::Create(CreateStep::Name));
    assert!(run.says("That name is taken."), "{:?}", run.said());
    // Typing mends it: the refusal goes with the name it was about.
    run.hub.then(free());
    run.field("#create.name", "x");
    run.settle();
    assert!(run.says("Brenax is free."), "{:?}", run.said());
    // No zone is up: the character is made, and stands in the list with the reason.
    run.hub
        .then(made(9, "Brenax"))
        .then(refused(HubError::NotFound));
    run.click("#create.begin");
    run.settle();
    assert_eq!(run.front.screen, Screen::Characters);
    assert!(
        run.reads("Nowhere is open to enter right now."),
        "{:?}",
        run.said()
    );
    assert!(run.says("#roster.character.brenax picked"));
    // It holds what the hub's answer said it wears, with no second request.
    assert!(run.reads("In hand: Sword and Shield."), "{:?}", run.said());
}

#[test]
fn the_bodies_are_asked_for_again_while_they_are_missing() {
    // The content does not come (the hub does not answer, however often it is asked):
    // the first step says what it waits for and leads nowhere.
    let mut run = Run::new(
        None,
        vec![session(), Ok(PlayerResponse::Characters(Vec::new()))],
    );
    run.log_in();
    assert_eq!(run.front.screen, Screen::Create(CreateStep::Body));
    assert!(run.says("Asking for the bodies..."), "{:?}", run.said());
    assert!(run.says("#create.next off"));
    run.tidy();
    // Then it comes, to one of the askings that follow by themselves.
    run.hub.then(content());
    for _ in 0..500 {
        run.frame(&UiInput::default());
        if run.says("#create.body.brute") {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    assert!(run.on("create.next"), "{}", run.state.dump());
    let asked = run.hub.asked();
    let times = asked
        .iter()
        .filter(|r| matches!(r, PlayerRequest::Content { .. }))
        .count();
    assert!(times >= 2, "asked {times} times");
}

/// What an element does for a body is said where one is suggested, in the body's own row
/// (`body.*.element`), and it is what the content has: whose blows and skills are of the
/// element with the weapon it begins with, by name, or that the weapon has no use for one.
#[test]
fn what_an_element_does_for_a_body_is_what_the_content_says() {
    use gm_core::matrix::{Aspects, Element};
    let dir = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content"));
    let pack = gm_content::load_dir(dir, TickRate::COMBAT).expect("the content");
    let looks = gm_content::looks::Looks::load_dir(dir).expect("the looks");
    for (i, body) in pack.bodies.iter().enumerate() {
        // The names on its bar that are of `e`, with what it holds in its own style: the
        // attack, the second move, the weapon skill; and how many of the three there are.
        let of = |e: Element| {
            let build = Build::of_body(
                &pack,
                i as u16,
                body.mode,
                body.suggested,
                Aspects::one(e),
                Vec::new(),
            )
            .expect("its build");
            let mut hands = vec![String::new(); 6];
            hands[0] = body.start.weapon.clone();
            hands[1] = body.start.off.clone();
            let worn = gm_content::worn::worn_of(&looks, &pack, &build, &hands);
            [worn.primary, worn.secondary, worn.spell]
                .into_iter()
                .flatten()
                .map(|a| &pack.abilities[a as usize])
                .filter(|a| a.aspect == Some(e))
                .map(|a| crate::words::ability_name(&a.key, &a.ability.name))
                .collect::<Vec<_>>()
        };
        let row = gm_words::find("body", &body.key, "element").expect("a row for every body");
        let names = match body.element {
            Some(e) => of(e),
            None => Element::ALL.into_iter().flat_map(of).collect(),
        };
        let weapon = crate::words::item_name(&body.start.weapon).to_lowercase();
        match names.as_slice() {
            [] => assert!(row.contains("no use for"), "{}: {row}", body.key),
            [one] => assert!(row.contains(one.as_str()), "{}: {row}", body.key),
            all => {
                assert_eq!(all.len(), 3, "{}: {all:?}", body.key);
                assert!(row.starts_with("Every spell"), "{}: {row}", body.key);
            }
        }
        // (A greataxe is an axe in a sentence.)
        let named = [weapon.as_str(), weapon.trim_start_matches("great")];
        assert!(
            named.iter().any(|n| row.contains(n)),
            "{}: {row} does not name its {weapon}",
            body.key
        );
        assert!(row.contains("which spells hurt you more"), "{row}");
    }
    // And it is read on the first step, under the element suggested.
    let mut run = newcomer(vec![]);
    for body in ["brute", "veteran", "sorceress"] {
        run.click(&format!("#create.body.{body}"));
        let row = gm_words::find("body", body, "element").unwrap();
        assert!(run.reads(row), "{body}: {:?}", run.said());
    }
}

/// The Rite is named once on the first step, with what it is, and nothing before it dates a
/// thing by it (PLAY-A, A-12; PLAY-C, C-2); and what "Unbound" is stands beside the name
/// before the word does.
#[test]
fn the_rite_is_named_with_what_it_is_and_unbound_before_it_is_worn() {
    let mut run = newcomer(vec![]);
    let rite = |run: &Run| run.said().iter().filter(|t| t.contains("Rite")).count();
    let pack = pack();
    for body in &pack.bodies {
        pick(&mut run, &pack, body);
        assert_eq!(rite(&run), 1, "{}: {:?}", body.key, run.said());
        assert!(run.reads("the Rite, the act at the end of the dungeon that fixes your build."));
    }
    run.click("#create.next");
    run.click("#create.next");
    assert!(run.reads(w(W::UiCreateNameUnbound)), "{:?}", run.said());
}

/// The cards say what the keys do for the body picked (PLAY-A, A-6, A-11, A-21): how to
/// walk, a dash on Space for the one that has it, and in First Person the weapon that is in
/// its hand, not a gun and a pistol nobody has.
#[test]
fn the_cards_say_what_this_body_s_keys_do() {
    let mut run = newcomer(vec![]);
    let pack = pack();
    for body in &pack.bodies {
        pick(&mut run, &pack, body);
        run.click("#create.next");
        let walks = run.said().iter().filter(|t| *t == "W").count();
        assert_eq!(walks, 2, "{}: {:?}", body.key, run.said());
        let dash = body.key == "whelp";
        assert_eq!(run.says(w(W::UiCreateStyleGuardDash)), dash, "{}", body.key);
        assert_eq!(run.says("Guard, jump"), !dash, "{}", body.key);
        let hand = MANIFEST.with(|m| Arrival::of(&pack, body, Mode::Fps, Looks(Some(m))).hand);
        let holds = format!("{}, second move, knife", crate::words::item_name(&hand));
        assert!(run.says(&holds), "{holds}: {:?}", run.said());
        // Only the musket has a scope for the right button; the others have a closer look.
        let scope = run.says("Shoot, scope");
        assert_eq!(scope, hand == "musket", "{}: {:?}", body.key, run.said());
        let shoot = run.said().iter().any(|t| t == "Shoot, look closer");
        assert_eq!(shoot, !scope, "{}", body.key);
        run.click("#create.back");
    }
}

/// Under fingers a card has no key cap (PLAY-C, C-22: `bar`, `second` are no keys): a
/// sentence a row says what a finger does.
#[test]
fn under_fingers_the_cards_are_sentences() {
    let mut run = newcomer(vec![]);
    run.touch = true;
    run.frame(&UiInput::default());
    run.click("#create.next");
    for cap in ["bar", "second", "stick", "tap", "drag", "jump", "sights"] {
        assert!(
            !run.said().iter().any(|t| t == cap),
            "{cap}: {:?}",
            run.said()
        );
    }
    for says in [
        w(W::UiCreateStyleTouchAction0),
        w(W::UiCreateStyleTouchRpg1),
        w(W::UiCreateStyleTouchFps2),
    ] {
        assert!(run.reads(says), "{says:?} not in {:?}", run.said());
    }
    run.tidy();
}
