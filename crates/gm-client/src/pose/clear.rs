//! *Move the weapon out of the body* (LOOK.md 6.9, "On every body"): one correction of the hands'
//! place and the weapon's turn, found for the whole of a movement and for every body at once, and
//! laid over his keys as a few keys of the bench's own. It is never found a frame at a time: a push
//! that is another in each frame shakes.

use glam::Vec3;
use gm_model::Pose;
use gm_model::blow::{Inside, inside};
use gm_model::grip::Grip;
use gm_model::keyed::{Ease, Key, Timed, Track};

use super::bodies::{Body, CM};
use super::desk::Desk;
use super::joints::Tied;
use super::panel::words_of;
use super::posed::{Posed, STEP, Stop, on_frame, same};

/// The movement is looked at frame by frame, and a long one in no more places than about that.
const PLACES: usize = 160;
/// It comes and goes in so long, seconds; two stretches nearer than twice that are one.
const COMES: f32 = 0.2;
/// Its keys stand about so far apart where it lasts.
const APART: f32 = 0.3;
/// So often a push is looked for, and how much of what is asked for is given each time.
const ROUNDS: usize = 48;
const GIVES: f32 = 0.6;
/// So far out of the skin it is brought, units (1 cm).
const CLEAR: f32 = 0.32;
/// The lever at which a push is half a turn about the fist and half a move of it, units.
const LEVER: f32 = 9.0;
/// The most the hands are moved, units (30 cm), and the weapon is turned, radians.
const FARTHEST: f32 = 9.6;
const ROUND: f32 = 0.8;
/// A push of the hands by so many units, or of the weapon's end by so many, is a large one; and how much of what there was to
/// take out one of them counts for.
const LARGE: (f32, f32) = (5.0, 10.0);
const WEIGHS: f32 = 0.03;
/// A key that takes away less than this share of the whole is not worth having. And so often a push
/// is made smaller while that costs next to nothing.
const WORTH: f32 = 0.006;
const SMALLER: usize = 6;
/// The weapon is in a body when it is deeper in its skin than this, centimetres.
pub const IN: f32 = 0.5;

/// How the hands are moved and the weapon is turned, as the shoulders see it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Push {
    by: Vec3,
    turn: Vec3,
}

/// One key of the correction: a second, and whether it may push there.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Place {
    t: f32,
    pushes: bool,
}

/// A body at one of the places looked at, without the correction.
struct At<'a> {
    tied: Tied<'a>,
    pose: Pose,
    hips: f32,
    arm: f32,
}

/// Where the weapon is the deepest in one body: how deep, centimetres, and at which second.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Deepest {
    pub cm: f32,
    pub t: f32,
}

/// What a push did.
pub struct Moved {
    pub aside: Vec<Stop>,
    /// Of every body of the bench, before and after.
    pub was: Vec<Deepest>,
    pub is: Vec<Deepest>,
    /// How far the weapon's farthest point goes, centimetres, and at which second.
    pub far: Deepest,
    /// The arms end somewhere on the way.
    pub short: bool,
}

struct Search<'a> {
    times: Vec<f32>,
    /// Place by place, body by body.
    at: Vec<Vec<At<'a>>>,
    long: f32,
    looped: bool,
}

impl Search<'_> {
    fn track<'k>(&self, aside: &'k [Timed]) -> Track<'k> {
        Track {
            base: None,
            keys: &[],
            aside,
            secs: self.long,
            looped: self.looped,
        }
    }

    /// Of every place and body: the pose with a correction, and where the weapon is in it.
    fn seen(&self, aside: &[Timed]) -> Vec<Vec<(Pose, Option<Inside>)>> {
        let track = self.track(aside);
        let places = self.times.iter().zip(&self.at);
        let place = |(t, bodies): (&f32, &Vec<At<'_>>)| {
            let key = track.aside_at(*t);
            let one = |at: &At<'_>| {
                let (pose, tied) = at.tied.seen(&key.over(&at.pose, at.hips));
                let grip = tied.drawn();
                (pose, inside(&pose, &tied.rig, &grip, grip.left))
            };
            bodies.iter().map(one).collect()
        };
        places.map(place).collect()
    }

    /// The deepest of each body.
    fn deepest(&self, seen: &[Vec<(Pose, Option<Inside>)>]) -> Vec<Deepest> {
        let mut out = vec![Deepest::default(); self.at.first().map_or(0, Vec::len)];
        for (t, bodies) in self.times.iter().zip(seen) {
            for (to, (_, inside)) in out.iter_mut().zip(bodies) {
                let cm = inside.map_or(0.0, |i| i.deep * CM);
                if cm > to.cm {
                    *to = Deepest { cm, t: *t };
                }
            }
        }
        out
    }

    /// All of it as one number: what is to be brought to nothing.
    fn cost(&self, seen: &[Vec<(Pose, Option<Inside>)>]) -> f32 {
        let all = seen.iter().flatten().filter_map(|(_, i)| *i);
        all.map(|i| (i.deep + CLEAR).max(0.0).powi(2)).sum()
    }

    /// Where the keys of a correction stand: about every stretch in which the weapon is in a body.
    fn places(&self, seen: &[Vec<(Pose, Option<Inside>)>], one: bool) -> Vec<Place> {
        let bad = |bodies: &Vec<(Pose, Option<Inside>)>| {
            let mut all = bodies.iter().filter_map(|(_, i)| *i);
            all.any(|i| i.deep * CM > IN)
        };
        let mut stretches: Vec<(f32, f32)> = Vec::new();
        for (t, _) in self.times.iter().zip(seen).filter(|(_, b)| bad(b)) {
            match stretches.last_mut() {
                Some((_, to)) if *t - *to <= COMES * 2.0 + STEP * 2.0 => *to = *t,
                _ => stretches.push((*t, *t)),
            }
        }
        if one && !stretches.is_empty() {
            return vec![Place {
                t: 0.0,
                pushes: true,
            }];
        }
        let mut out = Vec::new();
        for (from, to) in stretches {
            if from > STEP * 2.0 {
                let t = on_frame((from - COMES).max(0.0));
                out.push(Place { t, pushes: false });
            }
            let parts = ((to - from) / APART).ceil().max(1.0);
            for i in 0..=parts as usize {
                let t = on_frame(from + (to - from) * i as f32 / parts);
                out.push(Place { t, pushes: true });
            }
            if to < self.long - STEP * 2.0 {
                let t = on_frame((to + COMES).min(self.long));
                out.push(Place { t, pushes: false });
            }
        }
        out.dedup_by(|b, a| same(a.t, b.t) || b.t < a.t);
        out
    }

    /// How much each key counts at a second.
    fn shares(places: &[Place], t: f32) -> Vec<(usize, f32)> {
        let after = places.partition_point(|p| p.t <= t);
        match (after.checked_sub(1), places.get(after)) {
            (Some(i), Some(next)) => {
                let u = (t - places[i].t) / (next.t - places[i].t).max(1e-4);
                let u = u * u * (3.0 - 2.0 * u);
                vec![(i, 1.0 - u), (after, u)]
            }
            (Some(i), None) => vec![(i, 1.0)],
            _ => vec![(0, 1.0)],
        }
    }
}

/// A push as the shoulders see it, that takes a point out of a body: partly by a move of the fist,
/// partly by a turn about it, by how far the point is along the weapon.
fn asked(at: &At<'_>, pose: &Pose, inside: &Inside, share: f32) -> Push {
    let back = at.tied.faces(pose).inverse();
    let push = back * inside.way * (inside.deep + CLEAR);
    let arm = back * (inside.at - at.tied.fist(pose));
    let lever = arm.length_squared();
    let across = push - arm * (push.dot(arm) / lever.max(1e-6));
    let turns = lever / (lever + LEVER * LEVER);
    Push {
        by: (push - across * turns) * share,
        turn: arm.cross(across) / lever.max(1e-6) * turns,
    }
}

/// The body the movement was made on, where a key of the correction stands: its hands are moved
/// there, and the other bodies get the same turns.
struct Stand<'a> {
    place: Place,
    tied: Tied<'a>,
    /// As it is seen, and what of that is the row's.
    pose: Pose,
    stored: Pose,
    hips: f32,
    push: Push,
}

impl Stand<'_> {
    /// How far the arms are short of the push, units, and the key it makes.
    fn key(&self) -> (f32, Timed) {
        let (short, key) = match self.place.pushes {
            true => {
                let (short, now) = self.tied.shifted(&self.pose, self.push.by, self.push.turn);
                let now = self.tied.stored(&now);
                (short, Key::between(&self.stored, &now, self.hips))
            }
            false => (0.0, Key::NOTHING),
        };
        let timed = Timed {
            t: self.place.t,
            ease: Ease::Smooth,
            key,
        };
        (short, timed)
    }
}

fn keys_of(stands: &[Stand<'_>]) -> Vec<Timed> {
    stands.iter().map(|s| s.key().1).collect()
}

/// The pushes a little nearer to what every place and body asks for; what nothing asks for is given
/// back, and none goes beyond what the arms have.
fn nearer(
    search: &Search<'_>,
    stands: &mut [Stand<'_>],
    seen: &[Vec<(Pose, Option<Inside>)>],
    arm: f32,
) {
    let places: Vec<Place> = stands.iter().map(|s| s.place).collect();
    let mut sums = vec![(Push::default(), 0.0f32); stands.len()];
    for (i, t) in search.times.iter().enumerate() {
        let asks = search.at[i].iter().zip(&seen[i]);
        let asks = asks.filter_map(|(at, (pose, inside))| {
            let inside = inside.filter(|i| i.deep > -CLEAR)?;
            Some((asked(at, pose, &inside, arm / at.arm), inside.deep + CLEAR))
        });
        for (push, deep) in asks {
            for (k, share) in Search::shares(&places, *t) {
                // (The deeper the more: what grazes one body does not hold back what another needs.)
                let weight = share * share * deep;
                let (sum, all) = &mut sums[k];
                sum.by += push.by * weight;
                sum.turn += push.turn * weight;
                *all += weight;
            }
        }
    }
    let was: Vec<Push> = stands.iter().map(|s| s.push).collect();
    for (k, stand) in stands
        .iter_mut()
        .enumerate()
        .filter(|(_, s)| s.place.pushes)
    {
        let (sum, all) = sums[k];
        let push = &mut stand.push;
        match all > 0.0 {
            true => {
                push.by += sum.by / all * GIVES;
                push.turn += sum.turn / all * GIVES;
            }
            false => (push.by, push.turn) = (push.by * 0.94, push.turn * 0.94),
        }
        // (Beside its neighbours it does not stand out: the hands go one way.)
        for n in [k.checked_sub(1), Some(k + 1)] {
            if let Some(n) = n.filter(|n| places.get(*n).is_some_and(|p| p.pushes)) {
                push.by = push.by.lerp(was[n].by, 0.05);
                push.turn = push.turn.lerp(was[n].turn, 0.05);
            }
        }
        push.by = push.by.clamp_length_max(FARTHEST);
        push.turn = push.turn.clamp_length_max(ROUND);
        if stand.key().0 > CLEAR {
            (stand.push.by, stand.push.turn) = (stand.push.by * 0.85, stand.push.turn * 0.85);
        }
    }
}

/// What the pushes themselves cost beside what there was to take out (`first`): a blow that goes
/// half a metre aside for the last centimetre is no cure.
fn weighs(stands: &[Stand<'_>], first: f32) -> f32 {
    let one = |s: &Stand<'_>| {
        let o = s.tied.held().outline;
        let far = (o.hi - s.tied.held().palm).max(s.tied.held().palm - o.lo);
        (s.push.by / LARGE.0).length_squared() + (s.push.turn * far / LARGE.1).length_squared()
    };
    first * WEIGHS * stands.iter().map(one).sum::<f32>() / stands.len().max(1) as f32
}

/// All of it: what is left in the bodies, and the pushes.
fn whole(search: &Search<'_>, stands: &[Stand<'_>], first: f32) -> f32 {
    search.cost(&search.seen(&keys_of(stands))) + weighs(stands, first)
}

/// The best pushes that are found in so many rounds from the ones there are, and what is left then.
fn better(
    search: &Search<'_>,
    stands: &mut [Stand<'_>],
    first: f32,
    arm: f32,
    rounds: usize,
) -> f32 {
    let mut best = (f32::MAX, stands.iter().map(|s| s.push).collect::<Vec<_>>());
    for _ in 0..rounds {
        let seen = search.seen(&keys_of(stands));
        let left = search.cost(&seen);
        let cost = left + weighs(stands, first);
        if cost < best.0 {
            best = (cost, stands.iter().map(|s| s.push).collect());
        }
        if left <= 0.0 {
            break;
        }
        nearer(search, stands, &seen, arm);
    }
    for (stand, push) in stands.iter_mut().zip(best.1) {
        stand.push = push;
    }
    best.0
}

/// The best correction that is found; the keys that are not worth having left out, and no push
/// larger than it has to be.
fn found(search: &Search<'_>, stands: &mut Vec<Stand<'_>>, first: f32, arm: f32) {
    let mut cost = better(search, stands, first, arm, ROUNDS);
    let mut at = 1;
    while at + 1 < stands.len() {
        if !stands[at].place.pushes {
            at += 1;
            continue;
        }
        let out = stands.remove(at);
        let without = whole(search, stands, first);
        if without <= cost + first * WORTH {
            cost = without;
        } else {
            stands.insert(at, out);
            at += 1;
        }
    }
    cost = better(search, stands, first, arm, ROUNDS / 2);
    for at in 0..stands.len() {
        for _ in 0..SMALLER {
            let was = stands[at].push;
            let push = &mut stands[at].push;
            (push.by, push.turn) = (push.by * 0.85, push.turn * 0.85);
            let less = whole(search, stands, first);
            if less > cost + first * WORTH * 0.2 {
                stands[at].push = was;
                break;
            }
            cost = cost.min(less);
        }
    }
}

impl Desk {
    /// What moves the weapon out of the bodies in a movement; none where it is in none of them.
    fn out_of_the_body(&self, posed: &Posed) -> Option<Moved> {
        let bare = Posed {
            aside: Vec::new(),
            ..posed.clone()
        };
        let laid = bare.laid(&self.set)?;
        let long = laid.secs;
        let frames = (long / STEP).round() as usize;
        let each = (frames / PLACES).max(1);
        let times: Vec<f32> = (0..=frames / each)
            .map(|i| on_frame((i * each) as f32 * STEP).min(long))
            .collect();
        let grip: Grip = self.grip_in_hand();
        let track = laid.track();
        let of = |body: &Body, t: f32| track.pose(t, body.hips());
        let at = |t: &f32| {
            let one = |body| At {
                tied: self.tied_at(body, &grip, &bare, *t),
                pose: of(body, *t),
                hips: body.hips(),
                arm: body.arm(),
            };
            self.bodies.iter().map(one).collect()
        };
        let search = Search {
            at: times.iter().map(at).collect(),
            times,
            long,
            looped: bare.looped,
        };
        let before = search.seen(&[]);
        let was = search.deepest(&before);
        // (One pose that is held, and a round, are pushed as a whole.)
        let places = search.places(&before, bare.looped);
        if places.is_empty() {
            return None;
        }
        let made = self.bodies.iter().find(|b| b.key == bare.made_on);
        let made = made.unwrap_or(self.posed_body());
        let stand = |place: Place| {
            let tied = self.tied_at(made, &grip, &bare, place.t);
            let (pose, tied) = tied.seen(&of(made, place.t));
            Stand {
                place,
                stored: tied.stored(&pose),
                tied,
                pose,
                hips: made.hips(),
                push: Push::default(),
            }
        };
        let mut stands: Vec<Stand<'_>> = places.into_iter().map(stand).collect();
        found(&search, &mut stands, search.cost(&before), made.arm());
        // (The arms end there: a little more of the push would leave them short.)
        let short = stands.iter_mut().any(|s| {
            let was = s.push;
            s.push = Push {
                by: was.by * 1.2,
                turn: was.turn,
            };
            let more = s.key().0;
            s.push = was;
            more > CLEAR
        });
        let keys = keys_of(&stands);
        let after = search.seen(&keys);
        let aside: Vec<Stop> = keys
            .iter()
            .map(|k| {
                let mut stop = Stop {
                    t: k.t,
                    ..Stop::default()
                };
                stop.put(&k.key);
                stop
            })
            .collect();
        let index = self.bodies.iter().position(|b| b.key == made.key);
        let far = self.farthest(&search, index.unwrap_or(0), &before, &after);
        Some(Moved {
            is: search.deepest(&after),
            aside,
            was,
            far,
            short,
        })
    }

    /// How far one body's weapon went, where it went the farthest.
    fn farthest(
        &self,
        search: &Search<'_>,
        body: usize,
        before: &[Vec<(Pose, Option<Inside>)>],
        after: &[Vec<(Pose, Option<Inside>)>],
    ) -> Deepest {
        let mut far = Deepest::default();
        for (i, t) in search.times.iter().enumerate() {
            let tied = &search.at[i][body].tied;
            let [a, b] = [&before[i][body].0, &after[i][body].0].map(|p| tied.ends(p));
            let cm = a.iter().zip(&b).map(|(a, b)| a.distance(*b) * CM);
            let cm = cm.fold(0.0, f32::max);
            if cm > far.cm {
                far = Deepest { cm, t: *t };
            }
        }
        far
    }

    /// *Move the weapon out of the body*: the bench's keys over his, one step of the undo.
    pub fn move_out(&mut self) {
        let Some(posed) = self.posed().cloned() else {
            return;
        };
        let Some(moved) = self.out_of_the_body(&posed) else {
            return self.say(
                "The weapon is in none of the bodies in this movement: there is nothing to move",
                false,
            );
        };
        if moved.aside.iter().all(Stop::is_bare) {
            return self.say(self.not_moved(&moved), true);
        }
        self.keep();
        self.posing.lets_go();
        let (words, bad) = self.words_of_moved(&moved);
        self.put_posed(Posed {
            aside: moved.aside,
            ..posed
        });
        self.say(words, bad);
    }

    fn not_moved(&self, moved: &Moved) -> String {
        let worst = moved.was.iter().zip(&self.bodies);
        let worst = worst.max_by(|a, b| a.0.cm.total_cmp(&b.0.cm));
        let (deep, body) = worst.map_or((0.0, ""), |(d, b)| (d.cm, b.key.as_str()));
        format!(
            "No push was found that takes it farther out: it is {deep:.0} cm in the {}. Drag the hands \
             away from the chest there, and press again",
            words_of(body)
        )
    }

    /// What it moved, by how much, and what is left; and whether anything is.
    fn words_of_moved(&self, moved: &Moved) -> (String, bool) {
        let many = |all: &[Deepest]| all.iter().filter(|d| d.cm > IN).count();
        let (was, is) = (many(&moved.was), many(&moved.is));
        let n = self.bodies.len();
        let keys = moved.aside.len();
        let done = format!(
            "The weapon goes up to {:.0} cm aside ({:.2} s), in {keys} green {} of the bench's",
            moved.far.cm,
            moved.far.t,
            if keys == 1 { "key" } else { "keys" },
        );
        if is == 0 {
            return (
                format!(
                    "{done}: it was in {was} of the {n} bodies and is in none now. Undo takes it back whole"
                ),
                false,
            );
        }
        let left = self.left_in(&moved.is);
        let why = if moved.short {
            "the arms go no farther there"
        } else {
            "what frees one body or moment there puts it into another"
        };
        (
            format!("{done}. It is still in {left}: {why}. Drag the hands farther out there"),
            true,
        )
    }

    /// `the Whelp (3 cm at 1.50 s)`, the deepest first, three at the most.
    fn left_in(&self, all: &[Deepest]) -> String {
        let mut left: Vec<(&Deepest, &Body)> = all.iter().zip(&self.bodies).collect();
        left.retain(|(d, _)| d.cm > IN);
        left.sort_by(|a, b| b.0.cm.total_cmp(&a.0.cm));
        let more = left.len().saturating_sub(3);
        let mut words: Vec<String> = left
            .iter()
            .take(3)
            .map(|(d, b)| format!("the {} ({:.0} cm at {:.2} s)", words_of(&b.key), d.cm, d.t))
            .collect();
        if more > 0 {
            words.push(format!("{more} more"));
        }
        words.join(", ")
    }

    /// The weapon is somewhere in one of the bodies.
    pub fn goes_into_a_body(&self) -> bool {
        let all = self.every.counts.iter().flatten();
        all.map(|c| c.inside).fold(-1.0, f32::max) > IN
    }

    /// Which keys are the bench's, and what is done with them.
    pub fn words_of_bench_keys(&self) -> String {
        let Some(posed) = self.posed() else {
            return String::new();
        };
        let n = posed.aside.len();
        let keys = match n {
            1 => "1 green key is the bench's: it moves the weapon out".to_string(),
            n => format!("{n} green keys are the bench's: they move the weapon out"),
        };
        let one = match self.holds_for_all(posed) || posed.keys.len() == 1 && posed.looped {
            true => "Drag a point: that goes into your key, and the bench's stays over it.",
            false => {
                "Press one: there a drag changes it, and Del takes it out. Everywhere else a drag is \
                 yours, under them."
            }
        };
        format!("{keys}, and yours are as you set them. {one}")
    }

    /// The bench's keys taken out: the movement is as he set it.
    pub fn take_aside_out(&mut self) {
        let Some(mut posed) = self.posed().cloned().filter(|p| !p.aside.is_empty()) else {
            return;
        };
        self.keep();
        self.posing.lets_go();
        posed.aside.clear();
        self.put_posed(posed);
        self.say(
            "The bench's keys are out: the movement is yours alone again, and the weapon where you \
             had it",
            false,
        );
    }

    /// The key of the bench's that the cursor stands on, where none of his is.
    pub fn bench_key_here(&self) -> Option<usize> {
        self.bench_key_at(self.posed()?, self.t)
    }

    pub fn go_to_bench_key(&mut self, i: usize) {
        if let Some(t) = self.posed().and_then(|p| Some(p.aside.get(i)?.t)) {
            self.stand_at(t);
        }
    }

    /// The key of the bench's that a drag at a second changes: one that stands there where none of
    /// his does.
    pub(super) fn bench_key_at(&self, posed: &Posed, t: f32) -> Option<usize> {
        if self.holds_for_all(posed) || posed.at(t).is_ok() {
            return None;
        }
        posed.aside.iter().position(|k| same(k.t, t))
    }
}
