//! What a companion owes the body it follows, whatever else it is doing (COMPANIONS.md 4.1):
//! it goes round him and not through him, and in a fight it does not come to rest between him
//! and his eye. (The two pass through each other, PROTOCOL.md 7.5: that is so that it can
//! never shut him in, and no leave to run through his picture. The blind playtest of
//! 2026-12-25, B-30: at three fights of four somebody did.)

use glam::{Vec2, Vec3};
use gm_core::movement::yaw_vectors;
use gm_core::sim::tick_delta;
use gm_core::tick::Tick;
use gm_core::vocab::EntityId;

use crate::companion::{in_the_way, seen_from};
use crate::sense::{Body, Senses};

/// It looks this many seconds ahead of itself for him, by both their ways, and leaves this much
/// room between the two middles (at 33 units the bodies touch).
const MEETS_SECS: f32 = 0.6;
const ROOM: f32 = 48.0;
/// Nearer than this it is in him already: out by the side it is on.
const IN_HIM: f32 = 40.0;
/// After so long in his picture it steps out of it, at this part of its speed.
const IN_VIEW_MS: u32 = 500;
const STEPS_OUT: f32 = 0.7;

/// Whom it minds, and what it is doing about him.
#[derive(Default)]
pub struct Courtesy {
    /// (Whoever's goal he is stops before him by itself, at more than `ROOM`, or goes past.)
    pub to: Option<EntityId>,
    /// The side it goes round him on (1: to its right), until it is past.
    side: Option<f32>,
    in_view: Option<Tick>,
}

impl Courtesy {
    /// The way to go for one that would go `wish` (in the world, length 0..=1). `rests`: it
    /// fights, and has nowhere to be: it stands, or steps from side to side.
    pub fn mind(&mut self, s: &Senses<'_>, wish: Vec3, rests: bool) -> Vec3 {
        let level = |c: &&Body| c.alive && (c.pos.z - s.pos().z).abs() < 64.0;
        let Some(c) = self.to.and_then(|id| s.body(id)).filter(level) else {
            return wish;
        };
        let out = if rests { self.out_of_view(s, c) } else { None };
        if !rests {
            self.in_view = None;
        }
        self.round(s, c, out.unwrap_or(wish))
    }

    /// Across his picture to the nearer edge of it, for one that has rested between him and
    /// his eye for a while.
    fn out_of_view(&mut self, s: &Senses<'_>, c: &Body) -> Option<Vec3> {
        let me = s.pos();
        let (ahead, right) = seen_from(c, me);
        if ahead >= 0.0 || !in_the_way(ahead, right) {
            self.in_view = None;
            return None;
        }
        let since = *self.in_view.get_or_insert(s.tick);
        if (tick_delta(s.tick, since) as u32) < s.ticks(IN_VIEW_MS) || s.me.script.is_some() {
            return None;
        }
        let across = yaw_vectors(c.yaw).1 * if right < 0.0 { -1.0 } else { 1.0 };
        [across, -across]
            .into_iter()
            .find(|out| s.nav.walkable_line(s.world, me, me + *out * ROOM))
            .map(|out| out * STEPS_OUT)
    }

    /// `wish`, bent as far aside as it takes not to walk into him.
    fn round(&mut self, s: &Senses<'_>, c: &Body, wish: Vec3) -> Vec3 {
        let own = s.sheet.derived.max_speed * s.me.statuses.speed_scale();
        let go = wish.truncate() * own;
        let to = (c.pos - s.pos()).truncate();
        if go.length() < 20.0 {
            self.side = None;
            return wish;
        }
        let dir = go.normalize();
        let right = Vec2::new(dir.y, -dir.x);
        let closing = go - c.vel.truncate();
        let when = to.dot(closing) / closing.length_squared().max(1.0);
        let past = to - closing * when;
        let inside = to.length() < IN_HIM;
        if inside && dir.dot(to) <= 0.0 {
            return wish; // (on its way out)
        }
        if !inside && (!(0.0..MEETS_SECS).contains(&when) || past.length() >= ROOM) {
            self.side = None;
            return wish;
        }
        let side = *self.side.get_or_insert_with(|| {
            // Past him on the side it would pass on anyhow; the other where that is shut.
            let off = if past.dot(right) > 0.0 { -1.0 } else { 1.0 };
            let open = |side: &f32| {
                let probe = s.pos() + (right * *side * ROOM + dir * ROOM * 0.5).extend(0.0);
                s.nav.walkable_line(s.world, s.pos(), probe)
            };
            [off, -off].into_iter().find(open).unwrap_or(off)
        });
        let way = if inside {
            right * side - dir * 0.3
        } else {
            let room = -side * past.dot(right);
            let aside = ((ROOM - room) / when.max(0.1)).clamp(0.0, own);
            go + right * side * aside
        };
        way.normalize_or_zero().extend(0.0) * wish.length()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::companion::Companion;
    use crate::fighter::Fighter;
    use crate::kit::KitPlan;
    use crate::nav::NavGrid;
    use crate::view::ZoneView;
    use gm_core::collide::BoxWorld;
    use gm_core::sim::{Input, Zone, test_content};
    use gm_core::tick::TickRate;

    /// A companion at `from` does what `mind` says for `secs`, its commander at the origin
    /// facing +x and walking as `lead` says: where it was from him, a tick at a time.
    fn beside_him(
        from: Vec3,
        lead: Input,
        secs: f32,
        mind: impl Fn(&mut Fighter, &Senses<'_>) -> Input,
    ) -> Vec<Vec3> {
        let rate = TickRate::COMBAT;
        let world = BoxWorld::floor();
        let mut zone = Zone::new(rate, 1, vec![], test_content::pack(rate));
        let build = zone.content.build("blade").unwrap().clone();
        let leader = zone.add_player_at(build.clone(), 0, Vec3::Z * 24.0, 0.0);
        let me = zone.add_player_at(build, 0, from, 0.0);
        zone.set_commander(me, leader);
        let sheet = zone.player(me).unwrap().sheet.clone();
        static NAV: std::sync::OnceLock<NavGrid> = std::sync::OnceLock::new();
        let nav = NAV.get_or_init(|| NavGrid::build(&world, &[Vec3::Z * 24.0]));
        let mut fighter = Fighter::new(1, KitPlan::of(&sheet.kit), 0.0);
        fighter.courtesy.to = Some(leader);
        let mut off = Vec::new();
        for t in 1..=(secs * 64.0) as u32 {
            let view = ZoneView::of(&zone, &|_| None);
            let s = view.senses(&zone, me, &world, nav).unwrap();
            let input = mind(&mut fighter, &s);
            zone.queue_input(me, t, input, 0);
            zone.queue_input(leader, t, lead, 0);
            zone.step(&world);
            let at = |id| zone.player(id).unwrap().mover.mv.origin;
            off.push(at(me) - at(leader));
        }
        off
    }

    /// How near the two came, as the bodies count it: the wider of the two ways off.
    fn nearest(off: &[Vec3]) -> f32 {
        let gap = |o: &Vec3| o.truncate().abs().max_element();
        off.iter().map(gap).fold(f32::MAX, f32::min)
    }

    #[test]
    fn a_companion_goes_round_its_commander() {
        let stands = Input::default();
        for from in [0.0, 6.0, -20.0] {
            // From behind him to a spot before him: round him, and there.
            let goal = Vec3::new(260.0, from, 24.0);
            let start = Vec3::new(-260.0, from, 24.0);
            let off = beside_him(start, stands, 4.0, |f, s| f.go(s, goal, 12.0).0);
            assert!(nearest(&off) > 32.0, "from {from}: {}", nearest(&off));
            let end = *off.last().unwrap();
            assert!((end - goal).truncate().length() < 60.0, "it ended at {end}");
        }
        // Across his way as he runs into it.
        let runs = Input {
            forward: 1.0,
            ..Input::default()
        };
        let goal = Vec3::new(200.0, 400.0, 24.0);
        let start = Vec3::new(200.0, -200.0, 24.0);
        let off = beside_him(start, runs, 3.0, |f, s| f.go(s, goal, 12.0).0);
        assert!(nearest(&off) > 24.0, "{}", nearest(&off));
        // One he has run into, who fights somebody beyond him, comes out of him.
        let start = Vec3::new(-10.0, 4.0, 24.0);
        let off = beside_him(start, stands, 1.0, |f, s| f.go(s, goal, 12.0).0);
        assert!(nearest(&off[24..]) > 32.0, "{}", nearest(&off[24..]));
    }

    /// Called back from beyond a line he may not cross, it ends on his side of it, though he
    /// stands right at it and it is a step from him: round him, and not in him.
    #[test]
    fn a_companion_that_is_called_back_ends_behind_him() {
        // (From a stand right by him it brushes him.)
        for (from, room) in [(300.0, 32.0), (90.0, 24.0), (50.0, 24.0)] {
            let start = Vec3::new(from, 10.0, 24.0);
            let mind = std::cell::RefCell::new(None);
            // (He is at the line: what is over it is before him.)
            let off = beside_him(start, Input::default(), 4.0, |fighter, s| {
                let mut mind = mind.borrow_mut();
                let mind = mind.get_or_insert_with(|| Companion::new(1, s.sheet, 0.0));
                let him = s.bodies.iter().find(|b| b.id != s.id).unwrap();
                if s.pos().x - him.pos.x > -20.0 {
                    mind.fighter_minds(him.id);
                    return mind.come_back(s, him);
                }
                fighter.idle(s, None)
            });
            let end = *off.last().unwrap();
            assert!(end.x < -20.0, "from {from} it ended at {end}");
            assert!(nearest(&off) > room, "from {from}: {}", nearest(&off));
        }
    }

    #[test]
    fn a_companion_in_a_fight_does_not_rest_in_his_picture() {
        let foe = Vec3::new(500.0, 0.0, 48.0);
        for (back, right) in [(60.0, 0.0), (90.0, 30.0), (150.0, -20.0)] {
            let start = Vec3::new(-back, -right, 24.0);
            let off = beside_him(start, Input::default(), 2.0, |f, s| f.idle(s, Some(foe)));
            let end = *off.last().unwrap();
            assert!(
                !in_the_way(end.x, -end.y),
                "from {start} it stands at {end}"
            );
        }
        // One at his side stays where it is.
        let start = Vec3::new(-80.0, 120.0, 24.0);
        let off = beside_him(start, Input::default(), 2.0, |f, s| f.idle(s, Some(foe)));
        assert!((*off.last().unwrap() - start).truncate().length() < 8.0);
    }
}
