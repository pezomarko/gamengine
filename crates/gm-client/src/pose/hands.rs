//! The hands of a weapon's own movement do not turn over (LOOK.md 6.9, "On every body"): what it is
//! begun from is steadied once, for the whole of it, by [`gm_model::steady`], and it is said where.
//! The game's own is left as the game plays it, and marked.

use gm_model::Pose;
use gm_model::clips::Clip;
use gm_model::keyed::Key;
use gm_model::reach::Places;
use gm_model::rig::bone;
use gm_model::steady::{Held, steady};

use super::bodies::{Body, share_of};
use super::desk::Desk;
use super::extremes::{Leap, leaps};
use super::keying::as_file;
use super::panel::words_of;
use super::plays::Kind;
use super::posed::{Base, Posed, STEP, on_frame};

/// From when to when each hand is steadied, seconds: the left one's first.
pub type Stretches = [Vec<(f32, f32)>; 2];

/// What the marks were found of.
#[derive(Clone, Debug, PartialEq)]
pub enum Of {
    Own(Box<Posed>),
    /// The game's: of which change of the tables, and what is on the screen.
    Game(u32, String),
}

fn listed_of(all: &[(f32, f32)]) -> String {
    let each: Vec<String> = all
        .iter()
        .map(|(a, b)| format!("{a:.2} to {b:.2} s"))
        .collect();
    each.join(" and ")
}

impl Desk {
    /// A movement of one body with neither hand turning over in it, and where one did, seconds.
    pub(super) fn steadied(
        &self,
        clip: &Clip,
        body: &Body,
        places: Places,
        on: &[f32],
        cuts: Option<[f32; 2]>,
        round: bool,
    ) -> (Clip, Stretches) {
        let grip = places.grip(&self.grip_in_hand());
        let held = Held {
            rig: body.rig(),
            grip: &grip,
            on,
            cuts: cuts.map(|[from, to]| (from, to)),
            round,
        };
        let (clip, told) = steady(clip, &held);
        let of = |left: bool| {
            let mine = told.iter().filter(|t| t.left == left);
            mine.map(|t| (on_frame(t.from), on_frame(t.to))).collect()
        };
        (clip, [of(true), of(false)])
    }

    /// The movement under a row steadied, where that changes it: of a row that was made before the
    /// bench did it by itself.
    fn base_steadied(&self, posed: &Posed) -> Option<(Clip, Stretches)> {
        let Base::File(_, base) = &posed.base else {
            return None;
        };
        let body = self.bodies.iter().find(|b| b.key == posed.made_on);
        let body = body.unwrap_or(self.posed_body());
        let fps = f32::from(base.fps);
        let on: Vec<f32> = match (posed.both, posed.when.is_empty()) {
            (false, _) => Vec::new(),
            (_, true) => self.led_by(posed).iter().map(|(_, on)| *on).collect(),
            _ => {
                let on = |i: usize| share_of(&posed.when, i as f32 / fps);
                (0..base.frames()).map(on).collect()
            }
        };
        // (A film has the hands where the row has them; the game's movement has them where the grip
        // does.)
        let places = match posed.cut {
            Some(_) => Places {
                left: posed.places.left,
                right: posed.places.taken.or(posed.places.right),
                ..Places::default()
            },
            None => Places::default(),
        };
        let (clip, told) = self.steadied(base, body, places, &on, posed.marks, posed.looped);
        (told != Stretches::default()).then_some((clip, told))
    }

    /// The movement under his keys turns a hand over, and the bench can have it turn slowly.
    pub fn can_steady(&self) -> bool {
        let Some(posed) = self.posed() else {
            return false;
        };
        posed.steadied == Stretches::default() && !self.leaps().is_empty() && {
            // (Asked of the movement itself: a hand that his own keys turn is his to turn.)
            matches!(posed.base, Base::File(..)) && self.base_steadied(posed).is_some()
        }
    }

    /// *Let the hands turn slowly*: the movement under his keys steadied, and his keys as they are.
    pub fn steady_it(&mut self) {
        let Some(was) = self.posed().cloned() else {
            return;
        };
        let Some((clip, told)) = self.base_steadied(&was) else {
            return self.say(
                "No hand turns over in the movement under your keys: what turns here, your own keys \
                 turn. Put the two keys beside it farther apart",
                true,
            );
        };
        let film = matches!(&was.base, Base::File(name, _) if name.contains(super::keying::FILMED));
        let key = match film {
            true => format!("{}{}", was.key(), super::keying::FILMED),
            false => was.key(),
        };
        let mut now = Posed {
            base: as_file(&key, &clip),
            steadied: told,
            ..was.clone()
        };
        self.keys_as_they_were(&was, &mut now);
        let words = self.words_of(&now.steadied);
        self.keep();
        self.posing.lets_go();
        self.put_posed(now);
        self.say(
            format!("{words} Your keys are as they were, and Undo takes it back"),
            false,
        );
    }

    /// The keys of a row over another movement under them: each keeps the body in its pose, but for
    /// a left arm that goes where the weapon is.
    fn keys_as_they_were(&self, was: &Posed, now: &mut Posed) {
        let hips = self.posed_body().hips();
        let (Some(a), Some(b)) = (
            was.laid(&self.set),
            now.clone().laid(&self.set).map(|l| l.base.cloned()),
        ) else {
            return;
        };
        let Some(base) = b else { return };
        for (key, old) in now.keys.iter_mut().zip(&was.keys) {
            if old.is_bare() {
                continue;
            }
            let track = a.track();
            let pose: Pose = track
                .key(old.t)
                .without(&track.aside_at(old.t))
                .over(&a.base.map_or(Pose::REST, |b| b.sample(old.t, hips)), hips);
            let mut made = Key::between(&base.sample(old.t, hips), &pose, hips);
            if was.both {
                let arm = [bone::UPPER_ARM_L, bone::FOREARM_L, bone::HAND_L];
                arm.into_iter()
                    .for_each(|b| made.turn[b] = glam::Quat::IDENTITY);
            }
            made.roll = old.roll;
            key.put(&made);
        }
    }

    fn words_of(&self, [left, right]: &Stretches) -> String {
        let weapon = words_of(&self.weapon);
        let mut said = Vec::new();
        if !left.is_empty() {
            said.push(format!(
                "The left hand turns slowly from {}, by the bench.",
                listed_of(left)
            ));
        }
        if !right.is_empty() {
            said.push(format!(
                "The {weapon} rolls slowly in the right hand from {}, by the bench.",
                listed_of(right)
            ));
        }
        said.join(" ")
    }

    /// Which hands the bench steadied in the movement that is on the screen, and when.
    pub fn words_of_steadied(&self) -> Option<String> {
        let posed = self.posed()?;
        if posed.steadied == Stretches::default() {
            return None;
        }
        let whose = match posed.cut {
            Some(_) => "The film",
            None => "The game",
        };
        Some(format!(
            "{} {whose} has it turn over within a frame or two there.",
            self.words_of(&posed.steadied)
        ))
    }

    /// Where a hand turns over within a frame of the movement on the screen, found anew once it
    /// changed and no point is in the hand. Of the game's own too: that is marked and left.
    pub fn look_for_leaps(&mut self) {
        let shown = !self.alone() && self.witness.is_none() && !self.running;
        let game = shown && (self.strikes().is_some() || self.done().is_some());
        let of = match self.posed() {
            Some(p) => Of::Own(Box::new(p.clone())),
            None if game => {
                let what = format!("{:?} {:?} {}", self.what, self.movement(), self.weapon);
                Of::Game(self.marks.changes, format!("{what} {}", self.three[1]))
            }
            None => {
                self.posing.leaps = None;
                return;
            }
        };
        let known = self.posing.leaps.as_ref().is_some_and(|(o, _)| *o == of);
        if known || self.grabs() || self.pulled {
            return;
        }
        let body = self.shown()[1];
        let scene = self.scene(false);
        let secs = match self.acts(false).filter(|_| self.poses()) {
            Some(acts) => acts.clip.seconds(),
            None => self.long().1,
        };
        let last = (secs / STEP).round() as usize;
        let drawn = (0..=last).map(|i| scene.pose(body, i as f32 * STEP, 0.0));
        let poses = drawn.map(|d| (d.pose, d.second));
        let found = leaps(body, &self.grip_in_hand(), poses);
        self.posing.leaps = Some((of, found));
    }

    pub fn leaps(&self) -> &[Leap] {
        self.posing.leaps.as_ref().map_or(&[], |(_, all)| all)
    }

    /// What turns over at the cursor or under the pointer; else that there are such places.
    pub fn told_of_leaps(&self) -> Option<String> {
        let all = self.leaps();
        let near = |l: &&Leap| (l.t - self.t).abs() < STEP * 1.5 && !self.playing;
        let hot = self.posing.leap.and_then(|i| all.get(i));
        let cure = match self.can_steady() {
            true => "Press \u{201c}Let the hands turn slowly\u{201d}, at the right",
            false => {
                "Put a key just before and just after, and turn that hand in one of them (Shift and \
                 drag)"
            }
        };
        if let Some(leap) = hot.or_else(|| all.iter().find(near)) {
            return Some(format!(
                "At {:.2} s, within one frame, {}. {cure}.",
                leap.t,
                leap.words()
            ));
        }
        match all.len() {
            0 => None,
            1 => Some("The orange mark: there a hand turns over within one frame.".into()),
            n => Some(format!(
                "The {n} orange marks: there a hand turns over within one frame."
            )),
        }
    }

    /// The same of the game's own movement, and what cures it here.
    pub fn told_of_the_game_s_leaps(&self) -> Option<String> {
        let worst = |l: &Leap| l.what.first().map_or(0.0, |w| w.1);
        let all = self.leaps();
        let leap = all.iter().max_by(|a, b| worst(a).total_cmp(&worst(b)))?;
        if self.poses() {
            return None;
        }
        let marks = if all.len() == 1 { "mark" } else { "marks" };
        let cast = self.strikes().is_some_and(|m| m.player.kind == Kind::Cast);
        let cast = if cast { "spell" } else { "movement" };
        Some(format!(
            "The game does this: at {:.2} s, within one frame, {} (the orange {marks}). Made its own, \
             the {cast} has the bench turn that hand slowly.",
            leap.t,
            leap.words()
        ))
    }
}
