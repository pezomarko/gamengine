//! A weapon's own movement on the bench (LOOK.md 6.9, "A movement by hand"): keys in time, each a
//! pose of the whole body set by its joints ([`super::posing`]). It begins as what the game plays,
//! which the keys then correct, or as a body that stands, with nothing under the keys. Its seconds
//! are its own; played, it is stretched to the skill's times as the game stretches a clip.

use gm_model::anim::clip_seconds;
use gm_model::clips::{Clip, DRIVEN, limits, pack_frame};
use gm_model::grip::Grip;
use gm_model::keyed::{Ease, RATE, mirrored, seam};
use gm_model::reach::{Places, palm_on};
use gm_model::{Pose, rig};
use std::sync::Arc;

use super::bodies::{Body, Does, Doing, Drawn, Scene};
use super::desk::{Desk, FRAME};
use super::hands::Stretches;
use super::joints::{Joint, Led, Pulled, Tied};
use super::moves::Move;
use super::panel::words_of;
use super::plays::Kind;
use super::posed::{Base, MOST, Posed, STEP, Stop, key_of, name_of_base, on_frame, same};
use super::posing::Copied;
use super::whose::capital;

/// How long the last moment stands before a movement that does not go round begins again, seconds.
pub const PAUSE: f32 = 0.4;
/// The moments a movement begins with stand no nearer to each other than so many frames.
const APART: usize = 3;
/// A left hand so near the haft is on it, and one so far from it is not, units.
const ON: (f32, f32) = (0.64, 3.2);
/// The end of what goes round is its beginning within this, degrees: more is seen.
const SEAM: f32 = 2.0;
/// In so many halvings the game's second of one of the movement's is found.
const HALVINGS: usize = 24;
/// The game's movement is taken at so many of its frames for one of the keys', where that is no
/// more than a clip may have: a cut is over in four of theirs, and the weapon goes metres in it.
const FINER: usize = 2;
/// What the name of a movement has in it that came out of a film.
pub const FILMED: &str = "-film";

/// Which of a movement's two marks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// The wind-up ends.
    Strike,
    /// The active part ends.
    Rest,
}

/// The frames of a movement where its wind-up, its active part and all of it end, and the seconds
/// of the game that they stand for.
struct Spread {
    frames: [usize; 3],
    secs: [f32; 3],
}

impl Spread {
    fn of(m: &Move) -> Spread {
        let (windup, active) = (m.act.windup, m.act.active.max(0.0));
        let stop = m.stop.max(windup + active);
        let at = |t: f32| (t * f32::from(RATE)).round() as usize;
        let strike = at(windup).max(1);
        let rest = at(windup + active).max(strike + 1);
        let end = at(stop).max(rest + 1);
        // (A cast goes on from its strike at the clip's own pace, `clip_seconds`: one without an
        // active part is not held there for the frame that its two marks are apart.)
        let through = match m.player.kind {
            Kind::Cast => (windup + (rest - strike) as f32 * STEP).min(stop),
            _ => windup + active,
        };
        Spread {
            frames: [strike, rest, end],
            secs: [windup, through, stop],
        }
    }

    /// The game's second of a frame, whole or in part.
    fn second(&self, frame: f32) -> f32 {
        let (mut from, mut begins) = (0.0, 0.0);
        for (to, ends) in self.frames.into_iter().zip(self.secs) {
            let to = to as f32;
            if frame <= to {
                let share = (frame - from) / (to - from).max(1.0);
                return begins + (ends - begins) * share;
            }
            (from, begins) = (to, ends);
        }
        begins
    }

    /// The frame nearest to a second of the game.
    fn frame(&self, second: f32) -> usize {
        let far = |f: &usize| (self.second(*f as f32) - second).abs();
        let all = 0..=self.frames[2];
        all.min_by(|a, b| far(a).total_cmp(&far(b))).unwrap_or(0)
    }

    fn long(&self) -> f32 {
        on_frame(self.frames[2] as f32 * STEP)
    }

    fn marks(&self) -> [f32; 2] {
        [0, 1].map(|i| on_frame(self.frames[i] as f32 * STEP))
    }
}

/// What of the game's a movement of one's own begins as.
struct Taken {
    base: Base,
    both: bool,
    steadied: Stretches,
}

/// Which second of the game a frame of a movement stands for.
enum Seconds<'a> {
    /// A blow's or a cast's, part by part.
    Spread(&'a Spread),
    /// So many frames for so many seconds, at one pace.
    Even(usize, f32),
}

impl Seconds<'_> {
    fn even(secs: f32) -> Seconds<'static> {
        Seconds::Even(((secs / STEP).round() as usize).max(4), secs)
    }

    fn last(&self) -> usize {
        match self {
            Seconds::Spread(spread) => spread.frames[2],
            Seconds::Even(last, _) => *last,
        }
    }

    fn of(&self, frame: f32) -> f32 {
        match self {
            Seconds::Spread(spread) => spread.second(frame),
            Seconds::Even(last, secs) => frame / *last as f32 * secs,
        }
    }
}

/// What the body does beside blows, casts and guards made the weapon's own: a stride, a parry, a
/// fall.
impl Desk {
    /// The weapon has one of its own from here on: what the game draws of it, under one key.
    pub(super) fn make_of_state(&mut self) {
        self.playing = false;
        if !self.begin_state_from_the_game() {
            return;
        }
        let name = capital(&self.name_of_posed(&self.pose_key().unwrap_or_default()));
        let how = match self.moves_by_hand() {
            true => "A diamond is a pose at its second",
            false => "One key holds for the whole round: what you drag is so in all of it",
        };
        self.say(
            format!(
                "{name}: it is what the game plays, until you drag a point. {how}. Save keeps it"
            ),
            false,
        );
    }

    /// A state of the body as the game draws it with this weapon, on the middle body: one round of
    /// what goes round, with a key at its start; else all of it, with one at either end.
    fn state_of_the_game(&self, does: Does) -> Posed {
        let body = self.shown()[1];
        let scene = Scene {
            doing: Doing::Does(does),
            running: false,
            ..self.scene(false)
        };
        let round = scene.round(body);
        let seconds = Seconds::even(round.unwrap_or_else(|| self.once(does, body)));
        let action = self.word_of(does);
        let key = key_of(&self.weapon, &action);
        let taken = self.taken_of(Doing::Does(does), &seconds, body, &key);
        let end = on_frame(seconds.last() as f32 * STEP);
        let at = if round.is_some() {
            vec![0.0]
        } else {
            vec![0.0, end]
        };
        let keys = at.into_iter().map(|t| Stop {
            t,
            ..Stop::default()
        });
        Posed {
            action,
            base: taken.base,
            both: taken.both,
            steadied: taken.steadied,
            looped: round.is_some(),
            long: 0.0,
            keys: keys.collect(),
            ..self.bare(body)
        }
    }

    fn begin_state_from_the_game(&mut self) -> bool {
        let Some(does) = self.done() else {
            return false;
        };
        let posed = self.state_of_the_game(does);
        self.begins_as_this(posed);
        true
    }

    /// The body that stands with the weapon, for as long as the game's takes, and nothing under it.
    pub(super) fn state_from_standing(&mut self) {
        let Some(does) = self.done() else { return };
        let game = self.state_of_the_game(does);
        let long = match &game.base {
            Base::File(_, clip) => on_frame(clip.seconds()),
            _ => STEP * 4.0,
        };
        let stands = self.stands(true);
        let body = self.shown()[1];
        let ends = if game.looped {
            vec![0.0]
        } else {
            vec![0.0, long]
        };
        let mut posed = Posed {
            base: Base::Nothing,
            both: stands.second,
            places: self.places_standing(),
            stays_on: self.stays_standing(),
            long,
            keys: Vec::new(),
            ..game
        };
        for t in ends {
            let now = self.written_standing(&posed, body, &stands, t);
            posed = now.unwrap_or(posed);
        }
        self.begins_as_this(posed);
        self.say(
            "The body stands, and nothing of the game's movement lies under it: the legs do not go \
             by themselves. Undo brings that back",
            false,
        );
    }

    /// The keys of this stride laid over the game's other ones, each a file of its own: what he
    /// set is seen at a walk, a jog and a sprint.
    pub fn give_to_the_strides(&mut self) {
        let others = self.other_strides();
        let Some(from) = self.posed().cloned().filter(|_| !others.is_empty()) else {
            return;
        };
        let long = self.long().0.max(STEP);
        let made: Vec<Posed> = others
            .iter()
            .map(|(does, _)| {
                let mut other = self.state_of_the_game(*does);
                let Base::File(_, clip) = &other.base else {
                    return other;
                };
                // (The same share of the stride: the same foot is on the ground.)
                let share = clip.seconds() / long;
                let mut keys = from.keys.clone();
                keys.iter_mut().for_each(|k| k.t = on_frame(k.t * share));
                keys.dedup_by(|b, a| same(a.t, b.t));
                (other.keys, other.both, other.places) = (keys, from.both, from.places);
                other.stays_on.clone_from(&from.stays_on);
                other
            })
            .collect();
        self.keep();
        for posed in made {
            self.begins(&posed);
            self.table.rows.poses.insert(posed.key(), posed);
        }
        self.posed_anew();
        let names: Vec<&str> = others.iter().map(|(_, name)| name.as_str()).collect();
        self.say(
            format!(
                "{} have what you set here now. Press them in the list to see them; Save keeps all \
                 of them, Undo takes them back",
                names.join(" and ")
            ),
            false,
        );
    }
}

/// Where a movement begins.
impl Desk {
    /// The movement on the screen is the weapon's own: keys in time that do not go round.
    pub fn moves_by_hand(&self) -> bool {
        self.posed().is_some_and(|p| !p.goes_round())
    }

    /// The weapon has a movement of its own from here on: what the game plays of it.
    pub(super) fn make_movement(&mut self) {
        self.playing = false;
        if !self.begin_from_the_game() {
            return self.say(
                "The game plays nothing here to begin from: pick another line of the list at the left",
                true,
            );
        }
        let name = capital(&self.name_of_posed(&self.pose_key().unwrap_or_default()));
        self.say(
            format!(
                "{name}: it is what the game plays, until you drag a point. A diamond is a pose at \
                 its second; Save keeps it"
            ),
            false,
        );
    }

    /// *The game's movement*: what the bench shows of it today is the base, with a key that changes
    /// nothing at each of its own moments.
    pub fn begin_from_the_game(&mut self) -> bool {
        if self.done().is_some() {
            return self.begin_state_from_the_game();
        }
        let Some((m, clip)) = self.of_the_game() else {
            return false;
        };
        let spread = Spread::of(&m);
        let body = self.shown()[1];
        let seconds = Seconds::Spread(&spread);
        let key = self.pose_key().unwrap_or_default();
        let taken = self.taken_of(Doing::Strikes(&m), &seconds, body, &key);
        let moments: Vec<f32> = match self.table.rows.blows.get(&m.name) {
            Some(row) => row.keys.iter().map(|k| m.second(&clip, k.t)).collect(),
            // (A recorded one: in the middle of its wind-up, and at its marks.)
            None => vec![m.act.windup * 0.5, spread.secs[0], spread.secs[1]],
        };
        let end = spread.frames[2];
        let mut at = vec![0];
        for frame in moments.into_iter().map(|t| spread.frame(t)) {
            let before = at.last().copied().unwrap_or(0);
            if frame >= before + APART && frame + APART <= end {
                at.push(frame);
            }
        }
        at.push(end);
        let keys = at.into_iter().map(|frame| Stop {
            t: on_frame(frame as f32 * STEP),
            ..Stop::default()
        });
        let posed = Posed {
            base: taken.base,
            both: taken.both,
            steadied: taken.steadied,
            long: 0.0,
            marks: Some(spread.marks()),
            keys: keys.collect(),
            ..self.bare(body)
        };
        self.begins_as_this(posed);
        true
    }

    /// *Standing*: nothing under it, and the body that stands with the weapon at its start and its
    /// end.
    pub(super) fn begin_from_standing(&mut self) {
        let Some((m, _)) = self.of_the_game() else {
            return;
        };
        let spread = Spread::of(&m);
        let stands = self.stands(true);
        let body = self.shown()[1];
        let mut posed = Posed {
            base: Base::Nothing,
            both: stands.second,
            places: self.places_standing(),
            stays_on: self.stays_standing(),
            long: spread.long(),
            marks: Some(spread.marks()),
            ..self.bare(body)
        };
        for t in [0.0, spread.long()] {
            let now = self.written_standing(&posed, body, &stands, t);
            posed = now.unwrap_or(posed);
        }
        self.begins_as_this(posed);
        self.say(
            "It stands from its start to its end, and nothing lies under it. Put the cursor on the \
             time line, drag a point: that makes a key",
            false,
        );
    }

    /// How the weapon's own way to stand has the hands on it, for what begins from that: each where it
    /// is seen.
    fn places_standing(&self) -> Places {
        let own = key_of(&self.weapon, "stand");
        let own = self.table.rows.poses.get(&own);
        own.map_or(Places::default(), |p| Places {
            taken: None,
            ..p.places
        })
    }

    fn stays_standing(&self) -> String {
        let own = key_of(&self.weapon, "stand");
        let own = self.table.rows.poses.get(&own);
        own.map_or(String::new(), |p| p.stays_on.clone())
    }

    /// A key of the body as it stands.
    fn written_standing(&self, posed: &Posed, body: &Body, d: &Drawn, t: f32) -> Option<Posed> {
        let held = Grip {
            roll: d.held.roll - d.roll,
            ..d.held
        };
        self.written_as(
            posed,
            body,
            (&d.pose, Some(held)),
            posed.places,
            Some(d.roll),
            t,
        )
    }

    /// The row of the movement on the screen, without anything in it.
    pub(super) fn bare(&self, body: &Body) -> Posed {
        Posed {
            looped: false,
            weapon: self.weapon.clone(),
            action: self.action().unwrap_or_default(),
            base: Base::Nothing,
            made_on: body.key.clone(),
            both: false,
            places: Places::default(),
            stays_on: String::new(),
            when: Vec::new(),
            steadied: Default::default(),
            cut: None,
            long: STEP,
            marks: None,
            keys: Vec::new(),
            aside: Vec::new(),
        }
    }

    pub(super) fn begins_as_this(&mut self, posed: Posed) {
        self.keep();
        self.posing.lets_go();
        self.posing.asks = None;
        self.begins(&posed);
        self.put_posed(posed);
        self.posing.joint = Some(Joint::Chest);
        self.stand_at(0.0);
    }

    /// What the bench shows of this blow or skill without the weapon's own.
    fn of_the_game(&self) -> Option<(Move, Clip)> {
        let m = self.strikes()?;
        let clip = self.set.clips.get(m.clip?)?;
        Some((m.clone(), clip.clone()))
    }

    /// That movement as a clip, as one body is drawn in it, with the hands steadied; and whether the
    /// left hand is on the weapon for any of it.
    fn taken_of(&self, doing: Doing<'_>, seconds: &Seconds<'_>, body: &Body, key: &str) -> Taken {
        let scene = Scene {
            doing,
            running: false,
            ..self.scene(false)
        };
        let (mut data, mut both) = (Vec::new(), false);
        let last = seconds.last();
        let fits = last * FINER < limits::MAX_FRAMES;
        let finer = if fits { FINER } else { 1 };
        for frame in 0..=last * finer {
            let second = seconds.of(frame as f32 / finer as f32);
            let drawn = scene.pose(body, second, 0.0);
            both |= drawn.second;
            let mut turns = [glam::Quat::IDENTITY; DRIVEN];
            turns.copy_from_slice(&drawn.pose.rot[..DRIVEN]);
            data.extend_from_slice(&pack_frame(&turns, drawn.pose.offset / body.hips()));
        }
        // (A stride keeps the ground it covers: by that the game would play it.)
        let stride = match doing {
            Doing::Does(does) => scene.row(does, body).and_then(|r| self.set.clip_of(r)),
            _ => None,
        };
        let stride = stride.map_or(0.0, |c| c.stride);
        let clip = Clip::new(key, RATE * finer as u8, false, stride, data);
        let both = both && self.holds_two();
        let on = match both {
            true => self.led_in(&clip, body),
            false => Vec::new(),
        };
        let on: Vec<f32> = on.iter().map(|(_, on)| *on).collect();
        let cuts = match seconds {
            Seconds::Spread(spread) => Some(spread.marks()),
            Seconds::Even(..) => None,
        };
        let round = matches!(doing, Doing::Does(_)) && scene.round(body).is_some();
        let (clip, steadied) = self.steadied(&clip, body, Places::default(), &on, cuts, round);
        Taken {
            base: as_file(key, &clip),
            both,
            steadied,
        }
    }

    /// Where the movement under a row has the left hand on the weapon, frame by frame, on the body
    /// it was taken of: it comes to the haft, slides on it and leaves it. Nothing where it is never
    /// on it: then its place is the grip's.
    pub(super) fn led_by(&self, posed: &Posed) -> Vec<Led> {
        let Base::File(_, base) = &posed.base else {
            return Vec::new();
        };
        let body = self.bodies.iter().find(|b| b.key == posed.made_on);
        self.led_in(base, body.unwrap_or(&self.bodies[self.three[1]]))
    }

    fn led_in(&self, base: &Clip, body: &Body) -> Vec<Led> {
        // (The weapon in the fist as its grip has it: that is how the movement was taken.)
        let grip: Grip = self.grip_in_hand();
        let Some(second) = grip.second else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for i in 0..base.frames() {
            let pose = base.sample(i as f32 / f32::from(base.fps), body.hips());
            let Some(at) = palm_on(&body.rig(), &pose, &grip) else {
                return Vec::new();
            };
            let off = (at.y - second.off).hypot(at.z);
            let on = 1.0 - ((off - ON.0) / (ON.1 - ON.0)).clamp(0.0, 1.0);
            out.push((at, on * on * (3.0 - 2.0 * on)));
        }
        match out.iter().any(|(_, on)| *on > 0.5) {
            true => out,
            false => Vec::new(),
        }
    }

    /// What goes on under the keys, in a sentence.
    pub fn words_of_base(&self) -> String {
        let Some(posed) = self.posed() else {
            return String::new();
        };
        match posed.base {
            Base::Nothing => "Under your keys: nothing. Begin anew from:".into(),
            Base::File(ref name, _) if name.contains(FILMED) => {
                let film = self.words_of_cut();
                let film = film.unwrap_or("your own movement, as you were filmed".into());
                format!("Under your keys: {film}. Begin anew from:")
            }
            _ => format!(
                "Under your keys: the game's movement, as the {} does it. Begin anew from:",
                words_of(&posed.made_on)
            ),
        }
    }

    /// Its keys are whole poses, with nothing under them.
    pub fn goes_over_nothing(&self) -> bool {
        self.posed().is_some_and(|p| p.base == Base::Nothing)
    }

    /// The left hand is on the weapon where the movement under the keys has it, moment by moment.
    pub fn is_led(&self, left: bool) -> bool {
        left && self.acts(false).is_some_and(|a| !a.led.is_empty())
    }

    /// Keys of his would be thrown away if it began anew.
    pub fn has_work(&self) -> bool {
        self.posed().is_some_and(|p| match p.base {
            Base::File(..) => p.keys.iter().any(|k| !k.is_bare()),
            Base::Nothing => {
                p.keys.len() != 2
                    || p.keys[0].turns != p.keys[1].turns
                    || p.keys[0].offset != p.keys[1].offset
            }
            Base::Game(_) => p.keys.len() > 1,
        })
    }
}

/// What the parts that make a movement of something ask.
impl Desk {
    pub(super) fn end_of(&self, drawn: &Drawn) -> glam::Vec3 {
        let hi = self.grip_in_hand().outline.hi;
        drawn.right.transform_point3(glam::Vec3::X * hi)
    }
}

/// A clip as it lies beside a pose's file, and as it is read again from there.
pub fn as_file(key: &str, clip: &Clip) -> Base {
    let name = name_of_base(key, clip);
    let stem = name.trim_end_matches(".gmk");
    let stem: String = stem.chars().take(limits::MAX_KEY).collect();
    let mut again = Clip::new(&stem, clip.fps, false, clip.stride, Vec::new());
    if let Ok(read) = Clip::from_source(&stem, &clip.to_source()) {
        again = read;
    }
    Base::File(name, Arc::new(again))
}

/// Its keys.
impl Desk {
    pub fn own_keys(&self) -> &[Stop] {
        self.posed().map_or(&[], |p| p.keys.as_slice())
    }

    /// The key the cursor stands on.
    pub fn stop_here(&self) -> Option<usize> {
        self.posed()?.at(self.t).ok()
    }

    /// The key whose way on to the next the cursor is in; none after the last one of what does not
    /// go round.
    pub fn stop_before(&self) -> Option<usize> {
        let posed = self.posed()?;
        let n = posed.keys.len();
        let at = posed.at(self.t).unwrap_or_else(|at| at + n - 1) % n.max(1);
        (n > 1 && (posed.goes_round() || at + 1 < n)).then_some(at)
    }

    /// The cursor beside a key by a frame stands on it: a key an eye cannot tell from it is not
    /// what a drag there means.
    pub(super) fn onto_a_key(&mut self) {
        let near = |k: &&Stop| (k.t - self.t).abs() < STEP * 1.5;
        let on = self.own_keys().iter().any(|k| same(k.t, self.t));
        let there = self.own_keys().iter().find(near).map(|k| k.t);
        if let Some(t) = there.filter(|_| !on && !self.playing) {
            self.stand_at(t);
        }
    }

    pub fn go_to(&mut self, stop: usize) {
        if let Some(t) = self.own_keys().get(stop).map(|k| k.t) {
            self.stand_at(t);
        }
    }

    /// The next key, or the one before; beyond them the end and the start.
    pub(super) fn jump_to_a_key(&mut self, by: i32) {
        let (all, t) = (self.own_keys(), self.t);
        let to = match by > 0 {
            true => all.iter().find(|k| k.t > t + STEP * 0.5),
            false => all.iter().rev().find(|k| k.t < t - STEP * 0.5),
        };
        let end = if by > 0 { self.long().0 } else { 0.0 };
        self.stand_at(to.map_or(end, |k| k.t));
    }

    /// *Add a key*: the pose the body is in at the cursor.
    pub fn add_key(&mut self) {
        let Some(posed) = self.posed().cloned() else {
            return;
        };
        self.posing.lets_go();
        if let Ok(at) = posed.at(self.t) {
            let words = format!(
                "Key {} stands here already. Put the cursor where you want another",
                at + 1
            );
            return self.say(words, true);
        }
        if let Err(why) = self.has_room() {
            return self.say(why, true);
        }
        if self.holds_for_all(&posed) {
            // (It is so everywhere, and here too: from now on the two can be told apart.)
            let mut now = posed.clone();
            now.keys.push(Stop {
                t: on_frame(self.t),
                ..posed.keys[0].clone()
            });
            self.keep();
            self.put_posed(now);
            return self.say(
                "A second key: from here on a drag changes the key at the cursor, and the body goes \
                 from the one to the other and back",
                false,
            );
        }
        let body = self.posed_body();
        let Some(pose) = self.pose_at(&posed, body, self.t) else {
            return;
        };
        if let Some(now) = self.written_at(&posed, body, &pose, posed.places, self.t) {
            self.keep();
            self.put_posed(now);
            let words = format!("A key at {:.2} s, with the pose you see", self.t);
            self.say(words, false);
        }
    }

    /// Whether one more key may stand in it.
    pub(super) fn has_room(&self) -> Result<(), String> {
        let full = self.own_keys().len() >= MOST && self.stop_here().is_none();
        match full {
            true => Err(format!(
                "A movement has {MOST} keys at the most: take one out first"
            )),
            false => Ok(()),
        }
    }

    /// The key at the cursor taken out.
    pub fn take_key_out(&mut self) {
        self.posing.lets_go();
        if let Some(at) = self.bench_key_here() {
            self.keep();
            self.change_row(|p| {
                p.aside.remove(at);
            });
            return self.say(
                "That key of the bench's is out: the others go on without it. Yours are as they were",
                false,
            );
        }
        let Some(at) = self.stop_here() else {
            return self.say(
                "No key stands at the cursor: press a diamond, or Shift and Left or Right",
                true,
            );
        };
        if self.own_keys().len() < 2 {
            return self.say(
                "This is its only key, and it keeps one. To be rid of all of it press As \
                 everybody's",
                true,
            );
        }
        self.keep();
        self.change_row(|p| {
            p.keys.remove(at);
        });
        self.say(
            "The key is out: the body goes from the one before it to the one after",
            false,
        );
    }

    /// The row on the screen changed as it is, without a step of the undo.
    fn change_row(&mut self, by: impl FnOnce(&mut Posed)) {
        if let Some(mut posed) = self.posed().cloned() {
            by(&mut posed);
            self.put_posed(posed);
        }
    }

    /// How the movement goes on from the key before the cursor.
    pub fn ease(&self) -> Option<Ease> {
        Some(self.own_keys().get(self.stop_before()?)?.ease)
    }

    pub fn set_ease(&mut self, ease: Ease) {
        let Some(at) = self.stop_before().filter(|_| self.ease() != Some(ease)) else {
            return;
        };
        self.keep();
        self.change_row(|p| p.keys[at].ease = ease);
    }

    /// A key moved in time, as far as its neighbours leave it room: the step of the undo is the
    /// caller's. The cursor goes along.
    pub fn move_key(&mut self, at: usize, t: f32) {
        let Some(posed) = self.posed() else { return };
        let (n, end) = (posed.keys.len(), self.long().0);
        if at >= n || self.stays(at) {
            return;
        }
        let lo = at.checked_sub(1).map_or(0.0, |i| posed.keys[i].t + STEP);
        // (What goes round: its end is its start's.)
        let last = if posed.goes_round() { end - STEP } else { end };
        let hi = posed.keys.get(at + 1).map_or(last, |k| k.t - STEP);
        let t = on_frame(t.clamp(lo, hi.max(lo)));
        if t != posed.keys[at].t {
            self.change_row(|p| p.keys[at].t = t);
        }
        self.stand_at(t);
    }

    /// The first key of what goes round is its start and its end, and is not moved.
    pub fn stays(&self, at: usize) -> bool {
        at == 0 && self.own_keys()[0].t == 0.0 && self.posed().is_some_and(Posed::goes_round)
    }
}

/// Poses carried from one place to another.
impl Desk {
    /// The pose at the cursor kept, for any key of any of them.
    pub fn copy_pose(&mut self) {
        let (body, grip) = (self.posed_body(), self.grip_in_hand());
        let seen = self
            .posed()
            .and_then(|p| Some((self.seen_at(body, &grip, p, self.t)?, p.places.over)));
        if let Some(((pose, tied), over)) = seen {
            let copied = Copied {
                pose,
                hips: body.hips(),
                grip: *tied.held(),
                over,
                roll: tied.roll,
            };
            self.posing.copied = Some(copied);
            self.say(
                "The pose is copied. Paste puts it where the cursor stands, here or in another \
                 weapon's own",
                false,
            );
        }
    }

    pub fn has_copy(&self) -> bool {
        self.posing.copied.is_some()
    }

    pub fn paste_pose(&mut self) {
        let Some(copied) = self.posing.copied else {
            return self.say(
                "Nothing is copied yet: press Copy pose on a key first",
                true,
            );
        };
        let hips = self.posed_body().hips();
        self.set_whole_pose("Pasted", |tied, _| tied.pasted(&copied, hips));
        // (With the weapon as it was rolled there, in the same step.)
        if self.posing.ran_into.is_none() {
            let said = self.said.clone();
            self.put_roll(copied.roll);
            self.said = said;
        }
    }

    /// Left and right of the trunk, the head and the legs exchanged; the weapon stays before the
    /// shoulders, in the hands that hold it.
    pub fn mirror_pose(&mut self) {
        let posed = self.posed().cloned();
        let body = self.posed_body();
        let was = posed.as_ref().and_then(|p| self.pose_at(p, body, self.t));
        let (Some(posed), Some(was)) = (posed, was) else {
            return;
        };
        let grip = self.grip_in_hand();
        let tied = self.tied_at(body, &grip, &posed, self.t);
        let pulled = tied.standing_as(&was, &mirrored(&was));
        self.set_whole_pose("Mirrored", |_, _| pulled);
    }

    fn set_whole_pose(&mut self, done: &str, by: impl FnOnce(&Tied<'_>, &Pose) -> Pulled) {
        if let Err(why) = self.has_room() {
            return self.say(why, true);
        }
        self.onto_a_key();
        self.keep();
        let many = self.own_keys().len();
        self.change_pose(Joint::Hips, by);
        let key = self.stop_here().map_or(1, |i| i + 1);
        let words = match self.own_keys().len() > many {
            true => format!("{done}, as a new key at {:.2} s", self.t),
            false => format!("{done} into key {key}"),
        };
        self.say(words, false);
    }

    pub fn sees_keys_beside(&self) -> bool {
        let film = self.posed().is_some_and(|p| p.cut.is_some());
        self.posing.ghosts.unwrap_or(!film)
    }

    /// The keys before and after the cursor as they are drawn beside the body, the one before
    /// first; none while it plays.
    pub fn ghosts(&self) -> [Option<Drawn>; 2] {
        let none = [None, None];
        let Some(posed) = self.posed().filter(|p| p.keys.len() > 1) else {
            return none;
        };
        if !self.sees_keys_beside() || self.playing || !self.single() || self.alone() {
            return none;
        }
        let n = posed.keys.len();
        let (before, after) = match posed.at(self.t) {
            Ok(i) => (i.checked_sub(1), i + 1),
            Err(i) => (i.checked_sub(1), i),
        };
        let round = posed.goes_round();
        let before = before.or(round.then_some(n - 1));
        let after = Some(after).filter(|i| *i < n).or(round.then_some(0));
        let after = after.filter(|i| Some(*i) != before);
        let (scene, body) = (self.scene(false), self.shown()[1]);
        [before, after].map(|i| {
            let key = &posed.keys[i?];
            (!same(key.t, self.t)).then(|| scene.pose(body, key.t, 0.0))
        })
    }
}

/// The skill's time.
impl Desk {
    /// A mark put at a second: the other one and the ends stay, with a frame between. The step of
    /// the undo is the caller's.
    pub fn set_part(&mut self, part: Part, t: f32) {
        let end = self.long().0;
        let Some([strike, rest]) = self.posed().and_then(|p| p.marks) else {
            return;
        };
        let marks = match part {
            // (Of a cast the second one has no part: it goes before it.)
            Part::Strike if self.is_a_cast() => {
                let strike = t.clamp(STEP, (end - 2.0 * STEP).max(STEP));
                [strike, rest.max(strike + STEP)]
            }
            Part::Strike => [t.clamp(STEP, (rest - STEP).max(STEP)), rest],
            Part::Rest => [
                strike,
                t.clamp(strike + STEP, (end - STEP).max(strike + STEP)),
            ],
        };
        let marks = marks.map(on_frame);
        if marks != [strike, rest] {
            self.change_row(|p| p.marks = Some(marks));
        }
    }

    pub fn is_a_cast(&self) -> bool {
        self.strikes().is_some_and(|m| m.player.kind == Kind::Cast)
    }

    /// How long the game plays it, seconds.
    pub(super) fn game_long(&self) -> f32 {
        // (What is no blow and no cast has the seconds it was taken with.)
        self.strikes().map_or(self.long().0, |m| m.stop)
    }

    /// The second of the movement that the game shows so long after its start.
    pub(super) fn second_in_game(&self, game: f32) -> f32 {
        let (Some(m), Some(acts)) = (self.strikes(), self.acts(false)) else {
            return game;
        };
        let (state, into) = m.state(game);
        clip_seconds(&acts.clip, state, into, m.timed())
    }

    /// The first of the game's seconds at which it shows this one of the movement.
    pub(super) fn game_second(&self, t: f32) -> f32 {
        let (mut before, mut there) = (0.0, self.game_long());
        for _ in 0..HALVINGS {
            let middle = (before + there) * 0.5;
            match self.second_in_game(middle) >= t {
                true => there = middle,
                false => before = middle,
            }
        }
        if t <= 0.0 { 0.0 } else { there }
    }

    /// It begins to be played, from the cursor or from its start.
    pub(super) fn starts_by_hand(&mut self) {
        let over = self.t >= self.second_in_game(self.game_long()) - FRAME;
        self.posing.clock = if over { 0.0 } else { self.game_second(self.t) };
        self.after = 0.0;
        self.t = self.second_in_game(self.posing.clock);
    }

    /// So many seconds of the game on; its last moment stands for a while before it begins again.
    pub(super) fn goes_on_by_hand(&mut self, secs: f32) {
        self.posing.clock += secs;
        let (long, clock) = (self.game_long(), self.posing.clock);
        self.after = (clock - long).max(0.0);
        self.t = self.second_in_game(clock.min(long));
        if self.after <= PAUSE {
            return;
        }
        (self.posing.clock, self.after) = (0.0, 0.0);
        self.t = self.second_in_game(0.0);
        if !self.looped {
            self.stand_at(self.from);
        }
    }

    /// Where the end of what goes round is not its beginning, and what makes it so.
    pub fn told_of_seam(&self) -> Option<String> {
        let posed = self.posed().filter(|p| p.goes_round())?;
        let (bone, far) = seam(&self.acts(false)?.clip);
        let base = match &posed.base {
            Base::Game(key) => format!("the game's \u{201c}{}\u{201d}", words_of(key)),
            Base::File(name, _) => format!("the movement in {name}"),
            Base::Nothing => return None,
        };
        (far > SEAM).then(|| {
            format!(
                "It jumps where it begins again: the {} is {far:.0} degrees elsewhere at the end. \
                 That is {base} under your keys, which does not go round; your keys do.",
                words_of(rig::NAMES[bone]).to_lowercase()
            )
        })
    }

    /// The one body at a second of its own movement.
    #[cfg(test)]
    pub fn drawn_at(&self, t: f32) -> Drawn {
        self.scene(false).pose(self.shown()[1], t, 0.0)
    }

    /// Where the weapon's end is, centimetres, for whoever measures it.
    #[cfg(test)]
    pub fn tip(&self, drawn: &Drawn) -> glam::Vec3 {
        self.end_of(drawn) * super::bodies::CM
    }
}
