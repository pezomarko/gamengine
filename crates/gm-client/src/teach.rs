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
//! - One who does the thing before being told of it is not told.
//! - What cannot wait (a blow is coming, the health is low) takes the lane from what can.
//! - A lesson whose moment passes before it could be read comes back with the next such
//!   moment; one that could be read, was done, or ran out its twenty seconds does not.
//! - The two without which nothing goes on (the walk, the first blow) come back until they
//!   are done: a newcomer who has not landed a blow in twenty seconds needs the key more
//!   than before, not less.

use glam::Vec3;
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
/// Nothing done for this long, and nobody is there: the lessons' clocks stand.
const IDLE_SECS: f32 = 5.0;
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
/// One without which nothing goes on (`Lesson::needed`) comes back this long after its
/// twenty seconds.
const AGAIN_SECS: f32 = 15.0;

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

/// Where an ability lands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum How {
    /// On what stands in front of the body.
    Close,
    /// On what it is aimed at, some way off.
    Aimed,
    /// On the body itself, or all round it.
    Alone,
}

impl How {
    /// By the ability's own steps.
    pub(crate) fn of(ability: &gm_core::vocab::Ability) -> How {
        use gm_core::vocab::{MoveKind, Origin, Verb};
        let mut how = How::Alone;
        for step in &ability.steps {
            match &step.verb {
                Verb::Projectile(_) => return How::Aimed,
                Verb::AreaEffect(area) if matches!(area.origin, Origin::Aim { .. }) => {
                    return How::Aimed;
                }
                Verb::MoveSelf(go) if matches!(go.kind, MoveKind::Charge { .. }) => {
                    return How::Aimed;
                }
                Verb::MeleeArc(_) => how = How::Close,
                _ => {}
            }
        }
        how
    }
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
    /// The view's yaw and pitch, in degrees, and where the body is.
    pub view: (f32, f32),
    pub at: Vec3,
    /// The journey was told, and the own hand has landed a blow, today or before.
    pub known: bool,
    pub struck: bool,
    pub attack: Attack,
    /// A blow of the own hand's is running.
    pub striking: bool,
    /// The nearest creature that only stands there: what it is called in a sentence (`a
    /// training dummy`), and how far.
    pub dummy: Option<(String, f32)>,
    /// How many units nearer the body would be seen by a creature that fights (under
    /// nothing: it is), and how many of them see it.
    pub foe: Option<f32>,
    pub foes: usize,
    /// Blows were traded with one that fights a moment ago.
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
    /// The Classic style's target.
    pub target: Option<u32>,
    /// A harmful effect that lasts, by its name, and whether a shrine is near enough to
    /// go to.
    pub harm: Option<String>,
    pub shrine: bool,
    /// How many companions follow the body.
    pub squad: usize,
    /// How far the objective's mark is in this map.
    pub goal: Option<f32>,
    /// A stage that opened something was passed.
    pub opened: bool,
    /// The build is still free to change; and my character's window, where it is, is up.
    pub unbound: bool,
    pub sheet: bool,
    /// Only the Rite is left of the journey, and an altar is near enough to go to.
    pub altar: bool,
    /// The journey's map opens on its key.
    pub map: bool,
}

/// What the body has done since its player came in: what ends the lessons.
#[derive(Clone, Debug, Default)]
struct Did {
    last: Option<(f32, (f32, f32), Vec3)>,
    /// Degrees the view turned, units walked.
    turned: f32,
    walked: f32,
    /// Seconds since anything was done; since the last fight; since the last banner.
    idle: f32,
    calm: f32,
    told: f32,
    /// Seconds since the first blow was struck.
    struck: Option<f32>,
    /// Seconds the guard was held up.
    guarded: f32,
    blocked: bool,
    parried: bool,
    body: bool,
    second: bool,
    weapon: bool,
    signature: bool,
    kit: bool,
    sat: bool,
    washed: bool,
    target: Option<u32>,
    chose: bool,
    /// The own blow met an element it is strong or weak against, and how long ago.
    tag: Option<(bool, f32)>,
    /// My character's window was opened.
    sheet: bool,
    /// An altar was asked.
    asked: bool,
}

impl Did {
    /// A frame's facts, counted in. Returns the seconds since the last.
    fn see(&mut self, f: &Facts) -> f32 {
        let (time, view, at) = self
            .last
            .replace((f.time, f.view, f.at))
            .unwrap_or((f.time, f.view, f.at));
        // (As the lanes: a frame that took over a second is a hitch.)
        let dt = (f.time - time).clamp(0.0, 1.0);
        let yaw = (f.view.0 - view.0 + 540.0).rem_euclid(360.0) - 180.0;
        let turn = yaw.abs() + (f.view.1 - view.1).abs();
        let walk = (f.at - at).truncate().length();
        self.turned += turn;
        // (Further than a body runs in a second: it was put there.)
        if walk < 20.0 * METRE {
            self.walked += walk;
        }
        let used = |cell: &Option<Cell>| cell.as_ref().is_some_and(|c| c.used);
        let guarding = f.guard.as_ref().is_some_and(|g| g.up);
        if guarding {
            self.guarded += dt;
        }
        self.chose |= f.target.is_some() && self.target.is_some() && f.target != self.target;
        self.target = f.target;
        let mut acting = guarding || f.reloading || turn > 0.01 || walk > 0.1;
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
        self.calm = if f.fighting { 0.0 } else { self.calm + dt };
        self.told = if f.banner { 0.0 } else { self.told + dt };
        self.struck = match self.struck {
            Some(ago) => Some(ago + dt),
            None => f.striking.then_some(0.0),
        };
        acting |= f.striking;
        self.sat |= f.seated;
        self.sheet |= f.sheet;
        if let Some((_, ago)) = &mut self.tag {
            *ago += dt;
        }
        self.idle = if acting { 0.0 } else { self.idle + dt };
        dt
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

/// A lesson.
struct Lesson {
    /// Its name: the settings' mark, and the notice's id.
    id: &'static str,
    /// It takes the lane from one that can wait.
    urgent: bool,
    /// Nothing goes on before the thing was done: not had by its twenty seconds, it comes
    /// back until then.
    needed: bool,
    /// Its moment is here (`true`: it is up, and the moment may be a little looser).
    due: fn(&Facts, &Did, bool) -> bool,
    /// There is nothing more to teach: the thing was done, or what only had to be read
    /// was up long enough (the last is how long it has been up).
    done: fn(&Facts, &Did, f32) -> bool,
    words: fn(&Facts, &Did) -> Rows,
    /// The cell it teaches, which says how far it reaches.
    cell: fn(&Facts) -> Option<&Cell>,
}

impl Lesson {
    const fn new(
        id: &'static str,
        due: fn(&Facts, &Did, bool) -> bool,
        done: fn(&Facts, &Did, f32) -> bool,
        words: fn(&Facts, &Did) -> Rows,
    ) -> Lesson {
        Lesson {
            id,
            urgent: false,
            needed: false,
            due,
            done,
            words,
            cell: |_| None,
        }
    }

    const fn urgent(mut self) -> Lesson {
        self.urgent = true;
        self
    }

    const fn needed(mut self) -> Lesson {
        self.needed = true;
        self
    }

    const fn of(mut self, cell: fn(&Facts) -> Option<&Cell>) -> Lesson {
        self.cell = cell;
        self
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
                ("a", f.dummy.as_ref().map_or("", |d| d.0.as_str()).into()),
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
            ],
        )
    }
}

/// How a cell reaches what it is for, in a sentence: nothing thrown from too far away
/// does anything, and the Classic style wants somebody chosen or a click that says where.
fn reach(f: &Facts, how: How) -> W {
    let finger = f.platform == Platform::Touch;
    match (f.style, f.target, how) {
        (Style::Rpg, None, How::Alone) if finger => W::TeachHintTapAnywhere,
        (Style::Rpg, None, _) if finger => W::TeachHintTap,
        (Style::Rpg, None, How::Alone) => W::TeachHintClickAnywhere,
        (Style::Rpg, None, _) => W::TeachHintClick,
        (_, _, How::Alone) => W::TeachHintAlone,
        (Style::Rpg, Some(_), _) => W::TeachHintChosen,
        (_, _, How::Close) => W::TeachHintClose,
        (_, _, How::Aimed) => W::TeachHintAimed,
    }
}

fn within(far: Option<f32>, metres: f32) -> bool {
    far.is_some_and(|far| far <= metres * METRE)
}

/// The banner's news were read (a lesson that is up is not taken down by the next).
fn told(d: &Did, up: bool) -> bool {
    up || d.told >= CALM_SECS
}

/// Neither in a fight nor behind a banner.
fn calm(d: &Did, up: bool) -> bool {
    told(d, up)
        && if up {
            d.calm > 0.0
        } else {
            d.calm >= CALM_SECS
        }
}

/// How one strikes: by the style, and by what the weapon in hand asks for. A blow that met
/// only the air was struck from too far away, as every newcomer's first is: said so. (The
/// Classic style walks up by itself.)
fn attack_words(f: &Facts, d: &Did) -> Rows {
    let missed = d.struck.is_some_and(|ago| ago >= MISS_SECS);
    let rows = match f.attack {
        Attack::Close if missed => {
            Rows::of(W::TeachAttackTextMissed).touch(W::TeachAttackTextMissedTouch)
        }
        Attack::Close => Rows::of(W::TeachAttackText).touch(W::TeachAttackTextTouch),
        // (The scope is the First Person style's: no other holds a gun.)
        Attack::Scoped if f.style == Style::Fps => {
            Rows::of(W::TeachScopeText).touch(W::TeachScopeTextTouch)
        }
        _ => Rows::of(W::TeachShootText).touch(W::TeachShootTextTouch),
    };
    rows.classic(W::TeachAttackTextClassic)
        .touch_classic(W::TeachAttackTextTouchClassic)
}

/// A blow is coming: what the hands can do about it, and the ground that shows it.
fn guard_words(f: &Facts, _: &Did) -> Rows {
    match &f.guard {
        None => Rows::of(W::TeachDodgeText),
        Some(g) if g.parry => Rows::of(W::TeachParryText).touch(W::TeachParryTextTouch),
        Some(_) => Rows::of(W::TeachGuardText).touch(W::TeachGuardTextTouch),
    }
}

/// Every lesson, in the order a newcomer meets them: of those that are due the first is
/// shown, the urgent ones before the others, and an urgent one takes the lane from any that
/// stands after it here (the health is low before the parry was learned).
const LESSONS: &[Lesson] = &[
    Lesson::new(
        "kit",
        |f, _, up| f.kit.is_some() && (up || f.fighting) && f.health < if up { 0.8 } else { 0.6 },
        |_, d, _| d.kit,
        |_, _| Rows::of(W::TeachKitText).touch(W::TeachKitTextTouch),
    )
    .urgent(),
    Lesson::new(
        "guard",
        // (Over when he is down, though the next one's ring is near: what waits behind it
        // is what the fight was won for.)
        |f, _, up| within(f.foe, if up { 3.0 } else { 2.0 }) || (up && f.fighting),
        |f, d, up| match &f.guard {
            None => up >= NEWS_SECS,
            Some(g) if g.parry => d.parried,
            Some(_) => d.blocked || d.guarded >= 2.0,
        },
        guard_words,
    )
    .urgent(),
    Lesson::new(
        "look",
        |_, _, _| true,
        |_, d, _| d.turned >= 30.0,
        |f, _| {
            let first = if f.held {
                W::TeachLookText
            } else {
                W::TeachLookTextFree
            };
            Rows::of(first)
                .classic(W::TeachLookTextClassic)
                .touch(W::TeachLookTextTouch)
                .touch_classic(W::TeachLookTextTouchClassic)
        },
    ),
    Lesson::new(
        "move",
        |_, _, _| true,
        |_, d, _| d.walked >= 3.0 * METRE,
        |_, _| {
            Rows::of(W::TeachMoveText)
                .classic(W::TeachMoveTextClassic)
                .touch(W::TeachMoveTextTouch)
                .touch_classic(W::TeachMoveTextTouchClassic)
        },
    )
    .needed(),
    Lesson::new(
        "attack",
        |f, _, up| {
            let far = f.dummy.as_ref().map(|d| d.1);
            within(far, if up { 40.0 } else { 25.0 })
        },
        |f, _, _| f.struck,
        attack_words,
    )
    .needed(),
    Lesson::new(
        "body_skill",
        |f, _, _| f.struck && !f.fighting && f.body.is_some(),
        |_, d, _| d.body,
        |_, _| Rows::of(W::TeachBodySkillText).touch(W::TeachBodySkillTextTouch),
    )
    .of(|f| f.body.as_ref()),
    Lesson::new(
        "reload",
        |f, _, up| f.style == Style::Fps && (up || f.reloading),
        |_, _, up| up >= NEWS_SECS,
        |_, _| Rows::of(W::TeachReloadText),
    ),
    Lesson::new(
        "objective",
        |f, d, up| f.struck && calm(d, up) && f.goal.is_some_and(|far| far > 8.0 * METRE || up),
        |f, _, up| up >= NEWS_SECS || within(f.goal, 5.0),
        |_, _| Rows::of(W::TeachObjectiveText),
    ),
    Lesson::new(
        "weak",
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
        "second",
        |f, d, up| f.second.is_some() && told(d, up),
        |_, d, _| d.second,
        |_, _| {
            Rows::of(W::TeachSecondText)
                .first(W::TeachSecondTextFirst)
                .touch(W::TeachSecondTextTouch)
        },
    )
    .of(|f| f.second.as_ref()),
    Lesson::new(
        "weapon_skill",
        |f, d, up| f.weapon.is_some() && told(d, up),
        |_, d, _| d.weapon,
        |_, _| Rows::of(W::TeachWeaponSkillText).touch(W::TeachWeaponSkillTextTouch),
    )
    .of(|f| f.weapon.as_ref()),
    Lesson::new(
        "signature",
        |f, d, up| f.signature.is_some() && told(d, up),
        |_, d, _| d.signature,
        |_, _| Rows::of(W::TeachSignatureText).touch(W::TeachSignatureTextTouch),
    )
    .of(|f| f.signature.as_ref()),
    Lesson::new(
        "rest",
        |f, d, up| {
            let low = if up { 0.95 } else { 0.75 };
            calm(d, up) && (f.health < low || f.mana < low - 0.35)
        },
        |_, d, up| d.sat && (up == 0.0 || up >= 2.0 * LEAST_SECS),
        |_, _| Rows::of(W::TeachRestText).touch(W::TeachRestTextTouch),
    ),
    Lesson::new(
        "cleanse",
        |f, _, _| f.harm.is_some() && f.shrine,
        |_, d, up| d.washed || up >= NEWS_SECS,
        |_, _| Rows::of(W::TeachCleanseText).touch(W::TeachCleanseTextTouch),
    ),
    Lesson::new(
        "harm",
        |f, _, up| f.harm.is_some() && (up || !f.shrine),
        |_, _, up| up >= NEWS_SECS,
        |_, _| Rows::of(W::TeachHarmText),
    ),
    Lesson::new(
        "stamina",
        |f, _, up| up || f.stamina < 0.3,
        |_, _, up| up >= NEWS_SECS,
        |_, _| Rows::of(W::TeachStaminaText),
    ),
    Lesson::new(
        "mana",
        |f, _, up| up || f.mana < 0.6,
        |_, _, up| up >= NEWS_SECS,
        |_, _| Rows::of(W::TeachManaText).touch(W::TeachManaTextTouch),
    ),
    Lesson::new(
        "squad",
        |f, d, up| f.squad > 0 && calm(d, up),
        |_, _, up| up >= NEWS_SECS,
        |_, _| Rows::of(W::TeachSquadText),
    ),
    Lesson::new(
        "next_target",
        |f, _, up| {
            f.style == Style::Rpg
                && f.platform != Platform::Touch
                && f.foes >= if up { 1 } else { 2 }
        },
        |_, d, up| up >= NEWS_SECS || d.chose,
        |_, _| Rows::of(W::TeachNextTargetText),
    ),
    Lesson::new(
        "build",
        |f, d, up| f.unbound && f.opened && calm(d, up),
        |_, d, _| d.sheet,
        |_, _| Rows::of(W::TeachBuildText).touch(W::TeachBuildTextTouch),
    ),
    // (Before the prompt, which is only there once one stands at it: what the thing is, and
    // that it does nothing by itself. The card has the rest.)
    Lesson::new(
        "altar",
        |f, d, up| f.altar && calm(d, up),
        |_, d, up| d.asked || up >= NEWS_SECS,
        |_, _| Rows::of(W::TeachAltarText).touch(W::TeachAltarTextTouch),
    ),
    Lesson::new(
        "journey_map",
        |f, d, up| f.map && f.opened && calm(d, up),
        |_, _, up| up >= NEWS_SECS,
        |_, _| Rows::of(W::TeachJourneyMapText).touch(W::TeachJourneyMapTextTouch),
    ),
];

/// The lesson whose mark says that this character has struck a blow and used its skill.
const AFTER_A_BLOW: &str = "body_skill";

/// The lesson that is up, and what the character it is for has done.
#[derive(Default)]
pub(crate) struct Lessons {
    who: String,
    did: Did,
    /// The lesson that is up, and the seconds it was seen.
    up: Option<(usize, f32)>,
    /// Seconds until the next may come.
    quiet: f32,
    /// One that ran out and is needed: seconds until it comes back.
    rests: Option<(usize, f32)>,
    /// The marks were held against the journey (once a character's coming in).
    judged: bool,
}

impl Lessons {
    /// The own parry turned a blow.
    pub(crate) fn parried(&mut self) {
        self.did.parried = true;
    }

    /// The own guard took a blow.
    pub(crate) fn blocked(&mut self) {
        self.did.blocked = true;
    }

    /// The key was pressed at a shrine.
    pub(crate) fn washed(&mut self) {
        self.did.washed = true;
    }

    /// An altar was asked what it does.
    pub(crate) fn asked(&mut self) {
        self.did.asked = true;
    }

    /// The number of the own blow says "Weak!" (`strong`) or "Resisted". (The lesson that
    /// is up about the one is not turned into the other by the next blow.)
    pub(crate) fn tagged(&mut self, strong: bool) {
        if self.up.is_none_or(|(i, _)| LESSONS[i].id != "weak") {
            self.did.tag = Some((strong, 0.0));
        }
    }

    /// Nobody has touched anything for a while: the lesson's twenty seconds are not
    /// running (`notice::Frame::idle`).
    pub(crate) fn idle(&self) -> bool {
        self.did.idle >= IDLE_SECS
    }

    /// Whether `who` still has something to learn: when not, the app reads no facts.
    pub(crate) fn wants(&self, who: &str, taught: &Taught) -> bool {
        self.up.is_some() || LESSONS.iter().any(|l| !taught.had(who, l.id))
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
        let dt = self.did.see(f);
        // A character that has never landed a blow has not learned what follows one: the
        // marks are of another that had its name (a server that began again).
        if f.known && !self.judged {
            self.judged = true;
            if !f.struck && taught.had(who, AFTER_A_BLOW) {
                taught.forget(who);
            }
        }
        if !f.open {
            return;
        }
        self.quiet -= dt;
        self.rests = self
            .rests
            .map(|(i, secs)| (i, secs - dt))
            .filter(|(_, secs)| *secs > 0.0);
        for (i, l) in LESSONS.iter().enumerate() {
            let waits = self.up.is_none_or(|(up, _)| up != i) && !taught.had(who, l.id);
            if waits && (l.due)(f, &self.did, false) && (l.done)(f, &self.did, 0.0) {
                taught.learn(who, l.id);
            }
        }
        if let Some((i, secs)) = self.up {
            self.keep(i, secs + dt, f, taught, notices);
        }
        if self.up.is_none() && f.alive {
            let next = self.next(f, taught, true);
            let next = next.or_else(|| self.next(f, taught, false).filter(|_| self.quiet <= 0.0));
            if let Some(i) = next {
                self.did.chose = false;
                self.up = Some((i, 0.0));
                notices.teach(Some((LESSONS[i].id, LESSONS[i].sentence(f, &self.did))));
            }
        }
    }

    /// The lesson `i` has been up for `secs`: does it stay?
    fn keep(&mut self, i: usize, secs: f32, f: &Facts, taught: &mut Taught, notices: &mut Notices) {
        let l = &LESSONS[i];
        let idle = self.idle();
        if notices.teaching() != Some(l.id) {
            // Its twenty seconds are over, or the lanes were cleared (the zone was left).
            let over = notices.ran_out(l.id);
            if over && l.needed {
                self.rests = Some((i, AGAIN_SECS));
            } else if over {
                taught.learn(&self.who, l.id);
            }
            self.take_down(notices, if over { "ran out" } else { "cleared" });
        } else if (l.done)(f, &self.did, secs) && secs >= LEAST_SECS {
            taught.learn(&self.who, l.id);
            self.take_down(notices, "done");
        } else if !f.alive
            || !((l.due)(f, &self.did, true) || (l.done)(f, &self.did, secs))
            || self
                .next(f, taught, true)
                .is_some_and(|n| !l.urgent || n < i)
        {
            if secs >= READ_SECS {
                taught.learn(&self.who, l.id);
            }
            self.take_down(notices, "its moment passed");
        } else {
            // (Its words follow the hands: a first finger, a target chosen meanwhile.)
            let seen = if idle {
                self.up.map_or(0.0, |u| u.1)
            } else {
                secs
            };
            self.up = Some((i, seen));
            notices.teach(Some((l.id, l.sentence(f, &self.did))));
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

    /// The first lesson that is due and was not had, of the urgent ones or of all.
    fn next(&self, f: &Facts, taught: &Taught, urgent: bool) -> Option<usize> {
        let rests = |i: usize| self.rests.is_some_and(|(r, _)| r == i);
        LESSONS.iter().enumerate().position(|(i, l)| {
            (l.urgent || !urgent)
                && !rests(i)
                && !taught.had(&self.who, l.id)
                && (l.due)(f, &self.did, false)
        })
    }
}
