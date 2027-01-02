//! *Show me*: what a refusal is of, put on the bench. A stance that the bench has itself (a
//! carry, a guard, a blow) is simply turned to, at the moment where it is worst. One that it has
//! not (sitting down, getting up, walking, reloading, the weapon on the back) is acted by the
//! build's own code (`gm_content::held`) with the numbers as they are now: the very frames that
//! were counted, and the numbers that move them at the right.

use std::sync::Arc;

use gm_content::held::{self, Frame, World, count};

use super::bodies::{CM, Drawn, PLACES};
use super::desk::{Desk, What};
use super::own::Row;
use super::panel::words_of;
use super::plays::{Player, Who};
use super::verdict::{Refused, at_his_times};

/// A stance of the build's, acted on the three bodies.
pub struct Witness {
    weapon: held::Weapon,
    /// Its key in the count, and its words.
    stance: String,
    words: String,
    /// The body with the most frames of it.
    body: String,
    world: Arc<World>,
    /// Every frame of each body: with the rows as they are, and as the files have them.
    now: Acted,
    saved: Acted,
    /// Of which bodies they are; and the rows changed since.
    of: [usize; 3],
    pub(super) stale: bool,
}

type Acted = [Vec<Frame>; 3];

/// A weapon this deep in a body is one frame too many, for the lanes: what the count says of it.
fn deep(world: &World, body: &held::Body, weapon: &held::Weapon, frame: &Frame) -> f32 {
    let j = count::judge(world, body, weapon, frame.both, frame);
    match j.in_head() || j.in_trunk() {
        true => j.head.max(j.trunk) * CM,
        false => 0.0,
    }
}

/// A frame's place in as many, for a place of the time line.
fn frame_at(at: usize, frames: usize) -> usize {
    at * frames.saturating_sub(1) / (PLACES - 1)
}

impl Desk {
    /// What the build refuses first can be put on the bench: whose button it is, in words.
    pub fn can_show(&self) -> bool {
        self.first_refused().is_some() || self.refused_weapon().is_some()
    }

    /// The first weapon whose own numbers are refused before anything is counted.
    fn refused_weapon(&self) -> Option<String> {
        let mut all: Vec<&String> = self.table.of().values().flatten().collect();
        all.sort_by_key(|w| **w != self.weapon);
        let refused = |w: &&String| !self.refused_of(w).is_empty();
        all.into_iter().find(refused).cloned()
    }

    /// The refusal that is named first, on the bench: its weapon, its body, its stance.
    pub fn show_refused(&mut self) {
        if let Some(weapon) = self.refused_weapon() {
            self.show(&Row::Weapon(weapon.clone()));
            let why = self.refused_of(&weapon).into_iter().next();
            return self.say(format!("Here it is: {}", why.unwrap_or_default()), true);
        }
        match self.first_refused() {
            Some(refused) => self.show_this(&refused),
            None => self.say("Nothing is refused", false),
        }
    }

    /// One refusal on the bench.
    pub(super) fn show_this(&mut self, refused: &Refused) {
        let weapon = refused.over.weapon.clone();
        if self.weapon != weapon {
            self.show(&Row::Weapon(weapon.clone()));
        }
        self.body_on(&refused.body);
        let (runs, key) = match refused.stance.strip_prefix("running ") {
            Some(key) => (true, key),
            None => (false, refused.stance.as_str()),
        };
        let what = match key {
            "idle" | "run" => What::Carry,
            "guard" => What::Guard,
            key => {
                let known = self.abilities.iter().find(|a| a.key == key);
                match known.map(|a| (a.key.clone(), a.kind())) {
                    Some((key, kind)) => {
                        let who = Who::Ability(key);
                        self.look_at(refused.who.clone().unwrap_or(Player { who, kind }));
                        self.run(runs);
                        self.stand_at_the_worst(refused);
                        return self.tell_shown(refused);
                    }
                    None => return self.act_out(refused),
                }
            }
        };
        self.set_what(what);
        self.run(runs || key == "run");
        self.seeks = Some(refused.body.clone());
        self.tell_shown(refused);
    }

    /// The body among the three: in the middle, unless it stands there already.
    fn body_on(&mut self, key: &str) {
        let Some(i) = self.bodies.iter().position(|b| b.key == key) else {
            return;
        };
        if !self.three.contains(&i) {
            self.three[1] = i;
        }
    }

    fn tell_shown(&mut self, refused: &Refused) {
        let (body, weapon) = (words_of(&refused.body), words_of(&refused.over.weapon));
        let mut stance = self.words_of_stance(&refused.stance);
        if let Some(who) = &refused.who {
            stance = self.words_of_player(who);
        }
        let frames = match refused.over.frames {
            1 => "1 frame".into(),
            n => format!("{n} frames"),
        };
        self.say(
            format!(
                "This is what is refused: the {body} with the {weapon}, {stance}: {frames} {}. Change the \
                 numbers at the right until it is clear",
                refused.over.what
            ),
            true,
        );
    }

    /// The cursor at the frame of a blow in which the weapon is deepest in that body.
    fn stand_at_the_worst(&mut self, refused: &Refused) {
        self.seeks = Some(refused.body.clone());
        let Some(world) = self.build.world() else {
            return;
        };
        let world = world.with(self.set.clone());
        let weapon = world.weapons.iter().find(|w| w.key == refused.over.weapon);
        let body = world.bodies.iter().find(|b| b.key == refused.body);
        let (Some(weapon), Some(body)) = (weapon, body) else {
            return;
        };
        let weapon = at_his_times(weapon, &self.abilities);
        let stances = world.stances(body, &weapon);
        let Some(stance) = stances.iter().find(|s| s.name == refused.stance) else {
            return;
        };
        let frames = world.play(body, &weapon, stance);
        let from = (stance.from / held::DT).ceil() as usize;
        let worst = (from..frames.len())
            .map(|i| (i, deep(&world, body, &weapon, &frames[i])))
            .max_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((i, cm)) = worst
            && cm > 0.0
        {
            self.seeks = None;
            self.stand_at((i as f32 + 0.5) * held::DT - stance.from);
        }
    }

    /// A stance that the bench has no page for, acted by the build's own code.
    fn act_out(&mut self, refused: &Refused) {
        let Some(world) = self.build.world().cloned() else {
            return;
        };
        let weapon = world.weapons.iter().find(|w| w.key == refused.over.weapon);
        let Some(weapon) = weapon.map(|w| at_his_times(w, &self.abilities)) else {
            return;
        };
        self.set_what(What::Carry);
        self.run(false);
        let mut witness = Witness {
            weapon,
            words: self.words_of_stance(&refused.stance),
            stance: refused.stance.clone(),
            body: refused.body.clone(),
            world,
            now: Default::default(),
            saved: Default::default(),
            of: self.three,
            stale: false,
        };
        witness.now = self.acted_out(&witness, false);
        witness.saved = self.acted_out(&witness, true);
        self.witness = Some(witness);
        self.marks.stale();
        self.seeks = Some(refused.body.clone());
        self.tell_shown(refused);
    }

    /// The witness' stance on the three bodies, with the rows as they are or as they are saved.
    fn acted_out(&self, witness: &Witness, saved: bool) -> Acted {
        let set = if saved { &self.saved } else { &self.set };
        let world = witness.world.with(set.clone());
        self.three.map(|i| {
            let body = world.bodies.iter().find(|b| b.key == self.bodies[i].key);
            let Some(body) = body else { return Vec::new() };
            let stances = world.stances(body, &witness.weapon);
            let stance = stances.iter().find(|s| s.name == witness.stance);
            stance.map_or(Vec::new(), |s| world.play(body, &witness.weapon, s))
        })
    }

    /// The frames anew where the rows or the bodies are others.
    pub(super) fn act_out_anew(&mut self) {
        let of = self.three;
        let Some(mut witness) = self.witness.take_if(|w| w.stale || w.of != of) else {
            return;
        };
        witness.now = self.acted_out(&witness, false);
        witness.saved = self.acted_out(&witness, true);
        (witness.of, witness.stale) = (of, false);
        self.witness = Some(witness);
        self.marks.stale();
    }

    /// How long the witness' stance is, seconds.
    pub(super) fn acts_out_for(&self) -> Option<f32> {
        let frames = self.witness.as_ref()?.now.iter().map(Vec::len).max()?;
        Some(frames.max(1) as f32 * held::DT)
    }

    /// The three bodies in the witness' stance `t` seconds into it.
    pub(super) fn acted_out_at(&self, saved: bool, t: f32) -> Option<[Drawn; 3]> {
        let w = self.witness.as_ref()?;
        let all = if saved { &w.saved } else { &w.now };
        let drawn = [0, 1, 2].map(|i| {
            let frames = &all[i];
            let at = ((t / held::DT) as usize).min(frames.len().checked_sub(1)?);
            let (f, body) = (&frames[at], &self.bodies[w.of[i]]);
            Some(body.as_counted(f, w.weapon.off.is_some()))
        });
        let [Some(a), Some(b), Some(c)] = drawn else {
            return None;
        };
        Some([a, b, c])
    }

    /// The lanes of the witness: how deep the weapon is by the build's own count.
    pub(super) fn look_at_witness(&mut self, secs: f32) {
        let Some(w) = &self.witness else { return };
        let bodies = w.of.map(|i| {
            let key = &self.bodies[i].key;
            w.world.bodies.iter().find(|b| b.key == *key)
        });
        self.marks.look_by(secs, |at| {
            std::array::from_fn(|lane| {
                let frame = w.now[lane].get(frame_at(at, w.now[lane].len()));
                let both = frame.zip(bodies[lane]);
                both.map_or(0.0, |(f, body)| deep(&w.world, body, &w.weapon, f))
            })
        });
    }

    /// The cursor where the time line has the most of that body, once all of it was looked at.
    pub(super) fn seek_the_worst(&mut self) {
        if !self.marks.settled() {
            return;
        }
        let Some(key) = self.seeks.take() else { return };
        let lane = self.shown().iter().position(|b| b.key == key).unwrap_or(1);
        let places = self.marks.cm.iter().map(|cm| cm[lane]).enumerate();
        let worst = places.max_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((at, cm)) = worst
            && cm > 0.0
            && !self.playing
        {
            self.seek(at as f32 / (PLACES - 1) as f32);
        }
    }

    /// What is on the bench instead of the carry: two lines for the strip.
    pub fn told_of_witness(&self) -> Option<[String; 2]> {
        let w = self.witness.as_ref()?;
        let (weapon, body) = (words_of(&w.weapon.key), words_of(&w.body));
        // (It is acted from where it begins: on their feet.)
        let words = match w.stance.as_str() {
            "rest" => "sitting down, from standing to the ground",
            "rise" => "getting up, from the ground to standing",
            _ => &w.words,
        };
        Some([
            format!(
                "Shown now: {words}, as the game's check acts it. It has the most frames on the \
                 {body}."
            ),
            format!("The numbers at the right are the {weapon}'s carry: they move this too."),
        ])
    }

    /// The carry again.
    pub fn leave_witness(&mut self) {
        self.set_what(What::Carry);
        self.said = Default::default();
    }
}
