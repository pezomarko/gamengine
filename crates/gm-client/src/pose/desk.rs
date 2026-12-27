//! What is on the bench: the weapon, what of it is set, the moment that is looked at, and
//! the numbers with their undo. No window and no picture: the tests work here.

use glam::Vec3;
use gm_content::grips::{HoldRow, KeyRow, PropRow, Reach};
use gm_core::sim::anim;
use gm_model::anim::Motion;
use gm_model::blow::PHASES;
use gm_model::clips::ClipSet;
use gm_model::grip::Grip;

use super::angles;
use super::bodies::{Arms, Body, CM, Doing, Marks, Scene};
use super::moves::{self, Ability, Move};
use super::table::{Rows, Saved, Table, tidy};

/// What of a weapon is set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Fist,
    Carry,
    Guard,
    /// A blow, by its place among the weapon's own.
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
const NO_BLOW: &str = "Moments are a blow's: pick one of the blows at the top";

pub struct Desk {
    pub table: Table,
    /// The bundle's clips with the rows as they are, and as the file has them.
    set: ClipSet,
    saved: ClipSet,
    /// The paths' names, by their place in the set.
    names: Vec<String>,
    abilities: Vec<Ability>,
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
    undo: Vec<Rows>,
    redo: Vec<Rows>,
    /// The number last changed, of which row, and when: what goes on is one step.
    last: Option<(Param, What, usize, f32)>,
    /// The mouse's button is down: whatever it pulls is one step, however slowly.
    pub pulled: bool,
    /// Seconds since the bench opened.
    now: f32,
    angles: Option<Angles>,
    pub marks: Marks,
    /// What the bench last said, and whether it is bad news.
    pub said: (String, bool),
}

/// The rows of a table laid over the bundle's: the props' outlines are the bundle's own.
fn lay(set: &mut ClipSet, table: &Table, rows: &Rows) -> Result<(), String> {
    let grips = table.with(rows);
    for ((key, _), grip) in set.holds.iter().zip(&mut set.grips) {
        let Some(row) = grips.grip(key) else {
            return Err(format!("the table has no row for {key}"));
        };
        *grip = Grip {
            outline: grip.outline,
            ..row
        };
    }
    set.blows = grips.paths().into_iter().map(|(_, blow)| blow).collect();
    Ok(())
}

/// Whether the table's blows are those the content was built with (a path is known there by
/// its place among them).
pub fn fits(table: &Table, set: &ClipSet) -> Result<(), String> {
    match table.rows.blows.len() == set.blows.len() {
        true => Ok(()),
        false => Err("the table has other blows than the built content: build the content".into()),
    }
}

impl Desk {
    pub fn new(
        table: Table,
        mut set: ClipSet,
        abilities: Vec<Ability>,
        bodies: Vec<Body>,
        first: [&str; 3],
    ) -> Result<Desk, String> {
        if bodies.is_empty() {
            return Err("the content bundle has no bodies".into());
        }
        fits(&table, &set)?;
        lay(&mut set, &table, &table.rows)?;
        let at = |key: &str| bodies.iter().position(|b| b.key == key).unwrap_or(0);
        let mut desk = Desk {
            names: table.rows.blows.keys().cloned().collect(),
            saved: set.clone(),
            set,
            abilities,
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
            said: (String::new(), false),
            table,
        };
        let begin = match desk.table.of().contains_key("hafted") {
            true => "hafted".to_string(),
            false => desk.holds().first().cloned().ok_or("the table is empty")?,
        };
        desk.take_hold(&begin);
        desk.set_what(What::Blow(0));
        if !desk.table.mended.is_empty() {
            let rows = desk.table.mended.join(", ");
            let words = format!(
                "{rows}: the edge was set at some moments only, which the game cannot read. \
                 It is left to the wrist again: Save keeps that"
            );
            desk.say(words, true);
        }
        Ok(desk)
    }

    pub fn holds(&self) -> Vec<String> {
        self.table.of().keys().cloned().collect()
    }

    /// The weapons of the hold.
    pub fn weapons(&self) -> &[String] {
        self.table.of().get(&self.hold).map_or(&[], Vec::as_slice)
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
        if let Some(weapon) = around(self.weapons(), &self.weapon, by) {
            self.take_weapon(&weapon);
        }
    }

    pub fn take_weapon(&mut self, weapon: &str) {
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
        let name = |m: &Move| m.name.clone();
        let was = match self.what {
            What::Blow(i) => self.moves.get(i).map(name),
            _ => None,
        };
        self.moves = moves::of(&self.set, &self.names, &self.abilities, weapon);
        let what = match (self.what, was) {
            (What::Blow(_), was) => {
                let same = self
                    .moves
                    .iter()
                    .position(|m| Some(&m.name) == was.as_ref());
                match (same, self.moves.is_empty()) {
                    (Some(i), _) => What::Blow(i),
                    (None, false) => What::Blow(0),
                    (None, true) => What::Carry,
                }
            }
            (What::Guard, _) if self.hold_row().is_none_or(|h| h.guard.is_none()) => What::Carry,
            (what, _) => what,
        };
        self.set_what(what);
    }

    /// What is set from here on; a blow is looked at where it lands.
    pub fn set_what(&mut self, what: What) {
        let what = match what {
            What::Blow(i) if i >= self.moves.len() => What::Carry,
            what => what,
        };
        self.what = what;
        (self.playing, self.after, self.t, self.key) = (false, 0.0, 0.0, 0);
        // (Some holds are carried by the body's own pose where it stands: a wand, a book.
        // Their carry is seen on the move.)
        let row = self.hold_row().and_then(|h| h.stance.as_ref());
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
        }
        self.marks.stale();
    }

    fn hold_row(&self) -> Option<&HoldRow> {
        self.table.rows.holds.get(&self.hold)
    }

    fn prop_row(&self) -> Option<&PropRow> {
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
            What::Carry | What::Guard => &Param::STANCE,
            What::Blow(_) => &Param::KEY,
        }
    }

    /// What the bodies are drawn from; `saved`: as the file has it.
    pub fn scene(&self, saved: bool) -> Scene<'_> {
        Scene {
            set: if saved { &self.saved } else { &self.set },
            arms: &self.arms,
            doing: match (self.what, self.strikes()) {
                (_, Some(m)) => Doing::Strikes(m),
                (What::Guard, _) => Doing::Holds(anim::GUARD),
                _ => Doing::Holds(anim::IDLE),
            },
            running: self.running,
        }
    }

    pub fn shown(&self) -> [&Body; 3] {
        self.three.map(|i| &self.bodies[i])
    }

    /// The next body in one of the three places.
    pub fn next_body(&mut self, place: usize, by: i32) {
        let n = self.bodies.len() as i32;
        self.three[place] = (self.three[place] as i32 + by).rem_euclid(n) as usize;
        self.marks.stale();
    }

    pub fn run(&mut self, running: bool) {
        (self.running, self.moved) = (running, false);
        self.marks.stale();
    }

    /// The bodies as they are now.
    pub fn drawn(&self, saved: bool) -> [super::bodies::Drawn; 3] {
        let scene = self.scene(saved);
        self.shown().map(|b| scene.pose(b, self.t, self.after))
    }

    /// Look on at where the weapon had to be moved out of a body, for `secs` seconds.
    pub fn look(&mut self, secs: f32) {
        let mut marks = std::mem::take(&mut self.marks);
        let long = if self.strikes().is_some() {
            PHASES
        } else {
            HELD
        };
        marks.look(&self.scene(false), self.shown(), long, secs);
        self.marks = marks;
    }
}

/// The time line.
impl Desk {
    /// Seconds of the whole time line, and where the game stops.
    pub fn long(&self) -> (f32, f32) {
        self.strikes().map_or((HELD, HELD), |m| (m.end, m.stop))
    }

    fn clip(&self) -> Option<(&Move, &gm_model::clips::Clip)> {
        let m = self.strikes()?;
        let motion = Motion {
            clips: Some(&self.set),
            hold: self.set.hold_of(&self.arms.right),
            act: m.ability.is_some().then_some(m.act),
            ability: m.ability.as_deref(),
            ..Motion::NONE
        };
        Some((m, m.clip(&self.set, &motion)?))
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

    fn stand_at(&mut self, t: f32) {
        let (end, _) = self.long();
        (self.playing, self.after) = (false, 0.0);
        self.t = t.clamp(0.0, end);
        // A cursor on one of the path's moments shows that one's numbers.
        if self.strikes().is_some() {
            let moment = self.moment();
            let on = self.keys().iter().position(|k| (k.t - moment).abs() < NEAR);
            self.key = on.unwrap_or(self.key);
        }
    }

    /// So many frames on, or back.
    pub fn step(&mut self, frames: i32) {
        self.stand_at(self.t + frames as f32 * FRAME);
    }

    /// The next of the path's moments, or the one before.
    pub fn jump(&mut self, by: i32) {
        let moment = self.moment();
        let keys = self.keys();
        let to = match by > 0 {
            true => keys.iter().position(|k| k.t > moment + NEAR),
            false => keys.iter().rposition(|k| k.t < moment - NEAR),
        };
        match (self.strikes().is_some(), to) {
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
        self.playing = !self.playing;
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
        let hold = self.hold_row()?;
        let stance = match self.what {
            What::Fist => return None,
            What::Carry => hold.stance.as_ref()?,
            What::Guard => hold.guard.as_ref()?,
            What::Blow(_) => {
                let k = self.keys().get(self.key)?;
                return Some(Nums {
                    at: k.at,
                    to: k.to,
                    edge: k.edge,
                    turn: k.turn,
                    lean: k.lean,
                    slide: k.slide,
                    t: k.t,
                });
            }
        };
        Some(Nums {
            at: stance.at,
            to: stance.to,
            edge: stance.edge,
            turn: stance.turn,
            lean: 0.0,
            slide: 0.0,
            t: 0.0,
        })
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
        let hold = self.table.rows.holds.get_mut(&self.hold);
        let stance = hold.and_then(|h| match what {
            What::Guard => h.guard.as_mut(),
            _ => h.stance.as_mut(),
        });
        if let Some(s) = stance {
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
        let n = self.nums()?;
        let a = self.angles(&n);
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

    /// A number set, within what the table allows; the bodies stand in the moment it is of.
    pub fn set(&mut self, param: Param, value: f32) {
        let (lo, hi) = self.range(param);
        let value = value.clamp(lo, hi);
        if !value.is_finite() || self.get(param).is_none_or(|v| (v - value).abs() < 5e-4) {
            return;
        }
        self.param = param;
        self.remember(param);
        if param.is_the_fist_s() {
            self.set_fist(param, value);
            self.changed();
            return;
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
        self.put(n);
        self.changed();
        if self.strikes().is_some() {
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

    /// The ends of a number's slider: a place along the weapon has the weapon's own.
    pub fn whole(&self, param: Param) -> (f32, f32) {
        match param {
            Param::Along | Param::Second => {
                let (butt, head) = self.ends_of_it();
                (0.0, (head - butt) * CM)
            }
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
        let Some(n) = self.nums() else { return whole };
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
        let at = all.iter().position(|p| *p == self.param).unwrap_or(0) as i32;
        self.param = all[(at + by).rem_euclid(all.len() as i32) as usize];
    }

    /// The rows before a change kept for the undo; not again within a run of small steps.
    fn remember(&mut self, param: Param) {
        let run = (self.last).is_some_and(|(p, what, key, at)| {
            let same = (p, what, key) == (param, self.what, self.key);
            same && (self.pulled || self.now - at < RUN)
        });
        if !run {
            self.keep();
        }
        self.last = Some((param, self.what, self.key, self.now));
    }

    fn keep(&mut self) {
        self.redo.clear();
        if self.undo.len() >= UNDOS {
            self.undo.remove(0);
        }
        self.undo.push(self.table.rows.clone());
        self.last = None;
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

    fn changed(&mut self) {
        self.said = Default::default();
        if let Err(e) = lay(&mut self.set, &self.table, &self.table.rows) {
            self.said = (e, true);
        }
        self.marks.stale();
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
        let now = std::mem::replace(&mut self.table.rows, rows);
        if forward {
            self.undo.push(now);
        } else {
            self.redo.push(now);
        }
        self.last = None;
        self.changed();
        if self.strikes().is_some() {
            self.pick(self.key.min(self.keys().len().saturating_sub(1)));
        }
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
        let path = self.strikes().and_then(|m| self.set.blows.get(m.path));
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
        }
        self.changed();
        self.pick(at);
    }

    fn shoulder(&self) -> f32 {
        self.shown()[1].rig().shoulder()
    }

    /// The picked moment taken out.
    pub fn remove(&mut self) {
        let Some(name) = self.strikes().map(|m| m.name.clone()) else {
            return self.say(NO_BLOW, true);
        };
        if self.keys().len() <= 2 {
            self.said = ("A blow keeps two moments at the least".into(), true);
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

    pub fn save(&mut self) {
        let saved = self.table.save();
        if let Ok((_, Saved::There | Saved::Anew | Saved::Beside)) = saved {
            self.saved.grips = self.set.grips.clone();
            self.saved.blows = self.set.blows.clone();
        }
        let path = self.table.path.display();
        self.said = match saved {
            Ok((_, Saved::Nothing)) => ("Nothing to save".into(), false),
            Ok((rows, Saved::There)) => (format!("Saved {} in {path}", rows.join(", ")), false),
            Ok((_, Saved::Anew)) => {
                let words = format!("Saved. The table was gone: it is written anew, whole, {path}");
                (words, false)
            }
            Ok((_, Saved::Beside)) => {
                let words = format!(
                    "Saved beside it: somebody else changed the table meanwhile and theirs is left. \
                     Yours goes on in {path}"
                );
                (words, true)
            }
            Err(e) => (format!("Not saved: {e}"), true),
        };
        if self.said.1 {
            log::error!("{}", self.said.0);
        } else {
            log::info!("{}", self.said.0);
        }
    }
}

/// The one `by` places after `now` in a list, round its ends.
fn around(list: &[String], now: &str, by: i32) -> Option<String> {
    let at = list.iter().position(|k| k == now)? as i32;
    let at = (at + by).rem_euclid(list.len() as i32);
    list.get(at as usize).cloned()
}
