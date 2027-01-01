use glam::Vec3;
use gm_core::movement::yaw_vectors;
use gm_core::sim::Press;
use gm_core::trace::Hull;
use gm_core::vocab::{Ability, MoveKind, Verb};

use super::fight::Field;
use super::{Act, Hands, Rpg, RpgFrame, Spot, enemies_in_sight};
use crate::teach::{Click, How};

const AHEAD: f32 = 4096.0;
const BEFORE: f32 = 320.0;
const OFF_THE_WALL: f32 = 4.0;

pub(super) fn carries(ab: &Ability) -> bool {
    ab.steps.iter().any(
        |s| matches!(&s.verb, Verb::MoveSelf(go) if !matches!(go.kind, MoveKind::Charge { .. })),
    )
}

/// It goes off all round the body, so where the body stands and at once: it aims at nobody and
/// has no reach to walk to. (A blade's whole turn has its reach, and is walked up with to
/// somebody `picked`.)
fn round(ab: &Ability, picked: bool) -> bool {
    How::of(ab) == How::Round && !carries(ab) && !(picked && ab.range > 0.0)
}

/// It strikes a round on the floor before the body (what is brought down on it): somebody
/// picked is turned to and walked up to as with a cone; with nobody picked it needs no click,
/// it goes off at once the way the body faces.
fn before(ab: &Ability) -> bool {
    How::of(ab) == How::Down
}

/// It only takes the body somewhere (Dash, Leap, Blink): it needs nobody picked and waits for
/// no click, whoever is picked (`Rpg::heads`).
fn goes(ab: &Ability) -> bool {
    How::of(ab) == How::Alone && carries(ab)
}

impl Hands {
    fn wish(&self) -> Vec3 {
        let (ahead, right) = yaw_vectors(self.camera);
        ahead * self.axes.0 + right * self.axes.1
    }

    fn way(&self) -> Vec3 {
        if self.walks() {
            self.wish().normalize_or_zero()
        } else {
            yaw_vectors(self.faces).0
        }
    }

    pub(super) fn axes_about(&self, yaw: f32) -> (f32, f32) {
        let (ahead, right) = yaw_vectors(yaw);
        (self.wish().dot(ahead), self.wish().dot(right))
    }
}

impl Field<'_> {
    fn ground_before(&self, way: Vec3, ab: &Ability) -> Vec3 {
        let eye = self.mover.eye();
        let far = BEFORE.min(ab.range * 0.95);
        let wall = self.world.trace(Hull::Point, eye, eye + way * far);
        let at = eye + way * (far * wall.fraction - OFF_THE_WALL).max(1.0);
        Spot::under(self.world, at).floor
    }
}

impl Rpg {
    pub fn key(&mut self, act: Act) {
        self.pressed = Some(act);
        if self.keys_alone {
            return;
        }
        if self.target.is_some() {
            self.ask(act);
        } else {
            self.wait_for_click(act);
        }
    }

    pub fn only_keys(&mut self, on: bool) {
        if on != self.keys_alone {
            self.keys_alone = on;
            self.halt();
        }
    }

    pub fn turned(&self, eye: Vec3) -> Option<f32> {
        self.aim?;
        self.aim_from(eye).map(|(yaw, _)| yaw)
    }

    pub(super) fn hear(&mut self, f: &Field, hands: Hands) {
        let Some(act) = self.pressed.take() else {
            return;
        };
        let Some(slot) = Self::slot_of(&f.sheet.kit, act) else {
            return;
        };
        let ab = &f.sheet.kit.abilities[slot as usize];
        // (A gift with no friend picked is the caster's own: at once, no click, no step.)
        let friend = |t: u32| f.bodies.iter().any(|b| b.id == t && !b.enemy && !b.unhurt);
        let own_gift = How::of(ab) == How::Friend && !self.target.is_some_and(friend);
        let here = ab.on_the_caster_alone()
            || (own_gift && !self.keys_alone)
            || round(ab, self.target.is_some())
            || (before(ab) && self.target.is_none())
            || goes(ab);
        if !self.keys_alone {
            self.when_free = here.then_some(act);
            if here {
                (self.act, self.cast) = (None, None);
            } else if How::of(ab) == How::Side
                && self
                    .act
                    .is_some_and(|(a, t)| a == act && f.bodies.iter().any(|b| b.id == t && b.enemy))
            {
                // (What is laid for the own side is not laid under the foe who is picked: a
                // click says where, as with nobody picked.)
                self.act = None;
                self.wait_for_click(act);
            }
            return;
        }
        let free = match How::of(ab).click() {
            _ if here || (carries(ab) && hands.walks()) => true,
            Click::Friend => own_gift,
            _ if self.target.is_some() => false,
            Click::Enemy => {
                self.cycle(&enemies_in_sight(f.world, f.mover, f.bodies));
                self.target.is_none()
            }
            Click::Ground => true,
        };
        if free {
            self.act = None;
            self.when_free = Some(act);
        } else {
            self.when_free = None;
            self.ask(act);
        }
    }

    pub(super) fn at_once(&mut self, f: &Field, hands: Hands, out: &mut RpgFrame) -> bool {
        let Some(act) = self.when_free else {
            return false;
        };
        let Some(slot) = Self::slot_of(&f.sheet.kit, act) else {
            self.when_free = None;
            return false;
        };
        let press = f.press(act, slot);
        if press != Press::Begins && f.mover.script.is_some() {
            return false;
        }
        self.when_free = None;
        if press == Press::Cooling {
            return false;
        }
        let ab = &f.sheet.kit.abilities[slot as usize];
        let (way, eye) = (hands.way(), f.mover.eye());
        let at = match How::of(ab) {
            // (The keyboard alone finds the most hurt; with nobody hurt, and with the mouse,
            // it is the caster's own, and no foe who is picked is turned to for it.)
            How::Friend => {
                let hurt = self.keys_alone.then(|| self.most_hurt(f, ab)).flatten();
                out.target = hurt.map_or(0, |b| b.id);
                hurt.map_or(eye + way * AHEAD, |b| b.centre())
            }
            How::Place | How::Side => f.ground_before(way, ab),
            How::Alone if carries(ab) => self.heads(act, &hands).unwrap_or(eye + way * AHEAD),
            _ => eye + way * AHEAD,
        };
        out.word = f.purse(act, slot, false);
        Self::press(out, act);
        self.placed = None;
        self.aim = Some(at);
        out.look = self.aim_from(eye);
        if hands.walks() {
            self.moved_by_hand();
            let yaw = out.look.map_or(hands.camera, |(yaw, _)| yaw);
            (out.forward, out.side) = hands.axes_about(yaw);
        }
        true
    }

    /// Where the ground was clicked for what takes the body somewhere: the click that came with
    /// its key, or the one the body walks to with no movement key held. None without one: it
    /// goes the way the keys hold, else the way the body faces.
    fn heads(&self, act: Act, hands: &Hands) -> Option<Vec3> {
        let clicked = self.placed.filter(|(a, _)| *a == act);
        let walks = self.walk.filter(|_| !hands.walks());
        clicked.map(|(_, spot)| spot.stand()).or(walks)
    }

    fn most_hurt(&self, f: &Field, ab: &Ability) -> Option<super::Body> {
        let hurt = self.own_side.iter().filter(|(_, left)| *left < 1.0);
        let near = hurt.filter_map(|(id, left)| {
            let b = f.bodies.iter().find(|b| b.id == *id)?;
            f.reaches(b, ab).then_some((*left, *b))
        });
        near.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, b)| b)
    }
}
