use super::*;
use crate::ui::tests::{Recorder, SIZES, assert_contrast};
use gm_core::matrix::Element;
use gm_core::vocab::Status;
use gm_words::{W, find, say, w};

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

#[test]
fn the_bandages_are_the_cell_that_still_has_some() {
    let item = |n, ability, state| HotbarCell {
        state,
        ..cell("", keys::Action::Item(n), ability, "", "item")
    };
    let find = |cells: &[HotbarCell]| crate::app::lessons::kit_cell(cells).map(|c| c.action);
    let shot = item(1, "musket_ball", "ready");
    let kit = |state| item(3, "kit", state);
    assert_eq!(
        find(&[shot.clone(), kit("ready")]),
        Some(keys::Action::Item(3))
    );
    assert_eq!(find(&[shot.clone(), kit("empty")]), None);
    assert_eq!(find(&[shot]), None);
}

fn locked(mut c: HotbarCell, stage: &str, next: bool, bit: u8) -> HotbarCell {
    c.state = "locked";
    c.earned_at = Some(stage.to_string());
    c.next = next;
    c.opened_by = bit;
    c
}

/// A status on the one fought, as the zone's mask and the own hand's time make it.
fn on_target(status: Status, left: Option<u32>) -> OnTarget {
    let now = web_time::Instant::now();
    let on = statuses_on(7, 1 << status.index(), &[], now, None).remove(0);
    OnTarget { left, ..on }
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
    let mate = |n: usize, name: &str, role: &str, does: &str, health: f32| MateFacts {
        id: Id::n("hud.squad", n),
        name: name.to_string(),
        role: role.to_string(),
        state: MateState::Here(does.to_string()),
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
            practice: false,
            portrait: None,
            pools: [(54.0, 86.0), (6.0, 10.0), (5.0, 13.0)],
        }),
        squad: vec![
            mate(1, "Ironclad", "Vanguard", "fights the Shield-bearer", 0.82),
            mate(2, "Mender", "Healer", "heals you", 1.0),
            mate(
                3,
                "Frostweaver",
                "Striker",
                "waits for your first blow",
                0.64,
            ),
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
            health: Some((116.0, 160)),
            portrait: None,
            side: BodySide::Foe,
            line: None,
            elements: vec![Element::Ground],
            weak: vec![Element::Water, Element::Grass],
            shrugs: vec![Element::Electric],
            // What is on it (LOOK.md 3.4): one the own hand put there, with its time, and
            // two of somebody else's, whose time nobody told.
            statuses: vec![
                on_target(Status::Burn, Some(4)),
                on_target(Status::Chill, None),
                on_target(Status::Fortify, None),
            ],
        }),
        tracker: Some(TrackerFacts {
            title: "The Gate".to_string(),
            count: Some((3, 7)),
            task: "Kill the Shield-bearer at the Gate.".to_string(),
            notes: Vec::new(),
            keys: Vec::new(),
            question: None,
            share: Some(ShareFacts {
                line: gm_words::part::it_counts([700, 300, 0, 0]),
                bar: Some(("Your part 31%".into(), 0.31, Some(0.1))),
            }),
            earns: Some((None, "spell", "Weapon skill: Briar Patch".to_string())),
            place: Some(("Gate".to_string(), None)),
        }),
        goal: None,
        speech: None,
        asks: Vec::new(),
        gun: None,
        // (A bow's.)
        sight: Some(SightFacts {
            cone: 0.3,
            falls: [0.04, 0.06],
            fov: 75.0,
            falls_short: false,
        }),
        commanding: false,
        waits: None,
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
        task: "Strike the Sparring Master. He teaches you three things.".to_string(),
        notes: Vec::new(),
        keys: Vec::new(),
        question: None,
        share: None,
        earns: Some((None, "second", "Second move: Mend".to_string())),
        place: Some(("Sparring Master".to_string(), Some(1024.0))),
    });
    // Behind the camera of the test's view: the plate at the edge.
    facts.goal = Some(GoalFacts {
        at: Vec3::new(0.0, -900.0, 0.0),
        name: "Sparring Master".to_string(),
        dist: 1024.0,
        here: false,
    });
    facts
}

/// Somebody in a second raid with the Warden down (START.md 5, "Doors"): the longest line a
/// shut door has, two keys that are the raid's, one of them just landed, and the clock.
fn held() -> HudFacts {
    use gm_words::fixture;
    let mut facts = arrival();
    let tracker = facts.tracker.as_mut().expect("a tracker");
    tracker.title = "The Hall".to_string();
    tracker.task = fixture::way_locked("door_antechamber", "chest_antechamber");
    let clock = Instant::now() + std::time::Duration::from_secs(161);
    tracker.notes = vec![super::doors::closes_in(clock)];
    let key = |door: &str, icon: &str, fresh| KeyFacts {
        icon: icon.to_string(),
        name: fixture::key(door).to_string(),
        fresh,
        there: 1.0,
    };
    tracker.keys = vec![
        key("door_antechamber", "fixture/key_brass", 0.0),
        key("door_warden", "fixture/key_skull", 0.2),
    ];
    facts
}

/// The Sparring Master's second round (START.md 5): he stands before one and says what he
/// wants, and the tracker says it too.
fn lesson() -> HudFacts {
    use gm_words::{W, say};
    let mut facts = arrival();
    let key = [("guard", "Shift".into())];
    let tracker = facts.tracker.as_mut().expect("a tracker");
    tracker.task = say(W::MasterTaskTurnHold, &key);
    tracker.share = Some(ShareFacts {
        line: say(
            W::MasterRound,
            &[("n", 2_u32.into()), ("max", 3_u32.into())],
        ),
        bar: None,
    });
    facts.speech = Some(SpeechFacts {
        at: Vec3::new(0.0, 300.0, 60.0),
        words: say(W::MasterTurnHold, &key),
    });
    facts
}

/// Brother Toma's entity in `court`.
const TOMA: u32 = 7;

/// Brother Toma ahead with a question not heard here (START.md 5, "What a player sees").
fn toma() -> HudFacts {
    let mut facts = arrival();
    facts.asks = vec![(TOMA, court()[0].at)];
    facts
}

/// Brother Toma ahead and a Sparring Master 13 m behind him, a little aside, as the court
/// sees them (TB-294): from here the master's head is just under Toma's, and his name is
/// lifted over Toma's.
fn court() -> Vec<Tag> {
    let tag = |id: u32, name: &str, at: Vec3| Tag {
        of: Some(id),
        at,
        name: name.to_string(),
        side: TagSide::Body(BodySide::Neutral),
        dist: at.length(),
        element: None,
        health: None,
        points: None,
    };
    vec![
        tag(TOMA, "Brother Toma", Vec3::new(0.0, 300.0, 60.0)),
        tag(8, "Sparring Master", Vec3::new(20.0, 716.0, 60.0)),
    ]
}

/// A bound character on its way to the smith (START.md 5): the longest the paper after the
/// journey gets, in the purse's two cases, and what it says in the Arena.
fn after_the_rite(which: usize) -> HudFacts {
    let mut facts = arrival();
    let offer = |have| smith::Offer {
        item: "Greatsword".into(),
        have,
        makes: vec![smith::Make {
            parts: vec!["Iron".into(), "Ash".into(), "Basalt".into()],
            fee: 10,
        }],
    };
    let word = |key: &str| {
        let word = gm_words::find("stage", "after", key);
        word.unwrap_or_else(|| panic!("no {key}")).to_string()
    };
    let (costs, lacks) = match which {
        0 => smith::said(&offer(12), Some(("The Warden", 2)), Some(20)),
        1 => smith::said(&offer(3), Some(("The Warden", 2)), Some(20)),
        _ => (None, None),
    };
    facts.tracker = Some(TrackerFacts {
        title: word(if which < 2 { "smith_at" } else { "arena_at" }),
        task: word(if which < 2 {
            "smith_away"
        } else {
            "arena_here"
        }),
        notes: lacks.into_iter().collect(),
        share: costs.map(|line| ShareFacts { line, bar: None }),
        place: (which < 2).then(|| ("Smith".to_string(), Some(1280.0))),
        ..TrackerFacts::default()
    });
    facts
}

/// The same from some way off: the way's mark stands on his head, under what he says.
fn lesson_from_afar() -> HudFacts {
    let mut facts = lesson();
    let at = Vec3::new(0.0, 330.0, 24.0);
    facts.goal = Some(GoalFacts {
        at,
        name: "Sparring Master".to_string(),
        dist: 330.0,
        here: false,
    });
    facts.speech.as_mut().expect("he speaks").at = at + Vec3::Z * 40.0;
    facts
}

/// A camera at the origin looking along +Y, and three bodies before it.
fn view() -> glam::Mat4 {
    view_of((1920.0, 1080.0))
}

fn view_of(size: (f32, f32)) -> glam::Mat4 {
    let at = Vec3::new(0.0, 0.0, 40.0);
    crate::render::view_proj_zoomed(at, 90.0, 0.0, size.0 / size.1, 1.0)
}

const FRIEND: TagSide = TagSide::Body(BodySide::Friend);

fn tags() -> Vec<Tag> {
    let tag = |x: f32, name: &str, side, element, health| Tag {
        of: None,
        at: Vec3::new(x, 300.0, 60.0),
        name: name.to_string(),
        side,
        dist: 300.0 + x.abs(),
        element,
        health,
        points: (side == TagSide::Sign).then_some(Vec3::X),
    };
    vec![
        tag(-60.0, "Ironclad", FRIEND, None, Some(0.8)),
        tag(
            0.0,
            "Shield-bearer",
            TagSide::Body(BodySide::Foe),
            Some(Element::Ground),
            Some(0.7),
        ),
        tag(60.0, "Mender", FRIEND, None, Some(1.0)),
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
    draw_under(size, facts, fingers, pops, combo, &[], &tags())
}

/// The same with `windows` up in the frame before, and `tags` over the bodies.
fn draw_under(
    size: (f32, f32),
    facts: &HudFacts,
    fingers: bool,
    pops: &[crate::fx::Pop],
    combo: (u32, f32),
    windows: &[Rect],
    tags: &[Tag],
) -> (Recorder, ui::UiState, HudPlaces) {
    let mut canvas = Recorder::with_bundle(size.0, size.1);
    let mut state = ui::UiState::default();
    let input = UiInput::default();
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
            tags,
            picked: None,
            stand: Vec3::ZERO,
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
            over: &[],
            windows,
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
    for size in SIZES {
        for (name, facts) in [
            ("fight", fight()),
            ("arrival", arrival()),
            ("held", held()),
            ("lesson", lesson()),
            ("lesson from afar", lesson_from_afar()),
            ("to the smith", after_the_rite(0)),
            ("to the smith, poor", after_the_rite(1)),
            ("in the arena", after_the_rite(2)),
        ] {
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
            if name.starts_with("lesson") {
                plates.push(("hud.speech", rect_of(&state, "hud.speech")));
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
            // And where they share a low frame's height they stay clear of each other once
            // moved: the prompt lay on the lesson's strip on a phone (2026-12-24).
            let s = layout.scale;
            let strip = Rect::new(
                0.0,
                lanes.teach.y + lanes.teach.h - 26.0 * s,
                size.0,
                26.0 * s,
            );
            // (Under 640 by 360 dots no frame holds the lanes apart.)
            if size.0 >= 640.0 * s && size.1 >= 360.0 * s {
                let prompt = lanes.prompt.1 + 24.0 * s;
                assert!(prompt <= strip.y, "{at}: {:?}, {strip:?}", lanes.prompt);
                if lanes.low {
                    assert!(
                        apart(lanes.chat, strip),
                        "{at}: {:?}, {strip:?}",
                        lanes.chat
                    );
                }
                if let Some(t) = lanes.toasts.filter(|_| lanes.low) {
                    assert!(apart(t, strip), "{at}: {t:?}, {strip:?}");
                }
            }
            // The log beside the bar, not on it: a cell's name is wider than the cell (at
            // 2560x1440 it lay under the first one's, 2026-12-24), and it stays a column
            // one can read.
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

/// MODES.md 5.5: the Classic style aims with the pointer, so nothing stands in the middle of
/// its frame; the other two have their sight's dot on its dark edge, and the combo is counted
/// in all three.
#[test]
fn the_dot_in_the_middle_is_not_the_classic_style_s() {
    use gm_core::vocab::Mode;
    let size = (1920.0, 1080.0);
    let mut facts = fight();
    for (style, dots) in [(Mode::Rpg, 0), (Mode::Action, 2), (Mode::Fps, 2)] {
        facts.style = style;
        let (canvas, _, _) = draw_with(size, &facts, false, &[], (3, 0.5));
        let middle = |r: &Rect| r.w <= 8.0 && r.h <= 8.0 && r.contains((960.0, 540.0));
        let drawn = canvas.rects.iter().filter(|(r, _)| middle(r)).count();
        assert_eq!(drawn, dots, "{style:?}");
        assert!(canvas.texts.iter().any(|t| t.2 == "3 hits"), "{style:?}");
    }
}

#[test]
fn the_lesson_and_the_waiting_cast_order_the_same_click() {
    use crate::teach::{Click, How, to_click};
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
    let pack = gm_content::load_dir(std::path::Path::new(dir), gm_core::tick::TickRate::COMBAT)
        .expect("the content");
    let mut seen = std::collections::HashMap::new();
    for def in &pack.abilities {
        let how = How::of(&def.ability);
        *seen.entry(format!("{:?}", how.click())).or_insert(0) += 1;
        for finger in [false, true] {
            let sentences = (to_click(how, finger), waits::asks(&def.ability, finger));
            let agree: &[(W, W)] = match (how.click(), finger) {
                (Click::Enemy, false) => &[(W::TeachHintClick, W::UiHudCastEnemy)],
                (Click::Enemy, true) => &[(W::TeachHintTap, W::UiHudCastEnemyTouch)],
                (Click::Friend, false) => &[(W::TeachHintFriendClick, W::UiHudCastHeal)],
                (Click::Friend, true) => &[(W::TeachHintFriendTap, W::UiHudCastHealTouch)],
                (Click::Ground, false) => &[
                    (W::TeachHintClickAnywhere, W::UiHudCastPlace),
                    (W::TeachHintSideClick, W::UiHudCastPlace),
                ],
                (Click::Ground, true) => &[
                    (W::TeachHintTapAnywhere, W::UiHudCastPlaceTouch),
                    (W::TeachHintSideTap, W::UiHudCastPlaceTouch),
                ],
            };
            assert!(agree.contains(&sentences), "{}: {sentences:?}", def.key);
        }
    }
    assert_eq!(seen.len(), 3, "{seen:?}");
    let click = |key: &str| {
        let def = pack.abilities.iter().find(|d| d.key == key);
        How::of(&def.expect("an ability").ability).click()
    };
    for key in [
        "frost_nova",
        "seal_of_silence",
        "whirlwind",
        "quake",
        "haste",
        "poison_cloud",
    ] {
        assert_eq!(click(key), Click::Ground, "{key}");
    }
    for key in ["firebolt", "sword", "charge", "dispel"] {
        assert_eq!(click(key), Click::Enemy, "{key}");
    }
    assert_eq!(click("mend"), Click::Friend);
}

/// MODES.md 5.3 (PLAY-B, B-42): a cast that waits for its click says over the bar what to
/// click, at every size, and hangs its picture at the pointer, which a dark room hides; under
/// a finger there is the line alone. The lesson's lane is where it was.
#[test]
fn a_cast_that_waits_says_what_to_click() {
    for size in SIZES {
        for fingers in [false, true] {
            let mut facts = fight();
            let (bare, _, before) = draw(size, &facts, fingers);
            let pointer = (size.0 * 0.5, size.1 * 0.4);
            facts.waits = Some(WaitFacts {
                icon: None,
                kind: "second",
                line: say(W::UiHudCastHeal, &[("ability", "Mend".into())]),
                pointer: (!fingers).then_some(pointer),
            });
            let (canvas, state, layout) = draw(size, &facts, fingers);
            whole(&format!("{size:?}, fingers {fingers}"), &canvas, &state);
            let line = state.find_id("hud.cast").expect("the line");
            assert_eq!(line.text, "Mend: click whom to heal");
            assert!(line.rect.y + line.rect.h <= layout.cells[0].y);
            assert_eq!(layout.teaching, before.teaching, "the lesson stays");
            assert_eq!(layout.feet(), before.feet(), "the camera stays");
            let near = |r: &Rect| (r.x - pointer.0).abs() < 60.0 && (r.y - pointer.1).abs() < 60.0;
            let plates = |c: &Recorder| c.rects.iter().filter(|(r, _)| near(r)).count();
            let more = plates(&canvas) > plates(&bare);
            assert_eq!(more, !fingers, "{size:?}: at the pointer");
        }
    }
}

/// MODES.md 14.5 (PLAY-C, C-19): the line the Classic style's camera has the feet on is over
/// the bar, the statuses and the lesson's strip at every size and under fingers, and in the
/// lower half of the frame.
#[test]
fn the_own_body_stands_over_the_bar_at_every_size() {
    for size in SIZES {
        for fingers in [false, true] {
            let (_, _, layout) = draw(size, &fight(), fingers);
            let feet = (layout.feet() + 1.0) * 0.5 * size.1;
            let lesson = layout.teaching.1 - 25.0 * layout.scale;
            assert!(
                feet < lesson,
                "{size:?}, fingers {fingers}: {feet} {lesson}"
            );
            assert!(feet > size.1 * 0.45, "{size:?}, fingers {fingers}: {feet}");
        }
    }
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
        state.shows("The Gate") && state.shows("The Rite"),
        "{}",
        state.dump()
    );
    assert!(state.shows("Shift"), "the guard's cap");
    assert!(state.shows("#hud.squad.2 says \"Mender, Healer, heals you\""));
    // A press on a row is one on that companion, and on nothing behind the plate.
    let mender = rect_of(&state, "hud.squad.2");
    let middle = (mender.x + mender.w * 0.5, mender.y + mender.h * 0.5);
    assert_eq!(
        mate_row_at(&state.seen, middle),
        Some(MateRow::Companion(1))
    );
    assert_eq!(mate_row_at(&state.seen, (960.0, 400.0)), None);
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
    // What it is made of, in words.
    let all: Vec<&str> = state.seen.iter().map(|s| s.text.as_str()).collect();
    assert!(
        all.join(" ")
            .contains("counts for you: you struck them and took their blows."),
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
/// in small print's own face.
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

/// The tracker's title is in the title's letter for every stage (the playtest of
/// 2026-12-25, B-13: "The Antechamber" had another): beside the count, or over it. And what
/// a stage earns has the ability's own picture, or none: no flask beside coin.
#[test]
fn every_stage_s_title_is_in_the_same_letter() {
    let table = |key: &str, field: &str| gm_words::find("stage", key, field).expect(field);
    for size in SIZES {
        for key in ["yard", "gate", "hall", "antechamber", "warden", "rite"] {
            let mut facts = arrival();
            let tracker = facts.tracker.as_mut().expect("a tracker");
            tracker.title = table(key, "name").to_string();
            tracker.task = table(key, "do").to_string();
            // (A cell a stage opens is worded with the ability, which is the kit's.)
            let gives = Some(table(key, "gives")).filter(|gives| !gives.contains('{'));
            tracker.earns = Some(match gives {
                Some(gives) => (None, "", gives.to_string()),
                None => (None, "second", "Second move: Mend".to_string()),
            });
            let (canvas, state, _) = draw(size, &facts, false);
            whole(&format!("{key} at {size:?}"), &canvas, &state);
            let paper = rect_of(&state, "hud.tracker");
            let title = |s: &&ui::Seen| s.text == tracker_title(&facts) && s.id.is_none();
            let title = state.seen.iter().find(title).expect("the title");
            assert_eq!(title.style, Style::Title, "{key} at {size:?}");
            let mut on_paper = state.seen.iter().filter(|s| !apart(s.rect, paper));
            assert!(on_paper.all(|s| s.text != "kind/item"), "{key}: a flask");
            let count = state.seen.iter().find(|s| s.text.starts_with("Stage "));
            let count = count.expect("the count").rect;
            assert!(apart(title.rect, count), "{key} at {size:?}: {count:?}");
            assert!(count.x + count.w <= paper.x + paper.w, "{key}: {count:?}");
        }
    }
}

fn tracker_title(facts: &HudFacts) -> &str {
    facts.tracker.as_ref().map_or("", |t| t.title.as_str())
}

/// A name of 24 wide letters ends in dots clear of what stands after it: the Unbound mark,
/// a companion's state, the numbers of the one fought. (`whole`: no text over another.)
#[test]
fn the_longest_name_stands_clear_of_what_follows_it() {
    let long = "W".repeat(24);
    for size in SIZES {
        let mut facts = fight();
        facts.own.as_mut().expect("a body").name = long.clone();
        facts.squad[0].name = long.clone();
        facts.target.as_mut().expect("a target").name = long.clone();
        let (canvas, state, _) = draw(size, &facts, false);
        let at = format!("{}x{}", size.0, size.1);
        whole(&at, &canvas, &state);
        crate::ui::tests::words_apart(&state, &at);
        assert!(state.shows("..."), "{at}: {}", state.dump());
    }
}

/// The party's rows have no health on the wire: in a narrow frame they are a line high.
#[test]
fn a_row_without_health_leaves_no_empty_half() {
    let mut facts = fight();
    facts.squad.truncate(1);
    let high = |facts: &HudFacts| draw((1280.0, 720.0), facts, false).2.squad.h;
    let with = high(&facts);
    facts.squad[0].health = None;
    assert!(high(&facts) < with, "{} of {with}", high(&facts));
}

/// LOOK.md 13: tags whose plates would cross are stacked upward, the nearest lowest; a
/// stall's says that it sells; a sign's is the place's name.
#[test]
fn tags_that_would_cross_are_stacked() {
    // (Without the tracker, which one of them would be lifted under.)
    let mut facts = fight();
    facts.tracker = None;
    let (canvas, state, _) = draw((1280.0, 720.0), &facts, false);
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

/// MODES.md 5.6: Menu and Sit stand in the corner and stay there, whatever the tracker beside
/// them has to say and whether or not it is there: a thumb learns a button by its place.
#[test]
fn a_fingers_buttons_stay_where_they_are() {
    // A phone on its side, whole and with the browser's bars and the page's strip.
    for size in [(1560.0, 720.0), (2340.0, 1080.0), (1464.0, 560.0)] {
        let at = |facts: &HudFacts| {
            let (_, state, layout) = draw(size, facts, true);
            let buttons = touch_controls(size, layout.scale, Some(&layout), false, true);
            for id in ["hud.tracker", "hud.target"] {
                let Some(plate) = state.find_id(id) else {
                    continue;
                };
                for (button, r) in &buttons {
                    let own = matches!(button, TouchButton::Hot(_) | TouchButton::Journey);
                    assert!(
                        own || apart(*r, plate.rect),
                        "{button:?} on {id} at {size:?}"
                    );
                }
            }
            let mut fixed = buttons;
            fixed.retain(|(b, _)| !matches!(b, TouchButton::Hot(_) | TouchButton::Journey));
            fixed
        };
        let short = at(&arrival());
        assert_eq!(short, at(&fight()), "{size:?}");
        assert_eq!(short, at(&held()), "{size:?}");
        // Before a zone has said what to do there is no tracker, and the same corner.
        let scale = ui::scale_for(size, PANEL_UNITS, 0);
        let none = touch_controls(size, scale, None, false, true);
        assert_eq!(none[..2], short[..2], "{size:?}");
        for (i, (a, ra)) in short.iter().enumerate() {
            for (b, rb) in &short[..i] {
                assert!(apart(*ra, *rb), "{a:?} on {b:?} at {size:?}");
            }
        }
    }
}

/// TB-280: the element beside a name over a head stands on the name's line, a little larger
/// than its capitals, and inside the plate with two dots of rim over it and under it, at
/// every size of the HUD.
#[test]
fn an_element_over_a_head_is_inside_its_name_s_plate() {
    for size in [
        (1280.0, 720.0),
        (1920.0, 1080.0),
        (2560.0, 1384.0),
        (3840.0, 2160.0),
    ] {
        let mut canvas = Recorder::with_bundle(size.0, size.1);
        let mut state = ui::UiState::default();
        let input = UiInput::default();
        let ui = Ui::begin(&mut canvas, &mut state, &input, "hud", PANEL_UNITS);
        let row = tags();
        let row = row.iter().collect();
        let placed = place_tags(&ui, view_of(size), row, false, &[], &[], &[]);
        let marked: Vec<_> = placed.iter().filter(|p| p.tag.element.is_some()).collect();
        assert!(!marked.is_empty());
        let (side, capitals) = (element_side(&ui), ascent(&ui, Style::Small));
        assert!(
            side >= capitals && side <= capitals + 1.5 * ui.scale,
            "{side} {capitals}"
        );
        for p in marked {
            let words = ui.measure(Style::Small, &p.tag.name);
            assert!(
                p.plate.h - side >= 4.0 * ui.scale,
                "{side} in {:?}",
                p.plate
            );
            assert!(p.plate.w >= 10.0 * ui.scale + side + words, "{:?}", p.plate);
        }
    }
}

/// LOOK.md 13: in a phone's frame the one picked has its name, however far, and the three
/// nearest within eight metres; in the small face, without the element's picture; and over
/// its head or not at all, never on what it names.
#[test]
fn a_phone_names_the_one_picked_and_the_few_that_are_near() {
    let size = (2340.0, 1080.0);
    let tag = |id: u32, name: &str, x: f32, dist: f32| Tag {
        of: Some(id),
        at: Vec3::new(x, 300.0, 40.0),
        name: name.to_string(),
        side: TagSide::Body(BodySide::Foe),
        dist,
        element: Some(Element::Ground),
        health: Some(1.0),
        points: None,
    };
    let yard: Vec<Tag> = (0..8)
        .map(|i| {
            // (From the eye, which is far behind, the last is the nearest.)
            let (x, dist) = (i as f32 * 70.0 - 245.0, 600.0 - i as f32 * 20.0);
            tag(i, &format!("Dummy {i}"), x, dist)
        })
        .collect();
    let stand = Vec3::new(-245.0, 240.0, 40.0);
    let mut canvas = Recorder::with_bundle(size.0, size.1);
    let mut state = ui::UiState::default();
    let input = UiInput::default();
    let mut ui = Ui::begin_at(&mut canvas, &mut state, &input, "hud", PANEL_UNITS, 3);
    ui.touch = true;
    let names =
        |shown: Vec<&Tag>| -> Vec<String> { shown.iter().map(|t| t.name.clone()).collect() };
    assert_eq!(
        names(few_tags(&yard, None, stand)),
        ["Dummy 0", "Dummy 1", "Dummy 2"]
    );
    assert_eq!(
        names(few_tags(&yard, Some(7), stand)),
        ["Dummy 7", "Dummy 0", "Dummy 1", "Dummy 2"],
        "the one picked is far, and has its name first"
    );
    assert_eq!(
        names(few_tags(&yard, Some(1), stand)).len(),
        4,
        "and three beside it"
    );
    // What is said over the one picked (that the next tap strikes) is not left out for its name.
    let told = Tag {
        side: TagSide::Sign,
        element: None,
        health: None,
        ..tag(7, "Tap again to attack", 245.0, 460.1)
    };
    let yard: Vec<Tag> = yard.into_iter().chain([told]).collect();
    assert_eq!(
        names(few_tags(&yard, Some(7), stand))[..2],
        ["Dummy 7", "Tap again to attack"]
    );
    hud_tags(
        &mut ui,
        view_of(size),
        (&yard, Some(7), stand),
        &[],
        &[],
        &[],
    );
    assert!(ui.touch, "a finger's frame as before");
    ui.end();
    let drawn = |t: &str| canvas.texts.iter().any(|d| d.2 == t);
    assert!(drawn("Dummy 7") && drawn("Dummy 2") && !drawn("Dummy 3") && !drawn("Dummy 6"));
    assert!(drawn("Tap again to attack"));
    // One picked behind a nearer one, head over head: his is the plate that is left.
    let row = [
        tag(1, "Dummy 1", 0.0, 100.0),
        tag(8, "The one picked", 4.0, 300.0),
    ];
    let here = Vec3::new(0.0, 280.0, 40.0);
    let mut state = ui::UiState::default();
    let ui = Ui::begin(&mut canvas, &mut state, &input, "hud", PANEL_UNITS);
    let few = few_tags(&row, Some(8), here);
    let first = place_tags(&ui, view_of(size), few, true, &[], &[], &[]);
    assert_eq!(names(vec![first[0].tag]), ["The one picked"]);
    // A card over a head: the name is not put under it, on the body.
    let mut state = ui::UiState::default();
    let ui = Ui::begin(&mut canvas, &mut state, &input, "hud", PANEL_UNITS);
    let one = [tag(9, "Dummy 9", 0.0, 100.0)];
    let free = place_tags(
        &ui,
        view_of(size),
        one.iter().collect(),
        true,
        &[],
        &[],
        &[],
    );
    let head = free[0].plate;
    let card = [Rect::new(
        head.x - 200.0,
        0.0,
        head.w + 400.0,
        head.y + head.h - 6.0,
    )];
    let placed = |fingers| {
        let row = one.iter().collect();
        place_tags(&ui, view_of(size), row, fingers, &[], &[], &card).len()
    };
    assert_eq!((placed(true), placed(false)), (0, 1));
}

/// MODES.md 5.6: a finger's buttons stand clear of the tracker and of the bar; the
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
        // The objective's paper is its own button: the journey's map.
        if *button == TouchButton::Journey {
            assert_eq!(*r, tracker);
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

/// The magazine's plate is on none of a finger's buttons (it lay on *Jump* until
/// 2026-12-25), nor on the bar, while the hands reload either.
#[test]
fn the_magazine_keeps_clear_of_a_fingers_buttons() {
    for reloading in [false, true] {
        let mut facts = fight();
        facts.statuses.clear();
        facts.gun = Some(GunFacts {
            cone: 1.0,
            magazine: 1,
            reserve: 28,
            low: false,
            reloading,
        });
        for size in SIZES {
            let (_, state, layout) = draw(size, &facts, true);
            let plate = rect_of(&state, "hud.ammo");
            for cell in &layout.cells {
                assert!(apart(plate, *cell), "{size:?}: {plate:?} on the bar");
            }
            let buttons = touch_controls(size, layout.scale, Some(&layout), true, true);
            for (button, r) in &buttons {
                assert!(apart(plate, *r), "{size:?}: {plate:?} on {button:?}");
            }
        }
    }
}

/// START.md 5: the own part on the tracker is the zone's word for the stage's own trial,
/// while its fight is on and no longer. Nothing of one's own yet is a sentence of what would
/// count, by one's role, and not "0%"; some of it is how much, and how much makes the stage
/// one's own; enough of it is that it counts.
#[test]
fn the_own_part_is_the_zones_word() {
    use gm_net::control::{Acts, PartMix, TakingPart, Wash};
    const ASKED: gm_core::trial::Acts = gm_core::trial::Acts {
        struck: 8,
        guarded: 8,
        mended: 8,
    };
    let part = |part: u16, role: u8, mix: [u32; 4]| TakingPart {
        key: "gate".into(),
        part,
        need: 100,
        mix: PartMix::from(mix),
        acts: Acts::of([(part > 0) as u32, 0, 0, 0], ASKED),
        holding: false,
        role,
        wash: Wash::NotAsked,
        over: false,
        round: None,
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
        let share = ShareFacts::of(&part(0, role, [0; 4]));
        assert!(share.line.contains(words), "{share:?}");
        assert_eq!(share.bar, None);
        let all = said(&mut facts, Some(share));
        assert!(all.contains(words), "{all}");
        assert!(!all.contains("Your part") && !all.contains('%'), "{all}");
    }
    for (so_far, shown) in [(42, "Your part 4%"), (99, "Your part 9%")] {
        let share = ShareFacts::of(&part(so_far, 3, [1000, 0, 0, 0]));
        let all = said(&mut facts, Some(share));
        assert!(
            all.contains(shown) && all.contains("A tenth makes it yours."),
            "{all}"
        );
    }
    // A healer is nearer by her heals than by her share of a long fight, and passes by them.
    let heals = |n: u32| TakingPart {
        acts: Acts::of([0, 0, n, 0], ASKED),
        ..part(42, 0, [0, 0, 1000, 0])
    };
    let all = said(&mut facts, Some(ShareFacts::of(&heals(5))));
    assert!(
        all.contains("5 of 8") && all.contains("8 make it yours."),
        "{all}"
    );
    let all = said(&mut facts, Some(ShareFacts::of(&heals(9))));
    assert!(
        all.contains("You healed 9 times. That makes it yours."),
        "{all}"
    );
    let guards = |n: u32| TakingPart {
        acts: Acts::of([1, n, 0, 0], ASKED),
        ..part(131, 1, [100, 900, 0, 0])
    };
    let all = said(&mut facts, Some(ShareFacts::of(&guards(9))));
    assert!(
        all.contains("Your part 13%") && all.contains("you took their blows"),
        "{all}"
    );
    // A share falls again while the squad works on (100% after the first blow): it is no
    // promise until he has done enough of one kind.
    let all = said(&mut facts, Some(ShareFacts::of(&guards(2))));
    assert!(
        all.contains("Your part 13%") && all.contains("Enough so far."),
        "{all}"
    );
    // One in a thousand that counts (a stage that asks for any work at all) is not "0%".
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
    // Two cells told of in one breath are both lit, and what is long lit is not brought back.
    hud.light(1);
    hud.light(8);
    assert_eq!(hud.fresh_cells(), 1 | 8);
}

/// LOOK.md 3.2: one rule for every cell not earned yet: named as it will be (two lines
/// and all), the place that earns it on the foot of its box, dark but legible. Where a
/// place's name does not fit the box, its article goes, then the words.
#[test]
fn a_locked_cell_is_named_and_says_where_it_opens() {
    use gm_core::build::opens;
    let mut facts = fight();
    facts.cells[4] = locked(
        cell("4", keys::Action::Skill(2), "x", "Illusion Slash", "spell"),
        "gate",
        true,
        opens::SPELL,
    );
    for (size, fingers) in [
        ((1280.0, 720.0), false),
        ((1920.0, 1080.0), false),
        ((2560.0, 1440.0), false),
        ((1560.0, 720.0), true),
    ] {
        let (canvas, state, layout) = draw(size, &facts, fingers);
        whole("the locked cells", &canvas, &state);
        assert!(state.shows("#hud.cell.5 off") && state.shows("#hud.cell.6 off"));
        assert!(state.shows("#hud.cell.5 says \"Illusion Slash\""));
        for (word, inside) in [("Illusion", false), ("Slash", false), ("The Gate", true)] {
            // (The tracker's title says "The Gate" too, at the top of the frame.)
            let at = state
                .seen
                .iter()
                .find(|s| s.text == word && s.rect.y > size.1 * 0.5)
                .unwrap_or_else(|| panic!("{word:?} is drawn:\n{}", state.dump()))
                .rect;
            let r = layout.cells[4];
            let in_box = at.y >= r.y && at.y + at.h <= r.y + r.h;
            assert_eq!(in_box, inside, "{word:?} at {at:?}, the box {r:?}");
            assert!(
                at.x >= r.x - 6.0 * layout.scale && at.x + at.w <= r.x + r.w + 6.0 * layout.scale
            );
        }
        // The signature's form is not known before the rite: the cell's own name.
        assert!(state.shows("#hud.cell.6 says \"Signature\"") && state.shows("The Rite"));
    }
    let mut canvas = Recorder::with_bundle(1280.0, 720.0);
    let mut state = ui::UiState::default();
    let input = UiInput::default();
    let ui = Ui::begin(&mut canvas, &mut state, &input, "hud", PANEL_UNITS);
    let note = |stage: &str| {
        let c = cell("4", keys::Action::Skill(2), "x", "Gale", "spell");
        cell_note(&ui, &locked(c, stage, true, opens::SPELL))
    };
    assert_eq!(
        (note("yard").as_str(), note("gate").as_str()),
        ("The Yard", "The Gate")
    );
    // Every stage of the table says something that fits, or nothing.
    for stage in ["hall", "antechamber", "warden", "rite"] {
        let said = note(stage);
        assert!(
            ui.cell_note_fits(CELL * ui.scale, &said),
            "{stage}: {said:?}"
        );
    }
    ui.end();
}

/// LOOK.md 3.1: a row says what the companion does, as the zone said its mind has it: at
/// the own body's side only when it is there and has nothing else to do.
#[test]
fn a_row_says_what_the_companion_does() {
    let whom = |id: u32| if id == 9 { "the Warden" } else { "Ironclad" }.to_string();
    let near = MateSeen {
        id: 3,
        health: None,
        alive: Some(true),
        dist: 100.0,
        beside: true,
    };
    let far = MateSeen {
        dist: 736.0,
        beside: false,
        ..near
    };
    for (doing, seen, said) in [
        (Doing::Follow, near, "at your side"),
        (Doing::Follow, far, "follows you, 23 m"),
        (Doing::Fight(9), near, "fights the Warden"),
        (Doing::Fight(9), far, "fights the Warden"),
        (Doing::Heal(2), near, "heals Ironclad"),
        (Doing::Heal(1), near, "heals you"),
        (Doing::Heal(3), near, "heals itself"),
        (Doing::Wait(9), near, "waits for your first blow"),
        (Doing::Hold, far, "holding here"),
        (Doing::Move, far, "on the way"),
        (Doing::Holds(9), near, "holds the line for you"),
        (Doing::Spent, near, "out of MP, cannot heal"),
        (Doing::Rests, near, "sits to get MP back"),
    ] {
        assert_eq!(does(doing, Some(1), &seen, whom), said, "{doing:?}");
    }
    // It is at the side within 8 m, and stays there until it is 10 m away.
    assert!(beside(250.0, false) && !beside(270.0, false));
    assert!(beside(310.0, true) && !beside(330.0, true));
}

/// The `field`s of the table's rows of `family` (`[creature.warden]` `a`).
fn rows_of(family: &str, field: &str) -> Vec<String> {
    let table = include_str!("../../../../../assets/words/en.toml");
    let head = format!("[{family}.");
    let line = format!("{field} = \"");
    let mut out = Vec::new();
    let mut inside = false;
    for l in table.lines() {
        if l.starts_with('[') {
            inside = l.starts_with(&head);
        } else if inside && let Some(rest) = l.strip_prefix(&line) {
            out.push(rest.split('"').next().unwrap_or("").to_string());
        }
    }
    out
}

/// LOOK.md 3.1: whatever a companion does and whoever it does it to, its name and that
/// stand beside each other whole at every size.
#[test]
fn a_rows_words_never_meet() {
    let names = rows_of("companion", "name");
    let foes = rows_of("creature", "a");
    assert!(names.len() >= 7 && foes.len() >= 7);
    let mut does: Vec<String> = foes.iter().map(|f| format!("fights {f}")).collect();
    does.extend(names.iter().map(|n| format!("heals {n}")));
    does.extend(
        [
            "waits for your first blow",
            "follows you, 128 m",
            "heals itself",
        ]
        .map(str::to_string),
    );
    for size in SIZES {
        for chunk in does.chunks(3) {
            for name in &names {
                let mut facts = fight();
                facts.squad.truncate(chunk.len());
                for (mate, line) in facts.squad.iter_mut().zip(chunk) {
                    mate.name = name.clone();
                    mate.state = MateState::Here(line.clone());
                }
                let (_, state, _) = draw(size, &facts, size == (1560.0, 720.0));
                for (n, line) in chunk.iter().enumerate() {
                    let row = rect_of(&state, &format!("hud.squad.{}", n + 1));
                    let of = |text: &str| {
                        state
                            .seen
                            .iter()
                            .find(|s| {
                                s.id.is_none()
                                    && s.text == text
                                    && s.rect.x < row.x + row.w
                                    && s.rect.y >= row.y
                                    && s.rect.y <= row.y + row.h
                            })
                            .unwrap_or_else(|| panic!("{text:?}:\n{}", state.dump()))
                            .rect
                    };
                    let (a, b) = (of(name), of(line));
                    assert!(
                        apart(a, b) && b.x + b.w <= row.x + row.w + 1.0,
                        "{name} {a:?} meets {line:?} {b:?} at {size:?}"
                    );
                    assert!(a.y >= row.y && b.y + b.h <= row.y + row.h);
                }
            }
        }
    }
}

/// LOOK.md 3.7: one function says whose side a body is on.
#[test]
fn whose_side_a_body_is_on() {
    use BodySide::{Foe, Friend, Neutral};
    let none = (0, 0);
    // The own squad and party, whatever they are; the own team.
    assert_eq!(judge(true, none, None, false), Friend);
    assert_eq!(judge(false, (1, 1), None, false), Friend);
    // What fights is a foe before the first blow; the smith is not, in a fight or out.
    assert_eq!(judge(false, none, Some(false), false), Foe);
    assert_eq!(judge(false, none, Some(true), false), Neutral);
    assert_eq!(judge(false, none, Some(true), true), Neutral);
    // Another team's; a stranger, until the two are in a fight.
    assert_eq!(judge(false, (1, 2), None, false), Foe);
    assert_eq!(judge(false, none, None, false), Neutral);
    assert_eq!(judge(false, none, None, true), Foe);
    // Red is a foe's alone.
    assert_eq!(Foe.health_ink(), ui::HEALTH);
    assert_ne!(Friend.health_ink(), ui::HEALTH);
    assert_ne!(Neutral.health_ink(), ui::HEALTH);
}

/// LOOK.md 3.4: one that is no foe has no red frame, no elements and no "Weak to": what
/// it is, in words.
#[test]
fn a_townsman_chosen_is_told_and_not_weighed() {
    let mut facts = fight();
    facts.target = Some(TargetFacts {
        name: "Smith".to_string(),
        side: BodySide::Neutral,
        line: Some(rows_of("person", "line")[0].clone()),
        ..facts.target.unwrap()
    });
    facts.target.as_mut().unwrap().health = None;
    for size in SIZES {
        let (canvas, state, _) = draw(size, &facts, size == (1560.0, 720.0));
        whole("the smith", &canvas, &state);
        assert!(state.shows("#hud.target says \"Smith\"") && state.shows("Sells"));
        assert!(!state.shows("Weak to") && !state.shows("Ground"));
        assert!(apart(
            rect_of(&state, "hud.target"),
            rect_of(&state, "hud.tracker")
        ));
    }
}

/// The indicators of the plate of the one fought, in the order they were drawn.
fn indicators_of(state: &ui::UiState) -> Vec<(String, Rect)> {
    let on = state.seen.iter().filter_map(|s| {
        let key = s.id.as_ref()?.as_str().strip_prefix("hud.target.status.")?;
        Some((key.to_string(), s.rect))
    });
    on.collect()
}

fn holds(plate: Rect, r: Rect) -> bool {
    r.x >= plate.x
        && r.y >= plate.y
        && r.x + r.w <= plate.x + plate.w
        && r.y + r.h <= plate.y + plate.h
}

/// LOOK.md 3.4 (the director, 2026-12-27: "you see all buffs and debuffs on it, small
/// indicators are enough"): under the health of the one selected, friend or foe, every
/// status has its indicator, inside the plate at every size and under fingers too, with the
/// seconds under the one whose time is known and under no other; nothing of what they are is
/// in words; and the plate of one that has none is as it was.
#[test]
fn the_plate_of_the_one_fought_shows_every_status_on_it() {
    for size in SIZES {
        let touch = size == (1560.0, 720.0);
        for side in [BodySide::Foe, BodySide::Friend, BodySide::Neutral] {
            let mut facts = fight();
            facts.target.as_mut().unwrap().side = side;
            let (canvas, state, _) = draw(size, &facts, touch);
            let at = format!("{side:?} at {}x{}", size.0, size.1);
            whole(&at, &canvas, &state);
            let plate = rect_of(&state, "hud.target");
            let shown = indicators_of(&state);
            let keys: Vec<&str> = shown.iter().map(|(key, _)| key.as_str()).collect();
            assert_eq!(keys, ["burn", "chill", "fortify"], "{at}");
            assert!(
                shown.iter().all(|(_, r)| holds(plate, *r)),
                "{at}: {shown:?}"
            );
            // The seconds: under the burn, on the plate; none under the others.
            let under = |r: Rect| {
                let foot = Rect::new(r.x, r.y + r.h, r.w, r.h * 0.5);
                let on = |s: &&ui::Seen| s.id.is_none() && s.rect.meet(foot).is_some();
                state.seen.iter().find(on).map(|s| (s.text.clone(), s.rect))
            };
            let (secs, r) = under(shown[0].1).expect("the burn's time");
            assert!(secs == "4" && holds(plate, r), "{at}: {secs} {r:?}");
            // No line of what they do is left on it.
            let words = |status: &OnTarget| !state.shows(&status.line);
            assert!(
                facts.target.as_ref().unwrap().statuses.iter().all(words),
                "{at}"
            );
            facts.target.as_mut().unwrap().statuses.clear();
            let bare = rect_of(&draw(size, &facts, touch).1, "hud.target");
            assert!(plate.h > bare.h, "{at}: {plate:?} against {bare:?}");
        }
    }
}

/// However many there are, each has its indicator: they go on in a next row where the plate
/// ends, none on another, and the plate and its elements are under the last of them.
#[test]
fn the_indicators_wrap_inside_the_plate() {
    let mask = Status::ALL.into_iter().fold(0, |m, s| m | 1 << s.index());
    for size in SIZES {
        let touch = size == (1560.0, 720.0);
        let mut facts = fight();
        let now = web_time::Instant::now();
        let put = [(7, Status::Venom, now), (7, Status::Slow, now + NINE)];
        let on = statuses_on(7, mask, &put, now, None);
        facts.target.as_mut().unwrap().statuses = on;
        let (canvas, state, _) = draw(size, &facts, touch);
        let at = format!("{}x{}", size.0, size.1);
        whole(&at, &canvas, &state);
        let plate = rect_of(&state, "hud.target");
        let shown = indicators_of(&state);
        assert_eq!(shown.len(), Status::ALL.len(), "{at}");
        for (i, (key, r)) in shown.iter().enumerate() {
            assert!(holds(plate, *r), "{at}: {key} {r:?} in {plate:?}");
            assert!(shown[..i].iter().all(|(_, o)| apart(*r, *o)), "{at}: {key}");
        }
        assert!(shown.last().unwrap().1.y > shown[0].1.y, "{at}: one row");
    }
}

const NINE: std::time::Duration = std::time::Duration::from_secs(9);

/// The banner of what the game says hangs under the plate of the one fought, however high its
/// statuses make it, and in its lane's own place where there is nobody or the plate is low.
#[test]
fn the_banner_hangs_under_the_plate_of_the_one_fought() {
    for size in SIZES {
        let touch = size == (1560.0, 720.0);
        let lanes = |facts: &HudFacts| {
            let (_, state, layout) = draw(size, facts, touch);
            let own = crate::notice::HudLayout::of(size, layout.scale, touch);
            let mut at = own;
            layout.lanes(&mut at);
            (own.banner, at.banner, state)
        };
        let (own, moved, state) = lanes(&fight());
        let plate = rect_of(&state, "hud.target");
        assert!(apart(moved, plate), "{size:?}: {moved:?} on {plate:?}");
        assert!(moved.y >= own.y && moved.h > 0.0, "{size:?}: {moved:?}");
        let (own, still, _) = lanes(&arrival());
        assert_eq!(own, still, "{size:?}");
    }
}

#[test]
fn a_cell_s_tip_lies_over_the_notices_and_the_rest_of_the_hud_under_the_screens() {
    let size = (1920.0, 1080.0);
    let mut facts = fight();
    let (_, _, layout) = draw(size, &facts, false);
    let line = "Attack, at a target up to 30 m away";
    facts.tip = Some((1, vec![(line.to_string(), [1.0; 4])]));
    let (x, y) = layout.cells[1].centre();
    let tags = tags();
    let mut canvas = Recorder::with_bundle(size.0, size.1);
    let mut state = ui::UiState::default();
    for time in [1.0, 1.5] {
        canvas.texts.clear();
        canvas.text_layers.clear();
        let input = UiInput {
            cursor: (x, y),
            last_cursor: (x, y),
            time,
            ..UiInput::default()
        };
        let view = HudView {
            tags: &tags,
            picked: None,
            stand: Vec3::ZERO,
            pops: &[],
            first_person: false,
            hurt: 0.0,
            chosen: 0,
            combo: (0, f32::MAX),
            zoom: 1.0,
            touch: TouchHud {
                buttons: &[],
                held: Vec::new(),
                stick: None,
            },
            fingers: false,
            over: &[],
            windows: &[],
        };
        build_hud(&mut canvas, &mut state, &input, &facts, self::view(), view);
    }
    let drawn = canvas.texts.iter().zip(&canvas.text_layers);
    let (tip, hud): (Vec<_>, Vec<_>) = drawn.partition(|((_, _, text), _)| text == line);
    assert_eq!(tip.len(), 1, "{}", state.dump());
    assert_eq!(*tip[0].1, ui::LAYER_OVER);
    assert!(hud.iter().any(|((_, _, text), _)| text == "3"), "a key cap");
    for ((_, _, text), layer) in hud {
        assert_eq!(*layer, ui::LAYER_PLATES, "{text}");
    }
    assert_eq!(canvas.layer, ui::LAYER_PLATES, "what is drawn next");
}

/// A pointer that rests on an indicator is told what it is: the name, whether it harms and
/// for how long yet, and what it does; it stands beside it, not over it.
#[test]
fn an_indicator_says_what_it_is_under_the_pointer() {
    let facts = fight();
    let (_, state, _) = draw((1920.0, 1080.0), &facts, false);
    for (n, (key, r)) in indicators_of(&state).into_iter().enumerate() {
        let mut canvas = Recorder::with_bundle(1920.0, 1080.0);
        let mut state = ui::UiState::default();
        for time in [1.0, 1.5] {
            let cursor = (r.x + r.w * 0.5, r.y + r.h * 0.5);
            let input = UiInput {
                cursor,
                last_cursor: cursor,
                time,
                ..UiInput::default()
            };
            let mut ui = Ui::begin(&mut canvas, &mut state, &input, "hud", PANEL_UNITS);
            let layout = HudPlaces::of(&ui, facts.cells.iter().map(|c| c.count.is_some()));
            let target = facts.target.as_ref().unwrap();
            let plate = super::foe::target_plate(&ui, target, &layout);
            super::foe::hud_target(&mut ui, target, &layout, plate);
            ui.end();
        }
        let tip = state.seen.iter().find(|s| s.text.starts_with("tooltip: "));
        let tip = tip.unwrap_or_else(|| panic!("{key} has a tip:\n{}", state.dump()));
        let on = &facts.target.as_ref().unwrap().statuses[n];
        let word = if on.harm {
            W::StatuswordHarm
        } else {
            W::StatuswordBoon
        };
        for said in [on.name.as_str(), w(word), on.line.as_str()] {
            assert!(tip.text.contains(said), "{key}: {}", tip.text);
        }
        assert_eq!(tip.text.contains("4 s left"), key == "burn", "{}", tip.text);
        assert!(apart(tip.rect, r), "{key}: {:?} over {r:?}", tip.rect);
    }
}

/// LOOK.md 3.4: every status the zone says a body has is told, one for every bit of its mask,
/// the harmful ones first, each with a line about another; and the time is the own hand's, of
/// this body and no other, while it lasts.
#[test]
fn what_is_on_a_body_is_what_the_zone_says_and_the_time_is_the_own_hand_s() {
    let pack = gm_core::sim::test_content::pack(gm_core::tick::TickRate::COMBAT);
    let mut all: Vec<(Status, u32)> = Vec::new();
    for preset in &pack.builds {
        let sheet = gm_core::build::Sheet::new(preset.build.clone(), &pack, 1);
        for (status, ticks) in kit_puts(&sheet.kit) {
            let name = &preset.name;
            assert!(!status.is_boon() && ticks > 0, "{name}: {status:?}");
            all.push((status, ticks));
        }
    }
    assert!(all.iter().any(|(s, _)| *s == Status::Chill), "{all:?}");
    let now = web_time::Instant::now();
    let later = |secs: u64| now + std::time::Duration::from_secs(secs);
    let bit = |s: Status| 1u32 << s.index();
    for status in Status::ALL {
        let on = statuses_on(7, bit(status), &[], now, None);
        let [only] = &on[..] else {
            panic!("{status:?}: {on:?}")
        };
        assert_eq!((only.key, only.harm), (status.name(), !status.is_boon()));
        assert_eq!(Some(only.name.as_str()), find("status", only.key, "name"));
        // (A cleanse and a dispel are never on anybody.)
        assert!(
            status.is_instant() || !only.line.is_empty() && !only.line.contains("You"),
            "{only:?}"
        );
    }
    let put = [
        (7, Status::Burn, later(4)),
        (7, Status::Slow, later(9)),
        (7, Status::Venom, later(9)),
        (8, Status::Chill, later(2)),
    ];
    // The body has a burn and a venom of the own hand's, a chill of somebody's, and a boon.
    let mask = [Status::Haste, Status::Burn, Status::Chill, Status::Venom]
        .into_iter()
        .fold(0, |m, s| m | bit(s));
    let told = |now| -> Vec<(&str, Option<u32>)> {
        let on = statuses_on(7, mask, &put, now, None);
        on.iter().map(|on| (on.key, on.left)).collect()
    };
    let without = [
        ("burn", None),
        ("chill", None),
        ("venom", None),
        ("haste", None),
    ];
    assert_eq!(told(now), [&[("burn", Some(5))], &without[1..]].concat());
    // Its time over, the status is told while the zone says it is there, without a time.
    assert_eq!(told(later(30)), without);
    assert!(statuses_on(7, 0, &put, now, None).is_empty());
}

/// The time counts down from the blow: the pulses of the harm it put there, words of the own
/// hand as well, do not begin it again; the next blow does.
#[test]
fn a_burn_s_own_pulses_do_not_begin_its_time_again() {
    let rate = gm_core::tick::TickRate::TOWN;
    let secs = |n: u32| std::time::Duration::from_secs(n as u64);
    let begun = web_time::Instant::now();
    let puts = [
        (Status::Burn, 5 * rate.hz()),
        (Status::Chill, 14 * rate.hz()),
    ];
    let burns = 1u32 << Status::Burn.index();
    let both = burns | 1 << Status::Chill.index();
    let mut hud = HudState::default();
    let mut hit = |stamp: u32, mask: u32, at: u32| {
        let word = crate::fx::Word {
            stamp,
            by: 1,
            said: crate::fx::Said::Hit {
                on: 7,
                at: Vec3::ZERO,
                amount: 1,
                absorbed: 0,
                matchup: None,
                killed: false,
                ability: 0,
            },
        };
        let now = begun + secs(at);
        hud.put_by((7, &word), mask, &puts, rate, now);
        let on = statuses_on(7, both, &hud.put, now, None);
        on.iter().map(|on| on.left).collect::<Vec<_>>()
    };
    // The first blow, on a pulse's tick or not, begins both.
    let whole = hit(rate.hz() * 10, 0, 0);
    assert_eq!(whole, [Some(6), Some(15)]);
    for second in 1..=4 {
        let left = hit(rate.hz() * (10 + second), both, second);
        assert_eq!(left, [Some(6 - second), Some(15 - second)]);
    }
    // The last pulse comes as the burn's time ends, or a little later: the chill goes on.
    assert_eq!(hit(rate.hz() * 16, both, 6), [None, Some(9)]);
    // A blow between two pulses begins both again.
    assert_eq!(hit(rate.hz() * 16 + 7, both, 6), whole);
    // One on a pulse's tick begins what the body did not have yet, and no more.
    assert_eq!(hit(rate.hz() * 18, burns, 8), [Some(4), Some(15)]);
}

/// LOOK.md 3.7: nothing that follows the world lies under a plate that stands still: a
/// name whose head is behind one stops at its edge or is not drawn, the way's mark goes
/// beside it or becomes the plate at the frame's edge, and that covers no button.
#[test]
fn nothing_of_the_world_lies_under_a_plate() {
    let names = ["The Warden", "Shield-bearer", "Mira", "Training Dummy"];
    for (size, fingers) in SIZES.iter().map(|s| (*s, *s == (1560.0, 720.0))) {
        for facts in [fight(), arrival()] {
            let mut canvas = Recorder::with_bundle(size.0, size.1);
            let mut state = ui::UiState::default();
            let input = UiInput::default();
            let mut ui = Ui::begin(&mut canvas, &mut state, &input, "hud", PANEL_UNITS);
            ui.touch = fingers;
            let ui = ui;
            let layout = HudPlaces::of(&ui, facts.cells.iter().map(|c| c.count.is_some()));
            let buttons = if fingers {
                touch_controls(size, layout.scale, Some(&layout), false, true)
            } else {
                Vec::new()
            };
            // A toast that is up, under the tracker's column.
            let toast = [Rect::new(size.0 * 0.8, size.1 * 0.42, size.0 * 0.18, 40.0)];
            let view = HudView {
                tags: &[],
                picked: None,
                stand: Vec3::ZERO,
                pops: &[],
                first_person: false,
                hurt: 0.0,
                chosen: 0,
                combo: (0, 9.0),
                zoom: 1.0,
                touch: TouchHud {
                    buttons: &buttons,
                    held: Vec::new(),
                    stick: None,
                },
                fingers,
                over: &toast,
                windows: &[],
            };
            let still = plates(&ui, &facts, &layout, &view).all;
            let free = |r: Rect, what: &str| {
                for p in &still {
                    assert!(apart(r, *p), "{what} {r:?} on {p:?} at {size:?}");
                }
                assert!(r.x >= 0.0 && r.y >= 0.0 && r.x + r.w <= size.0 && r.y + r.h <= size.1);
            };
            let vp = view_of(size);
            let mut drawn = 0;
            for (x, z) in (-12..=12).flat_map(|x| (-6..=8).map(move |z| (x, z))) {
                let at = Vec3::new(x as f32 * 40.0, 300.0, 40.0 + z as f32 * 28.0);
                let row: Vec<Tag> = names
                    .iter()
                    .enumerate()
                    .map(|(i, name)| Tag {
                        of: None,
                        at: at + Vec3::X * 25.0 * i as f32,
                        name: name.to_string(),
                        side: TagSide::Body(BodySide::Foe),
                        dist: 300.0 + i as f32,
                        element: Some(Element::Ground),
                        health: Some(1.0),
                        points: None,
                    })
                    .collect();
                let goal = GoalFacts {
                    at: at - Vec3::Z * 40.0,
                    name: "Sparring Master".to_string(),
                    dist: 1024.0,
                    here: false,
                };
                // The way first, then the names, which keep clear of it too.
                let (marks, edge) = match way_of(&ui, vp, &goal, &still).expect("a way") {
                    Way::There { mark, words, .. } => (vec![mark, words], None),
                    Way::Edge { plate, .. } => (vec![], Some(plate)),
                };
                for r in marks.iter().chain(&edge) {
                    free(*r, "the way");
                }
                let all: Vec<Rect> = still.iter().copied().chain(edge).collect();
                let row = row.iter().collect();
                let placed = place_tags(&ui, vp, row, fingers, &[], &marks, &all);
                drawn += placed.len();
                for (i, p) in placed.iter().enumerate() {
                    free(p.plate, "a name");
                    for r in marks.iter().chain(&edge) {
                        assert!(apart(p.plate, *r), "a name on the way at {size:?}");
                    }
                    for q in &placed[..i] {
                        assert!(apart(p.plate, q.plate), "{size:?}");
                    }
                }
            }
            assert!(drawn > 300, "{drawn} names drawn at {size:?}");
        }
    }
}

/// A-38 of the playtest: a window lay over the tracker's last line and showed half of it.
/// The tracker steps back while one is over it, and what hangs under it does not move.
#[test]
fn the_tracker_steps_back_while_a_window_is_over_it() {
    let facts = arrival();
    for size in SIZES {
        let (_, state, layout) = draw(size, &facts, false);
        let paper = rect_of(&state, "hud.tracker");
        let window = Rect::new(paper.x - 40.0, paper.y + paper.h - 4.0, 200.0, 200.0);
        for (window, there) in [(window, false), (Rect::new(0.0, 0.0, 9.0, 9.0), true)] {
            let mut canvas = Recorder::with_bundle(size.0, size.1);
            let mut state = ui::UiState::default();
            let view = HudView {
                picked: None,
                stand: Vec3::ZERO,
                tags: &[],
                pops: &[],
                first_person: false,
                hurt: 0.0,
                chosen: 0,
                combo: (0, 9.0),
                zoom: 1.0,
                touch: TouchHud::default(),
                fingers: false,
                over: &[],
                windows: &[window],
            };
            let input = UiInput::default();
            let now = build_hud(&mut canvas, &mut state, &input, &facts, view_of(size), view);
            assert_eq!(state.find_id("hud.tracker").is_some(), there, "{size:?}");
            assert_eq!(now.toast, layout.toast, "{size:?}: the toasts jump");
        }
    }
}

/// On a phone the squad's plate reached into the log's: the log keeps under it, in the
/// lesson's place while there is none, and always has a row.
#[test]
fn the_log_keeps_under_the_squad() {
    for (size, touch) in SIZES.iter().map(|s| (*s, *s == (1560.0, 720.0))) {
        for lesson in [false, true] {
            let (_, _, layout) = draw(size, &fight(), touch);
            let s = layout.scale;
            let mut at = crate::notice::HudLayout::of(size, s, touch);
            layout.lanes(&mut at);
            let foot = at.teach.y + at.teach.h;
            at.log_under_squad(lesson);
            assert!(at.chat.h >= 20.0 * s, "{size:?}: {:?}", at.chat);
            // (A frame of fewer than 640 by 360 dots holds no HUD of the mockups.)
            if size.0 >= 640.0 * s && size.1 >= 360.0 * s {
                let under = layout.squad.y + layout.squad.h;
                let room = if lesson { 4.0 * s } else { 0.0 };
                assert!(at.chat.y + room >= under, "{size:?}: {:?}", at.chat);
                assert!(!at.low || at.chat.y + at.chat.h <= foot, "{size:?}");
            }
        }
    }
}

/// A-13: whatever sits in a locked cell, wherever it is earned, its press is answered with one
/// short sentence that names both.
#[test]
fn a_locked_cell_says_whose_it_is_and_where_it_is_earned() {
    use gm_core::build::opens;
    let action = keys::Action::Skill(2);
    let mut most = 0;
    for name in rows_of("ability", "name") {
        for stage in ["yard", "gate", "hall", "warden"] {
            let c = locked(
                cell("2", action, "any", &name, "spell"),
                stage,
                true,
                opens::SPELL,
            );
            let said = c.why_locked();
            assert_eq!(said, format!("{name} is earned at {}.", stage_place(stage)));
            most = most.max(said.chars().count());
        }
    }
    assert!((20..=60).contains(&most), "{most}");
    let rite = gm_net::control::RITE;
    let c = locked(
        cell("3", action, "signature", "Signature", "signature"),
        rite,
        false,
        opens::SIGNATURE,
    );
    assert_eq!(c.why_locked(), "Your signature is earned at the Rite.");
    let mut c = locked(
        cell("2", action, "any", "Kick", "second"),
        "",
        false,
        opens::SECOND,
    );
    c.earned_at = None;
    assert_eq!(c.why_locked(), "You have not earned that yet.");
}

#[test]
fn another_zone_forgets_all_of_the_last_one_but_the_character_s_own() {
    use gm_net::control::{Acts, Journey, Lesson, PartMix, TakingPart, Wash};
    let now = Instant::now();
    let part = TakingPart {
        key: "gate".into(),
        part: 0,
        need: 100,
        mix: PartMix::from([0; 4]),
        acts: Acts::of([0; 4], gm_core::trial::Acts::default()),
        holding: false,
        role: 0,
        wash: Wash::NotAsked,
        over: false,
        round: None,
    };
    let journey = Journey {
        passed: vec!["arrival".into(), "yard".into()],
        bound: false,
    };
    let mut hud = HudState {
        journey: Some(journey.clone()),
        fresh: Some((1, now)),
        fought: Some((7, now)),
        part: Some(part),
        way_to: Some("gate".into()),
        struck: true,
        taught: Some(Taught {
            by: 7,
            said: Lesson::NotYet,
            at: now,
        }),
        shown: vec!["smith".into()],
        closes: Some(now),
        came: Some(4000),
        ..HudState::default()
    };
    hud.order.again = Some(now);
    assert_eq!(hud.fought_now(), Some(7));
    let hud = hud.in_another_zone();
    assert_eq!(hud.fought_now(), None);
    assert!(hud.part.is_none() && hud.taught.is_none());
    assert!(hud.order.again.is_none() && hud.closes.is_none() && hud.came.is_none());
    assert_eq!(hud.journey, Some(journey));
    assert_eq!(hud.fresh_cells(), 1);
    assert_eq!(hud.way_to.as_deref(), Some("gate"));
    assert!(hud.struck);
    assert_eq!(hud.shown, ["smith"]);
}

/// START.md 5, "A stage's goal in its own zone" (W6's E9): a goal of the stage's key marks
/// it in the stage's zone; in another zone's map only where it is no raid's map. So the
/// Dungeon's altar room does not catch the pointer of the valley's Rite, while today's
/// Town's altar still stands in for the Dungeon's.
#[test]
fn a_stage_s_goal_counts_in_its_own_zone() {
    assert!(goal_counts("town", "town", false));
    assert!(goal_counts("dungeon", "dungeon", true));
    assert!(
        !goal_counts("town", "dungeon", true),
        "the way out, not the altar room"
    );
    assert!(
        goal_counts("dungeon", "town", false),
        "the Town's altar, not the door"
    );
}

/// START.md 5, "A mark over brother Toma" (TB-294): the mark is on his own name, at its left
/// end, and goes where the name goes: the Sparring Master behind him, whose name is lifted
/// over Toma's, has none under his; with words said over Toma's head his name keeps off
/// them, and the mark with it. Every giver who waits has his; nobody has one with nothing
/// to ask. Too far for a name (or, in a phone's frame, not among the few named), the mark
/// stands alone over his head, never by another's name.
#[test]
fn a_giver_s_mark_is_on_his_own_name() {
    let court = court();
    let draw = |size, facts: &HudFacts| draw_under(size, facts, false, &[], (0, 9.0), &[], &court);
    for size in SIZES {
        let s = ui::scale_for(size, PANEL_UNITS, 0);
        let mut speaking = toma();
        speaking.speech = lesson().speech;
        for (case, facts) in [("marked", toma()), ("words over him", speaking)] {
            let at = format!("{case} at {size:?}");
            let (canvas, state, _) = draw(size, &facts);
            whole(&at, &canvas, &state);
            assert_contrast(&canvas, "hud", 4.5, &[]);
            let mark = rect_of(&state, "hud.asks.7");
            let name = |n: &str| {
                let text = canvas.texts.iter().find(|t| t.2 == n);
                text.map(|t| (t.0, t.1))
                    .unwrap_or_else(|| panic!("{n}, {at}"))
            };
            let (toma, master) = (name("Brother Toma"), name("Sparring Master"));
            let before = toma.0 - (mark.x + mark.w);
            assert!((0.0..=4.0 * s).contains(&before), "before his name, {at}");
            assert!(
                mark.y <= toma.1 && toma.1 < mark.y + mark.h,
                "on its line, {at}"
            );
            assert!(
                master.1 + mark.h <= mark.y,
                "the master's name over it, {at}"
            );
            assert!(state.find_id("hud.asks.8").is_none(), "{at}");
        }
        let mut both = toma();
        both.asks.push((8, court[1].at));
        let (canvas, state, _) = draw(size, &both);
        whole(&format!("both at {size:?}"), &canvas, &state);
        assert!(apart(
            rect_of(&state, "hud.asks.7"),
            rect_of(&state, "hud.asks.8")
        ));
        let (_, state, _) = draw(size, &arrival());
        let marks = state.seen.iter().filter_map(|s| s.id.as_ref());
        let mut marks = marks.filter(|id| id.as_str().starts_with("hud.asks."));
        assert!(
            marks.next().is_none(),
            "a mark with nothing to ask at {size:?}"
        );
        // Too far for a name (from the court, from the gate): the mark alone over his head,
        // but not where it would stand by another's name.
        let cam = Vec3::new(0.0, 0.0, 40.0);
        let behind = cam + (court[1].at - cam) * 3.0;
        let mut afar = arrival();
        afar.asks = vec![(TOMA, behind)];
        let alone = |tags: &[Tag]| draw_under(size, &afar, false, &[], (0, 9.0), &[], tags);
        let (canvas, state, _) = alone(&[]);
        whole(&format!("afar at {size:?}"), &canvas, &state);
        rect_of(&state, "hud.asks.7");
        let (_, state, _) = alone(&court[1..]);
        assert!(
            state.find_id("hud.asks.7").is_none(),
            "alone by the master's name at {size:?}"
        );
    }
    // A phone's frame names only the near: there the two, further than eight metres, have no
    // names, and Toma's mark stands alone over his head.
    let size = (2340.0, 1080.0);
    let mut canvas = Recorder::with_bundle(size.0, size.1);
    let mut state = ui::UiState::default();
    let input = UiInput::default();
    let mut ui = Ui::begin_at(&mut canvas, &mut state, &input, "hud", PANEL_UNITS, 3);
    ui.touch = true;
    hud_tags(
        &mut ui,
        view_of(size),
        (&court, None, Vec3::ZERO),
        &[(TOMA, court[0].at)],
        &[],
        &[],
    );
    ui.end();
    assert!(state.find_id("hud.asks.7").is_some());
    let drawn = |t: &str| canvas.texts.iter().any(|d| d.2 == t);
    assert!(!drawn("Brother Toma") && !drawn("Sparring Master"));
}

/// START.md 5, "A second line under the objective line": what the question heard last asks,
/// set apart after all of the stage's own lines (its task, what it earns) under the label
/// that names who asks ("Brother Toma asks"; TB-306: the longest giver's name of the pack's
/// persons), inside the objective's paper at every size, whole with the longest `do` line and
/// the longest ability name (TB-221 review, F1).
#[test]
fn the_question_heard_last_stands_under_the_objective() {
    let longest = ability_names()
        .into_iter()
        .max_by_key(|n| n.len())
        .expect("names");
    let lines = ["toma_attack", "toma_body", "toma_second", "toma_weapon"];
    let line = lines
        .iter()
        .map(|k| gm_words::find("quest", k, "do").expect("a do line"))
        .max_by_key(|l| l.len())
        .expect("lines");
    let said = gm_words::fill(line, &[("ability", longest.as_str().into())]);
    // (Persons who stay whatever the land's people become: a person's coming or going must not
    // break this.)
    let who = ["toma", "prior", "ciril", "porter"]
        .map(|role| gm_words::find("person", role, "name").expect("a person's name"))
        .into_iter()
        .max_by_key(|n| n.chars().count())
        .expect("names");
    let label = gm_words::say(gm_words::W::QuestionsAsks, &[("who", who.into())]);
    for size in SIZES {
        let mut facts = arrival();
        let asked = (label.clone(), said.clone());
        facts.tracker.as_mut().expect("a tracker").question = Some(asked);
        let (canvas, state, _) = draw(size, &facts, size == (1560.0, 720.0));
        whole(&format!("asked at {size:?}"), &canvas, &state);
        let (q, paper) = (
            rect_of(&state, "hud.question"),
            rect_of(&state, "hud.tracker"),
        );
        assert!(
            q.y >= paper.y && q.y + q.h <= paper.y + paper.h,
            "{q:?} in {paper:?}"
        );
        let below = |text: &str| {
            let seen = state.seen.iter().find(|s| s.text == text);
            let r = seen
                .unwrap_or_else(|| panic!("{text:?}: {}", state.dump()))
                .rect;
            r.y + r.h <= q.y
        };
        assert!(below("Second move: Mend"), "after what the stage earns");
        assert!(below(&label), "under its label");
        assert!(
            state.shows(&format!("#hud.question says \"{said}\"")),
            "{}",
            state.dump()
        );
    }
}

/// TB-221 review, F3: while a window is up, nothing is said over a head and no giver is
/// marked under it: under the window, a person's words ran down across the bar. (Since
/// TB-294 the mark is on the giver's name, which keeps off a window as every name does.)
#[test]
fn nothing_stands_over_a_head_while_a_window_is_up() {
    let size = (1920.0, 1080.0);
    let window = [Rect::new(340.0, 190.0, 1240.0, 700.0)];
    let mut speaking = toma();
    speaking.speech = lesson().speech;
    let (_, state, _) = draw(size, &speaking, false);
    assert!(state.shows(&speaking.speech.as_ref().expect("words").words));
    let under = |facts: &HudFacts| draw_under(size, facts, false, &[], (0, 9.0), &window, &court());
    let (_, state, _) = under(&speaking);
    let words = &speaking.speech.as_ref().expect("words").words;
    assert!(
        !state.seen.iter().any(|s| &s.text == words),
        "{}",
        state.dump()
    );
    let (_, state, _) = under(&toma());
    assert!(state.find_id("hud.asks.7").is_none());
}
