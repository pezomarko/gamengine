//! A recorded movement copied as moments of the weapon: measured on the middle body, where its
//! grip is and where it points, how the trunk is turned and leaned, at as many moments as it
//! takes to stay near it between them too. (The free arm's own way is gone: a movement of the
//! table leads the weapon.)

use glam::Vec3;
use gm_content::grips::{BlowRow, KeyRow};
use gm_model::blow::{self, Led};
use gm_model::clips::{Clip, ClipSet};
use gm_model::grip::{Grip, Stance};
use gm_model::rig::bone;
use gm_model::skin_matrices;

use super::angles::kept;
use super::bodies::{Body, CM, Doing, Drawn, Scene};
use super::desk::Desk;
use super::moves::{Asked, Move};
use super::table::tidy;

/// The moments a copy begins with, where the game shows them.
const FIRST: [f32; 5] = [0.5, 1.0, 1.5, 2.0, 2.5];
/// So near the weapon's tip is to stay to the recorded one's on the middle body, centimetres.
const NEAR: f32 = 8.0;
/// The most moments of a copy: the table's own 32, and room for some of his.
const MOST: usize = 30;
/// Two moments no nearer to each other than this.
const APART: f32 = 0.02;
/// So often a moment is moved by what is missing where it is drawn.
const ROUNDS: usize = 3;
/// The tips are compared at so many instants of a second while a copy is sought.
const RATE: f32 = 240.0;
/// Its last word is of so many, and of more wherever either tip goes farther than so many
/// centimetres between two (a weapon that is kept out of a body jumps from one side of it to the
/// other, and the copy's not in the same instant): down to so many seconds.
const FINE: f32 = 1920.0;
const JUMP: f32 = 1.5;
const HAIR: f32 = 1.5e-5;
/// Farther off than this a copy is not where the recorded one is, centimetres.
pub const FAR: f32 = 10.0;

/// A copy, and how far its weapon's tip is from the recorded one's on each of the three bodies,
/// in the so many seconds that both last.
pub struct Copied {
    pub row: BlowRow,
    pub off: [Off; 3],
    pub lasts: f32,
}

/// How far a copy is off on a body: at its worst instant, centimetres, and for how many seconds
/// it is over `FAR`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Off {
    pub worst: f32,
    pub over: f32,
}

impl Off {
    /// How far a point of the weapon is off between two scenes of a body, from the first of these
    /// instants to the last.
    fn on(body: &Body, scenes: [Scene<'_>; 2], tip: Vec3, at: &[f32]) -> Off {
        let both = |t: f32| {
            let drawn = scenes.map(|s| s.pose(body, t, 0.0).right);
            (t, drawn.map(|right| right.transform_point3(tip) * CM))
        };
        let mut off = Off::default();
        let mut before: Option<(f32, [Vec3; 2])> = None;
        for t in at {
            // (What is still to be looked at up to here, the next of it last.)
            let mut ahead = vec![both(*t)];
            while let Some(to) = ahead.last().copied() {
                let from = before.unwrap_or(to);
                let went = |i: usize| from.1[i].distance(to.1[i]);
                let secs = to.0 - from.0;
                if went(0).max(went(1)) > JUMP && secs > HAIR {
                    ahead.push(both((from.0 + to.0) * 0.5));
                    continue;
                }
                let far = |at: [Vec3; 2]| at[0].distance(at[1]);
                off.goes(secs, (far(from.1), far(to.1)));
                (before, _) = (Some(to), ahead.pop());
            }
        }
        off
    }

    /// The stretch between two instants, so many seconds long, with what it is off at both.
    fn goes(&mut self, secs: f32, (a, b): (f32, f32)) {
        let (lo, hi) = (a.min(b), a.max(b));
        self.worst = self.worst.max(hi);
        self.over += match (lo > FAR, hi > FAR) {
            (true, _) => secs,
            (_, true) => secs * (hi - FAR) / (hi - lo),
            _ => 0.0,
        };
    }

    /// In words: the worst alone where that is near; else for how long it is not.
    pub fn words(self) -> String {
        let worst = format!("worst {:.0} cm", self.worst);
        match self.over {
            over if over <= 0.0 => worst,
            over if over < 0.005 => format!("{worst}, over {FAR:.0} cm for under 0.01 s"),
            over => format!("{worst}, over {FAR:.0} cm for {over:.2} s"),
        }
    }
}

/// The copy as the game would play it.
struct Trial {
    set: ClipSet,
    played: Move,
    path: usize,
}

impl Desk {
    /// The movement on the screen, a recorded one, as a row of the table.
    pub(super) fn measured(&self) -> Option<Copied> {
        let (m, clip) = self.clip()?;
        let grip = self.set.grip_of(&self.arms.right)?;
        let struck = self
            .scene(false)
            .pose(self.shown()[1], m.second(clip, 1.0), 0.0);
        let two = struck.second && grip.second.is_some();
        let mut copy = Copy {
            desk: self,
            m,
            clip,
            grip,
            trial: self.trial(two)?,
            two,
        };
        // (Each moment as it was measured, or moved by what the game lays over it: now the one
        // comes nearer, now the other.)
        let tries = [copy.sought(false)?, copy.sought(true)?];
        let [plain, mended] = tries;
        let row = if mended.0 < plain.0 {
            mended.1
        } else {
            plain.1
        };
        copy.trial.put(self, &row)?;
        let scenes = [self.scene(false), copy.trial.scene(self)];
        let (tip, at) = (Vec3::X * grip.outline.hi, copy.instants(FINE));
        // (A body a thread: the window waits for it.)
        let off = std::thread::scope(|s| {
            let at = &at;
            let on = |body| s.spawn(move || Off::on(body, scenes, tip, at));
            let all = self.shown().map(on);
            all.map(|one| one.join().expect("it is measured"))
        });
        let lasts = copy.long();
        Some(Copied { row, off, lasts })
    }

    /// The rows as they would be with a movement played by whom is looked at.
    fn trial(&self, two: bool) -> Option<Trial> {
        // (No key has a space: it is nobody's.)
        const KEY: &str = "- copy";
        let player = self.player()?;
        let mut rows = self.table.rows.clone();
        let row = BlowRow {
            two,
            ..BlowRow::default()
        };
        rows.blows.insert(KEY.into(), row);
        let plays = self.rows_for(&player, Some(KEY), self.legs_now().as_deref());
        player.put(&mut rows.plays, plays);
        let mut set = self.set.clone();
        super::desk::lay(&mut set, &self.table, &rows, &self.abilities);
        let names: Vec<String> = rows.blows.keys().cloned().collect();
        let here = self.asked(&names);
        let played = Asked { set: &set, ..here }.played(&player);
        let path = played.path.filter(|_| played.name == KEY)?;
        Some(Trial { set, played, path })
    }
}

impl Trial {
    fn put(&mut self, desk: &Desk, row: &BlowRow) -> Option<()> {
        let rows = super::table::Rows {
            blows: [("copy".to_string(), row.clone())].into(),
            ..Default::default()
        };
        let (_, path) = desk.table.with(&rows).paths().into_iter().next()?;
        *self.set.blows.get_mut(self.path)? = path;
        Some(())
    }

    fn scene<'a>(&'a self, desk: &'a Desk) -> Scene<'a> {
        Scene {
            set: &self.set,
            arms: &desk.arms,
            doing: Doing::Strikes(&self.played),
            running: desk.running,
        }
    }
}

/// A recorded movement that is being copied.
struct Copy<'a> {
    desk: &'a Desk,
    m: &'a Move,
    clip: &'a Clip,
    grip: &'a Grip,
    trial: Trial,
    two: bool,
}

impl Copy<'_> {
    /// The copy's moment `secs` after its start, and the other way. (By its seconds, not by the
    /// recorded one's moments: what gives the copy its times can have its marks elsewhere, or be
    /// the only one that has any.)
    fn moment(&self, secs: f32) -> f32 {
        let played = &self.trial.played;
        let clip = played.clip.and_then(|i| self.trial.set.clips.get(i));
        clip.map_or(0.0, |clip| played.moment(clip, secs))
    }

    fn second(&self, moment: f32) -> f32 {
        let played = &self.trial.played;
        let clip = played.clip.and_then(|i| self.trial.set.clips.get(i));
        clip.map_or(0.0, |clip| played.second(clip, moment))
    }

    /// Seconds from its start that both are shown.
    fn long(&self) -> f32 {
        self.m.stop.min(self.trial.played.stop)
    }

    fn instants(&self, rate: f32) -> Vec<f32> {
        let n = (self.long() * rate).ceil().max(1.0) as usize;
        (0..=n).map(|i| self.long() * i as f32 / n as f32).collect()
    }

    /// Where the tip of what the right hand holds is.
    fn tip(&self, drawn: &Drawn) -> Vec3 {
        (drawn.right).transform_point3(Vec3::X * self.grip.outline.hi)
    }

    /// The same at instants of the copy, or (none) of the recorded one.
    fn tips(&self, of: Option<&Trial>, body: &Body, at: &[f32]) -> Vec<Vec3> {
        let scene = of.map_or(self.desk.scene(false), |t| t.scene(self.desk));
        let tip = |t: &f32| self.tip(&scene.pose(body, *t, 0.0));
        at.iter().map(tip).collect()
    }

    /// The nearest copy with as many moments as it takes, and how far it is: the least at its
    /// worst instant, and among such the nearest altogether.
    fn sought(&mut self, mends: bool) -> Option<(f32, BlowRow)> {
        let body = self.desk.shown()[1];
        let last = self.moment(self.long());
        let first = FIRST.iter().filter(|t| **t <= last + APART);
        let mut row = BlowRow {
            name: None,
            two: self.two,
            keys: first.map(|t| self.key(*t)).collect(),
        };
        let at = self.instants(RATE);
        let want = self.tips(None, body, &at);
        let mut best: Option<(f32, BlowRow)> = None;
        loop {
            if mends {
                self.mend(&mut row)?;
            }
            self.trial.put(self.desk, &row)?;
            let mine = self.tips(Some(&self.trial), body, &at);
            let far = want.iter().zip(&mine).map(|(a, b)| a.distance(*b) * CM);
            let mut far: Vec<(f32, f32)> = far.zip(at.iter().copied()).collect();
            let all: f32 = far.iter().map(|(cm, _)| cm).sum();
            far.sort_by(|a, b| b.0.total_cmp(&a.0));
            // (A moment more is one more to set by hand: it has to be worth it.)
            let score = far.first()?.0 + 4.0 * all / at.len() as f32 + 0.2 * row.keys.len() as f32;
            if best.as_ref().is_none_or(|(least, _)| score < *least) {
                best = Some((score, row.clone()));
            }
            far.retain(|(cm, _)| *cm > NEAR);
            let place = far
                .iter()
                .find_map(|(_, t)| between(&row.keys, self.moment(*t), last));
            let Some(t) = place.filter(|_| row.keys.len() < MOST) else {
                return best;
            };
            let to = row.keys.partition_point(|k| k.t < t);
            row.keys.insert(to, self.key(t));
        }
    }

    /// The moments moved by what is missing where they are drawn: what the game lays over a
    /// movement (its fade, the weapon kept out of the body) is in the picture, not in the row.
    fn mend(&mut self, row: &mut BlowRow) -> Option<()> {
        let (body, left) = (self.desk.shown()[1], self.grip.hand(false));
        let out = if left { 1.0 } else { -1.0 };
        // (Of each moment the nearest it came to, and with what numbers.)
        let mut best: Vec<(f32, KeyRow)> = row.keys.iter().map(|k| (f32::MAX, k.clone())).collect();
        for round in 0..=ROUNDS {
            self.trial.put(self.desk, row)?;
            let (recorded, copy) = (self.desk.scene(false), self.trial.scene(self.desk));
            for (k, best) in row.keys.iter_mut().zip(&mut best) {
                let at = self.second(k.t);
                if at > self.long() {
                    continue;
                }
                let (want, got) = (recorded.pose(body, at, 0.0), copy.pose(body, at, 0.0));
                let palms = want.palm.distance(got.palm);
                let far = self.tip(&want).distance(self.tip(&got)).max(palms) * CM;
                if far < best.0 {
                    *best = (far, k.clone());
                }
                if best.0 < 1.0 || round == ROUNDS {
                    continue;
                }
                let off = (want.palm - got.palm) / body.arm();
                let place = Vec3::from(k.at) + Vec3::new(off.x, off.y * out, off.z);
                let ((to, edge), (to_now, edge_now)) = (want.lies(left), got.lies(left));
                k.at = kept(place.clamp_length_max(1.29));
                k.to = kept((Vec3::from(k.to) + to - to_now).normalize_or(to));
                if let Some(e) = &mut k.edge {
                    *e = kept((Vec3::from(*e) + edge - edge_now).normalize_or(edge));
                }
            }
        }
        row.keys = best.into_iter().map(|(_, k)| k).collect();
        Some(())
    }

    /// The recorded movement at the copy's moment `t`, as a moment of the table.
    fn key(&self, t: f32) -> KeyRow {
        let (body, scene, m) = (self.desk.shown()[1], self.desk.scene(false), self.m);
        let (grip, left) = (self.grip, self.grip.hand(false));
        let secs = self.second(t);
        // (Its beginning without the fade it is come to by: the movement will be faded to
        // as well. From the cut on as it is drawn: a movement goes on there without one.)
        let bare = scene.recorded(body, m, m.moment(self.clip, secs));
        let want = bare.filter(|_| t < 1.0);
        let want = want.unwrap_or_else(|| scene.pose(body, secs, 0.0));
        let (forward, edge) = want.lies(left);
        let mut led = Led {
            stance: Stance {
                at: Vec3::new(0.4, 0.2, -0.4),
                to: forward,
                edge,
                states: 0,
                two: self.two,
                turn: 0.0,
            },
            lean: 0.0,
            slide: 0.0,
        };
        // (The solver itself is asked where a stance puts the palm, and the stance is moved by
        // what is missing.)
        let arm = body.arm();
        let out = if left { 1.0 } else { -1.0 };
        let (yaw, lean) = body.trunk(&want.pose);
        for _ in 0..12 {
            let mut pose = want.pose;
            blow::lead(&mut pose, &body.rig(), grip, &led, left);
            let skin = skin_matrices(&body.pivots, body.mask, &pose);
            let hand = if left { bone::PROP_L } else { bone::PROP_R };
            let palm = skin[hand].transform_point3(body.pivots[hand]);
            let off = (want.palm - palm) / arm;
            led.stance.at += Vec3::new(off.x, off.y * out, off.z);
            let (yaw_now, lean_now) = body.trunk(&pose);
            let turn = led.stance.turn + (yaw - yaw_now) * out;
            led.stance.turn = turn.clamp(-75.0, 75.0);
            led.lean = (led.lean + lean - lean_now).clamp(-75.0, 75.0);
            led.stance.at = led.stance.at.clamp_length_max(1.29);
        }
        KeyRow {
            t,
            at: kept(led.stance.at),
            to: kept(led.stance.to),
            edge: Some(kept(led.stance.edge)),
            turn: tidy(led.stance.turn),
            lean: tidy(led.lean),
            slide: 0.0,
        }
    }
}

/// Where the next moment goes for a place that is far off: into the middle of the stretch it is
/// in (moments that stand evenly swing no farther between them than they are apart), or at the
/// very end, where without one the weapon is carried again. None: there is no room.
fn between(keys: &[KeyRow], t: f32, last: f32) -> Option<f32> {
    let ends = last > blow::PHASES - APART && keys.last().is_none_or(|k| k.t < blow::PHASES);
    if ends && t > blow::PHASES - 0.1 {
        return Some(blow::PHASES);
    }
    let after = keys.iter().find(|k| k.t > t).map_or(blow::PHASES, |k| k.t);
    let before = keys.iter().rev().find(|k| k.t <= t).map_or(0.0, |k| k.t);
    (after - before >= 2.0 * APART).then(|| ((before + after) * 50.0).round() / 100.0)
}
