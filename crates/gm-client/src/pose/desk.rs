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
use super::angles;
use super::bodies::{Arms, Body, CM, Doing, Marks, Scene};
use super::filmed::Showing;
use super::joints::Joint;
use super::moves::{Ability, Asked, Hands, Move};
use super::plays::{Kind, Player, Who, nobody};
use super::posing::Posing;
use super::skills::{self, Shared, TICK};
use super::table::{Rows, Saved, Table, tidy};
use super::take::Takes;
use super::verdict::{Build, News};

/// What of a weapon is set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Fist,
    Carry,
    Guard,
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
        }
    }
}

impl Param {
    /// Its name in a sentence: without the unit some have behind it.
    pub fn name(self) -> &'static str {
        let words = self.shown().words;
        words.strip_suffix(", cm").unwrap_or(words)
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
const NO_BLOW: &str =
    "Only a movement of the table has moments: a recorded one, a carry and a guard have none";

/// What is wrong with the hands of a grip, the second's or not.
type OffHands = Vec<(bool, OffMesh)>;

pub struct Desk {
    pub table: Table,
    /// The bundle's clips with the rows as they are, and as the file has them.
    pub(super) set: ClipSet,
    saved: ClipSet,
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
    after: f32,
    /// Where it was begun to be played from.
    from: f32,
    pub playing: bool,
    pub looped: bool,
    pub speed: f32,
    pub(super) undo: Vec<Rows>,
    redo: Vec<Rows>,
    /// The number last changed, of which row, and when: what goes on is one step.
    last: Option<(Param, What, usize, f32)>,
    /// The mouse's button is down: whatever it pulls is one step, however slowly.
    pub pulled: bool,
    /// Seconds since the bench opened.
    now: f32,
    angles: Option<Angles>,
    pub marks: Marks,
    /// The game's build, asked what it says of the rows as they are.
    pub(super) build: Build,
    /// What a save said, that waits for the build's word on it; and what of that is said now.
    saves: Option<(String, bool, String)>,
    /// What was found wrong with a weapon's grip on its mesh, and for which grip.
    pub(super) off: RefCell<BTreeMap<String, (Grip, OffHands)>>,
    /// The rows that nothing can be played by, and why.
    pub(super) wrong: Vec<String>,
    /// What the bench last said, and whether it is bad news.
    pub said: (String, bool),
    /// The takes beside the tables, and the one that is open.
    pub takes: Takes,
    pub(super) showing: Option<Showing>,
    /// The take of his whole body that is played in the place of all that, and on which body.
    pub(super) acted: Option<Acted>,
    pub(super) actor: Option<usize>,
    /// The weapons' own poses on the screen, and the hand on their points.
    pub posing: Posing,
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
            playing: false,
            looped: true,
            speed: 1.0,
            undo: Vec::new(),
            redo: Vec::new(),
            last: None,
            pulled: false,
            now: 0.0,
            angles: None,
            marks: Marks::default(),
            build,
            saves: None,
            off: RefCell::default(),
            wrong,
            said: (String::new(), false),
            takes: Takes::default(),
            showing: None,
            acted: None,
            actor: None,
            posing: Posing::default(),
            table,
        };
        desk.takes.look(desk.table.path(), 0.0);
        desk.lay_poses();
        let holds = desk.holds();
        let begin = holds.iter().find(|h| *h == "hafted").or(holds.first());
        let begin = begin.ok_or("the table has no hold with a weapon of this content")?;
        desk.take_hold(&begin.clone());
        desk.set_what(What::Blow(0));
        // (The build is asked of the table as it opens.)
        desk.build.stale();
        let mut words = desk.table.mended.clone();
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

    /// The next of the holds, or of the hold's weapons, `by` places on.
    pub fn next_hold(&mut self, by: i32) {
        let holds = self.holds();
        if let Some(hold) = around(&holds, &self.hold, by) {
            self.take_hold(&hold);
        }
    }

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
        // (What the left arm wears is carried beside a weapon of its own.)
        let beside = match self.hold.as_str() {
            "shield" => Some("sword"),
            "focus" => Some("wand"),
            _ => None,
        };
        self.arms = Arms {
            right: beside.unwrap_or(weapon).to_string(),
            off: beside.map(|_| weapon.to_string()),
        };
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
        let of = |key: &str| self.set.hold_of(key);
        Asked {
            set: &self.set,
            names,
            abilities: &self.abilities,
            weapon: &self.weapon,
            hold: &self.hold,
            hands: (
                of(&self.arms.right),
                self.arms.off.as_deref().map_or(hold::EMPTY, of),
            ),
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
        if self.what != what {
            self.posing.leaves();
        }
        self.what = what;
        (self.playing, self.after, self.t, self.key) = (false, 0.0, 0.0, 0);
        // (Some holds are carried by the body's own pose where it stands: a wand, a book.
        // Their carry is seen on the move.)
        let row = self.stance_row(false);
        let stands = row.is_none_or(|s| {
            let idle = |names: &Vec<String>| names.iter().any(|n| n == "idle");
            s.states.as_ref().is_none_or(idle)
        });
        let must = !stands && matches!(what, What::Fist | What::Carry);
        if must && !self.running {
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
        let row = self
            .strikes()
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
            _ if self.poses() => self.joint_params(),
            // (What has no guard of its hold is guarded with by the game's rule.)
            What::Guard if self.stance_row(true).is_none() => &[],
            What::Carry | What::Guard => &Param::STANCE,
            What::Blow(_) if self.sets_speed() => self.speed_params(),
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

    pub fn run(&mut self, running: bool) {
        (self.running, self.moved) = (running, false);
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
        let game = self.game_scene().filter(|_| !saved && self.is_against());
        let scene = game.unwrap_or_else(|| self.scene(saved));
        self.shown().map(|b| scene.pose(b, self.t, self.after))
    }

    /// Look on at where the weapon had to be moved out of a body, for `secs` seconds.
    pub fn look(&mut self, secs: f32) {
        let mut marks = std::mem::take(&mut self.marks);
        let long = if self.clip().is_some() { PHASES } else { HELD };
        marks.look(&self.scene(false), self.shown(), long, secs);
        self.marks = marks;
    }

    /// Something changed: the bodies are to be looked at again.
    fn stale(&mut self) {
        self.marks.stale();
        if let Some(s) = &mut self.showing {
            s.stale = true;
        }
    }
}

/// The time line.
impl Desk {
    /// Seconds of the whole time line, and where the game stops.
    pub fn long(&self) -> (f32, f32) {
        self.strikes().map_or((HELD, HELD), |m| (m.end, m.stop))
    }

    /// What is played and the recorded movement whose marks are its moments: none of a
    /// carry, nor of what has no recorded movement under it.
    pub(super) fn clip(&self) -> Option<(&Move, &gm_model::clips::Clip)> {
        let m = self.strikes()?;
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
            None => self.t / HELD,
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
            None => self.stand_at(share * HELD),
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
        (self.playing, self.after) = (false, 0.0);
        // (A held pose is set where its clip begins.)
        self.t = if self.poses() { 0.0 } else { t.clamp(0.0, end) };
        // A cursor on one of the path's moments shows that one's numbers.
        if !self.keys().is_empty() {
            let moment = self.moment();
            let on = self.keys().iter().position(|k| (k.t - moment).abs() < NEAR);
            self.key = on.unwrap_or(self.key);
        }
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
            return self.stand_at(0.0);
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
        self.takes.look(self.table.path(), self.now);
        self.hear(dt);
        if self.alone() {
            return self.act_on(dt);
        }
        if !self.playing {
            return;
        }
        let (_, stop) = self.long();
        let on = self.t + self.after + dt * self.speed;
        (self.t, self.after) = (on.min(stop), (on - stop).max(0.0));
        let rest = if self.strikes().is_some() { AFTER } else { 0.0 };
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
            What::Carry => Nums::of_stance(self.stance_row(false)?),
            What::Guard => Nums::of_stance(self.stance_row(true)?),
            What::Blow(_) => Nums::of_key(self.keys().get(self.key)?),
        })
    }

    /// The numbers the file has for the row that is shown; of a movement, each moment's.
    fn nums_saved(&self) -> Vec<Nums> {
        let saved = &self.table.saved;
        let stance = match self.what {
            What::Fist => None,
            What::Carry => self.stance_saved(false),
            What::Guard => self.stance_saved(true),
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
        if let Some(s) = self.stance_mut(what == What::Guard) {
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
            Param::Along | Param::Second => {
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
        let Some(n) = self.nums().filter(|_| !param.is_a_joint_s()) else {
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
                let hundredths = |t: f32| (t * 100.0).round() / 100.0;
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
        if let Some(v) = self.get(param) {
            // (Onto the steps: 48.3 goes to 49 and to 48.)
            let on = v / step;
            let whole = (on - on.round()).abs() < 0.01;
            let next = match (whole, steps > 0.0) {
                (true, _) => on.round() + steps,
                (false, true) => on.floor() + steps,
                (false, false) => on.ceil() + steps,
            };
            self.set(param, next * step);
            if self.get(param) == Some(v) {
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

    /// The rows before a change kept for the undo; not again within a run of small steps.
    pub(super) fn remember(&mut self, param: Param) {
        let of = self.param_of();
        let run = (self.last).is_some_and(|(p, what, key, at)| {
            let same = (p, what, key) == (param, self.what, of);
            same && (self.pulled || self.now - at < RUN)
        });
        if !run {
            self.keep();
        }
        self.last = Some((param, self.what, of, self.now));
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
        self.saves = None;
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
        if matches!(self.what, What::Blow(_)) && self.strikes().is_none() {
            self.set_what(What::Carry);
        }
        if !self.keys().is_empty() {
            self.pick(self.key.min(self.keys().len() - 1));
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

    /// A moment put in where the cursor stands, with the numbers the path has there.
    pub fn add(&mut self) {
        let moment = (self.moment() * 100.0).round() / 100.0;
        let Some(name) = self.strikes().map(|m| m.name.clone()) else {
            return self.say(NO_BLOW, true);
        };
        let keys = self.keys();
        if keys.is_empty() {
            return self.say(NO_BLOW, true);
        }
        let taken = keys.iter().any(|k| (k.t - moment).abs() < APART - 1e-4);
        if taken || !(APART..=PHASES - APART).contains(&moment) || keys.len() >= 32 {
            self.said = (
                "No room for a moment here: move the cursor away from the others".into(),
                true,
            );
            return;
        }
        let edged = keys.iter().any(|k| k.edge.is_some());
        let at = keys.partition_point(|k| k.t < moment);
        let path = self.strikes().and_then(|m| self.set.blows.get(m.path?));
        let led = path
            .zip(self.set.grip_of(&self.arms.right))
            .and_then(|(path, grip)| {
                let shoulder = self.shoulder();
                path.at(
                    moment,
                    grip.second.is_some(),
                    grip.stance.as_ref(),
                    shoulder,
                )
            });
        let Some(led) = led else {
            return self.say("This blow has no way to put a moment into", true);
        };
        let unit = |v: Vec3| angles::kept(v.normalize_or(Vec3::X));
        // A held pose that gets a second moment: the one it was held to is a moment too, and
        // nothing moves for it.
        let held = match keys {
            [one] if one.t < HELD_TO && (moment - HELD_TO).abs() >= APART => Some(KeyRow {
                t: HELD_TO,
                ..one.clone()
            }),
            _ => None,
        };
        let row = KeyRow {
            t: moment,
            at: angles::kept(led.stance.at),
            to: unit(led.stance.to),
            edge: edged.then(|| unit(led.stance.edge)),
            turn: tidy(led.stance.turn),
            lean: tidy(led.lean),
            slide: tidy(led.slide),
        };
        self.keep();
        if let Some(blow) = self.table.rows.blows.get_mut(&name) {
            blow.keys.insert(at, row);
            if let Some(held) = held.clone() {
                let to = blow.keys.partition_point(|k| k.t < HELD_TO);
                blow.keys.insert(to, held);
            }
        }
        self.changed();
        let at = self.keys().iter().position(|k| k.t == moment).unwrap_or(at);
        self.pick(at);
        self.say(
            match held {
                Some(_) => "It was one pose, held to 2.00: that is a moment of its own now",
                None => {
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
        let Some(name) = self.strikes().map(|m| m.name.clone()) else {
            return self.say(NO_BLOW, true);
        };
        if self.keys().len() <= 1 {
            self.said = ("A movement keeps one moment at the least".into(), true);
            return;
        }
        self.keep();
        let key = self.key.min(self.keys().len() - 1);
        if let Some(blow) = self.table.rows.blows.get_mut(&name) {
            blow.keys.remove(key);
        }
        self.changed();
        self.pick(key.min(self.keys().len() - 1));
    }

    /// The rows into the files, whatever the build says of them; and then what it says.
    pub fn save(&mut self) {
        let poses = self.save_poses();
        // (What a pose that could not be written says is said last: the tables are saved anyway.)
        let rows = self.changes();
        let saved = self.table.save();
        self.lay_poses();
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
            // (A refusal is said as soon as it is known, whatever is counted still.)
            (News::Bad, _) if self.build.answers() => {
                // (What it takes of the weapon that is looked at stands first: a sentence
                // of its own.)
                let verdict = match verdict.starts_with("The game's build takes the ") {
                    true => format!("Saved. {verdict}"),
                    false => verdict.replacen("The", "Saved, but the", 1),
                };
                (format!("{verdict}{beside}"), true)
            }
            _ if waits => (format!("{words}. {verdict}{beside}"), bad),
            (_, News::Bad) => {
                let beside = beside.replacen(". The", ", but the", 1);
                (
                    format!("Saved, and the game's build takes it{beside}"),
                    true,
                )
            }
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
