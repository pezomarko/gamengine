use glam::Vec3;
use gm_core::movement::yaw_vectors;
use gm_core::sim::Press;
use gm_core::trace::Hull;
use gm_core::vocab::{Ability, MoveKind, Verb};

use super::fight::Field;
use super::{Act, Hands, Rpg, RpgFrame, Word, enemies_in_sight};
use crate::teach::{Click, How};

const AHEAD: f32 = 4096.0;
const BEFORE: f32 = 320.0;
const OFF_THE_WALL: f32 = 4.0;

fn carries(ab: &Ability) -> bool {
    ab.steps.iter().any(
        |s| matches!(&s.verb, Verb::MoveSelf(go) if !matches!(go.kind, MoveKind::Charge { .. })),
    )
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

    fn axes_about(&self, yaw: f32) -> (f32, f32) {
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
        let down = self
            .world
            .trace(Hull::Point, at, at - Vec3::Z * super::DOWN_REACH);
        if down.start_solid { at } else { down.end }
    }
}

impl Rpg {
    pub fn key(&mut self, act: Act) {
        if self.keys_alone {
            self.pressed = Some(act);
        } else if self.target.is_some() {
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
        let (yaw, _) = self.aim_from(eye)?;
        self.keys_alone.then_some(yaw)
    }

    pub(super) fn walk_axes(&self, hands: Hands, yaw: f32) -> (f32, f32) {
        if self.keys_alone {
            hands.axes_about(yaw)
        } else {
            hands.axes
        }
    }

    pub(super) fn hear(&mut self, f: &Field, hands: Hands) {
        let Some(act) = self.pressed.take() else {
            return;
        };
        let Some(slot) = Self::slot_of(&f.sheet.kit, act) else {
            return;
        };
        let ab = &f.sheet.kit.abilities[slot as usize];
        let picked = self
            .target
            .and_then(|t| f.bodies.iter().find(|b| b.id == t));
        let free = match How::of(ab).click() {
            _ if carries(ab) && hands.walks() => true,
            Click::Friend => picked.is_none_or(|b| b.enemy),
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
            How::Friend => {
                let Some(b) = self.most_hurt(f, ab) else {
                    out.word = Some(Word::NobodyHurt);
                    return false;
                };
                out.target = b.id;
                b.centre()
            }
            How::Place | How::Side => f.ground_before(way, ab),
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
            (out.forward, out.side) = self.walk_axes(hands, yaw);
        }
        true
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
