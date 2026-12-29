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

use super::bodies::{Body, CM, Does, Doing, Drawn, Scene};
use super::desk::{Desk, FRAME};
use super::joints::{Joint, Led, Pulled};
use super::moves::Move;
use super::panel::words_of;
use super::plays::Kind;
use super::posed::{Base, MOST, Posed, STEP, Stop, key_of, name_of_base, on_frame, same};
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
const FILMED: &str = "-film";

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
        Spread {
            frames: [strike, rest, end],
            secs: [windup, windup + active, stop],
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
        let (base, both) = self.taken_of(Doing::Does(does), &seconds, body, &key);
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
            base,
            both,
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
            long,
            keys: Vec::new(),
            ..game
        };
        for t in ends {
            let now = self.written_at(&posed, body, &stands.pose, Places::default(), t);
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
        let (base, both) = self.taken_of(Doing::Strikes(&m), &seconds, body, &key);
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
            base,
            both,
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
            long: spread.long(),
            marks: Some(spread.marks()),
            ..self.bare(body)
        };
        for t in [0.0, spread.long()] {
            let now = self.written_at(&posed, body, &stands.pose, Places::default(), t);
            posed = now.unwrap_or(posed);
        }
        self.begins_as_this(posed);
        self.say(
            "It stands from its start to its end, and nothing lies under it. Put the cursor on the \
             time line, drag a point: that makes a key",
            false,
        );
    }

    /// The row of the movement on the screen, without anything in it.
    fn bare(&self, body: &Body) -> Posed {
        Posed {
            looped: false,
            weapon: self.weapon.clone(),
            action: self.action().unwrap_or_default(),
            base: Base::Nothing,
            made_on: body.key.clone(),
            both: false,
            places: Places::default(),
            long: STEP,
            marks: None,
            keys: Vec::new(),
        }
    }

    fn begins_as_this(&mut self, posed: Posed) {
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

    /// That movement as a clip, as one body is drawn in it, and whether the left hand is on the
    /// weapon for any of it.
    fn taken_of(
        &self,
        doing: Doing<'_>,
        seconds: &Seconds<'_>,
        body: &Body,
        key: &str,
    ) -> (Base, bool) {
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
        (as_file(key, &clip), both && self.holds_two())
    }

    /// Where the movement under a row has the left hand on the weapon, frame by frame, on the body
    /// it was taken of: it comes to the haft, slides on it and leaves it. Nothing where it is never
    /// on it: then its place is the grip's.
    pub(super) fn led_by(&self, posed: &Posed) -> Vec<Led> {
        let Base::File(_, base) = &posed.base else {
            return Vec::new();
        };
        let body = self.bodies.iter().find(|b| b.key == posed.made_on);
        let body = body.unwrap_or(&self.bodies[self.three[1]]);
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
                "Under your keys: your own movement, as you were filmed. Begin anew from:".into()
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

/// A filmed take's movement made the weapon's own.
impl Desk {
    /// What the button on an opened take makes, or why it makes nothing.
    pub fn makes_of_take(&self) -> Result<String, String> {
        let take = self.acted().ok_or("No take is open")?;
        let (_, m) = take.game().map_err(|why| {
            format!("{why}: a movement is made for a skill of the game, so that it has its times")
        })?;
        let weapon = words_of(&self.weapon);
        match self.action_of(m) {
            Some(action) => Ok(format!(
                "Make it the {weapon}'s own {}",
                self.words_of_action(&self.weapon, &action)
            )),
            None => Err(format!(
                "A guard is set by hand: press {} in the list, then Make it the {weapon}'s own",
                key_of(&self.weapon, "guard")
            )),
        }
    }

    fn action_of(&self, m: &Move) -> Option<String> {
        let key = m.player.ability()?;
        (m.player.kind != Kind::Guard).then(|| key.to_string())
    }

    /// The weapon has one of its own for the skill that was filmed.
    pub fn has_own_of_take(&self) -> bool {
        let action = self.acted().and_then(|a| self.action_of(&a.game().ok()?.1));
        let key = action.map(|a| key_of(&self.weapon, &a));
        key.is_some_and(|key| self.table.rows.poses.contains_key(&key))
    }

    /// The open take from its start mark to its end mark is the movement under the keys of the
    /// weapon's own, with a key that changes nothing every quarter of a second: one that is
    /// corrected leaves the rest of the film as it was.
    pub fn make_of_take(&mut self) {
        self.posing.asks = None;
        if let Err(why) = self.makes_of_take() {
            return self.say(why, true);
        }
        let Some((take, m)) =
            (self.acted()).and_then(|a| Some((a.take.clone(), a.game().ok()?.1.clone())))
        else {
            return;
        };
        let (from, to) = take.marks;
        let fps = f32::from(take.clip.fps);
        let last = (((to - from) * fps).round() as usize).max(4);
        let (mut data, mut tips) = (Vec::new(), Vec::new());
        for i in 0..=last {
            let t = from + i as f32 / fps;
            let pose = take.clip.sample(t, 1.0);
            let mut turns = [glam::Quat::IDENTITY; DRIVEN];
            turns.copy_from_slice(&pose.rot[..DRIVEN]);
            data.extend_from_slice(&pack_frame(&turns, pose.offset));
            tips.extend(self.acting(false, t).map(|d| self.end_of(&d)));
        }
        let clip = Clip::new("filmed", take.clip.fps, false, 0.0, data);
        let long = clip.seconds();
        let action = self.action_of(&m).unwrap_or_default();
        let key = format!("{}{FILMED}", key_of(&self.weapon, &action));
        let places = self.places_of(take.hands.filter(|_| !take.both.is_empty()));
        // (Where it lands nobody has said: a guess about the weapon's fastest moment, as wide as the
        // skill's active part is in the skill.)
        let steps = tips.windows(2).map(|w| w[0].distance(w[1])).enumerate();
        let fastest = steps.max_by(|a, b| a.1.total_cmp(&b.1)).map_or(0, |s| s.0);
        let share = (m.act.active / m.stop.max(0.1)).clamp(0.02, 0.5);
        let strike = (fastest as f32 / fps).clamp(STEP, long - 3.0 * STEP);
        let rest = (strike + share * long).clamp(strike + STEP, long - STEP);
        let actor = self.actor.unwrap_or(self.three[1]);
        self.three[1] = actor;
        self.close_take();
        self.run(false);
        self.look_at(m.player.clone());
        let step = (long / (MOST as f32 * 0.5)).max(0.25);
        let keys = (0..).map(|i| i as f32 * step);
        let keys = keys.take_while(|t| *t < long - step * 0.5).chain([long]);
        let posed = Posed {
            base: as_file(&key, &clip),
            both: !take.both.is_empty() && self.holds_two(),
            places,
            marks: Some([on_frame(strike), on_frame(rest)]),
            keys: keys
                .map(|t| Stop {
                    t: on_frame(t),
                    ..Stop::default()
                })
                .collect(),
            long: 0.0,
            ..self.bare(&self.bodies[actor])
        };
        self.begins_as_this(posed);
        let name = self.name_of_posed(&self.pose_key().unwrap_or_default());
        self.say(
            format!(
                "{} is your filmed movement now. The two gold marks are a guess at where it lands \
                 and is over: put them right",
                capital(&name)
            ),
            false,
        );
    }

    /// Two places in centimetres from the weapon's foot, the right hand's and the left's.
    fn places_of(&self, hands: Option<(f32, f32)>) -> Places {
        let o = self.grip_in_hand().outline;
        let place = |cm: f32| (o.lo + cm / CM).clamp(o.lo, o.hi.max(o.lo));
        let tidy = |v: f32| (v * 100.0).round() / 100.0;
        hands.map_or(Places::default(), |(right, left)| Places {
            right: Some(tidy(place(right))),
            left: Some(tidy(place(left))),
        })
    }

    fn end_of(&self, drawn: &Drawn) -> glam::Vec3 {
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
        let body = self.posed_body();
        let hips = body.hips();
        let pose = self.posed().and_then(|p| self.pose_at(p, body, self.t));
        if let Some(pose) = pose {
            self.posing.copied = Some((pose, hips));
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
        let Some((pose, hips)) = self.posing.copied else {
            return self.say(
                "Nothing is copied yet: press Copy pose on a key first",
                true,
            );
        };
        let share = self.posed_body().hips() / hips.max(1.0);
        let pose = Pose {
            offset: pose.offset * share,
            ..pose
        };
        self.set_whole_pose("Pasted", |_, places| Pulled {
            pose,
            places,
            told: None,
        });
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

    fn set_whole_pose(&mut self, done: &str, by: impl FnOnce(&Pose, Places) -> Pulled) {
        if let Err(why) = self.has_room() {
            return self.say(why, true);
        }
        self.onto_a_key();
        self.keep();
        let many = self.own_keys().len();
        self.change_pose(Joint::Hips, |tied, was| by(was, tied.places));
        let key = self.stop_here().map_or(1, |i| i + 1);
        let words = match self.own_keys().len() > many {
            true => format!("{done}, as a new key at {:.2} s", self.t),
            false => format!("{done} into key {key}"),
        };
        self.say(words, false);
    }

    /// The keys before and after the cursor as they are drawn beside the body, the one before
    /// first; none while it plays.
    pub fn ghosts(&self) -> [Option<Drawn>; 2] {
        let none = [None, None];
        let Some(posed) = self.posed().filter(|p| p.keys.len() > 1) else {
            return none;
        };
        if !self.posing.ghosts || self.playing || !self.single() || self.alone() {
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

    /// How its parts come to the skill's own times, in a line.
    pub fn words_of_times(&self) -> String {
        let (Some(m), Some([strike, rest])) = (self.strikes(), self.posed().and_then(|p| p.marks))
        else {
            return String::new();
        };
        let part = |yours: f32, game: f32| match (yours - game).abs() < 0.02 {
            true => format!("{game:.2} s"),
            false => format!("{game:.2} s (yours: {yours:.2})"),
        };
        let act = m.act;
        if self.is_a_cast() {
            return format!(
                "Play keeps the skill's own time, as the game would: the spell leaves after {}. Drag \
                 its gold mark to where it leaves in your movement.",
                part(strike, act.windup)
            );
        }
        format!(
            "Play keeps the skill's own times, as the game would: wind-up {}, cut {}, after it {}. \
             Drag the two gold marks to where they are in your movement.",
            part(strike, act.windup),
            part(rest - strike, act.active),
            part(self.long().0 - rest, act.recover)
        )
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
        self.end_of(drawn) * CM
    }
}
