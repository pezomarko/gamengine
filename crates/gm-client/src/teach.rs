//! The lessons (CLIENT.md 4.10): what a newcomer is told while playing, one sentence with
//! its key the first time a thing matters, one at a time, and never again for that
//! character.
//!
//! `LESSONS` is all of them: a row a lesson, with what makes it due, what ends it and its
//! words. What they are judged by is `Facts`, which the app reads from the client's state
//! each frame (`app/lessons.rs`): kinds of things (a creature that stands, one that
//! fights, the stage of the journey and its zone), inputs and events, never a place of
//! one map. `Lessons` picks the one that is up and shows it through the notices' teaching
//! lane (`notice.rs`); it draws nothing, stops nothing and has no sound.
//!
//! Which one is up (2026-12-25): **of the lessons whose moment is now, the one whose moment
//! passes soonest**. The table stands in that order: what cannot wait (hurt, a blow is
//! coming), what the hands need for anything at all (look, walk, the first blow), what a
//! fight brings with it (the number's own word, the reload, a skill with an enemy within its
//! reach), and what is as true in a minute (sitting down, the way to the goal, the build,
//! the journey's map).
//!
//! - One who does the thing is taught, whenever he did it: before he was told, while
//!   another lesson stood, with a window up. Nothing but the thing itself ends a lesson
//!   that asks for one.
//! - What is not about fighting is not said in a fight (`Kind::Peace`): it steps back when
//!   one begins and is there again after it, however long it had been up.
//! - What cannot wait takes the lane from what can.
//! - A lesson whose moment passes before it could be read comes back with the next such
//!   moment; one that could be read, was done, or ran out its twenty seconds does not.
//! - The hands' own come back until they are done (the walk and the first blow always, the
//!   guard twice more): who has not landed a blow in twenty seconds needs the key more than
//!   before, not less.
//! - The hands' own are had for each control style by itself: who changes the style has other
//!   keys under his fingers, and is told them once.

use glam::Vec3;
use gm_core::build::opens;
use gm_words::{Arg, W, fill, w};

use crate::keys::{Action, Platform, Style};
use crate::notice::Notices;
use crate::settings::Taught;

#[cfg(test)]
mod tests;

/// The engine's units to a metre.
const METRE: f32 = 32.0;
/// A lesson that was done at once stays this long: a strip that flashes teaches nobody.
const LEAST_SECS: f32 = 1.0;
/// Up this long it could be read: when its moment passes after that, it was said.
const READ_SECS: f32 = 5.0;
/// Between one lesson and the next.
const QUIET_SECS: f32 = 1.0;
/// Nothing touched for this long, and nobody is there: the lessons' clocks stand. (Five
/// seconds until 2026-12-25: who reads touches nothing, and the clocks stood with him.)
const IDLE_SECS: f32 = 60.0;
/// What only has to be read, with nothing to do, stays this long.
const NEWS_SECS: f32 = 10.0;
/// The number's own word ("Weak!", "Resisted") is news this long after the blow.
const TAG_SECS: f32 = 4.0;
/// Out of a fight, or past a banner, for this long: what waits for that comes then. (A blow
/// between two of a fight, or a banner a frame behind what it tells, is no such moment.)
const CALM_SECS: f32 = 1.0;
/// A blow struck this long ago that landed on nobody missed: the zone's word of one that
/// landed is here sooner.
const MISS_SECS: f32 = 1.0;
/// One that has more than its first try (`Lesson::tries`) comes back this long after its
/// twenty seconds.
const AGAIN_SECS: f32 = 15.0;
/// The view turned this many degrees: he has looked. (Thirty until 2026-12-25, and a turn
/// of seventeen was not seen.)
const LOOK_DEGREES: f32 = 8.0;
/// How long the first lesson waits for the zone's word of the journey, which proves some.
const JOURNEY_SECS: f32 = 3.0;
/// Of a drag that turns the Classic camera, how much is one.
const DRAG_DOTS: f32 = 24.0;
/// A goal that has stood this long without a step toward it is one he has not seen.
const GOAL_SECS: f32 = 3.0;
/// Come this much nearer to the goal, and he follows its marker.
const FOLLOWED: f32 = 6.0 * METRE;
/// Not a step for this long: he stands.
const STAND_SECS: f32 = 1.0;
/// Every control style: the marks of the hands' own lessons are by it.
const STYLES: [Style; 3] = [Style::Action, Style::Rpg, Style::Fps];

/// What the weapon in hand asks for before it hits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Attack {
    /// A blow: one has to stand close.
    #[default]
    Close,
    /// A bolt or an arrow: one has to aim.
    Shot,
    /// A gun with a scope, which spreads wide without it.
    Scoped,
}

/// Whom an ability is for and how it gets there: what its lesson says about aiming it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum How {
    /// On what stands in front of the body.
    Close,
    /// Out before the body, a cone's length, at whom it faces.
    Before,
    /// Brought down on the floor before the body: at whom it faces, and with nobody picked it
    /// goes off at once (`Origin::Ahead`).
    Down,
    /// On an enemy it is aimed at, some way off.
    Aimed,
    /// On one of the own side who is picked or aimed at, else on the caster (a gift,
    /// `Projectile::a_gift`).
    Friend,
    Place,
    /// On the ground where the own side stands.
    Side,
    /// All round the body.
    Round,
    /// On the body itself.
    Own,
    /// Nothing to aim: it moves the body, at the press, whoever is picked (`rpg/alone.rs`).
    Alone,
}

impl How {
    /// By the ability's own steps, as the content has them.
    pub(crate) fn of(ability: &gm_core::vocab::Ability) -> How {
        use gm_core::vocab::{MoveKind, Origin, StatusTarget, Verb};
        // The first step that is aimed says it; with none, the one that reaches furthest.
        let mut how = How::Alone;
        for step in &ability.steps {
            let near = match &step.verb {
                Verb::Projectile(bolt) if mends(bolt) => return How::Friend,
                Verb::Projectile(_) => return How::Aimed,
                Verb::AreaEffect(area) => match area.origin {
                    Origin::Aim { .. } if area.harmful() => return How::Place,
                    Origin::Aim { .. } => return How::Side,
                    Origin::Weapon { .. } => How::Close,
                    Origin::Ahead { .. } => How::Down,
                    _ if area.reach().is_some() => How::Before,
                    _ => How::Round,
                },
                Verb::MoveSelf(go) if matches!(go.kind, MoveKind::Charge { .. }) => {
                    return How::Aimed;
                }
                Verb::MeleeArc(arc) if arc.arc_deg >= 360.0 => How::Round,
                Verb::MeleeArc(_) => How::Close,
                Verb::ApplyStatus(status) if status.target == StatusTarget::Actor => How::Own,
                _ => continue,
            };
            let first = |how| match how {
                How::Close | How::Before | How::Down => 0,
                How::Round => 1,
                How::Own => 2,
                _ => 3,
            };
            if first(near) < first(how) {
                how = near;
            }
        }
        how
    }

    /// The words for it in a tip: one of the six targeting types (VOCABULARY.md 6.1).
    pub(crate) fn goes(ability: &gm_core::vocab::Ability) -> W {
        use gm_core::vocab::{MoveKind, Verb};
        let steps = || ability.steps.iter().map(|s| &s.verb);
        // (A charge runs at somebody: that is a target.)
        let moves = |v: &Verb| matches!(v, Verb::MoveSelf(go) if !matches!(go.kind, MoveKind::Charge { .. }));
        let sweeps = |v: &Verb| matches!(v, Verb::MeleeArc(arc) if arc.max_targets > 1);
        if steps().any(moves) {
            return W::GoesMoves;
        }
        match How::of(ability) {
            How::Close if steps().any(sweeps) => W::GoesAhead,
            How::Close | How::Aimed => W::GoesTarget,
            How::Before | How::Down => W::GoesAhead,
            How::Friend => W::GoesSide,
            How::Place | How::Side => W::GoesPlace,
            How::Round => W::GoesAround,
            // (What is left moves nobody: a guard.)
            How::Own | How::Alone => W::GoesOwn,
        }
    }

    pub(crate) fn click(self) -> Click {
        match self {
            How::Close | How::Before | How::Down | How::Aimed => Click::Enemy,
            How::Friend => Click::Friend,
            How::Place | How::Side | How::Round | How::Own | How::Alone => Click::Ground,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Click {
    Enemy,
    Friend,
    Ground,
}

/// A bolt that hurts nobody and does whom it goes to good.
fn mends(bolt: &gm_core::vocab::Projectile) -> bool {
    use gm_core::vocab::Trigger;
    let good = |t: &Trigger| matches!(t, Trigger::Status(s) if s.status.is_boon());
    bolt.damage.amount == 0 && bolt.on_hit.iter().any(good)
}

/// A cell of the bar that a lesson names.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Cell {
    /// What it says on the bar.
    pub name: String,
    /// What its key is bound to.
    pub action: Action,
    pub how: How,
    /// It runs now, or did a moment ago.
    pub used: bool,
}

/// The guard of what is in the hands.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Guard {
    pub name: String,
    /// Tapped as the blow lands; else held.
    pub parry: bool,
    /// It is up.
    pub up: bool,
}

/// What the lessons are judged by in a frame.
#[derive(Clone, Debug)]
pub(crate) struct Facts {
    /// The frames' own clock, in seconds.
    pub time: f32,
    pub style: Style,
    pub platform: Platform,
    /// The teaching lane is drawn: the body is in the world and nothing is over the game.
    pub open: bool,
    /// A banner is up or waiting: what it tells is read first.
    pub banner: bool,
    pub alive: bool,
    /// Moving the mouse turns the view (a page's pointer is the game's from the first
    /// click).
    pub held: bool,
    /// Where the body is.
    pub at: Vec3,
    /// A key, a button or a finger is down, whatever it does.
    pub touched: bool,
    /// Space dodges with this body (a dash among its skills, in the style that has the
    /// dodge on the jump's key).
    pub dash: bool,
    /// The journey was told, and the own hand has landed a blow, today or before.
    pub known: bool,
    pub struck: bool,
    /// What the journey proves (the hub's word, the same on every machine): a stage that is
    /// a fight was passed; and the cells (bits of `gm_core::build::opens`) that one more
    /// stage was passed with.
    pub fought: bool,
    pub used_to: u8,
    pub attack: Attack,
    /// A blow of the own hand's is running.
    pub striking: bool,
    /// The nearest creature that only stands there: what it is called in a sentence (`a
    /// training dummy`), and how far.
    pub dummy: Option<(String, f32)>,
    /// The same of the nearest enemy of any kind, one that fights or one that stands.
    pub enemy: Option<(String, f32)>,
    /// How many units nearer the body would be seen by a creature that fights (under
    /// nothing: it is), and how many of them see it.
    pub foe: Option<f32>,
    pub foes: usize,
    /// A creature that fights has a blow under way near the body.
    pub swing: bool,
    /// A fight is on: blows were traded with one that fights, or one was swung at the body,
    /// a moment ago; an encounter the body is in goes on; the squad fights.
    pub fighting: bool,
    /// Health, stamina and mana, as parts of the whole.
    pub health: f32,
    pub stamina: f32,
    pub mana: f32,
    pub guard: Option<Guard>,
    /// The earned cells: the body's skill, the second move, the weapon's skill, the
    /// signature; and the item cell that heals, with something in it.
    pub body: Option<Cell>,
    pub second: Option<Cell>,
    pub weapon: Option<Cell>,
    pub signature: Option<Cell>,
    pub kit: Option<Cell>,
    pub seated: bool,
    pub reloading: bool,
    /// The Classic style's target; and it is one of the own side.
    pub target: Option<u32>,
    pub friend: bool,
    /// How far the nearest wounded one of the own side is.
    pub wounded: Option<f32>,
    /// A harmful effect that lasts, by its name, and whether a shrine is near enough to
    /// go to.
    pub harm: Option<String>,
    pub shrine: bool,
    /// How far the objective's mark is in this map; and the way to a stage was asked for on
    /// the journey's map.
    pub goal: Option<f32>,
    pub way: bool,
    /// A stage that opened something was passed.
    pub opened: bool,
    /// The build is still free to change; and my character's window, where it is, is up.
    pub unbound: bool,
    pub sheet: bool,
    /// Only the Rite is left of the journey, and an altar is near enough to go to.
    pub altar: bool,
    /// The journey's map opens on its key; and it is open.
    pub map: bool,
    /// How far the nearest weapon rack is that lends (START.md 3.3).
    pub rack: Option<f32>,
    pub journey: bool,
}

/// What the body has done since its player came in: what ends the lessons.
#[derive(Clone, Debug, Default)]
struct Did {
    last: Option<(f32, Vec3)>,
    hands: Hands,
    /// The style in hand is not his first: a blow landed in another says nothing of it.
    again: bool,
    /// Something was touched since he came in: somebody is there.
    there: bool,
    /// Seconds since anything was done; since the last step; since the last fight; since
    /// the last banner.
    idle: f32,
    stands: f32,
    calm: f32,
    told: f32,
    body: bool,
    second: bool,
    weapon: bool,
    signature: bool,
    kit: bool,
    sat: bool,
    washed: bool,
    /// The next enemy was chosen with its key.
    chose: bool,
    /// The goal as it was last seen: how far, the furthest he has been from it, and for how
    /// long it has stood. He came nearer to it, or had its way shown: he follows it.
    goal: Option<(f32, f32, f32)>,
    followed: bool,
    /// The own blow met an element it is strong or weak against, and how long ago.
    tag: Option<(bool, f32)>,
    /// The last of the own side that a blow of his wounded, how long ago, and how many blows
    /// did since the last peace.
    own: Option<(String, f32)>,
    own_blows: u8,
    /// My character's window was opened, on the build; and the journey's map.
    sheet: bool,
    /// The weapon rack was looked at.
    racked: bool,
    journey: bool,
    /// An altar was asked.
    asked: bool,
}

/// What the hands have done in the control style that is played.
#[derive(Clone, Debug, Default)]
struct Hands {
    /// Degrees a hand turned the view (`Lessons::turned`), units walked.
    turned: f32,
    walked: f32,
    /// Seconds since the first blow was struck; and one of them landed.
    struck: Option<f32>,
    landed: bool,
    /// The guard took a blow, or the parry turned one.
    blocked: bool,
    parried: bool,
}

impl Did {
    /// A frame's facts, counted in. Returns the seconds since the last.
    fn see(&mut self, f: &Facts) -> f32 {
        let (time, at) = self.last.replace((f.time, f.at)).unwrap_or((f.time, f.at));
        // (As the lanes: a frame that took over a second is a hitch.)
        let dt = (f.time - time).clamp(0.0, 1.0);
        // (Further than a body runs in a frame: it was put there.)
        let far = (f.at - at).truncate().length();
        let walk = if far > 20.0 * METRE { 0.0 } else { far };
        let hands = &mut self.hands;
        hands.walked += walk;
        hands.struck = match hands.struck {
            Some(ago) => Some(ago + dt),
            None => f.striking.then_some(0.0),
        };
        let used = |cell: &Option<Cell>| cell.as_ref().is_some_and(|c| c.used);
        let guarding = f.guard.as_ref().is_some_and(|g| g.up);
        let mut acting = f.touched || guarding || f.reloading || f.striking || walk > 0.1;
        for (did, cell) in [
            (&mut self.body, &f.body),
            (&mut self.second, &f.second),
            (&mut self.weapon, &f.weapon),
            (&mut self.signature, &f.signature),
            (&mut self.kit, &f.kit),
        ] {
            *did |= used(cell);
            acting |= used(cell);
        }
        self.toward(f, dt);
        self.stands = if walk > 0.1 { 0.0 } else { self.stands + dt };
        self.calm = if f.fighting { 0.0 } else { self.calm + dt };
        self.told = if f.banner { 0.0 } else { self.told + dt };
        self.sat |= f.seated;
        self.sheet |= f.sheet;
        self.journey |= f.journey;
        if let Some((_, ago)) = &mut self.tag {
            *ago += dt;
        }
        if let Some((_, ago)) = &mut self.own {
            *ago += dt;
        }
        // (Struck in peace, it counts until a while after.)
        let lately = self.own.as_ref().is_some_and(|(_, ago)| *ago <= TAG_SECS);
        if self.calm >= CALM_SECS && !lately {
            self.own_blows = 0;
        }
        acting |= f.sheet || f.journey;
        self.there |= acting;
        self.idle = if acting { 0.0 } else { self.idle + dt };
        dt
    }

    /// Whether he goes the way the objective's marker shows. (Not before the first blow:
    /// that goal is the thing the first lessons send him to.)
    fn toward(&mut self, f: &Facts, dt: f32) {
        self.followed |= f.way;
        self.goal = match (f.goal, self.goal) {
            (Some(far), Some((was, most, secs))) if (far - was).abs() < 3.0 * METRE => {
                Some((far, most.max(far), secs + dt))
            }
            // Another goal, or the same after the body was put elsewhere.
            (Some(far), _) => Some((far, far, 0.0)),
            (None, _) => None,
        };
        if !f.struck {
            self.goal = self.goal.map(|(far, ..)| (far, far, 0.0));
        }
        self.followed |= self
            .goal
            .is_some_and(|(far, most, _)| most - far >= FOLLOWED);
    }
}

/// A lesson's sentence by the hands that play: the table's row, and those that say it
/// otherwise in a style or under a finger.
#[derive(Clone, Copy, Debug)]
struct Rows {
    text: W,
    classic: Option<W>,
    first: Option<W>,
    touch: Option<W>,
    touch_classic: Option<W>,
}

impl Rows {
    const fn of(text: W) -> Rows {
        Rows {
            text,
            classic: None,
            first: None,
            touch: None,
            touch_classic: None,
        }
    }

    const fn classic(mut self, row: W) -> Rows {
        self.classic = Some(row);
        self
    }

    const fn first(mut self, row: W) -> Rows {
        self.first = Some(row);
        self
    }

    const fn touch(mut self, row: W) -> Rows {
        self.touch = Some(row);
        self
    }

    const fn touch_classic(mut self, row: W) -> Rows {
        self.touch_classic = Some(row);
        self
    }

    fn row(&self, style: Style, platform: Platform) -> W {
        let own = match (platform, style) {
            (Platform::Touch, Style::Rpg) => self.touch_classic.or(self.touch),
            (Platform::Touch, _) => self.touch,
            (_, Style::Rpg) => self.classic,
            (_, Style::Fps) => self.first,
            (_, Style::Action) => None,
        };
        own.unwrap_or(self.text)
    }
}

/// What a lesson is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// Fighting, and what the hands need for it: it may stand while a fight is on.
    Fight,
    /// Anything else: it is said in peace, a second after a fight at the earliest, and
    /// steps back when one begins.
    Peace,
}

/// A lesson.
struct Lesson {
    /// Its name: the settings' mark (with the control style's, for a lesson of the hands),
    /// and the notice's id.
    id: &'static str,
    kind: Kind,
    /// It takes the lane from one that can wait.
    urgent: bool,
    /// It teaches the hands: another control style is another lesson.
    hands: bool,
    /// How often it is shown to one who does not do the thing. Past the first it comes back
    /// after a rest, or with its next moment.
    tries: u8,
    /// Its moment is here (`true`: it is up, and the moment may be a little looser).
    due: fn(&Facts, &Did, bool) -> bool,
    /// There is nothing more to teach: the thing was done, or what only had to be read
    /// was up long enough (the last is how long it has been up).
    done: fn(&Facts, &Did, f32) -> bool,
    words: fn(&Facts, &Did) -> Rows,
    /// The cell it teaches, which says how far it reaches.
    cell: fn(&Facts) -> Option<&Cell>,
    /// The stages the character has passed prove that it did this, wherever it was played.
    proved: fn(&Facts) -> bool,
}

/// Shown until the thing is done: nothing goes on before it.
const UNTIL_DONE: u8 = u8::MAX;

impl Lesson {
    const fn new(
        id: &'static str,
        kind: Kind,
        due: fn(&Facts, &Did, bool) -> bool,
        done: fn(&Facts, &Did, f32) -> bool,
        words: fn(&Facts, &Did) -> Rows,
    ) -> Lesson {
        Lesson {
            id,
            kind,
            urgent: false,
            hands: false,
            tries: 1,
            due,
            done,
            words,
            cell: |_| None,
            proved: |_| false,
        }
    }

    const fn proved(mut self, by: fn(&Facts) -> bool) -> Lesson {
        self.proved = by;
        self
    }

    const fn urgent(mut self) -> Lesson {
        self.urgent = true;
        self
    }

    const fn hands(mut self, tries: u8) -> Lesson {
        self.hands = true;
        self.tries = tries;
        self
    }

    const fn of(mut self, cell: fn(&Facts) -> Option<&Cell>) -> Lesson {
        self.cell = cell;
        self
    }

    /// The settings' mark of it.
    fn mark(&self, style: Style) -> String {
        if self.hands {
            format!("{}.{}", self.id, style_key(style))
        } else {
            self.id.to_string()
        }
    }

    /// Whether it may be said now: its moment is here, and what it is about can be thought
    /// of. (What cannot wait is said beside a banner as well, and so are the hands' own: the
    /// first of them would wait for the name of the place.)
    fn fits(&self, f: &Facts, d: &Did, up: bool) -> bool {
        let heard = up || self.urgent || self.hands || d.told >= CALM_SECS;
        let peace = if up { !f.fighting } else { d.calm >= CALM_SECS };
        heard && (self.kind == Kind::Fight || peace) && (self.due)(f, d, up)
    }

    /// What it says, its key caps left in for the lane.
    fn sentence(&self, f: &Facts, d: &Did) -> String {
        let mut text = w((self.words)(f, d).row(f.style, f.platform)).to_string();
        if let Some(cell) = (self.cell)(f) {
            // The key is the cell's own: which number a skill has is the kit's word.
            text = text.replace("{k.cell}", &format!("{{k.{}}}", cell.action.name()));
            text.push(' ');
            text.push_str(w(reach(f, cell.how)));
        }
        fn name(cell: Option<&Cell>) -> Arg<'_> {
            cell.map_or("", |c| c.name.as_str()).into()
        }
        if let Some(kit) = &f.kit {
            text = text.replace("{k.item}", &format!("{{k.{}}}", kit.action.name()));
        }
        fill(
            &text,
            &[
                ("a", prey(f).map_or("", |(a, _)| a.as_str()).into()),
                (
                    "guard",
                    f.guard.as_ref().map_or("", |g| g.name.as_str()).into(),
                ),
                ("body_skill", name(f.body.as_ref())),
                ("second", name(f.second.as_ref())),
                ("weapon_skill", name(f.weapon.as_ref())),
                ("signature", name(f.signature.as_ref())),
                ("item", name(f.kit.as_ref())),
                ("effect", f.harm.as_deref().unwrap_or("").into()),
                ("who", d.own.as_ref().map_or("", |o| o.0.as_str()).into()),
            ],
        )
    }
}

/// A control style in a mark.
const fn style_key(style: Style) -> &'static str {
    match style {
        Style::Action => "action",
        Style::Rpg => "classic",
        Style::Fps => "first",
    }
}

pub(crate) fn to_click(how: How, finger: bool) -> W {
    match (how, how.click(), finger) {
        (How::Side, _, true) => W::TeachHintSideTap,
        (How::Side, _, false) => W::TeachHintSideClick,
        (_, Click::Enemy, true) => W::TeachHintTap,
        (_, Click::Enemy, false) => W::TeachHintClick,
        (_, Click::Friend, true) => W::TeachHintFriendTap,
        (_, Click::Friend, false) => W::TeachHintFriendClick,
        (_, Click::Ground, true) => W::TeachHintTapAnywhere,
        (_, Click::Ground, false) => W::TeachHintClickAnywhere,
    }
}

/// How a cell reaches what it is for, in a sentence: nothing thrown from too far away
/// does anything, and the Classic style wants somebody chosen or a click that says where.
fn reach(f: &Facts, how: How) -> W {
    let finger = f.platform == Platform::Touch;
    let classic = f.style == Style::Rpg;
    match (how, f.target) {
        // (All round him, or on himself: it waits for nobody and no click.)
        (How::Round, _) => W::TeachHintRound,
        (How::Own, _) => W::TeachHintOwn,
        (How::Alone, _) => W::TeachHintAlone,
        // (Before him, and with nobody picked at once.)
        (How::Down, None) => W::TeachHintBefore,
        // (A gift waits for no click: with no friend picked it is his own.)
        (How::Friend, _) if classic && !f.friend => W::TeachHintFriendElse,
        // Nobody is picked: the key waits for a click that says where.
        (how, None) if classic => to_click(how, finger),
        // Somebody is: it goes to him.
        (How::Friend | How::Side, Some(_)) if classic && f.friend => W::TeachHintPicked,
        // (The body turns to whom he picked, and breathes at him.)
        (How::Before | How::Down, Some(_)) if classic => W::TeachHintPicked,
        (How::Side, Some(_)) if classic && finger => W::TeachHintPickTap,
        (How::Side, Some(_)) if classic => W::TeachHintPickClick,
        (How::Close | How::Aimed | How::Place, Some(_)) if classic => W::TeachHintChosen,
        (How::Close, _) => W::TeachHintClose,
        (How::Before | How::Down, _) => W::TeachHintBefore,
        (How::Aimed | How::Place, _) => W::TeachHintAimed,
        (How::Friend, _) => W::TeachHintFriend,
        (How::Side, _) => W::TeachHintSide,
    }
}

fn within(far: Option<f32>, metres: f32) -> bool {
    far.is_some_and(|far| far <= metres * METRE)
}

/// What the first blow is for: what only stands there, else the nearest enemy. A character
/// on the journey that has not struck yet is at the Arrival, which asks for a blow on a
/// training dummy: for him only a dummy is it, and with none near the lesson waits while the
/// tracker shows the way. (Until 2026-12-31 the nearest enemy was it then too, and a newcomer
/// back at the yard 80 m from the dummies was sent to the Sparring Master, who refuses him
/// until he has struck one, TB-240. A person who only speaks is nobody's prey: `lessons.rs`
/// leaves an `npc` out of both.)
fn prey(f: &Facts) -> Option<&(String, f32)> {
    let near = |(_, far): &&(String, f32)| *far <= 40.0 * METRE;
    let dummy = f.dummy.as_ref().filter(near);
    match f.known && !f.struck {
        true => dummy,
        false => dummy.or(f.enemy.as_ref()),
    }
}

/// A skill can be tried: an enemy stands within what it reaches, or in a few steps of it;
/// for one that does the own side good, somebody of it who is wounded.
fn at_hand(f: &Facts, cell: &Option<Cell>, up: bool) -> bool {
    let enemy = f.enemy.as_ref().map(|e| e.1);
    cell.as_ref().is_some_and(|cell| {
        let (far, reach) = match cell.how {
            How::Aimed | How::Place => (enemy, 25.0),
            How::Friend => (f.wounded, 25.0),
            How::Side if f.health < 0.9 => (Some(0.0), 25.0),
            How::Side => (f.wounded, 25.0),
            How::Close | How::Before | How::Down | How::Round | How::Own | How::Alone => {
                (enemy, 12.0)
            }
        };
        within(far, if up { reach + 10.0 } else { reach })
    })
}

/// A blow of his wounded one of his own a moment ago, and so many did in this fight.
fn own_struck(d: &Did, blows: u8) -> bool {
    d.own_blows >= blows && d.own.as_ref().is_some_and(|(_, ago)| *ago <= TAG_SECS)
}

/// How one strikes: by the style, and by what the weapon in hand asks for. A blow that met
/// only the air was struck from too far away, as every newcomer's first is: said so. (The
/// Classic style walks up by itself.)
fn attack_words(f: &Facts, d: &Did) -> Rows {
    let missed = d.hands.struck.is_some_and(|ago| ago >= MISS_SECS);
    // (Nobody needs the scope at four steps.)
    let far = prey(f).is_some_and(|(_, far)| *far > 8.0 * METRE);
    let rows = match f.attack {
        Attack::Close if missed => {
            Rows::of(W::TeachAttackTextMissed).touch(W::TeachAttackTextMissedTouch)
        }
        Attack::Close => Rows::of(W::TeachAttackText).touch(W::TeachAttackTextTouch),
        // (The scope is the First Person style's: no other holds a gun.)
        Attack::Scoped if f.style == Style::Fps && far => {
            Rows::of(W::TeachScopeText).touch(W::TeachScopeTextTouch)
        }
        _ => Rows::of(W::TeachShootText).touch(W::TeachShootTextTouch),
    };
    if f.target.is_some() {
        rows.classic(W::TeachAttackTextPicked)
            .touch_classic(W::TeachAttackTextTouchPicked)
    } else {
        rows.classic(W::TeachAttackTextClassic)
            .touch_classic(W::TeachAttackTextTouchClassic)
    }
}

/// A blow is coming: what the hands can do about it, and the ground that shows it.
fn guard_words(f: &Facts, _: &Did) -> Rows {
    match &f.guard {
        None => Rows::of(W::TeachDodgeText),
        Some(g) if g.parry => Rows::of(W::TeachParryText).touch(W::TeachParryTextTouch),
        Some(_) => Rows::of(W::TeachGuardText).touch(W::TeachGuardTextTouch),
    }
}

/// Every lesson, those whose moment passes soonest first: of those that fit the first is
/// shown, and an urgent one takes the lane from any that stands after it here (the health
/// is low before the parry was learned).
const LESSONS: &[Lesson] = &[
    // ---- what cannot wait
    Lesson::new(
        "kit",
        Kind::Fight,
        |f, _, up| f.kit.is_some() && (up || f.fighting) && f.health < if up { 0.8 } else { 0.6 },
        |_, d, _| d.kit,
        |_, _| Rows::of(W::TeachKitText).touch(W::TeachKitTextTouch),
    )
    .urgent(),
    Lesson::new(
        "guard",
        Kind::Fight,
        // (With a blow in the air, or in a fight beside one who strikes. Over when he is
        // down, though the next one's ring is near: what waits behind it is what the fight
        // was won for.)
        |f, _, up| f.swing || (f.fighting && (up || within(f.foe, 2.0))),
        // (Not by the key: a guard that was up too early, or with nobody there, has turned
        // nothing.)
        |f, d, up| match &f.guard {
            None => up >= NEWS_SECS,
            Some(g) if g.parry => d.hands.parried,
            Some(_) => d.hands.blocked,
        },
        guard_words,
    )
    .hands(3)
    .urgent()
    .proved(|f| f.fought),
    // ---- what the hands need for anything at all
    Lesson::new(
        "look",
        Kind::Fight,
        |_, _, _| true,
        |_, d, _| d.hands.turned >= LOOK_DEGREES,
        |f, _| {
            // The keyboard alone turns with the arrows in every style (MODES.md 13.1).
            let alone = crate::keys::keyboard_only();
            let first = match (alone, f.held) {
                (true, _) => W::TeachLookTextKeys,
                (false, true) => W::TeachLookText,
                (false, false) => W::TeachLookTextFree,
            };
            Rows::of(first)
                .classic(if alone {
                    W::TeachLookTextKeys
                } else {
                    W::TeachLookTextClassic
                })
                .touch(W::TeachLookTextTouch)
                .touch_classic(W::TeachLookTextTouchClassic)
        },
    )
    .hands(1)
    .proved(|f| f.struck),
    Lesson::new(
        "move",
        Kind::Fight,
        |_, _, _| true,
        |_, d, _| d.hands.walked >= 3.0 * METRE,
        |f, _| {
            Rows::of(if f.dash {
                W::TeachMoveTextDash
            } else {
                W::TeachMoveText
            })
            .classic(W::TeachMoveTextClassic)
            .touch(W::TeachMoveTextTouch)
            .touch_classic(W::TeachMoveTextTouchClassic)
        },
    )
    .hands(UNTIL_DONE)
    .proved(|f| f.struck),
    Lesson::new(
        "attack",
        Kind::Fight,
        |f, _, up| within(prey(f).map(|p| p.1), if up { 40.0 } else { 25.0 }),
        |f, d, _| d.hands.landed || (f.struck && !d.again),
        attack_words,
    )
    .hands(UNTIL_DONE)
    .proved(|f| f.struck),
    // ---- what a fight brings with it, and takes away again
    Lesson::new(
        "own_side",
        Kind::Fight,
        |_, d, up| up || own_struck(d, 1),
        |_, _, up| up >= NEWS_SECS,
        |_, _| Rows::of(W::TeachOwnSideText),
    ),
    // (Once more, to who does it three times in one fight.)
    Lesson::new(
        "own_side_again",
        Kind::Fight,
        |_, d, up| up || own_struck(d, 3),
        |_, _, up| up >= NEWS_SECS,
        |_, _| Rows::of(W::TeachOwnSideText),
    ),
    Lesson::new(
        "weak",
        Kind::Fight,
        |_, d, up| up || d.tag.is_some_and(|(_, ago)| ago <= TAG_SECS),
        |_, _, up| up >= NEWS_SECS,
        |_, d| {
            Rows::of(match d.tag {
                Some((false, _)) => W::TeachWeakTextResisted,
                _ => W::TeachWeakText,
            })
        },
    ),
    Lesson::new(
        "reload",
        Kind::Fight,
        |f, _, up| f.style == Style::Fps && (up || f.reloading),
        |_, _, up| up >= NEWS_SECS,
        |_, _| Rows::of(W::TeachReloadText),
    ),
    Lesson::new(
        "cleanse",
        Kind::Fight,
        |f, _, _| f.harm.is_some() && f.shrine,
        |_, d, up| d.washed || up >= NEWS_SECS,
        |_, _| Rows::of(W::TeachCleanseText).touch(W::TeachCleanseTextTouch),
    ),
    Lesson::new(
        "harm",
        Kind::Fight,
        |f, _, up| f.harm.is_some() && (up || !f.shrine),
        |_, _, up| up >= NEWS_SECS,
        |_, _| Rows::of(W::TeachHarmText),
    ),
    Lesson::new(
        "stamina",
        Kind::Fight,
        |f, _, up| up || f.stamina < 0.3,
        |_, _, up| up >= NEWS_SECS,
        |_, _| Rows::of(W::TeachStaminaText),
    ),
    Lesson::new(
        "body_skill",
        Kind::Fight,
        |f, _, up| f.struck && at_hand(f, &f.body, up),
        |_, d, _| d.body,
        |_, _| Rows::of(W::TeachBodySkillText).touch(W::TeachBodySkillTextTouch),
    )
    .of(|f| f.body.as_ref())
    .proved(|f| f.fought),
    Lesson::new(
        "second",
        Kind::Fight,
        |f, _, up| at_hand(f, &f.second, up),
        |_, d, _| d.second,
        |_, _| {
            Rows::of(W::TeachSecondText)
                .first(W::TeachSecondTextFirst)
                .touch(W::TeachSecondTextTouch)
        },
    )
    .of(|f| f.second.as_ref())
    .proved(|f| f.used_to & opens::SECOND != 0),
    Lesson::new(
        "weapon_skill",
        Kind::Fight,
        |f, _, up| at_hand(f, &f.weapon, up),
        |_, d, _| d.weapon,
        |_, _| Rows::of(W::TeachWeaponSkillText).touch(W::TeachWeaponSkillTextTouch),
    )
    .of(|f| f.weapon.as_ref())
    .proved(|f| f.used_to & opens::SPELL != 0),
    Lesson::new(
        "signature",
        Kind::Fight,
        |f, _, up| at_hand(f, &f.signature, up),
        |_, d, _| d.signature,
        |_, _| Rows::of(W::TeachSignatureText).touch(W::TeachSignatureTextTouch),
    )
    .of(|f| f.signature.as_ref()),
    Lesson::new(
        "next_target",
        Kind::Fight,
        |f, _, up| {
            f.style == Style::Rpg
                && f.platform != Platform::Touch
                && f.foes >= if up { 1 } else { 2 }
        },
        |_, d, _| d.chose,
        |_, _| Rows::of(W::TeachNextTargetText),
    ),
    // ---- what is as true in a minute
    Lesson::new(
        "rest",
        Kind::Peace,
        // (Hurt, with nobody near who would strike one who sits.)
        |f, _, up| f.foes == 0 && f.health < if up { 0.97 } else { 0.85 },
        // (Sitting is what it teaches; a bandage taken instead ends it as well.)
        |f, d, up| {
            let mended = f.kit.as_ref().is_some_and(|kit| kit.used);
            (d.sat && (up == 0.0 || up >= 2.0 * LEAST_SECS)) || (up > 0.0 && mended)
        },
        |f, _| match f.kit {
            Some(_) => Rows::of(W::TeachRestTextKit).touch(W::TeachRestTextTouchKit),
            None => Rows::of(W::TeachRestText).touch(W::TeachRestTextTouch),
        },
    ),
    Lesson::new(
        "mana",
        Kind::Peace,
        |f, _, up| up || f.mana < 0.6,
        |_, d, up| d.sat || up >= NEWS_SECS,
        |_, _| Rows::of(W::TeachManaText).touch(W::TeachManaTextTouch),
    ),
    Lesson::new(
        "rack",
        Kind::Peace,
        // (Beside one: he is there for a moment, and the way to the goal can wait.)
        |f, _, up| f.struck && within(f.rack, if up { 14.0 } else { 10.0 }),
        |_, d, up| d.racked || up >= NEWS_SECS,
        |_, _| Rows::of(W::TeachRackText).touch(W::TeachRackTextTouch),
    ),
    Lesson::new(
        "objective",
        Kind::Peace,
        // (A goal stands, and he has not gone toward it.)
        |f, d, up| {
            let waits = d.goal.is_some_and(|(_, _, secs)| secs >= GOAL_SECS);
            f.struck && f.goal.is_some_and(|far| up || (waits && far > 8.0 * METRE))
        },
        |f, d, up| d.followed || up >= NEWS_SECS || (up > 0.0 && within(f.goal, 5.0)),
        |_, _| Rows::of(W::TeachObjectiveText),
    )
    .proved(|f| f.fought),
    Lesson::new(
        "build",
        Kind::Peace,
        // (Won for the first time, and he stands: a sentence to stop for.)
        |f, d, up| f.unbound && f.opened && (up || d.stands >= STAND_SECS),
        |_, d, _| d.sheet,
        |_, _| Rows::of(W::TeachBuildText).touch(W::TeachBuildTextTouch),
    ),
    // (Before the prompt, which is only there once one stands at it: what the thing is, and
    // that it does nothing by itself. The card has the rest.)
    Lesson::new(
        "altar",
        Kind::Peace,
        |f, _, _| f.altar,
        |_, d, up| d.asked || up >= NEWS_SECS,
        |_, _| Rows::of(W::TeachAltarText).touch(W::TeachAltarTextTouch),
    ),
    Lesson::new(
        "journey_map",
        Kind::Peace,
        |f, _, _| f.map && f.opened,
        |_, d, _| d.journey,
        |_, _| Rows::of(W::TeachJourneyMapText).touch(W::TeachJourneyMapTextTouch),
    ),
];

/// The mark of the squad's introduction, which is a card and no lesson
/// (`cards/squad.rs`): had, like a lesson, once a character.
pub(crate) const SQUAD: &str = "squad";

/// Whether the marks say that this character has landed a blow: nothing but that ends the
/// attack's lesson.
fn has_struck(taught: &Taught, who: &str) -> bool {
    LESSONS
        .iter()
        .filter(|l| l.id == "attack")
        .any(|l| STYLES.iter().any(|s| taught.had(who, &l.mark(*s))))
}

/// The lesson that is up, and what the character it is for has done.
#[derive(Default)]
pub(crate) struct Lessons {
    who: String,
    /// The control style the hands were last on.
    style: Option<Style>,
    did: Did,
    /// The lesson that is up, and the seconds it was seen.
    up: Option<(usize, f32)>,
    /// How often each was up for its time without the thing being done.
    tried: [u8; LESSONS.len()],
    /// Seconds until the next may come.
    quiet: f32,
    /// One that ran out and has another try: seconds until it comes back.
    rests: Option<(usize, f32)>,
    /// Seconds since he came in; and the marks were held against the journey, once a
    /// character's coming in.
    came: f32,
    judged: bool,
}

impl Lessons {
    /// The own parry turned a blow.
    pub(crate) fn parried(&mut self) {
        self.did.hands.parried = true;
    }

    /// The own guard took a blow.
    pub(crate) fn blocked(&mut self) {
        self.did.hands.blocked = true;
    }

    /// A blow of the own hand's landed on an enemy.
    pub(crate) fn landed(&mut self) {
        self.did.hands.landed = true;
    }

    /// A blow of the own hand's wounded this one of the own side. (The one who is spoken of
    /// is not changed by the next.)
    pub(crate) fn struck_own(&mut self, name: String) {
        self.did.own_blows = self.did.own_blows.saturating_add(1);
        let up = self
            .up
            .is_some_and(|(i, _)| LESSONS[i].id.starts_with("own_side"));
        if !up {
            self.did.own = Some((name, 0.0));
        }
    }

    /// A hand turned the view so many degrees. (Told by the hand, and not read from the view:
    /// that turns by itself as well, to another style's height, to whoever taunts.)
    pub(crate) fn turned(&mut self, degrees: f32) {
        if degrees > 0.0 {
            self.did.hands.turned += degrees;
            self.did.there = true;
            self.did.idle = 0.0;
        }
    }

    /// The Classic camera was drawn nearer or away by hand, whatever it could do with it
    /// (a wall holds it).
    pub(crate) fn looked(&mut self) {
        self.did.hands.turned = self.did.hands.turned.max(LOOK_DEGREES);
        self.did.there = true;
    }

    /// It was dragged so many dots. (More than a hand moves at a click.)
    pub(crate) fn dragged(&mut self, dots: f32) {
        self.did.hands.turned += dots * LOOK_DEGREES / DRAG_DOTS;
        self.did.there = true;
    }

    /// The key was pressed at a shrine.
    pub(crate) fn washed(&mut self) {
        self.did.washed = true;
    }

    /// An altar was asked what it does.
    pub(crate) fn asked(&mut self) {
        self.did.asked = true;
    }

    /// A weapon rack's window was opened.
    pub(crate) fn racked(&mut self) {
        self.did.racked = true;
    }

    /// The next enemy was chosen with its key.
    pub(crate) fn chose(&mut self) {
        self.did.chose = true;
    }

    /// The number of the own blow says "Weak!" (`strong`) or "Resisted". (The lesson that
    /// is up about the one is not turned into the other by the next blow.)
    pub(crate) fn tagged(&mut self, strong: bool) {
        if self.up.is_none_or(|(i, _)| LESSONS[i].id != "weak") {
            self.did.tag = Some((strong, 0.0));
        }
    }

    /// Nobody is there: nothing was touched since he came in, or for a while. The lesson's
    /// twenty seconds are not running (`notice::Frame::idle`).
    pub(crate) fn idle(&self) -> bool {
        !self.did.there || self.did.idle >= IDLE_SECS
    }

    /// No fight, and no banner to read: a card may take the frame.
    pub(crate) fn calm(&self) -> bool {
        self.did.calm >= CALM_SECS && self.did.told >= CALM_SECS
    }

    /// Whether `who` still has something to learn in this style: when not, the app reads no
    /// facts.
    pub(crate) fn wants(&self, who: &str, style: Style, taught: &Taught) -> bool {
        self.up.is_some()
            || !taught.had(who, SQUAD)
            || LESSONS.iter().any(|l| !taught.had(who, &l.mark(style)))
    }

    /// A frame of the character `who`: what was done is counted, the lesson that is up
    /// goes or stays, the next takes its place; `taught` gets its marks.
    pub(crate) fn frame(
        &mut self,
        who: &str,
        f: &Facts,
        taught: &mut Taught,
        notices: &mut Notices,
    ) {
        if self.who != who {
            *self = Lessons {
                who: who.to_string(),
                ..Lessons::default()
            };
            notices.teach(None);
        }
        // Another control style: what the hands did in the last one is not done in this one,
        // and what was being said to them is over.
        if self
            .style
            .replace(f.style)
            .is_some_and(|was| was != f.style)
        {
            self.did.hands = Hands::default();
            self.take_down(notices, "another style");
            self.rests = None;
            for (l, tried) in LESSONS.iter().zip(&mut self.tried) {
                if l.hands {
                    *tried = 0;
                }
            }
        }
        let dt = self.did.see(f);
        // The journey says no blow of this character's ever landed, the marks say one did:
        // they are another's that had its name (a server that began again).
        if f.known && !self.judged {
            self.judged = true;
            if !f.struck && has_struck(taught, who) {
                taught.forget(who);
            }
            self.prove(f, taught);
        }
        self.did.again = STYLES.iter().filter(|s| **s != f.style).any(|s| {
            let mut hands = LESSONS.iter().filter(|l| l.hands);
            hands.any(|l| taught.had(who, &l.mark(*s)))
        });
        // Done is done, whenever: before its moment, behind a window, while another stands.
        for (i, l) in LESSONS.iter().enumerate() {
            let waits = self.up.is_none_or(|(up, _)| up != i);
            if waits && (l.done)(f, &self.did, 0.0) && !taught.had(who, &l.mark(f.style)) {
                taught.learn(who, &l.mark(f.style));
            }
        }
        self.came += dt;
        if !f.open || !(self.judged || self.came >= JOURNEY_SECS) {
            return;
        }
        self.quiet -= dt;
        self.rests = self
            .rests
            .map(|(i, secs)| (i, secs - dt))
            .filter(|(_, secs)| *secs > 0.0);
        if let Some((i, secs)) = self.up {
            self.keep(i, secs + dt, f, taught, notices);
        }
        if self.up.is_none() && f.alive {
            let next = self.next(f, taught, true);
            let next = next.or_else(|| self.next(f, taught, false).filter(|_| self.quiet <= 0.0));
            if let Some(i) = next {
                self.up = Some((i, 0.0));
                notices.teach(Some((LESSONS[i].id, LESSONS[i].sentence(f, &self.did))));
            }
        }
    }

    /// He comes in with stages behind him, and this machine knows nothing of his hands: what
    /// the stages prove is had, in the style he plays. (Where the marks know another style of
    /// his, this one is new to him; the hub knows the one he has and no other.)
    fn prove(&self, f: &Facts, taught: &mut Taught) {
        let hands = |style: Style| {
            let mut hands = LESSONS.iter().filter(|l| l.hands);
            hands.any(|l| taught.had(&self.who, &l.mark(style)))
        };
        let new = STYLES.iter().any(|s| *s != f.style && hands(*s));
        for l in LESSONS.iter().filter(|l| !(new && l.hands)) {
            if (l.proved)(f) {
                taught.learn(&self.who, &l.mark(f.style));
            }
        }
    }

    /// The lesson `i` has been up for `secs`: does it stay?
    fn keep(&mut self, i: usize, secs: f32, f: &Facts, taught: &mut Taught, notices: &mut Notices) {
        let l = &LESSONS[i];
        let mark = l.mark(f.style);
        let done = (l.done)(f, &self.did, secs);
        let idle = self.idle();
        if notices.teaching() != Some(l.id) {
            // Its twenty seconds are over, or the lanes were cleared (the zone was left).
            let over = notices.ran_out(l.id);
            if over {
                self.tried(i, f.style, taught);
                self.rests = (l.tries > 1).then_some((i, AGAIN_SECS));
            }
            self.take_down(notices, if over { "ran out" } else { "cleared" });
        } else if done && secs >= LEAST_SECS {
            taught.learn(&self.who, &mark);
            self.take_down(notices, "done");
        } else if f.alive && f.fighting && l.kind == Kind::Peace && !done {
            // (Whatever it had been up for: nobody reads in a fight, and it comes back.)
            self.take_down(notices, "steps back for the fight");
        } else if !f.alive
            || !(l.fits(f, &self.did, true) || done)
            || self
                .next(f, taught, true)
                .is_some_and(|n| !l.urgent || n < i)
        {
            if secs >= READ_SECS {
                self.tried(i, f.style, taught);
            }
            self.take_down(notices, "its moment passed");
        } else {
            // (Its words follow the hands: a first finger, a target chosen meanwhile. Its first
            // second counts with nobody there as well: what is then done ends it at once.)
            let seen = if idle {
                self.up.map_or(0.0, |u| u.1).max(secs.min(LEAST_SECS))
            } else {
                secs
            };
            self.up = Some((i, seen));
            notices.teach(Some((l.id, l.sentence(f, &self.did))));
        }
    }

    /// The lesson `i` was up for its time and nothing came of it: had, when that was its last
    /// try.
    fn tried(&mut self, i: usize, style: Style, taught: &mut Taught) {
        let l = &LESSONS[i];
        self.tried[i] = self.tried[i].saturating_add(1);
        if self.tried[i] >= l.tries && l.tries != UNTIL_DONE {
            taught.learn(&self.who, &l.mark(style));
        }
    }

    /// It goes from the lane; `why` is for the program's log (a script, a gate).
    fn take_down(&mut self, notices: &mut Notices, why: &str) {
        if let Some((i, secs)) = self.up.take() {
            log::info!("lesson {}: {why} after {secs:.1} s", LESSONS[i].id);
        }
        self.quiet = QUIET_SECS;
        notices.teach(None);
    }

    /// The first lesson that fits and was not had, of the urgent ones or of all.
    fn next(&self, f: &Facts, taught: &Taught, urgent: bool) -> Option<usize> {
        let rests = |i: usize| self.rests.is_some_and(|(r, _)| r == i);
        LESSONS.iter().enumerate().position(|(i, l)| {
            (l.urgent || !urgent)
                && !rests(i)
                && l.fits(f, &self.did, false)
                && !taught.had(&self.who, &l.mark(f.style))
        })
    }
}
