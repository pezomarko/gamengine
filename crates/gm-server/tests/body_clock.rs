//! A body's time is the zone's (PROTOCOL.md 4, 7.1; the director, 2026-12-28): one client
//! against one zone over a link with latency, jitter and loss, no network and no clock but
//! the test's own, so that an hour of play is a second of the test.

use std::collections::BTreeMap;

use glam::Vec3;
use gm_core::collide::BoxWorld;
use gm_core::sim::{CREDIT_BURST, Input, Player, Zone, buttons, test_content, tick_delta};
use gm_core::tick::TickRate;
use gm_core::vocab::EntityId;
use gm_net::client::ClientState;
use gm_net::input::InputDatagram;
use gm_net::snapshot::Snapshot;
use gm_server::session::{own_state, player_state, spare_to_wire};

const RATE: TickRate = TickRate::COMBAT;

/// The way between the two, in zone ticks.
#[derive(Clone, Copy)]
struct Link {
    one_way: f64,
    jitter: f64,
    loss: f64,
}

struct Rig {
    world: BoxWorld,
    zone: Zone,
    me: EntityId,
    c: ClientState,
    link: Link,
    rng: u64,
    /// The time, in zone ticks.
    now: f64,
    next_client: f64,
    /// A client tick in zone ticks: under 1 is a clock that runs fast.
    client_step: f64,
    up: Vec<(f64, InputDatagram)>,
    down: Vec<(f64, Vec<u8>)>,
    /// When each own frame was made.
    made: BTreeMap<u32, f64>,
    input: Input,
    /// How long the last own frame the zone ran had waited, and the longest of the run.
    wait: f64,
    worst_wait: f64,
    worst_depth: usize,
}

impl Rig {
    /// The test pack's ironclad with a stomp for its second move (a cooldown of six
    /// seconds), alone on a floor.
    fn new(link: Link, skew: f64) -> Rig {
        let pack = test_content::pack(RATE);
        let spawn = gm_core::sim::Spawn {
            origin: Vec3::new(0.0, 0.0, 24.0),
            yaw: 0.0,
            team: 0,
        };
        let mut zone = Zone::new(RATE, 7, vec![spawn], pack);
        let mut build = zone.content.build("ironclad").unwrap().clone();
        build.secondary = zone.content.find("stomp").unwrap();
        let me = zone.add_player_at(build, 0, spawn.origin, 0.0);
        let sheet = zone.player(me).unwrap().sheet.clone();
        Rig {
            world: BoxWorld::floor(),
            zone,
            me,
            c: ClientState::new(me, RATE, sheet),
            link,
            rng: 0x9e37_79b9_7f4a_7c15,
            now: 0.0,
            next_client: 0.5,
            client_step: 1.0 / (1.0 + skew),
            up: Vec::new(),
            down: Vec::new(),
            made: BTreeMap::new(),
            input: Input::default(),
            wait: 0.0,
            worst_wait: 0.0,
            worst_depth: 0,
        }
    }

    fn rand(&mut self) -> f64 {
        self.rng ^= self.rng >> 12;
        self.rng ^= self.rng << 25;
        self.rng ^= self.rng >> 27;
        (self.rng.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 11) as f64 / (1u64 << 53) as f64
    }

    /// When a datagram sent now arrives; `None`: lost.
    fn arrives(&mut self) -> Option<f64> {
        if self.rand() < self.link.loss {
            return None;
        }
        let jitter = (self.rand() * 2.0 - 1.0) * self.link.jitter;
        Some(self.now + (self.link.one_way + jitter).max(0.0))
    }

    /// One tick of the client's: the zone's words that have come, then its frame.
    fn client_tick(&mut self) {
        self.hear();
        let d = self.c.local_tick(&self.world, self.input);
        self.made.insert(self.c.tick, self.now);
        if let Some(at) = self.arrives() {
            self.up.push((at, d));
        }
    }

    fn hear(&mut self) {
        self.down.sort_by(|a, b| a.0.total_cmp(&b.0));
        let n = self.down.partition_point(|(at, _)| *at <= self.now);
        for (_, bytes) in self.down.drain(..n).collect::<Vec<_>>() {
            self.c.on_snapshot(&self.world, &bytes).unwrap();
        }
    }

    /// One tick of the zone's: the frames that have come, the step, the snapshot.
    fn zone_tick(&mut self) {
        self.up.sort_by(|a, b| a.0.total_cmp(&b.0));
        let n = self.up.partition_point(|(at, _)| *at <= self.now);
        for (_, d) in self.up.drain(..n).collect::<Vec<_>>() {
            for (t, frame) in d.frames() {
                self.zone
                    .queue_input(self.me, t, frame.to_sim(), d.view_tick);
            }
        }
        let before = self.zone.player(self.me).unwrap().executed_frames;
        self.zone.step(&self.world);
        self.zone.events.clear();
        let p = self.zone.player(self.me).unwrap();
        if p.executed_frames != before
            && let Some(at) = self.made.get(&p.last_input_tick)
        {
            self.wait = self.now - at;
            self.worst_wait = self.worst_wait.max(self.wait);
        }
        self.worst_depth = self.worst_depth.max(p.queued_frames());
        let mut s = Snapshot::new(self.zone.tick);
        s.last_input_tick = p.last_input_tick;
        s.input_spare = spare_to_wire(p.input_margin());
        s.own = own_state(p);
        s.entities = vec![player_state(p, true)];
        s.normalize(None);
        let bytes = s.encode(None);
        if let Some(at) = self.arrives() {
            self.down.push((at, bytes));
        }
        let keep = self.zone.player(self.me).unwrap().last_input_tick;
        while self
            .made
            .first_key_value()
            .is_some_and(|(t, _)| *t + 256 < keep)
        {
            self.made.pop_first();
        }
    }

    /// The client's page is hidden, or its program hangs, for `ticks` of the zone's: it
    /// makes no frame and hears nothing. Then it is back as a client is (gm-client's
    /// loop): it hears the newest of what came meanwhile (a browser's queue of snapshots
    /// is bounded, oldest out: WEB.md 2.1), runs the eight ticks a frame may at most, and
    /// says how much more time it lost.
    fn hide(&mut self, ticks: u32) {
        for _ in 0..ticks {
            self.now = self.now.floor() + 1.0;
            self.zone_tick();
        }
        self.down.sort_by(|a, b| a.0.total_cmp(&b.0));
        let came = self.down.partition_point(|(at, _)| *at <= self.now);
        self.down.drain(..came.saturating_sub(64));
        self.now += 0.5;
        // (gm-client makes eight frames for a frame's time and says what it lost.)
        self.c.lost(ticks.saturating_sub(8));
        for _ in 0..8 {
            self.client_tick();
        }
        self.next_client = self.now + self.client_step;
    }

    fn body(&self) -> &Player {
        self.zone.player(self.me).unwrap()
    }

    /// The stomp's place in the kit, the zone's and the client's.
    fn stomp(&self) -> usize {
        let id = self.zone.content.find("stomp").unwrap();
        let id = self.zone.content.abilities[id as usize].ability.id;
        let kit = &self.body().sheet.kit.abilities;
        kit.iter().position(|a| a.id == id).unwrap()
    }

    /// The stomp pressed for two of the client's ticks, then let go.
    fn press_stomp(&mut self) {
        self.input.buttons = buttons::SECONDARY;
        self.run(2);
        self.input.buttons = 0;
    }

    /// Both sides for `ticks` of the zone's.
    fn run(&mut self, ticks: u32) {
        let end = self.now.floor() + ticks as f64;
        loop {
            let zone_at = self.now.floor() + 1.0;
            if self.next_client < zone_at {
                if self.next_client > end {
                    break;
                }
                self.now = self.next_client;
                self.client_tick();
                let slip = self.c.take_slip();
                self.next_client += self.client_step * (1 + slip) as f64;
            } else {
                if zone_at > end {
                    break;
                }
                self.now = zone_at;
                self.zone_tick();
            }
        }
    }
}

const LAN: Link = Link {
    one_way: 0.3,
    jitter: 0.0,
    loss: 0.0,
};
/// The acceptance test's link (PROTOCOL.md 9): 75 ms each way, 10 ms of jitter, 3% lost.
const FAR: Link = Link {
    one_way: 4.8,
    jitter: 0.64,
    loss: 0.03,
};
/// A bad one: 220 ms each way.
const BAD: Link = Link {
    one_way: 14.0,
    jitter: 1.0,
    loss: 0.03,
};

/// Requirement 4: a client whose clock runs a thousandth fast or slow, for forty minutes.
/// Its frames wait at the zone no longer than an exact clock's (and a tick), none is
/// dropped, and its body is never left standing. Before 2026-12-28 the fast clock's frames
/// filled the queue in ten minutes and then waited 31 ticks each, half a second, for good,
/// one dropped and one correction every thousand ticks (measured with this rig on
/// 51f64814: wait 31.5 on the near link, 35.5 on the far one, 203 dropped in 240,000
/// ticks).
#[test]
fn a_clock_a_thousandth_off_neither_freezes_nor_builds_latency() {
    const TICKS: u32 = 150_000;
    for (name, link) in [("near", LAN), ("far", FAR)] {
        let mut exact = Rig::new(link, 0.0);
        exact.input.forward = 1.0;
        exact.run(TICKS);
        for skew in [0.001, -0.001] {
            let mut r = Rig::new(link, skew);
            r.input.forward = 1.0;
            r.run(TICKS);
            let p = r.body();
            let said = format!(
                "{name} {skew:+}: wait {:.1} worst {:.1} (exact {:.1}), dropped {}, idle {}, \
                 ran {} of {TICKS}, corrections {}, slips {}, jumps {}",
                r.wait,
                r.worst_wait,
                exact.worst_wait,
                p.dropped_frames,
                p.idle_frames,
                p.executed_frames,
                r.c.stats.corrections,
                r.c.stats.clock_slips,
                r.c.stats.clock_jumps,
            );
            println!("{said}");
            assert!(r.worst_wait <= exact.worst_wait + 2.0, "{said}");
            assert_eq!(p.dropped_frames, 0, "{said}");
            assert!(
                p.executed_frames as f64 > TICKS as f64 * 0.99 - 200.0,
                "{said}"
            );
            assert!(p.idle_frames <= exact.body().idle_frames + 8, "{said}");
            assert!(
                r.c.stats.corrections <= exact.c.stats.corrections + 2,
                "{said}"
            );
            assert_eq!(r.c.stats.clock_jumps, 0, "{said}");
        }
    }
}

/// Requirements 2 and 3, as the director saw it: the stomp used, the tab hidden for longer
/// than its cooldown, the tab shown again. The zone's clock for the body went on, so the
/// cell is ready within a few frames, on the client's bar as in the zone, and the press is
/// taken at once.
#[test]
fn a_tab_shown_again_has_its_cooldown_over_and_its_press_taken() {
    for (name, link) in [("near", LAN), ("far", FAR), ("bad", BAD)] {
        let mut r = Rig::new(link, 0.0);
        r.run(64);
        let slot = r.stomp();
        let unused = r.body().mover.cooldowns[slot];
        r.press_stomp();
        r.run(48);
        let ready_at = r.body().mover.cooldowns[slot];
        assert_ne!(ready_at, unused, "{name}: the stomp was used");
        let used_at = r.zone.tick;
        assert_eq!(
            r.c.mover.cooldowns[slot], ready_at,
            "{name}: predicted alike"
        );
        assert!(
            tick_delta(ready_at, r.c.tick) > 0,
            "{name}: the cell is dark"
        );
        // Hidden for six seconds and a half: the cooldown is six.
        r.hide(416);
        let p = r.body();
        assert!(
            tick_delta(p.last_input_tick, ready_at) >= 0,
            "{name}: the zone's clock for the body went on"
        );
        // "Within a few frames": the eight ticks of the frame it came back in.
        assert!(
            tick_delta(r.c.tick, r.c.mover.cooldowns[slot]) >= 0,
            "{name}: the cell is ready on the client's bar: ready at {}, its tick {}",
            r.c.mover.cooldowns[slot],
            r.c.tick
        );
        assert_eq!(r.c.stats.clock_jumps, 1, "{name}: one jump of the clock");
        let back = r.zone.tick;
        r.press_stomp();
        let flight = (2.0 * link.one_way + 2.0 * link.jitter).ceil() as u32;
        r.run(flight + 6);
        assert_ne!(
            r.body().mover.cooldowns[slot],
            ready_at,
            "{name}: the press is taken, {} ticks after the tab was shown",
            r.zone.tick - back
        );
        assert_eq!(r.c.mover.cooldowns[slot], r.body().mover.cooldowns[slot]);
        assert!(
            r.zone.tick - used_at >= 384,
            "and the cooldown was six seconds of the zone's"
        );
        // It stood all the while: nothing to be pulled back by.
        assert!(
            r.c.stats.max_correction < 2.0,
            "{name}: {}",
            r.c.stats.max_correction
        );
        r.run(200);
        let said = format!(
            "{name}: owed {} idle {} jumps {} wait {:.1}",
            r.body().owed(),
            r.body().idle_frames,
            r.c.stats.clock_jumps,
            r.wait
        );
        println!("{said}");
        assert!(r.c.stats.clock_jumps <= 2, "{said}");
        assert!(
            r.wait <= 2.0 * link.one_way + 2.0 * link.jitter + 4.0,
            "{said}"
        );
    }
}

/// Requirement 3, the other way: a tab hidden for less than the cooldown shows what is
/// left of it by the zone's clock, not by its own frames.
#[test]
fn a_tab_shown_again_early_shows_what_the_zone_has_left_of_the_cooldown() {
    let mut r = Rig::new(FAR, 0.0);
    r.run(64);
    let slot = r.stomp();
    r.press_stomp();
    r.run(48);
    let ready_at = r.body().mover.cooldowns[slot];
    let left_before = tick_delta(ready_at, r.c.tick);
    r.hide(200);
    let left = tick_delta(r.c.mover.cooldowns[slot], r.c.tick);
    assert!(
        (left_before - 200 - 16..=left_before - 200 + 16).contains(&left),
        "{left} left of {left_before} after 200 ticks hidden"
    );
    assert_eq!(r.c.mover.cooldowns[slot], ready_at);
    // And the press before its time is refused by both.
    r.press_stomp();
    r.run(40);
    assert_eq!(r.body().mover.cooldowns[slot], ready_at);
    assert_eq!(r.c.mover.cooldowns[slot], ready_at);
}

/// Requirements 2 and 3: a leap, and the tab hidden in the air. The zone's body lands
/// (others see it stand, not hang), and the client back finds its own where the zone has
/// it, no further off than it really moved.
#[test]
fn a_body_whose_tab_is_hidden_in_the_air_lands() {
    for (name, link) in [("near", LAN), ("far", FAR)] {
        let mut r = Rig::new(link, 0.0);
        r.run(64);
        r.input.buttons = buttons::JUMP;
        r.input.forward = 1.0;
        r.run(12);
        r.input = Input::default();
        let p = r.body();
        assert!(
            !p.mover.mv.on_ground && p.mover.mv.origin.z > 30.0,
            "{name}: in the air"
        );
        r.hide(160);
        let p = r.body();
        assert!(p.mover.mv.on_ground, "{name}: it landed");
        assert!(
            (p.mover.mv.origin.z - 24.0).abs() < 1.0,
            "{name}: {}",
            p.mover.mv.origin
        );
        assert_eq!(
            p.mover.mv.velocity.truncate().length(),
            0.0,
            "{name}: and stands"
        );
        let off = (r.c.mover.mv.origin - p.mover.mv.origin).length();
        assert!(
            off < 2.0,
            "{name}: the client has it there in its first frame: {off}"
        );
        assert!(r.c.mover.mv.on_ground, "{name}");
        r.run(100);
        let off = (r.c.mover.mv.origin - r.body().mover.mv.origin).length();
        assert!(off < 2.0, "{name}: {off}");
    }
}

/// Requirements 3 and 4: a hitch of a third of a second in the middle of a run. The zone
/// lives the ticks past its patience, the client's clock is the zone's again within the
/// frames in flight, its frames run again, and they wait no longer than before.
#[test]
fn a_hitch_longer_than_the_silence_costs_its_own_time_and_no_more() {
    for (name, link) in [("near", LAN), ("far", FAR), ("bad", BAD)] {
        let mut r = Rig::new(link, 0.0);
        r.input.forward = 1.0;
        r.run(400);
        let before = (r.wait, r.body().idle_frames);
        r.hide(20);
        let ran = r.body().executed_frames;
        let flight = (2.0 * link.one_way + 2.0 * link.jitter).ceil() as u32;
        r.run(flight + 24);
        assert!(
            r.body().executed_frames > ran + 8,
            "{name}: its frames run again: {} after {}",
            r.body().executed_frames - ran,
            flight + 24
        );
        r.run(400);
        let p = r.body();
        let said = format!(
            "{name}: wait {:.1} (before {:.1}), idle {}, owed {:.1}, jumps {}, slips {}, \
             corrections {} worst {:.0}",
            r.wait,
            before.0,
            p.idle_frames - before.1,
            p.owed(),
            r.c.stats.clock_jumps,
            r.c.stats.clock_slips,
            r.c.stats.corrections,
            r.c.stats.max_correction,
        );
        println!("{said}");
        assert!(r.wait <= before.0 + 2.0, "{said}");
        // (The ticks of the hitch, those the word of it took to come back, and the burst.)
        let most = 20 + flight as u64 + 2 * CREDIT_BURST as u64;
        assert!(p.idle_frames - before.1 <= most, "{said}");
        assert!(p.owed() < 4.0, "{said}");
        let off = (r.c.mover.mv.origin - p.mover.mv.origin)
            .truncate()
            .length();
        // (The client is its frames in flight ahead, at a run of 320 u/s.)
        assert!(
            off < (flight as f32 + 6.0) * 5.0 + 2.0,
            "{said}: {off} apart"
        );
        // A hitch shorter than the silence is nothing to the zone, as it was.
        let idle = p.idle_frames;
        r.hide(6);
        r.run(200);
        // (On a way that loses datagrams a hitch of six ticks can be a silence of eight.)
        let more = r.body().idle_frames - idle;
        assert!(
            more <= if link.loss > 0.0 { 3 } else { 0 },
            "{name}: {more}"
        );
    }
}
