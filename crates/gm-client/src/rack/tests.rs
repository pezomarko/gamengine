use gm_content::looks::Looks;
use gm_content::worn::{form_for, worn_of};
use gm_core::build::Build;
use gm_core::matrix::Aspects;
use gm_core::tick::TickRate;
use gm_core::vocab::Mode;
use gm_net::control::Brings;

use super::*;
use crate::keys::Platform;
use crate::ui::tests::{Recorder, SIZES, assert_contrast, tidy};
use crate::ui::{UiInput, UiState};

/// What the screens are begun with (`Ui::begin_at` in the app).
const NEED: f32 = crate::front::PANEL_UNITS;

/// The game's own content, and the rack as the zone would answer a body of it
/// (`zone/practice.rs`, whose own tests hold the answer).
struct Yard {
    pack: ContentPack,
    things: Vec<RackThing>,
    hands: Hands,
    lent: Option<PracticeState>,
    now: Instant,
}

impl Yard {
    fn of(body: &str, mode: Mode) -> Yard {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
        let dir = std::path::Path::new(dir);
        let pack = gm_content::load_dir(dir, TickRate::TOWN).expect("the content");
        let looks = Looks::load_dir(dir).expect("the looks");
        let index = pack.body(body).expect("the body");
        let def = &pack.bodies[index as usize];
        let aspects = def.element.map_or(Aspects::NONE, Aspects::one);
        let build = Build::of_body(&pack, index, mode, def.suggested, aspects, Vec::new())
            .expect("the body's own build");
        let mut things: Vec<RackThing> = looks
            .templates
            .iter()
            .filter(|t| !t.retired && t.model.is_some())
            .filter(|t| t.kind == "shield" || (t.kind == "weapon" && t.held != "left"))
            .map(|t| {
                let left = t.kind == "shield";
                let mut worn: Vec<String> = vec![String::new(); 6];
                worn[usize::from(left)] = t.key.clone();
                let worn = worn_of(&looks, &pack, &build, &worn);
                let model = t.model.as_deref().unwrap_or_default();
                let held = match left {
                    true => mode != Mode::Fps,
                    false => worn.primary.is_some(),
                };
                let form = form_for(&looks, model).and_then(|f| pack.find(f));
                let mut brings = Brings {
                    attack: worn.primary,
                    second: worn.secondary,
                    guard: worn.guard,
                    skill: worn.spell,
                    signature: form.filter(|_| !left),
                };
                if !held {
                    brings = Brings::default();
                } else if !left {
                    brings.second = brings.second.or(Some(build.secondary));
                }
                RackThing {
                    template: t.key.clone(),
                    left,
                    both: t.held == "two",
                    no: (!held).then_some(RackNo::Style),
                    brings,
                }
            })
            .collect();
        things.sort_by_key(|t| t.no.is_some());
        Yard {
            pack,
            things,
            hands: Hands {
                style: mode,
                platform: Platform::HERE,
            },
            lent: None,
            now: Instant::now(),
        }
    }

    fn lends(mut self, weapon: &str) -> Yard {
        self.lent = Some(PracticeState {
            weapon: weapon.into(),
            ..PracticeState::default()
        });
        self
    }

    fn at(&self, key: &str) -> usize {
        let at = self.things.iter().position(|t| t.template == key);
        at.unwrap_or_else(|| panic!("no {key} on the rack"))
    }

    fn open(&self) -> Rack {
        Rack::open(self.things.clone(), self.lent.as_ref())
    }
}

/// The window in front of somebody.
struct Stand<'y> {
    yard: &'y Yard,
    rack: Rack,
    state: UiState,
    size: (f32, f32),
    touch: bool,
}

impl<'y> Stand<'y> {
    fn at(yard: &'y Yard, size: (f32, f32)) -> Stand<'y> {
        Stand {
            yard,
            rack: yard.open(),
            state: UiState::default(),
            size,
            touch: false,
        }
    }

    fn frame(&mut self, input: UiInput) -> (RackAction, Recorder) {
        let mut canvas = Recorder::with_bundle(self.size.0, self.size.1);
        let mut ui = Ui::begin(&mut canvas, &mut self.state, &input, "rack", NEED);
        ui.touch = self.touch;
        let view = View {
            pack: &self.yard.pack,
            manifest: None,
            hands: self.yard.hands,
            lent: self.yard.lent.as_ref(),
            held: [None, None],
            now: self.yard.now,
        };
        let action = self.rack.frame(&mut ui, &view);
        ui.end();
        (action, canvas)
    }

    fn key(&mut self, key: Key) -> RackAction {
        self.frame(UiInput {
            keys: vec![key],
            ..UiInput::default()
        })
        .0
    }

    /// The key with this cap on it.
    fn cap(&mut self, cap: &str) -> RackAction {
        self.frame(UiInput {
            caps: vec![cap.to_string()],
            ..UiInput::default()
        })
        .0
    }

    /// A press and its release on the thing `id`.
    fn click(&mut self, id: &str) -> RackAction {
        let at = self.state.find_id(id).unwrap_or_else(|| panic!("no {id}"));
        let cursor = at.rect.centre();
        self.frame(UiInput {
            cursor,
            pressed: true,
            down: true,
            ..UiInput::default()
        });
        let (action, _) = self.frame(UiInput {
            cursor,
            released: true,
            ..UiInput::default()
        });
        action
    }

    fn picked(&self) -> &str {
        &self.rack.things[self.rack.picked].template
    }
}

/// Every thing of the content on the rack, picked in turn, for bodies with every element and
/// none, in each control style, at every size and under a finger: whole, legible, in the
/// table's words.
#[test]
fn every_thing_is_whole_at_every_size() {
    let cases = [
        ("brute", Mode::Action),
        ("sorceress", Mode::Rpg),
        ("huntress", Mode::Fps),
    ];
    let touch = [((1560.0, 720.0), true), ((2340.0, 1080.0), true)];
    let sizes = SIZES.map(|size| (size, false)).into_iter().chain(touch);
    for (size, touch) in sizes {
        for (body, mode) in cases {
            let yard = Yard::of(body, mode);
            let mut stand = Stand::at(&yard, size);
            stand.touch = touch;
            for i in 0..yard.things.len() {
                stand.rack.picked = i;
                let (_, canvas) = stand.frame(UiInput::default());
                tidy(&canvas, &stand.state, NEED);
                assert_contrast(&canvas, "rack", 4.5, &[]);
                // What is said of it ends above the buttons, and above them is nothing of it.
                let take = stand.state.find_id("rack.take").expect("the button").rect;
                let line = 8.0 * crate::ui::scale_for(size, NEED, 0);
                let buttons = [w(W::PracticeTake), w(W::PracticePutBack)];
                let told = |(x, _, text): &&(f32, f32, String)| {
                    *x >= take.x - 60.0 && !buttons.contains(&text.as_str())
                };
                for (_, y, text) in canvas.texts.iter().filter(told) {
                    assert!(
                        *y + line <= take.y + 1.0,
                        "{size:?} {body} {}: {text:?} at {y} runs into the foot at {}",
                        stand.picked(),
                        take.y
                    );
                }
            }
        }
    }
}

/// The arrows go from thing to thing, Enter takes the picked one; the same by the pointer:
/// a press picks, a second one takes, and what stands picked when the window opens is not
/// taken by the first.
#[test]
fn a_thing_is_picked_and_taken_by_either_hand() {
    let yard = Yard::of("brute", Mode::Action);
    let mut stand = Stand::at(&yard, (1920.0, 1080.0));
    stand.frame(UiInput::default());
    let first = stand.picked().to_string();
    assert_eq!(first, "sword");
    stand.key(Key::Right);
    stand.key(Key::Down);
    assert_eq!(stand.rack.picked, 1 + COLS);
    stand.key(Key::Up);
    stand.key(Key::Up);
    assert_eq!(stand.rack.picked, 1, "an arrow off the shelf goes nowhere");
    let took = stand.key(Key::Enter);
    assert_eq!(took, RackAction::Take(yard.things[1].clone()));
    // Until the zone answers the button is off, and says so.
    stand.frame(UiInput::default());
    assert!(stand.state.find_id("rack.take").expect("it").off);
    assert_eq!(stand.key(Key::Enter), RackAction::None);
    stand.rack.refused("No.".into());
    stand.frame(UiInput::default());
    assert!(stand.state.shows("No."));

    let mut stand = Stand::at(&yard, (1920.0, 1080.0));
    stand.frame(UiInput::default());
    let sword = format!("rack.thing.{first}");
    assert_eq!(stand.click(&sword), RackAction::None, "shown, then picked");
    assert_eq!(
        stand.click(&sword),
        RackAction::Take(yard.things[0].clone())
    );

    let mut stand = Stand::at(&yard, (1920.0, 1080.0));
    stand.frame(UiInput::default());
    stand.click("rack.thing.bow");
    assert_eq!(stand.picked(), "bow");
    let bow = yard.things[yard.at("bow")].clone();
    assert_eq!(stand.click("rack.take"), RackAction::Take(bow));
    assert_eq!(stand.key(Key::Escape), RackAction::Close);
}

/// What the present control style does not hold hangs there with the reason, cannot be taken,
/// and names the way: my character's window, by its button and by the key drawn on it.
#[test]
fn a_thing_of_another_style_says_why_and_the_way() {
    let yard = Yard::of("brute", Mode::Fps);
    let mut stand = Stand::at(&yard, (1920.0, 1080.0));
    stand.frame(UiInput::default());
    stand.click("rack.thing.greataxe");
    stand.frame(UiInput::default());
    let why = "First Person has no use for Greataxe. It takes bows and guns.";
    assert!(stand.state.shows(why), "{}", stand.state.dump());
    assert!(stand.state.find_id("rack.take").expect("the button").off);
    assert_eq!(stand.key(Key::Enter), RackAction::None);
    assert_eq!(stand.click("rack.style"), RackAction::Build);
    assert_eq!(stand.cap("C"), RackAction::Build);
    // With a thing these hands hold no way is drawn, and the key is nothing's.
    stand.click("rack.thing.musket");
    stand.frame(UiInput::default());
    assert_eq!(stand.cap("C"), RackAction::None);

    // And a gun out of First Person.
    let yard = Yard::of("brute", Mode::Action);
    let mut stand = Stand::at(&yard, (1920.0, 1080.0));
    stand.frame(UiInput::default());
    stand.click("rack.thing.musket");
    stand.frame(UiInput::default());
    assert!(stand.state.shows(w(W::SaidBuildGunStyleText)));
}

/// What is lent stands picked when the window opens, is marked as held, and can be put
/// back; nothing lent, nothing to put back.
#[test]
fn what_is_lent_is_marked_and_put_back() {
    let bare = Yard::of("brute", Mode::Action);
    let mut stand = Stand::at(&bare, (1280.0, 720.0));
    stand.frame(UiInput::default());
    assert!(stand.state.find_id("rack.back").expect("it").off);

    let yard = Yard::of("brute", Mode::Action).lends("bow");
    let mut stand = Stand::at(&yard, (1280.0, 720.0));
    stand.frame(UiInput::default());
    assert_eq!(stand.picked(), "bow");
    assert!(stand.state.shows("From the rack: Bow"));
    assert!(stand.state.find_id("rack.take").expect("it").off);
    assert_eq!(stand.click("rack.back"), RackAction::Back);
}

/// Each thing goes into its own hand and leaves the other as it is; one for both hands
/// empties the left.
#[test]
fn a_thing_goes_into_its_own_hand() {
    let thing = |template: &str, left, both| RackThing {
        template: template.into(),
        left,
        both,
        ..RackThing::default()
    };
    let asked = |weapon: &str, off: &str| PracticeAsk::Take {
        weapon: weapon.into(),
        off: off.into(),
    };
    let holds = |weapon: &str, off: &str| PracticeState {
        weapon: weapon.into(),
        off: off.into(),
        ..PracticeState::default()
    };
    assert_eq!(
        take(None, &thing("sword", false, false)),
        asked("sword", "")
    );
    assert_eq!(
        take(None, &thing("shield", true, false)),
        asked("", "shield")
    );
    let both = holds("sword", "shield");
    assert_eq!(
        take(Some(&both), &thing("mace", false, false)),
        asked("mace", "shield")
    );
    assert_eq!(
        take(Some(&both), &thing("greataxe", false, true)),
        asked("greataxe", "")
    );
    assert_eq!(
        take(Some(&both), &thing("buckler", true, false)),
        asked("sword", "buckler")
    );
}

/// An ask the zone never answers is given up, and said so.
#[test]
fn an_ask_with_no_answer_is_given_up() {
    let mut yard = Yard::of("brute", Mode::Action);
    yard.now += PATIENCE * 2;
    let later = yard.now;
    let mut stand = Stand::at(&yard, (1280.0, 720.0));
    stand.rack.asked = Some(later - PATIENCE * 2);
    stand.frame(UiInput::default());
    assert!(stand.state.shows(w(W::SaidNoAnswerText)));
    assert!(!stand.state.find_id("rack.take").expect("it").off);
}
