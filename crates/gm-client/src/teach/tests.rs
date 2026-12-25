//! The lessons: what makes each due, what ends it, and what it says to whose hands. No
//! place of a map is in here, as none is in the lessons.

use super::*;
use crate::notice::tests::{lanes_and_chat, lanes_on, open};
use crate::notice::{HudLayout, Lane, TEACH_SECS};
use crate::ui::tests::{Recorder, SIZES, assert_contrast, tidy_in};
use crate::ui::{PANEL_HIGH, Rect, scale_for};

const STYLES: [Style; 3] = [Style::Action, Style::Rpg, Style::Fps];
const HANDS: [Platform; 3] = [Platform::Native, Platform::Browser, Platform::Touch];

fn cell(name: &str, action: Action, how: How) -> Option<Cell> {
    Some(Cell {
        name: name.to_string(),
        action,
        how,
        used: false,
    })
}

/// A character that needs no lesson now: everything it has is full, nobody is near.
fn quiet() -> Facts {
    Facts {
        time: 0.0,
        style: Style::Action,
        platform: Platform::Native,
        open: true,
        banner: false,
        alive: true,
        held: true,
        view: (90.0, 0.0),
        at: Vec3::ZERO,
        known: true,
        struck: false,
        attack: Attack::Close,
        striking: false,
        dummy: None,
        foe: None,
        foes: 0,
        fighting: false,
        health: 1.0,
        stamina: 1.0,
        mana: 1.0,
        guard: Some(Guard {
            name: "Shield Wall".to_string(),
            parry: false,
            up: false,
        }),
        body: None,
        second: None,
        weapon: None,
        signature: None,
        kit: None,
        seated: false,
        reloading: false,
        target: None,
        harm: None,
        shrine: false,
        squad: 0,
        goal: None,
        opened: false,
        unbound: true,
        sheet: false,
        map: false,
        rack: None,
    }
}

/// Somebody plays: the lessons and the lanes, a tenth of a second a frame.
struct Play {
    facts: Facts,
    who: &'static str,
    lessons: Lessons,
    taught: Taught,
    notices: Notices,
    /// The view turns a hair each frame: somebody is there.
    there: bool,
    /// The own blows say "Weak!" (`Some(true)`) or "Resisted".
    tag: Option<bool>,
    /// Every lesson that came up, in order.
    said: Vec<String>,
}

const FRAME: f32 = 0.1;

impl Play {
    fn new(facts: Facts) -> Play {
        Play {
            facts,
            who: "Ana",
            lessons: Lessons::default(),
            taught: Taught::default(),
            notices: Notices::default(),
            there: true,
            tag: None,
            said: Vec::new(),
        }
    }

    /// The first minute's lessons were had: what is asked about is another.
    fn grown(facts: Facts, but: &str) -> Play {
        let mut play = Play::new(facts);
        for l in LESSONS.iter().filter(|l| l.id != but) {
            play.taught.learn("Ana", l.id);
        }
        play.facts.struck = true;
        play
    }

    fn frame(&mut self) {
        self.facts.time += FRAME;
        if self.there {
            self.facts.view.1 = if self.facts.view.1 == 0.0 { 0.02 } else { 0.0 };
        }
        let was = self.up();
        if let Some(strong) = self.tag {
            self.lessons.tagged(strong);
        }
        self.lessons
            .frame(self.who, &self.facts, &mut self.taught, &mut self.notices);
        // (One lane, one lesson: never two at once.)
        assert!(self.notices.shown(Lane::Teaching).count() <= 1);
        let now = self.up();
        if let Some(id) = now.clone().filter(|_| now != was) {
            self.said.push(id);
        }
        let idle = self.lessons.idle();
        let open = self.facts.open;
        self.notices
            .tick(FRAME, |lane| open && !(idle && lane == Lane::Teaching));
    }

    fn run(&mut self, secs: f32) -> &mut Play {
        for _ in 0..(secs / FRAME).round() as usize {
            self.frame();
        }
        self
    }

    fn up(&self) -> Option<String> {
        self.notices.teaching().map(str::to_string)
    }

    fn had(&self, id: &str) -> bool {
        self.taught.had(self.who, id)
    }
}

/// A lesson's trigger: the facts that make it due, and what the player then does.
type Trigger = (&'static str, fn(&mut Facts), fn(&mut Play));

/// Every lesson with its moment and its end; one that only has to be read ends itself.
const TRIGGERS: &[Trigger] = &[
    ("look", |_| {}, |p| p.facts.view.0 += 90.0),
    ("move", |_| {}, |p| p.facts.at.x += 100.0),
    (
        "attack",
        |f| {
            f.struck = false;
            f.dummy = Some(("a training dummy".to_string(), 300.0));
        },
        |p| p.facts.struck = true,
    ),
    (
        "body_skill",
        |f| f.body = cell("Mighty Strike", Action::Skill(1), How::Close),
        |p| p.facts.body.as_mut().expect("the skill").used = true,
    ),
    (
        "objective",
        |f| f.goal = Some(600.0),
        |p| p.facts.goal = Some(100.0),
    ),
    ("guard", |f| f.foe = Some(40.0), |p| p.lessons.blocked()),
    (
        "kit",
        |f| {
            f.kit = cell("Bandage", Action::Item(1), How::Alone);
            f.health = 0.5;
            f.fighting = true;
        },
        |p| p.facts.kit.as_mut().expect("the kit").used = true,
    ),
    ("rest", |f| f.health = 0.6, |p| p.facts.seated = true),
    (
        "second",
        |f| f.second = cell("Shield Bash", Action::Second, How::Close),
        |p| p.facts.second.as_mut().expect("the move").used = true,
    ),
    (
        "weapon_skill",
        |f| f.weapon = cell("Illusion Slash", Action::Skill(2), How::Aimed),
        |p| p.facts.weapon.as_mut().expect("the skill").used = true,
    ),
    (
        "signature",
        |f| f.signature = cell("Whirlwind", Action::Skill(3), How::Alone),
        |p| p.facts.signature.as_mut().expect("the skill").used = true,
    ),
    // (What the zone tells of a blow is no fact of a frame: `Play::tag`.)
    ("weak", |_| {}, |_| {}),
    (
        "cleanse",
        |f| {
            f.harm = Some("Bleeding".to_string());
            f.shrine = true;
        },
        |p| {
            p.lessons.washed();
            p.facts.harm = None;
        },
    ),
    ("build", |f| f.opened = true, |p| p.facts.sheet = true),
    (
        "next_target",
        |f| {
            f.style = Style::Rpg;
            f.foes = 2;
            f.target = Some(7);
        },
        |p| p.facts.target = Some(8),
    ),
    (
        "reload",
        |f| {
            f.style = Style::Fps;
            f.reloading = true;
        },
        |_| {},
    ),
    ("stamina", |f| f.stamina = 0.2, |_| {}),
    ("mana", |f| f.mana = 0.45, |_| {}),
    ("harm", |f| f.harm = Some("Bleeding".to_string()), |_| {}),
    ("squad", |f| f.squad = 3, |_| {}),
    (
        "rack",
        |f| {
            f.struck = true;
            f.rack = Some(200.0);
        },
        |p| p.lessons.racked(),
    ),
    (
        "journey_map",
        |f| {
            f.map = true;
            f.opened = true;
        },
        |_| {},
    ),
];

#[test]
fn every_lesson_comes_once_at_its_moment_and_goes_when_it_is_done() {
    for l in LESSONS {
        assert!(
            TRIGGERS.iter().any(|t| t.0 == l.id),
            "{}: no trigger is tested",
            l.id
        );
    }
    for (id, moment, act) in TRIGGERS {
        let mut p = Play::grown(quiet(), id);
        // Before its moment, nothing. (Looking and walking are due from the first frame.)
        if !matches!(*id, "look" | "move") {
            p.run(2.0);
            assert_eq!(p.up(), None, "{id} before its moment");
        }
        let calm = p.facts.clone();
        moment(&mut p.facts);
        p.tag = (*id == "weak").then_some(false);
        p.run(2.0);
        assert_eq!(p.up().as_deref(), Some(*id));
        assert!(!p.had(id), "{id} is up and not had yet");
        // Done: it goes, and at once what it was about may come again without it.
        act(&mut p);
        p.run(if p.up().is_some() { 1.0 } else { 0.0 });
        let news = p.up().is_some();
        p.run(NEWS_SECS);
        assert_eq!(p.up(), None, "{id} was done (news: {news})");
        assert!(p.had(id), "{id} is had");
        let time = p.facts.time;
        p.facts = Facts {
            time,
            ..calm.clone()
        };
        p.run(2.0);
        let time = p.facts.time;
        p.facts = Facts {
            time,
            ..calm.clone()
        };
        moment(&mut p.facts);
        p.run(30.0);
        assert_eq!(p.said, [id.to_string()], "{id} came again");
        // Tomorrow, another client run: the marks are the settings'.
        let mut later = Play::grown(quiet(), id);
        later.taught = p.taught.clone();
        moment(&mut later.facts);
        later.tag = p.tag;
        later.facts.struck = true;
        later.run(30.0);
        assert!(later.said.is_empty(), "{id} for the same character");
        // Another character has had none of it.
        later.who = "Brann";
        moment(&mut later.facts);
        // (One that has struck nobody yet has not learned what follows a blow.)
        let follows = |l: &&Lesson| *id != "attack" || l.id != AFTER_A_BLOW;
        for l in LESSONS.iter().filter(|l| l.id != *id).filter(follows) {
            later.taught.learn("Brann", l.id);
        }
        later.run(2.0);
        assert_eq!(later.up().as_deref(), Some(*id), "{id} for a new character");
    }
}

#[test]
fn the_first_minute_is_one_lesson_after_another() {
    let mut p = Play::new(quiet());
    p.taught = Taught::default();
    p.facts.dummy = Some(("a training dummy".to_string(), 288.0));
    p.facts.goal = Some(288.0);
    p.facts.body = cell("Mighty Strike", Action::Skill(1), How::Close);
    p.run(2.0);
    assert_eq!(p.up().as_deref(), Some("look"));
    p.facts.view.0 += 45.0;
    p.run(3.0);
    assert_eq!(p.up().as_deref(), Some("move"));
    p.facts.at.x += 200.0;
    p.run(3.0);
    assert_eq!(p.up().as_deref(), Some("attack"));
    p.facts.struck = true;
    p.run(3.0);
    assert_eq!(p.up().as_deref(), Some("body_skill"));
    p.facts.body.as_mut().expect("the skill").used = true;
    p.facts.goal = Some(420.0);
    p.run(3.0);
    assert_eq!(p.up().as_deref(), Some("objective"));
    // Somebody comes who fights: that cannot wait.
    p.facts.foe = Some(60.0);
    p.run(0.2);
    assert_eq!(p.up().as_deref(), Some("guard"));
    p.lessons.blocked();
    p.run(1.0);
    p.facts.foe = None;
    // The other had not been up long enough to be read: it comes back.
    p.run(2.0);
    assert_eq!(p.up().as_deref(), Some("objective"));
    p.run(NEWS_SECS + 1.0);
    // Won: a banner first, then what it opened, then what being unbound is.
    p.facts.banner = true;
    p.facts.second = cell("Shield Bash", Action::Second, How::Close);
    p.facts.opened = true;
    p.facts.goal = Some(2200.0);
    p.run(4.0);
    assert_eq!(p.up(), None, "the banner is read first");
    p.facts.banner = false;
    p.run(CALM_SECS + 0.5);
    assert_eq!(p.up().as_deref(), Some("second"));
    p.facts.second.as_mut().expect("the move").used = true;
    p.run(3.0);
    assert_eq!(p.up().as_deref(), Some("build"));
    // (The window covers the lane; when it closes, that was learned.)
    (p.facts.sheet, p.facts.open) = (true, false);
    p.run(5.0);
    (p.facts.sheet, p.facts.open) = (false, true);
    p.run(3.0);
    assert_eq!(p.up(), None);
    assert!(p.had("build"));
    // A lesson is no event: nothing of all this is in the chat log.
    let said = p.notices.take_said();
    assert!(said.is_empty(), "{said:?}");
}

#[test]
fn who_does_the_thing_before_being_told_is_not_told() {
    let mut p = Play::new(quiet());
    // Turned and walked before the first lesson could be read.
    p.facts.dummy = Some(("a training dummy".to_string(), 200.0));
    p.frame();
    p.facts.view.0 += 60.0;
    p.facts.at.x += 150.0;
    p.facts.struck = true;
    p.run(4.0);
    assert_eq!(p.said, ["look"], "it was up for a frame, the others never");
    for id in ["look", "move", "attack"] {
        assert!(p.had(id), "{id}");
    }
}

#[test]
fn a_lesson_runs_out_after_twenty_seconds_of_somebody_there() {
    let mut p = Play::grown(quiet(), "look");
    // Nobody touches anything: it waits for whom it is for, a minute if it has to.
    p.there = false;
    p.run(60.0);
    assert_eq!(p.up().as_deref(), Some("look"));
    p.there = true;
    p.run(TEACH_SECS - IDLE_SECS - 1.0);
    assert_eq!(p.up().as_deref(), Some("look"));
    p.run(2.0);
    assert_eq!(p.up(), None);
    assert!(p.had("look"));
    p.run(30.0);
    assert_eq!(p.said, ["look"]);
}

#[test]
fn a_moment_that_passes_unread_comes_back_and_one_that_was_read_does_not() {
    for (secs, comes_back) in [(2.0, true), (READ_SECS + 1.0, false)] {
        let mut p = Play::grown(quiet(), "guard");
        p.facts.foe = Some(-50.0);
        p.run(secs);
        assert_eq!(p.up().as_deref(), Some("guard"));
        p.facts.foe = None;
        p.run(1.5);
        assert_eq!(p.up(), None, "he is gone");
        p.facts.foe = Some(-50.0);
        p.run(2.0);
        assert_eq!(p.up().is_some(), comes_back, "after {secs} s");
    }
}

/// The Yard's rings: the master is beaten, the next one stands 3.6 m short of seeing the
/// body, and nobody touches a key. The parry's lesson is over all the same, and what the
/// fight opened is told (2026-12-24: it stood there and hid that).
#[test]
fn the_guard_is_over_with_the_fight_though_another_who_fights_is_near() {
    let mut p = Play::grown(quiet(), "guard");
    p.taught.forget("Ana");
    for l in LESSONS
        .iter()
        .filter(|l| !["guard", "second"].contains(&l.id))
    {
        p.taught.learn("Ana", l.id);
    }
    p.facts.guard.as_mut().expect("it").parry = true;
    (p.facts.foe, p.facts.fighting) = (Some(-100.0), true);
    p.run(3.0);
    assert_eq!(p.up().as_deref(), Some("guard"));
    p.there = false;
    p.facts.foe = Some(116.0);
    p.run(3.0);
    assert_eq!(
        p.up().as_deref(),
        Some("guard"),
        "blows were traded just now"
    );
    p.facts.second = cell("Flame Burst", Action::Second, How::Alone);
    p.facts.fighting = false;
    p.run(CALM_SECS + QUIET_SECS + 1.0);
    assert_eq!(p.up().as_deref(), Some("second"));
}

#[test]
fn nothing_is_taught_behind_a_window_after_a_death_or_when_a_zone_is_left() {
    let mut p = Play::new(quiet());
    p.facts.open = false;
    p.run(30.0);
    assert!(p.said.is_empty() && !p.had("look"));
    p.facts.open = true;
    p.run(1.0);
    assert_eq!(p.up().as_deref(), Some("look"));
    // The zone is left: the lanes are cleared, and that is not twenty seconds.
    p.notices.clear();
    p.run(3.0);
    assert!(!p.had("look"));
    assert_eq!(p.up().as_deref(), Some("look"));
    p.facts.alive = false;
    p.run(2.0);
    assert_eq!(p.up(), None);
}

#[test]
fn a_new_character_of_an_old_name_is_taught_again() {
    let mut p = Play::grown(quiet(), "guard");
    p.taught.learn("Ana", "guard");
    let marks = p.taught.clone();
    // The same character, back another day: the journey says it has struck.
    p.run(5.0);
    assert!(p.said.is_empty());
    // A server that began again: the name's new owner has never landed a blow.
    let mut fresh = Play::new(quiet());
    fresh.taught = marks;
    fresh.facts.known = false;
    fresh.run(1.0);
    assert!(
        fresh.said.is_empty(),
        "nothing is judged before the journey"
    );
    fresh.facts.known = true;
    fresh.run(1.0);
    assert_eq!(fresh.up().as_deref(), Some("look"));
}

/// The sentence that is up.
fn up_says(p: &Play) -> String {
    let (up, _) = p.notices.shown(Lane::Teaching).next().expect("a lesson");
    match &up.payload {
        crate::notice::Payload::Teach(text) => text.clone(),
        other => panic!("{other:?}"),
    }
}

/// What a newcomer does (filmed 2026-12-24): walks to three metres from the dummy, where
/// the tracker says "Here", and strikes the air. The lesson says so, and does not leave him
/// alone with it after its twenty seconds.
#[test]
fn a_first_blow_that_met_only_the_air_is_told_what_was_wrong_until_one_lands() {
    let mut p = Play::grown(quiet(), "attack");
    p.taught.forget("Ana");
    for l in LESSONS
        .iter()
        .filter(|l| !["attack", AFTER_A_BLOW].contains(&l.id))
    {
        p.taught.learn("Ana", l.id);
    }
    p.facts.struck = false;
    p.facts.dummy = Some(("a training dummy".to_string(), 80.0));
    p.run(2.0);
    assert!(up_says(&p).starts_with("Walk up to a training dummy."));
    p.facts.striking = true;
    p.run(0.5);
    assert!(up_says(&p).starts_with("Walk up"), "it may still land");
    p.facts.striking = false;
    p.run(1.0);
    assert!(up_says(&p).starts_with("That missed. Go right up to a training dummy"));
    p.run(TEACH_SECS);
    assert_eq!(p.up(), None, "twenty seconds are twenty seconds");
    assert!(!p.had("attack"));
    p.run(AGAIN_SECS + 1.0);
    assert_eq!(p.up().as_deref(), Some("attack"), "and here it is again");
    p.facts.struck = true;
    p.run(1.0);
    assert!(p.had("attack") && p.up().is_none());
}

/// Between two blows of a fight, and in the frame before a banner, nothing flashes up.
#[test]
fn a_moment_of_calm_is_a_second_long() {
    let mut p = Play::grown(quiet(), "build");
    p.facts.fighting = true;
    p.facts.opened = true;
    for _ in 0..5 {
        p.facts.fighting = true;
        p.run(2.0);
        p.facts.fighting = false;
        p.run(0.5);
        p.facts.banner = true;
        p.run(0.5);
        p.facts.banner = false;
        p.run(0.5);
    }
    assert!(p.said.is_empty(), "{:?}", p.said);
    p.run(CALM_SECS);
    assert_eq!(p.up().as_deref(), Some("build"));
}

/// Two that cannot wait: the health is low while the parry is still being learned. The
/// bandage comes first, and the guard's lesson again after it.
#[test]
fn the_bandage_is_told_before_the_guard() {
    let mut p = Play::grown(quiet(), "guard");
    p.taught.forget("Ana");
    for l in LESSONS.iter().filter(|l| !["guard", "kit"].contains(&l.id)) {
        p.taught.learn("Ana", l.id);
    }
    p.facts.foe = Some(-50.0);
    p.facts.kit = cell("Bandage", Action::Item(1), How::Alone);
    p.run(2.0);
    assert_eq!(p.up().as_deref(), Some("guard"));
    (p.facts.health, p.facts.fighting) = (0.4, true);
    p.run(0.3);
    assert_eq!(p.up().as_deref(), Some("kit"));
    p.facts.kit.as_mut().expect("it").used = true;
    p.run(3.0);
    assert_eq!(p.said, ["guard", "kit", "guard"]);
}

/// The number's own word is explained once, by the word the first such blow had, while the
/// blows are new; the next blow's other word does not turn the sentence round.
#[test]
fn what_weak_and_resisted_mean_is_said_by_the_first_blow_that_had_it() {
    for (strong, says) in [(true, "hurts this enemy more"), (false, "takes less from")] {
        let mut p = Play::grown(quiet(), "weak");
        p.frame();
        p.lessons.tagged(strong);
        p.run(1.0);
        assert_eq!(p.up().as_deref(), Some("weak"));
        p.lessons.tagged(!strong);
        p.run(1.0);
        assert!(up_says(&p).contains(says), "{}", up_says(&p));
    }
    // Behind another lesson the blow grows old: it is said at the next one.
    let mut p = Play::grown(quiet(), "weak");
    p.frame();
    p.facts.open = false;
    p.lessons.tagged(true);
    p.run(TAG_SECS + 1.0);
    p.facts.open = true;
    p.run(2.0);
    assert_eq!(p.up(), None);
    p.lessons.tagged(true);
    p.run(0.2);
    assert_eq!(p.up().as_deref(), Some("weak"));
}

/// Where a shrine is near, that is what to do about it; the red plate is explained
/// elsewhere, and each is said once.
#[test]
fn a_shrine_in_the_room_is_named_and_none_is_not() {
    let mut p = Play::grown(quiet(), "harm");
    p.taught.forget("Ana");
    for l in LESSONS
        .iter()
        .filter(|l| !["harm", "cleanse"].contains(&l.id))
    {
        p.taught.learn("Ana", l.id);
    }
    p.facts.harm = Some("Bleeding".to_string());
    p.run(NEWS_SECS + 2.0);
    p.facts.shrine = true;
    p.run(NEWS_SECS + 2.0);
    assert_eq!(p.said, ["harm", "cleanse"]);
}

#[test]
fn a_guard_that_parries_a_guard_that_holds_and_none_are_three_lessons() {
    let say = |guard: Option<Guard>, platform| {
        let mut f = quiet();
        (f.guard, f.platform, f.foe) = (guard, platform, Some(20.0));
        let l = LESSONS.iter().find(|l| l.id == "guard").expect("it");
        crate::words::caps(&l.sentence(&f, &Did::default()), f.style, f.platform)
    };
    let guard = |name: &str, parry| {
        Some(Guard {
            name: name.to_string(),
            parry,
            up: false,
        })
    };
    let native = Platform::Native;
    assert!(say(guard("Shield Wall", false), native).starts_with("Hold X to block"));
    assert!(say(guard("Parry", true), native).starts_with("Tap X just before the blow lands"));
    assert!(say(None, native).starts_with("You have no guard."));
    assert!(say(guard("Parry", true), Platform::Touch).starts_with("Tap Parry just before"));
    // A parry is learned by a parry, not by the key: pressed too early it is still up.
    let mut p = Play::grown(quiet(), "guard");
    p.facts.guard = guard("Parry", true);
    p.facts.foe = Some(20.0);
    p.run(2.0);
    p.facts.guard.as_mut().expect("it").up = true;
    p.run(3.0);
    assert_eq!(p.up().as_deref(), Some("guard"));
    p.lessons.parried();
    p.run(0.2);
    assert!(p.had("guard"));
}

/// What a lesson may be asked to say: every way to strike and to guard, every ability of
/// the content in every cell, a target or none.
fn occasions() -> Vec<Facts> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
    let pack = gm_content::load_dir(std::path::Path::new(dir), gm_core::tick::TickRate::COMBAT)
        .expect("the content");
    let guard = |parry| {
        Some(Guard {
            name: "Shield Wall".to_string(),
            parry,
            up: false,
        })
    };
    let base = Facts {
        dummy: Some(("a training dummy".to_string(), 200.0)),
        kit: cell("Bandage", Action::Item(1), How::Alone),
        harm: Some("Bleeding".to_string()),
        ..quiet()
    };
    let mut out = Vec::new();
    for (i, def) in pack.abilities.iter().enumerate() {
        let name = crate::words::ability_name(&def.key, &def.ability.name);
        let how = How::of(&def.ability);
        out.push(Facts {
            target: (i % 2 == 0).then_some(7),
            attack: [Attack::Close, Attack::Shot, Attack::Scoped][i % 3],
            guard: [None, guard(false), guard(true)][i / 3 % 3].clone(),
            held: i % 2 == 0,
            body: cell(&name, Action::Skill(1), how),
            second: cell(&name, Action::Second, how),
            weapon: cell(&name, Action::Skill(2), how),
            signature: cell(&name, Action::Skill(3), how),
            ..base.clone()
        });
    }
    out
}

/// Every lesson's sentence on an occasion, for those hands, its key caps left in.
fn asked(facts: &Facts, style: Style, platform: Platform) -> Vec<(&'static str, String)> {
    let mut f = Facts {
        style,
        platform,
        ..facts.clone()
    };
    // The gun style has its second move on a weapon's key, and no guard (`cells.rs`).
    if let (Style::Fps, Some(second)) = (style, f.second.as_mut()) {
        second.action = Action::Weapon(2);
        f.guard = None;
    }
    let did = Did {
        tag: facts.target.map(|_| (false, 0.0)),
        struck: facts.target.map(|_| 2.0),
        ..Did::default()
    };
    // What a keyboard in the Classic style alone is taught.
    let tab = style == Style::Rpg && platform != Platform::Touch;
    LESSONS
        .iter()
        .filter(|l| tab || l.id != "next_target")
        .map(|l| (l.id, l.sentence(&f, &did)))
        .collect()
}

#[test]
fn a_lesson_is_short_whole_and_names_no_key_to_a_finger() {
    for facts in occasions() {
        for style in STYLES {
            for platform in HANDS {
                for (id, raw) in asked(&facts, style, platform) {
                    let said = crate::words::caps(&raw, style, platform);
                    let at = format!("{id} in {style:?} on {platform:?}: {said:?}");
                    assert!(!said.contains(['{', '}']), "{at}");
                    assert!(said.chars().count() <= 80, "{at}: {}", said.chars().count());
                    assert!(!said.contains("  "), "{at}");
                    // (A stop or a comma after a cap would stand alone on the strip.)
                    let alone = raw.contains("}.") || raw.contains("},");
                    assert!(!alone, "{at}: a sign alone after a key");
                    if platform == Platform::Touch {
                        assert!(!raw.contains("{k."), "{at}: a finger has no key");
                    }
                }
            }
        }
    }
}

/// A map may be another tomorrow: no lesson's row names a place of one, nor a direction.
#[test]
fn no_lesson_names_a_place_or_a_direction_of_a_map() {
    let table = include_str!("../../../../assets/words/en.toml");
    let mut section = "";
    let (mut places, mut rows) = (Vec::new(), Vec::new());
    for line in table.lines() {
        if let Some(head) = line.strip_prefix('[') {
            section = head;
        } else if let Some((key, value)) = line.split_once(" = ") {
            if section.starts_with("place.") && key == "name" {
                places.push(value.trim_matches('"'));
            } else if section.starts_with("teach.") {
                rows.push(value);
            }
        }
    }
    assert!(places.len() > 5 && rows.len() > 30, "{places:?} {rows:?}");
    for row in rows {
        for word in places
            .iter()
            .copied()
            .chain(["north", "south", "east", "west"])
        {
            let there = row
                .split(|c: char| !c.is_alphanumeric())
                .any(|part| part == word);
            assert!(!there, "{row:?} says {word}");
        }
    }
}

/// The strip at every size with the longest sentences: inside the frame, on its paper,
/// legible; in a low frame the chat's plate is folded away, and the prompt stands clear.
#[test]
fn the_strip_fits_every_frame() {
    use crate::notice::Prompt;
    let occasions = occasions();
    for (size, touch) in SIZES
        .map(|s| (s, false))
        .into_iter()
        .chain([((2560.0, 1440.0), false), ((1560.0, 720.0), true)])
    {
        let platform = if touch {
            Platform::Touch
        } else {
            Platform::Native
        };
        let s = scale_for(size, PANEL_HIGH, 0);
        for style in STYLES {
            let mut longest: Vec<String> = occasions
                .iter()
                .flat_map(|f| asked(f, style, platform))
                .map(|(_, text)| text)
                .collect();
            longest.sort_by_key(|text| std::cmp::Reverse(text.len()));
            longest.dedup();
            for text in longest.iter().take(6) {
                let mut n = Notices::default();
                n.teach(Some(("long", text.clone())));
                n.prompt(Some(Prompt {
                    action: Action::Use,
                    name: String::new(),
                    does: w(W::UseSignpost).to_string(),
                }));
                let mut canvas = Recorder::with_bundle(size.0, size.1);
                let mut frame = open(0.0);
                (frame.keys, frame.platform) = (style, platform);
                let (state, _) = lanes_on(&mut canvas, &mut n, &frame, touch);
                tidy_in(&canvas, &state, PANEL_HIGH, true);
                assert_contrast(&canvas, "a lesson", 4.5, &[]);
                let rect = |id: &str| state.find_id(id).expect("drawn").rect;
                let strip: Rect = rect("notice.teach");
                assert!(
                    strip.x >= 0.0 && strip.x + strip.w <= size.0,
                    "{size:?}: {strip:?} {text:?}"
                );
                // (Under 640 by 360 dots no frame holds the lanes apart.)
                if size.0 >= 640.0 * s && size.1 >= 360.0 * s {
                    let prompt = rect("notice.prompt");
                    assert!(
                        prompt.y + prompt.h <= strip.y || prompt.y >= strip.y + strip.h,
                        "{size:?}: {prompt:?} on {strip:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn the_chat_gives_way_in_a_low_frame_but_not_to_somebody_who_speaks() {
    let mut chat = crate::menu::Chat::default();
    chat.told("You arrive at the Town.".to_string());
    assert!(chat.folds(), "the game's own line can wait");
    assert!(HudLayout::of((1280.0, 720.0), 2.0, false).low);
    assert!(HudLayout::of((1560.0, 720.0), 2.0, true).low);
    assert!(!HudLayout::of((1920.0, 1080.0), 2.0, false).low);
    chat.heard(Some("Vesna".to_string()), "This way.".to_string(), &[]);
    assert!(!chat.folds(), "a person is not talked over");
    chat.clear();
    chat.open = true;
    assert!(!chat.folds(), "nor is a line being written");
    // And the lesson leaves no line in the log.
    let mut n = Notices::default();
    n.teach(Some(("guard", w(W::TeachGuardText).to_string())));
    let mut canvas = Recorder::with_bundle(1280.0, 720.0);
    let mut log = crate::menu::Chat::default();
    lanes_and_chat(&mut canvas, &mut n, &open(0.0), false, Some(&mut log));
    assert!(n.take_said().is_empty());
}
