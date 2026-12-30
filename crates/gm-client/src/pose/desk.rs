//! What is on the bench: the weapon, what of it is set, the moment that is looked at, and
//! the numbers with their undo. No window and no picture: the tests work here.

use std::cell::RefCell;
use std::collections::BTreeMap;

use glam::Vec3;
use gm_content::grips::{HELD_TO, HoldRow, KeyRow, PropRow, Reach, StanceRow};
use gm_core::sim::anim;
use gm_model::Model;
use gm_model::blow::PHASES;
use gm_model::clips::{ClipSet, NONE, Play, hold};
use gm_model::grip::{Grip, OffMesh};

use super::acted::Acted;
use super::actions::{Weapon, arms_of};
use super::angles;
use super::answer::{Answer, Kinds};
use super::bodies::{Arms, Body, CM, Does, Doing, Marks, Scene};
use super::filmed::Showing;
use super::filming::{Today, Under};
use super::joints::Joint;
use super::moves::{Ability, Asked, Hands, Move};
use super::plays::{Kind, Player, Who, nobody};
use super::posing::Posing;
use super::shelf::{Given, Shelves};
use super::skills::{self, Shared, TICK};
use super::table::{Rows, Saved, Table, tidy};
use super::take::Takes;
use super::verdict::{Build, News};
use super::witness::Witness;

/// What of a weapon is set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Fist,
    Carry,
    Guard,
    /// Something else the body does: a walk, a parry, a fall.
    Does(Does),
    /// What one of the weapon's players plays (a blow, a cast, a guard), by its place among
    /// them.
    Blow(usize),
}

/// A number that can be set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Param {
    When,
    Forward,
    Outward,
    Up,
    PointUp,
    PointOut,
    Edge,
    Turn,
    Lean,
    Slide,
    /// Where the hand holds the weapon, from its butt; and the second hand.
    Along,
    Second,
    /// How thick what the hand closes round is.
    Round,
    /// How far apart the hands are: the hold's.
    Apart,
    FistTurn,
    FistRoll,
    /// How long the skill's blow takes, part by part, and where that is between the game's times
    /// and the film's; how hard it hits, and how long until it can be struck again.
    Windup,
    Cut,
    After,
    Share,
    Damage,
    Cooldown,
    /// How the picked joint of a weapon's own pose is turned.
    JointBend,
    JointTurn,
    JointLean,
    /// Where along the weapon a pose of its own has each hand.
    RightAt,
    LeftAt,
    /// How far the weapon is rolled about itself in the fists, at a key.
    Rolled,
}

/// How a number is shown: its key (a widget's id), its words, its unit, its slider's ends
/// and the least step of the keys.
pub struct Shown {
    pub key: &'static str,
    pub words: &'static str,
    pub unit: &'static str,
    pub range: (f32, f32),
    pub step: f32,
}

const DEG: &str = "°";
const HAND_R: &str = "Right hand: cm from its foot";
const HAND_L: &str = "Left hand: cm from its foot";

impl Param {
    /// The grip in the fist: first what is the weapon's own, then what every weapon of the
    /// hold has. For a hold that spreads two hands on the haft, one that has the second at its
    /// place, a weapon of one hand, and what has no haft.
    const SPREAD: [Param; 6] = [
        Param::Along,
        Param::Second,
        Param::Round,
        Param::Apart,
        Param::FistTurn,
        Param::FistRoll,
    ];
    const TWO: [Param; 5] = [
        Param::Along,
        Param::Second,
        Param::Round,
        Param::FistTurn,
        Param::FistRoll,
    ];
    const ONE: [Param; 4] = [Param::Along, Param::Round, Param::FistTurn, Param::FistRoll];
    const PLATE: [Param; 3] = [Param::Along, Param::FistTurn, Param::FistRoll];
    const STANCE: [Param; 7] = [
        Param::Forward,
        Param::Outward,
        Param::Up,
        Param::PointUp,
        Param::PointOut,
        Param::Edge,
        Param::Turn,
    ];
    pub(super) const JOINT: [Param; 3] = [Param::JointBend, Param::JointTurn, Param::JointLean];
    const POSE: [Param; 6] = [
        Param::RightAt,
        Param::LeftAt,
        Param::Rolled,
        Param::JointBend,
        Param::JointTurn,
        Param::JointLean,
    ];
    const POSE_RIGHT: [Param; 5] = [
        Param::RightAt,
        Param::Rolled,
        Param::JointBend,
        Param::JointTurn,
        Param::JointLean,
    ];
    const KEY: [Param; 10] = [
        Param::When,
        Param::Forward,
        Param::Outward,
        Param::Up,
        Param::PointUp,
        Param::PointOut,
        Param::Edge,
        Param::Turn,
        Param::Lean,
        Param::Slide,
    ];

    pub fn shown(self) -> Shown {
        let of = |key, words, unit, range, step| Shown {
            key,
            words,
            unit,
            range,
            step,
        };
        match self {
            Param::When => of("when", "When", "", (0.02, PHASES - 0.02), 0.01),
            Param::Forward => of("forward", "Fist forward", "%", (-60.0, 120.0), 1.0),
            Param::Outward => of("outward", "Fist outward", "%", (-80.0, 100.0), 1.0),
            Param::Up => of("up", "Fist up", "%", (-110.0, 90.0), 1.0),
            Param::PointUp => of("point_up", "Points up", DEG, (-180.0, 180.0), 1.0),
            Param::PointOut => of("point_out", "Points outward", DEG, (-90.0, 90.0), 1.0),
            Param::Edge => of("edge", "Edge turned", DEG, (-180.0, 180.0), 1.0),
            Param::Turn => of("turn", "Body turned", DEG, (-75.0, 75.0), 1.0),
            Param::Lean => of("lean", "Body leaned", DEG, (-75.0, 75.0), 1.0),
            Param::Slide => of("slide", "Front hand down", "%", (0.0, 100.0), 1.0),
            Param::Along => of(
                "along",
                "Hand along the weapon, cm",
                " cm",
                (0.0, 100.0),
                1.0,
            ),
            Param::Second => of(
                "second",
                "Second hand along the weapon, cm",
                " cm",
                (0.0, 100.0),
                1.0,
            ),
            Param::Round => of(
                "round",
                "Thickness in the hand, cm",
                " cm",
                (0.5, 20.0),
                0.1,
            ),
            Param::Apart => of("apart", "Hands apart", "%", (0.0, 300.0), 5.0),
            Param::FistTurn => of("fist_turn", "Turned in the palm", DEG, (-180.0, 180.0), 1.0),
            Param::FistRoll => of("fist_roll", "Rolled in the fist", DEG, (-180.0, 180.0), 1.0),
            Param::Windup => of("windup", "Wind-up", " s", (TICK, 2.0), TICK),
            Param::Cut => of("cut", "Cut", " s", (TICK, 1.0), TICK),
            Param::After => of("after", "After", " s", (TICK, 2.0), TICK),
            Param::Share => of("share", "Towards the film", "%", (0.0, 100.0), 5.0),
            Param::Damage => of("damage", "Damage", "", (1.0, 60.0), 1.0),
            Param::Cooldown => of("cooldown", "Cooldown", " s", (TICK, 4.0), TICK),
            Param::JointBend => of("joint_bend", "Bent forward", DEG, (-90.0, 90.0), 1.0),
            Param::JointTurn => of("joint_turn", "Turned to its left", DEG, (-90.0, 90.0), 1.0),
            Param::JointLean => of("joint_lean", "Leaned to its right", DEG, (-90.0, 90.0), 1.0),
            Param::RightAt => of("right_at", HAND_R, " cm", (0.0, 100.0), 1.0),
            Param::LeftAt => of("left_at", HAND_L, " cm", (0.0, 100.0), 1.0),
            Param::Rolled => of("rolled", "Rolled about itself", DEG, (-360.0, 360.0), 1.0),
        }
    }
}

impl Param {
    /// Its name in a sentence: without the unit some have behind it.
    pub fn name(self) -> &'static str {
        let words = self.shown().words;
        let units = [", cm", ": cm from its foot"];
        let bare = units.iter().find_map(|unit| words.strip_suffix(unit));
        bare.unwrap_or(words)
    }

    /// The numbers of a pose of a weapon's own: the hands that are on the weapon, how it is rolled in
    /// them, and a joint's where it has some.
    pub(super) fn of_a_pose(right: bool, left: bool, rolls: bool, joint: bool) -> &'static [Param] {
        let all: &[Param] = match (right, left, rolls) {
            (true, true, _) => &Param::POSE,
            (true, false, _) => &Param::POSE_RIGHT,
            (false, true, _) => &Param::POSE[1..],
            (false, false, true) => &Param::POSE_RIGHT[1..],
            (false, false, false) => &Param::JOINT,
        };
        &all[..all.len() - if joint { 0 } else { Param::JOINT.len() }]
    }

    /// Where a hand is on the weapon in a pose of its own; whether it is the left one.
    pub fn is_a_place(self) -> Option<bool> {
        match self {
            Param::RightAt => Some(false),
            Param::LeftAt => Some(true),
            _ => None,
        }
    }

    /// Of a pose of a weapon's own, and no row's of the tables.
    pub fn is_of_a_pose(self) -> bool {
        self.is_a_joint_s() || self.is_a_place().is_some() || self == Param::Rolled
    }

    /// Of the grip in the fist: the weapon's own, and no other weapon's.
    pub fn is_the_weapon_s(self) -> bool {
        matches!(self, Param::Along | Param::Second | Param::Round)
    }

    /// Of the skill whose blow is looked at.
    pub fn is_the_skill_s(self) -> bool {
        self == Param::Damage || self == Param::Share || self.is_seconds()
    }

    /// Of a joint of the body.
    pub fn is_a_joint_s(self) -> bool {
        Param::JOINT.contains(&self)
    }

    /// Seconds, in the server's steps.
    pub fn is_seconds(self) -> bool {
        use Param::{After, Cooldown, Cut, Windup};
        matches!(self, Windup | Cut | After | Cooldown)
    }

    /// Of the grip in the fist, which is not a stance's.
    fn is_the_fist_s(self) -> bool {
        self.is_the_weapon_s() || matches!(self, Param::Apart | Param::FistTurn | Param::FistRoll)
    }
}

/// What closing the window with something unsaved is answered with.
const UNSAVED: &str = "Not saved yet. Save, or close the window once more to throw it away";

/// A point of a haft moved along it; what it is off the axis stays.
fn moved(of: Option<Reach>, to: f32) -> Option<Reach> {
    Some(match of {
        Some(Reach::Off([_, off])) => Reach::Off([tidy(to), off]),
        _ => Reach::Along(tidy(to)),
    })
}

fn along(of: Option<Reach>) -> f32 {
    of.map_or(0.0, |r| r.pair().0)
}

/// The numbers of a carry, a guard or a moment of a blow, whichever is picked.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Nums {
    at: [f32; 3],
    to: [f32; 3],
    edge: Option<[f32; 3]>,
    turn: f32,
    lean: f32,
    slide: f32,
    t: f32,
}

impl Nums {
    fn of_key(k: &KeyRow) -> Nums {
        Nums {
            at: k.at,
            to: k.to,
            edge: k.edge,
            turn: k.turn,
            lean: k.lean,
            slide: k.slide,
            t: k.t,
        }
    }

    fn of_stance(s: &StanceRow) -> Nums {
        Nums {
            at: s.at,
            to: s.to,
            edge: s.edge,
            turn: s.turn,
            lean: 0.0,
            slide: 0.0,
            t: 0.0,
        }
    }
}

/// Where the angles of a row were last set: a point straight out to the side has no up of
/// its own, and the sliders must not jump there.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Angles {
    of: ([f32; 3], Option<[f32; 3]>),
    up: f32,
    out: f32,
    roll: f32,
}

/// How long a carry or a guard is played before it begins again, seconds.
pub const HELD: f32 = 2.0;
/// How long the bodies stand after a blow before it begins again.
const AFTER: f32 = 0.4;
/// A frame of the game.
pub const FRAME: f32 = 1.0 / 60.0;
/// A cursor this near a moment of the path is on it.
const NEAR: f32 = 0.015;
/// Moments of a path stand no nearer to each other than this.
const APART: f32 = 0.02;
/// A run of small steps of one number within this many seconds is undone as one.
const RUN: f32 = 0.8;
const UNDOS: usize = 500;
/// The moments a movement has at the most (gm-content's own rule).
const MOST: usize = 32;
/// A moment as the table has it.
fn hundredths(t: f32) -> f32 {
    (t * 100.0).round() / 100.0
}

const NONE_HERE: &str = "No moment stands at the cursor: go to one with Shift and Left or Right, \
                         or press it on the time line";
const NO_BLOW: &str =
    "Only a movement of the table has moments: a recorded one, a carry and a guard have none";

/// What is wrong with the hands of a grip, the second's or not.
type OffHands = Vec<(bool, OffMesh)>;

pub struct Desk {
    pub table: Table,
    /// The bundle's clips with the rows as they are, and as the file has them.
    pub(super) set: ClipSet,
    pub(super) saved: ClipSet,
    /// The skills as they are set, and as the game has them.
    pub(super) abilities: Vec<Ability>,
    pub(super) game_abilities: Vec<Ability>,
    /// A blow's speed is set, and not its moments; and the share of the film's that was set.
    pub(super) tempo: bool,
    pub(super) shared: Option<Shared>,
    /// The weapons' own meshes, against which a hand's place is held.
    pub(super) meshes: BTreeMap<String, Model>,
    /// What the two hands can hold at once.
    pub(super) hands: Hands,
    /// The table is the game's own of this machine, and no copy of it.
    pub(super) game_s: bool,
    /// A player that is looked at though the weapon does not have it.
    pub(super) guest: Option<Player>,
    pub bodies: Vec<Body>,
    pub three: [usize; 3],
    pub hold: String,
    pub weapon: String,
    pub arms: Arms,
    pub moves: Vec<Move>,
    pub what: What,
    /// The moment of the blow whose numbers are shown.
    pub key: usize,
    /// The number the arrow keys change.
    pub param: Param,
    pub running: bool,
    /// They run because this hold's carry is seen on the move alone: the next one's bodies
    /// stand again.
    moved: bool,
    /// Seconds into what the bodies do; and after a blow was let go.
    pub t: f32,
    pub(super) after: f32,
    /// Where it was begun to be played from.
    pub(super) from: f32,
    /// So many whole rounds were played of what goes round.
    rounds: u32,
    pub playing: bool,
    pub looped: bool,
    pub speed: f32,
    pub(super) undo: Vec<Rows>,
    redo: Vec<Rows>,
    /// The number last changed, of which row, and when: what goes on is one step.
    last: Option<(Param, What, usize, f32)>,
    /// The mouse's button is down: whatever it pulls is one step, however slowly.
    pub pulled: bool,
    /// What was said of the moment that a change made, as long as that change goes on.
    made: Option<String>,
    /// Seconds since the bench opened.
    now: f32,
    angles: Option<Angles>,
    pub marks: Marks,
    /// And what is told of every body.
    pub every: super::every::Every,
    /// The game's build, asked what it says of the rows as they are.
    pub(super) build: Build,
    /// What a save said, that waits for the build's word on it; and what of that is said now.
    saves: Option<(String, bool, String)>,
    /// What was found wrong with a weapon's grip on its mesh, and for which grip.
    pub(super) off: RefCell<BTreeMap<String, (Grip, OffHands)>>,
    /// Everything every weapon does, until the tables change; empty: to be read anew.
    pub(super) actions: RefCell<Vec<Weapon>>,
    /// The rows that nothing can be played by, and why.
    pub(super) wrong: Vec<String>,
    /// What the bench last said, and whether it is bad news.
    pub said: (String, bool),
    /// The takes beside the tables, and the one that is open.
    pub takes: Takes,
    pub(super) showing: Option<Showing>,
    /// Which line of the list each is on, and what he gave to one.
    pub(super) shelves: Shelves,
    pub(super) given: Given,
    /// The film under the movement on the screen, and what the game plays of that today.
    pub(super) under: Option<Under>,
    pub(super) today: Option<Today>,
    /// The take that is to be given to a line: the list at the left asks which.
    pub gives: Option<String>,
    /// The take of his whole body that is played in the place of all that, and on which body.
    pub(super) acted: Option<Acted>,
    pub(super) actor: Option<usize>,
    /// The weapons' own poses on the screen, and the hand on their points.
    pub posing: Posing,
    /// A stance that was refused and that no page of the bench has, acted in the carry's place;
    /// and the body whose worst moment the cursor is still to go to.
    pub(super) witness: Option<Witness>,
    pub(super) seeks: Option<String>,
    /// What the last save answers, until something is changed.
    pub(super) answer: Option<Answer>,
}

/// The rows of a table laid over the bundle's: the props' outlines are the bundle's own. What
/// of either the other has not is left as the bundle has it, and named.
pub(super) fn lay(
    set: &mut ClipSet,
    table: &Table,
    rows: &Rows,
    abilities: &[Ability],
) -> Vec<String> {
    let grips = table.with(rows);
    let holds: Vec<&String> = grips.of.keys().collect();
    let mut wrong = Vec::new();
    for ((key, id), grip) in set.holds.iter_mut().zip(&mut set.grips) {
        let of = grips
            .hold_of(key)
            .and_then(|h| holds.iter().position(|k| *k == h));
        *id = of.map_or(hold::OTHER, |i| i as u8 + 1);
        match grips.grip(key) {
            Some(row) => {
                *grip = Grip {
                    outline: grip.outline,
                    ..row
                }
            }
            None => wrong.push(format!("weapon {key}: the table has no row for it")),
        }
    }
    set.blows = grips.paths().into_iter().map(|(_, blow)| blow).collect();
    let clips: Vec<&str> = set.clips.iter().map(|c| c.key.as_str()).collect();
    let keys: Vec<&str> = abilities.iter().map(|a| a.key.as_str()).collect();
    let (who, bad) = table.resolved(rows, &clips, &keys);
    wrong.extend(bad);
    (set.plays, set.abilities, set.models) = (who.plays, who.abilities, who.models);
    // What nobody plays is played by nobody: a blow on planted legs, at a blow's own times.
    let first = |state: u8| set.plays.iter().find(|p| p.state == state).copied();
    let (Some(blow), Some(stands)) = (first(anim::WINDUP), first(anim::IDLE)) else {
        return wrong;
    };
    for (i, name) in rows.blows.keys().enumerate() {
        if rows.plays.iter().any(|r| r.path.as_ref() == Some(name)) {
            continue;
        }
        set.abilities.push(nobody(name));
        for state in [anim::WINDUP, anim::SWING, anim::RECOVER] {
            set.plays.push(Play {
                state,
                hold: hold::ANY,
                ability: set.abilities.len() as u16 - 1,
                model: NONE,
                legs: stands.clip,
                path: i as u8,
                flags: 0,
                ..blow
            });
        }
    }
    wrong
}

/// What the bench is opened with.
pub struct Begun {
    pub table: Table,
    pub set: ClipSet,
    pub abilities: Vec<Ability>,
    pub bodies: Vec<Body>,
    pub meshes: BTreeMap<String, Model>,
    /// What the two hands can hold at once.
    pub hands: Hands,
    pub build: Build,
    /// The table is the game's own of this machine.
    pub game_s: bool,
}

impl Desk {
    pub fn new(begun: Begun, first: [&str; 3]) -> Result<Desk, String> {
        let Begun {
            table,
            mut set,
            abilities: game_abilities,
            bodies,
            meshes,
            hands,
            build,
            game_s,
        } = begun;
        let abilities = skills::laid(&game_abilities, &table.rows.skills);
        if bodies.is_empty() {
            return Err("the content bundle has no bodies".into());
        }
        let mut saved = set.clone();
        lay(&mut saved, &table, &table.saved, &abilities);
        let wrong = lay(&mut set, &table, &table.rows, &abilities);
        let at = |key: &str| bodies.iter().position(|b| b.key == key).unwrap_or(0);
        let mut desk = Desk {
            saved,
            set,
            abilities,
            game_abilities,
            tempo: false,
            shared: None,
            meshes,
            hands,
            game_s,
            guest: None,
            three: first.map(at),
            bodies,
            hold: String::new(),
            weapon: String::new(),
            arms: Arms::default(),
            moves: Vec::new(),
            what: What::Carry,
            key: 0,
            param: Param::Forward,
            running: false,
            moved: false,
            t: 0.0,
            after: 0.0,
            from: 0.0,
            rounds: 0,
            playing: false,
            looped: true,
            speed: 1.0,
            undo: Vec::new(),
            redo: Vec::new(),
            last: None,
            made: None,
            pulled: false,
            now: 0.0,
            angles: None,
            marks: Marks::default(),
            every: Default::default(),
            build,
            saves: None,
            off: RefCell::default(),
            actions: RefCell::default(),
            wrong,
            said: (String::new(), false),
            takes: Takes::default(),
            showing: None,
            shelves: Shelves::default(),
            given: Given::open(table.path()),
            under: None,
            today: None,
            gives: None,
            acted: None,
            actor: None,
            posing: Posing::default(),
            witness: None,
            seeks: None,
            answer: None,
            table,
        };
        desk.lay_poses();
        let holds = desk.holds();
        let begin = holds.iter().find(|h| *h == "hafted").or(holds.first());
        let begin = begin.ok_or("the table has no hold with a weapon of this content")?;
        desk.take_hold(&begin.clone());
        desk.look_for_takes(0.0);
        desk.set_what(What::Blow(0));
        // (The build is asked of the table as it opens.)
        desk.build.stale();
        let mut words = desk.table.mended.clone();
        if let Some(why) = &desk.given.wrong {
            words.push(format!(
                "{} is left as it is, and no take is given to anything: {why}",
                desk.given.file()
            ));
        }
        if desk.table.changed() {
            words.push("Save keeps that".into());
        }
        if !desk.wrong.is_empty() {
            let rows = desk.wrong.join("; ");
            words.push(format!(
                "Not shown here, and left as it is in the file: {rows}"
            ));
        }
        let known = |key: &&String| {
            let mut all = desk.abilities.iter();
            all.any(|a| a.key == **key && a.numbers().is_some())
        };
        let lost: Vec<String> = (desk.table.rows.skills.keys())
            .filter(|k| !known(k))
            .cloned()
            .collect();
        if !lost.is_empty() {
            let (lost, at) = (lost.join(", "), desk.table.skills_path().display());
            words.push(format!(
                "There is no blow here for {lost} of {at}: left as it is"
            ));
        }
        if !words.is_empty() {
            desk.say(words.join(". "), true);
        }
        Ok(desk)
    }

    pub fn holds(&self) -> Vec<String> {
        let holds = self.table.of().keys().cloned();
        holds.filter(|h| !self.weapons_of(h).is_empty()).collect()
    }

    /// The weapons of a hold: those that the content beside the bench has.
    pub(super) fn weapons_of(&self, hold: &str) -> Vec<String> {
        let all = self.table.of().get(hold).into_iter().flatten();
        let there = |key: &&String| self.set.holds.iter().any(|(k, _)| k == *key);
        all.filter(there).cloned().collect()
    }

    /// The weapons of the hold.
    pub fn weapons(&self) -> Vec<String> {
        self.weapons_of(&self.hold)
    }

    pub fn take_hold(&mut self, hold: &str) {
        self.hold = hold.to_string();
        let first = self.weapons().first().cloned();
        self.take_weapon(&first.unwrap_or_default());
    }

    /// The next of the hold's weapons, `by` places on.
    pub fn next_weapon(&mut self, by: i32) {
        if let Some(weapon) = around(&self.weapons(), &self.weapon, by) {
            self.take_weapon(&weapon);
        }
    }

    pub fn take_weapon(&mut self, weapon: &str) {
        self.posing.leaves();
        self.weapon = weapon.to_string();
        // (Another weapon's numbers: a step of their own.)
        self.last = None;
        self.arms = arms_of(&self.hold, weapon);
        let was = self.strikes().map(|m| (m.player.clone(), m.name.clone()));
        self.guest = None;
        self.list();
        let what = match (self.what, was) {
            (What::Blow(_), Some((player, name))) => {
                let same = |m: &Move| !name.is_empty() && m.name == name;
                let plain = |m: &Move| {
                    let holds = |p: &Player| matches!(p.who, Who::Hold(_));
                    let kind = player.kind;
                    // (A hold's plain cast is not what a weapon is looked at for.)
                    let same = m.player.kind == kind && kind != Kind::Cast;
                    holds(&m.player) && holds(&player) && same
                };
                let first = (self.moves.iter().position(|m| m.player == player))
                    .or_else(|| self.moves.iter().position(plain))
                    .or_else(|| self.moves.iter().position(same));
                What::Blow(first.unwrap_or(0))
            }
            (what, _) => what,
        };
        self.set_what(what);
        self.lay_acted();
    }

    /// How the set is asked for what the weapon's players play.
    pub(super) fn asked<'a>(&'a self, names: &'a [String]) -> Asked<'a> {
        self.asked_with(names, &self.hold, &self.weapon, &self.arms)
    }

    /// The same of another weapon than the one on the screen.
    pub(super) fn asked_with<'a>(
        &'a self,
        names: &'a [String],
        hold: &'a str,
        weapon: &'a str,
        arms: &Arms,
    ) -> Asked<'a> {
        let of = |key: &str| self.set.hold_of(key);
        Asked {
            set: &self.set,
            names,
            abilities: &self.abilities,
            weapon,
            hold,
            hands: (of(&arms.right), arms.off.as_deref().map_or(hold::EMPTY, of)),
        }
    }

    /// What the weapon does, by the rows as they are now.
    pub(super) fn list(&mut self) {
        let names: Vec<String> = self.table.rows.blows.keys().cloned().collect();
        let asked = self.asked(&names);
        let mut players = asked.all();
        if let Some(guest) = self.guest.clone().filter(|g| !players.contains(g)) {
            players.push(guest);
        }
        let plays = &self.table.rows.plays;
        let loose = names
            .iter()
            .filter(|n| !plays.iter().any(|r| r.path.as_ref() == Some(*n)));
        players.extend(loose.map(|n| Player {
            who: Who::Nobody(n.clone()),
            kind: Kind::Blow,
        }));
        self.moves = players.iter().map(|p| asked.played(p)).collect();
    }

    /// The place of a player among what the weapon does.
    pub(super) fn place_of(&self, player: &Player) -> Option<usize> {
        self.moves.iter().position(|m| m.player == *player)
    }

    /// What is set from here on; a blow is looked at where it lands.
    pub fn set_what(&mut self, what: What) {
        let what = match what {
            What::Blow(i) if i >= self.moves.len() => What::Carry,
            // (One of the weapon's own is before every other.)
            What::Guard if self.has_guard() => What::Guard,
            // (Some holds are carried by the body's own pose where it stands: a wand, a book.
            // Their carry is seen on the move.)
            What::Carry if !self.carries_standing() => What::Does(self.quickest()),
            // (A guard that plays a movement: the numbers of the hold's own are not played.)
            What::Guard => {
                let led = |m: &Move| m.player == self.plain(Kind::Guard) && m.path.is_some();
                self.moves
                    .iter()
                    .position(led)
                    .map_or(What::Guard, What::Blow)
            }
            what => what,
        };
        self.put_what(what);
    }

    /// Whether what is held has a stance of its own while the body stands.
    pub(super) fn carries_standing(&self) -> bool {
        self.stance_row(false).is_none_or(|s| {
            let idle = |names: &Vec<String>| names.iter().any(|n| n == "idle");
            s.states.as_ref().is_none_or(idle)
        })
    }

    /// The same, and just this.
    pub(super) fn put_what(&mut self, what: What) {
        if self.what != what {
            self.posing.leaves();
        }
        (self.witness, self.seeks) = (None, None);
        self.what = what;
        (self.playing, self.after, self.t, self.key) = (false, 0.0, 0.0, 0);
        let must = what == What::Fist && !self.carries_standing();
        if matches!(what, What::Carry | What::Does(_)) {
            // (A stand stands, and a stride has a page of its own.)
            (self.running, self.moved) = (false, false);
        } else if must && !self.running {
            (self.running, self.moved) = (true, true);
        } else if !must && std::mem::take(&mut self.moved) {
            self.running = false;
        }
        if !self.params().contains(&self.param) {
            self.param = self.params().first().copied().unwrap_or(Param::Forward);
        }
        if let What::Blow(_) = what {
            let lands = self.keys().iter().position(|k| (k.t - 1.0).abs() < NEAR);
            self.pick(lands.unwrap_or(0));
            if self.keys().is_empty() && self.counts() {
                self.seek_moment(1.0);
            }
        }
        self.stale();
    }

    /// The hold's own plain blow, cast or guard.
    pub(super) fn plain(&self, kind: Kind) -> Player {
        Player {
            who: Who::Hold(self.hold.clone()),
            kind,
        }
    }

    pub(super) fn hold_row(&self) -> Option<&HoldRow> {
        self.table.rows.holds.get(&self.hold)
    }

    pub(super) fn prop_row(&self) -> Option<&PropRow> {
        self.table.rows.props.get(&self.weapon)
    }

    /// Where the weapon begins and ends along its haft, units from its model's origin.
    fn ends_of_it(&self) -> (f32, f32) {
        let grip = self.set.grip_of(&self.weapon);
        grip.map_or((0.0, 0.0), |g| (g.outline.lo, g.outline.hi))
    }

    /// Whether the hold has a guard of its own to set.
    pub fn guards(&self) -> bool {
        self.hold_row().is_some_and(|h| h.guard.is_some())
    }

    pub fn strikes(&self) -> Option<&Move> {
        match self.what {
            What::Blow(i) => self.moves.get(i),
            _ => None,
        }
    }

    /// The moments of the blow that is set.
    pub fn keys(&self) -> &[KeyRow] {
        // (The weapon's own has keys of its own, and none of the table's.)
        let row = self
            .strikes()
            .filter(|_| !self.poses())
            .and_then(|m| self.table.rows.blows.get(&m.name));
        row.map_or(&[], |b| b.keys.as_slice())
    }

    pub fn params(&self) -> &'static [Param] {
        match self.what {
            What::Fist => {
                let spreads = self.hold_row().and_then(|h| h.second.as_ref());
                let plate = self.hold_row().and_then(|h| h.shape.as_deref()) == Some("plate");
                match self.prop_row().and_then(|p| p.second) {
                    _ if plate => &Param::PLATE,
                    Some(_) if spreads.is_some_and(|s| s.apart > 0.0) => &Param::SPREAD,
                    Some(_) => &Param::TWO,
                    None => &Param::ONE,
                }
            }
            What::Blow(_) if self.sets_speed() => self.speed_params(),
            _ if self.poses() => self.pose_params(),
            // (What has no guard of its hold is guarded with by the game's rule.)
            What::Carry | What::Guard | What::Does(_) => match self.stance_here() {
                Some(_) => &Param::STANCE,
                None => &[],
            },
            // (A recorded movement has no numbers here.)
            What::Blow(_) if self.keys().is_empty() => &[],
            What::Blow(_) => &Param::KEY,
        }
    }

    /// What the bodies are drawn from; `saved`: as the file has it.
    pub fn scene(&self, saved: bool) -> Scene<'_> {
        let own = self.acts(saved);
        Scene {
            set: if saved { &self.saved } else { &self.set },
            arms: &self.arms,
            doing: match (self.what, self.strikes()) {
                _ if own.is_some() => own.map_or(Doing::Holds(anim::GUARD), Doing::Acts),
                (_, Some(m)) => Doing::Strikes(m),
                (What::Guard, _) => Doing::Holds(anim::GUARD),
                (What::Does(does), _) => Doing::Does(does),
                _ => Doing::Holds(anim::IDLE),
            },
            running: self.running,
        }
    }

    /// The three bodies; the one that plays a take of the whole body is all of them.
    pub fn shown(&self) -> [&Body; 3] {
        let alone = self.actor.filter(|_| self.alone());
        let one = self.single().then_some(self.three[1]);
        alone
            .or(one)
            .map_or(self.three, |i| [i; 3])
            .map(|i| &self.bodies[i])
    }

    /// Who plays what, or what a take is, stands over the bodies: of a movement of the tables, of a
    /// guard, and of what is not the bench's own page. A pose of the whole body has it in the list.
    pub fn has_strip(&self) -> bool {
        let of_the_tables = matches!(self.what, What::Blow(_) | What::Guard) && !self.poses();
        self.alone() || self.witness.is_some() || of_the_tables
    }

    /// One body is on the bench, in the middle: it plays a take of his whole body.
    pub fn alone(&self) -> bool {
        self.acted.is_some()
    }

    /// The next body in one of the three places.
    pub fn next_body(&mut self, place: usize, by: i32) {
        if self.alone() {
            return self.next_actor(by);
        }
        let n = self.bodies.len() as i32;
        self.three[place] = (self.three[place] as i32 + by).rem_euclid(n) as usize;
        self.stale();
    }

    /// The key for it: what stands and what strides have pages of their own.
    pub fn run_or_say(&mut self) {
        if matches!(self.what, What::Carry | What::Does(_)) {
            let words = "Running is by name in the list at the left: walk, jog, sprint";
            return self.say(words, false);
        }
        self.run(!self.running);
    }

    pub fn run(&mut self, running: bool) {
        (self.running, self.moved) = (running, false);
        self.witness = None;
        self.stale();
    }

    /// The bodies as they are now.
    pub fn drawn(&self, saved: bool) -> [super::bodies::Drawn; 3] {
        let against = self.is_against();
        if let Some(drawn) = self.acted().and_then(|a| self.acting(against, a.t)) {
            return [drawn.clone(), drawn.clone(), drawn];
        }
        if let Some(drawn) = self.posed_drawn(saved) {
            return drawn;
        }
        if let Some(drawn) = self.acted_out_at(saved, self.t) {
            return drawn;
        }
        let game = self.game_scene().filter(|_| !saved && self.is_against());
        let scene = game.unwrap_or_else(|| self.scene(saved));
        self.shown()
            .map(|b| scene.pose(b, self.in_its_round(b), self.after))
    }

    /// Look on at where the weapon had to be moved out of a body, for `secs` seconds.
    pub fn look(&mut self, secs: f32) {
        self.act_out_anew();
        self.look_at_every(secs);
        if self.witness.is_some() {
            self.look_at_witness(secs);
            return self.seek_the_worst();
        }
        let mut marks = std::mem::take(&mut self.marks);
        let long = if self.clip().is_some() {
            PHASES
        } else {
            self.held()
        };
        marks.look(&self.scene(false), self.shown(), long, secs);
        self.marks = marks;
        self.seek_the_worst();
    }

    /// Something changed: the bodies are to be looked at again.
    fn stale(&mut self) {
        self.marks.stale();
        if let Some(w) = &mut self.witness {
            w.stale = true;
        }
        if let Some(s) = &mut self.showing {
            s.stale = true;
        }
    }
}

/// The time line.
impl Desk {
    /// Seconds of the whole time line, and where the game stops.
    pub fn long(&self) -> (f32, f32) {
        let held = self.held();
        let strikes = self.strikes().filter(|_| !self.poses());
        strikes.map_or((held, held), |m| (m.end, m.stop))
    }

    /// How long what is no blow is played before it begins again: one of a weapon's own for as long
    /// as it is, everybody's for as long as what is under it goes round, so that it goes on without
    /// a jump.
    fn held(&self) -> f32 {
        let own = || self.round();
        let everybodys = || self.round_of(self.shown()[1]);
        let once = || Some(self.once(self.done()?, self.shown()[1]));
        let held = self.acts_out_for().or_else(own).or_else(everybodys);
        let held = held.or_else(once);
        held.unwrap_or(HELD)
    }

    /// What is on the screen has an end: a parry, a fall.
    fn ends(&self) -> bool {
        let witness = self.witness.is_some();
        !witness && self.done().is_some() && self.round_of(self.shown()[1]).is_none()
    }

    /// How long everybody's carry or guard takes to go round on a body.
    fn round_of(&self, body: &Body) -> Option<f32> {
        match self.witness {
            Some(_) => None,
            None => self.scene(false).round(body),
        }
    }

    /// The second a body is in while everybody's carry or guard is played on and on: each goes
    /// round in its own time (a stride by the length of the legs).
    fn in_its_round(&self, body: &Body) -> f32 {
        let round = match self.rounds {
            0 => None,
            _ => self.round_of(body),
        };
        round.map_or(self.t, |round| {
            (self.held() * self.rounds as f32 + self.t).rem_euclid(round)
        })
    }

    /// What is played and the recorded movement whose marks are its moments: none of a
    /// carry, nor of what has no recorded movement under it.
    pub(super) fn clip(&self) -> Option<(&Move, &gm_model::clips::Clip)> {
        let m = self.strikes().filter(|_| !self.poses())?;
        Some((m, self.set.clips.get(m.clip?)?))
    }

    /// Whether a recorded movement of the set is the one of this key.
    pub fn is_clip(&self, i: usize, key: &str) -> bool {
        self.set.clips.get(i).is_some_and(|c| c.key == key)
    }

    /// Whether the time line counts moments.
    pub fn counts(&self) -> bool {
        self.clip().is_some()
    }

    /// Where the cursor stands, as a share of the time line: a blow's is counted in its
    /// moments, so that the short cut has as much room as the long rise.
    pub fn cursor(&self) -> f32 {
        match self.clip() {
            Some(_) => self.moment() / PHASES,
            None => self.t / self.held(),
        }
    }

    /// The same of a second.
    pub fn share_of(&self, t: f32) -> f32 {
        match self.clip() {
            Some((m, clip)) => m.moment(clip, t) / PHASES,
            None => t / self.held().max(FRAME),
        }
    }

    /// The blow's moment at the cursor, 0 to 3.
    pub fn moment(&self) -> f32 {
        self.clip().map_or(0.0, |(m, clip)| m.moment(clip, self.t))
    }

    /// Where the game leaves the blow, as a share of the time line.
    pub fn stops(&self) -> f32 {
        self.clip()
            .map_or(1.0, |(m, clip)| m.moment(clip, m.stop) / PHASES)
    }

    /// What of the time line the game shows, from share to share.
    pub fn seen(&self) -> Vec<(f32, f32)> {
        let Some((m, clip)) = self.clip() else {
            return vec![(0.0, 1.0)];
        };
        let share = |t: f32| m.moment(clip, t) / PHASES;
        m.seen.iter().map(|(a, b)| (share(*a), share(*b))).collect()
    }

    /// The cursor put at a share of the time line.
    pub fn seek(&mut self, share: f32) {
        let share = share.clamp(0.0, 1.0);
        match self.clip() {
            Some(_) => self.seek_moment(share * PHASES),
            None => self.stand_at(share * self.held()),
        }
    }

    fn seek_moment(&mut self, moment: f32) {
        let on = self.keys().iter().find(|k| (k.t - moment).abs() < NEAR);
        let moment = on.map_or(moment, |k| k.t);
        let t = self
            .clip()
            .map(|(m, clip)| m.second(clip, moment).min(m.end));
        self.stand_at(t.unwrap_or(0.0));
    }

    pub(super) fn stand_at(&mut self, t: f32) {
        let (end, _) = self.long();
        (self.playing, self.after, self.rounds) = (false, 0.0, 0);
        self.t = t.clamp(0.0, end);
        if self.poses() {
            // (Keys stand on frames, and so does the hand that sets them.)
            let was = std::mem::replace(&mut self.t, 0.0);
            self.t = super::posed::on_frame(was).min(end);
            // (What a change ran into was said of the moment it was made in.)
            self.posing.lets_go();
        }
        // A cursor on one of the path's moments shows that one's numbers.
        self.key = self.nearest().unwrap_or(self.key);
    }

    /// Whether the cursor stands on this moment of the path: so near that no other has room
    /// there; or anywhere in the one pose that is held; or at the end of what the game shows,
    /// for a moment after it.
    fn stands_on(&self, k: &KeyRow) -> bool {
        let Some((m, clip)) = self.clip() else {
            return true;
        };
        let now = self.moment();
        let held = self.keys().len() == 1 && (k.t..=HELD_TO).contains(&now);
        let past = self.t >= m.end - 1e-4 && k.t > m.moment(clip, m.end);
        held || past || (k.t - hundredths(now)).abs() < APART - 1e-4
    }

    /// The moment of the path that the cursor stands on.
    fn nearest(&self) -> Option<usize> {
        let (keys, now) = (self.keys(), self.moment());
        let on = (0..keys.len()).filter(|i| self.stands_on(&keys[*i]));
        let off = |i: &usize| (keys[*i].t - now).abs();
        on.min_by(|a, b| off(a).total_cmp(&off(b)))
    }

    /// The moment whose numbers are shown and set: the one the cursor stands on (while they
    /// play, the one that was picked). None: it stands between two of them, the numbers are
    /// the path's there, and a change makes a moment of it.
    pub fn on_key(&self) -> Option<usize> {
        let picked = self.keys().get(self.key)?;
        let on = self.playing || self.after > 0.0 || self.stands_on(picked);
        on.then_some(self.key).or_else(|| self.nearest())
    }

    /// The cursor stands between two moments of a path, or beside them.
    pub fn between(&self) -> bool {
        !self.keys().is_empty() && self.on_key().is_none()
    }

    /// So many frames on, or back.
    pub fn step(&mut self, frames: i32) {
        if self.alone() {
            return self.step_acted(frames);
        }
        self.stand_at(self.t + frames as f32 * FRAME);
    }

    /// The next of the path's moments, or the one before.
    pub fn jump(&mut self, by: i32) {
        if self.alone() {
            return self.jump_acted(by);
        }
        if self.poses() {
            return self.jump_to_a_key(by);
        }
        let moment = self.moment();
        let keys = self.keys();
        let to = match by > 0 {
            true => keys.iter().position(|k| k.t > moment + NEAR),
            false => keys.iter().rposition(|k| k.t < moment - NEAR),
        };
        match (self.counts(), to) {
            (true, Some(i)) => self.pick(i),
            (true, None) => self.seek_moment(if by > 0 { PHASES } else { 0.0 }),
            _ => {}
        }
    }

    /// A moment of the path picked: its numbers shown, and the bodies in it.
    pub fn pick(&mut self, key: usize) {
        if let Some(t) = self.keys().get(key).map(|k| k.t) {
            self.key = key;
            self.seek_moment(t);
            self.key = key;
        }
    }

    pub fn play(&mut self) {
        if self.alone() {
            return self.play_acted();
        }
        self.playing = !self.playing;
        if self.poses() && !self.playing {
            // (One held pose is set where it begins: stopped in the middle of a breath, the next
            // drag would make a second key of it that nobody asked for.)
            let held = self.own_keys().len() < 2 && !self.moves_by_hand();
            return self.stand_at(if held { 0.0 } else { self.t });
        }
        if self.moves_by_hand() {
            self.from = self.t;
            return self.starts_by_hand();
        }
        if !self.playing && self.after <= 0.0 {
            // (Where it was stopped is where the numbers are of.)
            return self.stand_at(self.t);
        }
        if self.playing {
            let (_, stop) = self.long();
            self.from = self.t;
            // (From the start, unless it was stopped on its way.)
            if self.t >= stop - FRAME || self.after > 0.0 {
                self.t = 0.0;
            }
            self.after = 0.0;
        }
    }

    /// The clock, and what is played by it.
    pub fn tick(&mut self, dt: f32) {
        self.now += dt;
        self.look_for_takes(self.now);
        self.look_for_film();
        self.look_for_leaps();
        self.look_for_today();
        self.hear(dt);
        if self.alone() {
            return self.act_on(dt);
        }
        if !self.playing {
            return;
        }
        if self.moves_by_hand() {
            return self.goes_on_by_hand(dt * self.speed);
        }
        let (_, stop) = self.long();
        let on = self.t + self.after + dt * self.speed;
        (self.t, self.after) = (on.min(stop), (on - stop).max(0.0));
        let round =
            self.poses() || self.strikes().is_none() && self.witness.is_none() && !self.ends();
        if round && self.looped {
            // (What is over the round is of the next one: no frame is dropped at the seam.)
            self.t = if stop > 0.0 { on.rem_euclid(stop) } else { 0.0 };
            self.rounds += u32::from(on >= stop);
            self.after = 0.0;
            return;
        }
        let rest = if (self.strikes().is_some() || self.ends()) && !self.poses() {
            AFTER
        } else {
            0.0
        };
        if self.after <= rest {
            return;
        }
        (self.t, self.after) = (0.0, 0.0);
        if !self.looped {
            self.stand_at(self.from);
        }
    }
}

/// The numbers.
impl Desk {
    fn nums(&self) -> Option<Nums> {
        self.hold_row()?;
        Some(match self.what {
            What::Fist => return None,
            What::Carry | What::Guard | What::Does(_) => Nums::of_stance(self.stance_here()?),
            What::Blow(_) => match self.on_key() {
                Some(key) => Nums::of_key(self.keys().get(key)?),
                None => Nums::of_key(&self.row_here()?),
            },
        })
    }

    /// The numbers the file has for the row that is shown; of a movement, each moment's.
    fn nums_saved(&self) -> Vec<Nums> {
        let saved = &self.table.saved;
        let stance = match self.what {
            What::Fist => None,
            What::Carry | What::Guard | What::Does(_) => {
                self.stood().and_then(|guard| self.stance_saved(guard))
            }
            What::Blow(_) => {
                let row = self.strikes().and_then(|m| saved.blows.get(&m.name));
                return row.map_or(Vec::new(), |b| b.keys.iter().map(Nums::of_key).collect());
            }
        };
        stance.map(Nums::of_stance).into_iter().collect()
    }

    /// A number of a row as it is shown.
    fn shown_of(&self, n: &Nums, param: Param) -> Option<f32> {
        let a = self.angles(n);
        Some(match param {
            Param::When => n.t,
            Param::Forward => n.at[0] * 100.0,
            Param::Outward => n.at[1] * 100.0,
            Param::Up => n.at[2] * 100.0,
            Param::PointUp => a.up,
            Param::PointOut => a.out,
            Param::Edge => n.edge.map(|_| a.roll)?,
            Param::Turn => n.turn,
            Param::Lean => n.lean,
            Param::Slide => n.slide * 100.0,
            _ => return None,
        })
    }

    /// The row as the file has it, where every number is put back to what is written there
    /// (as near as a field shows it): an angle goes to a vector and back a hair beside it.
    fn put_back(&self, n: Nums) -> Nums {
        let near = |param: Param, was: &Nums| {
            let most = if param == Param::When { 4e-3 } else { 0.05 };
            match (self.shown_of(was, param), self.shown_of(&n, param)) {
                (Some(a), Some(b)) => (a - b).abs() < most,
                (a, b) => a.is_none() && b.is_none(),
            }
        };
        let same = |was: &Nums| self.params().iter().all(|p| near(*p, was));
        self.nums_saved().into_iter().find(same).unwrap_or(n)
    }

    fn put(&mut self, n: Nums) {
        let (what, key) = (self.what, self.key);
        if let What::Blow(i) = what {
            let name = self.moves.get(i).map(|m| m.name.clone());
            let row = name.and_then(|n| self.table.rows.blows.get_mut(&n));
            if let Some(k) = row.and_then(|b| b.keys.get_mut(key)) {
                *k = KeyRow {
                    t: n.t,
                    at: n.at,
                    to: n.to,
                    edge: n.edge,
                    turn: n.turn,
                    lean: n.lean,
                    slide: n.slide,
                };
            }
            return;
        }
        let guard = self.stood() == Some(true);
        if let Some(s) = self.stance_mut(guard) {
            (s.at, s.to, s.edge, s.turn) = (n.at, n.to, n.edge, n.turn);
        }
    }

    fn angles(&self, n: &Nums) -> Angles {
        let of = (n.to, n.edge);
        if let Some(kept) = self.angles.filter(|a| a.of == of) {
            return kept;
        }
        let (up, out) = angles::angles_of(Vec3::from(n.to));
        let roll = n
            .edge
            .map_or(0.0, |e| angles::roll_of(up, out, Vec3::from(e)));
        Angles { of, up, out, roll }
    }

    /// A number as it is shown; none where the row has it not (an edge left to the wrist).
    pub fn get(&self, param: Param) -> Option<f32> {
        if param.is_the_skill_s() {
            return self.get_of_skill(param);
        }
        if param.is_a_joint_s() {
            return self.get_of_joint(param);
        }
        if let Some(left) = param.is_a_place() {
            return self.get_of_place(left);
        }
        if param == Param::Rolled {
            return self.get_of_roll();
        }
        if param.is_the_fist_s() {
            let (hold, row) = (self.hold_row()?, self.prop_row()?);
            let butt = self.ends_of_it().0;
            return Some(match param {
                Param::Along => (along(row.palm) - butt) * CM,
                Param::Second => (along(row.palm) + row.second?.pair().0 - butt) * CM,
                Param::Round => row.radius * 2.0 * CM,
                Param::Apart => hold.second.as_ref()?.apart * 100.0,
                Param::FistTurn => hold.turn,
                _ => hold.roll,
            });
        }
        self.shown_of(&self.nums()?, param)
    }

    /// A number set, within what the table allows; the bodies stand in the moment it is of.
    pub fn set(&mut self, param: Param, value: f32) {
        let (lo, hi) = self.range(param);
        let value = value.clamp(lo, hi);
        if !value.is_finite() || self.get(param).is_none_or(|v| (v - value).abs() < 5e-4) {
            return;
        }
        self.param = param;
        if param.is_the_skill_s() {
            return self.set_of_skill(param, value);
        }
        if param.is_a_joint_s() {
            return self.set_of_joint(param, value);
        }
        if let Some(left) = param.is_a_place() {
            return self.set_of_place(param, left, value);
        }
        if param == Param::Rolled {
            return self.set_of_roll(value);
        }
        // (A pull goes on in the moment that it made, and what was said of that stays.)
        let run = self.goes_on_with(param);
        if let Err(why) = self.takes_a_change(param) {
            return self.say(why, true);
        }
        let made = match self.between() {
            true => match self.moment_for(param) {
                Ok(words) => Some(words),
                Err(why) => return self.say(why, true),
            },
            false => (self.made.take()).filter(|words| run && self.said.0 == *words),
        };
        self.remember(param);
        if param.is_the_fist_s() {
            self.set_fist(param, value);
            self.fist_back(param);
            self.changed();
            return self.tell_refused();
        }
        let Some(mut n) = self.nums() else { return };
        let mut a = self.angles(&n);
        match param {
            Param::When => n.t = (value * 100.0).round() / 100.0,
            Param::Forward => n.at[0] = tidy(value / 100.0),
            Param::Outward => n.at[1] = tidy(value / 100.0),
            Param::Up => n.at[2] = tidy(value / 100.0),
            Param::PointUp => a.up = value,
            Param::PointOut => a.out = value,
            Param::Edge => a.roll = value,
            Param::Turn => n.turn = tidy(value),
            Param::Lean => n.lean = tidy(value),
            Param::Slide => n.slide = tidy(value / 100.0),
            _ => {}
        }
        if let Param::PointUp | Param::PointOut = param {
            n.to = angles::kept(angles::to_of(a.up, a.out));
        }
        if let (Param::PointUp | Param::PointOut | Param::Edge, Some(_)) = (param, n.edge) {
            n.edge = Some(angles::kept(angles::edge_of(a.up, a.out, a.roll)));
        }
        a.of = (n.to, n.edge);
        self.angles = Some(a);
        self.put(self.put_back(n));
        self.changed();
        if !self.keys().is_empty() {
            self.pick(self.key);
        }
        if let Some(words) = made {
            self.say(words.clone(), false);
            self.made = Some(words);
        }
    }

    /// Whether there is a moment at the cursor for this number, or room to make one; else why not.
    fn takes_a_change(&self, param: Param) -> Result<(), String> {
        match self.between() {
            false => Ok(()),
            true if param.is_the_skill_s() => Ok(()),
            true if param == Param::When => Err(NONE_HERE.into()),
            true => self.room().map(|_| ()),
        }
    }

    /// A number is changed between two moments: a moment is made where the cursor stands, with
    /// the numbers the path has there, and the change is that one's. What is said of it, or why
    /// there is none.
    fn moment_for(&mut self, param: Param) -> Result<String, String> {
        let was = self.keys().len();
        let (at, _) = self.put_in()?;
        self.key = at;
        self.last = Some((param, self.what, at, self.now));
        let t = self.keys().get(at).map_or(0.0, |k| k.t);
        Ok(format!(
            "A moment is made at {t:.2}, where the cursor stands, and your change is in it: the \
             {was} that were there are as they were"
        ))
    }

    /// A number of the grip in the fist: the weapon's own row's, or its hold's.
    fn set_fist(&mut self, param: Param, value: f32) {
        let place = value / CM + self.ends_of_it().0;
        let hold = self.table.rows.holds.get_mut(&self.hold);
        let row = self.table.rows.props.get_mut(&self.weapon);
        let (Some(hold), Some(row)) = (hold, row) else {
            return;
        };
        match param {
            Param::Along => {
                // (The table counts the second hand from the first: it stays where it is.)
                let was = along(row.palm);
                row.palm = moved(row.palm, place);
                let by = along(row.palm) - was;
                if let Some(second) = row.second {
                    row.second = moved(row.second, second.pair().0 - by);
                }
            }
            Param::Second => row.second = moved(row.second, place - along(row.palm)),
            Param::Round => row.radius = tidy(value / CM * 0.5),
            Param::Apart => {
                if let Some(second) = &mut hold.second {
                    second.apart = tidy(value / 100.0);
                }
            }
            Param::FistTurn => hold.turn = tidy(value),
            _ => hold.roll = tidy(value),
        }
    }

    /// A number of the grip in the fist put back to what the file has is the file's again.
    fn fist_back(&mut self, param: Param) {
        let saved = &self.table.saved;
        let was = (saved.holds.get(&self.hold), saved.props.get(&self.weapon));
        let hold = self.table.rows.holds.get_mut(&self.hold);
        let row = self.table.rows.props.get_mut(&self.weapon);
        let ((Some(was_hold), Some(was)), Some(hold), Some(row)) = (was, hold, row) else {
            return;
        };
        let near = |a: f32, b: f32| (a - b).abs() * CM < 0.05;
        let off = |r: &PropRow| (along(r.palm), r.second.map_or(0.0, |s| s.pair().0));
        let ((palm, second), (palm_was, second_was)) = (off(row), off(was));
        match param {
            Param::Along | Param::Second => {
                if near(palm, palm_was) {
                    row.palm = was.palm;
                    if near(second, second_was) {
                        row.second = was.second;
                    }
                }
            }
            Param::Round if (row.radius - was.radius).abs() * 2.0 * CM < 0.05 => {
                row.radius = was.radius;
            }
            Param::FistTurn if (hold.turn - was_hold.turn).abs() < 0.05 => {
                hold.turn = was_hold.turn;
            }
            Param::FistRoll if (hold.roll - was_hold.roll).abs() < 0.05 => {
                hold.roll = was_hold.roll;
            }
            _ => {}
        }
    }

    /// The ends of a number's slider: a place along the weapon has the weapon's own.
    pub fn whole(&self, param: Param) -> (f32, f32) {
        match param {
            Param::Along | Param::Second | Param::RightAt | Param::LeftAt => {
                let (butt, head) = self.ends_of_it();
                (0.0, (head - butt) * CM)
            }
            _ if param.is_the_skill_s() => self.whole_of_skill(param),
            _ => param.shown().range,
        }
    }

    /// The ends a number has now: its slider's, and what the table's own rules leave of them.
    /// Where they leave nothing (moments that stand as near as they may on both sides), the
    /// number stays what it is.
    pub fn range(&self, param: Param) -> (f32, f32) {
        if param == Param::Rolled {
            // (Its slider has one turn each way; written by hand it may be several.)
            return (-super::posed::ROLLS, super::posed::ROLLS);
        }
        let (lo, hi) = self.left_of(param);
        match (lo <= hi, self.get(param)) {
            (true, _) => (lo, hi),
            (false, now) => now.map_or((lo, lo), |v| (v, v)),
        }
    }

    fn left_of(&self, param: Param) -> (f32, f32) {
        let whole = self.whole(param);
        let within = |lo: f32, hi: f32| (whole.0.max(lo), whole.1.min(hi));
        if param == Param::Along {
            // (gm-content's: a palm within 64 units of the model's origin.)
            let butt = self.ends_of_it().0;
            return within((-64.0 - butt) * CM, (64.0 - butt) * CM);
        }
        let Some(n) = self.nums().filter(|_| !param.is_of_a_pose()) else {
            return whole;
        };
        let blow = self.strikes().is_some();
        let axis = match param {
            Param::Forward => 0,
            Param::Outward => 1,
            Param::Up => 2,
            Param::Turn if !blow => return within(-60.0, 60.0),
            Param::When => {
                let keys = self.keys();
                let before = self.key.checked_sub(1).and_then(|k| keys.get(k));
                let after = keys.get(self.key + 1);
                return within(
                    before.map_or(whole.0, |k| hundredths(k.t + APART)),
                    after.map_or(whole.1, |k| hundredths(k.t - APART)),
                );
            }
            _ => return whole,
        };
        // (The fist is within the arm's reach: gm-content's own rule, a hair inside it.)
        let reach = if blow { 1.299f32 } else { 1.199 };
        let others = Vec3::from(n.at).length_squared() - n.at[axis] * n.at[axis];
        let most = (reach * reach - others).max(0.0).sqrt() * 100.0;
        within(-most, most)
    }

    /// The number the keys are on changed by so many of its steps.
    pub fn nudge(&mut self, param: Param, steps: f32) {
        self.param = param;
        let step = param.shown().step;
        if let Err(why) = self.takes_a_change(param) {
            return self.say(why, true);
        }
        if let Some(v) = self.get(param) {
            // (Onto the steps: 48.3 goes to 49 and to 48.)
            let on = v / step;
            // (What is shown as a whole one is one: 46.04 is seen as 46.)
            let near = if step >= 1.0 { 0.05 / step } else { 0.01 };
            let whole = (on - on.round()).abs() < near;
            let next = match (whole, steps > 0.0) {
                (true, _) => on.round() + steps,
                (false, true) => on.floor() + steps,
                (false, false) => on.ceil() + steps,
            };
            self.set(param, next * step);
            let stays = self.get(param).is_some_and(|now| (now - v).abs() < 5e-4);
            // (A hand at the other one: the next step is past it.)
            let left = param.is_a_place().filter(|_| stays);
            if left.is_some_and(|left| self.step_past(param, left, steps.signum())) {
                return;
            }
            if stays {
                self.say("That is as far as it goes here", true);
            }
        } else if param == Param::Edge {
            self.say(
                "The edge is left to the wrist: press its button to set it",
                true,
            );
        }
    }

    /// Another number for the keys.
    pub fn next_param(&mut self, by: i32) {
        let all = self.params();
        if all.is_empty() {
            return;
        }
        let at = all.iter().position(|p| *p == self.param).unwrap_or(0) as i32;
        self.param = all[(at + by).rem_euclid(all.len() as i32) as usize];
    }

    /// Whether a change of this number is the last one going on: a run of small steps.
    fn goes_on_with(&self, param: Param) -> bool {
        let of = self.param_of();
        (self.last).is_some_and(|(p, what, key, at)| {
            let same = (p, what, key) == (param, self.what, of);
            same && (self.pulled || self.now - at < RUN)
        })
    }

    /// The rows before a change kept for the undo; not again within a run of small steps.
    pub(super) fn remember(&mut self, param: Param) {
        if !self.goes_on_with(param) {
            self.keep();
        }
        self.last = Some((param, self.what, self.param_of(), self.now));
    }

    /// Of which row's moment, or of which joint, the numbers are.
    fn param_of(&self) -> usize {
        let joint = self.posing.joint.filter(|_| self.poses());
        let joint = joint.and_then(|j| Joint::ALL.iter().position(|a| *a == j));
        joint.unwrap_or(self.key)
    }

    /// The last step of the undo taken off again, as if it had not been.
    pub(super) fn not_kept(&mut self, redo: Vec<Rows>) {
        self.undo.pop();
        self.redo = redo;
    }

    /// The rows as they are kept for the undo; what could be done again until now.
    pub(super) fn keep(&mut self) -> Vec<Rows> {
        let redo = std::mem::take(&mut self.redo);
        if self.undo.len() >= UNDOS {
            self.undo.remove(0);
        }
        self.undo.push(self.table.rows.clone());
        self.last = None;
        redo
    }

    /// The hand let go of a slider: what comes next is a step of its own.
    pub fn let_go(&mut self) {
        self.last = None;
    }

    pub fn say(&mut self, words: impl Into<String>, bad: bool) {
        self.said = (words.into(), bad);
    }

    /// The window is asked to close: whether it does. With something unsaved it does once
    /// the question stands on the screen, and a change, a save or a press takes it off again.
    pub fn closes(&mut self) -> bool {
        if !self.table.changed() || self.said.0 == UNSAVED {
            return true;
        }
        self.say(UNSAVED, true);
        false
    }

    /// The mouse was pressed after the window was asked to close: it asks anew. (No key
    /// does this: Alt+F4 begins with one.)
    pub fn goes_on(&mut self) {
        if self.said.0 == UNSAVED {
            self.say("", false);
        }
    }

    pub(super) fn changed(&mut self) {
        self.said = Default::default();
        (self.saves, self.answer) = (None, None);
        self.posing.lets_go();
        // (What is changed is his: it is seen.)
        self.put_against(false);
        self.lay_now();
        self.stale();
    }

    pub(super) fn lay_now(&mut self) {
        let now = skills::laid(&self.game_abilities, &self.table.rows.skills);
        let retimed = now != self.abilities;
        // (The bodies stay in the moment they are in, whatever second it comes to.)
        let moment = self.clip().map(|_| self.moment()).filter(|_| retimed);
        self.abilities = now;
        self.wrong = lay(
            &mut self.set,
            &self.table,
            &self.table.rows,
            &self.abilities,
        );
        self.build.stale();
        self.actions.borrow_mut().clear();
        self.today = None;
        self.lay_poses();
        if retimed {
            self.list();
        }
        if let (Some(moment), Some((m, clip))) = (moment, self.clip()) {
            self.t = m.second(clip, moment).min(m.end);
        }
    }

    pub fn undoes(&self) -> (bool, bool) {
        (!self.undo.is_empty(), !self.redo.is_empty())
    }

    pub fn undo(&mut self, forward: bool) {
        let from = if forward {
            &mut self.redo
        } else {
            &mut self.undo
        };
        let Some(rows) = from.pop() else {
            let words = ["Nothing to undo", "Nothing to do again"][usize::from(forward)];
            return self.say(words, false);
        };
        let name = |desk: &Desk| desk.strikes().map(|m| m.name.clone());
        let (moment, many, named) = (self.moment(), self.keys().len(), name(self));
        let was = std::mem::replace(&mut self.table.rows, rows);
        let row = self.differs(&was);
        let tables = Rows {
            poses: was.poses.clone(),
            ..self.table.rows.clone()
        };
        let same = tables == was;
        if forward {
            self.undo.push(was);
        } else {
            self.redo.push(was);
        }
        self.last = None;
        // (By the list as it still is: laying the rows may make it anew.)
        let player = self.player();
        // (A pose alone came back: the tables are as they were, and the build is not asked again.)
        match same {
            true => self.posed_anew(),
            false => self.changed(),
        }
        self.list();
        // (What is on the screen stays there, unless what came back is another row's.)
        if let What::Blow(_) = self.what {
            let i = player.and_then(|p| self.place_of(&p));
            self.what = What::Blow(i.unwrap_or(usize::MAX));
        }
        if let Some(row) = &row {
            self.show(row);
        }
        let same_row = named.is_some() && named == name(self);
        if matches!(self.what, What::Blow(_)) && self.strikes().is_none() {
            self.set_what(What::Carry);
        }
        if self.poses() {
            self.stand_at(self.t);
        }
        // (A moment that came or went: the cursor stays where it is, in the same picture.)
        match self.keys().len() {
            0 => {}
            now if same_row && now.abs_diff(many) > 0 => self.seek_moment(moment),
            now => self.pick(self.key.min(now - 1)),
        }
        let what = row.map_or(String::new(), |r| format!(": {}", self.words_of_row(&r)));
        let done = if forward { "Done again" } else { "Undone" };
        self.say(format!("{done}{what}"), false);
    }

    /// The edge set by hand from here on, where it was left to the wrist: from where it is
    /// drawn now, at every moment of a blow (a path names its edge everywhere or nowhere).
    pub fn take_edge(&mut self) {
        if self.get(Param::Edge).is_some() || self.nums().is_none() {
            return;
        }
        self.keep();
        let (what, key, t) = (self.what, self.key, self.t);
        let body = self.three[1];
        let drawn = |desk: &Desk| {
            let d = desk.scene(false).pose(&desk.bodies[body], desk.t, 0.0);
            Some(angles::kept(d.edge.normalize_or(Vec3::Z)))
        };
        if let What::Blow(i) = what {
            let edges: Vec<_> = (0..self.keys().len())
                .map(|k| {
                    self.pick(k);
                    drawn(self)
                })
                .collect();
            let name = self.moves.get(i).map(|m| m.name.clone());
            if let Some(row) = name.and_then(|n| self.table.rows.blows.get_mut(&n)) {
                row.keys.iter_mut().zip(edges).for_each(|(k, e)| k.edge = e);
            }
        } else if let Some(n) = self.nums() {
            let edge = drawn(self);
            self.put(Nums { edge, ..n });
        }
        (self.key, self.t, self.param) = (key, t, Param::Edge);
        self.changed();
        if let What::Blow(_) = what {
            let whose = super::panel::words_of(&self.shown()[1].key);
            self.say(
                format!(
                    "The edge is taken as the {whose} has it, at every moment: the other two turn \
                     to it"
                ),
                false,
            );
        }
    }

    /// The edge handed back to the wrist, at every moment of a blow: whether it was taken
    /// just now or is in the file.
    pub fn give_edge(&mut self) {
        let Some(n) = self.nums().filter(|n| n.edge.is_some()) else {
            return;
        };
        self.keep();
        self.param = Param::Edge;
        let name = self.strikes().map(|m| m.name.clone());
        match name.and_then(|name| self.table.rows.blows.get_mut(&name)) {
            Some(row) => row.keys.iter_mut().for_each(|k| k.edge = None),
            None => self.put(Nums { edge: None, ..n }),
        }
        self.changed();
        let words = match self.strikes() {
            Some(_) => "The edge is left to the wrist again, at every moment of the blow",
            None => "The edge is left to the wrist again",
        };
        self.say(words, false);
    }

    /// The path where the cursor stands, as a moment of the table.
    fn row_here(&self) -> Option<KeyRow> {
        let t = hundredths(self.moment());
        let edged = self.keys().iter().any(|k| k.edge.is_some());
        let path = self.set.blows.get(self.strikes()?.path?)?;
        let grip = self.set.grip_of(&self.arms.right)?;
        let both = grip.second.is_some();
        let led = path.at(t, both, grip.stance.as_ref(), self.shoulder())?;
        let unit = |v: Vec3| angles::kept(v.normalize_or(Vec3::X));
        Some(KeyRow {
            t,
            // (Between two moments the way can bulge out over what the table allows a moment.)
            at: angles::kept(led.stance.at.clamp_length_max(1.299)),
            to: unit(led.stance.to),
            edge: edged.then(|| unit(led.stance.edge)),
            turn: tidy(led.stance.turn),
            lean: tidy(led.lean),
            slide: tidy(led.slide),
        })
    }

    /// Where among the moments one more would stand at the cursor; or why there is no room.
    fn room(&self) -> Result<usize, String> {
        let moment = hundredths(self.moment());
        let keys = self.keys();
        if keys.is_empty() {
            return Err(NO_BLOW.into());
        }
        let taken = keys
            .iter()
            .position(|k| (k.t - moment).abs() < APART - 1e-4);
        if let Some(i) = taken {
            return Err(format!(
                "Moment {} stands here already, and the numbers at the right are its: move the \
                 cursor to where you want another",
                i + 1
            ));
        }
        if !(APART..=PHASES - APART).contains(&moment) {
            return Err(format!(
                "Here it is in the {}'s carry, where every movement begins and ends: set that on \
                 its stand in the list, or move the cursor in from the end",
                super::panel::words_of(&self.weapon)
            ));
        }
        if keys.len() >= MOST {
            return Err(format!(
                "A movement has {MOST} moments at the most: take one out first"
            ));
        }
        Ok(keys.partition_point(|k| k.t < moment))
    }

    /// A moment put in where the cursor stands, with the numbers the path has there: its place,
    /// and whether the one pose that was held got its end as another.
    fn put_in(&mut self) -> Result<(usize, bool), String> {
        let at = self.room()?;
        let moment = hundredths(self.moment());
        let name = self.strikes().map(|m| m.name.clone()).ok_or(NO_BLOW)?;
        let keys = self.keys();
        // A held pose that gets a second moment: the one it was held to is a moment too, and
        // nothing moves for it.
        let held = match keys {
            [one] if one.t < HELD_TO && (moment - HELD_TO).abs() >= APART => Some(KeyRow {
                t: HELD_TO,
                ..one.clone()
            }),
            _ => None,
        };
        let row = self
            .row_here()
            .ok_or("This blow has no way to put a moment into")?;
        self.keep();
        let ends = held.is_some();
        if let Some(blow) = self.table.rows.blows.get_mut(&name) {
            blow.keys.insert(at, row);
            if let Some(held) = held {
                let to = blow.keys.partition_point(|k| k.t < HELD_TO);
                blow.keys.insert(to, held);
            }
        }
        let at = self.keys().iter().position(|k| k.t == moment).unwrap_or(at);
        Ok((at, ends))
    }

    /// *Add here*.
    pub fn add(&mut self) {
        if self.poses() {
            return self.add_key();
        }
        let (at, ends) = match self.put_in() {
            Ok(done) => done,
            Err(why) => return self.say(why, true),
        };
        self.changed();
        self.pick(at);
        self.say(
            match ends {
                true => "It was one pose, held to 2.00: that is a moment of its own now",
                false => {
                    "A moment put in: the weapon's way just before and after it may shift a little"
                }
            },
            false,
        );
    }

    pub(super) fn shoulder(&self) -> f32 {
        self.shown()[1].rig().shoulder()
    }

    /// The picked moment taken out.
    pub fn remove(&mut self) {
        if self.poses() {
            return self.take_key_out();
        }
        let Some(name) = self.strikes().map(|m| m.name.clone()) else {
            return self.say(NO_BLOW, true);
        };
        if self.keys().len() <= 1 {
            self.said = ("A movement keeps one moment at the least".into(), true);
            return;
        }
        let Some(key) = self.on_key() else {
            return self.say(NONE_HERE, true);
        };
        self.keep();
        if let Some(blow) = self.table.rows.blows.get_mut(&name) {
            blow.keys.remove(key);
        }
        self.changed();
        self.pick(key.min(self.keys().len() - 1));
    }

    /// The rows into the files, whatever the build says of them; and then what it says.
    pub fn save(&mut self) {
        let kinds = Kinds::of(&self.table.changes());
        let poses = self.save_poses();
        // (What a pose that could not be written says is said last: the tables are saved anyway.)
        let rows = self.changes();
        let saved = self.table.save();
        self.lay_poses();
        if let Some(w) = &mut self.witness {
            w.stale = true;
        }
        // (Some of it may be in a file though not all of it is.)
        lay(
            &mut self.saved,
            &self.table,
            &self.table.saved,
            &self.abilities,
        );
        let path = self.table.path().display();
        let who = self.table.anims_path().display();
        // (That one is there only where a skill has numbers of his.)
        let skills = self.table.skills_path().file_name().unwrap_or_default();
        let path = match self.table.rows.skills.is_empty() {
            true => path.to_string(),
            false => format!("{path} and {}", skills.to_string_lossy()),
        };
        self.answer = match (&saved, &poses) {
            (Err(why), _) | (_, Some((why, true))) => Some(Answer::Not(why.clone())),
            (Ok((_, Saved::Nothing)), None) => self.answer.take(),
            (Ok((_, Saved::Beside)), _) => {
                let file = self.table.path().file_name().unwrap_or_default();
                Some(Answer::Beside(file.to_string_lossy().into_owned()))
            }
            _ => Some(Answer::Saved(kinds)),
        };
        let (words, bad) = match saved {
            Ok((_, Saved::Nothing)) => {
                let (words, bad) = poses.unwrap_or(("Nothing to save".into(), false));
                return self.say(words, bad);
            }
            Err(e) => {
                log::error!("not saved: {e}");
                return self.say(format!("Not saved: {e}"), true);
            }
            Ok((_, Saved::There)) => (format!("Saved {rows} in {path}"), false),
            Ok((_, Saved::Anew)) => {
                let words = format!("Saved. The table was gone: it is written anew, whole, {path}");
                (words, false)
            }
            Ok((_, Saved::Beside)) => {
                let words = format!(
                    "Saved beside it: somebody else changed the table meanwhile and theirs is left. \
                     Yours goes on in {path} and {who}"
                );
                (words, true)
            }
        };
        let (words, bad) = match poses {
            Some((said, wrong)) => (format!("{said}. {words}"), bad || wrong),
            None => (words, bad),
        };
        log::info!("{words}");
        self.saves = Some((words.clone(), bad, words.clone()));
        self.said = (words, bad);
        self.ask_the_build();
        self.saved_is_answered();
    }

    /// The build's word on what was saved said behind it, once it is there. What was said since
    /// is not taken off the screen (the word itself stands on it as long as it holds).
    pub(super) fn saved_is_answered(&mut self) {
        let Some((words, bad, now)) = self.saves.take() else {
            return;
        };
        if self.said.0 != now {
            return;
        }
        let ((verdict, news), beside) = (self.says_the_build(), self.says_beside());
        let (beside, more) = beside.map_or((String::new(), News::Good), |(b, news)| {
            (format!(". {b}"), news)
        });
        let waits = self.build.answers() && self.build.asks();
        self.said = match (news, more) {
            // (A refusal is said as soon as it is known, whatever is counted still. What it is
            // stands in the line over this one.)
            (News::Bad, _) if self.build.answers() => {
                let words = format!("{words}. The line above says what the game would refuse");
                (words, true)
            }
            _ if waits => (format!("{words}. {verdict}{beside}"), bad),
            (_, News::Bad) => (
                format!("{words}. The line above says what is wrong that no build checks"),
                true,
            ),
            // (What is not as it should be is said once, in the line over this one.)
            _ if self.too_near().is_some() => (words.clone(), bad),
            // (A save that nobody could look at is no good news.)
            _ => (format!("{words}. {verdict}"), bad || !self.build.answers()),
        };
        match waits {
            true => self.saves = Some((words, bad, self.said.0.clone())),
            false => log::info!("{}", self.said.0),
        }
    }

    /// The colour of what was last said: a save is good news once the build takes it.
    pub fn said_news(&self) -> News {
        match (self.said.1, &self.saves) {
            (true, _) => News::Bad,
            (_, Some(_)) => News::Waits,
            _ => News::Good,
        }
    }
}

/// The one `by` places after `now` in a list, round its ends.
fn around(list: &[String], now: &str, by: i32) -> Option<String> {
    let at = list.iter().position(|k| k == now)? as i32;
    let at = (at + by).rem_euclid(list.len() as i32);
    list.get(at as usize).cloned()
}
