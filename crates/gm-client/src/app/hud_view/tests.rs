use super::*;
use crate::ui::tests::{Recorder, SIZES, assert_contrast};
use gm_core::matrix::Element;

fn cell(
    key: &'static str,
    action: keys::Action,
    ability: &str,
    name: &str,
    kind: &'static str,
) -> HotbarCell {
    HotbarCell {
        key,
        action,
        ability: ability.to_string(),
        name: name.to_string(),
        kind,
        state: "ready",
        ready: 1.0,
        left_secs: 0.0,
        stage: 0,
        count: None,
        earned_at: None,
        next: false,
        opened_by: 0,
        icon: None,
    }
}

fn locked(mut c: HotbarCell, stage: &str, next: bool, bit: u8) -> HotbarCell {
    c.state = "locked";
    c.earned_at = Some(stage.to_string());
    c.next = next;
    c.opened_by = bit;
    c
}

/// The fight of mockup 06: an elder at the Gate with the lent squad, slowed, the body
/// skill cooling, two cells still to earn, the shield-bearer fought, the own part shown.
fn fight() -> HudFacts {
    use gm_core::build::opens;
    use keys::Action::{Attack, Guard, Item, Second, Skill};
    let mut purify = cell("3", Skill(1), "purify", "Purify", "skill");
    purify.state = "cooling";
    purify.ready = 0.3;
    purify.left_secs = 6.4;
    let mut kit = cell("F", Item(1), "kit", "Bandage", "item");
    kit.count = Some(3);
    let mate = |n: usize, name: &str, role: &str, health: f32| MateFacts {
        id: Id::n("hud.squad", n),
        name: name.to_string(),
        role: role.to_string(),
        state: MateState::Here("at your side".to_string()),
        health: Some(health),
        portrait: None,
    };
    HudFacts {
        style: gm_core::vocab::Mode::Rpg,
        platform: Platform::Native,
        own: Some(OwnFacts {
            name: "Vesna".to_string(),
            body: "Elder".to_string(),
            bound: Some(false),
            portrait: None,
            pools: [(54.0, 86.0), (6.0, 10.0), (5.0, 13.0)],
        }),
        squad: vec![
            mate(1, "Ironclad", "Vanguard", 0.82),
            mate(2, "Mender", "Healer", 1.0),
            mate(3, "Frostweaver", "Striker", 0.64),
        ],
        statuses: vec![StatusFacts {
            key: "slow",
            name: "Slowed".to_string(),
            icon: None,
            harm: true,
            left: "6 s".to_string(),
            stacks: 1,
        }],
        cells: vec![
            cell("1", Attack, "wand", "Wand", "attack"),
            cell("2", Second, "mend", "Mend", "second"),
            cell("Shift", Guard, "brace", "Brace", "guard"),
            purify,
            locked(
                cell("4", Skill(2), "briar", "Briar Patch", "spell"),
                "gate",
                true,
                opens::SPELL,
            ),
            locked(
                cell("5", Skill(3), "signature", "Signature", "signature"),
                "rite",
                false,
                opens::SIGNATURE,
            ),
            kit,
        ],
        fresh: 0,
        tip: None,
        target: Some(TargetFacts {
            name: "Shield-bearer".to_string(),
            health: Some((116, 160)),
            portrait: None,
            foe: true,
            elements: vec![Element::Ground],
            weak: vec![Element::Water, Element::Grass],
            shrugs: vec![Element::Electric],
        }),
        tracker: Some(TrackerFacts {
            title: "The Gate".to_string(),
            count: Some((3, 7)),
            task: "Kill the Shield-bearer at the Gate.".to_string(),
            share: Some(ShareFacts {
                line: gm_words::part::it_counts([700, 300, 0, 0]).into(),
                part: Some(310),
            }),
            earns: Some((None, "spell", "Weapon skill: Briar Patch".to_string())),
            place: Some(("Gate".to_string(), None)),
        }),
        goal: None,
        gun: None,
        commanding: false,
    }
}

/// The arrival of mockup 05: nobody beside her, nothing fought, the second move the
/// next to earn, the way to the Yard off the frame's edge.
fn arrival() -> HudFacts {
    use gm_core::build::opens;
    let mut facts = fight();
    facts.squad.clear();
    facts.statuses.clear();
    facts.target = None;
    facts.cells[1] = locked(
        cell("2", keys::Action::Second, "mend", "Mend", "second"),
        "yard",
        true,
        opens::SECOND,
    );
    facts.cells[3].state = "ready";
    facts.cells[4].next = false;
    facts.tracker = Some(TrackerFacts {
        title: "The Yard".to_string(),
        count: Some((2, 7)),
        task: "Beat the Sparring Master.".to_string(),
        share: None,
        earns: Some((None, "second", "Second move: Mend".to_string())),
        place: Some(("Training Yard".to_string(), Some(1024.0))),
    });
    // Behind the camera of the test's view: the plate at the edge.
    facts.goal = Some(GoalFacts {
        at: Vec3::new(0.0, -900.0, 0.0),
        name: "Training Yard".to_string(),
        dist: 1024.0,
    });
    facts
}

/// A camera at the origin looking along +Y, and three bodies before it.
fn view() -> glam::Mat4 {
    crate::render::view_proj_zoomed(Vec3::new(0.0, 0.0, 40.0), 90.0, 0.0, 16.0 / 9.0, 1.0)
}

fn tags() -> Vec<Tag> {
    let tag = |x: f32, name: &str, side, element, health| Tag {
        at: Vec3::new(x, 300.0, 60.0),
        name: name.to_string(),
        side,
        dist: 300.0 + x.abs(),
        element,
        health,
        points: (side == TagSide::Sign).then_some(Vec3::X),
    };
    vec![
        tag(-60.0, "Ironclad", TagSide::Friend, None, Some(0.8)),
        tag(
            0.0,
            "Shield-bearer",
            TagSide::Foe,
            Some(Element::Ground),
            Some(0.7),
        ),
        tag(60.0, "Mender", TagSide::Friend, None, Some(1.0)),
        tag(120.0, "Weaponsmith", TagSide::Seller, None, None),
        tag(140.0, "Smithy", TagSide::Sign, None, None),
    ]
}

fn pops() -> Vec<crate::fx::Pop> {
    vec![crate::fx::Pop {
        at: Vec3::new(0.0, 300.0, 70.0),
        text: "24".to_string(),
        ink: [1.0, 0.88, 0.4, 1.0],
        lift: 0.3,
        blow: crate::fx::Blow::Dealt,
        matchup: Some(true),
    }]
}

/// One frame of the HUD on a recorder; `fingers`: a touch device's.
fn draw(size: (f32, f32), facts: &HudFacts, fingers: bool) -> (Recorder, ui::UiState, HudPlaces) {
    draw_with(size, facts, fingers, &[], (0, 9.0))
}

/// The same with numbers in the air and a combo counted.
fn draw_with(
    size: (f32, f32),
    facts: &HudFacts,
    fingers: bool,
    pops: &[crate::fx::Pop],
    combo: (u32, f32),
) -> (Recorder, ui::UiState, HudPlaces) {
    let mut canvas = Recorder::with_bundle(size.0, size.1);
    let mut state = ui::UiState::default();
    let input = UiInput::default();
    let tags = tags();
    let scale = ui::scale_for(size, PANEL_UNITS, 0);
    // A finger's buttons where the app would put them, by the frame before.
    let before = HudPlaces::at(size, scale, fingers, facts.cells.len(), 1, 80.0 * scale);
    let buttons = if fingers {
        touch_controls(size, scale, Some(&before), true, true)
    } else {
        Vec::new()
    };
    let layout = build_hud(
        &mut canvas,
        &mut state,
        &input,
        facts,
        view(),
        HudView {
            tags: &tags,
            pops,
            first_person: false,
            hurt: 0.0,
            chosen: 0,
            combo,
            zoom: 1.0,
            touch: TouchHud {
                buttons: &buttons,
                held: Vec::new(),
                stick: None,
            },
            fingers,
            top: 0.0,
        },
    );
    (canvas, state, layout)
}

/// A frame of the HUD is whole: `ui::tests::tidy` over the whole frame (every id once,
/// everything inside the frame, nothing one can press over another, the words the
/// table's by the net of WORDS.md 6, and with the bundle the contrast of every text
/// against the piece under it), and nothing cut.
fn whole(at: &str, canvas: &Recorder, state: &ui::UiState) {
    assert!(state.clipped.is_empty(), "{at}: {:?}", state.clipped);
    crate::ui::tests::tidy_in(canvas, state, PANEL_UNITS, true);
}

fn rect_of(state: &ui::UiState, id: &str) -> Rect {
    state
        .find_id(id)
        .unwrap_or_else(|| panic!("{id} is drawn:\n{}", state.dump()))
        .rect
}

fn apart(a: Rect, b: Rect) -> bool {
    a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y
}

/// LOOK.md 3: the HUD of a fight and of the arrival is whole at every size the screens
/// are held to, with the bundle's faces: on the record by its ids, inside the frame,
/// legible at 4.5 to 1 over the brightest sky, and no plate of its own lies on another.
#[test]
fn the_hud_is_whole_and_legible_at_every_size() {
    // (And at the owner's own 2560x1440, 853 dots at scale 3: neither narrow nor wide.)
    for size in SIZES.into_iter().chain([(2560.0, 1440.0)]) {
        for (name, facts) in [("fight", fight()), ("arrival", arrival())] {
            let touch = size == (1560.0, 720.0);
            let (canvas, state, layout) = draw(size, &facts, touch);
            let at = format!("{name} at {}x{}", size.0, size.1);
            whole(&at, &canvas, &state);
            assert_contrast(&canvas, "hud", 4.5, &[]);
            let mut plates = vec![
                ("hud.hp", rect_of(&state, "hud.hp")),
                ("hud.tracker", rect_of(&state, "hud.tracker")),
                ("hud.cell.1", rect_of(&state, "hud.cell.1")),
                ("hud.item.f", rect_of(&state, "hud.item.f")),
            ];
            for id in ["hud.st", "hud.mp", "hud.cell.6"] {
                rect_of(&state, id);
            }
            if name == "fight" {
                plates.push(("hud.target", rect_of(&state, "hud.target")));
                plates.push(("hud.squad.3", rect_of(&state, "hud.squad.3")));
                plates.push(("hud.status.slow", rect_of(&state, "hud.status.slow")));
            } else {
                plates.push(("hud.goal", rect_of(&state, "hud.goal")));
            }
            for (i, (a, ra)) in plates.iter().enumerate() {
                for (b, rb) in &plates[..i] {
                    assert!(apart(*ra, *rb), "{at}: {a} {ra:?} lies on {b} {rb:?}");
                }
            }
            // The lanes of what the game says (`notice.rs`) stand clear of the HUD's own
            // plates once the HUD has moved them: the toasts under the tracker's foot, the
            // lesson's strip over the statuses' row.
            let tracker = rect_of(&state, "hud.tracker");
            let mut lanes = crate::notice::HudLayout::of(size, layout.scale, touch);
            layout.lanes(&mut lanes);
            if let Some(toasts) = lanes.toasts {
                assert!(toasts.y >= tracker.y + tracker.h, "{at}: {toasts:?}");
            }
            assert!(
                lanes.teach.y + lanes.teach.h <= layout.statuses.1 + 0.5,
                "{at}: {:?}",
                lanes.teach
            );
            assert_eq!(
                lanes.corner.is_some(),
                layout.corner.is_some() && lanes.corner.is_some()
            );
            // The log beside the bar, not on it: a cell's name is wider than the cell (at
            // 2560x1440 it lay under the first one's, 2026-12-24), and it stays a column
            // one can read.
            let s = layout.scale;
            for cell in &layout.cells {
                let named = Rect::new(cell.x - 8.0 * s, cell.y, cell.w + 16.0 * s, size.1);
                assert!(apart(lanes.chat, named), "{at}: {:?}, {cell:?}", lanes.chat);
            }
            assert!(
                lanes.chat.w >= 150.0 * s && lanes.chat.h >= 30.0 * s,
                "{at}"
            );
            assert_eq!(layout.narrow, size.0 / layout.scale < NARROW_DOTS, "{at}");
            // A locked cell is drawn and off; the cell to earn next is one of them.
            assert!(state.shows("#hud.cell.5 off"), "{at}");
            assert!(state.shows("#hud.cell.1 on"), "{at}");
        }
    }
}

/// LOOK.md 13.8: the own hand's number is drawn with "Weak!" after it where the element
/// met its match, and the combo is counted in the table's words. (Over the world
/// wherever a blow lands, they are read by the dark line round them, which a recorder
/// does not see: they are in no frame `tidy` judges.)
#[test]
fn the_numbers_say_weak_and_the_combo_counts() {
    let (canvas, _, _) = draw_with((1920.0, 1080.0), &fight(), false, &pops(), (3, 0.5));
    let drawn = |text: &str| canvas.texts.iter().any(|t| t.2 == text);
    assert!(
        drawn("24") && drawn("Weak!") && drawn("3 hits"),
        "{:?}",
        canvas.texts
    );
    let mut resisted = pops();
    resisted[0].matchup = Some(false);
    let (canvas, _, _) = draw_with((1920.0, 1080.0), &fight(), false, &resisted, (0, 9.0));
    assert!(canvas.texts.iter().any(|t| t.2 == "Resisted"));
    assert!(!canvas.texts.iter().any(|t| t.2.ends_with("hits")));
}

/// LOOK.md 3.2: a cell says the ability's name, never its key; a locked one says where it
/// is earned; a finger's frame has no key caps; the squad's rows hold no digit.
#[test]
fn the_cells_say_names_and_where_they_are_earned() {
    let (_, state, _) = draw((1920.0, 1080.0), &fight(), false);
    assert!(
        state.shows("#hud.cell.5 says \"Briar Patch\""),
        "{}",
        state.dump()
    );
    assert!(
        state.shows("the Gate") && state.shows("the Rite"),
        "{}",
        state.dump()
    );
    assert!(state.shows("Shift"), "the guard's cap");
    assert!(state.shows("#hud.squad.2 says \"Mender, Healer, at your side\""));
    for seen in state.seen.iter().filter(|s| {
        s.id.as_ref()
            .is_some_and(|i| i.as_str().starts_with("hud.squad"))
    }) {
        assert!(
            !seen.text.chars().any(|c| c.is_ascii_digit()),
            "{:?}",
            seen.text
        );
    }
    assert!(state.shows("Stage 3 of 7"));
    assert!(state.shows("Your part 31%"));
    // What it is made of, in words, and no number that is not the player's.
    assert!(
        state.shows("This fight counts for you: your blows tell."),
        "{}",
        state.dump()
    );
    assert!(state.shows("Weak to"));
    // The target's numbers and the pools' are beside their bars.
    assert!(state.shows("116 / 160") && state.shows("#hud.hp says \"54 / 86\""));
    let (_, touch, _) = draw((1560.0, 720.0), &fight(), true);
    assert!(!touch.shows("Shift"), "no key caps under a finger");
    assert!(touch.shows("#hud.cell.3"), "{}", touch.dump());
}

/// The names of every ability of the table, as `assets/words/en.toml` has them.
fn ability_names() -> Vec<String> {
    let table = include_str!("../../../../../assets/words/en.toml");
    let mut names = Vec::new();
    let mut in_ability = false;
    for line in table.lines() {
        if line.starts_with('[') {
            in_ability = line.starts_with("[ability.");
        } else if in_ability && let Some(rest) = line.strip_prefix("name = \"") {
            names.push(rest.split('"').next().unwrap_or("").to_string());
        }
    }
    names
}

/// LOOK.md 3.2: no name is ever cut. Every ability's name of the table goes whole under
/// a cell in two lines at most, word by word, at the narrowest pitch in small print; in
/// a finger's text face some do not ("Thunderclap"), and a bar that holds one is drawn
/// in small print's own face; and under a locked cell, where the stage takes the second
/// line, what the cell says goes in one.
#[test]
fn every_ability_name_wraps_whole_under_a_cell() {
    let names = ability_names();
    assert!(names.len() >= 90, "{} names", names.len());
    let mut cut_under_a_finger = 0;
    for (size, fingers) in [((1280.0, 720.0), false), ((1560.0, 720.0), true)] {
        let mut canvas = Recorder::with_bundle(size.0, size.1);
        let mut state = ui::UiState::default();
        let input = UiInput::default();
        let mut ui = Ui::begin(&mut canvas, &mut state, &input, "hud", PANEL_UNITS);
        ui.touch = fingers;
        for name in &names {
            if fingers {
                cut_under_a_finger += usize::from(!name_is_whole(&ui, name));
            } else {
                assert!(name_is_whole(&ui, name), "{name:?} is cut under a cell");
            }
            let mut c = locked(
                cell("2", keys::Action::Second, "x", name, "second"),
                "yard",
                true,
                1,
            );
            for kind in ["second", "spell", "signature", "skill"] {
                c.kind = kind;
                let said = cell_words(&ui, &c);
                assert!(
                    ui.measure(Style::Small, said) <= NAME_ROOM * ui.scale,
                    "{said:?} for a locked {name:?} ({kind}), fingers={fingers}"
                );
            }
        }
        ui.end();
    }
    // The rule under a finger is not idle: the table has names the text face cuts.
    assert!(cut_under_a_finger > 0);
    // And a bar that holds one is whole: on the record nothing is clipped, and the name
    // stands as written.
    let mut facts = fight();
    facts.cells[0].name = "Thunderclap".to_string();
    facts.cells[1].name = "Hammer Sweep".to_string();
    let (canvas, state, _) = draw((1560.0, 720.0), &facts, true);
    whole("a finger's bar", &canvas, &state);
    assert!(
        canvas.texts.iter().any(|t| t.2 == "Thunderclap"),
        "whole, on one line"
    );
    assert!(
        canvas.texts.iter().any(|t| t.2 == "Hammer") && canvas.texts.iter().any(|t| t.2 == "Sweep")
    );
}

/// LOOK.md 13: tags whose plates would cross are stacked upward, the nearest lowest; a
/// stall's says that it sells; a sign's is the place's name.
#[test]
fn tags_that_would_cross_are_stacked() {
    let (canvas, state, _) = draw((1280.0, 720.0), &fight(), false);
    let seller = "Weaponsmith";
    assert!(state.shows(seller), "{}", state.dump());
    let at = |text: &str| {
        canvas
            .texts
            .iter()
            .find(|t| t.2 == text)
            .unwrap_or_else(|| panic!("{text} is drawn"))
            .clone()
    };
    // The sign is 20 units beside the stall's tag and behind it: lifted over it.
    let (near, far) = (at(seller), at("Smithy"));
    assert!(far.1 < near.1 - 10.0, "{far:?} over {near:?}");
    // The three in a row stand apart as they are.
    assert!((at("Ironclad").1 - at("Mender").1).abs() < 1.0);
}

/// MODES.md 5.6: a finger's buttons stand under the tracker and clear of the bar; the
/// cells are their own buttons, where the HUD drew them.
#[test]
fn a_fingers_controls_keep_clear_of_the_hud() {
    let size = (1560.0, 720.0);
    let (_, state, layout) = draw(size, &fight(), true);
    let buttons = touch_controls(size, layout.scale, Some(&layout), true, true);
    let tracker = rect_of(&state, "hud.tracker");
    let cells: Vec<Rect> = layout.cells.clone();
    for (button, r) in &buttons {
        if let TouchButton::Hot(i) = button {
            assert_eq!(*r, cells[*i as usize]);
            continue;
        }
        assert!(apart(*r, tracker), "{button:?} {r:?} on the tracker");
        assert!(
            r.x >= 0.0 && r.y >= 0.0 && r.x + r.w <= size.0 && r.y + r.h <= size.1,
            "{button:?} {r:?}"
        );
        for cell in &cells {
            assert!(apart(*r, *cell), "{button:?} {r:?} on a cell");
        }
    }
    assert_eq!(
        buttons
            .iter()
            .filter(|(b, _)| matches!(b, TouchButton::Hot(_)))
            .count(),
        cells.len()
    );
}

/// WEB.md 3.7: a phone's page lays its "fullscreen" bar across the top; the HUD's top
/// plates begin under it, and the rest of the frame's layout is as it was.
#[test]
fn the_top_plates_begin_under_what_the_page_lays_over_them() {
    let size = (1560.0, 720.0);
    let plain = HudPlaces::at(size, 2.0, true, 7, 1, 160.0);
    let under = plain.clone().under(104.0);
    for (was, is) in [
        (plain.own, under.own),
        (plain.squad, under.squad),
        (plain.target, under.target),
        (plain.tracker, under.tracker),
    ] {
        assert_eq!((is.x, is.y, is.w), (was.x, was.y + 104.0, was.w));
        assert!(is.y >= 104.0);
    }
    assert_eq!(under.cells, plain.cells);
    assert_eq!(under.statuses, plain.statuses);
    assert_eq!(under.toast.1, plain.toast.1 + 104.0);
}

/// START.md 5: the own part on the tracker is the zone's word for the stage's own trial,
/// while its fight is on and no longer; what the trial asks is never a number, and nothing
/// of one's own yet is a sentence of what would count, by one's role, and not "0%".
#[test]
fn the_own_part_is_the_zones_word() {
    use gm_net::control::{PartMix, TakingPart, Wash};
    let part = |part: u16, role: u8, mix: [u32; 4]| TakingPart {
        key: "gate".into(),
        part,
        need: 10,
        mix: PartMix::from(mix),
        holding: false,
        role,
        wash: Wash::NotAsked,
        over: false,
    };
    let mut hud = HudState::default();
    assert_eq!(hud.part_of("gate"), None);
    hud.part = Some(part(4, 3, [1000, 0, 0, 0]));
    assert!(hud.part_of("gate").is_some() && hud.part_of("yard").is_none());
    let mut facts = fight();
    let said = |facts: &mut HudFacts, share: Option<ShareFacts>| {
        facts.tracker.as_mut().unwrap().share = share;
        let (canvas, state, _) = draw((1920.0, 1080.0), facts, false);
        whole("the tracker", &canvas, &state);
        // (A sentence that wraps is a line after the other.)
        let texts: Vec<&str> = state.seen.iter().map(|s| s.text.as_str()).collect();
        texts.join(" ")
    };
    for (role, words) in [
        (0, "heal your wounded"),
        (1, "take their blows on your guard"),
        (3, "Strike them yourself"),
    ] {
        for so_far in [0, 4] {
            let share = ShareFacts::of(&part(so_far, role, [0; 4]));
            assert!(share.line.contains(words), "{share:?}");
            assert_eq!(share.part, None);
            let all = said(&mut facts, Some(share));
            assert!(all.contains(words), "{all}");
            assert!(!all.contains("Your part") && !all.contains('%'), "{all}");
        }
    }
    let guards = ShareFacts::of(&part(131, 1, [100, 900, 0, 0]));
    let all = said(&mut facts, Some(guards));
    assert!(
        all.contains("Your part 13%") && all.contains("you take their blows"),
        "{all}"
    );
    // One in a thousand that counts (the Hall asks for any work at all) is not "0%".
    let hall = TakingPart {
        need: 1,
        ..part(1, 3, [1000, 0, 0, 0])
    };
    assert!(said(&mut facts, Some(ShareFacts::of(&hall))).contains("Your part 1%"));
    // Where the lesson is the wash, that is what is left to say.
    let wash = TakingPart {
        wash: Wash::Owed,
        ..part(131, 3, [1000, 0, 0, 0])
    };
    assert!(ShareFacts::of(&wash).line.contains("shrine"));
    // Between fights: no part, no rule.
    let all = said(&mut facts, None);
    assert!(!all.contains("Your part") && !all.contains("counts for you"));
}

/// LOOK.md 3.4: the one fought keeps its plate for eight seconds; a cell a pass opened
/// is lit for four.
#[test]
fn what_was_fought_and_what_was_earned_fade() {
    let now = Instant::now();
    let ago = |secs: f32| now - std::time::Duration::from_secs_f32(secs);
    let mut hud = HudState::default();
    assert_eq!(hud.fought_now(), None);
    hud.fought = Some((7, ago(FOUGHT_SECS - 1.0)));
    assert_eq!(hud.fought_now(), Some(7));
    hud.fought = Some((7, ago(FOUGHT_SECS + 0.1)));
    assert_eq!(hud.fought_now(), None);
    hud.fresh = Some((4, ago(NEW_SECS - 1.0)));
    assert_eq!(hud.fresh_cells(), 4);
    hud.fresh = Some((4, ago(NEW_SECS + 0.1)));
    assert_eq!(hud.fresh_cells(), 0);
}
