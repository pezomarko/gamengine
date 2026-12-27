use glam::{Vec2, Vec3};
use gm_core::collide::{Aabb, sweep_bodies};
use gm_core::sim::tick_delta;
use gm_core::trace::{CollisionWorld, Hull};

use super::fight::{CHASE_SECS, Field};
use super::{Body, Rpg, Word};

const AHEAD: f32 = 72.0;
const TURN: f32 = 15.0;
const TURNS: u32 = 7;
const SIDE_MS: u32 = 1000;
const STEP_UP: f32 = 18.0;
const STRIDE: f32 = 24.0;
const OFF_THE_SPOT: f32 = 96.0;
const SAME_GOAL: f32 = 64.0;

#[derive(Clone, Copy)]
pub(super) struct Hung {
    at: Vec3,
    since: u32,
    goal: Vec3,
    last: u32,
}

fn walks(world: &dyn CollisionWorld, from: Vec3, to: Vec3) -> Option<Vec3> {
    let way = (to - from).truncate();
    let steps = (way.length() / STRIDE).ceil().max(1.0);
    let stride = (way / steps).extend(0.0);
    (0..steps as u32).try_fold(from, |at, _| {
        let up = at + Vec3::Z * STEP_UP;
        let over = world.trace(Hull::Player, up, up + stride);
        let down = over.end - Vec3::Z * STEP_UP * 2.0;
        let floor = world.trace(Hull::Player, over.end, down);
        (over.fraction >= 1.0 && floor.fraction < 1.0).then_some(floor.end)
    })
}

impl Rpg {
    pub(super) fn way_round(&mut self, f: &Field, goal: Vec3, toward: Vec3) -> Vec2 {
        let me = f.mover.mv.origin;
        let wish = (toward - me).truncate().normalize_or_zero();
        let half = Hull::Player.maxs().x;
        let there = |b: &Aabb| {
            let off = (goal - (b.mins + b.maxs) * 0.5).truncate().abs();
            off.max_element() < half * 2.0
        };
        let bodies: Vec<Aabb> = f
            .bodies
            .iter()
            .filter(|b| !f.sides.squad.contains(&b.id))
            .map(Body::bounds)
            .filter(|b| !there(b))
            .collect();
        let far = AHEAD.min((toward - me).truncate().length());
        let own = Some(f.mover.aabb());
        let sweep = |from: Vec3, to: Vec3, bodies: &[Aabb]| {
            sweep_bodies(Hull::Player, from, to, bodies, own).fraction
        };
        let ahead = me + (wish * far).extend(0.0);
        let met = bodies
            .iter()
            .map(|b| (b, sweep(me, ahead, std::slice::from_ref(b))))
            .filter(|(_, fraction)| *fraction < 1.0)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        let Some((met, _)) = met else {
            return wish;
        };
        let middle = (met.mins + met.maxs) * 0.5;
        let open = |way: Vec2| {
            let beside = me + (way * AHEAD).extend(0.0);
            let along = (middle - beside).truncate().dot(wish) + half * 2.0;
            let past = beside + (wish * along.max(0.0)).extend(0.0);
            sweep(me, beside, &bodies) >= 1.0
                && sweep(beside, past, &bodies) >= 1.0
                && walks(f.world, me, beside).is_some_and(|at| walks(f.world, at, past).is_some())
        };
        let find = |side: f32| {
            (1..=TURNS).find_map(|k| {
                let turn = (side * TURN * k as f32).to_radians();
                let way = Vec2::from_angle(turn).rotate(wish);
                open(way).then_some((k, way))
            })
        };
        let kept = self
            .round
            .filter(|(_, until)| tick_delta(f.tick, *until) < 0);
        let kept = kept.and_then(|(side, _)| Some((side, find(side)?)));
        let found = kept.or_else(|| {
            let sides = [1.0, -1.0].into_iter();
            sides
                .filter_map(|side| Some((side, find(side)?)))
                .min_by_key(|(_, (k, _))| *k)
        });
        let Some((side, (_, way))) = found else {
            return wish;
        };
        self.round = Some((side, f.tick.wrapping_add(f.hz * SIDE_MS / 1000)));
        way
    }

    pub(super) fn hangs(&mut self, f: &Field, goal: Vec3) -> bool {
        let (pos, tick) = (f.mover.mv.origin, f.tick);
        let kept = self.hung.filter(|h| {
            !f.held()
                && f.mover.script.is_none()
                && tick_delta(tick, h.last) <= 1
                && (h.goal - goal).length() < SAME_GOAL
                && (h.at - pos).truncate().length() < OFF_THE_SPOT
        });
        let (at, since) = kept.map_or((pos, tick), |h| (h.at, h.since));
        self.hung = Some(Hung {
            at,
            since,
            goal,
            last: tick,
        });
        tick_delta(tick, since) >= (CHASE_SECS * f.hz) as i32
    }

    pub(super) fn gives_up(&mut self) -> Word {
        self.hung = None;
        self.walk = None;
        self.placed = None;
        self.stand();
        Word::InTheWay
    }
}
