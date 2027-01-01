//! The part every mind shares (COMPANIONS.md 2.3, 4): turning and aiming within the limits,
//! walking a route, stepping out of telegraphs, guarding what it sees coming, and using a kit
//! by the shape of its abilities without hitting its friends.

use glam::Vec3;
use gm_core::collide::Aabb;
use gm_core::geom::{closest_point_on_segment, segment_segment_distance_sq};
use gm_core::movement::yaw_vectors;
use gm_core::rng::Rng;
use gm_core::sim::{Input, anim, buttons, tick_delta};
use gm_core::tick::Tick;
use gm_core::trial::Round;
use gm_core::vocab::{EntityId, MoveKind, Status, Verb};

use crate::courtesy::Courtesy;
use crate::kit::{GuardPlan, KitPlan, Use};
use crate::nav::Navigator;
use crate::sense::{Body, Senses};

/// COMPANIONS.md 2.3.
pub const REACTION_MS: u32 = 200;
pub const TURN_RATE_DEG_S: f32 = 720.0;
pub const AIM_ERROR_DEG: f32 = 1.5;
/// Line of sight to the current target is looked at this often, in ticks.
const LOS_EVERY: Tick = 4;
/// A hostile this close in a windup is a threat to guard against.
const THREAT_REACH: f32 = 130.0;
/// A shield that waits for an opening swings into the target's guard after this long: two
/// shields face to face would wait for ever.
const PATIENCE_MS: u32 = 2000;
/// The room a shot wants beside a friend: how far past its target, how wide at the hand,
/// and how much wider a unit of the way. (180, 20 and 0.07 until 2026-12-25: with a
/// commander and a tank at one foe there was no line at all, and a caster did half of what
/// she did for one who stayed away.)
const BEYOND: f32 = 100.0;
const CLEARANCE: f32 = 12.0;
const SPREADS: f32 = 0.045;
/// How far from the foe a tank that only holds the line stands: in its reach.
const LINE: f32 = 48.0;
/// A companion this near the way between its commander and the foe he faces is on it: half a
/// body, half his blow's width, and a hand.
const LANE: f32 = 34.0;
const BESIDE_A_BLOW: f32 = 8.0;
const BEFORE_A_BLOW: f32 = 10.0;
const PACE_IN_A_BLOW: f32 = 0.5;
const AFTER_A_RUSH: f32 = 24.0;

/// How to fight one target.
pub struct Engage<'a> {
    pub target: &'a Body,
    /// Fight only within this radius of the point (a `Hold` order, a creature's leash).
    pub tether: Option<(Vec3, f32)>,
    /// The room it keeps to (a creature of the journey's, COMPANIONS.md 9.4): it goes no
    /// further than the edge of these boxes, and from outside back to its post. Empty:
    /// anywhere.
    pub within: &'a [Aabb],
    /// Work round to the target's back instead of standing in its face.
    pub flank: bool,
    /// The distance to keep when the kit shoots; 0 fights in reach.
    pub range: f32,
    /// Whom to put far-reaching areas on instead of the target (a creature's telegraphs go
    /// to the back line as well as to whoever is in its face).
    pub artillery: Option<&'a Body>,
    /// The commander's line, from him to the foe he faces: no companion comes to rest on it.
    pub lane: Option<(Vec3, Vec3)>,
    /// Who must not be hit, and who may hit us.
    pub ally: &'a dyn Fn(&Body) -> bool,
    pub hostile: &'a dyn Fn(&Body) -> bool,
}

/// One frame being put together.
#[derive(Clone, Copy, Debug, Default)]
struct Frame {
    buttons: u16,
    ability: u8,
    /// Where to walk, in the world, length 0..=1.
    wish: Vec3,
    /// Where to look.
    aim: Option<Vec3>,
}

/// Walking with nobody to fight (`amble`), a body takes this long to change its way: a
/// step round somebody, and back once past him, is a bend of the walk and not two corners.
const AMBLE_SECS: f32 = 0.12;
/// And looks where it goes to so many degrees: a way that wanders by less turns nobody.
const LOOKS_ALONG_DEG: f32 = 4.0;
/// While it goes at this part of its speed at least (a walk to a place is at 0.3 or more).
const LOOKS_FROM: f32 = 0.25;
/// Standing (`stand`), it turns so fast at most, and takes this long over a turn.
const STAND_TURN_DEG_S: f32 = 240.0;
const STAND_TURN_SECS: f32 = 0.2;

/// Whoever it is to meet within so many seconds is walked round (`bend`), with this much room
/// between the two middles (at 33 units they touch).
const MEETS_SECS: f32 = 0.8;
const PASSES: f32 = 48.0;

/// A body this near on the way is walked round.
const ROUND_RADIUS: f32 = 76.0;

pub struct Fighter {
    pub rng: Rng,
    pub plan: KitPlan,
    pub yaw: f32,
    pub pitch: f32,
    pub nav: Navigator,
    /// The way it ambles, and how hard: what its walk is on the way to (`AMBLE_SECS`).
    gait: Vec3,
    strafe: f32,
    next_strafe: Tick,
    /// Windups seen: who, and since which tick (the reaction time runs from there).
    windups: Vec<(EntityId, Tick)>,
    /// Harmful areas seen: which, and since when.
    areas: Vec<(EntityId, Tick)>,
    /// This shot's aim error (yaw, pitch), drawn when the trigger is pulled.
    error: (f32, f32),
    /// Line of sight to a body, as last looked at.
    los: Option<(EntityId, Tick, bool)>,
    guard_until: Tick,
    /// How much earlier than it would it presses a parry, in ms: what it was told (`minds`).
    earlier: i32,
    /// Since when the shield has waited for an opening.
    waiting: Option<Tick>,
    /// The body being walked round, on which side (1 = to its right), and until when that
    /// choice stands.
    round: Option<(EntityId, f32, Tick)>,
    /// Look for a place with a clear line when a friend stands in the shot's way, as a
    /// person with a bow does (a player's stand-in: `raider`). A companion or a creature
    /// steps aside at random instead: their fights are balanced as they are.
    pub lanes: bool,
    pub careful: bool,
    /// The side it is walking to such a place on, and until when that choice stands.
    lane: Option<(f32, Tick)>,
    /// Health, per mille, under which an ally is thrown the mending dart: 800 for a
    /// companion, which has a fight of its own to mind; more for somebody who does nothing
    /// but mend.
    pub mends_below: u16,
    /// Whom it goes round, and whose picture it keeps out of: a companion's commander.
    pub courtesy: Courtesy,
}

/// A creature that keeps to a room stops this short of its edge.
const EDGE: f32 = 24.0;

/// How deep in one of `rooms` a point is, by their floor plans: how far from the nearest
/// edge; less than nothing: how far outside.
pub(crate) fn deep_in(rooms: &[Aabb], at: Vec3) -> f32 {
    let along = |b: &Aabb, k: usize| (at[k] - b.mins[k]).min(b.maxs[k] - at[k]);
    let depths = rooms.iter().map(|b| along(b, 0).min(along(b, 1)));
    depths.fold(f32::NEG_INFINITY, f32::max)
}

/// The part of `wish` that does not lead a body at `me` out of its rooms: at their edge it
/// goes along it. `None`: it is outside.
fn held_in(rooms: &[Aabb], me: Vec3, wish: Vec3) -> Option<Vec3> {
    let deep = deep_in(rooms, me);
    if deep < 0.0 {
        return None;
    }
    let keep = |way: Vec3| {
        let there = deep_in(rooms, me + way.normalize_or_zero() * 8.0);
        if there >= deep.min(EDGE) {
            way
        } else {
            Vec3::ZERO
        }
    };
    Some(keep(Vec3::X * wish.x) + keep(Vec3::Y * wish.y))
}

/// Yaw and pitch that look from `eye` at `point` (positive pitch looks down).
pub fn angles_to(eye: Vec3, point: Vec3) -> (f32, f32) {
    let to = point - eye;
    let yaw = to.y.atan2(to.x).to_degrees().rem_euclid(360.0);
    let pitch = (-to.z)
        .atan2(to.truncate().length())
        .to_degrees()
        .clamp(-89.0, 89.0);
    (yaw, pitch)
}

fn angle_diff(a: f32, b: f32) -> f32 {
    let mut d = (a - b).rem_euclid(360.0);
    if d > 180.0 {
        d -= 360.0;
    }
    d
}

/// Where to aim a projectile of `speed` and `gravity` scale to meet a moving body.
pub fn lead(eye: Vec3, target: &Body, speed: f32, gravity: f32) -> Vec3 {
    gm_core::sim::aim::lead(eye, target.centre(), target.vel, speed, gravity)
}

impl Fighter {
    pub fn new(seed: u64, plan: KitPlan, yaw: f32) -> Fighter {
        Fighter {
            rng: Rng::new(seed),
            plan,
            yaw,
            pitch: 0.0,
            nav: Navigator::default(),
            gait: Vec3::ZERO,
            strafe: 1.0,
            next_strafe: 0,
            windups: Vec::new(),
            areas: Vec::new(),
            error: (0.0, 0.0),
            los: None,
            guard_until: 0,
            earlier: 0,
            waiting: None,
            round: None,
            lanes: false,
            careful: false,
            lane: None,
            mends_below: 800,
            courtesy: Courtesy::default(),
        }
    }

    /// Line of sight to `b`, looked at every few ticks.
    pub fn sees(&mut self, s: &Senses<'_>, b: &Body) -> bool {
        if let Some((id, at, seen)) = self.los
            && id == b.id
            && tick_delta(s.tick, at) < LOS_EVERY as i32
        {
            return seen;
        }
        let seen = s.sees(b);
        self.los = Some((b.id, s.tick, seen));
        seen
    }

    fn aimed(&self, eye: Vec3, point: Vec3, tolerance: f32) -> bool {
        let (yaw, pitch) = angles_to(eye, point);
        angle_diff(yaw, self.yaw).abs() <= tolerance
            && (pitch - self.pitch).abs() <= tolerance * 2.0
    }

    /// A unit wish towards `goal` along the nav grid; zero once within `arrive`.
    fn walk(&mut self, s: &Senses<'_>, goal: Vec3, arrive: f32) -> Vec3 {
        let steer = self
            .nav
            .steer(s.nav, s.world, s.pos(), goal, arrive, s.tick, s.hz);
        if steer.arrived {
            return Vec3::ZERO;
        }
        let me = s.pos();
        let to = (steer.toward - me).truncate().extend(0.0);
        let dir = to.normalize_or_zero();
        let right = Vec3::new(dir.y, -dir.x, 0.0);
        let side = self.nav.sidestep(s.tick);
        if side != 0.0 {
            return (dir * 0.3 + right * side).normalize_or_zero();
        }
        // A body in the way is walked round: the grid knows walls, not who stands in a
        // doorway. (A body at the goal is the goal, not an obstacle.)
        let blocker = s
            .bodies
            .iter()
            .filter(|b| b.alive && b.id != s.id && (b.pos.z - me.z).abs() < 64.0)
            .filter(|b| (b.pos - goal).truncate().length() > arrive.max(48.0))
            .map(|b| (b, (b.pos - me).truncate()))
            .filter(|(_, to_b)| {
                let d = to_b.length();
                d > 1.0 && d < ROUND_RADIUS && to_b.dot(dir.truncate()) / d > 0.35
            })
            .min_by(|a, b| a.1.length().total_cmp(&b.1.length()));
        let Some((b, to_b)) = blocker else {
            self.round = None;
            return dir;
        };
        let side = match self.round {
            Some((id, side, until)) if id == b.id && tick_delta(s.tick, until) < 0 => side,
            _ => {
                // Past it on the side it is not on; where a wall is in the way, the other.
                let off = if to_b.dot(right.truncate()) > 0.0 {
                    -1.0
                } else {
                    1.0
                };
                let side = [off, -off]
                    .into_iter()
                    .find(|side| {
                        let probe = me + right * *side * 44.0 + dir * 28.0;
                        s.nav.walkable_line(s.world, me, probe)
                    })
                    .unwrap_or(off);
                self.round = Some((b.id, side, s.tick.wrapping_add(s.ticks(600))));
                side
            }
        };
        (dir * 0.5 + right * side).normalize_or_zero()
    }

    /// The way out of a harmful area the mind has had time to notice, if it stands in one.
    fn flee_areas(&mut self, s: &Senses<'_>) -> Option<Vec3> {
        let react = s.ticks(REACTION_MS) as i32;
        self.areas
            .retain(|(id, _)| s.areas.iter().any(|a| a.id == *id));
        let me = s.pos();
        let mut out: Option<Vec3> = None;
        for a in s.areas {
            if !a.harmful || (a.spares_owner && a.owner == s.id) || s.spared_by(a) {
                continue;
            }
            let since = match self.areas.iter().find(|(id, _)| *id == a.id) {
                Some((_, t)) => *t,
                None => {
                    self.areas.push((a.id, s.tick));
                    s.tick
                }
            };
            let away = (me - a.pos).truncate();
            if away.length() > a.radius + 40.0 || tick_delta(s.tick, since) < react {
                continue;
            }
            let dir = if away.length() > 1.0 {
                away.normalize()
            } else {
                // Dead centre: any way is the short way.
                let (f, _) = yaw_vectors(self.yaw + 180.0);
                f.truncate()
            };
            out = Some(out.unwrap_or(Vec3::ZERO) + dir.extend(0.0));
        }
        out.map(|v| v.normalize_or_zero())
    }

    /// Whether an attack the mind has seen coming for the reaction time will reach it.
    fn threatened(&mut self, s: &Senses<'_>, hostile: &dyn Fn(&Body) -> bool) -> Option<Body> {
        let react = s.ticks(REACTION_MS) as i32;
        let me = s.pos();
        self.windups.retain(|(id, _)| {
            s.body(*id)
                .is_some_and(|b| b.alive && matches!(b.anim, anim::WINDUP | anim::SWING))
        });
        let mut out = None;
        for b in s.bodies {
            if !b.alive || !matches!(b.anim, anim::WINDUP | anim::SWING) || !hostile(b) {
                continue;
            }
            let to_me = (me - b.pos).truncate();
            if to_me.length() > THREAT_REACH
                || b.facing().truncate().dot(to_me.normalize_or_zero()) < 0.3
            {
                continue;
            }
            let since = match self.windups.iter().find(|(id, _)| *id == b.id) {
                Some((_, t)) => *t,
                None => {
                    self.windups.push((b.id, s.tick));
                    s.tick
                }
            };
            if tick_delta(s.tick, since) >= react {
                out = Some(*b);
            }
        }
        out
    }

    /// Whether a hostile in reach is winding up or swinging at the mind, seen or not yet
    /// reacted to: not starting something needs no reaction time.
    fn blow_coming(&self, s: &Senses<'_>, hostile: &dyn Fn(&Body) -> bool) -> bool {
        let me = s.pos();
        s.bodies.iter().any(|b| {
            if !b.alive || !matches!(b.anim, anim::WINDUP | anim::SWING) || !hostile(b) {
                return false;
            }
            let to_me = (me - b.pos).truncate();
            to_me.length() <= THREAT_REACH
                && b.facing().truncate().dot(to_me.normalize_or_zero()) >= 0.3
        })
    }

    /// Keep out of trouble without fighting (a healer with nobody to mend, a leader who has
    /// given its orders): away from the nearest hostile within `keep`, otherwise at `place`.
    pub fn stay_back(
        &mut self,
        s: &Senses<'_>,
        hostile: &dyn Fn(&Body) -> bool,
        place: Vec3,
        keep: f32,
    ) -> Input {
        let me = s.pos();
        let danger = s
            .bodies
            .iter()
            .filter(|b| b.alive && hostile(b))
            .map(|b| (s.dist(b), b))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let mut f = Frame::default();
        match danger {
            Some((d, h)) if d < keep => {
                // Away from it, bent towards the place to be so a wall is not the end of it.
                let away = (me - h.pos).truncate().extend(0.0).normalize_or_zero();
                let home = (place - me).truncate().extend(0.0).normalize_or_zero();
                f.wish = (away + home * 0.6).normalize_or_zero();
                f.aim = Some(h.centre());
            }
            other => {
                if (place - me).truncate().length() > 70.0 {
                    f.wish = self.walk(s, place, 36.0);
                }
                f.aim = other.map(|(_, h)| h.centre());
            }
        }
        if let Some(out) = self.flee_areas(s) {
            f.wish = out;
        }
        self.finish(s, f)
    }

    /// An ally whose body is in the way of a shot from `from` to `to`, with room for the
    /// aim error and for the ally's next step: the corridor widens with the distance.
    fn line_blocked(
        s: &Senses<'_>,
        from: Vec3,
        to: Vec3,
        skip: EntityId,
        ally: &dyn Fn(&Body) -> bool,
        flies: Option<f32>,
    ) -> bool {
        s.bodies.iter().any(|b| {
            if !b.alive || b.id == skip || b.id == s.id || !ally(b) {
                return false;
            }
            // The shot may miss: what stands behind the target counts as in the line too, and
            // the line widens with the way by as much as an aim is off (`AIM_ERROR_DEG`).
            let beyond = to + (to - from).normalize_or_zero() * BEYOND;
            if let Some(speed) = flies {
                let (radius, height) = b.frame.capsule();
                let tall = Vec3::Z * (height * 0.5 - radius);
                let along = (b.centre() - from).length();
                return [0.0, along / speed].into_iter().any(|after| {
                    let at = b.centre() + b.vel * after;
                    let gap = segment_segment_distance_sq(from, beyond, at - tall, at + tall);
                    gap.sqrt() < radius + CLEARANCE + along * SPREADS
                });
            }
            let near = closest_point_on_segment(from, beyond, b.centre());
            let along = (near - from).length();
            (near - b.centre()).length() < b.radius() + CLEARANCE + along * SPREADS
        })
    }

    /// The way round the target to the nearest place its body can be shot at from past every
    /// friend, when one stands in the line now; `None`: the line is clear, or no better
    /// place is near. The side is kept for a while: whom it walks round is moving too.
    fn walk_clear(
        &mut self,
        s: &Senses<'_>,
        t: &Body,
        ally: &dyn Fn(&Body) -> bool,
    ) -> Option<Vec3> {
        let flies = match self.plan.shot() {
            Some((_, Use::Shot { speed, .. })) if self.careful => Some(speed),
            _ => None,
        };
        if !Self::line_blocked(s, s.eye(), t.centre(), t.id, ally, flies) {
            self.lane = None;
            return None;
        }
        let me = s.pos();
        let out = (me - t.pos).truncate();
        let to = |angle: f32| {
            let p = t.pos.truncate() + glam::Vec2::from_angle(angle.to_radians()).rotate(out);
            p.extend(me.z)
        };
        let clear = |side: f32| {
            (1..=5).map(|k| k as f32 * 14.0).find(|a| {
                let p = to(side * a);
                s.nav.walkable_line(s.world, me, p)
                    && !Self::line_blocked(s, p + (s.eye() - me), t.centre(), t.id, ally, flies)
            })
        };
        let kept = self
            .lane
            .filter(|(side, until)| tick_delta(s.tick, *until) < 0 && clear(*side).is_some())
            .map(|(side, _)| side);
        let side = match kept {
            Some(side) => side,
            None => {
                let far = |side: f32| clear(side).unwrap_or(f32::INFINITY);
                let side = if far(1.0) <= far(-1.0) { 1.0 } else { -1.0 };
                clear(side)?;
                self.lane = Some((side, s.tick.wrapping_add(s.ticks(1500))));
                side
            }
        };
        let way = (to(side * clear(side)?) - me).truncate();
        Some(way.extend(0.0).normalize_or_zero())
    }

    /// The way off the commander's line (`Engage::lane`), for one who stands on it between him
    /// and his foe: across it, to the side it is on already, or to the other where that one is
    /// shut. His blows wound his own (friendly fire is always on), and the mind that minds its
    /// own line minds his too (B-48).
    fn off_the_lane(s: &Senses<'_>, (from, to): (Vec3, Vec3)) -> Option<Vec3> {
        let way = (to - from).truncate();
        let long = way.length();
        if long < 2.0 * LANE {
            return None;
        }
        let way = way / long;
        let me = s.pos();
        let off = (me - from).truncate();
        let along = off.dot(way);
        let across = way.perp();
        let beside = across.dot(off);
        if along < LANE * 0.5 || along > long || beside.abs() >= LANE {
            return None;
        }
        let near = if beside < 0.0 { -across } else { across };
        [near, -near]
            .into_iter()
            .map(|out| out.extend(0.0))
            .find(|out| s.nav.walkable_line(s.world, me, me + *out * (LANE + 8.0)))
    }

    fn would_cut(
        s: &Senses<'_>,
        (from, own): (Vec3, Vec3),
        way: Vec3,
        (reach, arc, windup): (f32, f32, Tick),
        ally: &dyn Fn(&Body) -> bool,
    ) -> bool {
        let lands = windup as f32 * s.dt();
        let way = way.truncate().normalize_or_zero();
        s.bodies.iter().any(|b| {
            if !b.alive || b.id == s.id || !ally(b) {
                return false;
            }
            [0.0, lands * 0.5, lands].into_iter().any(|after| {
                let to = (b.pos + b.vel * after - from - own * after).truncate();
                let (d, wide) = (to.length(), b.radius() + BESIDE_A_BLOW);
                if d <= wide {
                    return true;
                }
                let off = way.dot(to / d).clamp(-1.0, 1.0).acos() - (wide / d).asin();
                d - wide <= reach + BEFORE_A_BLOW && off.to_degrees() <= arc * 0.5
            })
        })
    }

    fn would_run_down(s: &Senses<'_>, slot: u8, t: &Body, ally: &dyn Fn(&Body) -> bool) -> bool {
        let me = s.pos();
        let to = (t.pos - me).truncate().extend(0.0);
        let (mut goes, mut blow) = (to.length(), None);
        for step in &s.sheet.kit.abilities[slot as usize].steps {
            match &step.verb {
                Verb::MoveSelf(m) => {
                    if let MoveKind::Charge {
                        speed, duration, ..
                    } = m.kind
                    {
                        goes = goes.min(speed * duration as f32 * s.dt());
                    }
                }
                Verb::MeleeArc(m) => {
                    blow = Some((m.reach + AFTER_A_RUSH, m.arc_deg, step.at + m.timing.windup));
                }
                _ => {}
            }
        }
        let Some(blow) = blow else { return false };
        let way = to.normalize_or_zero();
        let ends = me + way * goes;
        let lands = blow.2 as f32 * s.dt();
        let met = s.bodies.iter().any(|b| {
            let met = |after: f32| {
                let at = b.pos + b.vel * after;
                let near = closest_point_on_segment(me, ends, at);
                (near - at).truncate().length() < 2.0 * b.radius() + BESIDE_A_BLOW
            };
            b.alive && b.id != s.id && ally(b) && (met(0.0) || met(lands))
        });
        met || Self::would_cut(s, (ends, Vec3::ZERO), way, blow, ally)
    }

    /// An ally inside the wedge a swing of `reach` and `arc` would sweep, with a margin for
    /// where it will be when the swing lands.
    fn wedge_blocked(
        &self,
        s: &Senses<'_>,
        (reach, arc, windup): (f32, f32, Tick),
        t: &Body,
        ally: &dyn Fn(&Body) -> bool,
    ) -> bool {
        if self.careful {
            let own = s.me.mv.velocity * PACE_IN_A_BLOW;
            let way = t.pos - s.pos();
            return Self::would_cut(s, (s.pos(), own), way, (reach, arc, windup), ally);
        }
        let (fwd, _) = yaw_vectors(self.yaw);
        s.bodies.iter().any(|b| {
            if !b.alive || b.id == t.id || b.id == s.id || !ally(b) {
                return false;
            }
            let to = (b.pos - s.pos()).truncate();
            let d = to.length();
            d - b.radius() <= reach + 30.0
                && d > 1.0
                && fwd
                    .truncate()
                    .dot(to / d)
                    .clamp(-1.0, 1.0)
                    .acos()
                    .to_degrees()
                    <= arc * 0.5 + 25.0
        })
    }

    /// Turn within the limit and express the wish in the body's own axes.
    fn finish(&mut self, s: &Senses<'_>, f: Frame) -> Input {
        if let Some(point) = f.aim {
            let (yaw, pitch) = angles_to(s.eye(), point);
            let max = TURN_RATE_DEG_S * s.dt();
            self.yaw = (self.yaw + angle_diff(yaw, self.yaw).clamp(-max, max)).rem_euclid(360.0);
            self.pitch = (self.pitch + (pitch - self.pitch).clamp(-max, max)).clamp(-89.0, 89.0);
        }
        let rests = f.aim.is_some() && f.wish.length() < 0.6;
        let wish = self.courtesy.mind(s, f.wish, rests);
        let (fwd, right) = yaw_vectors(self.yaw);
        Input {
            buttons: f.buttons,
            yaw: self.yaw,
            pitch: self.pitch,
            forward: wish.dot(fwd).clamp(-1.0, 1.0),
            side: wish.dot(right).clamp(-1.0, 1.0),
            ability: f.ability,
            held: 0,
            target: 0,
            use_slot: 0,
        }
    }

    /// Stand, looking at `face` if given.
    pub fn idle(&mut self, s: &Senses<'_>, face: Option<Vec3>) -> Input {
        let mut f = Frame {
            aim: face,
            ..Frame::default()
        };
        if let Some(out) = self.flee_areas(s) {
            f.wish = out;
        }
        self.finish(s, f)
    }

    /// Stand up from a seat, then stand and look at `face` (a teacher whose rest is over: a
    /// press stands a seated body up, `mover.rs`'s seat). Pressed again until it stands, but
    /// no oftener than twice the time getting up takes: a press as it is up would seat it
    /// again.
    pub fn rise(&mut self, s: &Senses<'_>, face: Option<Vec3>) -> Input {
        if !s.me.seated() {
            return self.idle(s, face);
        }
        let f = Frame {
            aim: face,
            buttons: if s.tick % s.ticks(2 * gm_core::sim::STAND_MS) < 2 {
                buttons::SIT
            } else {
                0
            },
            ..Frame::default()
        };
        self.finish(s, f)
    }

    /// Hold the line against `foe` for `commander` (COMPANIONS.md 9.2): up to it, a little to
    /// the side of the way between the two, so that he sees it and gets at it; the guard up,
    /// and no blow.
    pub fn hold_the_line(&mut self, s: &Senses<'_>, foe: &Body, commander: &Body) -> Input {
        let me = s.pos();
        let way = (foe.pos - commander.pos).truncate().normalize_or_zero();
        let across = Vec3::new(way.y, -way.x, 0.0);
        let side = if (me - foe.pos).dot(across) < 0.0 {
            -1.0
        } else {
            1.0
        };
        let post = foe.pos + across * side * LINE - way.extend(0.0) * LINE * 0.25;
        let mut input = if (post - me).truncate().length() > 20.0 {
            self.go(s, post, 10.0).0
        } else {
            self.idle(s, Some(foe.centre()))
        };
        input.buttons &= !(buttons::PRIMARY | buttons::SECONDARY);
        input.ability = 0;
        if s.dist(foe) < LINE * 4.0 {
            input.buttons |= self.guarding(s);
        }
        input
    }

    /// The guard's button, for one who does nothing but guard: a block is held; a parry is
    /// pressed, again and again.
    pub fn guarding(&self, s: &Senses<'_>) -> u16 {
        match self.plan.guard {
            GuardPlan::Parry { .. } if s.tick % s.ticks(700).max(1) >= 2 => 0,
            _ => buttons::GUARD,
        }
    }

    /// Sit, or stay seated (SKILLS.md 2): a standing body presses to sit; a seated one
    /// presses nothing, since a press would stand it up.
    pub fn sit(&mut self, s: &Senses<'_>) -> Input {
        // Pressed again until it sits: a body that still slides, or was just hit, does not
        // sit down on a press, and a button that is held is pressed once.
        let press = !s.me.seated() && s.tick % s.ticks(250) < 2;
        let f = Frame {
            buttons: if press { buttons::SIT } else { 0 },
            ..Frame::default()
        };
        self.finish(s, f)
    }

    /// Walk to `goal` (within `arrive`), looking where it goes. Returns the frame and
    /// whether it has arrived.
    pub fn go(&mut self, s: &Senses<'_>, goal: Vec3, arrive: f32) -> (Input, bool) {
        let wish = match self.flee_areas(s) {
            Some(out) => out,
            None => self.walk(s, goal, arrive),
        };
        let arrived = wish == Vec3::ZERO;
        let aim = (!arrived).then(|| s.eye() + wish * 64.0);
        let f = Frame {
            wish,
            aim,
            ..Frame::default()
        };
        (self.finish(s, f), arrived)
    }

    /// The wish of an amble: the way to `goal` at `pace` of its speed, bent round whoever it
    /// would walk into. Unlike `walk`, which a fight is balanced on, it minds only a body it
    /// is about to meet, by both their ways (its neighbour in a squad on the march is not
    /// in its way), and goes only as far aside as it must by then; and it takes itself for stuck only when it stands (the grid's
    /// navigator does so whenever the goal is no nearer than before: whoever keeps up with
    /// somebody walking stepped aside every second).
    fn bend(&mut self, s: &Senses<'_>, goal: Vec3, arrive: f32, pace: f32) -> Vec3 {
        let me = s.pos();
        let steer = self
            .nav
            .steer(s.nav, s.world, me, goal, arrive, s.tick, s.hz);
        if steer.arrived {
            return Vec3::ZERO;
        }
        let dir = (steer.toward - me)
            .truncate()
            .extend(0.0)
            .normalize_or_zero();
        let right = Vec3::new(dir.y, -dir.x, 0.0);
        let own = s.sheet.derived.max_speed * pace;
        let side = self.nav.sidestep(s.tick);
        if side != 0.0 && s.me.mv.velocity.truncate().length() < own * 0.25 {
            return (dir * 0.3 + right * side).normalize_or_zero() * pace;
        }
        // Whom it meets first within the second, how near they would pass, and on what side.
        let meets = s
            .bodies
            .iter()
            .filter(|b| b.alive && b.id != s.id && (b.pos.z - me.z).abs() < 64.0)
            .filter(|b| (b.pos - goal).truncate().length() > arrive.max(48.0))
            .filter_map(|b| {
                let to = (b.pos - me).truncate();
                let closing = (dir * own - b.vel).truncate();
                let when = to.dot(closing) / closing.length_squared().max(1.0);
                let past = to - closing * when;
                let near = (0.0..MEETS_SECS).contains(&when) && past.length() < PASSES;
                near.then_some((when, b.id, past))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((when, id, past)) = meets else {
            self.round = None;
            return dir * pace;
        };
        let side = match self.round {
            Some((of, side, _)) if of == id => side,
            _ => {
                let off = if past.dot(right.truncate()) > 0.0 {
                    -1.0
                } else {
                    1.0
                };
                [off, -off]
                    .into_iter()
                    .find(|side| {
                        let probe = me + right * *side * 44.0 + dir * 28.0;
                        s.nav.walkable_line(s.world, me, probe)
                    })
                    .unwrap_or(off)
            }
        };
        self.round = Some((id, side, s.tick));
        // As far aside as it lacks room on that side, by the time they meet.
        let room = -side * past.dot(right.truncate());
        let aside = ((PASSES - room) / when.max(0.1)).clamp(0.0, own);
        (dir * own + right * side * aside).normalize_or_zero() * pace
    }

    /// Walk to `goal` as somebody who follows and does not fight, at `pace` of its speed,
    /// looking where it goes.
    pub fn amble(&mut self, s: &Senses<'_>, goal: Vec3, arrive: f32, pace: f32) -> Input {
        let wish = self.bend(s, goal, arrive, pace.clamp(0.0, 1.0));
        self.march(s, wish)
    }

    /// Go the way `wish` says (in the world, length 0..=1) as somebody who does not fight:
    /// the way changes smoothly and the body turns with it, out of harm's way first.
    pub fn march(&mut self, s: &Senses<'_>, wish: Vec3) -> Input {
        self.gait = match self.flee_areas(s) {
            Some(out) => out,
            None => {
                let wish = wish.clamp_length_max(1.0);
                self.gait + (wish - self.gait) * (1.0 - (-s.dt() / AMBLE_SECS).exp())
            }
        };
        // (On its way round there is a moment without a way to look; and one that hardly creeps
        // to its place keeps looking where it looked.)
        if self.gait.length() > LOOKS_FROM {
            let way = self.gait.y.atan2(self.gait.x).to_degrees();
            let off = angle_diff(way, self.yaw);
            let most = TURN_RATE_DEG_S * s.dt();
            let turn = off.signum() * (off.abs() - LOOKS_ALONG_DEG).max(0.0);
            self.yaw = (self.yaw + turn.clamp(-most, most)).rem_euclid(360.0);
        }
        self.pitch = 0.0;
        let f = Frame {
            wish: self.gait,
            ..Frame::default()
        };
        self.finish(s, f)
    }

    /// Stand at ease, turned toward `yaw` without haste.
    pub fn stand(&mut self, s: &Senses<'_>, yaw: f32) -> Input {
        self.gait = Vec3::ZERO;
        if let Some(out) = self.flee_areas(s) {
            let f = Frame {
                wish: out,
                ..Frame::default()
            };
            return self.finish(s, f);
        }
        let most = STAND_TURN_DEG_S * s.dt();
        let turn = angle_diff(yaw, self.yaw) * (s.dt() / STAND_TURN_SECS);
        self.yaw = (self.yaw + turn.clamp(-most, most)).rem_euclid(360.0);
        self.pitch = 0.0;
        self.finish(s, Frame::default())
    }

    /// Whether the kit has a ready way to fight at range.
    fn ranged_slot(&self) -> Option<(u8, f32, f32, Tick)> {
        match self.plan.shot() {
            Some((
                slot,
                Use::Shot {
                    speed,
                    gravity,
                    mends: false,
                    release,
                },
            )) => Some((slot, speed, gravity, release)),
            _ => None,
        }
    }

    /// What the running script is, by use.
    fn running(&self, s: &Senses<'_>) -> Option<Use> {
        let slot = s.me.script?.ability;
        [self.plan.primary, self.plan.secondary]
            .into_iter()
            .chain(self.plan.actives)
            .flatten()
            .find(|(i, _)| *i == slot)
            .map(|(_, u)| u)
    }

    /// Press a button on a frame where it was not held (activations are edges).
    fn pulse(s: &Senses<'_>, button: u16) -> u16 {
        if s.me.buttons_prev & button == 0 {
            button
        } else {
            0
        }
    }

    /// One frame of fighting `e.target` with the whole kit.
    pub fn fight(&mut self, s: &Senses<'_>, e: &Engage<'_>) -> Input {
        let t = e.target;
        let me = s.pos();
        let eye = s.eye();
        let to = (t.pos - me).truncate();
        let d = to.length();
        let dir = if d > 1.0 {
            (to / d).extend(0.0)
        } else {
            Vec3::X
        };
        let side = Vec3::new(dir.y, -dir.x, 0.0);
        let seen = self.sees(s, t);
        let reach = self.plan.reach();
        let ranged = self.ranged_slot();
        let keep_range = e.range > 0.0 && ranged.is_some();
        let busy = s.me.script.is_some();
        let mut f = Frame {
            aim: Some(t.centre()),
            ..Frame::default()
        };

        if tick_delta(s.tick, self.next_strafe) >= 0 {
            self.strafe = if self.rng.next_f32() < 0.5 { 1.0 } else { -1.0 };
            self.next_strafe = s.tick.wrapping_add(s.hz / 2 + self.rng.below(s.hz));
        }

        // ---- where to stand ----
        let in_reach = d - t.radius() <= reach * 0.85;
        if !seen {
            f.wish = self.walk(s, t.pos, (reach * 0.7).max(40.0));
        } else if keep_range {
            if d > e.range + 60.0 {
                f.wish = self.walk(s, t.pos, e.range);
            } else if d < e.range - 110.0 {
                f.wish = -dir + side * (self.strafe * 0.5);
            } else {
                f.wish = side * (self.strafe * 0.5);
            }
        } else if !in_reach {
            f.wish = self.walk(s, t.pos, (reach * 0.7 + t.radius()).max(40.0));
        } else if e.flank {
            // In its face, or inside the sweep of its swing: work round to its back.
            let facing_me = t.facing().truncate().dot(-to.normalize_or_zero());
            if facing_me > -0.3 {
                // Round the target by the shorter way to its back: `side` is the
                // counter-clockwise tangent, taken when the back lies that way.
                let way = if to.perp_dot(t.facing().truncate()) >= 0.0 {
                    1.0
                } else {
                    -1.0
                };
                f.wish = side * way + dir * 0.15;
            }
        } else {
            f.wish = side * (self.strafe * 0.25);
        }

        if self.lanes
            && seen
            && keep_range
            && d >= e.range - 110.0
            && let Some(way) = self.walk_clear(s, t, e.ally)
        {
            f.wish = way;
        }
        if let Some(out) = e.lane.and_then(|lane| Self::off_the_lane(s, lane)) {
            // (In reach it keeps in reach: round the foe, and not away from it.)
            f.wish = (out + dir * 0.2).normalize_or_zero();
        }

        // ---- the tether: a held post or a leash ----
        if let Some((post, radius)) = e.tether {
            let out = (me - post).truncate().length();
            if out > radius {
                f.wish = self.walk(s, post, radius * 0.5);
            } else if out > radius - 24.0 && f.wish.dot((me - post).normalize_or_zero()) > 0.0 {
                f.wish = Vec3::ZERO;
            }
        }

        // ---- its room: to the edge and no further ----
        if !e.within.is_empty() {
            f.wish = match held_in(e.within, me, f.wish) {
                Some(wish) => wish,
                None => self.walk(s, e.tether.map_or(me, |(post, _)| post), 16.0),
            };
        }

        // ---- what is coming ----
        if let Some(out) = self.flee_areas(s) {
            f.wish = out;
        }
        let threat = self.threatened(s, e.hostile);
        let mut guarding = false;
        match self.plan.guard {
            GuardPlan::Block { cost, .. } => {
                if let Some(th) = threat {
                    if s.me.stamina >= cost {
                        self.guard_until = s.tick.wrapping_add(s.ticks(120));
                        f.aim = Some(th.centre());
                    } else {
                        // A shield arm that cannot pay for the next blow steps out of its
                        // reach instead of having the guard broken.
                        f.wish = (s.pos() - th.pos)
                            .truncate()
                            .extend(0.0)
                            .normalize_or_zero();
                        f.aim = Some(th.centre());
                    }
                }
                if tick_delta(s.tick, self.guard_until) < 0 && !busy {
                    f.buttons |= buttons::GUARD;
                    guarding = true;
                }
            }
            GuardPlan::Parry { slot, .. } => {
                if let Some(th) = threat
                    && !busy
                    && s.ready(slot)
                {
                    // A creature's swing is public knowledge: wait for its end. A stranger's
                    // is answered on reaction.
                    let windup = th.creature.and_then(|c| {
                        let def = s.pack.creatures.get(c as usize)?;
                        KitPlan::swing_windup(s.pack, def.build.primary)
                    });
                    let since = self
                        .windups
                        .iter()
                        .find(|(id, _)| *id == th.id)
                        .map_or(0, |(_, at)| tick_delta(s.tick, *at));
                    let ahead = s.ticks((110 + self.earlier) as u32) as i32;
                    let due = windup.is_none_or(|w| since + ahead >= w as i32);
                    if due {
                        f.aim = Some(th.centre());
                        f.buttons |= Self::pulse(s, buttons::GUARD);
                        guarding = true;
                    }
                }
            }
            GuardPlan::None => {}
        }

        // A body with a shield does not open itself while a blow it could block is on its
        // way: it starts nothing until the swing has landed (and answers in the recovery).
        // The same body swings only into an opening: while the target faces it within
        // reach and is not recovering, casting or staggered, it waits behind its shield, for
        // `PATIENCE_MS` at most.
        let shield = matches!(self.plan.guard, GuardPlan::Block { .. });
        let facing_me = t.facing().truncate().dot(-to.normalize_or_zero()) >= 0.3;
        let opening = !facing_me
            || d > THREAT_REACH
            || matches!(
                t.anim,
                anim::RECOVER | anim::CAST | anim::STAGGER | anim::DEAD
            );
        let waited = if shield && !opening && !busy {
            tick_delta(s.tick, *self.waiting.get_or_insert(s.tick))
        } else {
            self.waiting = None;
            0
        };
        let patient = waited < s.ticks(PATIENCE_MS) as i32;
        let hold_back = shield && (self.blow_coming(s, e.hostile) || (!opening && patient));

        // ---- a script already running: keep it on target ----
        if busy {
            match self.running(s) {
                Some(Use::Shot {
                    speed,
                    gravity,
                    mends: false,
                    ..
                }) => {
                    let (ey, ep) = self.error;
                    let p = lead(eye, t, speed, gravity);
                    if Self::line_blocked(s, eye, p, t.id, e.ally, self.careful.then_some(speed)) {
                        // A friend stepped into the line after the trigger was pulled: the
                        // shot goes over everybody's head instead.
                        f.aim = Some(eye + dir * 64.0 + Vec3::Z * 64.0);
                        return self.finish(s, f);
                    }
                    let dist = (p - eye).length();
                    f.aim = Some(
                        p + side * (ey.to_radians().tan() * dist)
                            + Vec3::Z * (ep.to_radians().tan() * dist),
                    );
                }
                Some(Use::Aimed { .. }) => {
                    f.aim = Some(e.artillery.unwrap_or(t).feet() + Vec3::Z * 8.0)
                }
                Some(Use::Swing { reach, arc, windup }) if self.careful => {
                    let next = me + f.wish * 24.0;
                    let blow = (reach, arc, windup);
                    if Self::would_cut(s, (next, Vec3::ZERO), t.pos - next, blow, e.ally) {
                        f.wish = Vec3::ZERO;
                    }
                }
                _ => {}
            }
            return self.finish(s, f);
        }
        if guarding || hold_back {
            return self.finish(s, f);
        }

        // ---- the kit: actives from the highest slot, then the primary, then the secondary ----
        let near_hostiles = |radius: f32| {
            s.bodies
                .iter()
                .filter(|b| b.alive && (e.hostile)(b) && (b.pos - me).truncate().length() <= radius)
                .count()
        };
        let my_id = s.id;
        let near = |centre: Vec3, radius: f32, who: &dyn Fn(&Body) -> bool| {
            s.bodies
                .iter()
                .filter(|b| {
                    b.alive
                        && b.id != my_id
                        && who(b)
                        && (b.pos - centre).truncate().length() <= radius + b.radius() + 24.0
                })
                .count()
        };
        let careful = self.careful;
        let near_allies = |centre: Vec3, radius: f32| near(centre, radius, e.ally);
        let near_mates = |centre: Vec3, radius: f32| {
            near(centre, radius, &|b| {
                (e.ally)(b) && (!careful || b.party == s.party)
            })
        };
        for (i, slot) in self.plan.actives.into_iter().enumerate().rev() {
            let Some((slot, use_)) = slot else { continue };
            if !s.ready(slot) {
                continue;
            }
            let go = match use_ {
                Use::Buff => seen && d < 600.0 && !self.buffed(s, slot),
                Use::Burst {
                    radius,
                    harmful: true,
                } => near_hostiles(radius * 0.8) >= 1 && near_allies(me, radius) == 0,
                // (Well within it: he steps back while it is drawn in.)
                Use::Cone {
                    length,
                    arc,
                    release,
                } => {
                    seen && d - t.radius() <= length * 0.8
                        && self.aimed(eye, t.centre(), arc * 0.25)
                        && !self.wedge_blocked(s, (length, arc, release), t, e.ally)
                }
                Use::Burst {
                    radius,
                    harmful: false,
                } => seen && d < 500.0 && near_mates(me, radius) >= 1 && !self.buffed(s, slot),
                Use::Placed {
                    ahead,
                    radius,
                    harmful: true,
                } => {
                    let at = me + dir * ahead;
                    seen && (d - ahead).abs() < radius * 0.6
                        && self.aimed(eye, t.centre(), 12.0)
                        && near_allies(at, radius) == 0
                }
                Use::Aimed {
                    range,
                    radius,
                    harmful: true,
                } => {
                    let at = e.artillery.unwrap_or(t);
                    let point = at.feet() + Vec3::Z * 8.0;
                    let ok = (at.id != t.id || seen)
                        && s.dist(at) <= range * 0.95
                        && near_allies(at.pos, radius) == 0;
                    if ok {
                        f.aim = Some(point);
                    }
                    ok && self.aimed(eye, point, 6.0)
                }
                Use::Shot {
                    speed,
                    gravity,
                    mends: false,
                    ..
                } => {
                    let p = lead(eye, t, speed, gravity);
                    seen && (140.0..800.0).contains(&d)
                        && self.aimed(eye, p, 5.0)
                        && !Self::line_blocked(
                            s,
                            eye,
                            p,
                            t.id,
                            e.ally,
                            self.careful.then_some(speed),
                        )
                }
                Use::Swing { reach, arc, windup } => {
                    d - t.radius() <= reach * 0.9
                        && self.aimed(eye, t.centre(), arc * 0.3)
                        && !self.wedge_blocked(s, (reach, arc, windup), t, e.ally)
                }
                Use::Closer => {
                    if keep_range {
                        // A way out: dash along the wish, which already points away.
                        d < 150.0 && seen
                    } else {
                        seen && (220.0..520.0).contains(&d)
                            && self.aimed(eye, t.centre(), 15.0)
                            && !(self.careful && Self::would_run_down(s, slot, t, e.ally))
                            && {
                                f.wish = dir;
                                true
                            }
                    }
                }
                Use::Blink { distance } => {
                    !keep_range
                        && seen
                        && (distance * 0.9..distance * 1.8).contains(&d)
                        && self.aimed(eye, t.centre(), 10.0)
                }
                // Helpful areas and mending shots are the healer's business (`mend`).
                Use::Placed { harmful: false, .. }
                | Use::Aimed { harmful: false, .. }
                | Use::Shot { mends: true, .. } => false,
            };
            if go {
                f.ability = i as u8 + 1;
                return self.finish(s, f);
            }
        }
        if let Some((slot, Use::Swing { reach, arc, windup })) = self.plan.swing()
            && s.ready(slot)
            && d - t.radius() <= reach
            && self.aimed(eye, t.centre(), arc * 0.35)
            && !self.wedge_blocked(s, (reach, arc, windup), t, e.ally)
        {
            f.buttons |= Self::pulse(s, KitPlan::button_for(slot));
            return self.finish(s, f);
        }
        if let Some((slot, speed, gravity, _)) = ranged
            && seen
            && s.ready(slot)
            && d - t.radius() > reach + 20.0
            && d < 950.0
        {
            let p = lead(eye, t, speed, gravity);
            f.aim = Some(p);
            if self.aimed(eye, p, 3.0) {
                if Self::line_blocked(s, eye, p, t.id, e.ally, self.careful.then_some(speed)) {
                    // Step aside for a clear line rather than shoot a friend in the back.
                    f.wish = side * self.strafe;
                } else {
                    self.error = (
                        self.rng.range_f32(-1.0, 1.0) * AIM_ERROR_DEG * 1.7,
                        self.rng.range_f32(-1.0, 1.0) * AIM_ERROR_DEG * 1.7,
                    );
                    f.buttons |= Self::pulse(s, KitPlan::button_for(slot));
                }
            }
        }
        self.finish(s, f)
    }

    /// The Yard's teacher says why its parry did not turn his blow: the next one comes that much
    /// earlier or later. (What it sees and what it presses are both late by the way to the
    /// zone: on a slow one its first is too late, as anybody's is.)
    pub fn minds(&mut self, late: bool) {
        let more = if late { 60 } else { -60 };
        self.earlier = (self.earlier + more).clamp(-60, 420);
    }

    /// One frame with the Yard's teacher (START.md 5), whose round asks for `asks`: a person's
    /// stand-in does as it is told. It strikes him as anybody, its skill kept for when he asks
    /// for it; told to turn a blow it stands before him, strikes no more (no guard comes up in
    /// a swing) and guards, or steps back out of his reach with nothing to guard with; told to
    /// use its skill it uses it.
    pub fn learn(&mut self, s: &Senses<'_>, e: &Engage<'_>, asks: Round) -> Input {
        if asks == Round::Strike {
            // (Out of the plan, not off the input: a frame that goes to a skill has no blow.)
            let skills = std::mem::take(&mut self.plan.actives);
            let input = self.fight(s, e);
            self.plan.actives = skills;
            return input;
        }
        let before_him = Engage {
            tether: None,
            flank: false,
            range: 0.0,
            ..*e
        };
        let mut input = self.fight(s, &before_him);
        input.buttons &= !(buttons::PRIMARY | buttons::SECONDARY);
        input.ability = 0;
        match asks {
            Round::Turn if matches!(self.plan.guard, GuardPlan::None) => {
                let shown = matches!(e.target.anim, anim::WINDUP | anim::SWING);
                if shown && s.dist(e.target) < THREAT_REACH + 40.0 {
                    // (With a wall behind it: aside, where there is room.)
                    let (fwd, right) = yaw_vectors(input.yaw);
                    let me = s.pos();
                    let free = |way: Vec3| s.nav.walkable_line(s.world, me, me + way * 96.0);
                    (input.forward, input.side) = match () {
                        _ if free(-fwd) => (-1.0, 0.0),
                        _ if free(right) => (0.0, 1.0),
                        _ => (0.0, -1.0),
                    };
                }
            }
            Round::Skill => {
                let free = s.me.script.is_none() && s.me.guard == gm_core::sim::GuardState::None;
                // (Pressed again now and then: one that is cooling, or is not paid for yet.)
                if free && s.tick.is_multiple_of(s.ticks(250)) {
                    input.buttons &= !buttons::GUARD;
                    input.ability = 1;
                }
            }
            _ => {}
        }
        input
    }

    /// Whether the status a self-buff in `slot` gives is already on the mind.
    fn buffed(&self, s: &Senses<'_>, slot: u8) -> bool {
        use gm_core::vocab::Verb;
        s.sheet.kit.abilities[slot as usize]
            .steps
            .iter()
            .any(|st| match &st.verb {
                Verb::ApplyStatus(a) => s.me.statuses.has(a.status),
                Verb::AreaEffect(a) => a.effects.iter().any(|e| s.me.statuses.has(e.status)),
                _ => false,
            })
    }

    /// Whether it has the MP for one more mending of any kind.
    pub fn can_mend(&self, s: &Senses<'_>) -> bool {
        let mends = |u: &Use| {
            matches!(
                u,
                Use::Shot { mends: true, .. } | Use::Aimed { harmful: false, .. }
            )
        };
        let slots = self.plan.actives.iter().chain([&self.plan.secondary]);
        let mut costs = slots
            .flatten()
            .filter(|(_, u)| mends(u))
            .filter_map(|(slot, _)| s.sheet.kit.abilities.get(*slot as usize))
            .map(|ab| gm_core::sim::cost_of(s.sheet, ab).1);
        costs.any(|focus| s.me.focus >= focus)
    }

    /// A healing circle at the mind's own feet, when the kit has one ready: look down, cast.
    /// `None` when there is nothing to cast.
    pub fn circle_self(&mut self, s: &Senses<'_>) -> Option<Input> {
        let busy = s.me.script.is_some();
        let running = matches!(self.running(s), Some(Use::Aimed { harmful: false, .. }));
        let slot = self.plan.actives.into_iter().position(
            |a| matches!(a, Some((slot, Use::Aimed { harmful: false, .. })) if s.ready(slot)),
        );
        if !(running || (!busy && slot.is_some())) {
            return None;
        }
        let (fwd, _) = yaw_vectors(self.yaw);
        let point = s.pos() + fwd * 24.0 + Vec3::Z * gm_core::trace::Hull::Player.mins().z;
        let mut f = Frame {
            aim: Some(point),
            ..Frame::default()
        };
        if let Some(out) = self.flee_areas(s) {
            f.wish = out;
        }
        if !busy
            && self.aimed(s.eye(), point, 8.0)
            && let Some(i) = slot
        {
            f.ability = i as u8 + 1;
        }
        Some(self.finish(s, f))
    }

    /// Up to `ally` until it stands beside him. (Its commander it goes round otherwise, with
    /// more room than that: `Courtesy`; for this frame it does not, or it would circle him.)
    fn up_to(&mut self, s: &Senses<'_>, ally: &Body) -> Vec3 {
        if self.courtesy.to == Some(ally.id) {
            self.courtesy.to = None;
        }
        self.walk(s, ally.pos, 44.0)
    }

    /// One frame of healing `ally` (COMPANIONS.md 4): keep it in sight and in range, stay out
    /// of the nearest hostile's reach, mend it; a circle when it is badly hurt.
    pub fn mend(&mut self, s: &Senses<'_>, ally: &Body, hostile: &dyn Fn(&Body) -> bool) -> Input {
        let me = s.pos();
        let eye = s.eye();
        let d = s.dist(ally);
        let seen = self.sees(s, ally);
        let busy = s.me.script.is_some();
        let mut f = Frame {
            aim: Some(ally.centre()),
            ..Frame::default()
        };
        // Position: in sight, within 420 u, and not within 220 u of anything hostile.
        let danger = s
            .bodies
            .iter()
            .filter(|b| b.alive && hostile(b))
            .map(|b| (s.dist(b), b))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((hd, h)) = danger
            && hd < 220.0
        {
            f.wish = (me - h.pos).truncate().extend(0.0).normalize_or_zero();
        } else if !seen || d > 420.0 {
            // (Behind a pillar at arm's length he is no more in sight than across the room: who
            // stopped 200 units short of him there stood and "healed" till he walked off, B-12.)
            f.wish = if seen {
                self.walk(s, ally.pos, 200.0)
            } else {
                self.up_to(s, ally)
            };
        }
        if let Some(out) = self.flee_areas(s) {
            f.wish = out;
        }
        if busy {
            match self.running(s) {
                Some(Use::Shot {
                    speed,
                    gravity,
                    mends: true,
                    ..
                }) => {
                    f.aim = Some(lead(eye, ally, speed, gravity));
                }
                Some(Use::Aimed { harmful: false, .. }) => {
                    f.aim = Some(ally.feet() + Vec3::Z * 8.0)
                }
                _ => {}
            }
            return self.finish(s, f);
        }
        let hurt = ally.health_for(s.party).unwrap_or(1000);
        // The circle for a body in real trouble, the dart otherwise; never on a regenerating
        // body that is nearly whole (the credit is only for damage mended).
        for (i, slot) in self.plan.actives.into_iter().enumerate() {
            if let Some((
                slot,
                Use::Aimed {
                    range,
                    harmful: false,
                    ..
                },
            )) = slot
                && s.ready(slot)
                && seen
                && hurt < 550
                && d <= range * 0.95
            {
                let p = ally.feet() + Vec3::Z * 8.0;
                f.aim = Some(p);
                if self.aimed(eye, p, 6.0) {
                    f.ability = i as u8 + 1;
                }
                return self.finish(s, f);
            }
        }
        if let Some((
            slot,
            Use::Shot {
                speed,
                gravity,
                mends: true,
                ..
            },
        )) = self.plan.secondary
            && s.ready(slot)
            && seen
            && hurt < self.mends_below
            && !ally.has(Status::Regen)
            && d < 700.0
        {
            let p = lead(eye, ally, speed, gravity);
            f.aim = Some(p);
            // Anyone in the way gets the dart instead: friend or foe, it would be wasted.
            let blocked = s.bodies.iter().any(|b| {
                b.alive
                    && b.id != ally.id
                    && b.id != s.id
                    && (closest_point_on_segment(eye, p, b.centre()) - b.centre()).length()
                        < b.radius() + 10.0
            });
            if blocked {
                // Round to where the line is clear; with no such place near, up to him.
                // (A step aside, always to the same side, ended at a wall: the healer stood
                // there and "healed" for a minute and a half, 2026-12-25.)
                let anybody = |b: &Body| b.id != s.id;
                f.wish = match self.walk_clear(s, ally, &anybody) {
                    Some(way) => way,
                    None => self.up_to(s, ally),
                };
            } else if self.aimed(eye, p, 2.5) {
                f.buttons |= Self::pulse(s, buttons::SECONDARY);
            }
        }
        self.finish(s, f)
    }
}

impl KitPlan {
    /// The windup of the swing in pack ability `index`, when it is one: what a mind may know
    /// about a creature's primary from the public content.
    pub fn swing_windup(pack: &gm_core::build::ContentPack, index: u16) -> Option<Tick> {
        use gm_core::vocab::Verb;
        let ab = &pack.abilities.get(index as usize)?.ability;
        let step = ab.steps.first()?;
        match &step.verb {
            Verb::MeleeArc(m) => Some(step.at + m.timing.windup),
            _ => None,
        }
    }
}
