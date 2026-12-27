//! The Classic style's clicks against the zone and the content as they ship, on a bare
//! floor: the client's orders (`Rpg`) make the frames, the simulation answers. By default
//! every click is a blow (MODES.md 5.1, 5.5); for who has switched it on, one click has the
//! enemy fought (5.7).

use std::path::Path;

use glam::Vec3;
use gm_core::build::{Build, ContentPack, Sheet};
use gm_core::collide::BoxWorld;
use gm_core::matrix::Aspects;
use gm_core::sim::{Driver, GuardState, Input, Zone, ZoneEvent};
use gm_core::tick::TickRate;
use gm_core::trace::CollisionWorld;
use gm_core::vocab::Mode;

use super::{Act, Body, Hands, Rpg, Word};

const CONTENT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
/// The camera's yaw: beside the target, as a player's is.
const CAMERA: f32 = 10.0;

/// What happened, and when, in seconds from the start.
#[derive(Default)]
struct Told {
    /// The own hand's hurts: whom, how much.
    hits: Vec<(f32, u32, i32)>,
    /// The scripts begun: the ability's slot.
    begun: Vec<(f32, u8)>,
    words: Vec<(f32, Word)>,
    visits: Vec<u32>,
    died: Option<f32>,
}

/// A yard: one of the Classic style, and those that stand about.
struct Yard<'w> {
    world: &'w dyn CollisionWorld,
    zone: Zone,
    pack: ContentPack,
    me: u32,
    rpg: Rpg,
    hands: Hands,
    told: Told,
    tick: u32,
}

/// `body` of the Classic style with `weapon` in the hand, a sword's beside a shield.
fn fighter(pack: &ContentPack, body: &str, weapon: &str) -> Sheet {
    let looks = gm_content::looks::Looks::load_dir(Path::new(CONTENT)).expect("the looks");
    let index = pack.body(body).expect("the body");
    let def = &pack.bodies[index as usize];
    let aspects = def.element.map_or(Aspects::NONE, Aspects::one);
    let build = Build::of_body(pack, index, Mode::Rpg, def.suggested, aspects, Vec::new())
        .expect("a build");
    let mut templates = vec![String::new(); 6];
    templates[0] = weapon.into();
    if weapon == "sword" {
        templates[1] = "shield".into();
    }
    let worn = gm_content::worn::worn_of(&looks, pack, &build, &templates);
    Sheet::wearing(build, worn, pack, 1)
}

impl<'w> Yard<'w> {
    fn new(world: &'w dyn CollisionWorld, rate: TickRate, body: &str, weapon: &str) -> Yard<'w> {
        let pack = gm_content::load_dir(Path::new(CONTENT), rate).expect("the content");
        let sheet = fighter(&pack, body, weapon);
        let mut zone = Zone::new(rate, 7, Vec::new(), pack.clone());
        let me = zone.add_body(sheet, Vec3::new(0.0, 0.0, 24.0), CAMERA, Driver::Mind);
        Yard {
            world,
            zone,
            pack,
            me,
            rpg: Rpg::new(),
            hands: Hands {
                camera: CAMERA,
                ..Hands::default()
            },
            told: Told::default(),
            tick: 0,
        }
    }

    fn keeps_on(mut self) -> Self {
        self.rpg.keep_on(true);
        self
    }

    fn stands(&mut self, creature: &str, at: Vec3) -> u32 {
        let def = self.pack.creatures.iter().find(|c| c.key == creature);
        let sheet = Sheet::creature(def.expect(creature), &self.pack, gm_core::sim::TEAM_WILD);
        self.zone.add_body(sheet, at, 180.0, Driver::Mind)
    }

    fn dummy(&mut self, x: f32, y: f32) -> u32 {
        self.stands("dummy", Vec3::new(x, y, 24.0))
    }

    fn bodies(&self) -> Vec<Body> {
        let others = self.zone.players().filter(|p| p.alive && p.id != self.me);
        others
            .map(|p| Body {
                id: p.id,
                origin: p.mover.mv.origin,
                frame: p.frame(),
                crouched: false,
                enemy: !p.unhurt,
                unhurt: p.unhurt,
            })
            .collect()
    }

    fn at(&self) -> Vec3 {
        self.zone.player(self.me).unwrap().mover.mv.origin
    }

    /// A left click on a body, or on the ground there.
    fn click(&mut self, on: u32) {
        let body = self.bodies().into_iter().find(|b| b.id == on);
        self.rpg
            .press_on(self.world, Vec3::Z * 200.0, Vec3::X, body.as_ref());
    }

    fn click_ground(&mut self, at: Vec3) {
        let from = Vec3::Z * 200.0;
        self.rpg
            .press_on(self.world, from, (at - from).normalize(), None);
    }

    fn runs(&mut self, secs: f32) {
        let hz = self.zone.rate.hz();
        for _ in 0..(secs * hz as f32).ceil() as u32 {
            self.step(hz);
        }
    }

    /// A tick, as the client's prediction and the zone make it.
    fn step(&mut self, hz: u32) {
        let bodies = self.bodies();
        self.rpg.lost(|id| bodies.iter().any(|b| b.id == id));
        let p = self.zone.player(self.me).unwrap();
        let (mover, sheet) = (p.mover, p.sheet.clone());
        let f = self.rpg.frame(
            self.world, &sheet, &mover, &bodies, self.hands, CAMERA, self.tick, hz,
        );
        self.tick += 1;
        let now = self.tick as f32 / hz as f32;
        self.told.words.extend(f.word.map(|w| (now, w)));
        self.told.visits.extend(f.visits);
        let mut buttons = f.buttons;
        if self.hands.guard && !f.guard_waits {
            buttons |= gm_core::sim::buttons::GUARD;
        }
        if f.use_slot > 0 {
            buttons |= gm_core::sim::buttons::USE;
        }
        let input = Input {
            buttons,
            yaw: CAMERA,
            forward: f.forward,
            side: f.side,
            ability: f.ability,
            target: f.target,
            use_slot: f.use_slot,
            ..Input::default()
        };
        self.zone.drive(self.me, input);
        self.zone.step(self.world);
        let runs = |m: &gm_core::sim::Mover| m.script.map(|s| (s.ability, s.started));
        let after = runs(&self.zone.player(self.me).unwrap().mover);
        if after != runs(&mover) {
            self.told.begun.extend(after.map(|(slot, _)| (now, slot)));
        }
        for e in std::mem::take(&mut self.zone.events) {
            if let ZoneEvent::Hit {
                attacker,
                target,
                amount,
                ..
            } = e
                && attacker == self.me
            {
                self.told.hits.push((now, target, amount));
            }
        }
        if self.zone.players().any(|p| !p.alive) {
            self.told.died.get_or_insert(now);
        }
    }

    fn blows_at(&self, who: u32) -> usize {
        self.told.hits.iter().filter(|h| h.1 == who).count()
    }
}

/// The owner's way (2026-10-08): the first click picks, and each one after it is a blow;
/// nothing fires by itself. The body walks up for it, a bow's into its range.
#[test]
fn every_click_after_the_first_is_one_blow() {
    let floor = BoxWorld::floor();
    for (body, weapon, x) in [("soldier", "sword", 220.0), ("huntress", "bow", 800.0)] {
        let mut y = Yard::new(&floor, TickRate::TOWN, body, weapon);
        let dummy = y.dummy(x, 0.0);
        y.click(dummy);
        assert_eq!(y.rpg.target, Some(dummy));
        y.runs(4.0);
        assert!(y.told.begun.is_empty(), "{weapon}: the first click strikes");
        assert!(y.at().truncate().length() < 1.0, "{weapon}: and walks");
        assert!(y.rpg.waits_for_a_click(1.0), "the next click is told");
        for n in 1..=3 {
            y.click(dummy);
            assert!(!y.rpg.waits_for_a_click(1.0));
            y.runs(5.0);
            assert_eq!(y.told.begun.len(), n, "{weapon}: a blow a click");
            assert_eq!(y.blows_at(dummy), n, "{weapon}");
        }
        assert!(!y.rpg.fights());
        assert!(y.told.words.is_empty(), "{:?}", y.told.words);
    }
}

/// With the switch on: one click, and he is dead, from the sword's reach and from the bow's
/// range. The next one is not gone after.
#[test]
fn switched_on_one_click_fights_until_it_is_dead() {
    let floor = BoxWorld::floor();
    for rate in [TickRate::TOWN, TickRate::COMBAT] {
        for (body, weapon, x) in [
            ("soldier", "sword", 220.0),
            ("huntress", "bow", 800.0),
            ("sorceress", "staff", 800.0),
        ] {
            let mut y = Yard::new(&floor, rate, body, weapon).keeps_on();
            let dummy = y.dummy(x, 0.0);
            let other = y.dummy(x, 300.0);
            y.click(dummy);
            y.runs(200.0);
            let what = format!("{weapon} at {} Hz: {:?}", rate.hz(), y.told.words);
            assert!(y.told.died.is_some(), "{what}");
            assert_eq!(y.rpg.target, None, "{what}");
            assert!(!y.rpg.fights(), "{what}");
            assert_eq!(y.blows_at(other), 0, "{what}");
            println!(
                "{body} {weapon} {} Hz: dead {:.1} s after the click, {} blows",
                rate.hz(),
                y.told.died.unwrap(),
                y.told.begun.len()
            );
        }
    }
}

/// The same weapon in the Action style: the button held is one blow, and the button pressed
/// again and again as fast as it takes.
#[test]
fn switched_on_it_strikes_as_fast_as_a_hand_that_never_rests() {
    let floor = BoxWorld::floor();
    let rate = TickRate::TOWN;
    for (body, weapon, x) in [("soldier", "sword", 60.0), ("huntress", "bow", 400.0)] {
        let mut classic = Yard::new(&floor, rate, body, weapon).keeps_on();
        let dummy = classic.dummy(x, 0.0);
        classic.click(dummy);
        classic.runs(30.0);
        let blows = |held: bool| {
            let mut y = Yard::new(&floor, rate, body, weapon);
            let dummy = y.dummy(x, 0.0);
            for tick in 0..30 * rate.hz() {
                let down = held || tick % 2 == 0;
                let input = Input {
                    buttons: u16::from(down) * gm_core::sim::buttons::PRIMARY,
                    target: dummy,
                    ..Input::default()
                };
                y.zone.drive(y.me, input);
                y.zone.step(&floor);
            }
            let hurt =
                |e: &ZoneEvent| matches!(e, ZoneEvent::Hit { target, .. } if *target == dummy);
            y.zone.events.iter().filter(|e| hurt(e)).count()
        };
        let (held, clicked) = (blows(true), blows(false));
        let now = classic.blows_at(dummy);
        println!(
            "{weapon}, 30 s: switched on {now}, held {held}, clicked at 10 a second {clicked}"
        );
        assert_eq!(held, 1, "{weapon}: a button held is one blow");
        assert!(now + 1 >= clicked && now <= clicked + 1, "{weapon}");
    }
}

/// Out of stamina it stands ready, says so once, and strikes on when some is back.
#[test]
fn switched_on_an_empty_purse_is_said_once_and_waited_for() {
    let floor = BoxWorld::floor();
    let mut y = Yard::new(&floor, TickRate::TOWN, "huntress", "bow").keeps_on();
    let dummy = y.dummy(400.0, 0.0);
    y.click(dummy);
    y.runs(60.0);
    let words: Vec<Word> = y.told.words.iter().map(|w| w.1).collect();
    assert_eq!(words, [Word::NoStamina(Act::Primary, true)]);
    let said = y.told.words[0].0;
    let after = y.told.begun.iter().filter(|b| b.0 > said).count();
    assert!(after > 5, "{after} arrows after it was said");
    // Asked for by a click a time, it is said of each that comes to nothing.
    let mut y = Yard::new(&floor, TickRate::TOWN, "huntress", "bow");
    let dummy = y.dummy(400.0, 0.0);
    y.click(dummy);
    for _ in 0..12 {
        y.click(dummy);
        y.runs(1.15);
    }
    let bare = Word::NoStamina(Act::Primary, false);
    assert!(
        y.told.words.iter().any(|w| w.1 == bare),
        "{:?}",
        y.told.words
    );
}

/// No more blows at `one` once the one under way is done.
fn quiet<'w>(mut y: Yard<'w>, one: u32, what: &str) -> Yard<'w> {
    y.runs(1.0);
    let had = y.blows_at(one);
    y.runs(4.0);
    assert_eq!(y.blows_at(one), had, "{what}");
    y
}

/// Another order ends it: a click on the ground, a walking key, Escape, another enemy. A
/// skill's key is one use, and the striking goes on.
#[test]
fn switched_on_another_order_ends_it_and_a_skill_does_not() {
    let floor = BoxWorld::floor();
    let new = || {
        let mut y = Yard::new(&floor, TickRate::TOWN, "soldier", "sword").keeps_on();
        let (one, two) = (y.dummy(200.0, 0.0), y.dummy(200.0, 200.0));
        y.click(one);
        y.runs(4.0);
        assert!(y.blows_at(one) > 2 && y.blows_at(two) == 0);
        (y, one, two)
    };
    let (mut y, one, _) = new();
    y.click_ground(Vec3::new(-300.0, 0.0, 0.0));
    let y = quiet(y, one, "the ground");
    assert!(y.at().x < -250.0 && y.rpg.target == Some(one), "{}", y.at());
    let (mut y, one, _) = new();
    y.hands.axes = (-1.0, 0.0);
    y.runs(0.2);
    y.hands.axes = (0.0, 0.0);
    quiet(y, one, "a walking key");
    let (mut y, one, _) = new();
    assert!(y.rpg.escape());
    assert_eq!(quiet(y, one, "Escape").rpg.target, None);
    let (mut y, one, two) = new();
    y.click(two);
    let y = quiet(y, one, "another enemy");
    assert!(y.blows_at(two) > 2);
    // The body's skill, once; then the sword again.
    let (mut y, one, _) = new();
    let skill = y.zone.player(y.me).unwrap().sheet.kit.actives[0].expect("a skill");
    y.rpg.ask(Act::Active(1));
    y.runs(12.0);
    let used: Vec<usize> = (0..y.told.begun.len())
        .filter(|i| y.told.begun[*i].1 == skill)
        .collect();
    assert_eq!(used.len(), 1, "one use");
    assert!(y.told.begun.len() > used[0] + 5, "and on");
    assert!(y.rpg.fights() && y.blows_at(one) > 6);
}

/// The guard's key stops the blows and is not lost in the one under way; let go, they go on.
#[test]
fn switched_on_the_guard_comes_up_between_the_blows() {
    let floor = BoxWorld::floor();
    let mut y = Yard::new(&floor, TickRate::COMBAT, "soldier", "sword").keeps_on();
    let dummy = y.dummy(100.0, 0.0);
    y.click(dummy);
    y.runs(3.0);
    y.hands.guard = true;
    y.runs(1.0);
    let begun = y.told.begun.len();
    let guard = y.zone.player(y.me).unwrap().mover.guard;
    assert_ne!(guard, GuardState::None, "it is up");
    y.runs(2.0);
    assert_eq!(y.told.begun.len(), begun, "nothing is struck behind it");
    y.hands.guard = false;
    y.runs(2.0);
    assert!(y.told.begun.len() > begun + 1);
}

/// Nobody who is no enemy, nobody whom no path leads to, and
/// nobody for ever: it is let go, with one word that says why.
#[test]
fn switched_on_it_is_let_go_and_said_when_it_cannot_be() {
    let floor = BoxWorld::floor();
    let mut y = Yard::new(&floor, TickRate::TOWN, "soldier", "sword").keeps_on();
    let friend = y.dummy(200.0, 0.0);
    y.rpg.sides.others.push(friend);
    y.click(friend);
    y.click(friend);
    y.runs(3.0);
    assert!(y.told.begun.is_empty() && !y.rpg.fights() && y.told.words.is_empty());
    // By its key it is asked for all the same: that is said.
    y.rpg.ask(Act::Primary);
    y.runs(3.0);
    assert!(y.told.begun.is_empty() && y.at().truncate().length() < 1.0);
    assert_eq!(y.told.words.pop().map(|w| w.1), Some(Word::NoFoe(friend)));
    // On a ledge that nobody climbs.
    let mut ledge = BoxWorld::floor();
    ledge.push(Vec3::new(236.0, -64.0, 0.0), Vec3::new(364.0, 64.0, 100.0));
    let mut y = Yard::new(&ledge, TickRate::TOWN, "soldier", "sword").keeps_on();
    let up = y.stands("dummy", Vec3::new(300.0, 0.0, 124.1));
    y.click(up);
    y.runs(3.0);
    assert!(!y.rpg.fights());
    assert_eq!(y.told.words[0].1, Word::NoWay(Act::Primary));
    // One who runs as fast.
    let mut y = Yard::new(&floor, TickRate::TOWN, "soldier", "sword").keeps_on();
    let runs = y.dummy(300.0, 0.0);
    y.click(runs);
    let mut secs = 0.0;
    while y.rpg.fights() && secs < 30.0 {
        let away = y.at() + Vec3::new(300.0, 0.0, 0.0);
        y.zone.put(&floor, runs, Some(away));
        y.runs(0.05);
        secs += 0.05;
    }
    assert!((4.5..6.0).contains(&secs), "given up after {secs:.1} s");
    assert_eq!(y.told.words[0].1, Word::GotAway(runs));
}

/// Somebody stands in the line of the shot (A-26): a fight goes round for a clear one; by
/// single clicks the arrow meets him, which is said once a pick. In a passage there is no
/// way round: the bow is not let go at him, and that is said.
#[test]
fn a_body_in_the_line_of_a_shot_is_gone_round_or_said() {
    let floor = BoxWorld::floor();
    let mut y = Yard::new(&floor, TickRate::TOWN, "huntress", "bow").keeps_on();
    let (target, between) = (y.dummy(400.0, 0.0), y.dummy(200.0, 0.0));
    y.click(target);
    y.runs(15.0);
    assert_eq!(y.blows_at(between), 0);
    assert!(y.blows_at(target) > 5, "{:?}", y.told.words);
    assert!(y.told.words.iter().all(|w| w.1 != Word::InTheWay));

    let mut y = Yard::new(&floor, TickRate::TOWN, "huntress", "bow");
    let (target, between) = (y.dummy(400.0, 0.0), y.dummy(200.0, 0.0));
    y.click(target);
    let mut said = 0;
    for _ in 0..3 {
        y.click(target);
        y.runs(2.0);
        let (_, who, _) = *y.told.hits.last().expect("the arrow met somebody");
        assert_eq!(who, between);
        let eye = y.zone.player(y.me).unwrap().mover.eye();
        let at = Vec3::new(185.0, 0.0, 40.0);
        let bodies = y.bodies();
        said += usize::from(y.rpg.met(eye, who, at, &bodies) == Some(Word::InTheWay));
    }
    assert_eq!(said, 1, "once a pick");

    let mut passage = BoxWorld::floor();
    passage.push(Vec3::new(-200.0, 40.0, 0.0), Vec3::new(700.0, 80.0, 200.0));
    passage.push(
        Vec3::new(-200.0, -80.0, 0.0),
        Vec3::new(700.0, -40.0, 200.0),
    );
    let mut y = Yard::new(&passage, TickRate::TOWN, "huntress", "bow").keeps_on();
    let (target, between) = (y.dummy(400.0, 0.0), y.dummy(200.0, 0.0));
    y.click(target);
    y.runs(10.0);
    assert_eq!((y.blows_at(target), y.blows_at(between)), (0, 0));
    let words: Vec<Word> = y.told.words.iter().map(|w| w.1).collect();
    assert_eq!(words, [Word::InTheWay]);
}

#[test]
fn nothing_that_harms_is_pressed_at_one_of_the_towns_people() {
    let floor = BoxWorld::floor();
    for keeps_on in [false, true] {
        let mut y = Yard::new(&floor, TickRate::TOWN, "soldier", "sword");
        y.rpg.keep_on(keeps_on);
        let smith = y.stands("smith", Vec3::new(400.0, 0.0, 24.0));
        y.zone.set_unhurt(smith, true);
        y.click(smith);
        for act in [Act::Primary, Act::Secondary] {
            y.rpg.ask(act);
            y.runs(3.0);
            assert!(y.told.begun.is_empty() && y.at().truncate().length() < 1.0);
            let word = y.told.words.pop().map(|w| w.1);
            assert_eq!(word, Some(Word::NoFoe(smith)), "{act:?} {keeps_on}");
        }
        y.rpg.clear_target();
        y.rpg.wait_for_click(Act::Secondary);
        y.click(smith);
        y.runs(3.0);
        assert!(y.told.begun.is_empty() && y.told.visits.is_empty());
        assert_eq!(y.told.words.pop().map(|w| w.1), Some(Word::NoFoe(smith)));
    }
}

#[test]
fn the_second_click_on_one_of_the_towns_people_walks_up_and_speaks() {
    let floor = BoxWorld::floor();
    for keeps_on in [false, true] {
        let mut y = Yard::new(&floor, TickRate::TOWN, "soldier", "sword");
        y.rpg.keep_on(keeps_on);
        let smith = y.stands("smith", Vec3::new(600.0, 0.0, 24.0));
        y.zone.set_unhurt(smith, true);
        let there = y.bodies()[0];
        y.click(smith);
        assert_eq!(y.rpg.hover(Some(&there)), super::Hover::Body);
        y.runs(2.0);
        assert!(y.at().truncate().length() < 1.0 && y.told.visits.is_empty());
        y.click(smith);
        y.runs(5.0);
        assert_eq!(y.told.visits, [smith], "once");
        let far = (y.at() - there.origin).length();
        assert!(far <= gm_net::control::NPC_REACH && far > 64.0, "{far}");
        y.click(smith);
        y.runs(1.0);
        assert_eq!(y.told.visits, [smith, smith], "beside them at once");
        assert!(y.told.begun.is_empty() && y.told.words.is_empty());
    }
}

#[test]
fn another_order_ends_the_walk_to_one_of_the_towns_people() {
    let floor = BoxWorld::floor();
    let orders: [fn(&mut Yard); 4] = [
        |y| y.click_ground(Vec3::new(0.0, 200.0, 0.0)),
        |y| y.hands.axes = (-1.0, 0.0),
        |y| y.rpg.ask(Act::Primary),
        |y| y.rpg.clear_target(),
    ];
    for order in orders {
        let mut y = Yard::new(&floor, TickRate::TOWN, "soldier", "sword");
        let smith = y.stands("smith", Vec3::new(900.0, 0.0, 24.0));
        y.zone.set_unhurt(smith, true);
        y.click(smith);
        y.click(smith);
        y.runs(0.5);
        order(&mut y);
        y.runs(0.5);
        y.hands.axes = (0.0, 0.0);
        y.runs(6.0);
        assert!(y.told.visits.is_empty() && y.told.begun.is_empty());
    }
}
