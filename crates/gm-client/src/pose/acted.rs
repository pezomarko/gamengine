//! His whole body on the bench (LOOK.md 6.9, "His whole body, filmed"): a take of the format 2
//! played on one body with the weapon in its hands, at the film's own pace, and the film beside it
//! in the same second. What the game plays of that skill today stands in its place at a press.
//! Nothing of it is in a table, and no build is asked: the clip comes out of the take's folder.

use gm_model::clips::ClipSet;

use super::bodies::{Acts, CM, Doing, Drawn, Scene};
use super::desk::{Desk, FRAME, lay};
use super::film::{Film, Seen};
use super::moves::{Asked, Hidden, Move};
use super::panel::words_of;
use super::plays::{Kind, Player, Who};
use super::whole::{LEAST, Whole};

/// The body it is shown on at first: a man of his build in close clothes, whose legs are seen.
const FIRST: &str = "veteran";
/// How long the last moment stands before it begins again, seconds.
const RESTS: f32 = 0.4;

/// The take that is played.
pub struct Acted {
    pub take: Whole,
    film: Film,
    size: (u32, u32),
    /// The bench's grips with the weapon as he held it, and his movement.
    set: ClipSet,
    acts: Acts,
    /// What the game plays of the skill with the weapon that is held, or why there is nothing.
    game: Result<(ClipSet, Move), String>,
    against: bool,
    turns: bool,
    /// The second of the clip, and how long the last moment has stood.
    pub t: f32,
    rested: f32,
    /// Where it was begun to be played from.
    begun: f32,
}

/// One of the two marks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Start,
    End,
}

impl Desk {
    /// A take of his whole body put on the bench.
    pub fn open_whole(&mut self, take: Whole) -> Result<(), String> {
        let mut film = Film::default();
        let size = film.at(&take.dir, 0)?.size;
        self.close_take();
        let lacks = match take.show.clone() {
            Some(weapon) => self.shown_with(&weapon).err(),
            None => None,
        };
        self.playing = false;
        if self.actor.is_none() {
            let first = self.bodies.iter().position(|b| b.key == FIRST);
            self.actor = Some(first.unwrap_or(self.three[1]));
        }
        let (set, acts) = self.laid_with(&take);
        let game = self.game_plays(take.skill.as_deref());
        self.said = Default::default();
        if let Some(lacks) = lacks {
            self.say(lacks, true);
        }
        self.acted = Some(Acted {
            film,
            size,
            set,
            acts,
            game,
            against: false,
            turns: true,
            t: take.marks.0,
            rested: 0.0,
            begun: take.marks.0,
            take,
        });
        Ok(())
    }

    pub fn acted(&self) -> Option<&Acted> {
        self.acted.as_ref()
    }

    /// Another weapon was taken: his movement is played with that one.
    pub(super) fn lay_acted(&mut self) {
        let Some(mut a) = self.acted.take() else {
            return;
        };
        (a.set, a.acts) = self.laid_with(&a.take);
        a.game = self.game_plays(a.take.skill.as_deref());
        a.against &= a.game.is_ok();
        self.acted = Some(a);
    }

    /// The bench's grips, with the weapon that is held where his hands had it, and his movement. (The game has one place a weapon for either hand, whoever swings it how: his
    /// right hand before his left is in no table, and is laid here for the look of it.)
    fn laid_with(&self, take: &Whole) -> (ClipSet, Acts) {
        let mut set = self.set.clone();
        let held = set.holds.iter().position(|(k, _)| *k == self.arms.right);
        if let Some(grip) = held.and_then(|i| set.grips.get_mut(i)) {
            let (lo, hi) = (grip.outline.lo, grip.outline.hi);
            let place = |cm: f32| (lo + cm / CM).clamp(lo, hi.max(lo));
            if let (Some((right, left)), Some(second)) = (take.hands, &mut grip.second) {
                grip.palm = place(right);
                (second.at, second.apart) = (place(left) - grip.palm, 0.0);
            }
        }
        let acts = Acts {
            clip: take.clip.clone(),
            both: take.both.clone(),
            places: Default::default(),
            led: Vec::new(),
            fps: 0.0,
            rolls: Vec::new(),
            stays_on: String::new(),
        };
        (set, acts)
    }

    /// What the game plays of the skill today: its own rows and times, whatever is set here.
    pub(super) fn game_plays(&self, skill: Option<&str>) -> Result<(ClipSet, Move), String> {
        let Some(skill) = skill else {
            return Err(
                "This take does not say which skill it is: there is nothing of the game's \
                        to compare it with"
                    .into(),
            );
        };
        if self.does_of(skill).is_some() {
            return Err(format!(
                "What the game plays of it is on the line {} of the list: here is your film alone",
                super::posed::key_of(&self.weapon, skill)
            ));
        }
        let known = self.game_abilities.iter().find(|a| a.key == skill);
        let known = known.ok_or(format!(
            "The game has no skill \u{201c}{}\u{201d} yet: there is nothing to compare this with",
            words_of(skill)
        ))?;
        let mut rows = self.table.rows.clone();
        rows.plays = self.table.game.clone();
        for (key, blow) in &self.table.game_blows {
            rows.blows.insert(key.clone(), blow.clone());
        }
        let mut set = self.set.clone();
        lay(&mut set, &self.table, &rows, &self.game_abilities);
        let names: Vec<String> = rows.blows.keys().cloned().collect();
        let here = self.asked(&names);
        let asked = Asked {
            set: &set,
            abilities: &self.game_abilities,
            ..here
        };
        let kind = match known.guards {
            true => Kind::Guard,
            false => known.kind(),
        };
        let played = asked.played(&Player {
            who: Who::Ability(skill.to_string()),
            kind,
        });
        Ok((set, played))
    }

    /// The one body in the take's second `t`: in his movement, or in the game's (`against`), which
    /// goes at its own pace from his start mark on.
    pub(super) fn acting(&self, against: bool, t: f32) -> Option<Drawn> {
        let a = self.acted.as_ref()?;
        let body = self.shown()[1];
        let scene = |set, doing| Scene {
            set,
            arms: &self.arms,
            doing,
            running: false,
        };
        Some(match (&a.game, against) {
            (Ok((set, played)), true) => {
                let on = (t - a.take.marks.0).max(0.0);
                let after = (on - played.stop).clamp(0.0, RESTS);
                scene(set, Doing::Strikes(played)).pose(body, on.min(played.stop), after)
            }
            _ => scene(&a.set, Doing::Acts(&a.acts)).pose(body, t, 0.0),
        })
    }

    /// Why the game's own cannot be shown in the place of his.
    pub fn nothing_to_compare(&self) -> Option<&str> {
        let a = self.acted.as_ref()?;
        a.game.as_ref().err().map(String::as_str)
    }

    /// The game's own put in the place of his, or his again; what stands in the way is said.
    pub fn compares(&mut self, on: bool) {
        self.put_against(on);
        // (It is over long before his is: from where it only stands it is looked at from its start.)
        if let Some(a) = self.acted.as_ref().filter(|a| a.against && !self.playing)
            && let Ok((_, game)) = &a.game
            && a.t > a.take.marks.0 + game.stop
        {
            self.stand_acted(a.take.marks.0);
        }
        let why = self.nothing_to_compare().filter(|_| on).map(str::to_string);
        if let Some(why) = why {
            self.say(why, true);
        }
    }

    /// Whose movement is on the body, and what is to be known of it.
    pub fn words_of_acted(&self) -> [String; 2] {
        let Some(a) = &self.acted else {
            return Default::default();
        };
        if let (true, Ok((_, m))) = (a.against, &a.game) {
            let name = self.words_of_player(&m.player);
            let seen = m.hidden.map(Hidden::words);
            let seen = seen.map_or(String::new(), |why| format!(" But {why}."));
            return [
                format!("The game's {name}, as it is today, and not yours."),
                format!(
                    "It plays {} and takes {:.2} s, at its own speed from your start mark; then \
                     the body stands. The film goes on at yours.{seen}",
                    self.words_of_play(m).replace("recorded: ", "the recorded "),
                    m.stop
                ),
            ];
        }
        let with = words_of(&self.weapon);
        let other = a.take.show.as_ref().filter(|w| **w != self.weapon);
        let other = other.map_or(String::new(), |w| {
            format!(" You filmed it for the {}.", words_of(w))
        });
        [
            "Your own movement, body and weapon, from your film.".into(),
            format!(
                "On the game's body with the {with}, as fast as you were.{other} It is only shown \
                 here: nothing of it is in the game."
            ),
        ]
    }

    /// What is said of the take at the right: what was filmed, how he held it, what was not seen.
    pub fn told_of_acted(&self) -> Vec<String> {
        let Some(a) = &self.acted else {
            return Vec::new();
        };
        let take = &a.take;
        let mut out = Vec::new();
        let (from, to) = take.marks;
        out.push(format!(
            "From {from:.2} to {to:.2} s of {:.2}: {:.2} s are played.",
            take.long(),
            to - from
        ));
        let grip = self.set.grip_of(&self.arms.right);
        let two = grip.is_some_and(|g| g.second.is_some());
        let with = words_of(&self.weapon);
        match take.hands.filter(|_| !take.both.is_empty()) {
            Some((right, left)) if two => {
                let (lead, rear) = if right > left {
                    ("right", "left")
                } else {
                    ("left", "right")
                };
                let game = grip.and_then(|g| g.second).map_or(0.0, |s| s.at);
                let game = if game > 0.0 { "left" } else { "right" };
                let odd = match game == lead {
                    true => String::new(),
                    false => format!(
                        " The game holds the {with} with its {game} hand before the other: \
                         here it is held as you had it."
                    ),
                };
                out.push(format!(
                    "You held it with the {lead} hand before the {rear}, {:.0} cm apart.{odd}",
                    (right - left).abs()
                ));
            }
            _ if two => out.push(format!(
                "Your left hand was not on it: the {with} is held in one hand here."
            )),
            _ => {}
        }
        if !take.hidden.is_empty() {
            out.push(take.hidden.clone());
        }
        out.push(
            "The weapon may go through the body here: it is where yours was, and this body is not \
             yours. The game would move it out."
                .into(),
        );
        out
    }

    /// The other body it is played on.
    pub(super) fn next_actor(&mut self, by: i32) {
        let n = self.bodies.len() as i32;
        let now = self.actor.unwrap_or(self.three[1]) as i32;
        self.actor = Some((now + by).rem_euclid(n) as usize);
    }
}

/// Its time line: seconds of the clip.
impl Desk {
    pub(super) fn act_on(&mut self, dt: f32) {
        let (playing, looped, speed) = (self.playing, self.looped, self.speed);
        let Some(a) = self.acted.as_mut().filter(|_| playing) else {
            return;
        };
        let to = a.take.marks.1;
        let on = a.t + a.rested + dt * speed;
        (a.t, a.rested) = (on.min(to), (on - to).max(0.0));
        if a.rested <= RESTS {
            return;
        }
        (a.t, a.rested) = (a.take.marks.0, 0.0);
        if !looped {
            (a.t, self.playing) = (a.begun, false);
        }
    }

    pub(super) fn play_acted(&mut self) {
        self.playing = !self.playing;
        let playing = self.playing;
        let Some(a) = self.acted.as_mut().filter(|_| playing) else {
            return;
        };
        let (from, to) = a.take.marks;
        (a.begun, a.rested) = (a.t, 0.0);
        if a.t < from || a.t >= to - FRAME {
            a.t = from;
        }
    }

    /// The take put at a second of its clip.
    pub fn stand_acted(&mut self, t: f32) {
        self.playing = false;
        if let Some(a) = &mut self.acted {
            (a.t, a.rested) = (t.clamp(0.0, a.take.long()), 0.0);
        }
    }

    pub(super) fn step_acted(&mut self, frames: i32) {
        if let Some(t) = self.acted.as_ref().map(|a| a.t) {
            self.stand_acted(t + frames as f32 * FRAME);
        }
    }

    /// The next of its ends and marks, or the one before.
    pub(super) fn jump_acted(&mut self, by: i32) {
        let Some(a) = &self.acted else { return };
        let (from, to) = a.take.marks;
        let all = [0.0, from, to, a.take.long()];
        let next = match by > 0 {
            true => all.into_iter().find(|t| *t > a.t + FRAME * 0.5),
            false => all.into_iter().rev().find(|t| *t < a.t - FRAME * 0.5),
        };
        self.stand_acted(next.unwrap_or(a.t));
    }

    /// A mark put at a second: the other one stays, and a little is left between them.
    pub fn mark(&mut self, which: Mark, t: f32) {
        let Some(a) = &mut self.acted else { return };
        let (from, to) = a.take.marks;
        let marks = match which {
            Mark::Start => (t.min(to - LEAST), to),
            Mark::End => (from, t.max(from + LEAST)),
        };
        a.take.marks = a.take.kept(marks);
    }

    /// The marks put back to where the film has his movement begin and end.
    pub fn unmark(&mut self) {
        if let Some(a) = &mut self.acted {
            a.take.marks = a.take.moves;
        }
        self.keep_marks();
    }

    /// The marks are left as they are now: into the take's own folder with them.
    pub fn keep_marks(&mut self) {
        let Some(Err(why)) = self.acted.as_ref().map(|a| a.take.keep_marks()) else {
            return;
        };
        self.say(why, true);
    }
}

impl Acted {
    /// Its folder in `takes/`.
    pub(super) fn folder(&self) -> String {
        let name = self.take.dir.file_name().unwrap_or_default();
        name.to_string_lossy().into_owned()
    }

    pub fn is_against(&self) -> bool {
        self.against
    }

    pub(super) fn put_against(&mut self, on: bool) {
        self.against = on && self.game.is_ok();
    }

    pub(super) fn size(&self) -> (u32, u32) {
        self.size
    }

    pub(super) fn film(&mut self) -> (usize, Seen) {
        let frame = self.take.frame_of(self.t);
        (frame, self.film.at(&self.take.dir, frame))
    }

    pub(super) fn cost(&self) -> (u32, f32, f32) {
        self.film.cost
    }

    pub(super) fn turns(&mut self) -> Option<f32> {
        std::mem::take(&mut self.turns).then_some(self.take.turn)
    }

    pub(super) fn turn(&mut self) {
        self.turns = true;
    }
}
