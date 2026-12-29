//! What is on the screen on every body there is (LOOK.md 6.9, "On every body"): all of them in a
//! sheet at the cursor's moment, and for each how deep the weapon goes into it, how far the left
//! palm is off it and how far a foot is off the floor, at every moment. Looked at a little a frame,
//! as the marks are: a point that is dragged is not held up by it.

use gm_model::blow::inside;
use gm_model::grip::second_gap;
use gm_model::rig::bone;
use gm_model::skin_matrices;

use super::bodies::{Body, CM, Drawn, PLACES};
use super::clear::IN;
use super::desk::Desk;
use super::panel::words_of;
use super::posed::STEP;
use super::whose::listed;

/// A left palm farther than this off its place on the weapon is not on it, centimetres, and a foot
/// farther than this off the floor does not stand.
pub const OFF: f32 = 3.0;

/// What is counted, centimetres each: how deep the weapon is in the body's skin (less than nothing:
/// out of it), how far the left palm is from its place on the weapon, how high the feet are over the
/// floor (less than nothing: in it).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Count {
    pub inside: f32,
    pub palm: f32,
    pub foot: f32,
}

/// The worst of one of them, and at which second.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Worst {
    pub cm: f32,
    pub t: f32,
}

/// Every body at every place of the time line.
#[derive(Default)]
pub struct Every {
    /// The seconds looked at; place by place, body by body.
    pub times: Vec<f32>,
    pub counts: Vec<Vec<Count>>,
    left: usize,
    next: usize,
    /// Of which change it is, and how long what is on the screen was.
    of: Option<(u32, f32)>,
}

impl Every {
    /// All of it was looked at since the last change.
    pub fn settled(&self) -> bool {
        self.left == 0
    }

    /// The place nearest to a second.
    pub fn at(&self, t: f32) -> Option<&Vec<Count>> {
        let far = |i: &usize| (self.times[*i] - t).abs();
        let near = (0..self.times.len()).min_by(|a, b| far(a).total_cmp(&far(b)))?;
        self.counts.get(near)
    }

    /// The worst of a body: its deepest, its palm, its foot the farthest off either way.
    pub fn worst(&self, body: usize) -> [Worst; 3] {
        let mut out = [Worst::default(); 3];
        for (t, all) in self.times.iter().zip(&self.counts) {
            let Some(c) = all.get(body) else { continue };
            // (A weapon that is out of the body is no worst of it.)
            for (to, cm) in out.iter_mut().zip([c.inside.max(0.0), c.palm, c.foot]) {
                if cm.abs() > to.cm.abs() {
                    *to = Worst { cm, t: *t };
                }
            }
        }
        out
    }
}

impl Desk {
    /// All the bodies are seen, and not the one or the three.
    pub fn sheet(&self) -> bool {
        self.posing.sheet && !self.alone() && self.witness.is_none()
    }

    /// Every body in the moment at the cursor.
    pub fn drawn_on_all(&self) -> Vec<Drawn> {
        let scene = self.scene(false);
        let one = |b| scene.pose(b, self.t, self.after);
        self.bodies.iter().map(one).collect()
    }

    /// Look on at every body, for `secs` seconds: of a weapon's own movement always, of the game's
    /// while all are seen.
    pub(super) fn look_at_every(&mut self, secs: f32) {
        if self.alone() || self.witness.is_some() || !(self.poses() || self.sheet()) {
            return;
        }
        let long = self.long().1;
        let mut every = std::mem::take(&mut self.every);
        let of = Some((self.marks.changes, long));
        if every.of != of {
            // (His own frame by frame; the game's is begun anew for each, and is looked at in fewer.)
            let places = match self.poses() {
                true => ((long / STEP).round() as usize + 1).min(PLACES * 20),
                false => PLACES,
            };
            let last = places.saturating_sub(1).max(1);
            every.times = (0..=last).map(|i| long * i as f32 / last as f32).collect();
            every.counts.resize(last + 1, Vec::new());
            (every.of, every.left, every.next) = (of, last + 1, every.next % (last + 1));
        }
        let began = std::time::Instant::now();
        while every.left > 0 && began.elapsed().as_secs_f32() < secs {
            let t = every.times[every.next];
            let counts = self.bodies.iter().map(|b| self.count(b, t));
            every.counts[every.next] = counts.collect();
            every.next = (every.next + 1) % every.times.len();
            every.left -= 1;
        }
        self.every = every;
    }

    /// One body at one second.
    pub(super) fn count(&self, body: &Body, t: f32) -> Count {
        let drawn = self.scene(false).pose(body, t, 0.0);
        let own = self.posed();
        let grip = self.grip_in_hand();
        let held = own.map_or(grip, |p| p.places.grip(&grip));
        let rig = body.rig();
        let palm = match own {
            Some(posed) => self.tied_at(body, &grip, posed, t).off_it(&drawn.pose),
            None if drawn.second => second_gap(&drawn.pose, &rig, &grip, grip.left).unwrap_or(0.0),
            None => 0.0,
        };
        let skin = skin_matrices(&body.pivots, body.mask, &drawn.pose);
        let high = [bone::FOOT_L, bone::FOOT_R].map(|b| {
            let pivot = body.pivots[b];
            (skin[b].transform_point3(pivot).z - pivot.z) * CM
        });
        // (In a held pose both feet are to stand. In a movement one of them leaves the floor on
        // purpose: there it is the lower one.)
        let stands = match own {
            Some(p) => p.keys.len() == 1 && p.goes_round() && self.done().is_none(),
            None => self.strikes().is_none() && self.done().is_none() && !self.running,
        };
        let [a, b] = high;
        let farther = (a.abs() > b.abs()) == stands || a == b;
        Count {
            inside: inside(&drawn.pose, &rig, &held, held.left).map_or(-99.0, |i| i.deep * CM),
            palm: palm * CM,
            foot: match (stands, farther) {
                (true, true) => a,
                (true, false) => b,
                (false, _) => a.min(b),
            },
        }
    }

    /// In how many bodies the weapon is somewhere, in words; none before all was looked at.
    pub fn told_of_every(&self) -> Option<(String, bool)> {
        let every = &self.every;
        if every.of.is_none() || every.counts.iter().any(Vec::is_empty) {
            return None;
        }
        let n = self.bodies.len();
        let worst: Vec<[Worst; 3]> = (0..n).map(|b| every.worst(b)).collect();
        let into: Vec<usize> = (0..n).filter(|b| worst[*b][0].cm > IN).collect();
        let deepest = into
            .iter()
            .max_by(|a, b| worst[**a][0].cm.total_cmp(&worst[**b][0].cm));
        let off: Vec<String> = (0..n)
            .filter(|b| worst[*b][1].cm > OFF)
            .map(|b| {
                format!(
                    "the {} ({:.0} cm)",
                    words_of(&self.bodies[b].key),
                    worst[b][1].cm
                )
            })
            .collect();
        let mut words = match deepest {
            None => format!("The weapon is clear of all {n} bodies, all the way through."),
            Some(b) => {
                let at = worst[*b][0];
                format!(
                    "The weapon goes into {} of the {n} bodies: the deepest {:.0} cm, into the {} at \
                     {:.2} s.",
                    into.len(),
                    at.cm,
                    words_of(&self.bodies[*b].key),
                    at.t
                )
            }
        };
        if !off.is_empty() {
            words += &format!(
                " The left hand comes off it on {}: the arm is too short there. Bring the right hand \
                 nearer to the chest.",
                listed(&off)
            );
        }
        Some((words, !into.is_empty() || !off.is_empty()))
    }

    /// What of a moment is on which body, the deepest first: for whoever points at the lane.
    pub fn told_of_place(&self, place: usize) -> Option<(String, usize)> {
        let (t, all) = (*self.every.times.get(place)?, self.every.counts.get(place)?);
        let mut into: Vec<(usize, f32)> = (all.iter().map(|c| c.inside).enumerate()).collect();
        into.retain(|(_, cm)| *cm > IN);
        into.sort_by(|a, b| b.1.total_cmp(&a.1));
        let palm = all.iter().map(|c| c.palm).enumerate();
        let palm = palm
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .filter(|p| p.1 > OFF);
        let body = into.first().map(|i| i.0).or(palm.map(|p| p.0))?;
        let named = |b: usize| words_of(&self.bodies[b].key);
        let mut deep: Vec<String> = into
            .iter()
            .take(3)
            .map(|(b, cm)| format!("{cm:.0} cm into the {}", named(*b)))
            .collect();
        if into.len() > 3 {
            deep.push(format!("into {} more", into.len() - 3));
        }
        let mut said = Vec::new();
        if !deep.is_empty() {
            said.push(format!("the weapon goes {}", deep.join(", ")));
        }
        if let Some((b, cm)) = palm {
            said.push(format!(
                "the left palm is {cm:.0} cm off it on the {}",
                named(b)
            ));
        }
        let words = format!(
            "At {t:.2} s {}. Press: the {} is seen there",
            said.join("; "),
            named(body)
        );
        Some((words, body))
    }

    /// A body of the sheet is the large one from here on.
    pub fn make_large(&mut self, body: usize) {
        self.three[1] = body.min(self.bodies.len() - 1);
        (self.posing.sheet, self.posing.large) = (false, true);
        self.posing.always = true;
        self.posing.lets_go();
        self.marks.stale();
    }

    /// The lane pressed at one of its places: that moment, on the body that has the worst of it.
    pub fn go_to_place(&mut self, place: usize) {
        let Some((_, body)) = self.told_of_place(place) else {
            return;
        };
        let t = self.every.times[place];
        if !self.sheet() {
            self.make_large(body);
        }
        self.stand_at(t);
    }
}
