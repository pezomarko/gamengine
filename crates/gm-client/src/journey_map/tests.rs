use super::medal::MET;
use super::path::{HALO, Plan};
use super::*;
use crate::character::tests::Scene;
use crate::ui::tests::{Recorder, SIZES, tidy_in};
use crate::ui::{SeenKind, UiInput, UiState};
use gm_core::build::AfterDef;
use gm_net::control::Journey;

/// The frames the map is held to: every screen's.
fn sizes() -> impl Iterator<Item = (f32, f32)> {
    SIZES.into_iter().chain(MORE)
}

const MORE: [(f32, f32); 10] = [
    (960.0, 540.0),
    (1600.0, 880.0),
    (1600.0, 900.0),
    (1600.0, 1000.0),
    (1600.0, 1200.0),
    (1680.0, 940.0),
    (1680.0, 1050.0),
    (1706.0, 1000.0),
    (1920.0, 900.0),
    (1920.0, 940.0),
];

/// The bundle's manifest, for the faces.
fn manifest() -> Manifest {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/built/content/manifest.gmc"
    );
    Manifest::decode(&std::fs::read(path).expect("the committed manifest")).expect("it reads")
}

thread_local! {
    /// The committed atlas, read once.
    static BUNDLE: Recorder = Recorder::with_bundle(1.0, 1.0);
}

/// A canvas of `size` with the bundle's faces and skin.
fn canvas(size: (f32, f32)) -> Recorder {
    Recorder {
        size,
        faces: BUNDLE.with(|b| b.faces.clone()),
        ..Recorder::default()
    }
}

struct Bench {
    map: JourneyMap,
    scene: Scene,
    ways: Vec<Option<Way>>,
    lost: Vec<Option<Lost>>,
    washing: Option<&'static str>,
    foot: Vec<(String, &'static str)>,
    zone: &'static str,
    manifest: Manifest,
    st: UiState,
    size: (f32, f32),
}

/// The scene's journey with the first `n` stages passed; with all of them, bound.
fn walked(body: &str, n: usize) -> Scene {
    let mut scene = Scene::of(body);
    scene.pack.after = ["arena", "smith", "hire"]
        .map(|key| AfterDef {
            key: key.into(),
            zone: if key == "arena" { "arena" } else { "town" }.into(),
            ..AfterDef::default()
        })
        .to_vec();
    let stages = &scene.pack.stages;
    let passed = stages.iter().take(n).map(|s| s.trial.clone()).collect();
    scene.journey = Some(Journey {
        passed,
        bound: n == stages.len(),
    });
    scene.worn.spell = scene.pack.find("firebolt");
    scene
}

impl Bench {
    fn new(body: &str, passed: usize) -> Bench {
        let scene = walked(body, passed);
        // The town's marks: its own stages', the way to the dungeon, an altar's.
        let ways = scene
            .pack
            .stages
            .iter()
            .map(|s| {
                Some(Way {
                    in_map: s.zone == "town" || s.key == "rite",
                    far: (s.key != "arrival").then_some(1312.0),
                })
            })
            .collect();
        Bench {
            map: JourneyMap::on(None),
            scene,
            ways,
            lost: Vec::new(),
            washing: None,
            foot: Vec::new(),
            zone: "town",
            manifest: manifest(),
            st: UiState::default(),
            size: (1920.0, 1080.0),
        }
    }

    fn frame_on(&mut self, canvas: &mut Recorder, input: &UiInput, touch: bool) -> MapAction {
        let mut ui = Ui::begin(canvas, &mut self.st, input, "journey", NEED.0);
        ui.touch = touch;
        ui.fit_window(NEED.0, NEED.1);
        let mut hands = self.scene.hands;
        if touch {
            hands.platform = Platform::Touch;
        }
        let view = MapView {
            walk: Walk {
                pack: &self.scene.pack,
                journey: self.scene.journey.as_ref(),
                struck: false,
                build: &self.scene.build,
                worn: &self.scene.worn,
            },
            name: "Vesna",
            hands,
            zone: self.zone,
            ways: &self.ways,
            lost: &self.lost,
            washing: self.washing,
            foot: &self.foot,
            manifest: Some(&self.manifest),
        };
        let action = self.map.frame(&mut ui, &view);
        ui.end();
        action
    }

    fn frame(&mut self, input: &UiInput) -> MapAction {
        let mut canvas = canvas(self.size);
        self.frame_on(&mut canvas, input, false)
    }

    fn look(&mut self) {
        // (Twice: the keyboard goes to the button a frame after it is drawn.)
        self.frame(&UiInput::default());
        self.frame(&UiInput::default());
    }

    fn press(&mut self, key: Key) -> MapAction {
        let action = self.frame(&UiInput {
            keys: vec![key],
            ..UiInput::default()
        });
        self.look();
        action
    }

    fn click(&mut self, id: &str) -> MapAction {
        self.look();
        let at = self
            .st
            .find(&format!("#{id}"))
            .unwrap_or_else(|| panic!("nothing to press is {id:?}:\n{}", self.st.dump()))
            .rect
            .centre();
        self.frame(&UiInput {
            cursor: at,
            pressed: true,
            down: true,
            ..UiInput::default()
        });
        self.frame(&UiInput {
            cursor: at,
            released: true,
            ..UiInput::default()
        })
    }

    fn picked(&self) -> String {
        self.st
            .seen
            .iter()
            .filter(|s| s.picked)
            .filter_map(|s| s.id.as_ref())
            .map(|id| id.as_str().to_string())
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// At every size, for every place of the way and with none, two, four and all of the
/// stages passed: everything inside the frame, nothing cut, no id twice, the words' net,
/// every text 4.5 to 1 on its ground, nothing pressed over another, and no words over
/// other words.
#[test]
fn the_map_is_whole_at_every_size() {
    for size in sizes() {
        for body in ["soldier", "elder"] {
            for passed in [0, 2, 4, 6, 7] {
                for pick in 0..=7 {
                    let mut b = Bench::new(body, passed);
                    b.size = size;
                    b.map.picked = Some(pick);
                    let touch = size == (1560.0, 720.0);
                    let mut canvas = canvas(size);
                    b.frame_on(&mut canvas, &UiInput::default(), touch);
                    let what = format!("{body}, {passed} passed, {pick} picked at {size:?}");
                    tidy_in(&canvas, &b.st, NEED.0, true);
                    assert!(b.st.clipped.is_empty(), "{what}: cut {:?}", b.st.clipped);
                    apart(&b.st, &what);
                }
            }
        }
    }
}

const LONGEST_NAME: &str = "hammer_sweep";

#[test]
fn the_picked_one_s_box_covers_no_other_stage_s_words() {
    for size in sizes() {
        for passed in 0..=7 {
            for pick in 0..7 {
                let mut b = Bench::new("soldier", passed);
                b.size = size;
                b.map.picked = Some(pick);
                for def in &mut b.scene.pack.abilities {
                    def.key = LONGEST_NAME.into();
                }
                let mut canvas = canvas(size);
                b.frame_on(&mut canvas, &UiInput::default(), false);
                let covered = covered(&b, &canvas, pick);
                assert!(
                    covered.is_empty(),
                    "{passed} passed, {pick} picked at {size:?}: the box lies on {covered:?}"
                );
            }
        }
    }
}

#[test]
fn nothing_is_written_under_the_portrait() {
    for size in sizes() {
        for passed in 0..=7 {
            for pick in 0..7 {
                let mut b = Bench::new("soldier", passed);
                b.size = size;
                b.map.picked = Some(pick);
                let mut canvas = canvas(size);
                b.frame_on(&mut canvas, &UiInput::default(), size == (1560.0, 720.0));
                let what = format!("{passed} passed, {pick} picked at {size:?}");
                let picture = b.st.find_id("journey.portrait").expect("the portrait").rect;
                let words = b.st.seen.iter().filter(|s| s.kind == SeenKind::Label);
                for s in words.filter(|s| s.id.is_none()) {
                    let under = s.rect.meet(picture).filter(|r| r.w > 1.0 && r.h > 1.0);
                    assert!(under.is_none(), "{what}: {:?} is under it", s.text);
                }
            }
        }
    }
}

fn covered(b: &Bench, canvas: &Recorder, pick: usize) -> Vec<String> {
    let id = stage_id(&b.scene.pack.stages[pick]);
    let place = b.st.find_id(id.as_str()).expect("the place").rect;
    let mine = |r: Rect| (r.centre().0 - place.centre().0).abs() <= 2.0;
    let boxes: Vec<Rect> = canvas
        .rects
        .iter()
        .filter(|(r, color)| *color == palette::PAPER_SHADE && mine(*r))
        .filter(|(r, _)| r.y >= place.y && r.y + r.h <= place.y + place.h)
        .map(|(r, _)| *r)
        .collect();
    assert!(!boxes.is_empty(), "no box round {pick}");
    let tags = [W::UiTravelHere, W::UiTravelNext].map(w);
    b.st.seen
        .iter()
        .filter(|s| s.kind == SeenKind::Label && s.id.is_none() && !mine(s.rect))
        .filter(|s| !tags.contains(&s.text.as_str()))
        .filter(|s| {
            boxes
                .iter()
                .any(|r| r.meet(s.rect).is_some_and(|m| m.w > 1.0 && m.h > 1.0))
        })
        .map(|s| s.text.clone())
        .collect()
}

/// No two texts of the frame lie on each other, and all of them are on the card.
fn apart(st: &UiState, what: &str) {
    let words: Vec<_> = st
        .seen
        .iter()
        .filter(|s| s.kind == SeenKind::Label && s.id.is_none())
        .collect();
    for (i, a) in words.iter().enumerate() {
        for b in &words[..i] {
            let shared = a.rect.meet(b.rect).filter(|r| r.w > 1.0 && r.h > 1.0);
            assert!(
                shared.is_none(),
                "{what}: {:?} at {:?} lies on {:?} at {:?}",
                a.text,
                a.rect,
                b.text,
                b.rect
            );
        }
    }
    // The description's words end over its button, and nothing leaves the card.
    let button = st.find_id("journey.way").expect("the button").rect;
    for s in &words {
        let over = s.rect.meet(button).is_none() || s.rect.y >= button.y;
        assert!(over, "{what}: {:?} runs into the button", s.text);
    }
}

/// The plan of any number of stages: every medallion on the card and clear of the next,
/// the ones over the description above it, the last under what comes after.
#[test]
fn the_way_is_laid_out_from_the_number_of_stages() {
    for size in sizes() {
        for n in 1..=9 {
            let mut st = UiState::default();
            let mut canvas = canvas(size);
            let input = UiInput::default();
            let mut ui = Ui::begin(&mut canvas, &mut st, &input, "journey", NEED.0);
            let s = ui.fit_window(NEED.0, NEED.1);
            let lines = Lines {
                name: ui.line_of(Style::Title) - 2.0 * s,
                small: ui.line_of(Style::Small) - s,
            };
            let plan = Plan::of(ui.size(), s, n, lines);
            assert_eq!(plan.at.len(), n);
            let r = HALO * 0.5 * s;
            for (i, (x, y)) in plan.at.iter().enumerate() {
                let around = Rect::new(x - r, y - r, 2.0 * r, 2.0 * r);
                let what = format!("stage {i} of {n} at {size:?}");
                assert_eq!(
                    around.meet(plan.paper),
                    Some(around),
                    "{what} is off the card"
                );
                assert_eq!(around.meet(plan.detail), None, "{what} is on its words");
                assert_eq!(
                    around.meet(plan.after),
                    None,
                    "{what} is on what comes after"
                );
                for (px, py) in &plan.at[..i] {
                    let far = ((x - px).powi(2) + (y - py).powi(2)).sqrt();
                    assert!(far >= 2.0 * r + 4.0 * s, "{what} touches another");
                }
            }
            for r in [plan.detail, plan.after, plan.head] {
                assert!(r.w > 0.0 && r.h > 0.0);
                assert_eq!(r.meet(plan.paper), Some(r), "{n} at {size:?}");
            }
        }
    }
}

/// It opens on the stage the character stands at, on the one a card asked for, and on
/// what comes after them once all is done.
#[test]
fn it_opens_where_the_character_stands() {
    for (passed, id) in [
        (0, "journey.stage.arrival"),
        (2, "journey.stage.gate"),
        (4, "journey.stage.antechamber"),
        (6, "journey.stage.rite"),
        (7, "journey.after"),
    ] {
        let mut b = Bench::new("elder", passed);
        b.look();
        assert_eq!(b.picked(), id, "{passed} passed");
        assert!(
            b.st.shows(&format!("{passed} of 7 done")),
            "{}",
            b.st.dump()
        );
        // One plate says where one stands (in the town), or where to go next (the rest
        // is in the dungeon), and none is there once the way is walked.
        let says = |words: &str| b.st.seen.iter().filter(|s| s.text == words).count();
        let want = match passed {
            0 | 1 => (1, 0),
            7 => (0, 0),
            _ => (0, 1),
        };
        let have = (says("You are here"), says("Your next stage"));
        assert_eq!(have, want, "{passed} passed");
    }
    let mut b = Bench::new("elder", 2);
    b.map = JourneyMap::on(Some("hall"));
    b.look();
    assert_eq!(b.picked(), "journey.stage.hall");
    // A stage this pack does not have: where the character stands.
    b.map = JourneyMap::on(Some("no_such"));
    b.look();
    assert_eq!(b.picked(), "journey.stage.gate");
}

/// The keyboard alone: the arrows walk the way there and back, Enter is the way to the
/// stage one stands at, Escape puts the map away; in the frame where the way is one
/// descent, and in the one where it turns back.
#[test]
fn the_keyboard_walks_it() {
    let order = [
        "stage.arrival",
        "stage.yard",
        "stage.gate",
        "stage.hall",
        "stage.antechamber",
        "stage.warden",
        "stage.rite",
        "after",
    ];
    for size in [(1920.0, 1080.0), (1280.0, 720.0)] {
        let mut b = Bench::new("elder", 2);
        b.size = size;
        b.look();
        // From the Gate: back to the start, and on to the end.
        for want in [1, 0, 0] {
            b.press(Key::Up);
            assert_eq!(b.picked(), format!("journey.{}", order[want]), "{size:?}");
        }
        for want in &order[1..] {
            b.press(Key::Down);
            assert_eq!(b.picked(), format!("journey.{want}"), "{size:?}");
        }
        b.press(Key::Down);
        assert_eq!(b.picked(), "journey.after", "the end is the end");
        // Nothing to press Enter for on a place that is shut.
        assert_eq!(b.press(Key::Enter), MapAction::None);
        // Back to where one stands: Enter is the way there.
        for _ in 0..5 {
            b.press(Key::Up);
        }
        assert_eq!(b.picked(), "journey.stage.gate");
        assert_eq!(b.press(Key::Enter), MapAction::ShowWay("gate".into()));
        assert_eq!(b.press(Key::Escape), MapAction::Close);
    }
    // Across the one descent right goes on and left goes back. Along the rows of the
    // small frame they go where they point: at the end of the first row down and then
    // left, the way it turns.
    let mut b = Bench::new("elder", 3);
    b.look();
    b.press(Key::Right);
    assert_eq!(b.picked(), "journey.stage.antechamber");
    b.press(Key::Left);
    assert_eq!(b.picked(), "journey.stage.hall");
    let mut b = Bench::new("elder", 3);
    b.size = (1280.0, 720.0);
    b.look();
    b.press(Key::Right);
    assert_eq!(
        b.picked(),
        "journey.stage.hall",
        "nothing lies to the right of it"
    );
    b.press(Key::Down);
    assert_eq!(b.picked(), "journey.stage.antechamber");
    b.press(Key::Left);
    assert_eq!(b.picked(), "journey.stage.warden");
    b.press(Key::Right);
    assert_eq!(b.picked(), "journey.stage.antechamber");
}

/// The way is shown to the stage one stands at, by the button and by the pointer; to one
/// that is done or shut it is not, and the button and the words over the name say why.
#[test]
fn the_way_is_to_the_stage_that_comes_next() {
    let mut b = Bench::new("elder", 2);
    assert_eq!(b.click("journey.way"), MapAction::ShowWay("gate".into()));
    // A shut one: what opens it is the stage before it.
    b.click("journey.stage.warden");
    b.look();
    assert!(b.st.shows("#journey.way off"), "{}", b.st.dump());
    assert!(b.st.shows("#journey.way says \"Opens after the Antechamber.\""));
    assert!(b.st.shows("Stage 6 of 7 \u{b7} Opens after the Antechamber."));
    // A done one.
    b.click("journey.stage.yard");
    b.look();
    assert!(b.st.shows("#journey.way off") && b.st.shows("Stage 2 of 7 \u{b7} Done"));
    // And back: a click on a stage hands the keyboard to its button.
    b.click("journey.stage.gate");
    assert_eq!(b.press(Key::Enter), MapAction::ShowWay("gate".into()));
    assert_eq!(b.click("journey.close"), MapAction::Close);
}

/// Where a stage is: its place and how far; "Here"; in another place of the world, with
/// how far the way there is; and, in a map without a mark for that, by Travel, which the
/// button then opens.
#[test]
fn where_a_stage_is_is_the_map_s_word() {
    let mut b = Bench::new("elder", 1);
    b.look();
    assert!(b.st.shows("The Yard \u{b7} 41 m"), "{}", b.st.dump());
    let mut b = Bench::new("elder", 0);
    b.look();
    assert!(b.st.shows("The training dummies \u{b7} Here"));
    let mut b = Bench::new("elder", 2);
    b.look();
    assert!(b.st.shows("The Gate, in the Dungeon"));
    assert!(b.st.shows("The way there starts 41 m from here."));
    // An altar of this very map is where the Rite is, whatever place the pack names.
    let mut b = Bench::new("elder", 6);
    b.look();
    assert!(b.st.shows("The altar \u{b7} 41 m"), "{}", b.st.dump());
    assert_eq!(b.click("journey.way"), MapAction::ShowWay("rite".into()));
    // The Antechamber's fight is won and the wash is left: that is the task, at the shrine.
    let mut b = Bench::new("elder", 4);
    b.zone = "dungeon";
    b.ways[4] = Some(Way {
        in_map: true,
        far: Some(320.0),
    });
    b.washing = Some("antechamber");
    b.look();
    assert!(b.st.shows("The venomers are dead."));
    assert!(b.st.shows("The shrine \u{b7} 10 m"), "{}", b.st.dump());
    // The arena has no marks at all.
    let mut b = Bench::new("elder", 2);
    b.zone = "arena";
    b.ways = vec![None; 7];
    b.look();
    assert!(b.st.shows("Travel, in the menu, takes you there."));
    assert_eq!(b.click("journey.way"), MapAction::Travel("dungeon".into()));
    // The stage is in this map and the map does not say where: said, and not led to.
    b.zone = "dungeon";
    b.look();
    assert!(b.st.shows("#journey.way says \"No marker leads there yet.\""));
}

#[test]
fn a_stage_this_raid_cannot_give_does_not_say_how_it_is_earned() {
    let hall = 3;
    for gone in [false, true] {
        let mut b = Bench::new("soldier", hall);
        b.zone = "dungeon";
        for trial in &mut b.scene.pack.trials {
            trial.own = 50;
        }
        let rule = Walk {
            pack: &b.scene.pack,
            journey: None,
            struck: false,
            build: &b.scene.build,
            worn: &b.scene.worn,
        }
        .part_rule(&b.scene.pack.stages[hall])
        .expect("its rule");
        b.lost = vec![None; 7];
        b.lost[hall] = gone.then(|| Lost {
            why: Gone::BeforeHeCame,
            out: "Town".into(),
        });
        b.look();
        let head = rule.split(' ').take(4).collect::<Vec<_>>().join(" ");
        assert_eq!(b.st.shows(&head), !gone, "{head:?}: {}", b.st.dump());
    }
}

#[test]
fn a_stage_this_raid_cannot_give_is_told_and_leads_out() {
    let hall = 3;
    for size in sizes() {
        for why in [Gone::WithoutHim, Gone::BeforeHeCame] {
            for touch in [false, true] {
                let mut b = Bench::new("soldier", hall);
                b.size = size;
                b.zone = "dungeon";
                b.ways[hall] = Some(Way {
                    in_map: false,
                    far: Some(2304.0),
                });
                b.lost = vec![None; 7];
                b.lost[hall] = Some(Lost {
                    why,
                    out: "Town".into(),
                });
                let mut canvas = canvas(size);
                b.frame_on(&mut canvas, &UiInput::default(), touch);
                let what = format!("{why:?} at {size:?}, touch {touch}");
                let said = |words: &str| {
                    let text: Vec<_> = b.st.seen.iter().map(|s| s.text.as_str()).collect();
                    text.join(" ").contains(words)
                };
                assert!(said(&order::stage_gone("hall", why)), "{what}");
                assert!(said("Town \u{b7} 72 m"), "{what}: {}", b.st.dump());
                assert!(said(order::new_when()), "{what}: {}", b.st.dump());
                assert!(!said("Kill the cutthroats"), "{what}");
                assert!(!said("The Hall \u{b7}"), "{what}");
                tidy_in(&canvas, &b.st, NEED.0, true);
                assert!(b.st.clipped.is_empty(), "{what}: cut {:?}", b.st.clipped);
                apart(&b.st, &what);
                assert_eq!(b.click("journey.way"), MapAction::ShowWay("hall".into()));
            }
        }
    }
}

/// What a stage gives is these hands' own; what comes after is lit once bound, and leads
/// on.
/// A stage that gives nothing says nothing under its name, and its box ends there: no empty
/// line (the wrap of an empty text is one line).
#[test]
fn a_stage_that_gives_nothing_has_no_empty_line() {
    let mut b = Bench::new("elder", 2);
    b.look();
    let high = |key: &str| {
        let id = format!("#{}", Id::of("journey.stage", key).as_str());
        b.st.find(&id).expect("its place").rect.h
    };
    let (none, one) = (high("arrival"), high("yard"));
    assert!(none < one, "arrival {none}, the yard with its line {one}");
}

#[test]
fn what_it_gives_and_what_comes_after() {
    let mut b = Bench::new("elder", 2);
    b.look();
    let spell = &b.scene.pack.abilities[b.scene.worn.spell.expect("a spell") as usize];
    let name = crate::words::ability_name(&spell.key, &spell.ability.name);
    let line = find("ability", &spell.key, "line").expect("its line");
    assert!(b.st.shows(&format!("Weapon skill: {name}")));
    assert!(b.st.shows(line.split(' ').next().expect("a word")));
    // The cell alone while the Essence's form is not chosen.
    b.click("journey.stage.rite");
    b.look();
    assert!(b.st.shows("Signature. The Arena opens."), "{}", b.st.dump());
    b.click("journey.after");
    b.look();
    assert!(b.st.shows("#journey.way says \"Opens after the Rite.\""));
    let mut b = Bench::new("elder", 7);
    b.look();
    assert!(b.st.shows("The Arena opens to you.") && b.st.shows("7 of 7 done"));
    assert!(
        b.st.shows("Fight other bound characters"),
        "{}",
        b.st.dump()
    );
    assert_eq!(b.click("journey.way"), MapAction::Travel("arena".into()));
}

#[test]
fn a_place_behind_a_door_of_the_land_has_no_travel() {
    let mut b = Bench::new("elder", 7);
    b.foot = vec![("arena".into(), "the City")];
    b.look();
    let on_foot = "Its door is in the City. Go there on foot.";
    assert!(b.st.shows(on_foot), "{}", b.st.dump());
    assert!(b.st.shows(&format!("#journey.way says \"{on_foot}\"")));
    assert_eq!(b.press(Key::Enter), MapAction::None);
}

/// Every stage of the start has a face in the bundle: the creature's the table names.
#[test]
fn every_fight_has_a_face() {
    let m = manifest();
    for (stage, who) in MET {
        assert!(m.portrait(who).is_some(), "{stage}: no portrait of {who}");
        assert!(
            find("creature", who, "name").is_some(),
            "{who} is a creature"
        );
        assert!(find("stage", stage, "name").is_some(), "{stage} is a stage");
    }
}
