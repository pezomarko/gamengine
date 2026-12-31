//! What the Classic style tells the player of what he asked for, and the order to fight
//! (MODES.md 5.7), for who has switched it on (`Rpg::keeps_on`; it is off to begin with: the
//! pace of a fight is the player's, 5.1). The order goes on striking with the weapon's first
//! move until the target is dead or another order comes; it walks the body to where the
//! blow or the shot reaches, with a clear line, and is let go, with a word, when that cannot
//! be.

use glam::{Vec2, Vec3};
use gm_core::build::Sheet;
use gm_core::sim::{Mover, Press, buttons, melee_hit_point, press_now, tick_delta, yaw_toward};
use gm_core::trace::CollisionWorld;
use gm_core::vocab::{Ability, MoveKind, Status, StatusTarget, Verb};
use gm_nav::NavGrid;

use super::{Act, Body, Hands, Rpg, RpgFrame};

/// A walk after the target that has come no nearer to it for this long is given up: it runs
/// as fast, or something holds the body.
pub(super) const CHASE_SECS: u32 = 5;
/// Nearer by this much is nearer, in units.
const NEARER: f32 = 16.0;
/// How far the line of a shot keeps from an enemy it is not for, and from a friend, who is
/// about to take his next step (COMPANIONS.md 4: the minds keep more).
const PAST_FOE: f32 = 4.0;
const PAST_FRIEND: f32 = 14.0;
/// A blow of the own hand's this near to the line of its shots was one of them.
const IN_LINE: f32 = 40.0;
/// The places round the target that are tried for a clear line lie this far apart, and so
/// many to each side; the side taken is kept this long.
const LANE_STEP: f32 = 40.0;
const LANES: u32 = 12;
const LANE_MS: u32 = 1500;

/// What the player is told of an order that was let go, or that waits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Word {
    /// No path leads to where the action reaches.
    NoWay(Act),
    /// The walk after it was given up.
    GotAway(u32),
    /// What hurts was asked for at one who is no enemy.
    NoFoe(u32),
    /// Somebody stands in the line of the shot, and there is no way round.
    InTheWay,
    /// The purse the action is paid from is empty; a fight goes on when it is not.
    NoStamina(Act, bool),
    NoMana(Act, bool),
    NobodyHurt,
}

/// What a fight must know of the bodies beside where they are.
#[derive(Clone, Debug, Default)]
pub struct Sides {
    /// Nobody to fight (`BodySide::Foe` is): the town's people, friends, strangers.
    pub others: Vec<u32>,
    pub squad: Vec<u32>,
}

impl Sides {
    pub(super) fn foe(&self, b: &Body) -> bool {
        !b.unhurt && !self.others.contains(&b.id)
    }
}

/// What a tick is judged by.
#[derive(Clone, Copy)]
pub(super) struct Field<'a> {
    pub sides: &'a Sides,
    pub world: &'a dyn CollisionWorld,
    pub sheet: &'a Sheet,
    pub mover: &'a Mover,
    pub bodies: &'a [Body],
    pub tick: u32,
    pub hz: u32,
}

/// Where the body stands to an action.
enum Place {
    /// It reaches from here.
    Here,
    /// It does from there, or from somewhere on the way.
    Go(Vec3),
    /// Somebody stands in the line, and wherever else the body could go.
    Blocked,
}

/// It hurts whoever it lands on.
pub(super) fn harms(ab: &Ability) -> bool {
    ab.steps.iter().any(|s| match &s.verb {
        Verb::MeleeArc(arc) => arc.damage.amount > 0,
        Verb::Projectile(p) => p.damage.amount > 0,
        Verb::AreaEffect(area) => area.harmful(),
        Verb::ApplyStatus(s) => {
            s.target != StatusTarget::Actor && !s.status.is_boon() && s.status != Status::Cleanse
        }
        _ => false,
    })
}

/// It is the body's own: it reaches nobody else, so it is used where one stands.
fn own(ab: &Ability) -> bool {
    ab.range <= 0.0
        && ab.steps.iter().all(|s| match &s.verb {
            Verb::AreaEffect(area) => !area.harmful(),
            Verb::ApplyStatus(s) => s.target == StatusTarget::Actor,
            Verb::MoveSelf(go) => !matches!(go.kind, MoveKind::Charge { .. }),
            _ => false,
        })
}

impl Field<'_> {
    /// What a press of the action would come to now. A button is pressed anew only once it
    /// was up for a tick.
    pub(super) fn press(&self, act: Act, slot: u8) -> Press {
        let held = match act {
            Act::Primary => buttons::PRIMARY,
            Act::Secondary => buttons::SECONDARY,
            Act::Active(_) => 0,
        };
        if self.mover.buttons_prev & held != 0 {
            return Press::Busy;
        }
        self.next(slot)
    }

    /// The same on the next frame, whatever was held on this one.
    fn next(&self, slot: u8) -> Press {
        let dt = 1.0 / self.hz.max(1) as f32;
        let now = self.tick.wrapping_add(1);
        press_now(self.world, self.sheet, self.mover, slot, now, dt)
    }

    /// The hands are free and the action's cooldown is over.
    pub(super) fn ready(&self, slot: u8) -> bool {
        self.mover.script.is_none()
            && tick_delta(self.tick, self.mover.cooldowns[slot as usize]) >= 0
    }

    /// The word for an action that the purse does not hold enough for.
    pub(super) fn purse(&self, act: Act, slot: u8, fight: bool) -> Option<Word> {
        match self.next(slot) {
            Press::NoStamina => Some(Word::NoStamina(act, fight)),
            Press::NoFocus => Some(Word::NoMana(act, fight)),
            _ => None,
        }
    }

    /// How far off an action is begun from: its range; for a charge, whose own is the reach of
    /// the blow at its end, as far as it carries the body; else an arm's length.
    pub(super) fn range_of(&self, ab: &Ability) -> f32 {
        let runs = ab.steps.iter().find_map(|s| match &s.verb {
            Verb::MoveSelf(go) => match go.kind {
                MoveKind::Charge {
                    speed, duration, ..
                } => Some(speed * duration as f32 / self.hz.max(1) as f32),
                _ => None,
            },
            _ => None,
        });
        match runs {
            Some(far) => far.max(ab.range),
            None if ab.range > 0.0 => ab.range,
            None => 64.0,
        }
    }

    /// The target is within the action's range (95% of it) and in sight.
    pub(super) fn reaches(&self, target: &Body, ab: &Ability) -> bool {
        let range = self.range_of(ab);
        let centre = target.centre();
        (centre - self.mover.mv.origin).truncate().length() <= range * 0.95
            && target.seen_from(self.world, self.mover.eye())
    }

    /// The body can go nowhere just now, whoever is after whom.
    pub(super) fn held(&self) -> bool {
        let s = &self.mover.statuses;
        s.staggered() || s.downed() || s.has(Status::Root)
    }

    /// Somebody else than the target would take what is let go at it from `from`: a bolt is
    /// stopped by whoever stands in its line, friend or foe, and a blow's sweep must not
    /// meet a friend.
    fn in_the_way(&self, from: Vec3, target: &Body, ab: &Ability) -> bool {
        let eye = from + (self.mover.eye() - self.mover.mv.origin);
        let to = target.centre() - eye;
        let far = to.truncate().length().max(1.0);
        let along = to.truncate() / far;
        let stops = |radius: f32, o: &Body| {
            let cap = o.capsule();
            let by = (cap.center() - eye).truncate();
            let at = by.dot(along);
            let room = cap.radius
                + radius
                + if self.sides.foe(o) {
                    PAST_FOE
                } else {
                    PAST_FRIEND
                };
            let tall = (cap.b.z - cap.a.z).abs() * 0.5 + cap.radius + radius;
            at > 0.0
                && at < far
                && by.perp_dot(along).abs() < room
                && (eye.z + to.z * at / far - cap.center().z).abs() < tall
        };
        let mut others = self.bodies.iter().filter(|o| o.id != target.id);
        ab.steps.iter().any(|s| match &s.verb {
            Verb::Projectile(p) if p.pierce == 0 => others.clone().any(|o| stops(p.radius, o)),
            Verb::MeleeArc(arc) => {
                let yaw = yaw_toward(eye, target.centre());
                let met = |o: &Body| melee_hit_point(eye, yaw, arc, &o.capsule()).is_some();
                others.any(|o| !self.sides.foe(o) && met(o))
            }
            _ => false,
        })
    }
}

impl Rpg {
    /// The target is fought until it is dead, or another order comes.
    pub fn fights(&self) -> bool {
        self.fight
    }

    /// The player's switch.
    pub fn keep_on(&mut self, on: bool) {
        self.keeps_on = on;
        self.fight &= on;
    }

    pub fn know_sides(&mut self, squad: Vec<u32>, others: impl FnOnce() -> Vec<u32>) {
        let others = self.keeps_on.then(others).unwrap_or_default();
        self.sides = Sides { others, squad };
    }

    pub(super) fn begin_fight(&mut self) {
        if !self.fight {
            self.fight = true;
            (self.told_purse, self.told_way) = (false, false);
        }
        self.chase = None;
    }

    /// Every order is let go: the body's death, another style, another zone. The target
    /// stays.
    pub fn halt(&mut self) {
        self.stand();
        self.walk = None;
        self.placed = None;
        self.cast = None;
        self.pressed = None;
        self.when_free = None;
        self.item = None;
        self.guard = false;
        self.navigator.clear();
    }

    /// The orders at the target are let go.
    pub(super) fn stand(&mut self) {
        self.act = None;
        self.visit = None;
        self.fight = false;
        self.chase = None;
        self.lane = None;
    }

    /// What the hands do beside a fight (MODES.md 5.3), and whether they are free for its
    /// next blow. The player does not time the blows of a fight, so what he presses during
    /// one is not lost in it: the guard comes up, and the item is used, as the blow ends.
    pub(super) fn hands_free(&mut self, f: &Field, held: bool, out: &mut RpgFrame) -> bool {
        let blow = f.mover.script.is_some();
        let guards = held && f.sheet.kit.guard.is_some();
        self.guard |= self.fight && guards && blow;
        let free = !guards && !self.guard && self.item.is_none();
        if blow {
            out.guard_waits = self.guard;
        } else if std::mem::take(&mut self.guard) {
            out.buttons |= buttons::GUARD;
        } else if let Some(cell) = self.item.take() {
            out.use_slot = cell;
        }
        free
    }

    /// The orders at the target for this tick: the action asked for first, then the fight's
    /// next blow, pressed when it reaches and can begin. Where the body walks for them; the
    /// outer `None` when there is no order.
    pub(super) fn at_target(
        &mut self,
        f: &Field,
        free: bool,
        out: &mut RpgFrame,
    ) -> Option<Option<Vec3>> {
        let Some(target) = self
            .target
            .and_then(|t| f.bodies.iter().find(|b| b.id == t))
        else {
            self.stand();
            return None;
        };
        for once in [true, false] {
            let act = if once {
                self.act.map(|(act, _)| act)
            } else {
                self.fight.then_some(Act::Primary)
            };
            let Some(act) = act else { continue };
            let Some(slot) = Self::slot_of(&f.sheet.kit, act) else {
                self.let_go(once, None, out);
                continue;
            };
            let ab = &f.sheet.kit.abilities[slot as usize];
            if harms(ab) && !f.sides.foe(target) {
                self.let_go(once, Some(Word::NoFoe(target.id)), out);
                continue;
            }
            let press = f.press(act, slot);
            // A skill that is still cooling holds the blows of a fight up for nothing.
            if once && self.fight && press == Press::Cooling {
                continue;
            }
            return Some(match self.place(f, target, ab) {
                Place::Here => {
                    self.chase = None;
                    // (What the player asks for himself goes beside a guard that is held.)
                    if free || (once && out.use_slot == 0) {
                        self.press_at(act, once, press, out);
                        if press == Press::Begins && ab.shoots() {
                            self.shot = Some(target.id);
                        }
                    }
                    None
                }
                Place::Go(to) => {
                    if self.falls_behind(f, target) {
                        let lane = self.lane.is_some();
                        let why = if lane {
                            Word::InTheWay
                        } else {
                            Word::GotAway(target.id)
                        };
                        self.stand();
                        out.word = Some(why);
                        return None;
                    }
                    Some(to)
                }
                Place::Blocked => {
                    if !std::mem::replace(&mut self.told_way, true) {
                        out.word = Some(Word::InTheWay);
                    }
                    None
                }
            });
        }
        None
    }

    /// The own hand hurt `who` at `at`, who is not the one the last bolt was let go at:
    /// whether he stood in its line from `eye` (and was not hurt by something else), and the
    /// player was not told yet of this target.
    pub fn met(&mut self, eye: Vec3, who: u32, at: Vec3, bodies: &[Body]) -> Option<Word> {
        let target = self.shot.filter(|t| self.target == Some(*t) && *t != who)?;
        let to = bodies.iter().find(|b| b.id == target)?.centre() - eye;
        let (along, by) = (to.truncate().normalize_or_zero(), (at - eye).truncate());
        let off = by.perp_dot(along).abs();
        let between = by.dot(along) > 0.0 && by.dot(along) < to.truncate().length();
        let new = between && off < IN_LINE && !std::mem::replace(&mut self.told_way, true);
        new.then_some(Word::InTheWay)
    }

    fn let_go(&mut self, once: bool, word: Option<Word>, out: &mut RpgFrame) {
        if once {
            self.act = None;
        } else {
            self.stand();
        }
        out.word = out.word.or(word);
    }

    /// The action pressed, if it can begin. Too little in the purse is said: of an action
    /// asked for, which is then let go, each time; of a fight, which waits for more, once.
    fn press_at(&mut self, act: Act, once: bool, press: Press, out: &mut RpgFrame) {
        let word = match press {
            Press::Begins => {
                Self::press(out, act);
                None
            }
            Press::NoStamina => Some(Word::NoStamina(act, !once)),
            Press::NoFocus => Some(Word::NoMana(act, !once)),
            Press::Cooling | Press::Busy => return,
        };
        if once {
            self.act = None;
            out.word = word;
        } else if word.is_some() && !std::mem::replace(&mut self.told_purse, true) {
            out.word = word;
        }
    }

    /// Whether the action reaches the target from where the body stands, in sight and with
    /// nobody in the line; else where to go.
    fn place(&mut self, f: &Field, target: &Body, ab: &Ability) -> Place {
        if own(ab) {
            return Place::Here;
        }
        if !f.reaches(target, ab) {
            self.lane = None;
            return Place::Go(target.origin);
        }
        if !f.in_the_way(f.mover.mv.origin, target, ab) {
            self.lane = None;
            return Place::Here;
        }
        self.clear_place(f, target, ab)
            .map_or(Place::Blocked, Place::Go)
    }

    /// The nearest place round the target from which the line is clear, as the companions
    /// look for one (`Fighter::walk_clear`). The side is kept for a while: whom the body walks
    /// round is walking too.
    fn clear_place(&mut self, f: &Field, target: &Body, ab: &Ability) -> Option<Vec3> {
        let me = f.mover.mv.origin;
        let nav = &*self
            .nav
            .get_or_insert_with(|| NavGrid::build(f.world, &[me]));
        let out = (me - target.origin).truncate();
        let step = (LANE_STEP / out.length().max(1.0)).atan();
        let head = f.mover.eye() - me;
        let find = |side: f32| {
            (1..=LANES).find_map(|k| {
                let turn = Vec2::from_angle(side * step * k as f32);
                let at = (target.origin.truncate() + turn.rotate(out)).extend(me.z);
                let good = !f.in_the_way(at, target, ab)
                    && target.seen_from(f.world, at + head)
                    && nav.walkable_line(f.world, me, at);
                good.then_some((k, at))
            })
        };
        let kept = self
            .lane
            .filter(|(_, until)| tick_delta(f.tick, *until) < 0)
            .and_then(|(side, _)| find(side));
        if let Some((_, at)) = kept {
            return Some(at);
        }
        let (side, (_, at)) = [1.0, -1.0]
            .into_iter()
            .filter_map(|side| Some((side, find(side)?)))
            .min_by_key(|(_, (k, _))| *k)?;
        let until = f.tick.wrapping_add(f.hz * LANE_MS / 1000);
        self.lane = Some((side, until));
        Some(at)
    }

    /// The walk to the target has come no nearer to it for `CHASE_SECS`.
    fn falls_behind(&mut self, f: &Field, target: &Body) -> bool {
        let far = (target.centre() - f.mover.mv.origin).truncate().length();
        match self.chase {
            Some((nearest, since)) if !f.held() && far > nearest - NEARER => {
                tick_delta(f.tick, since) >= (CHASE_SECS * f.hz) as i32
            }
            _ => {
                self.chase = Some((far, f.tick));
                false
            }
        }
    }
}

/// The keys of the hands beside the orders.
impl Hands {
    pub(super) fn walks(&self) -> bool {
        self.axes.0 != 0.0 || self.axes.1 != 0.0
    }
}
