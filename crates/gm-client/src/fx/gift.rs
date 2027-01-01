//! What comes to a body by a bolt that is no blow (LOOK.md 13.14, 2026-12-31): a gift
//! (`Projectile::a_gift`, Mend) that goes to one of the caster's side, or is the caster's own;
//! and a bolt that takes the boons off whom it meets (Dispel). Neither has a word of a hit
//! from the zone, so where they came to is read from the bolts themselves, and what a body
//! lost from the statuses it carries.

use std::collections::HashMap;

use gm_core::vocab::Status;
use gm_model::fx::{Beat, Row};

use super::recipes::{Maker, PROJECTILE, Place};
use super::{Ctx, Effects, Fighter, Of, Side, Tracer, anim};
use glam::Vec3;
use gm_core::geom::Capsule;

/// How far from a body's middle a bolt may end and have come to it: the capsule's half height,
/// and the way of the tick after the last one it was seen in.
const NEAR: f32 = 84.0;
/// How long another's gift is waited for after its cast: none came out, so it kept it.
const KEPT_SECS: f32 = 0.12;
/// How long the zone's word of what a bolt took off is waited for, and how long before the bolt
/// was seen to end it may have come.
const TAKEN_SECS: f32 = 0.6;
const TAKEN_BEFORE: f32 = 0.3;
/// The most boons seen to break off by one bolt, and what turns and lifts each from the last.
const MOST: u32 = 4;
const TURN: f32 = 137.0;
const LIFT: f32 = 11.0;

#[derive(Clone, Copy)]
struct Stood {
    feet: Vec3,
    chest: f32,
    side: Side,
    frame: u64,
}

impl Stood {
    fn middle(&self) -> Vec3 {
        self.feet + Vec3::Z * self.chest
    }
}

/// What the effects remember for it between frames.
#[derive(Default)]
pub(super) struct Gifts {
    bodies: HashMap<u32, Stood>,
    /// The others' bolts with an end of their own to show, as last seen.
    bolts: HashMap<u32, (Of, Vec3, u64)>,
    /// Who casts a gift: what, its cast's seconds, and for how long now (none: let go).
    casts: HashMap<u32, (Of, f32, Option<f32>)>,
    /// Whose gift left them, or did not, and how long ago.
    kept: Vec<(u32, Of, f32)>,
    /// Who was met by a bolt that takes boons off and had some, and how long ago.
    met: Vec<(u32, Of, f32)>,
    /// Who lost boons, how many, and how long ago.
    lost: Vec<(u32, u32, f32)>,
}

fn boons() -> u32 {
    let boon = Status::ALL.iter().filter(|s| s.is_boon());
    boon.fold(0, |mask, s| mask | 1 << s.index())
}

impl Effects {
    /// A frame begins (`begin`): what waited too long is over.
    pub(super) fn gifts_begin(&mut self, dt: f32) {
        let g = &mut self.gifts;
        for age in (g.lost.iter_mut().map(|l| &mut l.2)).chain(g.met.iter_mut().map(|m| &mut m.2)) {
            *age += dt;
        }
        g.kept.iter_mut().for_each(|k| k.2 += dt);
        g.lost.retain(|l| l.2 < TAKEN_BEFORE);
        let kept: Vec<_> = g.kept.extract_if(.., |k| k.2 > KEPT_SECS).collect();
        let whole: Vec<_> = g.met.extract_if(.., |m| m.2 > TAKEN_SECS).collect();
        for (key, of, _) in kept {
            if let Some(b) = self.gifts.bodies.get(&key).copied() {
                self.gift_kept(key, of, b.feet, b.chest, b.side);
            }
        }
        for (key, of, _) in whole {
            self.comes_to(Beat::ImpactBody, of, key, 0);
        }
    }

    /// The gift of the body `by` is its own: its ability's `release` on it, which goes with it.
    pub fn gift_kept(&mut self, by: u32, of: Of, feet: Vec3, chest: f32, side: Side) {
        let place = Place {
            body: true,
            feet,
            chest,
            ..Place::default()
        };
        self.on_himself(by, of, place, side);
    }

    /// A body of the frame (`fighter`): where it is, and whether it has let a gift go. (The own
    /// one's is told by its prediction.)
    pub(super) fn gift_cast(&mut self, f: &Fighter, of: Of, cast: f32, since: f32) {
        let stood = Stood {
            feet: f.feet,
            chest: f.chest,
            side: f.side,
            frame: self.frame,
        };
        let g = &mut self.gifts;
        g.bodies.insert(f.key, stood);
        if f.side == Side::Own {
            return;
        }
        if f.anim == anim::CAST && self.book.gift(of) {
            let c = g.casts.entry(f.key).or_insert((of, cast, Some(0.0)));
            if c.2.is_some() {
                c.2 = Some(since);
            }
            if since < cast || c.2.take().is_none() {
                return;
            }
            g.kept.push((f.key, of, 0.0));
        } else if let Some((of, cast, Some(since))) = g.casts.remove(&f.key) {
            // (Its script ended with it: the last frame of the cast was a little short of it. A
            // cast that was stopped was stopped sooner.)
            if since + self.dt + 0.04 >= cast {
                g.kept.push((f.key, of, 0.0));
            }
        }
    }

    /// One of the zone's bolts is drawn in this frame (`projectile`), first seen in it or not.
    pub(super) fn gift_flies(&mut self, id: u32, of: Of, at: Vec3) {
        if !self.book.gift(of) && !self.book.strips(of) {
            return;
        }
        let g = &mut self.gifts;
        if g.bolts.insert(id, (of, at, self.frame)).is_none() {
            // (So that one did not keep it: whoever cast it and stands nearest.)
            let from = |k: &(u32, Of, f32)| {
                let b = g.bodies.get(&k.0)?;
                (k.1 == of).then(|| (b.middle() - at).length())
            };
            let near = (g.kept.iter().enumerate()).filter_map(|(i, k)| Some((i, from(k)?)));
            if let Some((i, _)) = near.min_by(|a, b| a.1.total_cmp(&b.1)) {
                g.kept.remove(i);
            }
        }
    }

    /// The frame ends: the bolts that are gone since the last came to somebody, or to nobody.
    pub(super) fn gifts_end(&mut self) {
        let frame = self.frame;
        let gone = self.gifts.bolts.extract_if(|_, b| b.2 != frame);
        for (_, (of, at, _)) in gone.collect::<Vec<_>>() {
            self.arrives(of, at);
        }
        self.gifts.bodies.retain(|_, b| b.frame == frame);
        let bodies = &self.gifts.bodies;
        self.gifts.casts.retain(|key, _| bodies.contains_key(key));
    }

    /// A bolt of `of` ended at `at`, and not on the world: the body it came to shows it. A gift
    /// is there (`impact_body`); a bolt that takes boons off flashes (`hit`), and what it does
    /// waits for the body's own statuses, or with nothing on it to take shows that at once.
    pub(super) fn arrives(&mut self, of: Of, at: Vec3) {
        let (gift, strips) = (self.book.gift(of), self.book.strips(of));
        if !gift && !strips {
            return;
        }
        let bodies = self.gifts.bodies.iter();
        let far = bodies.map(|(key, b)| (*key, (b.middle() - at).length()));
        let near = far
            .filter(|(_, far)| *far < NEAR)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        let Some((key, _)) = near else { return };
        if gift {
            self.comes_to(Beat::ImpactBody, of, key, 0);
            return;
        }
        self.comes_to(Beat::Hit, of, key, 0);
        let lost = self.gifts.lost.iter().position(|l| l.0 == key);
        if let Some(i) = lost {
            let (_, n, _) = self.gifts.lost.remove(i);
            self.taken_off(of, key, n);
        } else if (self.masks.get(&key)).is_some_and(|(mask, ..)| mask & boons() != 0) {
            self.gifts.met.push((key, of, 0.0));
        } else {
            self.comes_to(Beat::ImpactBody, of, key, 0);
        }
    }

    /// The statuses of a body went from `was` to `now` (`carries`).
    pub(super) fn boons_lost(&mut self, key: u32, was: u32, now: u32) {
        let n = (was & !now & boons()).count_ones();
        if n == 0 {
            return;
        }
        match self.gifts.met.iter().position(|m| m.0 == key) {
            Some(i) => {
                let (_, of, _) = self.gifts.met.remove(i);
                self.taken_off(of, key, n);
            }
            None => self.gifts.lost.push((key, n, 0.0)),
        }
    }

    /// `n` boons broke off the body `key`: a burst of each.
    fn taken_off(&mut self, of: Of, key: u32, n: u32) {
        for i in 0..n.min(MOST) {
            self.comes_to(Beat::Caught, of, key, i);
        }
    }

    /// A moment at the middle of the body `key`, which it goes with; the `i`th of several.
    fn comes_to(&mut self, beat: Beat, of: Of, key: u32, i: u32) {
        let Some(b) = self.gifts.bodies.get(&key).copied() else {
            return;
        };
        let place = Place {
            feet: b.feet,
            at: b.middle() + Vec3::Z * (LIFT * i as f32),
            yaw: TURN * i as f32,
            ..Place::default()
        };
        let ctx = Ctx {
            side: b.side,
            harmful: false,
            damage: None,
        };
        let made: Vec<usize> = self.moments.iter().map(Vec::len).collect();
        let maker = Maker::First(PROJECTILE);
        self.moment(beat, of, maker, place, Row::default(), ctx, None);
        for (list, from) in self.moments.iter_mut().zip(made) {
            for m in &mut list[from..] {
                m.with = Some(key);
            }
        }
    }

    /// The gift the own body just let go (`launch`) goes to the body `to`.
    pub fn it_is_for(&mut self, to: u32) {
        if let Some(t) = self.tracers.last_mut() {
            (t.gift, t.follows) = (true, Some(to));
        }
    }
}

impl Tracer {
    /// The own gift on its way, as the zone flies it (`gm_core::sim::gift`).
    pub(super) fn comes(&mut self, dt: f32, bodies: &[(u32, Capsule)]) -> Option<Vec3> {
        let to = bodies.iter().find(|(id, _)| self.follows == Some(*id));
        let Some((_, cap)) = to else {
            self.over = true;
            return None;
        };
        let speed = self.shot.vel.length();
        match gm_core::sim::gift::flight(self.pos, cap.center(), speed, dt) {
            Some(vel) => {
                self.shot.vel = vel;
                self.pos += vel * dt;
                None
            }
            None => {
                self.pos = cap.center();
                (self.end, self.met) = (self.age, true);
                self.landed()
            }
        }
    }
}
