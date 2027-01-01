//! A bot's legs on land (docs/WORLD.md 5): a walk along given points, and a wander that
//! keeps to ground it can walk.
//!
//! The walk is steered as gm-tools' test of the designer's walk is (W5 9.1): at a point
//! `AHEAD` along the way from the point of it nearest to the body, at the full run; but in
//! a lane to the right of the way's line, so that two walkers that meet pass each other,
//! and round anybody who stands in the lane. The
//! wander picks a heading whose ground it has looked at first: land under every step of
//! it, no rise a body cannot walk, no water over the knee, nothing in the way, and nobody
//! standing right before it.

use glam::{Vec2, Vec3};
use gm_core::rng::Rng;
use gm_core::trace::{CollisionWorld, Hull};
use gm_land::LandWorld;
use gm_land::regions::Zone;

/// How far inside a zone's line a body stands before it is in that zone for what the game
/// says, units: the client's `land::ZONE_EDGE` (four metres).
pub const ZONE_EDGE: f64 = 128.0;

/// The zone a body at `(x, y)` is in for what the game says of it (WORLD.md 2.4: its name in
/// a banner on entering), as the client's `land::zone_said` reads it: the key of the zone
/// that holds the point once the point is `ZONE_EDGE` inside that zone's line; nearer a line
/// than that, or outside every zone, the zone it was in (`was`), and with none, the zone
/// that holds the point. A bot that walks reads it so, to say what a player would be told
/// (scripts/check-world-walk.sh).
pub fn zone_said<'a>(zones: &'a [Zone], x: f32, y: f32, was: &str) -> Option<&'a str> {
    let was = zones.iter().find(|z| z.key == was);
    match gm_land::regions::zone_at(zones, x, y) {
        Some(at) if at.distance >= ZONE_EDGE || was.is_none() => Some(&zones[at.zone].key),
        _ => was.map(|z| z.key.as_str()),
    }
}

/// Of a trail of ground covered (its running sum at each tick), the least covered in any
/// `n` ticks on end, and the tick that stretch begins at; `None` for a trail of `n` ticks
/// or fewer.
pub fn slowest_window(trail: &[f32], n: usize) -> Option<(f32, usize)> {
    (n.max(1)..trail.len())
        .map(|j| (trail[j] - trail[j - n.max(1)], j - n.max(1)))
        .min_by(|a, b| a.0.total_cmp(&b.0))
}

/// How far ahead along the way a walker aims (gm-tools' walk test: 4 m).
const AHEAD: f32 = 128.0;
/// So near the way's end is there.
const ARRIVED: f32 = 16.0;
/// Of a way's segments, how many past the last one a walker was on it looks along.
const LOOK_ON: usize = 40;
/// The farthest along its way one step takes a walker's progress: twice what it aims ahead
/// (it must be let on to where it aims: round a turning point it walks at a point of the
/// way back), far less than a stretch of way. A way that comes back along itself (the world
/// walk's avenue into the Great Square and out again: its two lines 0.3 units apart, 450 m
/// of way from each other) is walked to within its aim of its turning point; until
/// 2026-12-27 the nearest of the next `LOOK_ON` segments was taken, and a walker a hand's
/// breadth right of the line left the way in for the way out (review RV16, finding 4).
const STRIDE: f32 = 2.0 * AHEAD;
/// Somebody nearer than this ahead, and nearer than `ABREAST` to its line of going, is in
/// a walker's way: it aims `ROUND` farther right until it is past.
const IN_THE_WAY: f32 = 112.0;
const ABREAST: f32 = 40.0;
const ROUND: f32 = 72.0;
/// It keeps to its lane only while somebody is within this ahead of it, near its line; else
/// it walks the way's line itself (a lane along an empty road rubs the road's walls).
const MEETING: f32 = 480.0;
/// Within this of the way's end, somebody within `BESIDE` is somebody standing at the end:
/// the walker has arrived beside them (and coasts some 40 units on, short of them).
const AT_THE_END: f32 = 192.0;
const BESIDE: f32 = 160.0;
/// A walker that has come less than `GAINED` along its way in `HELD_STEPS` steps, within
/// `NEAR_THE_END` of its end, is at the end: something stands across it (a way that ends at
/// a shut gate, W5's East, South and West Gates).
const GAINED: f32 = 32.0;
const HELD_STEPS: u32 = 64;
const NEAR_THE_END: f32 = 512.0;

/// A line of points and the length along it at each.
#[derive(Clone, Debug)]
pub struct Way {
    pts: Vec<Vec2>,
    s: Vec<f32>,
}

impl Way {
    /// The points in their order, repeats dropped; `None` for fewer than two.
    pub fn new(points: &[Vec2]) -> Option<Way> {
        let mut pts: Vec<Vec2> = Vec::with_capacity(points.len());
        for &p in points {
            if pts.last() != Some(&p) {
                pts.push(p);
            }
        }
        if pts.len() < 2 {
            return None;
        }
        let mut s = vec![0.0f32];
        for k in 1..pts.len() {
            s.push(s[k - 1] + pts[k].distance(pts[k - 1]));
        }
        Some(Way { pts, s })
    }

    pub fn length(&self) -> f32 {
        *self.s.last().unwrap_or(&0.0)
    }

    /// The same way walked from its end.
    pub fn reversed(&self) -> Way {
        let back: Vec<Vec2> = self.pts.iter().rev().copied().collect();
        Way::new(&back).expect("a way has two points")
    }

    /// The point `along` units from the start.
    pub fn at(&self, along: f32) -> Vec2 {
        let k = self
            .s
            .partition_point(|&v| v < along)
            .clamp(1, self.pts.len() - 1);
        let t = ((along - self.s[k - 1]) / (self.s[k] - self.s[k - 1]).max(1e-6)).clamp(0.0, 1.0);
        self.pts[k - 1].lerp(self.pts[k], t)
    }

    /// Of the segments `from..to` (by their end's index), no farther along the way than
    /// `upto`, the one whose point is nearest to `p`: its distance, the length along the way
    /// there, and the segment.
    fn nearest_in(&self, p: Vec2, from: usize, to: usize, upto: f32) -> (f32, f32, usize) {
        let mut best = (f32::MAX, 0.0, from);
        for j in from.max(1)..to.min(self.pts.len()) {
            if self.s[j - 1] > upto {
                break;
            }
            let (a, c) = (self.pts[j - 1], self.pts[j]);
            let d = c - a;
            let most = ((upto - self.s[j - 1]) / d.length().max(1e-6)).min(1.0);
            let t = ((p - a).dot(d) / d.length_squared().max(1e-6)).clamp(0.0, most);
            let q = a + d * t;
            if p.distance(q) < best.0 {
                best = (p.distance(q), self.s[j - 1] + t * d.length(), j);
            }
        }
        best
    }

    /// How far `p` is from the way, anywhere along it, and the length along it there.
    pub fn nearest(&self, p: Vec2) -> (f32, f32) {
        let (d, s, _) = self.nearest_in(p, 1, self.pts.len(), f32::MAX);
        (d, s)
    }
}

/// A walk along a way.
#[derive(Clone, Debug)]
pub struct Walker {
    way: Way,
    /// The segment it was last on, and how far along the way it has come (never back).
    k: usize,
    progress: f32,
    patrol: bool,
    /// How far right of the way's line it walks.
    lane: f32,
    /// Where along the way it last gained `GAINED`, and the steps since.
    mark: f32,
    since: u32,
    /// Times it has reached an end.
    pub ends: u32,
    /// The farthest it was from the way's line.
    pub off: f32,
    /// The way it last walked: what it faces once it stands at the end.
    facing: f32,
}

impl Walker {
    /// A walk along `way` from the point of it nearest to `me`; turned to walk it from its
    /// end when `backward`.
    pub fn new(way: &Way, me: Vec3, backward: bool, patrol: bool, lane: f32) -> Walker {
        let way = if backward {
            way.reversed()
        } else {
            way.clone()
        };
        let (_, progress) = way.nearest(me.truncate());
        let (_, _, k) = way.nearest_in(me.truncate(), 1, way.pts.len(), f32::MAX);
        Walker {
            way,
            k,
            progress,
            patrol,
            lane,
            mark: progress,
            since: 0,
            ends: 0,
            off: 0.0,
            facing: 0.0,
        }
    }

    /// It walks the way from its first point, whatever point of it is nearest (a way that
    /// passes the same street twice: a leg of the world walk, set down at its first point).
    pub fn from_its_start(&mut self) {
        (self.progress, self.k, self.mark) = (0.0, 1, 0.0);
    }

    /// How far it has come along the way, and how long the way is.
    pub fn progress(&self) -> (f32, f32) {
        (self.progress, self.way.length())
    }

    /// The end of the way as it walks it now.
    pub fn end_point(&self) -> Vec2 {
        self.way.at(self.way.length())
    }

    /// At the end of a way it does not walk back.
    pub fn done(&self) -> bool {
        !self.patrol && self.ends > 0
    }

    /// One tick of a body at `me` with `others` about it (their origins): the way it faces
    /// and how hard it pushes forward (none once it is done).
    pub fn step(&mut self, me: Vec3, others: &[Vec3]) -> (f32, f32) {
        let p = me.truncate();
        let reach = self.progress + STRIDE;
        let (d, s, k) = self.way.nearest_in(p, self.k, self.k + LOOK_ON, reach);
        if d < f32::MAX {
            self.k = k;
            self.off = self.off.max(d);
            self.progress = self.progress.max(s);
        }
        let at_end = p.distance(self.end_point()) < AT_THE_END
            && others
                .iter()
                .any(|o| o.truncate().distance(p) < BESIDE && (o.z - me.z).abs() < 64.0);
        if self.progress > self.mark + GAINED {
            (self.mark, self.since) = (self.progress, 0);
        } else {
            self.since += 1;
        }
        let held = self.since > HELD_STEPS && p.distance(self.end_point()) < NEAR_THE_END;
        let at_end = at_end || held;
        if self.progress >= self.way.length() - ARRIVED || at_end {
            (self.mark, self.since) = (0.0, 0);
            if at_end {
                self.progress = self.way.length();
            }
            if self.ends == 0 || self.patrol {
                self.ends += 1;
            }
            if !self.patrol {
                // It stands, facing the way it came (not the frame's east).
                return (self.facing, 0.0);
            }
            // Back the way it came.
            self.way = self.way.reversed();
            let (_, progress) = self.way.nearest(p);
            self.progress = progress;
            self.k = self.way.nearest_in(p, 1, self.way.pts.len(), f32::MAX).2;
        }
        // Its lane: right of the line, as far as `lane`.
        let (here, there) = (
            self.way.at(self.progress),
            self.way.at(self.progress + AHEAD),
        );
        let along = (there - here).normalize_or_zero();
        let right = Vec2::new(along.y, -along.x);
        let meeting = others.iter().any(|o| {
            let d = o.truncate() - p;
            let ahead = d.dot(along);
            ahead > 0.0 && ahead < MEETING && d.perp_dot(along).abs() < 2.0 * ABREAST + self.lane
        });
        let lane = if meeting { self.lane } else { 0.0 };
        let mut aim = there + right * lane - p;
        // Somebody in the way: round them, to the right.
        for _ in 0..2 {
            let go = aim.normalize_or_zero();
            let blocked = others.iter().any(|o| {
                let d = o.truncate() - p;
                let ahead = d.dot(go);
                ahead > 0.0
                    && ahead < IN_THE_WAY
                    && d.perp_dot(go).abs() < ABREAST
                    && (o.z - me.z).abs() < 64.0
            });
            if !blocked {
                break;
            }
            aim += Vec2::new(go.y, -go.x) * ROUND;
        }
        self.facing = aim.y.atan2(aim.x).to_degrees().rem_euclid(360.0);
        (self.facing, 1.0)
    }
}

/// The steps a wanderer looks at before it takes a heading: so far apart, so many.
const PROBE_STEP: f32 = 48.0;
const PROBES: usize = 6;
/// The most the ground may rise or fall over one probe step (a floor is a normal of z 0.7
/// or more: about 49 over 48; a little less, to keep off the steepest).
const PROBE_RISE: f32 = 36.0;
/// Water deeper than this over the ground is not walked into (WORLD.md 2.3: nothing says
/// yet what a body does in it).
const KNEE: f32 = 16.0;
/// How long a heading is kept at most, and at least, in seconds.
const TURN_SECS: (u32, u32) = (2, 6);
/// Somebody within this, ahead, makes it turn: a wanderer goes round people (it sees them
/// a tenth of a second late, and they move too). Nearer than `TOO_NEAR`, it stops while it
/// turns.
const PERSONAL: f32 = 160.0;
const TOO_NEAR: f32 = 72.0;

/// A wander on land that keeps to ground it can walk, near where it arrived.
#[derive(Clone, Debug)]
pub struct Wanderer {
    rng: Rng,
    home: Option<Vec3>,
    leash: f32,
    /// How hard it pushes forward: 1 runs (320 units a second), 0.2 strolls.
    pace: f32,
    yaw: f32,
    /// When it takes a new heading, and when it next looks at the ground ahead.
    next_turn: u32,
    next_look: u32,
    /// Headings refused for want of ground, and turns for somebody in the way.
    pub refused: u32,
    pub stood: u32,
}

impl Wanderer {
    pub fn new(seed: u64, leash: f32, pace: f32) -> Wanderer {
        let mut rng = Rng::new(seed ^ 0x003a_2de7);
        let yaw = rng.range_f32(0.0, 360.0);
        Wanderer {
            rng,
            home: None,
            leash,
            pace,
            yaw,
            next_turn: 0,
            next_look: 0,
            refused: 0,
            stood: 0,
        }
    }

    /// Whether a body at `me` can walk `PROBES` steps along `yaw`: ground under each, no rise
    /// or fall it cannot walk, no deep water, nothing in the way, and the last step no
    /// farther from home than the leash unless nearer to it than `me`.
    fn walkable(&self, land: &LandWorld, me: Vec3, yaw: f32) -> bool {
        let dir = Vec2::from_angle(yaw.to_radians());
        let home = self.home.unwrap_or(me).truncate();
        let mut z = match land.ground_at(me.x, me.y) {
            Some(g) => g.height,
            None => return false,
        };
        let mut last = me;
        for i in 1..=PROBES {
            let p = me.truncate() + dir * (PROBE_STEP * i as f32);
            let Some(g) = land.ground_at(p.x, p.y) else {
                return false;
            };
            if (g.height - z).abs() > PROBE_RISE {
                return false;
            }
            if land
                .water_at(p.x, p.y)
                .is_some_and(|w| w.level - g.height > KNEE)
            {
                return false;
            }
            // Over the ground at a step's height, as a body would go.
            let at = p.extend(g.height + 18.0 + 25.0);
            if land.trace(Hull::Player, last, at).fraction < 1.0 {
                return false;
            }
            last = at;
            z = g.height;
        }
        let end = last.truncate();
        end.distance(home) <= self.leash || end.distance(home) < me.truncate().distance(home)
    }

    /// One tick of a body at `me` with `others` about it (their origins): the way it faces
    /// and how hard it pushes forward.
    pub fn step(
        &mut self,
        land: &LandWorld,
        me: Vec3,
        others: &[Vec3],
        tick: u32,
        hz: u32,
    ) -> (f32, f32) {
        self.home.get_or_insert(me);
        let ahead = Vec2::from_angle(self.yaw.to_radians());
        let ahead_of = |o: &Vec3, far: f32| {
            let d = (*o - me).truncate();
            d.length() < far && d.dot(ahead) > 0.3 * d.length() && (o.z - me.z).abs() < 64.0
        };
        let blocked = others.iter().any(|o| ahead_of(o, PERSONAL));
        let too_near = others.iter().any(|o| ahead_of(o, TOO_NEAR));
        let look = tick >= self.next_look;
        if look {
            self.next_look = tick + (hz / 4).max(1);
        }
        let lost = look && !self.walkable(land, me, self.yaw);
        if tick >= self.next_turn || blocked || lost {
            self.stood += blocked as u32;
            let mut found = None;
            for _ in 0..12 {
                let yaw = self.rng.range_f32(0.0, 360.0);
                if self.walkable(land, me, yaw) {
                    found = Some(yaw);
                    break;
                }
                self.refused += 1;
            }
            let secs = TURN_SECS.0 + self.rng.below(TURN_SECS.1 - TURN_SECS.0 + 1);
            self.next_turn = tick + secs * hz;
            match found {
                Some(yaw) => self.yaw = yaw,
                // Nowhere it can see to go: home, whatever is between.
                None => {
                    let back = self.home.unwrap_or(me) - me;
                    if back.truncate().length() > 1.0 {
                        self.yaw = back.y.atan2(back.x).to_degrees().rem_euclid(360.0);
                    } else {
                        return (self.yaw, 0.0);
                    }
                }
            }
        }
        (self.yaw, if too_near { 0.0 } else { self.pace })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_way_is_its_points_and_their_lengths() {
        let way = Way::new(&[
            Vec2::new(0.0, 0.0),
            Vec2::new(0.0, 0.0),
            Vec2::new(300.0, 0.0),
            Vec2::new(300.0, 400.0),
        ])
        .unwrap();
        assert_eq!(way.length(), 700.0);
        assert_eq!(way.at(150.0), Vec2::new(150.0, 0.0));
        assert_eq!(way.at(500.0), Vec2::new(300.0, 200.0));
        assert_eq!(way.nearest(Vec2::new(310.0, 100.0)), (10.0, 400.0));
        let back = way.reversed();
        assert_eq!(back.at(0.0), Vec2::new(300.0, 400.0));
        assert!(Way::new(&[Vec2::ZERO, Vec2::ZERO]).is_none());
    }

    #[test]
    fn a_zone_is_said_four_metres_inside_its_line_as_the_client_says_it() {
        let zone = |key: &str, x0: i32, x1: i32| Zone {
            key: key.into(),
            outline: vec![[x0, 0], [x1, 0], [x1, 1000], [x0, 1000]],
            air: Vec::new(),
        };
        let zones = [zone("west", 0, 1000), zone("east", 1000, 2000)];
        // With nothing said yet, the zone that holds the point, however near its line.
        assert_eq!(zone_said(&zones, 990.0, 500.0, ""), Some("west"));
        assert_eq!(zone_said(&zones, 1010.0, 500.0, ""), Some("east"));
        // Across the line, the old zone until the body is 128 units inside the new one.
        assert_eq!(zone_said(&zones, 1100.0, 500.0, "west"), Some("west"));
        assert_eq!(zone_said(&zones, 1128.0, 500.0, "west"), Some("east"));
        // Outside every zone it is where it was.
        assert_eq!(zone_said(&zones, 5000.0, 500.0, "east"), Some("east"));
        assert_eq!(zone_said(&zones, 5000.0, 500.0, ""), None);
    }

    #[test]
    fn the_slowest_stretch_of_a_trail_is_found_with_its_start() {
        // 10 units a tick, then 4 ticks of 1, then 10 again.
        let mut trail = vec![0.0f32];
        for step in [10.0, 10.0, 1.0, 1.0, 1.0, 1.0, 10.0, 10.0] {
            trail.push(trail.last().unwrap() + step);
        }
        assert_eq!(slowest_window(&trail, 4), Some((4.0, 2)));
        assert_eq!(
            slowest_window(&trail, 2),
            Some((2.0, 2)),
            "the first of equals"
        );
        assert_eq!(slowest_window(&trail[..3], 4), None);
    }

    #[test]
    fn a_walker_aims_ahead_and_turns_at_the_end_only_when_it_patrols() {
        let way = Way::new(&[Vec2::new(0.0, 0.0), Vec2::new(1000.0, 0.0)]).unwrap();
        let mut once = Walker::new(&way, Vec3::new(100.0, 5.0, 0.0), false, false, 0.0);
        let (yaw, push) = once.step(Vec3::new(100.0, 5.0, 0.0), &[]);
        assert!((yaw - (360.0 - (5.0f32 / 128.0).atan().to_degrees())).abs() < 0.01);
        assert_eq!(push, 1.0);
        // At the end it stands, facing the way it walked (until 2026-12-25 the frame's east).
        let mut once = Walker::new(&way, Vec3::new(900.0, 0.0, 0.0), false, false, 0.0);
        let (walked, _) = once.step(Vec3::new(900.0, 0.0, 0.0), &[]);
        let (yaw, push) = once.step(Vec3::new(995.0, 0.0, 0.0), &[]);
        assert_eq!((yaw, push), (walked, 0.0));
        assert!(once.done());
        let mut back = Walker::new(&way, Vec3::new(100.0, 0.0, 0.0), true, true, 0.0);
        // From the end: walking toward the start, so it faces the way's beginning.
        let (yaw, _) = back.step(Vec3::new(100.0, 0.0, 0.0), &[]);
        assert!((yaw - 180.0).abs() < 0.01);
        let (yaw, push) = back.step(Vec3::new(5.0, 0.0, 0.0), &[]);
        assert_eq!((back.ends, push), (1, 1.0));
        assert!(yaw.abs() < 0.01 || (yaw - 360.0).abs() < 0.01, "{yaw}");
        assert!(!back.done());
        // In a lane 48 right of the line (east-going: right is south), and round a body
        // standing in it.
        let mut lane = Walker::new(&way, Vec3::new(100.0, -48.0, 0.0), false, false, 48.0);
        let coming = [Vec3::new(400.0, 30.0, 0.0)];
        let (yaw, _) = lane.step(Vec3::new(100.0, -48.0, 0.0), &coming);
        assert!(yaw.abs() < 0.01 || (yaw - 360.0).abs() < 0.01, "{yaw}");
        // Nobody about: back to the line (it aims up at it).
        let (yaw, _) = lane.step(Vec3::new(100.0, -48.0, 0.0), &[]);
        assert!(yaw > 5.0 && yaw < 45.0, "{yaw}");
        let (yaw, _) = lane.step(
            Vec3::new(100.0, -48.0, 0.0),
            &[Vec3::new(160.0, -48.0, 0.0)],
        );
        assert!(
            yaw > 270.0 && yaw < 350.0,
            "it goes round to the right: {yaw}"
        );
    }

    /// Review RV16, finding 4: a way that goes out along a line and comes back 0.2 units
    /// beside it (the world walk's avenue into the Great Square and out). A walker a hand's
    /// breadth on the way back's side of the line keeps to the way out, walks to within its
    /// aim of the turning point and back, and has covered the way when it is done; its
    /// progress never gains more than a stride in a step.
    #[test]
    fn a_way_that_comes_back_along_itself_is_walked_to_its_turning_point() {
        let out = (0..=125).map(|k| Vec2::new(k as f32 * 32.0, 0.0));
        let back = (0..=125).rev().map(|k| Vec2::new(k as f32 * 32.0, 0.2));
        let way = Way::new(&out.chain(back).collect::<Vec<_>>()).unwrap();
        assert!((way.length() - 8000.2).abs() < 0.01);
        // 1,500 units out, 0.15 to the left of its going: nearer the way back's line, whose
        // point beside it is 5,000 units of way farther on and 31 segments ahead.
        let mut me = Vec3::new(1500.0, 0.15, 0.0);
        let mut walker = Walker::new(&way, Vec3::new(1500.0, 0.0, 0.0), false, false, 0.0);
        let (mut ground, mut farthest, mut steps) = (0.0, 0.0f32, 0);
        while !walker.done() && steps < 4000 {
            let before = walker.progress().0;
            let (yaw, push) = walker.step(me, &[]);
            assert!(walker.progress().0 - before <= STRIDE, "step {steps}");
            let go = Vec2::from_angle(yaw.to_radians()) * 5.0 * push;
            me += go.extend(0.0);
            ground += go.length();
            farthest = farthest.max(me.x);
            steps += 1;
        }
        assert!(walker.done(), "after {steps} steps at {me}");
        assert!(
            farthest > 4000.0 - AHEAD,
            "it turned at {farthest}, short of 4,000"
        );
        assert!(
            ground > 6500.0 - STRIDE,
            "it covered {ground} of the 6,500 left of its way"
        );
    }
}
