//! The lessons: what makes each due, what ends it, and what it says to whose hands. No
//! place of a map is in here, as none is in the lessons.

use super::*;
use crate::notice::tests::{lanes_and_chat, lanes_on, open};
use crate::notice::{HudLayout, Lane, TEACH_SECS};
use crate::ui::tests::{Recorder, SIZES, assert_contrast, tidy_in};
use crate::ui::{PANEL_HIGH, Rect, scale_for};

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
        at: Vec3::ZERO,
        touched: false,
        dash: false,
        known: true,
        struck: false,
        fought: false,
        used_to: 0,
        attack: Attack::Close,
        striking: false,
        dummy: None,
        enemy: None,
        foe: None,
        foes: 0,
        swing: false,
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
        friend: false,
        wounded: None,
        harm: None,
        shrine: false,
        goal: None,
        way: false,
        opened: false,
        unbound: true,
        sheet: false,
        altar: false,
        map: false,
        rack: None,
        journey: false,
    }
}

/// An enemy of any kind, so many units off.
fn enemy(far: f32) -> Option<(String, f32)> {
    Some(("a cutthroat".to_string(), far))
}

/// Somebody plays: the lessons and the lanes, a tenth of a second a frame.
struct Play {
    facts: Facts,
    who: &'static str,
    lessons: Lessons,
    taught: Taught,
    notices: Notices,
    /// A key is down each frame: somebody is there.
    there: bool,
    /// The own blows say "Weak!" (`Some(true)`) or "Resisted".
    tag: Option<bool>,
    /// The own blows wound Mender.
    own: bool,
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
            own: false,
            said: Vec::new(),
        }
    }

    /// The first minute's lessons were had: what is asked about is another.
    fn grown(facts: Facts, but: &str) -> Play {
        Play::knows(facts, &[but])
    }

    /// Every lesson was had but these, in the style that is played.
    fn knows(facts: Facts, but: &[&str]) -> Play {
        let mut play = Play::new(facts);
        play.learns(but);
        play.facts.struck = true;
        play.here(play.who);
        play
    }

    /// `who` has been playing here for a while: what its journey proves was looked at when
    /// it came in, and there was nothing.
    fn here(&mut self, who: &'static str) {
        self.who = who;
        self.lessons = Lessons {
            who: who.to_string(),
            judged: true,
            ..Lessons::default()
        };
    }

    fn learns(&mut self, but: &[&str]) {
        let style = self.facts.style;
        for l in LESSONS.iter().filter(|l| !but.contains(&l.id)) {
            self.taught.learn(self.who, &l.mark(style));
        }
    }

    fn frame(&mut self) {
        self.facts.time += FRAME;
        self.facts.touched = self.there;
        let was = self.up();
        if let Some(strong) = self.tag {
            self.lessons.tagged(strong);
        }
        if self.own {
            self.lessons.struck_own("Mender".to_string());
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
        let l = LESSONS.iter().find(|l| l.id == id).expect("a lesson");
        self.taught.had(self.who, &l.mark(self.facts.style))
    }
}

/// A lesson's trigger: the facts that make it due, and what the player then does.
type Trigger = (&'static str, fn(&mut Facts), fn(&mut Play));

/// Every lesson with its moment and the act that ends it (nothing, for one that only has to
/// be read and ends itself).
const TRIGGERS: &[Trigger] = &[
    ("look", |_| {}, |p| p.lessons.turned(10.0)),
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
        |f| {
            f.body = cell("Mighty Strike", Action::Skill(1), How::Close);
            f.enemy = enemy(100.0);
        },
        |p| use_it(&mut p.facts.body),
    ),
    (
        "objective",
        |f| f.goal = Some(600.0),
        |p| walk_to_the_goal(p, 300.0),
    ),
    (
        "guard",
        |f| (f.swing, f.fighting) = (true, true),
        |p| p.lessons.blocked(),
    ),
    (
        "kit",
        |f| {
            f.kit = cell("Bandage", Action::Item(1), How::Alone);
            f.health = 0.5;
            f.fighting = true;
        },
        |p| use_it(&mut p.facts.kit),
    ),
    ("rest", |f| f.health = 0.6, |p| p.facts.seated = true),
    (
        "second",
        |f| {
            f.second = cell("Shield Bash", Action::Second, How::Close);
            f.enemy = enemy(100.0);
        },
        |p| use_it(&mut p.facts.second),
    ),
    (
        "weapon_skill",
        |f| {
            f.weapon = cell("Illusion Slash", Action::Skill(2), How::Aimed);
            f.enemy = enemy(700.0);
        },
        |p| use_it(&mut p.facts.weapon),
    ),
    (
        "signature",
        |f| {
            f.signature = cell("Whirlwind", Action::Skill(3), How::Alone);
            f.enemy = enemy(100.0);
        },
        |p| use_it(&mut p.facts.signature),
    ),
    // (What the zone tells of a blow is no fact of a frame: `Play::tag`.)
    ("weak", |_| {}, |_| {}),
    ("own_side", |_| {}, |_| {}),
    ("own_side_again", |_| {}, |_| {}),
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
    ("altar", |f| f.altar = true, |p| p.lessons.asked()),
    (
        "next_target",
        |f| {
            f.style = Style::Rpg;
            f.foes = 2;
            f.target = Some(7);
        },
        |p| p.lessons.chose(),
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
    ("mana", |f| f.mana = 0.45, |p| p.facts.seated = true),
    ("harm", |f| f.harm = Some("Bleeding".to_string()), |_| {}),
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
        |p| p.facts.journey = true,
    ),
];

fn use_it(cell: &mut Option<Cell>) {
    if let Some(cell) = cell {
        cell.used = true;
    }
}

/// He walks until the goal is `far` off, as fast as a body runs.
fn walk_to_the_goal(p: &mut Play, far: f32) {
    while p.facts.goal.is_some_and(|now| now > far) {
        p.facts.goal = p.facts.goal.map(|now| now - 20.0);
        p.facts.at.x += 20.0;
        p.frame();
    }
}

/// The lessons that ask for nothing but to be read: they have no act.
const READ: [&str; 6] = [
    "weak",
    "reload",
    "harm",
    "stamina",
    "own_side",
    "own_side_again",
];

/// **What is done is done** (A-14, A-18): the act that ends a lesson strikes it off whenever
/// it is done, before the lesson's moment, behind an open window, while another stands; and
/// no other act does.
#[test]
fn an_act_done_early_strikes_its_lesson_off_and_no_other_does() {
    for (id, moment, act) in TRIGGERS.iter().filter(|t| !READ.contains(&t.0)) {
        for behind_a_window in [false, true] {
            let mut p = Play::grown(quiet(), id);
            moment(&mut p.facts);
            let full = p.facts.clone();
            // The act with its moment not here: nobody near, nothing opened, no fight.
            p.facts = Facts {
                style: full.style,
                struck: full.struck,
                body: full.body.clone(),
                second: full.second.clone(),
                weapon: full.weapon.clone(),
                signature: full.signature.clone(),
                kit: full.kit.clone(),
                goal: full.goal,
                ..quiet()
            };
            p.facts.open = false;
            p.learns(&[id]);
            p.run(0.5);
            assert_eq!(p.up(), None, "{id}");
            act(&mut p);
            p.run(0.3);
            assert!(p.had(id), "{id}: done, and still to be learned");
            // Its moment comes: it is not said.
            let time = p.facts.time;
            p.facts = Facts {
                time,
                open: !behind_a_window,
                ..full
            };
            p.run(4.0);
            p.facts.open = true;
            p.run(4.0);
            assert_eq!(
                p.said,
                Vec::<String>::new(),
                "{id} is said after it was done"
            );
        }
    }
    // Every act but its own leaves a lesson where it stands. (Sitting is what two teach.)
    for (id, moment, _) in TRIGGERS.iter().filter(|t| !READ.contains(&t.0)) {
        for (other, _, act) in TRIGGERS.iter().filter(|t| t.0 != *id) {
            if matches!((*id, *other), ("rest", "mana") | ("mana", "rest")) {
                continue;
            }
            let mut p = Play::grown(quiet(), id);
            moment(&mut p.facts);
            p.learns(&[id]);
            p.run(GOAL_SECS + 1.5);
            assert_eq!(p.up().as_deref(), Some(*id));
            act(&mut p);
            p.run(0.3);
            assert!(!p.had(id), "{id} was ended by what ends {other}");
        }
    }
}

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
        p.facts.struck = *id != "attack";
        // Before its moment, nothing. (Looking and walking are due from the first frame.)
        if !matches!(*id, "look" | "move") {
            p.run(2.0);
            assert_eq!(p.up(), None, "{id} before its moment");
        }
        let calm = p.facts.clone();
        moment(&mut p.facts);
        p.learns(&[id]);
        p.tag = (*id == "weak").then_some(false);
        p.own = id.starts_with("own_side");
        // (A goal has to stand before it is one he has not seen.)
        p.run(if *id == "objective" {
            GOAL_SECS + 1.0
        } else {
            2.0
        });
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
        (later.tag, later.own) = (p.tag, p.own);
        later.facts.struck = true;
        later.run(30.0);
        assert!(later.said.is_empty(), "{id} for the same character");
        // Another character has had none of it.
        later.here("Brann");
        moment(&mut later.facts);
        later.learns(&[id]);
        later.run(GOAL_SECS + 1.0);
        assert_eq!(later.up().as_deref(), Some(*id), "{id} for a new character");
    }
}

#[test]
fn the_first_minute_is_one_lesson_after_another() {
    let mut p = Play::new(quiet());
    p.taught = Taught::default();
    p.facts.dummy = Some(("a training dummy".to_string(), 288.0));
    p.facts.enemy = p.facts.dummy.clone();
    p.facts.goal = Some(288.0);
    p.facts.body = cell("Mighty Strike", Action::Skill(1), How::Close);
    p.run(2.0);
    assert_eq!(p.up().as_deref(), Some("look"));
    p.lessons.turned(45.0);
    p.run(3.0);
    assert_eq!(p.up().as_deref(), Some("move"));
    p.facts.at.x += 200.0;
    p.run(3.0);
    assert_eq!(p.up().as_deref(), Some("attack"));
    p.facts.struck = true;
    // The first blow has its banner; the skill is told of after it.
    p.facts.banner = true;
    p.run(3.0);
    assert_eq!(p.up(), None);
    p.facts.banner = false;
    p.run(2.0);
    assert_eq!(p.up().as_deref(), Some("body_skill"));
    use_it(&mut p.facts.body);
    p.facts.goal = Some(420.0);
    p.run(GOAL_SECS + 2.0);
    assert_eq!(p.up().as_deref(), Some("objective"));
    // Somebody swings at him: that cannot wait.
    (p.facts.foe, p.facts.swing, p.facts.fighting) = (Some(-60.0), true, true);
    p.run(0.2);
    assert_eq!(p.up().as_deref(), Some("guard"));
    p.lessons.blocked();
    p.run(1.0);
    (p.facts.foe, p.facts.swing, p.facts.fighting) = (None, false, false);
    // The other stepped back for the fight, and is there again after it.
    p.run(3.0);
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
    use_it(&mut p.facts.second);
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
    p.lessons.turned(60.0);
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
    p.frame();
    // From his first touch on the clock runs, though he only reads.
    p.there = false;
    p.run(TEACH_SECS - 1.0);
    assert_eq!(p.up().as_deref(), Some("look"));
    p.run(2.0);
    assert_eq!(p.up(), None);
    assert!(p.had("look"));
    p.run(30.0);
    assert_eq!(p.said, ["look"]);
    // Gone for more than a minute: what comes up then waits for him.
    let mut p = Play::grown(quiet(), "build");
    p.frame();
    p.there = false;
    p.run(IDLE_SECS + 1.0);
    p.facts.opened = true;
    p.run(60.0);
    assert_eq!(p.up().as_deref(), Some("build"));
}

#[test]
fn a_moment_that_passes_unread_comes_back_and_one_that_was_read_does_not() {
    let near = |p: &mut Play, far| p.facts.enemy = enemy(far);
    for (secs, comes_back) in [(2.0, true), (READ_SECS + 1.0, false)] {
        let mut p = Play::grown(quiet(), "second");
        p.facts.second = cell("Shield Bash", Action::Second, How::Close);
        near(&mut p, 100.0);
        p.run(1.0 + secs);
        assert_eq!(p.up().as_deref(), Some("second"));
        near(&mut p, 2000.0);
        p.run(1.5);
        assert_eq!(p.up(), None, "he is gone");
        near(&mut p, 100.0);
        p.run(2.0);
        assert_eq!(p.up().is_some(), comes_back, "after {secs} s");
    }
}

/// B-3: over the bar stood what a build is, and a man with a mace was hitting the player.
#[test]
fn nothing_that_is_not_about_the_fight_is_said_in_one() {
    let peace = LESSONS.iter().filter(|l| l.kind == Kind::Peace);
    let peace: Vec<&str> = peace.map(|l| l.id).collect();
    for told in ["rest", "mana", "rack", "objective", "build", "journey_map"] {
        assert!(peace.contains(&told), "{told}");
    }
    for id in peace {
        let mut p = Play::grown(quiet(), id);
        let moment = TRIGGERS.iter().find(|t| t.0 == id).expect("tested").1;
        moment(&mut p.facts);
        // A fight is on, whoever is struck in it.
        p.facts.fighting = true;
        p.run(20.0);
        assert_eq!(p.up(), None, "{id} in a fight");
        p.facts.fighting = false;
        p.run(CALM_SECS * 0.5);
        assert_eq!(p.up(), None, "{id} between two blows");
        p.run(GOAL_SECS + 1.0);
        assert_eq!(p.up().as_deref(), Some(id), "{id} in peace");
        // Read for longer than it takes, and a fight begins: it steps back at once, and is
        // there again after it.
        p.run(READ_SECS + 1.0);
        p.facts.fighting = true;
        p.run(0.2);
        assert_eq!(p.up(), None, "{id} steps back");
        assert!(!p.had(id));
        p.run(10.0);
        p.facts.fighting = false;
        p.run(3.0);
        assert_eq!(p.up().as_deref(), Some(id), "{id} is there again");
    }
}

/// The build's sentence is one to stop for: it comes to one who stands.
#[test]
fn the_build_is_told_to_one_who_stands() {
    let mut p = Play::grown(quiet(), "build");
    p.facts.opened = true;
    for _ in 0..60 {
        p.facts.at.x += 20.0;
        p.frame();
    }
    assert_eq!(p.up(), None, "he runs");
    p.run(STAND_SECS + 0.3);
    assert_eq!(p.up().as_deref(), Some("build"));
    for _ in 0..20 {
        p.facts.at.x += 20.0;
        p.frame();
    }
    assert_eq!(p.up().as_deref(), Some("build"), "he may go on");
}

/// A-14: the marker is told of to one who does not go toward it, and to nobody else.
#[test]
fn the_marker_is_told_of_when_he_has_not_gone_toward_it() {
    let mut p = Play::grown(quiet(), "objective");
    p.facts.goal = Some(1300.0);
    p.run(1.0);
    walk_to_the_goal(&mut p, 1100.0);
    assert!(p.had("objective"), "he follows it");
    p.run(20.0);
    assert!(p.said.is_empty(), "{:?}", p.said);
    // One who walks about, a little nearer and a little further, does not.
    let mut p = Play::grown(quiet(), "objective");
    for i in 0..80 {
        p.facts.goal = Some(1300.0 + if i % 10 < 5 { 60.0 } else { 0.0 });
        p.frame();
    }
    assert_eq!(p.up().as_deref(), Some("objective"));
    // Another goal, nearer than the last: that is no step of his.
    let mut p = Play::grown(quiet(), "objective");
    p.facts.goal = Some(1300.0);
    p.run(1.0);
    p.facts.goal = Some(500.0);
    p.run(1.0);
    assert!(!p.had("objective"));
    // Its way was asked for on the journey's map.
    let mut p = Play::grown(quiet(), "objective");
    (p.facts.goal, p.facts.way) = (None, true);
    p.frame();
    assert!(p.had("objective"));
}

/// The one whose moment passes soonest is said: the number's word before the skill, a skill
/// with somebody to use it on before what waits for peace, and no skill with nobody there.
#[test]
fn what_passes_first_is_said_first() {
    let mut p = Play::knows(quiet(), &["weak", "second", "build", "journey_map"]);
    p.facts.second = cell("Shield Bash", Action::Second, How::Close);
    p.facts.opened = true;
    p.facts.map = true;
    p.facts.enemy = enemy(700.0);
    p.run(3.0);
    assert_eq!(p.up().as_deref(), Some("build"), "he is too far for a bash");
    p.facts.enemy = enemy(150.0);
    p.facts.fighting = true;
    p.lessons.tagged(true);
    p.run(1.5);
    assert_eq!(p.up().as_deref(), Some("weak"));
    p.run(NEWS_SECS + 1.5);
    assert_eq!(p.up().as_deref(), Some("second"));
    use_it(&mut p.facts.second);
    p.facts.fighting = false;
    p.run(4.0);
    assert_eq!(p.up().as_deref(), Some("build"));
    // Its window is opened while it stands; the journey's map was looked at long before.
    p.facts.journey = true;
    p.frame();
    p.facts.journey = false;
    p.facts.sheet = true;
    p.run(1.0);
    p.facts.sheet = false;
    p.run(10.0);
    assert_eq!(p.said, ["build", "weak", "second", "build"]);
}

/// A-17: other keys under the same fingers. The four of the hands are said again, each until
/// it is done in that style, once a style.
#[test]
fn another_control_style_is_taught_from_its_first_step() {
    let hands: Vec<&str> = LESSONS.iter().filter(|l| l.hands).map(|l| l.id).collect();
    assert_eq!(hands, ["guard", "look", "move", "attack"]);
    let mut p = Play::knows(quiet(), &[]);
    p.facts.dummy = Some(("a training dummy".to_string(), 200.0));
    p.facts.enemy = p.facts.dummy.clone();
    // Everything was done in the first style, today as well.
    p.lessons.turned(90.0);
    p.facts.at.x += 300.0;
    p.lessons.landed();
    p.run(5.0);
    assert!(p.said.is_empty(), "{:?}", p.said);
    p.facts.style = Style::Rpg;
    p.run(QUIET_SECS + 0.5);
    assert_eq!(p.up().as_deref(), Some("look"));
    assert!(up_says(&p).contains("{k.zoom}"), "in its own words");
    p.lessons.looked();
    p.run(3.0);
    assert_eq!(p.up().as_deref(), Some("move"));
    p.facts.at.x += 100.0;
    p.run(3.0);
    assert_eq!(p.up().as_deref(), Some("attack"));
    assert!(
        !p.had("attack"),
        "a blow of the other style is not one of this"
    );
    p.lessons.landed();
    p.run(3.0);
    (p.facts.swing, p.facts.fighting) = (true, true);
    p.run(1.0);
    assert_eq!(p.up().as_deref(), Some("guard"));
    // Back: nothing of the style left behind stands in this one, and nothing is said twice.
    p.facts.style = Style::Action;
    p.run(1.0);
    assert_eq!(p.up(), None);
    p.facts.style = Style::Rpg;
    p.run(1.0);
    p.lessons.blocked();
    p.run(1.0);
    (p.facts.swing, p.facts.fighting) = (false, false);
    p.run(30.0);
    assert_eq!(p.said, ["look", "move", "attack", "guard", "guard"]);
}

/// C-42: another machine, the same character. What his stages prove is not taught again, in
/// the style he plays; what they do not prove is, once.
#[test]
fn what_the_stages_prove_is_not_taught_on_another_machine() {
    let mut p = Play::new(quiet());
    p.facts.known = false;
    p.facts.dummy = Some(("a training dummy".to_string(), 200.0));
    p.facts.enemy = p.facts.dummy.clone();
    p.facts.body = cell("Mighty Strike", Action::Skill(1), How::Close);
    p.facts.second = cell("Shield Bash", Action::Second, How::Close);
    p.facts.goal = Some(1300.0);
    // The zone's word comes with the first frames.
    p.frame();
    (p.facts.known, p.facts.struck, p.facts.fought) = (true, true, true);
    p.run(3.0);
    for id in ["look", "move", "attack", "guard", "body_skill", "objective"] {
        assert!(p.had(id), "{id}");
    }
    assert_eq!(
        p.up().as_deref(),
        Some("second"),
        "he may never have used it"
    );
    use_it(&mut p.facts.second);
    p.run(1.5);
    // He takes another style here: that one is new to him, on this machine and tomorrow.
    p.facts.style = Style::Rpg;
    p.run(QUIET_SECS + 0.5);
    assert_eq!(p.up().as_deref(), Some("look"));
    let mut tomorrow = Play::new(p.facts.clone());
    tomorrow.taught = p.taught.clone();
    tomorrow.run(1.0);
    assert_eq!(tomorrow.up().as_deref(), Some("look"));
    // One whose next stage was passed with the cell on the bar has used it.
    let mut p = Play::new(quiet());
    (p.facts.struck, p.facts.fought, p.facts.used_to) = (true, true, opens::SECOND);
    p.frame();
    assert!(p.had("second") && !p.had("weapon_skill"));
    // The first blow alone proves the first three.
    let mut p = Play::new(quiet());
    p.facts.struck = true;
    p.frame();
    assert!(p.had("look") && p.had("move") && !p.had("guard"));
}

/// C-37: back in the Yard, alone at a wall, the first word was of a blow to step out of.
#[test]
fn a_blow_is_spoken_of_while_somebody_strikes() {
    let mut p = Play::grown(quiet(), "guard");
    // The master stands near enough to see him, and strikes nobody.
    (p.facts.foe, p.facts.foes) = (Some(-60.0), 1);
    p.run(30.0);
    assert!(p.said.is_empty(), "{:?}", p.said);
    (p.facts.swing, p.facts.fighting) = (true, true);
    p.run(0.2);
    assert_eq!(p.up().as_deref(), Some("guard"));
    (p.facts.swing, p.facts.fighting) = (false, false);
    p.run(0.2);
    assert_eq!(p.up(), None);
}

/// C-12, A-25: any turn a hand makes on purpose, and in the Classic style the wheel and the
/// drag whatever the camera could do with them.
#[test]
fn a_small_turn_is_a_look() {
    let mut p = Play::grown(quiet(), "look");
    p.run(1.0);
    p.lessons.turned(17.0);
    p.run(1.0);
    assert!(p.had("look"));
    let mut p = Play::grown(quiet(), "look");
    p.facts.style = Style::Rpg;
    p.run(1.0);
    p.lessons.dragged(4.0);
    p.run(1.0);
    assert!(!p.had("look"), "a click that slipped");
    p.lessons.dragged(30.0);
    p.run(1.0);
    assert!(p.had("look"));
    // The wheel is the first thing he touches at all.
    let mut p = Play::grown(quiet(), "look");
    p.facts.style = Style::Rpg;
    p.there = false;
    p.run(4.0);
    assert_eq!(p.up().as_deref(), Some("look"));
    p.lessons.looked();
    p.run(0.2);
    assert!(p.had("look") && p.up().is_none());
}

/// C-15: hurt, in peace: sit, or take a bandage, with their keys.
#[test]
fn who_is_hurt_is_told_to_sit_or_to_use_a_bandage() {
    let mut p = Play::grown(quiet(), "rest");
    p.facts.health = 82.0 / 114.0;
    p.facts.foes = 1;
    p.run(3.0);
    assert_eq!(p.up(), None, "one stands there who would strike him");
    p.facts.foes = 0;
    p.run(1.0);
    assert_eq!(p.up().as_deref(), Some("rest"));
    assert!(up_says(&p).starts_with("You are hurt. {k.sit} to sit: "));
    p.facts.kit = cell("Bandage", Action::Item(1), How::Alone);
    p.run(1.0);
    let says = crate::words::caps(&up_says(&p), Style::Action, Platform::Native);
    assert_eq!(
        says,
        "You are hurt. Z to sit until it heals, or F for a Bandage."
    );
    use_it(&mut p.facts.kit);
    p.run(0.5);
    assert!(p.had("rest"));
}

/// B-48: three of three bolts went into his healer, and nothing said so. The first blow on
/// one of the own side is told of by name; and once more to who does it thrice in one fight.
#[test]
fn a_blow_on_ones_own_is_told_by_name() {
    let mut p = Play::knows(quiet(), &["own_side", "own_side_again"]);
    p.facts.fighting = true;
    p.run(1.5);
    p.lessons.struck_own("Mender".to_string());
    p.run(1.0);
    assert_eq!(
        up_says(&p),
        "That was Mender. Your blows wound your own side."
    );
    p.lessons.struck_own("Ironclad".to_string());
    p.run(1.0);
    assert!(up_says(&p).contains("Mender"), "the one it is about");
    p.run(NEWS_SECS + 2.0);
    // Twice in this fight: enough was said.
    assert_eq!(p.said, ["own_side"]);
    p.facts.fighting = false;
    p.run(TAG_SECS + 2.0);
    // Another fight: one slip, and another, say nothing; the third does.
    p.facts.fighting = true;
    for blow in 1..=3 {
        p.lessons.struck_own("Ironclad".to_string());
        p.run(2.0);
        assert_eq!(p.up().is_some(), blow == 3, "blow {blow}");
    }
    assert!(up_says(&p).contains("Ironclad"));
    p.run(NEWS_SECS + 2.0);
    for _ in 0..9 {
        p.lessons.struck_own("Ironclad".to_string());
        p.run(1.0);
    }
    assert_eq!(p.said, ["own_side", "own_side_again"]);
}

/// B-42: a heal pressed seven times waited for a click, and nothing said so. What mends is
/// taught when somebody can be mended, and how it is aimed in the style that is played.
#[test]
fn a_heal_says_whom_it_goes_to_and_how() {
    let mut p = Play::grown(quiet(), "second");
    p.facts.second = cell("Mend", Action::Second, How::Friend);
    p.facts.enemy = enemy(100.0);
    p.run(3.0);
    assert_eq!(p.up(), None, "nobody is wounded");
    p.facts.wounded = Some(300.0);
    p.run(1.0);
    let said = |p: &mut Play, style, platform, target: Option<bool>| {
        (p.facts.style, p.facts.platform) = (style, platform);
        p.learns(&["second"]);
        p.facts.target = target.map(|_| 7);
        p.facts.friend = target == Some(true);
        p.run(2.0);
        crate::words::caps(&up_says(p), style, platform)
    };
    use Platform::{Native, Touch};
    for (style, platform, target, says) in [
        (
            Style::Action,
            Native,
            None,
            "Aim it at a friend, or it heals you.",
        ),
        (
            Style::Rpg,
            Native,
            None,
            "It goes to a picked friend, or to you.",
        ),
        (
            Style::Rpg,
            Native,
            Some(true),
            "It goes to the one you picked.",
        ),
        (
            Style::Rpg,
            Native,
            Some(false),
            "It goes to a picked friend, or to you.",
        ),
        (
            Style::Rpg,
            Touch,
            None,
            "It goes to a picked friend, or to you.",
        ),
    ] {
        let text = said(&mut p, style, platform, target);
        assert!(text.contains("Mend") && text.ends_with(says), "{text:?}");
    }
}

/// B-49: "Healing Spring, your signature. Then click an enemy." What is said of an ability's
/// aim is what the content has it do.
#[test]
fn how_a_skill_is_aimed_is_said_by_what_it_does() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
    let pack = gm_content::load_dir(std::path::Path::new(dir), gm_core::tick::TickRate::COMBAT)
        .expect("the content");
    let how = |key: &str| {
        let def = pack.abilities.iter().find(|d| d.key == key);
        How::of(&def.expect("an ability").ability)
    };
    let table: [(How, &[&str]); 10] = [
        (How::Friend, &["mend"]),
        (How::Side, &["sanctuary"]),
        (How::Aimed, &["firebolt", "dispel", "charge"]),
        (
            How::Place,
            &[
                "arrow_rain",
                "briar",
                "entangle",
                "poison_cloud",
                "seal_of_silence",
            ],
        ),
        (How::Close, &["overhead", "kick", "break_armor"]),
        (
            How::Before,
            &["chill_wave", "flame_burst", "static", "gust"],
        ),
        (How::Down, &["slam", "earthshaker"]),
        (How::Round, &["purify", "frost_nova", "bellow", "whirlwind"]),
        (How::Own, &["haste", "slip", "will_of_steel"]),
        (How::Alone, &["dash", "leap", "blink"]),
    ];
    for (is, keys) in table {
        for key in keys {
            assert_eq!(how(key), is, "{key}");
        }
    }
    let goes = |key: &str| {
        let def = pack.abilities.iter().find(|d| d.key == key);
        w(How::goes(&def.expect("an ability").ability))
    };
    let six: [(&str, &[&str]); 7] = [
        ("At a target", &["firebolt", "charge", "kick", "dispel"]),
        (
            "In front of you",
            &[
                "chill_wave",
                "flame_burst",
                "gust",
                "static",
                "sword_3",
                "slam",
                "earthshaker",
            ],
        ),
        (
            "Around you",
            &["briar_burst", "stomp", "whirlwind", "bellow"],
        ),
        (
            "At a place on the ground",
            &["arrow_rain", "entangle", "sanctuary"],
        ),
        ("On yourself", &["haste", "will_of_steel", "fortify"]),
        ("On a friend, or yourself", &["mend"]),
        ("Movement", &["dash", "leap", "blink"]),
    ];
    for (says, keys) in six {
        for key in keys {
            assert_eq!(goes(key), says, "{key}");
        }
    }
    let mut f = quiet();
    let says = |f: &Facts, how| w(reach(f, how)).to_string();
    assert_eq!(says(&f, How::Side), "Aim it at your side.");
    f.style = Style::Rpg;
    assert_eq!(says(&f, How::Side), "Then click where your side stands.");
    assert_eq!(says(&f, How::Aimed), "Then click an enemy.");
    // (What goes off all round him waits for no click, whoever is picked.)
    assert_eq!(says(&f, How::Round), "It works all round you.");
    assert_eq!(says(&f, How::Own), "It works on you alone.");
    assert_eq!(says(&f, How::Alone), "It needs no aim.");
    f.platform = Platform::Touch;
    assert_eq!(says(&f, How::Side), "Then tap where your side stands.");
}

/// MODES.md 5.3: a cone goes out before the body, at whom one picked in the Classic style.
/// Its lesson said "It works all round you."
#[test]
fn a_cone_s_lesson_says_that_it_goes_out_before_him() {
    let mut f = quiet();
    let says = |f: &Facts| w(reach(f, How::Before)).to_string();
    f.target = None;
    for style in [Style::Action, Style::Fps] {
        f.style = style;
        assert_eq!(says(&f), "It goes out in front of you.");
    }
    f.style = Style::Rpg;
    assert_eq!(says(&f), "Then click an enemy.");
    f.platform = Platform::Touch;
    assert_eq!(says(&f), "Then tap an enemy.");
    f.target = Some(1);
    assert_eq!(says(&f), "It goes to the one you picked.");
}

/// A-11: the key that dodges is not said to jump.
#[test]
fn space_is_said_to_do_what_it_does() {
    for (dash, says) in [(false, "to jump."), (true, "to dash.")] {
        let mut p = Play::grown(quiet(), "move");
        p.facts.dash = dash;
        p.run(1.0);
        assert!(up_says(&p).ends_with(says), "{}", up_says(&p));
    }
}

/// The Yard's rings: the master is beaten, the next one stands 3.6 m short of seeing the
/// body, and nobody touches a key. The parry's lesson is over all the same, and what the
/// fight opened is told (2026-12-24: it stood there and hid that).
#[test]
fn the_guard_is_over_with_the_fight_though_another_who_fights_is_near() {
    let mut p = Play::knows(quiet(), &["guard", "second"]);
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
    p.facts.enemy = enemy(300.0);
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
    let mut p = Play::knows(quiet(), &[]);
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
    let mut p = Play::knows(quiet(), &["attack"]);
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
    let mut p = Play::knows(quiet(), &["guard", "kit"]);
    (p.facts.foe, p.facts.fighting) = (Some(-50.0), true);
    p.facts.kit = cell("Bandage", Action::Item(1), How::Alone);
    p.run(2.0);
    assert_eq!(p.up().as_deref(), Some("guard"));
    p.facts.health = 0.4;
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
        p.run(1.5);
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
    let mut p = Play::knows(quiet(), &["harm", "cleanse"]);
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
    assert!(say(guard("Shield Wall", false), native).starts_with("Hold X to guard"));
    assert!(say(guard("Parry", true), native).starts_with("Tap X to guard just before"));
    assert!(say(None, native).starts_with("You have no guard."));
    assert!(say(guard("Parry", true), Platform::Touch).starts_with("Tap Parry, your guard, just"));
    // A parry is learned by a parry, not by the key: pressed too early it is still up.
    let mut p = Play::grown(quiet(), "guard");
    p.facts.guard = guard("Parry", true);
    (p.facts.foe, p.facts.fighting) = (Some(20.0), true);
    p.run(2.0);
    p.facts.guard.as_mut().expect("it").up = true;
    p.run(3.0);
    assert_eq!(p.up().as_deref(), Some("guard"));
    p.lessons.parried();
    p.run(0.2);
    assert!(p.had("guard"));
}

/// A-23: a guard that failed has taught nothing. Held with nobody there, or up too early, it
/// leaves the lesson for the next fight, three times in all.
#[test]
fn a_guard_that_turned_nothing_does_not_end_its_lesson() {
    for parry in [false, true] {
        let mut p = Play::grown(quiet(), "guard");
        let hold = |p: &mut Play, up| {
            let guard = p.facts.guard.as_mut().expect("it");
            (guard.parry, guard.up) = (parry, up);
        };
        hold(&mut p, true);
        p.run(5.0);
        assert!(!p.had("guard"), "nobody struck at it");
        for fight in 1..=3 {
            (p.facts.swing, p.facts.fighting) = (true, true);
            p.run(READ_SECS + 2.0);
            assert_eq!(p.up().as_deref(), Some("guard"), "fight {fight}");
            hold(&mut p, fight % 2 == 0);
            (p.facts.swing, p.facts.fighting) = (false, false);
            p.run(3.0);
            assert_eq!(p.up(), None);
            assert_eq!(p.had("guard"), fight == 3, "fight {fight}");
        }
    }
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
        own: Some(("Frostweaver".to_string(), 0.0)),
        hands: Hands {
            struck: facts.target.map(|_| 2.0),
            ..Hands::default()
        },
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
        .chain([((1560.0, 720.0), true)])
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
                    why_not: None,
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

/// TB-240: an Arrival character back at the yard, the Sparring Master and brother Toma beside
/// him and the training dummies 80 m off. The attack lesson does not send him to the master,
/// who refuses him until he has struck a dummy: it waits while the dummies are far, and when
/// one is near it sends him to it. Who is not at the Arrival (past it, or with no journey, as
/// in the Arena) is still sent to the nearest enemy when no dummy is near.
#[test]
fn the_first_attack_lesson_sends_an_arrival_character_to_a_dummy() {
    let master = || Some(("the Sparring Master".to_string(), 150.0));
    // (Every lesson had but the attack's, and no blow struck: `Play::knows` has one struck.)
    let mut p = Play::new(quiet());
    p.learns(&["attack"]);
    p.here(p.who);
    assert!(p.facts.known && !p.facts.struck, "at the Arrival");
    p.facts.enemy = master();
    p.run(3.0);
    assert_eq!(p.up(), None, "sent to the master");
    p.facts.dummy = Some(("a training dummy".to_string(), 80.0 * METRE));
    p.run(3.0);
    assert_eq!(
        p.up(),
        None,
        "a dummy 80 m off is not one to walk up to yet"
    );
    p.facts.dummy = Some(("a training dummy".to_string(), 600.0));
    p.run(3.0);
    assert_eq!(p.up().as_deref(), Some("attack"));
    let says = up_says(&p);
    assert!(says.starts_with("Walk up to a training dummy."), "{says}");
    // Past the Arrival, or on no journey: the nearest enemy, as before.
    let f = |known, struck| Facts {
        known,
        struck,
        enemy: master(),
        ..quiet()
    };
    for (known, struck) in [(true, true), (false, false)] {
        let facts = f(known, struck);
        let to = super::prey(&facts).map(|(a, _)| a.as_str());
        assert_eq!(to, Some("the Sparring Master"), "{known} {struck}");
    }
    assert_eq!(super::prey(&f(true, false)), None);
}
