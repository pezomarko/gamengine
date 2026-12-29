//! A weapon's own guard (its own standing) on the bench, set on the whole body by its joints
//! (LOOK.md 6.9, "A guard by hand"): made from what is seen, dragged, put back, taken away again,
//! with the bench's own undo and save. The game does not read it yet, and the bench says so.
//! What stands in time, a movement of several keys, is [`super::keying`]'s.

use std::cell::RefCell;
use std::collections::BTreeMap;

use glam::{Mat4, Vec2, Vec3};
use gm_core::sim::anim;
use gm_model::Pose;
use gm_model::grip::Grip;
use gm_model::keyed::Key;
use gm_model::reach::{PULLS, Places};

use super::bodies::{Acts, Body, CM, Doing, Drawn, Scene, share_of};
use super::desk::{Desk, Param, What};
use super::extremes::Leap;
use super::filming::With;
use super::hands::Of;
use super::joints::{Joint, Led, Pulled, Tied};
use super::panel::words_of;
use super::plays::Kind;
use super::plays::{Player, Who};
use super::posed::{Base, Posed, Stop, key_of, on_frame};
use super::table::Rows;
use super::view::Camera;
use super::whose::{capital, listed};
use crate::ui::Rect;

/// The clip such a pose stands on: the standing body, which breathes.
const BASE: &str = "idle";
/// So near a point the pointer takes it, dots.
pub const NEAR: f32 = 9.0;
/// A turn by the pointer (Shift), degrees a pixel; and how much slower Ctrl goes.
const ROUND: f32 = 0.35;
const SLOW: f32 = 0.25;
/// How far from its fist a hand's sliding point stands along the weapon, dots.
const BESIDE: f32 = 22.0;
/// A weapon that is seen from its end is as long as this share of itself to the pointer.
const LEAST: f32 = 0.25;

/// A point of the body that is seen, and where in the window, pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub joint: Joint,
    pub at: (f32, f32),
    /// Which way the weapon goes there, for one that slides along it.
    pub way: Option<(f32, f32)>,
}

/// A point in the hand: everything is solved from where it was taken.
struct Grab {
    joint: Joint,
    /// The rows and the pose as they were, and the steps that could be done again.
    rows: Rows,
    redo: Vec<Rows>,
    was: Pose,
    places: Places,
    from: Vec3,
    /// How the body's space comes into the window, and the window's size.
    seen: Mat4,
    size: (f32, f32),
    /// How far the pointer went, pixels, and how far round, radians.
    by: (f32, f32),
    round: f32,
    moved: bool,
}

impl Grab {
    fn in_window(&self, p: Vec3) -> Vec2 {
        let p = self.seen.project_point3(p);
        Vec2::new(p.x + 1.0, 1.0 - p.y) * Vec2::from(self.size) * 0.5
    }

    /// Where the point is taken to: in the plane through it that faces the camera.
    fn beside(&self) -> Vec3 {
        let by = Vec2::from(self.by) * 2.0 / Vec2::from(self.size);
        let at = self.seen.project_point3(self.from) + Vec3::new(by.x, -by.y, 0.0);
        self.seen.inverse().project_point3(at)
    }

    /// The same along a line through it: under the pointer, or as near to it as the line comes,
    /// however slantwise the line is seen.
    fn along(&self, line: Vec3) -> Vec3 {
        const STEP: f32 = 0.1;
        let to = self.in_window(self.from) + Vec2::from(self.by);
        let ahead = |p: Vec3, way: Vec3| {
            let on = self.in_window(p + way * STEP);
            (on - self.in_window(p)) / STEP
        };
        let whole = [Vec3::X, Vec3::Y, Vec3::Z].map(|way| ahead(self.from, way).length());
        let least = whole.into_iter().fold(1e-3, f32::max) * LEAST;
        let mut p = self.from;
        for _ in 0..4 {
            let way = ahead(p, line);
            let by = (to - self.in_window(p)).dot(way) / way.length_squared().max(least * least);
            p += line * by.clamp(-200.0, 200.0);
        }
        p
    }
}

/// What the bench keeps of all that beside the rows.
pub struct Posing {
    /// The poses baked, of the rows as they are and as the files have them.
    now: BTreeMap<String, Acts>,
    saved: BTreeMap<String, Acts>,
    /// What each began as: where a joint is put back to.
    began: BTreeMap<String, Posed>,
    pub joint: Option<Joint>,
    grab: Option<Grab>,
    /// What the last change ran into, and at which point.
    ran_into: Option<(Joint, String)>,
    /// On which bodies the left hand is short of the weapon, in words, and for which row
    /// and second.
    short: RefCell<Option<(Posed, f32, String)>>,
    /// Asked before something of it is thrown away: which press asked.
    pub asks: Option<Asks>,
    /// One body, large; else all three. Of a pose of the weapon's own; `always`: of everybody's
    /// too, which is how the window begins.
    pub large: bool,
    pub always: bool,
    /// Every body there is, small, in a sheet.
    pub sheet: bool,
    /// The place of the lane under the time line that the pointer is on.
    pub lane: Option<usize>,
    /// Which of the three has the points.
    on: usize,
    pub points: Vec<Point>,
    seen: Mat4,
    size: (f32, f32),
    /// Seconds of the game into a movement that is played.
    pub(super) clock: f32,
    /// The keys before and after the cursor are seen, dim, or not, once he said so; else they are
    /// where no film is under the keys (there the filmed body is seen, and they would hide it).
    pub ghosts: Option<bool>,
    /// The pose that was copied, and how high its hips stood.
    pub(super) copied: Option<(Pose, f32)>,
    /// The film of a movement stands beside it, and who is seen with the body; the body is to be
    /// turned as he was filmed.
    pub film: bool,
    pub with: With,
    pub(super) turns: bool,
    /// Where a hand turns over within a frame, and of which row that was found; the one the pointer
    /// is on.
    pub(super) leaps: Option<(Of, Vec<Leap>)>,
    pub leap: Option<usize>,
    /// The key that this change made, where it is not there from before: its second.
    pub(super) made: Option<f32>,
}

/// What throws keys away, and is asked first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asks {
    /// The whole of it: everybody's is back.
    Away,
    /// Begun anew from what the game plays.
    Game,
    /// Begun anew from standing.
    Stand,
    /// Put in the place of the one there is: a filmed take's movement.
    Film,
}

impl Posing {
    /// What the last change ran into is said no longer: that change is not what is seen.
    pub(super) fn lets_go(&mut self) {
        (self.ran_into, self.made) = (None, None);
    }

    /// Another thing is looked at: nothing of this one is in the hand.
    pub fn leaves(&mut self) {
        (self.joint, self.grab, self.ran_into, self.asks) = (None, None, None, None);
        self.made = None;
        self.points.clear();
    }
}

impl Default for Posing {
    fn default() -> Posing {
        Posing {
            now: BTreeMap::new(),
            saved: BTreeMap::new(),
            began: BTreeMap::new(),
            joint: None,
            grab: None,
            ran_into: None,
            short: RefCell::default(),
            asks: None,
            large: true,
            always: false,
            sheet: false,
            lane: None,
            on: 1,
            points: Vec::new(),
            seen: Mat4::IDENTITY,
            size: (1.0, 1.0),
            clock: 0.0,
            ghosts: None,
            copied: None,
            film: true,
            with: With::default(),
            turns: false,
            leaps: None,
            leap: None,
            made: None,
        }
    }
}

/// Which it is.
impl Desk {
    /// What the weapon does that is looked at, by the name its own one has: its guard, how it is
    /// held standing, or the blow or skill whose movement is on the screen. None of a movement
    /// that nobody plays.
    pub(super) fn does(&self) -> Option<String> {
        match self.what {
            What::Guard => Some("guard".into()),
            What::Carry => Some("stand".into()),
            What::Does(does) => Some(self.word_of(does)),
            What::Blow(_) => {
                let m = self.strikes()?;
                if m.player == self.plain(Kind::Guard) {
                    return Some("guard".into());
                }
                match (&m.player.who, m.player.kind) {
                    (_, Kind::Guard) | (Who::Nobody(_), _) => None,
                    (Who::Ability(key), _) => Some(key.clone()),
                    (Who::Hold(_), Kind::Blow) => Some("blow".into()),
                    (Who::Hold(_), Kind::Cast) => Some("cast".into()),
                }
            }
            What::Fist => None,
        }
    }

    /// The same where it can have one of its own now. (On the run the legs run: not yet.)
    pub fn action(&self) -> Option<String> {
        self.does().filter(|_| !self.running && !self.alone())
    }

    pub(super) fn pose_key(&self) -> Option<String> {
        self.action().map(|a| key_of(&self.weapon, &a))
    }

    /// The weapon and the action of an own one, by its key.
    pub(super) fn parts_of(&self, key: &str) -> Option<(String, String)> {
        let poses = [&self.table.rows.poses, &self.table.saved.poses];
        if let Some(posed) = poses.iter().find_map(|p| p.get(key)) {
            return Some((posed.weapon.clone(), posed.action.clone()));
        }
        // (One that was there and is not: the longest weapon that the key begins with.)
        let weapons = self.table.of().values().flatten();
        let of = weapons.filter(|w| {
            let rest = key.strip_prefix(w.as_str());
            rest.is_some_and(|rest| rest.starts_with('_'))
        });
        let weapon = of.max_by_key(|w| w.len())?;
        let whole = self.abilities.iter().any(|a| a.key == key);
        let action = if whole { key } else { &key[weapon.len() + 1..] };
        Some((weapon.clone(), action.to_string()))
    }

    /// Who plays what an own one is for: none of a guard and of a way to stand.
    pub(super) fn player_of_own(&self, action: &str) -> Option<Player> {
        let hold = || Who::Hold(self.hold.clone());
        let (who, kind) = match action {
            "guard" | "stand" => return None,
            // (A state of the body before a skill that is called so: a dash is the body's dash.)
            word if self.does_of(word).is_some() => return None,
            "blow" => (hold(), Kind::Blow),
            "cast" => (hold(), Kind::Cast),
            key => {
                let known = self.abilities.iter().find(|a| a.key == key)?;
                (Who::Ability(key.into()), known.kind())
            }
        };
        Some(Player { who, kind })
    }

    /// The weapon's own pose, where it is on the screen.
    pub fn posed(&self) -> Option<&Posed> {
        self.table.rows.poses.get(&self.pose_key()?)
    }

    pub fn poses(&self) -> bool {
        self.posed().is_some()
    }

    /// The weapon has a guard of its own, whatever is on the screen.
    pub(super) fn has_guard(&self) -> bool {
        let poses = &self.table.rows.poses;
        poses.contains_key(&key_of(&self.weapon, "guard"))
    }

    /// One body alone is on the bench, in the middle.
    pub fn single(&self) -> bool {
        self.alone() || (self.poses() || self.posing.always) && self.posing.large
    }

    pub fn acts(&self, saved: bool) -> Option<&Acts> {
        let of = match saved {
            true => &self.posing.saved,
            false => &self.posing.now,
        };
        of.get(&self.pose_key()?)
    }

    /// How long the pose on the screen takes to go round, seconds: its clip's own round.
    pub fn round(&self) -> Option<f32> {
        let secs = self.acts(false)?.clip.seconds();
        (secs > super::desk::FRAME).then_some(secs)
    }

    /// What an own one is called behind its weapon: `guard`, `Sweep`.
    pub fn words_of_action(&self, weapon: &str, action: &str) -> String {
        match action {
            word if self.plain_name(word).is_some() => self.plain_name(word).unwrap_or_default(),
            "blow" => "plain blow".into(),
            "cast" => "plain cast".into(),
            key => {
                let known = self.abilities.iter().find(|a| a.key == key);
                let named = known.filter(|a| a.own.as_deref() != Some(weapon));
                match (known, named) {
                    (_, Some(a)) => a.name.clone(),
                    // (The weapon's strike has the weapon's own name.)
                    (Some(_), None) => "blow".into(),
                    _ => words_of(key),
                }
            }
        }
    }

    /// `the Staff's own guard`.
    pub fn name_of_posed(&self, key: &str) -> String {
        let Some((weapon, action)) = self.parts_of(key) else {
            return words_of(key);
        };
        let does = self.words_of_action(&weapon, &action);
        format!("the {}'s own {does}", words_of(&weapon))
    }

    /// Whose it is, and that the game does not have it yet.
    pub fn words_of_posed(&self) -> String {
        let Some(posed) = self.posed() else {
            return String::new();
        };
        let weapon = words_of(&self.weapon);
        if let Some(a) = self.action_here().filter(|a| a.shared) {
            return format!(
                "For the {weapon} alone: every other weapon keeps the game's {}. The game cannot \
                 play one per weapon yet: yours is seen on this bench.",
                a.called
            );
        }
        if !posed.goes_round() || self.done().is_some() {
            return format!(
                "For the {weapon} alone, and for this alone: every other weapon and skill keeps \
                 its movement. The game does not play yours yet: it is seen on this bench."
            );
        }
        let mut others = self.weapons();
        others.retain(|w| *w != self.weapon);
        let others = match others.is_empty() {
            true => "Every other weapon keeps".into(),
            false => format!("{} and every other weapon keep", capital(&listed(&others))),
        };
        let what = if posed.action == "guard" {
            "guard"
        } else {
            "way to stand"
        };
        format!(
            "Of the {weapon} alone. {others} everybody's {what}. The game does not play it yet: it \
             is seen on this bench."
        )
    }

    /// A pose or a movement of a row, ready to be played.
    pub(super) fn acts_of(&self, posed: &Posed) -> Option<Acts> {
        let laid = posed.laid(&self.set)?;
        let marks = posed.marks.map(|[strike, rest]| (strike, rest));
        let clip = laid.track().bake(&posed.key(), marks);
        let led = match posed.both && posed.when.is_empty() {
            true => self.led_by(posed),
            false => Vec::new(),
        };
        Some(Acts {
            both: match posed.both {
                true if !posed.when.is_empty() => posed.when.clone(),
                // (Always: what of it is off the weapon, the movement under it says.)
                true => vec![(0.0, f32::MAX)],
                false => Vec::new(),
            },
            fps: match &posed.base {
                Base::File(_, base) => f32::from(base.fps),
                _ => 0.0,
            },
            clip,
            places: posed.places,
            led,
        })
    }

    /// Every pose baked anew, after the rows or the grips changed.
    pub(super) fn lay_poses(&mut self) {
        let lay = |rows: &Rows| {
            let all = rows.poses.iter();
            all.filter_map(|(k, p)| Some((k.clone(), self.acts_of(p)?)))
                .collect()
        };
        let (now, saved) = (lay(&self.table.rows), lay(&self.table.saved));
        (self.posing.now, self.posing.saved) = (now, saved);
        for (key, posed) in &self.table.rows.poses {
            let began = self.posing.began.entry(key.clone());
            began.or_insert_with(|| posed.clone());
        }
    }

    /// A row begins like this: what a joint is put back to.
    pub(super) fn begins(&mut self, posed: &Posed) {
        self.posing.began.insert(posed.key(), posed.clone());
    }

    /// The poses alone are others than they were.
    pub(super) fn posed_anew(&mut self) {
        self.said = Default::default();
        self.posing.lets_go();
        self.lay_poses();
        self.marks.stale();
    }

    /// Its own pose is not what is seen: the bodies run, and it is one of standing.
    pub fn runs_without(&self) -> Option<String> {
        let key = key_of(&self.weapon, &self.does()?);
        let has = self.running && !self.alone() && self.table.rows.poses.contains_key(&key);
        has.then(|| {
            format!(
                "{} is one of standing. On the run you see everybody's, and these numbers are \
                 everybody's.",
                capital(&self.name_of_posed(&key))
            )
        })
    }

    /// The body that is set, of the three.
    pub(super) fn posed_body(&self) -> &Body {
        self.shown()[self.posing.on]
    }
}

/// The pose of one body, and the row it is written into.
impl Desk {
    pub(super) fn grip_in_hand(&self) -> Grip {
        let grip = self.set.grip_of(&self.arms.right);
        grip.copied().unwrap_or_default()
    }

    /// Where the movement under the row that is on the screen has the left hand at a second.
    fn led(&self, posed: &Posed, t: f32) -> Option<Led> {
        let acts = self.posing.now.get(&posed.key())?;
        acts.led_at(t)
    }

    /// The hands of a row on the weapon at a second of it.
    pub(super) fn tied_at<'a>(
        &self,
        body: &'a Body,
        grip: &'a Grip,
        posed: &Posed,
        t: f32,
    ) -> Tied<'a> {
        let on = match posed.when.is_empty() {
            true => 1.0,
            false => share_of(&posed.when, t),
        };
        let tied = Tied::new(body.rig(), grip, posed.both, posed.places);
        tied.led(self.led(posed, t)).by(on)
    }

    fn tied<'a>(&self, body: &'a Body, grip: &'a Grip, posed: &Posed) -> Tied<'a> {
        self.tied_at(body, grip, posed, self.t)
    }

    /// A pose of a row on a body at a second of it, with the hands on the weapon as they are drawn.
    pub(super) fn pose_at(&self, posed: &Posed, body: &Body, t: f32) -> Option<Pose> {
        let mut pose = posed.laid(&self.set)?.track().pose(t, body.hips());
        if posed.both {
            let grip = self.grip_in_hand();
            self.tied_at(body, &grip, posed, t)
                .brought(&mut pose, PULLS);
        }
        Some(pose)
    }

    /// The same at the cursor.
    fn pose_of(&self, posed: &Posed, body: &Body) -> Option<Pose> {
        self.pose_at(posed, body, self.t)
    }

    /// The row with a pose of the body `body` in it at a second: in the key that stands there, or
    /// in one that is put there.
    pub(super) fn written_at(
        &self,
        posed: &Posed,
        body: &Body,
        pose: &Pose,
        places: Places,
        t: f32,
    ) -> Option<Posed> {
        let hips = body.hips();
        let laid = posed.laid(&self.set)?;
        let base = laid.base.map(|b| b.sample(t, hips)).unwrap_or(Pose::REST);
        let (key, aside) = (Key::between(&base, pose, hips), laid.track().aside_at(t));
        let mut out = posed.clone();
        // (What the bench laid over his keys stays the bench's: at a second where a key of its own
        // stands and none of his, that one is changed; everywhere else his is, under it.)
        if let Some(at) = self.bench_key_at(posed, t) {
            let his = laid.track().key(t).without(&aside).over(&base, hips);
            out.aside[at].put(&Key::between(&his, pose, hips));
            return Some(out);
        }
        let key = key.without(&aside);
        let here = match self.holds_for_all(posed) {
            true => Ok(0),
            false => posed.at(t),
        };
        let at = here.unwrap_or_else(|at| {
            let before = at.checked_sub(1).or(posed.keys.len().checked_sub(1));
            let ease = before.map_or(Default::default(), |i| posed.keys[i].ease);
            let stop = Stop {
                t: on_frame(t),
                ease,
                ..Stop::default()
            };
            out.keys.insert(at, stop);
            at
        });
        out.keys[at].put(&key);
        out.made_on.clone_from(&body.key);
        // (To a hundredth of a unit, as it is written.)
        let tidy = |place: Option<f32>| place.map(|p| (p * 100.0).round() / 100.0);
        out.places = Places {
            left: tidy(places.left),
            right: tidy(places.right),
        };
        Some(out)
    }

    /// The one key of a round that the game draws (a stride, a body in the air) is so in all of it,
    /// wherever the cursor stands: a back is made straight for the whole run, and not in the moment
    /// that happens to be looked at.
    pub(super) fn holds_for_all(&self, posed: &Posed) -> bool {
        let does = self.does_of(&posed.action);
        posed.keys.len() == 1 && posed.looped && does.is_some()
    }

    fn written(&self, posed: &Posed, body: &Body, pose: &Pose, places: Places) -> Option<Posed> {
        self.written_at(posed, body, pose, places, self.t)
    }

    /// The row of what is on the screen set to `posed`, and seen.
    pub(super) fn put_posed(&mut self, posed: Posed) {
        let key = posed.key();
        if let Some(acts) = self.acts_of(&posed) {
            self.posing.now.insert(key.clone(), acts);
        }
        self.table.rows.poses.insert(key, posed);
        self.said = Default::default();
        self.marks.stale();
    }

    /// What came of a change to the pose on the screen, put into its row: into the key at the
    /// cursor, or into a new one there. `was`: the row before the hand took hold of it.
    fn take_pulled(&mut self, was: &Posed, joint: Joint, pulled: &Pulled) {
        let body = self.posed_body();
        let Some(posed) = self.written(was, body, &pulled.pose, pulled.places) else {
            return;
        };
        if posed.keys.len() > super::posed::MOST {
            let why = self.has_room().err().unwrap_or_default();
            self.posing.ran_into = Some((joint, why));
            return;
        }
        let posed = self.the_others_slide(was, posed);
        let made = (posed.keys.len() > was.keys.len()).then_some(self.t);
        self.put_posed(posed);
        self.posing.made = made;
        if let Some(t) = made {
            self.say(
                format!(
                    "New key at {t:.2} s: your change is in it, and the keys beside it are as they \
                     were. Undo takes it back"
                ),
                false,
            );
        }
        self.posing.ran_into = pulled.told.clone().map(|t| (joint, t));
    }

    /// The hand that leads the weapon was slid along it, and that is one setting for all of the
    /// movement: at every other key it slides too, and the weapon stays there as well.
    fn the_others_slide(&self, was: &Posed, mut now: Posed) -> Posed {
        let grip = self.grip_in_hand();
        let place = now.places.of(grip.left);
        if place == was.places.of(grip.left) || now.keys.len() < 2 {
            return now;
        }
        let body = self.posed_body();
        for t in was.keys.iter().map(|k| k.t) {
            if super::posed::same(t, self.t) {
                continue;
            }
            let Some(pose) = self.pose_at(was, body, t) else {
                continue;
            };
            let tied = self.tied_at(body, &grip, was, t);
            let slid = match place {
                Some(place) => tied.slid(&pose, grip.left, place),
                None => tied.given_back(&pose, grip.left),
            };
            now = self
                .written_at(&now, body, &slid.pose, now.places, t)
                .unwrap_or(now);
        }
        now
    }

    /// The pose on the screen changed by `by`: one step of the undo, unless it goes on.
    pub(super) fn change_pose(
        &mut self,
        joint: Joint,
        by: impl FnOnce(&Tied<'_>, &Pose) -> Pulled,
    ) {
        let Some(posed) = self.posed().cloned() else {
            return;
        };
        let body = self.posed_body();
        let Some(was) = self.pose_of(&posed, body) else {
            return;
        };
        let grip = self.grip_in_hand();
        let pulled = by(&self.tied(body, &grip, &posed), &was);
        self.take_pulled(&posed, joint, &pulled);
    }
}

/// What is done with the whole of it.
impl Desk {
    /// The weapon has a pose of its own from here on: the one that is seen.
    pub fn make_pose(&mut self) {
        let (Some(action), Some(key)) = (self.action(), self.pose_key()) else {
            return;
        };
        if self.poses() || self.set.clip(BASE).is_none() {
            return;
        }
        if self.done().is_some() {
            return self.make_of_state();
        }
        if !super::posed::goes_round(&action) {
            return self.make_movement();
        }
        self.playing = false;
        self.posing.on = 1;
        let body = self.shown()[1];
        let scene = self.scene(false);
        let doing = match scene.doing {
            // (A guard that plays a movement: where it is held.)
            Doing::Strikes(m) => scene.pose(body, m.stop, 0.0),
            _ => scene.pose(body, 0.0, 0.0),
        };
        let mut posed = Posed {
            weapon: self.weapon.clone(),
            action: action.clone(),
            looped: true,
            base: Base::Game(BASE.into()),
            made_on: body.key.clone(),
            both: doing.second,
            places: Places::default(),
            when: Vec::new(),
            steadied: Default::default(),
            cut: None,
            long: 0.0,
            marks: None,
            keys: vec![Stop::default()],
            aside: Vec::new(),
        };
        if let Some(now) = self.written_at(&posed, body, &doing.pose, posed.places, 0.0) {
            posed = now;
        }
        self.keep();
        self.posing.began.insert(key, posed.clone());
        self.put_posed(posed);
        self.posing.joint = Some(Joint::Chest);
        (self.posing.ran_into, self.posing.asks) = (None, None);
        if action == "guard" {
            self.set_what(What::Guard);
        }
        let name = self.name_of_posed(&self.pose_key().unwrap_or_default());
        self.say(
            format!(
                "This is {name} now, begun as what you saw. Drag its points; Save keeps it. \
                 Everybody's is as it was"
            ),
            false,
        );
    }

    /// The trunk and the legs of the standing body under the weapon as it is held.
    pub fn begin_standing(&mut self) {
        let Some(mut posed) = self.posed().cloned() else {
            return;
        };
        self.posing.asks = None;
        if self.done().is_some() {
            return self.state_from_standing();
        }
        if !posed.goes_round() {
            return self.begin_from_standing();
        }
        let stands = self.stands(posed.action != "stand").pose;
        self.keep();
        if !posed.aside.is_empty() {
            // (That was found for the pose that goes.)
            posed.aside.clear();
            self.put_posed(posed.clone());
        }
        if posed.keys.len() > 1 {
            // (One held pose again: the one at the cursor.)
            let at = posed.at(self.t).unwrap_or(0);
            posed.keys = vec![Stop {
                t: 0.0,
                ..posed.keys[at].clone()
            }];
            self.put_posed(posed);
        }
        self.stand_at(0.0);
        self.change_pose(Joint::Hand(true), |tied, was| {
            tied.standing_as(was, &stands)
        });
        if let Some(now) = self.posed().cloned() {
            self.begins(&now);
        }
        self.say(
            "The body stands upright, the weapon before it as it was and the hands where they were \
             on it. Go on from here, or press Undo",
            false,
        );
    }

    /// The body as it stands with the weapon, on the body that is set; `own`: as this weapon's own
    /// pose has it, where there is one.
    pub(super) fn stands(&self, own: bool) -> Drawn {
        let key = key_of(&self.weapon, "stand");
        let own = self.posing.now.get(&key).filter(|_| own);
        let scene = Scene {
            doing: own.map_or(Doing::Holds(anim::IDLE), Doing::Acts),
            running: false,
            ..self.scene(false)
        };
        scene.pose(self.shown()[1], 0.0, 0.0)
    }

    /// The weapon's own pose taken away: it has everybody's again.
    pub fn drop_pose(&mut self) {
        let Some(key) = self.pose_key().filter(|_| self.poses()) else {
            return;
        };
        let name = self.name_of_posed(&key);
        self.keep();
        self.table.rows.poses.remove(&key);
        self.posing.now.remove(&key);
        self.posing.began.remove(&key);
        (self.posing.joint, self.posing.ran_into, self.posing.asks) = (None, None, None);
        let what = self.what;
        self.set_what(what);
        self.say(
            format!(
                "{} is taken away: everybody's is back. Undo brings it again; Save makes it last",
                capital(&name)
            ),
            false,
        );
    }

    /// The second hand put on the weapon, or let go of it.
    pub fn hold_both(&mut self, both: bool) {
        let Some(mut posed) = self.posed().cloned().filter(|p| p.both != both) else {
            return;
        };
        if both && !self.holds_two() {
            return;
        }
        self.keep();
        posed.both = both;
        // (A movement of the game's that has the hand on the weapon has it lie there its own way.)
        // (And a film's from when to when.)
        if posed.when.is_empty() && self.led_by(&posed).is_empty() {
            for t in posed.keys.iter().map(|k| k.t).collect::<Vec<_>>() {
                posed = self.hand_at(posed, t, both);
            }
        }
        if !both {
            // (The right hand stays where it is; the left one has no place on it now.)
            posed.places.left = None;
        }
        self.posing.lets_go();
        self.put_posed(posed);
    }

    /// The key at a second with the left hand laid on the weapon, or as it is without it.
    fn hand_at(&self, posed: Posed, t: f32, both: bool) -> Posed {
        let (body, grip) = (self.posed_body(), self.grip_in_hand());
        let was = Posed {
            both: !both,
            ..posed.clone()
        };
        let Some(mut pose) = self.pose_at(&was, body, t) else {
            return posed;
        };
        let mut places = posed.places;
        if both {
            // (Which way it lies on the haft: as the game would have it, once; then it is his.)
            use gm_model::grip::{Gives, second_hand};
            let rig = body.rig();
            let tied = Tied::new(rig, &grip, true, places);
            places = tied.clear();
            let held = tied.held();
            second_hand(&mut pose, &rig, held, false, 1.0, 0.0, Gives::Weapon);
        }
        let now = self.written_at(&posed, body, &pose, places, t);
        now.unwrap_or(posed)
    }

    /// The poses that changed into their files; what is said of it, and whether it is bad news.
    pub(super) fn save_poses(&mut self) -> Option<(String, bool)> {
        let (now, was) = (&self.table.rows.poses, &self.table.saved.poses);
        let mut keys: Vec<&String> = now.keys().chain(was.keys()).collect();
        keys.retain(|k| now.get(*k) != was.get(*k));
        keys.sort();
        keys.dedup();
        let said = keys.into_iter().map(|k| {
            let (name, path) = (self.name_of_posed(k), self.table.pose_path(k));
            match now.contains_key(k) {
                true => format!("{name} in {}", path.display()),
                false => format!("{name} is no more, and its file is put aside"),
            }
        });
        let said: Vec<String> = said.collect();
        if said.is_empty() {
            return None;
        }
        Some(match self.table.save_poses() {
            Ok(_) => (
                format!(
                    "Saved {}. The game does not play it yet",
                    said.join(", and ")
                ),
                false,
            ),
            Err(e) => {
                log::error!("not saved: {e}");
                (format!("Not saved: {e}"), true)
            }
        })
    }

    /// Whether the weapon has a place for the left hand, and the left hand is free for it.
    pub fn holds_two(&self) -> bool {
        let grip = self.set.grip_of(&self.arms.right);
        self.arms.off.is_none() && grip.is_some_and(|g| g.second.is_some() && !g.left)
    }

    /// The picked joint as the pose began.
    pub fn reset_joint(&mut self) {
        let (Some(joint), Some(key)) = (self.posing.joint, self.pose_key()) else {
            return;
        };
        let Some(posed) = self.posed().cloned() else {
            return;
        };
        // (Over a movement of the game's: what that one has there, without any key.)
        let bare = match posed.base {
            Base::File(..) => Some(Posed {
                keys: vec![Stop::default()],
                ..posed.clone()
            }),
            _ => None,
        };
        let began = self.posing.began.get(&key).filter(|b| b.base == posed.base);
        let Some(began) = bare.clone().or(began.cloned()) else {
            return self.say(
                "What this began as is no more: Undo goes back step by step",
                true,
            );
        };
        let Some(other) = self.pose_of(&began, self.posed_body()) else {
            return;
        };
        let places = began.places;
        self.keep();
        self.change_pose(joint, |tied, was| tied.as_in(was, &other, places, joint));
        // (Where it is stopped on its way, that is said at its point.)
        if self.posing.ran_into.is_none() {
            let when = match bare {
                Some(_) => "as the movement under your keys has it here",
                None => "as it was when this began",
            };
            self.say(format!("The {} is {when}", joint.named().1), false);
        }
    }

    /// The numbers of a pose: where the hands are on the weapon, and what the picked joint has.
    pub(super) fn pose_params(&self) -> &'static [Param] {
        let joint = self.posing.joint;
        let turns = joint.is_some_and(|j| self.angles_of(j).is_some());
        Param::of_a_pose(self.slides(false), self.slides(true), turns)
    }

    fn angles_of(&self, joint: Joint) -> Option<[f32; 3]> {
        let (posed, body) = (self.posed()?, self.posed_body());
        let grip = self.grip_in_hand();
        let pose = self.pose_of(posed, body)?;
        self.tied(body, &grip, posed).angles(&pose, joint)
    }

    pub(super) fn get_of_joint(&self, param: Param) -> Option<f32> {
        let of = Param::JOINT.iter().position(|p| *p == param)?;
        Some(self.angles_of(self.posing.joint?)?[of])
    }

    pub(super) fn set_of_joint(&mut self, param: Param, value: f32) {
        let of = Param::JOINT.iter().position(|p| *p == param);
        let (Some(joint), Some(of)) = (self.posing.joint, of) else {
            return;
        };
        let Some(mut to) = self.angles_of(joint) else {
            return;
        };
        to[of] = value;
        self.remember(param);
        self.change_pose(joint, |tied, was| tied.turned(was, joint, to));
    }

    /// Whether the weapon on the screen has this hand on it, and a length to slide it along. (What
    /// the off hand carries beside a weapon is held where its own grip has it.)
    pub fn slides(&self, left: bool) -> bool {
        let Some(posed) = self.posed().filter(|p| p.weapon == self.arms.right) else {
            return false;
        };
        let grip = self.grip_in_hand();
        self.tied(self.posed_body(), &grip, posed).slides(left)
    }

    /// Where that hand is, centimetres from the weapon's foot.
    pub(super) fn get_of_place(&self, left: bool) -> Option<f32> {
        let posed = self.posed().filter(|_| self.slides(left))?;
        let grip = self.grip_in_hand();
        let place = self.tied(self.posed_body(), &grip, posed).along_it(left);
        Some((place - grip.outline.lo) * CM)
    }

    /// That hand slid there, or as far as it goes: the weapon stays.
    pub(super) fn set_of_place(&mut self, param: Param, left: bool, value: f32) {
        self.remember(param);
        let place = value / CM + self.grip_in_hand().outline.lo;
        self.change_pose(Joint::Slide(left), |tied, was| tied.slid(was, left, place));
    }

    /// Where the weapon's grip has that hand on the body that is seen, centimetres from its foot;
    /// and whether this pose has a place of its own for it.
    pub fn grip_s_place(&self, left: bool) -> Option<(f32, bool)> {
        let posed = self.posed()?;
        let grip = self.grip_in_hand();
        let rig = self.posed_body().rig();
        let tied = Tied::new(rig, &grip, posed.both, Places::default());
        let tied = tied.led(self.led(posed, self.t));
        let place = (tied.along_it(left) - grip.outline.lo) * CM;
        Some((place, posed.places.of(left).is_some()))
    }

    /// The hand back where the weapon's grip has it.
    pub fn give_place(&mut self, left: bool) {
        self.keep();
        self.change_pose(Joint::Slide(left), |tied, was| tied.given_back(was, left));
        if self.posing.ran_into.is_none() {
            let hand = if left { "left" } else { "right" };
            let words = format!(
                "The {hand} hand is where Grip in the fist has it, and goes with that again. The \
                 weapon stayed where it was"
            );
            self.say(words, false);
        }
    }

    /// What is to be said at the points: what the last change ran into first.
    pub fn told_of_points(&self) -> Vec<(Joint, String)> {
        let mut out: Vec<(Joint, String)> = self.posing.ran_into.iter().cloned().collect();
        let Some(posed) = self.posed() else {
            return Vec::new();
        };
        let (body, grip) = (self.posed_body(), self.grip_in_hand());
        if let Some(pose) = self.pose_of(posed, body) {
            let tied = self.tied(body, &grip, posed);
            let haft = self.told_of_haft(&posed.key(), &tied.gripped());
            let haft = haft.into_iter().filter(|(left, _)| {
                // (Where the weapon's own grip has it, the page of that says it.)
                posed.places.of(*left).is_some() && self.slides(*left)
            });
            // (In a movement a foot leaves the floor on purpose: it is told of the one that is set.)
            let lifted = |j: &Joint| {
                let foot = matches!(j, Joint::Foot(_)) && self.posing.joint != Some(*j);
                foot && (self.moves_by_hand() || self.strides())
            };
            for (joint, words) in tied.told(&pose) {
                if lifted(&joint) {
                    continue;
                }
                if out.iter().all(|(j, _)| *j != joint) {
                    out.push((joint, words));
                }
            }
            out.extend(haft.map(|(left, words)| (Joint::Slide(left), words)));
        }
        out
    }

    /// On which of all the bodies the left hand does not reach the weapon in this pose; empty where
    /// it does on every one.
    pub fn told_of_others(&self) -> String {
        let Some(posed) = self.posed().filter(|_| !self.grabs()) else {
            return String::new();
        };
        let mut known = self.posing.short.borrow_mut();
        if let Some((_, _, words)) = known
            .as_ref()
            .filter(|(of, t, _)| of == posed && *t == self.t)
        {
            return words.clone();
        }
        let grip = self.grip_in_hand();
        let short = self.bodies.iter().filter_map(|body| {
            let pose = self.pose_of(posed, body)?;
            let told = self.tied(body, &grip, posed).told(&pose);
            let short = told.iter().any(|(j, _)| *j == Joint::Hand(true));
            short.then(|| body.key.clone())
        });
        let short: Vec<String> = short.collect();
        let words = match short.len() {
            0 => String::new(),
            n => format!(
                "The left hand does not reach the weapon on {} of the {} bodies: {}. Nearer to the \
                 chest it does.",
                n,
                self.bodies.len(),
                listed(&short)
            ),
        };
        *known = Some((posed.clone(), self.t, words.clone()));
        words
    }

    /// How deep the weapon is in the body that is shown at the cursor, in words; none where it is
    /// clear of it.
    pub fn told_of_flesh(&self) -> Option<String> {
        let all = self.every.at(self.t)?;
        let cm = all.get(self.three[1])?.inside;
        (cm > super::clear::IN).then(|| {
            format!(
                "Here the weapon goes {cm:.0} cm into the {}: \u{201c}Move the weapon out\u{201d}, at \
                 the right, takes it out.",
                words_of(&self.bodies[self.three[1]].key)
            )
        })
    }
}

/// The points in the window, and the hand on them.
impl Desk {
    /// Where the points are seen, on the body nearest to the pointer.
    pub fn look_for_points(
        &mut self,
        camera: &Camera,
        free: Rect,
        cursor: (f32, f32),
        size: (f32, f32),
    ) {
        if self.posing.grab.is_none() {
            self.posing.points.clear();
        }
        let Some(posed) = self.posed().filter(|_| !self.playing && !self.sheet()) else {
            return;
        };
        let grip = self.grip_in_hand();
        let drawn = self.drawn(false);
        let stands = camera.stands(&drawn);
        let to_window = |m: &Mat4, p: Vec3| {
            let p = m.project_point3(p);
            ((p.x + 1.0) * 0.5 * size.0, (1.0 - p.y) * 0.5 * size.1)
        };
        let seen = stands.map(|world| camera.sees(size, free) * world);
        let mut on = if self.single() { 1 } else { self.posing.on };
        if !self.single() && self.posing.grab.is_none() && free.contains(cursor) {
            let far = |i: &usize| (to_window(&seen[*i], Vec3::Z * 30.0).0 - cursor.0).abs();
            on = (0..3)
                .min_by(|a, b| far(a).total_cmp(&far(b)))
                .unwrap_or(on);
        }
        let body = self.shown()[on];
        let tied = self.tied(body, &grip, posed);
        let may = |j: &Joint| !matches!(j, Joint::Slide(left) if !self.slides(*left));
        let points = Joint::ALL.into_iter().filter(|j| tied.has(*j) && may(j));
        let pose = &drawn[on].pose;
        let haft = tied.haft(pose);
        let away = BESIDE * f32::from(super::panel::scale_of(size));
        let points = points.map(|joint| {
            let place = tied.place(pose, joint);
            let at = to_window(&seen[on], place);
            let Joint::Slide(left) = joint else {
                let way = None;
                return Point { joint, at, way };
            };
            // (Beside the fist, along the weapon as it is seen.)
            let ahead = to_window(&seen[on], place + haft);
            let way = Vec2::new(ahead.0 - at.0, ahead.1 - at.1);
            let way = if way.length() > 0.5 {
                way.normalize()
            } else {
                Vec2::NEG_Y
            };
            let at = Vec2::from(at) + way * away * tied.beside(left);
            Point {
                joint,
                at: at.into(),
                way: Some(way.into()),
            }
        });
        let points = points.filter(|p| free.contains(p.at)).collect();
        (self.posing.points, self.posing.on) = (points, on);
        (self.posing.seen, self.posing.size) = (seen[on], size);
    }

    /// The point the pointer would take.
    pub fn point_at(&self, at: (f32, f32), near: f32) -> Option<Joint> {
        let far = |p: &Point| (p.at.0 - at.0).hypot(p.at.1 - at.1);
        let all = self.posing.points.iter().filter(|p| far(p) <= near);
        all.min_by(|a, b| far(a).total_cmp(&far(b)))
            .map(|p| p.joint)
    }

    /// A point taken; whether there was one.
    pub fn grab(&mut self, at: (f32, f32), near: f32) -> bool {
        let Some(joint) = self.point_at(at, near) else {
            return false;
        };
        self.onto_a_key();
        let (Some(posed), body) = (self.posed(), self.posed_body()) else {
            return false;
        };
        let Some(was) = self.pose_of(posed, body) else {
            return false;
        };
        let grip = self.grip_in_hand();
        let tied = self.tied(body, &grip, posed);
        let grab = Grab {
            joint,
            from: tied.place(&was, joint),
            places: tied.places,
            was,
            rows: self.table.rows.clone(),
            redo: Vec::new(),
            seen: self.posing.seen,
            size: self.posing.size,
            by: (0.0, 0.0),
            round: 0.0,
            moved: false,
        };
        self.posing.grab = Some(grab);
        if self.posing.joint.replace(joint) != Some(joint) {
            self.posing.ran_into = None;
        }
        (self.posing.asks, self.posing.made) = (None, None);
        true
    }

    pub fn grabs(&self) -> bool {
        self.posing.grab.is_some()
    }

    /// The pointer moved by so many pixels with a point in the hand.
    pub fn pull(&mut self, by: (f32, f32), round: bool, slow: bool) {
        let Some(mut grab) = self.posing.grab.take() else {
            return;
        };
        let pace = if slow { SLOW } else { 1.0 };
        match round {
            true => grab.round += (by.0 * ROUND * pace).to_radians(),
            false => grab.by = (grab.by.0 + by.0 * pace, grab.by.1 + by.1 * pace),
        }
        // (A hand is never quite still: a press alone is no change.)
        if !grab.moved && grab.by.0.hypot(grab.by.1) < 2.0 && grab.round == 0.0 {
            self.posing.grab = Some(grab);
            return;
        }
        if !std::mem::replace(&mut grab.moved, true) {
            grab.redo = self.keep();
        }
        // (Everything of the row as it was at the press: a key is made once, however long the pull.)
        let key = self.pose_key().unwrap_or_default();
        let Some(posed) = grab.rows.poses.get(&key).cloned() else {
            return;
        };
        let grip = self.grip_in_hand();
        let posed_there = Posed {
            places: grab.places,
            ..posed.clone()
        };
        let tied = self.tied_at(self.posed_body(), &grip, &posed_there, self.t);
        let to = match tied.slid_by(grab.joint) {
            true => grab.along(tied.haft(&grab.was)),
            false => grab.beside(),
        };
        let pulled = tied.pull(&grab.was, grab.joint, to, grab.round);
        self.take_pulled(&posed, grab.joint, &pulled);
        self.posing.grab = Some(grab);
    }

    /// The point let go.
    pub fn drop_point(&mut self) {
        self.posing.grab = None;
    }

    /// The point put back to where it was taken; whether one was in the hand.
    pub fn put_point_back(&mut self) -> bool {
        let Some(grab) = self.posing.grab.take() else {
            return false;
        };
        if grab.moved {
            self.table.rows = grab.rows;
            self.not_kept(grab.redo);
            self.posed_anew();
            self.say("Put back", false);
        }
        true
    }

    /// The one body in a pose of the weapon's own, at the cursor.
    pub(super) fn posed_drawn(&self, saved: bool) -> Option<[Drawn; 3]> {
        if !self.single() || self.alone() || !self.poses() {
            return None;
        }
        let drawn = self.scene(saved).pose(self.shown()[1], self.t, 0.0);
        Some([drawn.clone(), drawn.clone(), drawn])
    }
}
