use super::link::Choice;
use super::*;
use crate::bag::Hands;
use crate::ui::tests::{Recorder, SIZES, tidy};
use crate::ui::{Canvas, Key, SeenKind, Ui, UiInput, UiState};
use gm_core::build::{Build, ContentPack, Slot, StageDef, Worn, locked, opens};
use gm_core::matrix::Aspects;
use gm_core::sim::test_content;
use gm_core::tick::TickRate;
use gm_core::vocab::Mode;
use gm_net::control::Journey;
use gm_words::order::Gone;
use gm_words::{W, w};
use web_time::{Duration, Instant};

/// A character for the window to show: a body of the fixture with the journey's seven
/// stages, as a zone would say it.
pub(crate) struct Scene {
    pub pack: ContentPack,
    pub build: Build,
    pub worn: Worn,
    pub journey: Option<Journey>,
    pub cells: Vec<SkillCell>,
    pub lent: Option<String>,
    pub alive: bool,
    pub costume: bool,
    pub hands: Hands,
    pub now: Instant,
    /// The settings' marks of the character (the quests heard on this client).
    pub heard: Vec<String>,
    pub lost: Vec<Option<Gone>>,
}

fn stage(key: &str, zone: &str, opens: u8) -> StageDef {
    StageDef {
        key: key.into(),
        name: key.into(),
        zone: zone.into(),
        trial: key.into(),
        opens,
        ..StageDef::default()
    }
}

impl Scene {
    /// A new character of `body`, in the Yard: the second move and the weapon's skill
    /// not earned yet, nothing passed.
    pub(crate) fn of(body: &str) -> Scene {
        let mut pack = test_content::pack(TickRate::TOWN);
        pack.stages = vec![
            stage("arrival", "town", 0),
            stage("yard", "town", opens::SECOND),
            stage("gate", "dungeon", opens::SPELL),
            stage("hall", "dungeon", 0),
            stage("antechamber", "dungeon", 0),
            stage("warden", "dungeon", 0),
            stage("rite", "dungeon", opens::SIGNATURE | opens::ARENA),
        ];
        // The own part of a fight a stage asks for (trials.toml: 20 per mille where it
        // asks at all).
        match pack.trials.iter_mut().find(|t| t.key == "yard") {
            Some(yard) => yard.own = 20,
            None => {
                let mut yard = pack.trials.first().cloned().expect("a trial");
                yard.key = "yard".into();
                yard.own = 20;
                pack.trials.push(yard);
            }
        }
        for trial in pack.trials.iter_mut().filter(|t| t.key == "hall") {
            trial.own = 0;
        }
        let index = pack.body(body).expect("the body");
        let def = pack.bodies[index as usize].clone();
        let aspects = def.element.map_or(Aspects::NONE, Aspects::one);
        let build = Build::of_body(&pack, index, def.mode, def.suggested, aspects, Vec::new())
            .expect("the body's own build");
        let worn = Worn {
            locked: locked::SECOND | locked::SPELL,
            ..Worn::NONE
        };
        let hands = Hands {
            style: def.mode,
            ..Hands::default()
        };
        let cells = cells(&pack, &build, hands);
        Scene {
            pack,
            build,
            worn,
            journey: Some(Journey::default()),
            cells,
            lent: None,
            alive: true,
            costume: false,
            hands,
            now: Instant::now(),
            heard: Vec::new(),
            lost: Vec::new(),
        }
    }

    pub(crate) fn bound(mut self) -> Scene {
        let passed = self.pack.stages.iter().map(|s| s.trial.clone()).collect();
        self.journey = Some(Journey {
            passed,
            bound: true,
        });
        self.worn.locked = 0;
        for cell in &mut self.cells {
            cell.locked = false;
        }
        self
    }

    pub(crate) fn view<'a>(&'a self, gear: GearFacts<'a>, dock: Option<f32>) -> SheetView<'a> {
        SheetView {
            pack: &self.pack,
            described: (&self.pack, TickRate::TOWN),
            name: "Vesna",
            build: &self.build,
            worn: &self.worn,
            journey: self.journey.as_ref(),
            struck: false,
            alive: self.alive,
            costume: self.costume,
            hands: self.hands,
            cells: &self.cells,
            lent: self.lent.clone(),
            gear,
            zone: "town",
            goal: Some(("arrival", 4480.0)),
            lost: &self.lost,
            ways: true,
            dock,
            now: self.now,
            heard: &self.heard,
        }
    }

    /// The zone took `choice`: the body wears it.
    fn wears(&mut self, choice: Choice) {
        self.build = choice.build(&self.pack, &self.build);
        self.hands.style = choice.mode;
    }
}

/// The bar of a new character as the HUD lists it: the attack, the second move locked
/// until the Yard, the guard, the body's skill, the weapon's locked until the Gate, the
/// signature until the Rite, and a stack on the first item key.
fn cells(pack: &ContentPack, build: &Build, hands: Hands) -> Vec<SkillCell> {
    let cell = |kind: &'static str, index: Option<u16>, action, at: Option<&str>| {
        let def = index.and_then(|i| pack.abilities.get(i as usize));
        SkillCell {
            cap: crate::keys::cap(action, hands.style, hands.platform),
            kind,
            key: def.map_or_else(String::new, |d| d.key.clone()),
            name: def.map_or_else(
                || "Signature".to_string(),
                |d| crate::words::ability_name(&d.key, &d.ability.name),
            ),
            icon: None,
            locked: at.is_some(),
            earned_at: at.map(str::to_string),
            count: None,
        }
    };
    use crate::keys::Action;
    let mut cells = vec![
        cell("attack", Some(build.primary), Action::Attack, None),
        cell(
            "second",
            Some(build.secondary),
            Action::Second,
            Some("yard"),
        ),
    ];
    cells.extend(
        build
            .guard
            .map(|g| cell("guard", Some(g), Action::Guard, None)),
    );
    cells.push(cell(
        "skill",
        build.body_skill(pack),
        Action::Skill(1),
        None,
    ));
    cells.push(cell(
        "spell",
        pack.find("firebolt"),
        Action::Skill(2),
        Some("gate"),
    ));
    cells.push(cell("signature", None, Action::Skill(3), Some("rite")));
    cells.push(SkillCell {
        cap: crate::keys::cap(Action::Item(1), hands.style, hands.platform),
        kind: "item",
        key: "kit".into(),
        name: crate::words::item_name("kit"),
        count: Some(3),
        ..SkillCell::default()
    });
    cells
}

/// The window beside an inventory, or alone: what a test frames and presses.
pub(crate) struct Bench {
    pub sheet: MyCharacter,
    pub scene: Scene,
    pub link: BuildLink,
    pub st: UiState,
    pub size: (f32, f32),
    pub time: f32,
}

impl Bench {
    pub(crate) fn new(scene: Scene, tab: Tab) -> Bench {
        Bench {
            sheet: MyCharacter::on(tab),
            scene,
            link: BuildLink::default(),
            st: UiState::default(),
            size: (1280.0, 720.0),
            time: 0.0,
        }
    }

    /// One frame of the window in a frame of its own (no inventory beside it).
    fn frame(&mut self, input: &UiInput) -> SheetOut {
        let mut canvas = Recorder::with_bundle(self.size.0, self.size.1);
        let mut ui = Ui::begin(&mut canvas, &mut self.st, input, "character", WIDE);
        ui.fit_window(WIDE, HIGH);
        let view = self.scene.view(GearFacts::default(), None);
        let out = self.sheet.frame(&mut ui, &view, &mut self.link);
        ui.end();
        out
    }

    /// One frame of the window beside an inventory, in the inventory's frame: what its
    /// gear asks of the inventory.
    pub(crate) fn beside<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        gear: GearFacts<'_>,
        dock: Option<f32>,
    ) -> GearEvents {
        let view = self.scene.view(gear, dock);
        self.sheet.frame(ui, &view, &mut self.link).gear
    }

    fn look(&mut self) -> SheetOut {
        self.frame(&UiInput::default())
    }

    fn click(&mut self, id: &str) -> SheetOut {
        self.look();
        let at = self
            .st
            .find(&format!("#{id}"))
            .unwrap_or_else(|| panic!("nothing to press is {id:?}:\n{}", self.st.dump()))
            .rect
            .centre();
        let press = UiInput {
            cursor: at,
            pressed: true,
            down: true,
            ..Default::default()
        };
        self.frame(&press);
        let release = UiInput {
            cursor: at,
            released: true,
            ..Default::default()
        };
        self.frame(&release)
    }

    /// What the tip of `id` says once the pointer has rested on it, its lines joined.
    fn rest_on(&mut self, id: &str) -> String {
        self.look();
        let at = self.st.find_id(id).expect("the widget").rect.centre();
        for _ in 0..3 {
            self.time += 0.2;
            let rest = UiInput {
                cursor: at,
                last_cursor: at,
                time: self.time,
                ..Default::default()
            };
            self.frame(&rest);
        }
        let texts: Vec<&str> = self.st.seen.iter().map(|s| s.text.as_str()).collect();
        texts.join(" / ")
    }

    fn says(&self, id: &str) -> String {
        self.st
            .find_id(id)
            .unwrap_or_else(|| panic!("no {id:?}:\n{}", self.st.dump()))
            .text
            .clone()
    }

    /// What goes to the zone now: the app asks the travel once a frame.
    fn asks(&mut self, at: Duration) -> Choice {
        let now = self.scene.now + at;
        let sent = self
            .link
            .poll("elder", now)
            .expect("an ask goes to the zone");
        let gm_net::control::BuildChoice::Body(sent) = sent else {
            panic!("{sent:?}")
        };
        assert!(sent.actives.is_empty() && sent.body == "elder");
        Choice {
            mode: sent.mode,
            attributes: sent.attributes,
            aspects: sent.aspects,
        }
    }

    /// The zone's whole answer to an ask: the build applied, then `Ok`.
    fn zone_answers(&mut self, choice: Choice, at: Duration) {
        self.scene.wears(choice);
        self.link.applied();
        let now = self.scene.now + at;
        assert!(self.link.answered(&Ok(()), &self.scene.build, now));
    }

    /// An ask and its answer.
    fn zone_takes(&mut self, at: Duration) -> Choice {
        let choice = self.asks(at);
        self.zone_answers(choice, at);
        choice
    }
}

/// The words of an element end over the control style, and that one's over the pools
/// (2026-12-25: on a phone both ran into what is under them).
fn right_column_apart(st: &UiState, scale: f32, what: &str) {
    let top = |words: W| {
        let mut seen = st.seen.iter();
        let seen = seen.find(|s| s.text == w(words)).expect("a heading");
        (seen.rect.x, seen.rect.y)
    };
    let ((x, style), (_, pools)) = (top(W::UiMeStyle), top(W::UiMePools));
    for s in st.seen.iter().filter(|s| s.kind == SeenKind::Label) {
        let (from, to) = (s.rect.y, s.rect.y + s.rect.h);
        if s.rect.x < x || from >= pools {
            continue;
        }
        let next = if from < style { style } else { pools };
        assert!(to <= next - scale, "{what}: {:?} at {:?}", s.text, s.rect);
    }
}

/// Every tab, for two bodies, unbound, in a fight and bound, alone and beside the
/// inventory's window, at every size: everything inside the window, nothing cut, no id
/// twice, the words' net, every text 4.5 to 1 on its ground (`tidy` on the bundle), and
/// the window never larger than 620 by 352 dots.
#[test]
fn every_tab_is_whole_at_every_size() {
    for size in SIZES {
        for body in ["soldier", "elder"] {
            for state in ["unbound", "fight", "bound"] {
                for tab in [Tab::Me, Tab::Gear, Tab::Skills, Tab::Journey] {
                    let mut scene = Scene::of(body);
                    if state == "bound" {
                        scene = scene.bound();
                    }
                    let mut bench = Bench::new(scene, tab);
                    if state == "fight" {
                        bench.link.fought(bench.scene.now);
                    }
                    bench.size = size;
                    let mut canvas = Recorder::with_bundle(size.0, size.1);
                    let input = UiInput::default();
                    let mut ui = Ui::begin(&mut canvas, &mut bench.st, &input, "character", WIDE);
                    ui.touch = size == (1560.0, 720.0);
                    let scale = ui.fit_window(WIDE, HIGH);
                    if ui.touch {
                        bench.scene.hands.platform = crate::keys::Platform::Touch;
                    }
                    let view = bench.scene.view(GearFacts::default(), None);
                    bench.sheet.frame(&mut ui, &view, &mut bench.link);
                    ui.end();
                    let what = format!("{body}, {state}, {tab:?} at {size:?}");
                    tidy(&canvas, &bench.st, WIDE);
                    if size == (1560.0, 720.0) {
                        crate::ui::tests::words_apart(&bench.st, &what);
                    }
                    if tab == Tab::Me {
                        right_column_apart(&bench.st, scale, &what);
                    }
                    assert!(
                        bench.st.clipped.is_empty(),
                        "{what}: cut {:?}",
                        bench.st.clipped
                    );
                    let window = canvas.grounds.first().expect("a window");
                    assert!(
                        window.w <= WIDE * scale && window.h <= HIGH * scale,
                        "{what}: a window of {} by {} dots",
                        window.w / scale,
                        window.h / scale
                    );
                }
            }
        }
    }
}

/// The build sent is the build shown: a press changes what the page says at once, the
/// ask that goes to the zone is that choice (the body's key, no ability slotted), and
/// when the zone has answered the page says the same.
#[test]
fn the_build_sent_is_the_build_shown() {
    let mut bench = Bench::new(Scene::of("elder"), Tab::Me);
    bench.look();
    let before = Choice::of(&bench.scene.build);
    let [str_, _, _, int, _] = before.attributes.as_array();
    assert_eq!(bench.says("sheet.points.str"), str_.to_string());
    assert!(bench.st.shows("All 30 points placed"));
    // Every point is placed: a plus is off and says why; a minus frees one.
    assert!(bench.st.shows("#sheet.points.int.plus off"));
    assert!(
        bench
            .says("sheet.points.int.plus")
            .contains(w(W::BuildNoPoints))
    );
    bench.click("sheet.points.str.minus");
    bench.look();
    assert_eq!(bench.says("sheet.points.str"), (str_ - 1).to_string());
    assert!(bench.st.shows("1 point to place"), "{}", bench.st.dump());
    // The first press goes at once; the second is shown at once and waits for the
    // zone's answer and its second, then goes as the whole wish.
    let first = bench.asks(Duration::ZERO);
    assert_eq!(first.attributes.as_array()[0], str_ - 1);
    assert_eq!(first.attributes.as_array()[3], int);
    bench.click("sheet.points.int.plus");
    bench.look();
    assert_eq!(bench.says("sheet.points.int"), (int + 1).to_string());
    assert!(bench.st.shows(w(W::UiMeChanging)));
    assert_eq!(bench.link.poll("elder", bench.scene.now), None);
    bench.zone_answers(first, Duration::from_millis(100));
    let second = bench.zone_takes(Duration::from_millis(1200));
    assert_eq!(second.attributes.as_array()[3], int + 1);
    bench.look();
    assert_eq!(Choice::of(&bench.scene.build), second);
    assert_eq!(bench.says("sheet.points.int"), (int + 1).to_string());
    assert_eq!(bench.says("sheet.points.str"), (str_ - 1).to_string());
    assert!(bench.st.shows(w(W::SaidBuildSavedText)));
    // An element and a control style travel the same way.
    let fire = bench.st.shows("#sheet.element.fire picked");
    bench.click("sheet.element.fire");
    let taken = bench.zone_takes(Duration::from_millis(2400));
    assert_eq!(
        taken.aspects.contains(gm_core::matrix::Element::Fire),
        !fire
    );
    bench.look();
    assert_eq!(bench.st.shows("#sheet.element.fire picked"), !fire);
    let other = match bench.scene.build.mode {
        Mode::Action => ("rpg", Mode::Rpg),
        _ => ("action", Mode::Action),
    };
    bench.click(&format!("sheet.style.{}", other.0));
    assert_eq!(bench.zone_takes(Duration::from_millis(3600)).mode, other.1);
    bench.look();
    assert!(bench.st.shows(&format!("#sheet.style.{} picked", other.0)));
    // The two presses that place all thirty: every point back in hand, and the body's own.
    bench.click("sheet.reset");
    let bare = bench.zone_takes(Duration::from_millis(4800));
    assert_eq!(bare.attributes, bench.scene.build.floors(&bench.scene.pack));
    bench.click("sheet.suggested");
    let own = bench.zone_takes(Duration::from_millis(6000));
    let body = bench
        .scene
        .build
        .body_def(&bench.scene.pack)
        .expect("a body");
    assert_eq!(own.attributes, body.suggested);
}

/// What a point would do is said before it is placed: beside the plus, every number it
/// moves as the table writes a change; beside the minus, what one less takes.
#[test]
fn a_point_is_weighed_before_it_is_placed() {
    // A point in hand: the body's own spread with one taken off Strength.
    let mut scene = Scene::of("elder");
    let [str_, agi, con, int, spr] = scene.build.attributes.as_array();
    scene.build.attributes = gm_core::matrix::Attributes::new(str_ - 1, agi, con, int, spr);
    let mut bench = Bench::new(scene, Tab::Me);
    let more = bench.rest_on("sheet.points.con.plus");
    assert!(more.contains(w(W::UiMeOneMore)), "{more}");
    assert!(
        more.contains("Health ") && more.contains(" \u{2192} "),
        "{more}"
    );
    assert!(more.contains("Weapon defence "), "{more}");
    let less = bench.rest_on("sheet.points.int.minus");
    assert!(
        less.contains(w(W::UiMeOneLess)) && less.contains("Spell damage "),
        "{less}"
    );
}

/// In a fight, and while the body is down, every control is off and says why, and a
/// press changes nothing; a bound character's page has no control at all.
#[test]
fn every_control_is_off_with_its_reason_in_a_fight_and_gone_when_bound() {
    let controls = [
        "sheet.points.str.minus",
        "sheet.points.str.plus",
        "sheet.points.spr.minus",
        "sheet.element.fire",
        "sheet.element.air",
        "sheet.style.action",
        "sheet.style.rpg",
        "sheet.style.fps",
        "sheet.suggested",
        "sheet.reset",
    ];
    for (down, why) in [(false, w(W::BuildInFight)), (true, w(W::UiMeDead))] {
        let mut bench = Bench::new(Scene::of("elder"), Tab::Me);
        bench.scene.alive = !down;
        if !down {
            bench.link.fought(bench.scene.now);
        }
        bench.look();
        for id in controls {
            let seen = bench.st.find_id(id).unwrap_or_else(|| panic!("no {id}"));
            assert!(seen.off, "{id} is on: {}", bench.st.dump());
            assert!(bench.st.find(&format!("#{id}")).is_none());
        }
        for id in [
            "sheet.points.str.minus",
            "sheet.suggested",
            "sheet.style.fps",
        ] {
            assert!(bench.says(id).contains(why), "{id}: {}", bench.says(id));
        }
        assert!(bench.st.shows(why));
        assert_eq!(bench.link.poll("elder", bench.scene.now), None);
    }
    // The fight over (the zone's fifteen seconds after the last blow), they are live.
    let mut bench = Bench::new(Scene::of("elder"), Tab::Me);
    bench.link.fought(bench.scene.now);
    bench.scene.now += Duration::from_secs(16);
    bench.look();
    assert!(bench.st.shows("#sheet.points.str.minus on"));
    // Bound: the record of a build.
    let mut bench = Bench::new(Scene::of("elder").bound(), Tab::Me);
    bench.look();
    for id in controls {
        assert!(bench.st.find_id(id).is_none(), "{id} on a bound page");
    }
    assert!(bench.st.shows(w(W::BindingBound)) && bench.st.shows(w(W::BuildBound)));
    assert!(bench.st.find_id("sheet.points.str").is_none());
    let subtitle = "Elder, Classic, Bound";
    assert!(bench.st.shows(subtitle), "{}", bench.st.dump());
}

/// A refusal is said on the page, under the strip, in the table's sentence, and the
/// page is the zone's build again; the next press clears it.
#[test]
fn a_refusal_is_said_under_the_strip() {
    let mut bench = Bench::new(Scene::of("elder"), Tab::Me);
    bench.click("sheet.style.fps");
    bench.link.poll("elder", bench.scene.now).expect("asked");
    let said = w(W::SaidBuildNoRoomText);
    let full = Err(said.to_string());
    assert!(
        bench
            .link
            .answered(&full, &bench.scene.build, bench.scene.now)
    );
    bench.look();
    assert!(bench.st.shows(said), "{}", bench.st.dump());
    assert!(!bench.st.shows("#sheet.style.fps picked"));
    assert!(!bench.st.shows(w(W::UiMeToBind)));
    bench.click("sheet.points.str.minus");
    bench.look();
    assert!(!bench.st.shows(said));
}

/// The tabs turn by a press; the window's own button and Escape close it; the strip says
/// what is free, and under it where the build is bound.
#[test]
fn the_window_turns_and_closes() {
    let mut bench = Bench::new(Scene::of("soldier"), Tab::Me);
    bench.look();
    assert!(bench.st.shows("#sheet.tab.me picked"));
    assert!(bench.st.shows(w(W::UiMeStrip)) && bench.st.shows(w(W::UiMeToBind)));
    assert!(
        bench.st.shows("Soldier, Action, Unbound"),
        "{}",
        bench.st.dump()
    );
    for (key, tab) in [
        ("gear", Tab::Gear),
        ("skills", Tab::Skills),
        ("journey", Tab::Journey),
    ] {
        bench.click(&format!("sheet.tab.{key}"));
        assert_eq!(bench.sheet.tab, tab);
    }
    assert_eq!(bench.click("sheet.close").action, SheetAction::Close);
    let escape = UiInput {
        keys: vec![Key::Escape],
        ..Default::default()
    };
    assert_eq!(bench.frame(&escape).action, SheetAction::Close);
    // In the Arena a change is a costume, and the page says so.
    bench.sheet.tab = Tab::Me;
    bench.scene.costume = true;
    bench.look();
    assert!(bench.st.shows(w(W::UiMeCostume)));
}

/// With a thing of the practice ground's rack in hand the bar is that thing's, and the gear
/// says whose moves these are: what is worn there brings others.
#[test]
fn the_moves_of_a_lent_weapon_are_said_to_be_its() {
    let mut bench = Bench::new(Scene::of("elder"), Tab::Gear);
    bench.look();
    assert!(bench.st.shows(w(W::UiGearBrings)), "{}", bench.st.dump());
    bench.scene.lent = Some("Bow".to_string());
    bench.look();
    assert!(!bench.st.shows(w(W::UiGearBrings)));
    assert!(bench.st.shows("What the rack's Bow brings"));
}

/// The skills' tab lists the bar in its order with each cell's own name, says when a
/// skill is back in the one way a screen does, and where a locked one is earned; the
/// picked one is said in the table's line and the content's numbers.
#[test]
fn the_bar_is_listed_with_its_keys_and_its_locks() {
    let mut bench = Bench::new(Scene::of("elder"), Tab::Skills);
    bench.look();
    for own in [
        "Attack",
        "Second move",
        "Guard",
        "Body skill",
        "Weapon skill",
        "Signature",
    ] {
        assert!(bench.st.shows(own), "{own}: {}", bench.st.dump());
    }
    assert!(bench.st.shows("Earned at the Yard") && bench.st.shows("Earned at the Gate"));
    assert!(bench.st.shows("Earned at the Rite") && bench.st.shows("\u{d7}3"));
    assert!(bench.st.shows("Keys of the Classic style"));
    // The picked cell: the attack as it opens, with its rules line.
    let attack = &bench.scene.cells[0];
    let def = &bench.scene.pack.abilities[bench.scene.build.primary as usize];
    assert_eq!(attack.key, def.key);
    let rules = crate::describe::rules_line(def, TickRate::TOWN);
    let first = rules.split(" \u{b7} ").next().expect("a chip");
    assert!(bench.st.shows(first), "{rules}: {}", bench.st.dump());
    // A locked one says where it is earned, on paper.
    bench.click("sheet.skill.1");
    bench.look();
    assert!(
        bench.st.shows("Locked: earned at the Yard"),
        "{}",
        bench.st.dump()
    );
}

/// The journey's tab: the seven stages from the pack, done, now and later by what the
/// zone said; the own part a stage asks for is said with the pack's number, and only
/// for a stage whose trial asks one; the way to a stage is its button's.
#[test]
fn the_journey_is_a_record_of_its_stages() {
    let mut bench = Bench::new(Scene::of("elder"), Tab::Journey);
    bench.scene.journey = Some(Journey {
        passed: vec!["arrival".into()],
        bound: false,
    });
    bench.look();
    assert!(bench.st.shows("1 of 7 done"), "{}", bench.st.dump());
    for name in [
        "Arrival",
        "The Yard",
        "The Gate",
        "The Hall",
        "The Warden",
        "The Rite",
    ] {
        assert!(bench.st.shows(name), "{name}");
    }
    assert!(bench.st.shows("Done") && bench.st.shows("Now") && bench.st.shows("Later"));
    // The Yard is where the character stands: its trial asks a part, in words.
    assert!(bench.st.shows("#sheet.stage.1 picked"));
    assert!(
        bench
            .st
            .shows("You earn it with 8 blows struck, 5 taken, 2 heals, or 2% of it."),
        "{}",
        bench.st.dump()
    );
    assert_eq!(
        bench.click("sheet.way").action,
        SheetAction::ShowWay("yard".into())
    );
    // The Hall asks no part here: nothing is said of one. A stage that another comes before
    // has no way yet, and says which; one that is done has none any more.
    bench.click("sheet.stage.3");
    bench.look();
    assert!(!bench.st.shows("You earn it with"));
    assert!(bench.st.shows("#sheet.way says \"Opens after the Gate.\""));
    bench.click("sheet.stage.0");
    bench.look();
    assert!(!bench.st.shows("You earn it with"));
    assert!(bench.st.shows("#sheet.way off"));
    // The map is a button away.
    assert_eq!(
        bench.click("sheet.map").action,
        SheetAction::Open(crate::keys::Action::OpenJourney)
    );
    // What the Yard gives is the second move this character's hands would get.
    let second = &bench.scene.pack.abilities[bench.scene.build.secondary as usize];
    let name = crate::words::ability_name(&second.key, &second.ability.name);
    assert!(
        bench.st.shows(&format!("Second move: {name}")),
        "{}",
        bench.st.dump()
    );
}

/// START.md 5, "Stages in parts": the tab's head names the picked stage's part and counts
/// its stages alone; the journey's own are counted as before.
#[test]
fn a_second_part_has_its_heading_and_its_count() {
    let mut scene = Scene::of("elder");
    for key in ["orchard", "spring", "ridge"] {
        scene.pack.stages.push(StageDef {
            part: "valley".into(),
            ..stage(key, "town", 0)
        });
    }
    let mut bench = Bench::new(scene, Tab::Journey);
    let passed = [
        "arrival",
        "yard",
        "gate",
        "hall",
        "antechamber",
        "warden",
        "rite",
    ];
    bench.scene.journey = Some(Journey {
        passed: passed.iter().map(|s| s.to_string()).collect(),
        bound: true,
    });
    bench.look();
    assert!(bench.st.shows("Monastery Valley"), "{}", bench.st.dump());
    assert!(bench.st.shows("0 of 3 done"), "{}", bench.st.dump());
    assert!(bench.st.shows("#sheet.stage.7 picked"));
    bench.click("sheet.stage.2");
    bench.look();
    assert!(bench.st.shows("Journey") && bench.st.shows("7 of 7 done"));
}

#[test]
fn a_stage_this_raid_cannot_give_is_told_in_the_tab_and_fits() {
    let antechamber = 4;
    for size in SIZES {
        for why in [Gone::WithoutHim, Gone::BeforeHeCame] {
            let mut scene = Scene::of("soldier");
            let stages = scene.pack.stages.len();
            let before = scene.pack.stages.iter().take(antechamber);
            scene.journey = Some(Journey {
                passed: before.map(|s| s.trial.clone()).collect(),
                bound: false,
            });
            scene.lost = vec![None; stages];
            scene.lost[antechamber] = Some(why);
            let mut bench = Bench::new(scene, Tab::Journey);
            let mut canvas = Recorder::with_bundle(size.0, size.1);
            let input = UiInput::default();
            let mut ui = Ui::begin(&mut canvas, &mut bench.st, &input, "character", WIDE);
            ui.touch = size == (1560.0, 720.0);
            ui.fit_window(WIDE, HIGH);
            if ui.touch {
                bench.scene.hands.platform = crate::keys::Platform::Touch;
            }
            let view = bench.scene.view(GearFacts::default(), None);
            bench.sheet.frame(&mut ui, &view, &mut bench.link);
            ui.end();
            tidy(&canvas, &bench.st, WIDE);
            let what = format!("{why:?} at {size:?}");
            assert!(
                bench.st.clipped.is_empty(),
                "{what}: {:?}",
                bench.st.clipped
            );
            let said = gm_words::order::stage_gone("antechamber", why);
            let words = bench.st.seen.iter().find(|s| s.text == said);
            let words = words.unwrap_or_else(|| panic!("{what}: {}", bench.st.dump()));
            let way = bench.st.find_id("sheet.way").expect("the button");
            // (On its own row over the buttons since TB-221: clear of the way's button.)
            let (a, b) = (words.rect, way.rect);
            let apart = a.y + a.h <= b.y || a.x + a.w <= b.x;
            assert!(apart, "{what}: {words:?} {way:?}");
            assert!(!way.off, "{what}");
        }
    }
}

/// START.md 5, "What a player sees": a button in the tab's foot turns it to brother Toma's
/// questions, there from the first second; the page names them under their heading, each with
/// its cell and where it stands (answered with its letter, open with what to do, later with the
/// stage, empty), whole at every size; the same button brings the stages back as they were, and
/// a window opened again opens on them.
#[test]
fn brother_toma_s_questions_are_a_page_of_the_tab() {
    let mut scene = Scene::of("soldier");
    scene.journey = Some(Journey {
        passed: ["arrival", "yard", "gate", "toma_attack"]
            .map(String::from)
            .to_vec(),
        bound: false,
    });
    scene.worn.locked = 0;
    let mut bench = Bench::new(scene, Tab::Journey);
    bench.look();
    assert!(
        bench.st.shows("#sheet.questions says \"Toma's questions\""),
        "{}",
        bench.st.dump()
    );
    bench.click("sheet.questions");
    bench.look();
    let st = &bench.st;
    assert!(
        st.shows("Brother Toma's questions") && !st.shows("3 of 7 done"),
        "{}",
        st.dump()
    );
    assert!(
        st.shows("#sheet.question.1 says \"Answered: Az\""),
        "{}",
        st.dump()
    );
    let guard = st.find_id("sheet.question.2").expect("the guard's row");
    assert!(
        guard
            .text
            .starts_with("Turn a blow of the Sparring Master's with "),
        "{guard:?}"
    );
    // Nothing worn in the right hand brings no weapon skill: empty, past the Gate.
    assert!(st.shows("#sheet.question.5 says \"Empty in your hands: not asked\""));
    assert!(st.shows("#sheet.question.6 says \"Asked after The Rite\""));
    // (The fixture's prior gives a quest too: the button turns to his page next.)
    assert!(st.shows("#sheet.questions says \"Other tasks\""));
    for size in SIZES {
        let mut canvas = Recorder::with_bundle(size.0, size.1);
        let input = UiInput::default();
        let mut ui = Ui::begin(&mut canvas, &mut bench.st, &input, "character", WIDE);
        ui.fit_window(WIDE, HIGH);
        let view = bench.scene.view(GearFacts::default(), None);
        bench.sheet.frame(&mut ui, &view, &mut bench.link);
        ui.end();
        tidy(&canvas, &bench.st, WIDE);
        assert!(
            bench.st.clipped.is_empty(),
            "{size:?}: {:?}",
            bench.st.clipped
        );
    }
    bench.click("sheet.questions");
    bench.click("sheet.questions");
    bench.look();
    assert!(bench.st.shows("3 of 7 done") && bench.st.shows("#sheet.stage.3 picked"));
    assert_eq!(MyCharacter::on(Tab::Journey).page, 0);
}

/// START.md 5, "Any giver's quests" (TB-306): quests of another giver (the prior's, with no
/// letter, of cells brother Toma asks of too) are not on Toma's page; the button on his page
/// turns to a page of the other givers' quests, a row a quest with the giver's name over where
/// it stands (done with no letter to name; later with the stage), whole at every size; the
/// button there brings the stages back.
#[test]
fn other_givers_quests_are_a_page_of_their_own() {
    use gm_core::trial::{Cell, Deed, QuestDef};
    let mut scene = Scene::of("soldier");
    let prior = |key: &str, cell: Cell, after: &str| QuestDef {
        key: key.into(),
        giver: "prior".into(),
        deed: Deed::Cell {
            cell,
            against: String::new(),
        },
        after: after.into(),
        map: "town".into(),
        letter: None,
    };
    for q in [
        prior("prior_attack", Cell::Attack, ""),
        prior("prior_second", Cell::Second, "yard"),
    ] {
        scene.pack.trials.push(q.act());
        scene.pack.quests.push(q);
    }
    scene.journey = Some(Journey {
        passed: ["arrival", "prior_attack"].map(String::from).to_vec(),
        bound: false,
    });
    let mut bench = Bench::new(scene, Tab::Journey);
    bench.click("sheet.questions");
    bench.look();
    let st = &bench.st;
    assert!(st.shows("Brother Toma's questions"), "{}", st.dump());
    assert!(st.find_id("sheet.question.6").is_some() && st.find_id("sheet.question.7").is_none());
    assert!(!st.shows("Prior Dobrovit"), "{}", st.dump());
    assert!(
        st.shows("#sheet.questions says \"Other tasks\""),
        "{}",
        st.dump()
    );
    bench.click("sheet.questions");
    bench.look();
    let st = &bench.st;
    assert!(
        st.shows("Other tasks") && st.shows("Prior Dobrovit"),
        "{}",
        st.dump()
    );
    // (The fixture's own count of the brethren first, headed by its name, TB-307.)
    assert!(st.shows("Count My Brethren"), "{}", st.dump());
    // (And the gardener's basket, TB-308: later too, headed by its name beside its giver.)
    assert!(
        st.shows("The Infirmary's Herbs") && st.shows("Gardener"),
        "{}",
        st.dump()
    );
    // (And brother Krševan's stone, TB-309.)
    assert!(
        st.shows("A Ringed Stone") && st.shows("Brother Krševan"),
        "{}",
        st.dump()
    );
    let later = "Asked after The Yard";
    assert!(st.shows(&format!("#sheet.question.1 says \"{later}\"")));
    assert!(st.shows(&format!("#sheet.question.2 says \"{later}\"")));
    assert!(st.shows(&format!("#sheet.question.3 says \"{later}\"")));
    assert!(st.shows("#sheet.question.4 says \"Done\""), "{}", st.dump());
    assert!(st.shows(&format!("#sheet.question.5 says \"{later}\"")));
    assert!(st.find_id("sheet.question.6").is_none());
    assert!(
        st.shows("#sheet.questions says \"Stages\""),
        "{}",
        st.dump()
    );
    for size in SIZES {
        let mut canvas = Recorder::with_bundle(size.0, size.1);
        let input = UiInput::default();
        let mut ui = Ui::begin(&mut canvas, &mut bench.st, &input, "character", WIDE);
        ui.fit_window(WIDE, HIGH);
        let view = bench.scene.view(GearFacts::default(), None);
        bench.sheet.frame(&mut ui, &view, &mut bench.link);
        ui.end();
        tidy(&canvas, &bench.st, WIDE);
        let clipped = &bench.st.clipped;
        assert!(clipped.is_empty(), "{size:?}: {clipped:?}");
    }
    bench.click("sheet.questions");
    bench.look();
    assert!(bench.st.shows("#sheet.questions says \"Toma's questions\""));
    assert!(bench.st.shows("1 of 7 done"), "{}", bench.st.dump());
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn what_cannot_be_taken_is_off_and_says_why() {
    let pack = test_content::pack(TickRate::TOWN);
    let by = |key: &str| pack.find(key).unwrap_or_else(|| panic!("no {key}"));
    let ironclad = pack.build("ironclad").expect("ironclad").clone();
    let blade = pack.build("blade").expect("blade").clone();
    let musketeer = pack.build("musketeer").expect("musketeer").clone();
    // A firearm in an action build; a sword and a guard in an FPS build.
    assert_eq!(
        why_not(&pack, &blade, Slot::Primary, by("musket")).as_deref(),
        Some(w(W::SaidBuildGunStyleText))
    );
    assert_eq!(
        why_not(&pack, &musketeer, Slot::Primary, by("sword")).as_deref(),
        Some(w(W::SaidBuildStyleWeaponText))
    );
    assert_eq!(
        why_not(&pack, &musketeer, Slot::Guard, by("parry")).as_deref(),
        Some(w(W::SaidBuildStyleGuardText))
    );
    // An aspect the build lacks; what is in the kit already is fine. (The nova and
    // the stomp are the staff's second moves since BODIES.md 3.6: secondaries.)
    assert_eq!(
        why_not(&pack, &ironclad, Slot::Active, by("frost_nova")).as_deref(),
        Some("Frost Nova needs Water. Choose Water as one of your elements.")
    );
    assert_eq!(why_not(&pack, &ironclad, Slot::Active, by("fortify")), None);
    assert_eq!(
        why_not(&pack, &ironclad, Slot::Primary, ironclad.primary),
        None
    );
}

/// TB-309 (the tester's note): on the page of other givers, a quest open but not heard on this
/// client says that its giver has a task, not its deed (the stone is not taken before Krševan is
/// heard); heard, it says what to do. Brother Toma's page is not touched.
#[test]
fn another_givers_quest_not_heard_says_its_giver_has_a_task() {
    let mut scene = Scene::of("soldier");
    scene.journey = Some(Journey {
        passed: ["arrival", "yard"].map(String::from).to_vec(),
        bound: false,
    });
    let page = |scene: Scene| {
        let mut bench = Bench::new(scene, Tab::Journey);
        bench.click("sheet.questions");
        bench.look();
        bench.click("sheet.questions");
        bench.look();
        bench
    };
    let asks = "Brother Krševan has a task.";
    let bench = page(scene);
    let st = &bench.st;
    assert!(
        st.shows("A Ringed Stone") && st.shows(asks),
        "{}",
        st.dump()
    );
    assert!(!st.shows("Take a ringed stone from the Old Quarry."));
    let mut scene = bench.scene;
    scene.heard = vec![crate::quests::heard("ringed_stone")];
    let bench = page(scene);
    let st = &bench.st;
    assert!(
        st.shows("Take a ringed stone from the Old Quarry."),
        "{}",
        st.dump()
    );
    assert!(!st.shows(asks), "{}", st.dump());
}
